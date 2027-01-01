//! FIX_in_dash_stdin (§6j J1): `--in -` and `--from-md1-set -` read stdin.
//!
//! One test per RED row of `design/FIX_in_dash_stdin.md` §5. An `O` row is
//! today's positional form; its `R` row must equal it (stdout, stderr, exit).

use std::fs::{self, File};
use std::process::{Command, Output, Stdio};

use assert_cmd::cargo::CommandCargoExt;

/// BIP-32 test vector 1 master xpub.
const XPUB: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
/// `wsh(multi(2,@0,@1))` with keys; `@0` is [`POLICY_XPUB`].
const MD1: &str = concat!(
    "md1ps5ss3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sg8ujjpvj8vjsdd",
    "
",
    "md1ps5ss3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes9lww0utxdwn8q",
    "
",
    "md1ps5ss3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqndn6jp35lg09y",
    "
",
    "md1ps5ss3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9q79j4slhxp3rhg",
    "
",
    "md1ps5ss3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfytcxvah29jql"
);
const POLICY_XPUB: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
const GAP: &str = "error: --from-md1-set stdin: no md1 strings found (every line that does not start with `md1` is skipped, so check the path and that the file holds `md encode` output)\n";

fn mk(dir: &std::path::Path) -> Command {
    let mut c = Command::cargo_bin("mk").expect("mk binary");
    c.current_dir(dir);
    c
}

/// A fresh directory holding `card.txt` (the §6j fixture).
fn fixture() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let o = mk(d.path())
        .args([
            "encode",
            "--xpub",
            XPUB,
            "--origin-fingerprint",
            "3442193e",
            "--origin-path",
            "m",
            "--tie",
            "deadbeef",
        ])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0));
    fs::write(d.path().join("card.txt"), &o.stdout).unwrap();
    d
}

fn run(d: &std::path::Path, args: &[&str], stdin: &str) -> Output {
    let mut c = mk(d);
    c.args(args);
    c.stdin(match stdin {
        "" => Stdio::null(),
        f => Stdio::from(File::open(d.join(f)).unwrap()),
    });
    c.output().unwrap()
}

fn same(a: &Output, b: &Output) {
    assert_eq!(a.status.code(), b.status.code());
    assert_eq!(
        String::from_utf8_lossy(&a.stdout),
        String::from_utf8_lossy(&b.stdout)
    );
    assert_eq!(
        String::from_utf8_lossy(&a.stderr),
        String::from_utf8_lossy(&b.stderr)
    );
}

/// R row equals its O row, and (where `code` is given) has that exit.
fn pair(r: &[&str], o: &[&str], code: i32) {
    let d = fixture();
    let ro = run(d.path(), r, "card.txt");
    let oo = run(d.path(), o, "card.txt");
    assert_eq!(oo.status.code(), Some(code), "O row baseline");
    same(&ro, &oo);
}

#[test]
fn in_dash_r1_decode_reads_stdin() {
    pair(&["decode", "--in", "-"], &["decode", "-"], 0);
}

#[test]
fn in_dash_r2_inspect_reads_stdin() {
    pair(&["inspect", "--in", "-"], &["inspect", "-"], 0);
}

#[test]
fn in_dash_r3_verify_reads_stdin() {
    pair(&["verify", "--in", "-"], &["verify", "-"], 0);
}

#[test]
fn in_dash_r4_address_reads_stdin() {
    pair(&["address", "--in", "-"], &["address", "-"], 2);
}

#[test]
fn in_dash_r5_derive_reads_stdin() {
    pair(
        &["derive", "--index", "0", "--in", "-"],
        &["derive", "--index", "0", "-"],
        0,
    );
}

#[test]
fn in_dash_r6_repair_reads_stdin() {
    pair(&["repair", "--in", "-"], &["repair", "-"], 0);
}

#[test]
fn in_dash_r7_in_dash_and_dash_read_once() {
    // FIX_stdio_contract D1 (§6j J2): a second `-` is refused before any read.
    let d = fixture();
    let r = run(d.path(), &["decode", "--in", "-", "-"], "card.txt");
    assert_eq!(r.status.code(), Some(64));
    assert_eq!(String::from_utf8_lossy(&r.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&r.stderr),
        "error: --in and the first positional both read stdin, and stdin can be read once. Give `-` once.\n"
    );
}

#[test]
fn in_dash_r8_empty_stdin_text() {
    let d = tempfile::tempdir().unwrap();
    let r = run(d.path(), &["decode", "--in", "-"], "");
    let o = run(d.path(), &["decode", "-"], "");
    assert_eq!(o.status.code(), Some(2));
    same(&r, &o);
    assert_eq!(
        String::from_utf8_lossy(&r.stderr),
        "error: expected at least one mk1 string (positional, via --in FILE, or via stdin with '-')\n"
    );
}

#[test]
fn in_dash_r9_dot_slash_dash_is_a_file() {
    let d = fixture();
    fs::copy(d.path().join("card.txt"), d.path().join("-")).unwrap();
    let r = run(d.path(), &["decode", "--in", "./-"], "");
    let o = run(d.path(), &["decode", "--in", "card.txt"], "");
    assert_eq!(r.status.code(), Some(0));
    same(&r, &o);
}

fn encode_base() -> Vec<&'static str> {
    vec![
        "encode",
        "--xpub",
        XPUB,
        "--origin-fingerprint",
        "3442193e",
        "--origin-path",
        "m",
    ]
}

fn policy_base() -> Vec<&'static str> {
    vec![
        "encode",
        "--xpub",
        POLICY_XPUB,
        "--origin-fingerprint",
        "73c5da0a",
        "--origin-path",
        "m/48'/0'/0'/2'",
    ]
}

#[test]
fn in_dash_r10_from_md1_set_reads_stdin() {
    let d = tempfile::tempdir().unwrap();
    fs::write(d.path().join("m.txt"), format!("{MD1}\n")).unwrap();
    let mut r = policy_base();
    r.extend(["--from-md1-set", "-"]);
    let mut o = policy_base();
    o.extend(["--from-md1-set", "m.txt"]);
    let ro = run(d.path(), &r, "m.txt");
    let oo = run(d.path(), &o, "");
    assert_eq!(oo.status.code(), Some(0));
    same(&ro, &oo);
    assert_eq!(String::from_utf8_lossy(&ro.stdout).lines().count(), 2);
}

#[test]
fn in_dash_r11_from_md1_set_empty_stdin_names_stdin() {
    let d = tempfile::tempdir().unwrap();
    let mut r = encode_base();
    r.extend(["--from-md1-set", "-"]);
    let o = run(d.path(), &r, "");
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
    assert_eq!(String::from_utf8_lossy(&o.stderr), GAP);
}

#[test]
// Unix only: io-lib's same_file cannot identify a redirected standard stream on Windows, so the refusal does not exist there.
#[cfg(unix)]
fn in_dash_r12_md1_set_dash_is_stdin_endpoint() {
    let d = tempfile::tempdir().unwrap();
    let m = d.path().join("m.txt");
    fs::write(&m, format!("{MD1}\n")).unwrap();
    let mut a = encode_base();
    a.extend(["--from-md1-set", "-"]);
    let o = mk(d.path())
        .args(&a)
        .stdin(Stdio::from(File::open(&m).unwrap()))
        .stdout(Stdio::from(
            fs::OpenOptions::new().append(true).open(&m).unwrap(),
        ))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(8));
    assert_eq!(
        String::from_utf8_lossy(&o.stderr),
        "error: standard output is the same file as standard input (--from-md1-set -), so the output would go into the file mk reads its input from. A > redirect empties that file before mk starts, so check that it still holds what you expect. Write to a new name.\n"
    );
    assert_eq!(fs::read_to_string(&m).unwrap(), format!("{MD1}\n"));
}

#[test]
fn in_dash_r13_help_names_dash() {
    let d = tempfile::tempdir().unwrap();
    for v in [
        "decode", "inspect", "verify", "address", "derive", "repair", "encode",
    ] {
        let o = run(d.path(), &[v, "--help"], "");
        assert!(o.status.success(), "{v} --help");
        let n = String::from_utf8_lossy(&o.stdout)
            .lines()
            .filter(|l| l.contains("a file named `-` is `./-`"))
            .count();
        // Encode documents both --out and its input, and verify --from-md1-set and --in. Pin each verb separately.
        assert_eq!(
            n,
            if ["encode", "verify"].contains(&v) {
                2
            } else {
                1
            },
            "{v} --help"
        );
    }
}
