//! T4-a — spec-EXTERNAL oracle for `mk address` rendering
//! (constellation-eval §2 item #9; `design/SPEC_test_hardening_T4_mk_external_oracle.md`).
//!
//! `cli_address.rs`'s expected addresses were computed by the toolkit's
//! `address_search.rs`, which mk's `derive_support.rs` was copy-derived from
//! (`derive_support.rs:1-8`, shared lineage). A semantic mistake copied into
//! BOTH (wrong purpose→script-type arm, wrong HRP) would be invisible to that
//! cross-check — the frozen literals could be wrong-at-birth. These vectors
//! are instead the PUBLISHED BIP-84/BIP-86 first-address test vectors, fixed
//! by the standard before mk or the toolkit existed, so they cannot share
//! that provenance defect.
//!
//! Ingested via the REAL CLI path: `mk encode --xpub <published account key>`
//! (SLIP-0132 zpub→xpub normalization is wired at `cmd/mod.rs::parse_xpub_normalized`,
//! already exercised by `cli_slip132.rs`), then `mk address` on the emitted
//! card. mk-cli is bin-only (no lib target) — driven via `assert_cmd`, the
//! `cli_address.rs:56-64` idiom, never a library render path.

use std::process::Output;

use assert_cmd::Command;

// --- BIP-84 (P2WPKH, m/84'/0'/0') published vector ------------------------
// Source: https://raw.githubusercontent.com/bitcoin/bips/master/bip-0084.mediawiki
// "Test vectors" section (mnemonic `abandon abandon ... about`). Re-verified
// character-for-character against the live BIP text 2026-07-10.
const BIP84_ACCOUNT_ZPUB: &str = "zpub6rFR7y4Q2AijBEqTUquhVz398htDFrtymD9xYYfG1m4wAcvPhXNfE3EfH1r1ADqtfSdVCToUG868RvUUkgDKf31mGDtKsAYz2oz2AGutZYs";
/// m/84'/0'/0'/0/0
const BIP84_RECEIVE_0: &str = "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu";
/// m/84'/0'/0'/0/1
const BIP84_RECEIVE_1: &str = "bc1qnjg0jd8228aq7egyzacy8cys3knf9xvrerkf9g";
/// m/84'/0'/0'/1/0
const BIP84_CHANGE_0: &str = "bc1q8c6fshw2dlwun7ekn9qwf37cu2rn755upcp6el";

// --- BIP-86 (P2TR, m/86'/0'/0') published vector --------------------------
// Source: https://raw.githubusercontent.com/bitcoin/bips/master/bip-0086.mediawiki
// "Test vectors" section (same mnemonic). Re-verified character-for-character
// against the live BIP text 2026-07-10.
const BIP86_ACCOUNT_XPUB: &str = "xpub6BgBgsespWvERF3LHQu6CnqdvfEvtMcQjYrcRzx53QJjSxarj2afYWcLteoGVky7D3UKDP9QyrLprQ3VCECoY49yfdDEHGCtMMj92pReUsQ";
/// m/86'/0'/0'/0/0
const BIP86_RECEIVE_0: &str = "bc1p5cyxnuxmeuwuvkwfem96lqzszd02n6xdcjrs20cac6yqjjwudpxqkedrcr";
/// m/86'/0'/0'/0/1
const BIP86_RECEIVE_1: &str = "bc1p4qhjn9zdvkux4e44uhx8tc55attvtyu358kutcqkudyccelu0was9fqzwh";
/// m/86'/0'/0'/1/0
const BIP86_CHANGE_0: &str = "bc1p3qkhfews2uk44qtvauqyr2ttdsw7svhkl9nkm9s9c3x4ax5h60wqwruhk7";

/// Run `mk encode --xpub <key> --origin-path <path>` and return ALL emitted
/// mk1 chunk lines. **CRITICAL (R0 M-r2-1):** an account-depth card can chunk
/// into more than one mk1 string — callers MUST forward every line to
/// `mk address`, never just the first (`lines().next()`).
fn encode_card(xpub: &str, origin_path: &str) -> Vec<String> {
    let out = Command::cargo_bin("mk")
        .unwrap()
        .args([
            "encode",
            "--xpub",
            xpub,
            "--origin-path",
            origin_path,
            "--policy-id-stub",
            "deadbeef",
            "--privacy-preserving",
            "--group-size",
            "0",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "mk encode failed: stderr={}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines: Vec<String> = String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    assert!(!lines.is_empty(), "mk encode emitted no mk1 strings");
    lines
}

fn run_address(cardstrs: &[String], extra: &[&str]) -> Output {
    Command::cargo_bin("mk")
        .unwrap()
        .arg("address")
        .args(cardstrs)
        .args(extra)
        .output()
        .unwrap()
}

fn stdout(o: &Output) -> String {
    String::from_utf8(o.stdout.clone()).unwrap()
}
fn stderr(o: &Output) -> String {
    String::from_utf8(o.stderr.clone()).unwrap()
}

/// Bind each published value to its chain and index, including the labels.
fn assert_positions(out: &str, receive0: &str, receive1: &str, change0: &str) {
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(lines.len(), 6, "{out}");
    assert_eq!(lines[0], "receive (m/0/i):");
    assert_eq!(lines[1], format!("  0  {receive0}"));
    assert_eq!(lines[2], format!("  1  {receive1}"));
    assert_eq!(lines[3], "change (m/1/i):");
    assert_eq!(lines[4], format!("  0  {change0}"));
    assert!(lines[5].starts_with("  1  "));
}

#[test]
fn bip84_published_vector_matches_verbatim() {
    let card = encode_card(BIP84_ACCOUNT_ZPUB, "m/84'/0'/0'");
    // Provenance note (not a hard gate on the exact count): the account card
    // is expected to chunk into multiple mk1 strings; forwarding ALL of them
    // (not just the first) is the point of this fixture — see doc comment.
    assert!(
        !card.is_empty(),
        "encode_card must capture at least one mk1 chunk"
    );

    let o = run_address(&card, &["--count", "2", "--chain", "both"]);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let out = stdout(&o);
    assert_positions(&out, BIP84_RECEIVE_0, BIP84_RECEIVE_1, BIP84_CHANGE_0);
}

#[test]
fn bip86_published_vector_matches_verbatim() {
    let card = encode_card(BIP86_ACCOUNT_XPUB, "m/86'/0'/0'");
    assert!(
        !card.is_empty(),
        "encode_card must capture at least one mk1 chunk"
    );

    let o = run_address(&card, &["--count", "2", "--chain", "both"]);
    assert_eq!(o.status.code(), Some(0), "stderr={}", stderr(&o));
    let out = stdout(&o);
    assert_positions(&out, BIP86_RECEIVE_0, BIP86_RECEIVE_1, BIP86_CHANGE_0);
}

#[test]
fn repair_text_can_be_piped_to_each_reader() {
    let mut card = encode_card(BIP84_ACCOUNT_ZPUB, "m/84'/0'/0'");
    let clean = card.join("\n");
    let replacement = if card[0].as_bytes()[23] == b'q' {
        "p"
    } else {
        "q"
    };
    card[0].replace_range(23..24, replacement);
    let fixed = Command::cargo_bin("mk")
        .unwrap()
        .arg("repair")
        .args(card)
        .output()
        .unwrap();
    let report = stdout(&fixed);
    assert!(report.starts_with("# Repair report"), "{report}");
    for verb in ["repair", "verify", "derive", "decode", "inspect", "address"] {
        let run = |input: String| {
            let mut c = Command::cargo_bin("mk").unwrap();
            c.arg(verb);
            if verb == "derive" {
                c.args(["--index", "0"]);
            }
            c.arg("-").write_stdin(input).output().unwrap()
        };
        let expected = run(clean.clone());
        let actual = run(format!("  # copied from a printout\n{report}"));
        assert!(expected.status.success(), "{verb} {}", stderr(&expected));
        assert!(actual.status.success(), "{verb} {}", stderr(&actual));
        assert_eq!(expected.stdout, actual.stdout, "{verb}");
        assert!(!run(format!("{clean}#inline")).status.success(), "{verb}");
    }
}
