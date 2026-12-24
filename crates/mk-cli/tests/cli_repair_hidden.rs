//! `mk repair` is hidden and deprecated in favour of `mnemonic repair`
//! (mnemonic-toolkit `design/SPEC_repair_move.md` §6.1, H-mk): it still runs
//! with the same flags, stdout and exit status; it is absent from `--help`,
//! gen-man and `gui-schema`; `mk repair --help` leads with the pointer; one
//! note is the last stderr line, on success and refusal alike; a clap usage
//! error prints clap's error alone.

use assert_cmd::Command;

#[path = "common/repair_note.rs"]
mod repair_note;

const MK1: &str =
    "mk1qprsqhpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwa2n977sw6zh34rma0nh";

fn mk(args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::cargo_bin("mk")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

#[test]
fn repair_is_absent_from_root_help() {
    let (code, out, _) = mk(&["--help"]);
    assert_eq!(code, Some(0));
    assert!(
        !out.lines().any(|l| l.trim_start().starts_with("repair")),
        "{out}"
    );
}

#[test]
fn repair_help_leads_with_the_pointer() {
    let (_, short, _) = mk(&["repair", "-h"]);
    assert_eq!(
        short.lines().next(),
        Some("Deprecated: use `mnemonic repair` (it takes the same mk1 strings).")
    );
    let (code, out, _) = mk(&["repair", "--help"]);
    assert_eq!(code, Some(0));
    assert_eq!(
        out.lines().next().unwrap(),
        "Deprecated: use `mnemonic repair` (it takes the same mk1 strings)."
    );
}

#[test]
fn repair_is_absent_from_gui_schema_and_gen_man() {
    let (code, out, _) = mk(&["gui-schema"]);
    assert_eq!(code, Some(0));
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    let names: Vec<&str> = v["subcommands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert!(!names.contains(&"repair"), "{names:?}");
    assert!(names.contains(&"decode"), "{names:?}");
    let dir = tempfile::tempdir().unwrap();
    let (code, _, err) = mk(&["gen-man", "--out", dir.path().to_str().unwrap()]);
    assert_eq!(code, Some(0), "{err}");
    let pages: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(!pages.iter().any(|p| p.contains("repair")), "{pages:?}");
    assert!(pages.iter().any(|p| p == "mk-decode.1"), "{pages:?}");
}

#[test]
fn repair_still_runs_and_the_note_is_last() {
    let (code, out, err) = mk(&["repair", MK1]);
    assert_eq!(code, Some(0), "{err}");
    assert_eq!(out, format!("{MK1}\n"));
    assert_eq!(
        repair_note::strip(&err),
        "note: stdout is watch-only — public keys only, cannot spend\n"
    );
    // A refusal: the error first, the note last.
    let (code, out, err) = mk(&["repair", "mk1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq"]);
    assert_eq!(code, Some(2), "{err}");
    assert_eq!(out, "");
    assert!(!repair_note::strip(&err).is_empty(), "{err}");
    // An unreadable --in: the note is still last.
    let (code, _, err) = mk(&["repair", "--in", "/nonexistent/card.txt"]);
    assert_eq!(code, Some(32), "{err}");
    assert!(!repair_note::strip(&err).is_empty(), "{err}");
}

#[test]
fn a_usage_error_prints_clap_alone() {
    let (code, _, err) = mk(&["repair", "--no-such-flag"]);
    assert_eq!(code, Some(64));
    assert!(!err.contains("deprecated"), "{err}");
}
