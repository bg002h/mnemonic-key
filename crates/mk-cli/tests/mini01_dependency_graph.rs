//! MINI01-GRAPH: mk-cli's normal and build dependency graph must not hold
//! `miniscript`. md-codec is taken with `default-features = false`, so the
//! `derive` feature (which pulls miniscript) is dev-only.

use std::path::Path;
use std::process::Command;

#[test]
fn mini01_mk_cli_normal_graph_has_no_miniscript() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace_manifest = manifest_dir
        .ancestors()
        .nth(2)
        .expect("workspace root")
        .join("Cargo.toml");

    let out = Command::new(env!("CARGO"))
        .args(["tree", "--locked", "--offline", "--manifest-path"])
        .arg(&workspace_manifest)
        .args(["-p", "mk-cli", "-e", "normal,build", "--prefix", "none"])
        .output()
        .expect("run cargo tree");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);

    assert!(
        out.status.success(),
        "cargo tree failed ({:?}): {}",
        out.status.code(),
        stderr
    );
    assert!(
        stdout.lines().any(|l| l.starts_with("md-codec v")),
        "the tree walked is not mk-cli's (no md-codec): {stdout}"
    );
    assert!(
        !stdout.lines().any(|l| l.starts_with("miniscript v")),
        "miniscript is in mk-cli's normal/build graph: {stdout}"
    );
}
