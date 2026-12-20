use std::process::Command;

#[test]
fn printed_example_still_fails_in_node() {
    let demo = Command::new(env!("CARGO_BIN_EXE_repro"))
        .arg("demo")
        .output()
        .unwrap();
    assert!(
        demo.status.success(),
        "{}",
        String::from_utf8_lossy(&demo.stderr)
    );
    let reduced = String::from_utf8(demo.stdout).unwrap();
    assert!(reduced.lines().count() < include_str!("../examples/checkout.cjs").lines().count());
    let replay = Command::new("node")
        .args(["--input-type=commonjs", "--eval", &reduced])
        .output()
        .unwrap();
    let error = String::from_utf8_lossy(&replay.stderr);
    assert_eq!(replay.status.code(), Some(1));
    assert!(error.contains("TypeError: Cannot read properties of undefined (reading 'code')"));
    assert!(error.contains("at formatCoupon ("));
}
