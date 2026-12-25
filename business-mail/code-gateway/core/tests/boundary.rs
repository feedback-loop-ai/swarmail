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

#[test]
fn the_check_would_see_a_dependency() {
    let names = tree("code-gateway-core", "all");
    assert!(names.iter().any(|name| name == "code-gateway-contract"));
}
