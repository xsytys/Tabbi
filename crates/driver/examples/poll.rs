//! Run via scripts/measure.ps1 in an isolated portable directory. Only reads status.
use serde_json::json;
use tabbi::ipc;
fn main() {
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut query = json!({"cmd":"status"});
    let first = ipc::request(&query).unwrap();
    assert_eq!(first["data"]["config"]["enabled"], false);
    let full_size = serde_json::to_vec(&first).unwrap().len();
    query["revision"] = first["data"]["revision"].clone();
    let mut size = 0;
    for i in 0..n {
        let reply = ipc::request(&query).unwrap();
        assert_eq!(reply["ok"], true);
        assert_eq!(reply["data"]["revision"], query["revision"]);
        if i == 0 {
            size = serde_json::to_vec(&reply).unwrap().len()
        }
    }
    println!("{full_size} {size}");
}
