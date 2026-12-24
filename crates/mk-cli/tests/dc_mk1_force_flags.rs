//! Dead-code sweep row mk-1 (`design/FIX_mk_deadcode_g3.md`): `mk encode
//! --force-chunked` and `--force-long-code` were parsed and never read, so
//! `--force-chunked` silently did nothing. Both are now hidden from `--help`
//! and `gui-schema` and refused (exit 64) with a message naming the flag,
//! before any input is read (md's `--force-long-code` precedent).
//!
//! Test data: the testnet account xpub `single_print.rs` uses (m/84'/1'/0',
//! master fingerprint 73c5da0a). Public material only.

use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;
use serde_json::Value;

const TPUB: &str = "tpubDC9Go1KDateW3gS8VXZ6DD1Xu7PgoTdPcf1MX9Z6qVLiHbaeDJ78swPyuQ8YQY19QjtrzkfkZSXwqCcb7XArtid1iLq8Vy55Ydfm4giZh6X";
const STUB: &str = "deadbeef";
const MSG_FC: &str = "--force-chunked has no effect: mk encode picks single-string or chunked output from the card's size; drop the flag";
const MSG_FLC: &str = "--force-long-code has no effect: mk encode picks the regular or long BCH code from each string's length; drop the flag";
const MISSING: &str = "/nonexistent/mk-dc-mk1/missing.txt";

fn mk(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::cargo_bin("mk")
        .expect("mk binary")
        .args(args)
        .output()
        .expect("run mk");
    (
        o.status.code(),
        String::from_utf8(o.stdout).expect("utf8 stdout"),
        String::from_utf8(o.stderr).expect("utf8 stderr"),
    )
}

fn encode(extra: &[&str]) -> (Option<i32>, String, String) {
    let mut args = vec![
        "encode",
        "--xpub",
        TPUB,
        "--origin-fingerprint",
        "73c5da0a",
        "--origin-path",
        "m/84'/1'/0'",
        "--policy-id-stub",
        STUB,
    ];
    args.extend_from_slice(extra);
    mk(&args)
}

fn assert_refused(extra: &[&str], msg: &str) {
    let (code, out, err) = encode(extra);
    assert_eq!(
        code,
        Some(64),
        "{extra:?}: exit; stdout={out:?} stderr={err:?}"
    );
    assert!(out.is_empty(), "{extra:?}: nothing on stdout; got {out:?}");
    assert_eq!(err, format!("error: {msg}\n"), "{extra:?}: stderr");
}

/// RED (a): `--force-chunked` is refused, not silently ignored.
#[test]
fn force_chunked_is_refused() {
    assert_refused(&["--force-chunked"], MSG_FC);
}

/// RED (b): `--force-long-code` is refused, not silently ignored.
#[test]
fn force_long_code_is_refused() {
    assert_refused(&["--force-long-code"], MSG_FLC);
}

/// RED (e): both flags given: the refusal names `--force-chunked` (the first
/// checked), once.
#[test]
fn both_force_flags_name_force_chunked() {
    assert_refused(&["--force-long-code", "--force-chunked"], MSG_FC);
}

/// RED (f): judged from the command line before any input is read, so a
/// missing `--in` file does not turn the usage error into an input error.
#[test]
fn force_flags_refused_before_input_is_read() {
    for (flag, msg) in [("--force-chunked", MSG_FC), ("--force-long-code", MSG_FLC)] {
        let (code, out, err) = mk(&["encode", "--in", MISSING, "--policy-id-stub", STUB, flag]);
        assert_eq!(code, Some(64), "{flag}: exit; stderr={err:?}");
        assert!(out.is_empty(), "{flag}: stdout {out:?}");
        assert_eq!(err, format!("error: {msg}\n"), "{flag}: stderr");
    }
}

/// RED (g): under `--json` the refusal is mk's JSON error envelope on stdout
/// (kind `UsageError`, exit 64) and carries the same message.
#[test]
fn force_flag_refusal_in_json_mode() {
    for (flag, msg) in [("--force-chunked", MSG_FC), ("--force-long-code", MSG_FLC)] {
        let (code, out, err) = encode(&["--json", flag]);
        assert_eq!(
            code,
            Some(64),
            "{flag}: exit; stdout={out:?} stderr={err:?}"
        );
        let v: Value = serde_json::from_str(&out).expect("stdout is one JSON object");
        assert_eq!(v["error"]["kind"], Value::from("UsageError"), "{flag}: {v}");
        assert_eq!(v["error"]["message"], Value::from(msg), "{flag}: {v}");
    }
}

/// RED (c): `mk encode --help` and `-h` list neither flag.
#[test]
fn encode_help_lists_neither_force_flag() {
    for h in ["--help", "-h"] {
        let (code, out, _) = mk(&["encode", h]);
        assert_eq!(code, Some(0), "{h}");
        for flag in ["--force-chunked", "--force-long-code"] {
            assert!(!out.contains(flag), "encode {h} lists {flag}:\n{out}");
        }
    }
}

/// RED (d): `mk gui-schema` lists neither flag under `encode`.
#[test]
fn gui_schema_lists_neither_force_flag() {
    let (code, out, _) = mk(&["gui-schema"]);
    assert_eq!(code, Some(0));
    let v: Value = serde_json::from_str(&out).expect("JSON");
    let encode = v["subcommands"]
        .as_array()
        .expect("subcommands")
        .iter()
        .find(|s| s["name"] == "encode")
        .expect("encode subcommand");
    let names: Vec<&str> = encode["flags"]
        .as_array()
        .expect("flags")
        .iter()
        .map(|f| f["name"].as_str().expect("name"))
        .collect();
    for flag in ["--force-chunked", "--force-long-code"] {
        assert!(
            !names.contains(&flag),
            "gui-schema encode lists {flag}: {names:?}"
        );
    }
}

/// mk-clap-tip-hidden-flag: clap's "similar argument" tip never names a hidden
/// flag.
#[test]
fn mistyped_flag_tip_names_no_hidden_flag() {
    for typed in ["--force-bogus", "--force-chunkd"] {
        let (code, _, err) = encode(&[typed]);
        assert_eq!(code, Some(64), "{typed}: {err:?}");
        assert!(err.contains("unexpected argument"), "{typed}: {err:?}");
        for flag in ["--force-chunked", "--force-long-code"] {
            assert!(!err.contains(flag), "{typed}: {err:?}");
        }
    }
    // A declared, visible flag is still suggested.
    let (_, _, err) = encode(&["--privacy-preservin"]);
    assert!(err.contains("'--privacy-preserving'"), "{err:?}");
}

/// rv-dc-mk-clap-usage-hidden-flag: a value given to a hidden flag gets the
/// same refusal as the bare flag, and the value is not echoed.
#[test]
fn force_flags_with_a_value_get_the_refusal() {
    for (flag, msg) in [("--force-chunked", MSG_FC), ("--force-long-code", MSG_FLC)] {
        for value in ["true", "zzsecret", ""] {
            assert_refused(&[&format!("{flag}={value}")], msg);
        }
    }
}

/// The hidden flags are not value options to the holder: a dashed token after
/// one gets no "write it as FLAG=VALUE" tip.
#[test]
fn force_flag_followed_by_a_dashed_token_gets_no_value_tip() {
    let (code, _, err) = encode(&["--force-chunked", "-zz"]);
    assert_eq!(code, Some(64), "{err:?}");
    assert!(!err.contains("=VALUE"), "{err:?}");
}
