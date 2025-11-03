//! purpose: test that the cli works properly with real sample projects
//! params: none
//! args: none
//! raise: none
//! returns: test results

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::PathBuf;

/// purpose: get the path to the small test project
/// params: none
/// args: none
/// raise: none
/// returns: path to test fixture
fn small_project_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/small_project")
}

/// purpose: get the path to the big test project
/// params: none
/// args: none
/// raise: none
/// returns: path to test fixture
fn big_project_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/samples/big_project")
}

#[test]
fn test_analyze_small_project() {
    let mut cmd = Command::cargo_bin("cargo-dep-insight").unwrap();
    cmd.arg("dep-insight")
        .arg("analyze")
        .arg(small_project_path())
        .arg("--no-color");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Dependency Overview"))
        .stdout(predicate::str::contains("Total Dependencies:"));
}

#[test]
fn test_analyze_json_output() {
    let mut cmd = Command::cargo_bin("cargo-dep-insight").unwrap();
    cmd.arg("dep-insight")
        .arg("analyze")
        .arg(small_project_path())
        .arg("--json")
        .arg("-"); // stdout

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("schema_version"))
        .stdout(predicate::str::contains("summary"));
}

#[test]
fn test_duplicates_command() {
    let mut cmd = Command::cargo_bin("cargo-dep-insight").unwrap();
    cmd.arg("dep-insight")
        .arg("duplicates")
        .arg(big_project_path());

    cmd.assert().success();
    // might or might not have duplicates depending on resolution
}

#[test]
fn test_tree_command() {
    let mut cmd = Command::cargo_bin("cargo-dep-insight").unwrap();
    cmd.arg("dep-insight")
        .arg("tree")
        .arg(small_project_path())
        .arg("--ascii");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Dependency Tree"));
}

#[test]
fn test_config_validate() {
    use std::io::Write;
    use tempfile::NamedTempFile;

    let mut temp_config = NamedTempFile::new().unwrap();
    writeln!(temp_config, "[output]\ncolor = true\nmax_heavy = 10").unwrap();

    let mut cmd = Command::cargo_bin("cargo-dep-insight").unwrap();
    cmd.arg("dep-insight")
        .arg("config")
        .arg("validate")
        .arg(temp_config.path());

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("valid"));
}

#[test]
fn test_help_output() {
    let mut cmd = Command::cargo_bin("cargo-dep-insight").unwrap();
    cmd.arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("analyze dependencies"));
}

#[test]
fn test_invalid_path_error() {
    let mut cmd = Command::cargo_bin("cargo-dep-insight").unwrap();
    cmd.arg("dep-insight")
        .arg("analyze")
        .arg("/nonexistent/path/to/project");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("error"));
}
