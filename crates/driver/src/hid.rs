use crate::{
    Result,
    catalog::{Endpoint, Identifier, Model, decode},
    error,
    platform::Handle,
    wide,
};
use std::{
    collections::HashMap,
    os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
    ptr::{null, null_mut},
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::{
    Win32::{
        Devices::{DeviceAndDriverInstallation::*, HumanInterfaceDevice::*, Properties::*},
        Foundation::*,
        Storage::FileSystem::*,
        System::{IO::*, Threading::*},
    },
    core::GUID,
};

pub fn paths() -> Result<Vec<String>> {
    // SAFETY: CM returns a bounded MULTI_SZ. Recheck size on arrival races.
    unsafe {
        let mut guid = GUID::default();
        HidD_GetHidGuid(&mut guid);
        for _ in 0..3 {
            let mut n = 0;
            if CM_Get_Device_Interface_List_SizeW(
                &mut n,
                &guid,
                null(),
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
            ) != CR_SUCCESS
                || n > 4_194_304
            {
                break;
            }
            let mut buf = vec![0u16; n as usize];
            match CM_Get_Device_Interface_ListW(
                &guid,
                null(),
                buf.as_mut_ptr(),
                n,
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT,
            ) {
                CR_SUCCESS => {
                    let mut items: Vec<_> = buf
                        .split(|&v| v == 0)
                        .filter(|s| !s.is_empty())
                        .filter_map(|s| String::from_utf16(s).ok())
                        .collect();
                    items.sort();
                    return Ok(items);
                }
                CR_BUFFER_SMALL => continue,
                _ => break,
            }
        }
        Err("CM_Get_Device_Interface_ListW".into())
    }
}
fn open(path: &str, access: u32) -> Result<Handle> {
    // SAFETY: path is a system-enumerated HID interface. Overlapped handle owned here.
    Handle::new(unsafe {
        CreateFileW(
            wide(path).as_ptr(),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_OVERLAPPED,
            null_mut(),
        )
    })
}
fn caps(h: &Handle, path: String) -> Result<Endpoint> {
    // SAFETY: the preparsed data belongs to hid.dll and is freed even if parsing fails.
    unsafe {
        let mut a = HIDD_ATTRIBUTES {
            Size: size_of::<HIDD_ATTRIBUTES>() as u32,
            ..Default::default()
        };
        let mut data = 0;
        let mut c = HIDP_CAPS::default();
        if HidD_GetAttributes(h.0, &mut a) == 0 || HidD_GetPreparsedData(h.0, &mut data) == 0 {
            return Err(error());
        }
        let result = HidP_GetCaps(data, &mut c);
        HidD_FreePreparsedData(data);
        if result != HIDP_STATUS_SUCCESS
            || c.InputReportByteLength == 0
            || c.InputReportByteLength > 4096
            || (c.UsagePage == 1 && matches!(c.Usage, 2 | 6 | 7))
        {
            return Err("HIDP_CAPS".into());
        }
        Ok(Endpoint {
            path,
            vid: a.VendorID,
            pid: a.ProductID,
            input: c.InputReportByteLength,
            output: c.OutputReportByteLength,
            feature: c.FeatureReportByteLength,
        })
    }
}
fn indexed(h: &Handle, i: u8) -> Option<String> {
    let mut buf = [0u16; 256];
    // SAFETY: the byte count matches the UTF-16 output buffer.
    let ok = unsafe {
        HidD_GetIndexedString(
            h.0,
            i.into(),
            buf.as_mut_ptr().cast(),
            size_of_val(&buf) as u32,
        )
    };
    (ok != 0).then(|| {
        String::from_utf16_lossy(&buf)
            .trim_end_matches('\0')
            .to_owned()
    })
}
#[derive(Clone, PartialEq)]
pub struct Found {
    pub path: String,
    pub model: usize,
    pub id: Identifier,
    pub aux: bool,
    pub pen_path: Option<String>,
}
pub fn detect(paths: &[String], db: &[Model]) -> Vec<Found> {
    let mut selected = vec![];
    for path in paths {
        let Ok(h) = open(path, 0) else { continue };
        let Ok(e) = caps(&h, path.clone()) else {
            continue;
        };
        let mut strings = HashMap::new();
        let mut candidates = vec![];
        for (model, m) in db.iter().enumerate() {
            for (aux, list) in [
                (false, &m.digitizer_identifiers),
                (true, &m.auxiliary_device_identifiers),
            ] {
                for id in list {
                    if id.matches(&e, m, |i| {
                        strings.entry(i).or_insert_with(|| indexed(&h, i)).clone()
                    }) {
                        let specificity = id.device_strings.len() * 4
                            + usize::from(id.input_report_length.is_some())
                            + usize::from(id.output_report_length.is_some());
                        candidates.push((
                            specificity,
                            Found {
                                path: path.clone(),
                                model,
                                id: id.clone(),
                                aux,
                                pen_path: None,
                            },
                        ));
                    }
                }
            }
        }
        candidates.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        if let Some((_, f)) = candidates.into_iter().next() {
            selected.push(f)
        }
    }
    pair_interfaces(&mut selected, container_id);
    selected
}

// The model alone is ambiguous when two copies of a tablet are connected.
// Device container IDs are used only during discovery and never leave the daemon.
fn pair_interfaces(found: &mut Vec<Found>, mut container: impl FnMut(&str) -> Option<u128>) {
    let mut pens: HashMap<usize, Vec<(String, Option<u128>)>> = HashMap::new();
    for pen in found.iter().filter(|f| !f.aux) {
        pens.entry(pen.model)
            .or_default()
            .push((pen.path.clone(), None));
    }
    for group in pens.values_mut().filter(|group| group.len() > 1) {
        for (path, id) in group {
            *id = container(path);
        }
    }
    found.retain_mut(|f| {
        if !f.aux {
            return true;
        }
        let Some(group) = pens.get(&f.model) else {
            return false;
        };
        let path = if let [(path, _)] = group.as_slice() {
            path
        } else {
            let Some(id) = container(&f.path) else {
                return false;
            };
            let mut matching = group.iter().filter(|(_, key)| *key == Some(id));
            let Some((path, _)) = matching.next() else {
                return false;
            };
            if matching.next().is_some() {
                return false;
            }
            path
        };
        f.pen_path = Some(path.clone());
        true
    });
}
fn container_id(path: &str) -> Option<u128> {
    let mut instance = [0u16; 256];
    let mut ty = 0;
    let mut len = size_of_val(&instance) as u32;
    let mut node = 0;
    let mut id = 0u128;
    // SAFETY: CM writes into live, aligned buffers with byte capacities. Validate the
    // property type, length and NUL before passing the instance to the next call.
    unsafe {
        if CM_Get_Device_Interface_PropertyW(
            wide(path).as_ptr(),
            &DEVPKEY_Device_InstanceId,
            &mut ty,
            instance.as_mut_ptr().cast(),
            &mut len,
            0,
        ) != CR_SUCCESS
            || ty != DEVPROP_TYPE_STRING
            || len < 4
            || !len.is_multiple_of(2)
            || len as usize > size_of_val(&instance)
            || instance[0] == 0
            || instance[len as usize / 2 - 1] != 0
            || CM_Locate_DevNodeW(&mut node, instance.as_ptr(), 0) != CR_SUCCESS
        {
            return None;
        }
        len = size_of_val(&id) as u32;
        if CM_Get_DevNode_PropertyW(
            node,
            &DEVPKEY_Device_ContainerId,
            &mut ty,
            (&raw mut id).cast(),
            &mut len,
            0,
        ) != CR_SUCCESS
            || ty != DEVPROP_TYPE_GUID
            || len != 16
            || id == 0
        {
            return None;
        }
    }
    Some(id)
}
#[test]
fn separate_identical_tablets_and_skip_ambiguous_pads() {
    let id = crate::catalog::catalog()[0].digitizer_identifiers[0].clone();
    let endpoint = |path: &str, aux| Found {
        path: path.into(),
        model: 0,
        id: id.clone(),
        aux,
        pen_path: None,
    };
    let mut devices = vec![
        endpoint("a", false),
        endpoint("b", false),
        endpoint("b-pad", true),
        endpoint("a-pad", true),
        endpoint("?", true),
    ];
    pair_interfaces(&mut devices, |s| match s.as_bytes()[0] {
        b'a' => Some(1),
        b'b' => Some(2),
        _ => None,
    });
    assert_eq!(devices.len(), 4);
    assert_eq!(devices[2].pen_path.as_deref(), Some("b"));
    assert_eq!(devices[3].pen_path.as_deref(), Some("a"));
    pair_interfaces(&mut devices, |_| Some(1));
    assert_eq!(devices.len(), 2);
    let mut single = vec![endpoint("a", false), endpoint("pad", true)];
    pair_interfaces(&mut single, |_| {
        panic!("no container lookup for single model")
    });
    assert_eq!(single[1].pen_path.as_deref(), Some("a"));
}
/// One manual-reset cancellation event per reader. The atomic covers reads
/// satisfied synchronously, without adding a wait syscall to the ready path.
pub struct Stop {
    requested: AtomicBool,
    event: OwnedHandle,
}
impl Stop {
    pub fn new() -> Result<Self> {
        // SAFETY: unnamed manual-reset event. Transfer sole ownership to OwnedHandle.
        let raw = unsafe { CreateEventW(null(), 1, 0, null()) };
        if raw.is_null() {
            return Err(error());
        }
        Ok(Self {
            requested: AtomicBool::new(false),
            event: unsafe { OwnedHandle::from_raw_handle(raw) },
        })
    }
    pub fn request(&self) {
        if !self.requested.swap(true, Ordering::AcqRel) {
            // SAFETY: the worker and supervisor share ownership until after join.
            unsafe {
                SetEvent(self.event.as_raw_handle());
            }
        }
    }
    fn stopped(&self) -> bool {
        self.requested.load(Ordering::Acquire)
    }
}
pub fn run(
    found: &Found,
    model: &Model,
    enabled: bool,
    stop: &Stop,
    mut receive: impl FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let id = &found.id;
    let write =
        enabled && (!id.output_init_report.is_empty() || !id.feature_init_report.is_empty());
    let h = open(
        &found.path,
        if write {
            GENERIC_READ | GENERIC_WRITE
        } else {
            GENERIC_READ
        },
    )?;
    let ep = caps(&h, found.path.clone())?;
    if !id.matches(&ep, model, |i| indexed(&h, i)) {
        return Err("HID identity changed".into());
    }
    let event = Handle::event()?;
    if enabled {
        for &i in &id.initialization_strings {
            if stop.stopped() {
                return Ok(());
            }
            indexed(&h, i);
        }
        let delay = model
            .attributes
            .get("FeatureInitDelayMs")
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or_default()
            .min(1000);
        for data in &id.feature_init_report {
            let mut bytes = decode(data)?;
            if bytes.is_empty() {
                continue;
            }
            if bytes.len() > ep.feature as usize {
                return Err("FeatureReportByteLength".into());
            }
            bytes.resize(ep.feature as usize, 0);
            // SAFETY: wait on a live event; respect a stop during initialization.
            if delay > 0 {
                unsafe {
                    WaitForSingleObject(stop.event.as_raw_handle(), delay as u32);
                }
            }
            if stop.stopped() {
                return Ok(());
            }
            // SAFETY: validated feature size includes the report ID. Synchronous call.
            if unsafe { HidD_SetFeature(h.0, bytes.as_ptr().cast(), bytes.len() as u32) } == 0 {
                return Err(error());
            }
        }
        for data in &id.output_init_report {
            if stop.stopped() {
                return Ok(());
            }
            let mut bytes = decode(data)?;
            if bytes.is_empty() {
                continue;
            }
            if bytes.len() > ep.output as usize {
                return Err("OutputReportByteLength".into());
            }
            bytes.resize(ep.output as usize, 0);
            if transfer(&h, &event, &mut bytes, true, stop)? != bytes.len() {
                return Err("WriteFile".into());
            }
        }
    }
    let mut buf = vec![0; ep.input as usize];
    // SAFETY: increase only this I/O thread by a single scheduling level.
    unsafe {
        SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL);
    }
    while !stop.stopped() {
        let n = transfer(&h, &event, &mut buf, false, stop)?;
        if stop.stopped() {
            break;
        }
        if n == 0 {
            return Err("HID EOF".into());
        }
        if n != ep.input as usize {
            return Err("HID report length".into());
        }
        receive(&buf[..n])?;
    }
    Ok(())
}
fn transfer(h: &Handle, event: &Handle, buf: &mut [u8], write: bool, stop: &Stop) -> Result<usize> {
    // SAFETY: one request in flight per handle. The buffer, OVERLAPPED and event
    // remain live through completion, including cancellation and disconnect.
    unsafe {
        let mut ov = OVERLAPPED {
            hEvent: event.0,
            ..Default::default()
        };
        let mut n = 0;
        // ReadFile/WriteFile reset OVERLAPPED.hEvent on pending I/O.
        // Only one operation owns this manual-reset event at any time.
        let ok = if write {
            WriteFile(h.0, buf.as_ptr(), buf.len() as u32, &mut n, &mut ov)
        } else {
            ReadFile(h.0, buf.as_mut_ptr(), buf.len() as u32, &mut n, &mut ov)
        };
        if ok != 0 {
            return Ok(n as usize);
        }
        if GetLastError() != ERROR_IO_PENDING {
            return Err(error());
        }
        let events = [stop.event.as_raw_handle(), event.0];
        let result =
            WaitForMultipleObjects(2, events.as_ptr(), 0, if write { 2000 } else { INFINITE });
        if result == WAIT_OBJECT_0 + 1 {
            if GetOverlappedResult(h.0, &ov, &mut n, 0) != 0 {
                return Ok(n as usize);
            }
            // ERROR_IO_INCOMPLETE must not let the stack buffer escape a pending request.
            let code = GetLastError();
            if code == ERROR_IO_INCOMPLETE {
                CancelIoEx(h.0, &ov);
                GetOverlappedResult(h.0, &ov, &mut n, 1);
            }
            return Err(std::io::Error::from_raw_os_error(code as i32).to_string());
        }
        let failure = if result == WAIT_FAILED {
            Some(error())
        } else {
            None
        };
        // Cancellation is asynchronous. Always drain the exact operation, even
        // if it completed concurrently, before releasing the stack and buffer.
        CancelIoEx(h.0, &ov);
        GetOverlappedResult(h.0, &ov, &mut n, 1);
        if stop.stopped() {
            return Ok(0);
        }
        Err(failure.unwrap_or_else(|| "HID write timeout".into()))
    }
}
#[test]
fn enumerate_read_only() {
    let list = paths().unwrap();
    assert!(list.iter().all(|p| p.starts_with(r"\\?\")));
}

#[cfg(test)]
mod tests;
