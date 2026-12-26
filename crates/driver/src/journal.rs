//! Control-plane events only. HID readers never hold a logger or a file.
use serde::{Deserialize, Serialize};
use std::{
    collections::VecDeque,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc::{self, SyncSender},
    },
    thread,
    time::SystemTime,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Off,
    Error,
    #[default]
    Info,
    Debug,
}

const LIMIT: u64 = 512 * 1024;
const ROW: usize = 512;
pub struct Journal {
    pub recent: VecDeque<String>,
    tx: Option<SyncSender<String>>,
    writer: Option<thread::JoinHandle<()>>,
    dropped: u64,
    failures: Arc<AtomicU64>,
}
impl Journal {
    pub fn new(dir: &Path) -> Self {
        let (tx, rx) = mpsc::sync_channel::<String>(128);
        let failures = Arc::<AtomicU64>::default();
        let count = failures.clone();
        let root = dir.to_owned();
        let writer = thread::Builder::new()
            .name("Tabbi log".into())
            .spawn(move || {
                let mut buffer = Vec::with_capacity(16 * 1024);
                while let Ok(first) = rx.recv() {
                    buffer.clear();
                    buffer.extend_from_slice(first.as_bytes());
                    buffer.push(b'\n');
                    for line in rx.try_iter().take(15) {
                        buffer.extend_from_slice(line.as_bytes());
                        buffer.push(b'\n');
                    }
                    if append(&root, &buffer, LIMIT).is_err() {
                        count.fetch_add(
                            buffer.iter().filter(|b| **b == b'\n').count() as u64,
                            Ordering::Relaxed,
                        );
                    }
                }
            })
            .ok();
        Self {
            recent: VecDeque::with_capacity(64),
            tx: Some(tx),
            writer,
            dropped: 0,
            failures,
        }
    }
    pub fn count(&self) -> u64 {
        self.dropped + self.failures.load(Ordering::Relaxed)
    }
    pub fn push(&mut self, level: Level, message: &str) {
        if level == Level::Off {
            return;
        }
        let ts = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let mut line = format!("{ts} {level:?} ");
        for c in message.chars().take(ROW) {
            if line.len() + c.len_utf8() > ROW {
                break;
            }
            line.push(if c.is_control() { ' ' } else { c });
        }
        if self
            .tx
            .as_ref()
            .is_none_or(|tx| tx.try_send(line.clone()).is_err())
        {
            self.dropped += 1;
        }
        if self.recent.len() == 64 {
            self.recent.pop_front();
        }
        self.recent.push_back(line);
    }
}
impl Drop for Journal {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}
fn append(dir: &Path, bytes: &[u8], limit: u64) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = dir.join("Tabbi.log");
    if fs::metadata(&path).is_ok_and(|m| m.len() + bytes.len() as u64 > limit) {
        fs::rename(&path, dir.join("Tabbi.previous.log"))?;
    }
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?
        .write_all(bytes)
}
#[test]
fn bounded_and_rotating() {
    let root = std::env::temp_dir().join(format!("tabbi-log-{}", std::process::id()));
    append(&root, b"123", 4).unwrap();
    append(&root, b"45", 4).unwrap();
    assert_eq!(fs::read(root.join("Tabbi.previous.log")).unwrap(), b"123");
    let mut log = Journal::new(&root);
    log.push(Level::Off, "off");
    assert!(log.recent.is_empty());
    let (tx, _rx) = mpsc::sync_channel(1);
    log.tx = Some(tx);
    for _ in 0..100 {
        log.push(Level::Info, &"Перо\n".repeat(200))
    }
    assert_eq!(log.recent.len(), 64);
    assert_eq!(log.count(), 99);
    assert!(
        log.recent
            .iter()
            .all(|l| l.len() <= ROW && !l.contains('\n'))
    );
    drop(log);
    let mut log = Journal::new(&root);
    log.push(Level::Error, "last");
    drop(log);
    assert!(
        fs::read_to_string(root.join("Tabbi.log"))
            .unwrap()
            .ends_with("Error last\n")
    );
    fs::remove_dir_all(root).unwrap();
}
