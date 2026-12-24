//! A `#` line must not swallow a string that follows a bare CR.
use assert_cmd::Command;

#[test]
fn a_comment_ends_at_a_bare_cr() {
    let mk = || Command::cargo_bin("mk").unwrap();
    let o = mk()
        .args([
            "encode",
            "--xpub",
            "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a",
            "--privacy-preserving",
            "--origin-path",
            "m/84'/0'/0'",
            "--policy-id-stub",
            "deadbeef",
        ])
        .output()
        .unwrap();
    let card = String::from_utf8(o.stdout).unwrap();
    let out = mk()
        .args(["decode", "-"])
        .write_stdin(format!("# chunk 1\r{card}"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
