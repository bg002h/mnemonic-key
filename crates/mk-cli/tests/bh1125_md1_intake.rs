//! Bug hunt 2026-11-25, mk#3 and mk#1 — md1 intake through md-codec.
//!
//! mk#3: md-codec 0.42.0 truncated a non-ASCII character to a byte, so `ű`
//! (U+0171) read as `q` and an md1 the sibling `md` refused was accepted on
//! `--from-md1`, `--from-md1-set` and `mk verify --from-md1`. A non-ASCII
//! character in an md1 string is refused (exit 2).
//!
//! mk#1: a card of a version this release does not read (here 8) is refused
//! with the version sentence (T1).

use std::process::{Command, Output};

use assert_cmd::cargo::CommandCargoExt;

const X: &str = "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a";
/// Keyless `wpkh` template.
const TPL: &str = "md1pqqgqpssfl2l33x0yhyr7";
/// `TPL` with a `q` replaced by U+0171 and a `3` by U+0233 (truncate to q / 3).
const TPL_U0171: &str = "md1p\u{0171}qgqpssfl2l33x0yhyr7";
const TPL_U0233: &str = "md1pqqgqpssfl2l3\u{0233}x0yhyr7";
/// descriptor-mnemonic vector `liana_taproot.phrase.txt`: wire version 8.
const LIANA_V8: &str = "md1gzfdsssj5qqcreqygvtam2lm5fenw4v";

fn mk() -> Command {
    Command::cargo_bin("mk").expect("mk binary")
}

fn desc(o: &Output) -> String {
    format!(
        "code={:?} stdout={:?} stderr={:?}",
        o.status.code(),
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

fn encode_from_md1(md1: &str) -> Output {
    mk().args([
        "encode",
        "--xpub",
        X,
        "--origin-path",
        "m/84'/0'/0'",
        "--origin-fingerprint",
        "73c5da0a",
        "--from-md1",
        md1,
    ])
    .output()
    .unwrap()
}

#[test]
fn ascii_template_is_read() {
    let o = encode_from_md1(TPL);
    assert_eq!(o.status.code(), Some(2), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("holds no key for @0"), "{err}");
}

#[test]
fn non_ascii_md1_is_refused_on_from_md1() {
    for md1 in [TPL_U0171, TPL_U0233] {
        let o = encode_from_md1(md1);
        assert_eq!(o.status.code(), Some(2), "{md1}: {}", desc(&o));
        assert!(o.stdout.is_empty(), "{}", desc(&o));
        assert!(
            String::from_utf8_lossy(&o.stderr).contains("not in codex32 alphabet"),
            "{}",
            desc(&o)
        );
    }
}

#[test]
fn non_ascii_md1_is_refused_on_from_md1_set() {
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("set.md1");
    std::fs::write(&p, format!("{TPL_U0171}\n")).unwrap();
    let o = mk()
        .args([
            "encode",
            "--xpub",
            X,
            "--origin-path",
            "m/84'/0'/0'",
            "--origin-fingerprint",
            "73c5da0a",
            "--from-md1-set",
            p.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", desc(&o));
    assert!(o.stdout.is_empty(), "{}", desc(&o));
}

#[test]
fn non_ascii_md1_is_refused_on_verify() {
    let card = mk()
        .args(["encode", "--xpub", X, "--origin-path", "m/84'/0'/0'"])
        .args(["--privacy-preserving", "--untied"])
        .output()
        .unwrap();
    assert_eq!(card.status.code(), Some(0), "{}", desc(&card));
    let d = tempfile::tempdir().unwrap();
    let p = d.path().join("card.txt");
    std::fs::write(&p, &card.stdout).unwrap();
    let ok = mk()
        .args(["verify", "--in", p.to_str().unwrap(), "--from-md1", TPL])
        .output()
        .unwrap();
    assert!(desc(&ok).contains("holds no key for @0"), "{}", desc(&ok));
    let o = mk()
        .args([
            "verify",
            "--in",
            p.to_str().unwrap(),
            "--from-md1",
            TPL_U0171,
        ])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2), "{}", desc(&o));
    assert!(o.stdout.is_empty(), "{}", desc(&o));
    assert!(desc(&o).contains("not in codex32 alphabet"), "{}", desc(&o));
}

#[test]
fn wire_version_8_names_the_supported_version() {
    let o = encode_from_md1(LIANA_V8);
    assert_eq!(o.status.code(), Some(2), "{}", desc(&o));
    assert_eq!(
        String::from_utf8_lossy(&o.stderr),
        "error: md1 input rejected: md1 version 8 is not one this release reads (it reads 1)\n",
        "{}",
        desc(&o)
    );
}
