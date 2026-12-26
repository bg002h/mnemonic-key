//! Diagnostics followup `mk-decode-silent-correction-reporting`
//! (`design/FOLLOWUPS.md`): `mk decode` and `mk verify` apply BCH
//! error-correction to a damaged mk1 chunk silently -- the card comes back
//! looking pristine even though it consumed some of its `t = 4` per-chunk
//! correction budget. This file proves both verbs now emit a stderr note
//! naming the per-chunk correction count when correction fired, and stay
//! SILENT when it didn't. Since the exit-code spec (decision 5, R6) a verb
//! that used a corrected card also exits 16 (REPAIRED, added to any other
//! bit): the output is unchanged, and a script learns the plate is damaged.
//!
//! Fixture: the V1 KeyCard (same canonical fixture as `cli_repair.rs`),
//! minted via `mk_codec::encode` directly for self-contained
//! reproducibility (chunk 0 = long code, chunk 1 = regular code, per that
//! file's own comment). Chunk 0 gets 2 single-symbol flips, chunk 1 gets 1
//! -- each `flip_at` call is a single deterministic substitution, so 2 and 1
//! stay well inside the `t <= 4` correction radius and the whole set still
//! reassembles to the SAME card as the undamaged input.

use std::str::FromStr;

use assert_cmd::Command;
use bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};
use mk_codec::KeyCard;
use mk_codec::string_layer::bch::ALPHABET;

const V1_XPUB: &str = "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc";
const V1_PATH: &str = "m/48'/0'/0'/2'";

/// Encode a canonical V1 KeyCard and return all chunks (mirrors
/// `cli_repair.rs::generate_valid_mk1_chunks`).
fn generate_valid_mk1_chunks() -> Vec<String> {
    let xpub = Xpub::from_str(V1_XPUB).unwrap();
    let fp = Fingerprint::from([0xaa, 0xbb, 0xcc, 0xdd]);
    let path = DerivationPath::from_str(V1_PATH).unwrap();
    let tie = [0x11u8, 0x22, 0x33, 0x44];
    let card = KeyCard::new(vec![tie], Some(fp), path, xpub);
    mk_codec::encode(&card).expect("encode V1 KeyCard")
}

/// Flip the bech32 character at data-part position `pos` to the next
/// alphabet char (cyclic) -- a single deterministic substitution. Mirrors
/// `cli_repair.rs::flip_at`.
fn flip_at(chunk: &str, pos: usize) -> String {
    let sep = chunk.rfind('1').unwrap();
    let (prefix, rest) = chunk.split_at(sep + 1);
    let mut chars: Vec<char> = rest.chars().collect();
    let was = chars[pos];
    let alphabet_str = std::str::from_utf8(ALPHABET).unwrap();
    let was_idx = alphabet_str.find(was).unwrap();
    let new_idx = (was_idx + 1) % 32;
    chars[pos] = alphabet_str.chars().nth(new_idx).unwrap();
    let mut out = String::from(prefix);
    for c in chars {
        out.push(c);
    }
    out
}

fn flip_many(chunk: &str, positions: &[usize]) -> String {
    positions
        .iter()
        .fold(chunk.to_string(), |acc, &p| flip_at(&acc, p))
}

/// Damaged-but-in-budget fixture: chunk 0 (long code) gets 2 flips, chunk 1
/// (regular code) gets 1. Positions are clear of the 8-symbol chunked
/// header and of each other. Returns `(damaged_chunks, clean_chunks)`.
fn damaged_and_clean_chunks() -> (Vec<String>, Vec<String>) {
    let clean = generate_valid_mk1_chunks();
    assert_eq!(
        clean.len(),
        2,
        "fixture must chunk into 2 or this test proves nothing"
    );
    let damaged0 = flip_many(&clean[0], &[20, 50]);
    let damaged1 = flip_at(&clean[1], 20);
    assert_ne!(damaged0, clean[0]);
    assert_ne!(damaged1, clean[1]);
    (vec![damaged0, damaged1], clean)
}

fn run(verb: &str, extra: &[&str], strings: &[String]) -> std::process::Output {
    let mut cmd = Command::cargo_bin("mk").unwrap();
    cmd.arg(verb);
    cmd.args(extra);
    for s in strings {
        cmd.arg(s);
    }
    cmd.output().expect("invoke mk")
}

#[test]
fn decode_damaged_input_warns_with_per_chunk_counts_same_card() {
    let (damaged, clean) = damaged_and_clean_chunks();

    let d = run("decode", &[], &damaged);
    assert_eq!(
        d.status.code(),
        Some(16),
        "a genuine in-budget correction succeeds with REPAIRED set; stderr={}",
        String::from_utf8_lossy(&d.stderr)
    );
    let d_stderr = String::from_utf8_lossy(&d.stderr).to_string();
    assert!(
        d_stderr.contains("2 in string 1 of the card"),
        "stderr must name chunk 0's count; stderr={d_stderr:?}"
    );
    assert!(
        d_stderr.contains("1 in string 2 of the card"),
        "stderr must name chunk 1's count; stderr={d_stderr:?}"
    );
    assert!(
        d_stderr.contains("at most 4 in one string"),
        "stderr must name the t=4 ceiling so budget consumption is legible; stderr={d_stderr:?}"
    );
    assert!(
        d_stderr.contains("`mnemonic repair`"),
        "stderr must point at `mnemonic repair` for the per-position detail; stderr={d_stderr:?}"
    );

    let c = run("decode", &[], &clean);
    assert_eq!(c.status.code(), Some(0));
    let d_stdout = String::from_utf8(d.stdout).unwrap();
    let c_stdout = String::from_utf8(c.stdout).unwrap();
    assert_eq!(
        d_stdout, c_stdout,
        "damaged-but-corrected input must decode to the SAME card as clean input"
    );

    let c_stderr = String::from_utf8_lossy(&c.stderr).to_string();
    assert!(
        !c_stderr.contains("wrong characters"),
        "undamaged input must stay silent; stderr={c_stderr:?}"
    );
}

#[test]
fn verify_damaged_input_warns_with_per_chunk_counts_exit_16() {
    let (damaged, clean) = damaged_and_clean_chunks();

    let d = run("verify", &[], &damaged);
    let c = run("verify", &[], &clean);
    assert_eq!(d.status.code(), Some(16), "a used correction sets REPAIRED");
    assert_eq!(c.status.code(), Some(0));

    let d_stderr = String::from_utf8_lossy(&d.stderr).to_string();
    assert!(
        d_stderr.contains("2 in string 1 of the card"),
        "stderr={d_stderr:?}"
    );
    assert!(
        d_stderr.contains("1 in string 2 of the card"),
        "stderr={d_stderr:?}"
    );
    assert!(
        d_stderr.contains("at most 4 in one string"),
        "stderr={d_stderr:?}"
    );
    assert!(
        d_stderr.contains("`mnemonic repair`"),
        "stderr={d_stderr:?}"
    );

    let c_stderr = String::from_utf8_lossy(&c.stderr).to_string();
    assert!(
        !c_stderr.contains("wrong characters"),
        "clean input must stay silent; stderr={c_stderr:?}"
    );

    let d_stdout = String::from_utf8(d.stdout).unwrap();
    let c_stdout = String::from_utf8(c.stdout).unwrap();
    // R5: the verdict must agree with the code, so it no longer says
    // "cleanly" for a corrected card; the rest of the line is the same.
    assert_eq!(
        c_stdout,
        "OK: mk1 string(s) decode cleanly. Nothing was given to compare the card with\n"
    );
    assert_eq!(
        d_stdout,
        "OK: mk1 string(s) decode after BCH correction. Nothing was given to compare the card with\n"
    );
}

/// Exit-code spec decision 5: every reading verb that used a corrected card
/// exits with 16 set, the other bits unchanged.
#[test]
fn every_reading_verb_sets_repaired_on_a_corrected_card() {
    let (damaged, clean) = damaged_and_clean_chunks();
    for (verb, extra) in [
        ("decode", &[][..]),
        ("verify", &[][..]),
        ("inspect", &[][..]),
        ("derive", &["--index", "0"][..]),
    ] {
        let d = run(verb, extra, &damaged);
        let c = run(verb, extra, &clean);
        assert_eq!(c.status.code(), Some(0), "{verb} clean");
        assert_eq!(
            d.status.code(),
            Some(16),
            "{verb}: {}",
            String::from_utf8_lossy(&d.stderr)
        );
        // verify's verdict line says "after BCH correction" (R5, above).
        if verb != "verify" {
            assert_eq!(d.stdout, c.stdout, "{verb}: the output is unchanged");
        }
    }
    // A failure after a used correction sums: V1 is a multisig card, so
    // address refuses it (2), and the correction was used (16).
    let d = run("address", &[], &damaged);
    assert_eq!(d.status.code(), Some(18));
}

/// R1: a verify mismatch on a corrected card is 1 + 16, and the JSON
/// envelope carries the same number (R14).
#[test]
fn a_mismatch_on_a_corrected_card_is_17() {
    let (damaged, _) = damaged_and_clean_chunks();
    let d = run("verify", &["--origin-fingerprint", "00000000"], &damaged);
    assert_eq!(d.status.code(), Some(17));
    let j = run(
        "verify",
        &["--json", "--origin-fingerprint", "00000000"],
        &damaged,
    );
    assert_eq!(j.status.code(), Some(17));
    let v: serde_json::Value = serde_json::from_slice(&j.stdout).unwrap();
    assert_eq!(v["error"]["exit_code"], 17);
    assert_eq!(v["error"]["kind"], "ContentMismatch");
}

/// R5 for JSON readers (review M4): `verify --json` says whether the card
/// was read after a correction, additively, so a consumer that ignores the
/// exit status still learns it.
#[test]
fn verify_json_reports_corrected() {
    let (damaged, clean) = damaged_and_clean_chunks();
    let d = run("verify", &["--json"], &damaged);
    assert_eq!(d.status.code(), Some(16));
    let v: serde_json::Value = serde_json::from_slice(&d.stdout).unwrap();
    assert_eq!(v["ok"], true);
    assert_eq!(v["corrected"], true);
    let c = run("verify", &["--json"], &clean);
    assert_eq!(c.status.code(), Some(0));
    let v: serde_json::Value = serde_json::from_slice(&c.stdout).unwrap();
    assert_eq!(v["corrected"], false);
}

#[test]
fn mixed_codes_are_reported_in_either_order() {
    let mut chunks = generate_valid_mk1_chunks();
    for _ in 0..2 {
        let t = run("decode", &[], &chunks);
        assert!(String::from_utf8_lossy(&t.stdout).contains("(mixed)"));
        let j = run("decode", &["--json"], &chunks);
        let output: serde_json::Value = serde_json::from_slice(&j.stdout).unwrap();
        assert_eq!(output["code_variant"], "mixed");
        chunks.reverse();
    }
}

#[test]
fn reversed_chunks_report_header_index() {
    let (mut chunks, _) = damaged_and_clean_chunks();
    chunks.reverse();
    for verb in ["decode", "verify", "repair"] {
        let out = run(verb, &[], &chunks);
        // `repair` keeps the index of its report, from 0.
        let (report, first, second) = if verb == "repair" {
            let of = ("chunk 0: 2 correction", "chunk 1: 1 correction");
            (out.stdout, of.0, of.1)
        } else {
            let of = ("2 in string 1 of the card", "1 in string 2 of the card");
            (out.stderr, of.0, of.1)
        };
        let text = String::from_utf8(report).unwrap();
        assert!(text.contains(first), "{text}");
        assert!(text.contains(second), "{text}");
    }
}

#[test]
fn repair_json_keeps_both_indexes() {
    let (mut chunks, _) = damaged_and_clean_chunks();
    chunks.reverse();
    let output = run("repair", &["--json"], &chunks);
    let j: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    for i in 0..2 {
        assert_eq!(j["repairs"][i]["input_index"], i);
        assert_eq!(j["repairs"][i]["chunk_index"], 1 - i);
    }
}
