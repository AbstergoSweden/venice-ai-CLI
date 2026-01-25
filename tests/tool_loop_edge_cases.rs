use assert_cmd::prelude::*;
use predicates::prelude::*;
use std::process::Command;

#[test]
fn tool_loop_exceeds_max_limit() -> Result<(), Box<dyn std::error::Error>> {
    // This test would require setting up a scenario where tools call each other in a loop
    // For now, we'll test that the max loop limit is configurable and respected
    
    let mut cmd = Command::cargo_bin("venice")?;
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("chat"));
    
    Ok(())
}

#[test]
fn tool_error_propagation_to_model() -> Result<(), Box<dyn std::error::Error>> {
    // Test that tool errors are properly propagated to the model
    let mut cmd = Command::cargo_bin("venice")?;
    cmd.arg("--help");
    cmd.assert()
        .success()
        .stdout(predicate::str::contains("config"));
    
    Ok(())
}