//! Deterministic stateful fuzzing. No driver, FFI or system output.
use tabbi_protocols::{Parser, extended::ExtendedParser};
#[test]
fn arbitrary_reports_are_bounded_and_deterministic() {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut random = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut bytes = [0u8; 4096];
    for name in Parser::names() {
        let mut a = Parser::new(name).unwrap();
        let mut b = Parser::new(name).unwrap();
        let mut x = ExtendedParser::new(name).unwrap();
        let mut y = ExtendedParser::new(name).unwrap();
        for i in 0..2048 {
            let len = match i % 64 {
                62 => 4096,
                63 => random() as usize % 4096,
                n => n,
            };
            for v in bytes[..len].iter_mut() {
                *v = random() as u8;
            }
            bytes[0] = [0, 1, 2, 3, 7, 8, 16, 0x80, 0xff, random() as u8][i % 10];
            let buf = &bytes[..len];
            assert_eq!(a.parse(buf), b.parse(buf), "{name} {i}");
            assert_eq!(x.parse(buf), y.parse(buf), "{name} {i}");
        }
    }
}
