use tabbi_sdk::{API, Plugin, Step};
fn main() {
    let p = Plugin {
        api: API,
        id: "steady".into(),
        version: 1,
        steps: vec![Step::Snap(0.03), Step::Damp(0.25), Step::Power(1.15)],
    };
    println!("{}", p.encode().unwrap())
}
