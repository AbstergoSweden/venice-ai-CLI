use assert_cmd::Command;

#[test]
fn help_works() {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_venice"));
    cmd.arg("--help").assert().success();
}
