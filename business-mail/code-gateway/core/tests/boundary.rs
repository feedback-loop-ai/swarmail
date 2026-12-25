//! G-13: the core reaches no other crate. G-14: no crate but a test can reach the open authority.

use std::path::Path;
use std::process::Command;

fn tree(package: &str, edges: &str) -> Vec<String> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let output = Command::new(env!("CARGO"))
        .args(["tree", "--offline", "--locked", "--prefix", "none"])
        .args(["--target", "all", "--all-features", "--format", "{p}"])
        .args(["--package", package, "--edges", edges])
        .current_dir(workspace)
        .output()
        .expect("cargo runs");
    let error = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "cargo tree failed: {error}");
    let lines = String::from_utf8(output.stdout).expect("text");
    let names = lines.lines().filter_map(|line| line.split(' ').next());
    names.map(String::from).collect()
}

#[test]
fn the_core_depends_on_no_other_crate() {
    assert_eq!(
        tree("code-gateway-core", "normal,build"),
        ["code-gateway-core"]
    );
}

/// The adapter of the authority alone knows Handfest, and the adapter of the mailbox alone has a client.
#[test]
fn each_product_is_behind_its_one_adapter() {
    let reaches = |package, wanted: &str| {
        let names = tree(package, "normal,build");
        names.iter().any(|name| name.starts_with(wanted))
    };
    let (authority, mailbox) = (
        "code-gateway-authority-handfest",
        "code-gateway-mailbox-swarmail",
    );
    assert!(reaches(authority, "handfest-") && !reaches(authority, "reqwest"));
    assert!(reaches(mailbox, "reqwest") && !reaches(mailbox, "handfest-"));
}

/// The authority that permits without checking, and the test kit, are in no program.
#[test]
fn the_program_holds_nothing_that_is_for_tests() {
    let names = tree("code-gateway", "normal,build");
    assert!(names.iter().any(|name| name == "code-gateway-core"));
    for test_code in ["code-gateway-contract", "code-gateway-testkit"] {
        assert!(!names.iter().any(|name| name == test_code), "{test_code}");
    }
}

#[test]
fn the_check_would_see_a_dependency() {
    let names = tree("code-gateway-core", "all");
    assert!(names.iter().any(|name| name == "code-gateway-contract"));
}
