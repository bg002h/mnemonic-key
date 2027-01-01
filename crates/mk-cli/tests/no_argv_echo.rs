//! **`mk` never prints back the text of an argument it could not use**
//! (architect tools-clap-echo-1208; secret row mk-clap-error-argv-echo-class).
//!
//! A phrase or a card typed in the wrong slot reached clap, which printed it
//! back in its error, or the codec, a value check or a file reader, which
//! printed it as an HRP, a value or a path. These rows close the CLASS at its
//! source: a parse error names an argument by its position and the flag by
//! its declared name (MKE-W1), a file is named by its flag (MKE-W2), a value
//! parser's reason is kept only when it does not quote the value (MKE-W3),
//! and a value `mk` rejects is "(not echoed)" (MKE-W4).
//!
//! Out of these rows by ruling: a file `mk` has just written is named as typed
//! (`vectors`' `wrote … to <DIR>`), and a value that has already parsed as
//! its public type (an xpub, a derivation path) is shown in a later check.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Public fixtures: the mk vector card and its xpub (BIP-32 test data).
const K1: &str = "mk1ppzg69pqpcq3zg3ngj4thnxaq5zg3vs7zqsrqqdt4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4w46h2at4vp3k5dvuamw3zatjhuw";
const X: &str = "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc";

fn mk() -> PathBuf {
    assert_cmd::cargo::cargo_bin("mk")
}

struct Run {
    rc: Option<i32>,
    text: String,
    stderr: String,
}

fn run_in(dir: &Path, args: &[String]) -> Run {
    let o = Command::new(mk())
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .output()
        .expect("mk should run");
    let stderr = String::from_utf8_lossy(&o.stderr).into_owned();
    Run {
        rc: o.status.code(),
        text: format!("{}{stderr}", String::from_utf8_lossy(&o.stdout)),
        stderr,
    }
}

/// Whether `text` holds `t`, or (for 12 or more characters) any 12 characters
/// of it in a row, ignoring case.
fn echoes(text: &str, t: &str) -> bool {
    let text = text.to_lowercase();
    let t: Vec<char> = t.to_lowercase().chars().collect();
    if t.len() < 12 {
        return text.contains(&t.iter().collect::<String>());
    }
    t.windows(12)
        .any(|w| text.contains(&w.iter().collect::<String>()))
}

/// Every argv slot a rejected argument can sit in, with `{T}` the argument,
/// `{K}` the card and `{X}` its xpub. Each one fails: clap rejects it, the
/// codec or a value check refuses it, a reader cannot open it, or a writer
/// cannot create it.
const SLOTS: &[&str] = &[
    "{T}",
    "help {T}",
    "--{T}",
    "encode --{T}",
    "encode --separator {T}",
    "decode {T}",
    "decode {T} --json",
    "inspect {T}",
    "verify {T}",
    "repair {T}",
    "decode --in {T}",
    "decode --in nodir/{T} --json",
    "inspect --in {T}",
    "address --in {T}",
    "address {K} --range {T}",
    "address {K} --count {T}",
    "address {K} --network {T}",
    "derive {K} --path {T}",
    "derive {K} --index {T}",
    "encode --keys {T}",
    "encode --xpub {T} --origin-fingerprint aabbccdd --origin-path m/48'/0'/0'/2' --tie 11223344",
    "encode --xpub {X} --origin-fingerprint {T} --origin-path m/48'/0'/0'/2' --tie 11223344",
    "encode --xpub {X} --origin-fingerprint aabbccdd --origin-path {T} --tie 11223344",
    "encode --xpub {X} --origin-fingerprint aabbccdd --origin-path m/48'/0'/0'/2' --tie {T}",
    "encode --xpub {X} --origin-fingerprint aabbccdd --origin-path m/48'/0'/0'/2' --tie 11223344 --chunk-set-id {T}",
    "encode --xpub {X} --origin-fingerprint aabbccdd --origin-path m/48'/0'/0'/2' --tie 11223344 --out nodir/{T}",
    "encode --xpub {X} --origin-fingerprint aabbccdd --origin-path m/48'/0'/0'/2' --from-md1-set {T}",
    "encode --xpub {X} --origin-fingerprint aabbccdd --origin-path m/48'/0'/0'/2' --from-md1 {T}",
];

/// Run every slot with `t`; return the rows that echoed it, or that exited 0
/// or wrote a file (each slot fails, and fails closed).
fn bad_rows(t: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for slot in SLOTS {
        let dir = tempfile::tempdir().unwrap();
        let args: Vec<String> = slot
            .split(' ')
            .map(|w| w.replace("{T}", t).replace("{K}", K1).replace("{X}", X))
            .collect();
        let r = run_in(dir.path(), &args);
        let wrote: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        if echoes(&r.text, t) || r.rc == Some(0) || !wrote.is_empty() {
            bad.push(format!(
                "mk {slot} with T = {t:?}: rc {:?}, echoed {}, wrote {wrote:?}: {}",
                r.rc,
                echoes(&r.text, t),
                r.stderr.lines().next().unwrap_or("")
            ));
        }
    }
    bad
}

/// Phrase-shaped forms (public BIP-39 words): the phrase itself, two words
/// off the list, glued words in two cases, words cut below four letters, and
/// hyphen-joined words with two off.
fn phrase_forms() -> [&'static str; 6] {
    [
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
        "abnadon abandon abandon abandon abandon abandn abandon abandon abandon abandon abandon about",
        "abandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabandonabout",
        "AbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbandonAbout",
        "aba aba aba aba aba aba aba aba aba aba aba abo",
        "abandon-abandon-abandon-abandon-abandon-abandn-abandon-abandon-abandon-abandon-abndon-about",
    ]
}

#[test]
fn phrase_shaped_arguments_are_never_printed_back_in_any_slot() {
    let mut bad = Vec::new();
    let mut rows = 0;
    for t in phrase_forms() {
        bad.extend(bad_rows(t));
        rows += SLOTS.len();
    }
    assert_eq!(rows, 6 * SLOTS.len());
    assert!(
        bad.is_empty(),
        "{} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

/// The property, over tokens nothing classifies: letters, digits, spaces and
/// punctuation from a fixed xorshift stream (seed printed on failure), every
/// one of them in every slot.
#[test]
fn no_argument_mk_rejects_is_printed_back() {
    const SEED: u64 = 0x1208_c1a9_ec42;
    const ALPHABET: &[u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789     .,_+:@%^";
    let mut x = SEED;
    let mut next = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut bad = Vec::new();
    let mut rows = 0;
    for _ in 0..24 {
        let n = 12 + (next() % 40) as usize;
        let body: String = (0..n)
            .map(|_| ALPHABET[(next() % ALPHABET.len() as u64) as usize] as char)
            .collect();
        // `zq` first and `q` last: never a flag's dash, never edge whitespace.
        let t = format!("zq{}q", body.trim());
        bad.extend(bad_rows(&t));
        rows += SLOTS.len();
    }
    assert_eq!(rows, 24 * SLOTS.len());
    assert!(
        bad.is_empty(),
        "seed {SEED:#x}: {} of {rows} rows:\n{}",
        bad.len(),
        bad.join("\n")
    );
}

fn args(s: &[&str]) -> Vec<String> {
    s.iter().map(|a| (*a).to_string()).collect()
}

const FOOTER: &str = "\nFor more information, try '--help'.\n";

/// What the IO library says before it writes a file on a system that is not Unix, where it cannot
/// make the file owner-only; empty on Unix.
fn lib_warning() -> &'static str {
    if cfg!(unix) {
        ""
    } else {
        "Warning: owner-only file permissions cannot be enforced here. Use a private destination.\n"
    }
}

/// MKE-W1..W4, exact: the kind, the position (`mk` is 0), the declared names,
/// clap's usage line and footer; a file named by its flag; a fixed reason
/// kept; a rejected value not echoed.
/// A missing argument keeps clap's own text: it names only the grammar.
#[test]
fn an_error_names_the_position_or_the_flag_and_never_the_text() {
    let dir = tempfile::tempdir().unwrap();
    let phrase = "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
    let rows: Vec<(Vec<String>, i32, String)> = vec![
        (
            args(&["zqhunter2abandon"]),
            64,
            format!("error: unrecognized subcommand at position 1 (not echoed)\n\nUsage: mk <COMMAND>\n{FOOTER}"),
        ),
        (
            args(&["decod"]),
            64,
            format!("error: unrecognized subcommand at position 1 (not echoed)\n\n  tip: some similar subcommands exist: 'encode', 'decode'\n\nUsage: mk <COMMAND>\n{FOOTER}"),
        ),
        (
            args(&["decode", phrase]),
            2,
            "error: invalid HRP (not echoed); an mk1 string starts with mk1\n".to_string(),
        ),
        (
            args(&["encode", "--separator", "zqhunter2"]),
            64,
            format!("error: invalid value for '--separator <SEPARATOR>' at position 3 (not echoed): invalid separator; expected `space` (or the literal \" \") -- display grouping is whitespace-only\n{FOOTER}"),
        ),
        (
            args(&["address", K1, "--range", "zqhunter2"]),
            64,
            "error: --range value (not echoed); want `A,B`\n".to_string(),
        ),
        (
            args(&["derive", K1, "--path", "m/zqhunter2"]),
            64,
            "error: --path invalid derivation path (not echoed); write it as m/0/5\n".to_string(),
        ),
        (
            args(&["decode", "--in", "zqhunter2.txt"]),
            32,
            "error: io error: the --in file: No such file or directory (os error 2)\n".to_string(),
        ),
        (
            args(&[
                "encode", "--xpub", X, "--origin-fingerprint", "aabbccdd", "--origin-path",
                "m/48'/0'/0'/2'", "--tie", "11223344", "--out", "nodir/zqhunter2",
            ]),
            32,
            "mk: cannot write the output: the --out file: No such file or directory (os error 2). Nothing was written.\n".to_string(),
        ),
        (
            args(&["vectors", "--out", "dd", "dd"]),
            64,
            format!("error: unexpected argument at position 4 (not echoed)\n\nUsage: mk vectors [OPTIONS]\n{FOOTER}"),
        ),
        (
            args(&["help", "decode", "decode"]),
            64,
            format!("error: unrecognized subcommand at position 3 (not echoed)\n\nUsage: mk decode [OPTIONS] [MK1_STRINGS]...\n{FOOTER}"),
        ),
        (
            args(&[
                "encode", "--xpub", X, "--origin-fingerprint", "aabbccdd", "--origin-path",
                "m/48'/0'/0'/2'", "--tie", "11223344", X,
            ]),
            64,
            format!("error: unexpected argument at position 10 (not echoed)\n\nUsage: mk encode [OPTIONS]\n{FOOTER}"),
        ),
        (
            args(&["address", K1, "--range", "0,zqhunter2"]),
            64,
            "error: --range end (not echoed): invalid digit found in string\n".to_string(),
        ),
        (
            args(&[
                "encode", "--xpub", X, "--origin-fingerprint", "aabbccdd", "--origin-path",
                "m/48'/0'/0'/2'", "--tie", "aabbccddeeff",
            ]),
            2,
            "error: --tie: expected 4 bytes (8 hex chars), got 6 bytes\n".to_string(),
        ),
        (
            args(&[
                "encode", "--xpub", X, "--origin-fingerprint", "aabbccdd", "--origin-path",
                "m/48'/0'/0'/2'", "--tie", "11223344", "--chunk-set-id", "fffffff",
            ]),
            2,
            "error: --chunk-set-id: the value (not echoed) exceeds the 20-bit field (max 0xfffff)\n".to_string(),
        ),
        (
            args(&["encode", "--keys", "zqhunter2.txt", "--tie", "11223344"]),
            32,
            "error: io error: the --keys file: No such file or directory (os error 2)\n".to_string(),
        ),
        (
            args(&["encode", "--in", "zqhunter2.txt", "--tie", "11223344"]),
            32,
            "error: io error: the --in file: No such file or directory (os error 2)\n".to_string(),
        ),
        (
            args(&["derive"]),
            64,
            format!("error: the following required arguments were not provided:\n  <--path <PATH>|--index <INDEX>>\n\nUsage: mk derive <--path <PATH>|--index <INDEX>> [MK1_STRINGS]...\n{FOOTER}"),
        ),
    ];
    for (a, rc, want) in rows {
        let r = run_in(dir.path(), &a);
        assert_eq!(r.rc, Some(rc), "mk {a:?}: {}", r.stderr);
        // Windows prints the program name as `mk.exe` in clap's usage line and its own OS texts for
        // a missing file (os error 2) or directory (os error 3); only those spellings are normalised.
        let got = if cfg!(windows) {
            r.stderr
                .replace("Usage: mk.exe ", "Usage: mk ")
                .replace(
                    "The system cannot find the file specified. (os error 2)",
                    "No such file or directory (os error 2)",
                )
                .replace(
                    "The system cannot find the path specified. (os error 3)",
                    "No such file or directory (os error 2)",
                )
                .replace(lib_warning(), "")
        } else {
            r.stderr.clone()
        };
        // A phrase or an ms1 string on the command line also gets the argv warning first
        // (`argv_secret_warning.rs`); the error after it is what this row pins.
        let got = match got.find("\nerror: ") {
            Some(i) if got.starts_with("warning: argument ") => {
                assert!(!got[..i].contains("abandon"), "mk {a:?}: {got}");
                got[i + 1..].to_string()
            }
            _ => got,
        };
        assert_eq!(got, want, "mk {a:?}");
    }
}
