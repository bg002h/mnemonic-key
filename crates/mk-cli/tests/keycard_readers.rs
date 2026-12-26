//! Architect rows (bh #17 Q1, Q2): mk verify / decode on a legacy depth-1 card;
//! the T5 warning in inspect, address and derive; mk encode depth-1 guard.
use assert_cmd::cargo::CommandCargoExt;
use std::process::{Command, Output};

const LEGACY_D1: [&str; 2] = [
    "mk1ppx85tpqpcqaatd7al02m0h0lcqsqpp4sl8h28nkaq2rw39uktvh6uenflm3rxqw9jllmjktc059yn75stew08xve94t28j5lwtdxfrv9s8v",
    "mk1ppx85tppqgx00lerqaq42pmr6f79l0erqcejj2g8umwpudmkpn4h093lwzzekv0gh68qj5srwxcn63f4y",
];
const D1_TPUB: &str = "tpubD984EkAGpvBEL17UyUznoEtTRFfVULe1D6QeTARexMtG9Xvjsqo3cV2EuNcnQmAoodvTVoiLC1W8k4tF8zmrPwM8EuEK2KyvuhnYhYurri4";
const LEGACY_I8: [&str; 2] = [
    "mk1pp5g74pqpgqaatd7allqqpp4sl8szqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqnehen8uw85a00snv0p5tec",
    "mk1pp5g74ppl8wthtz45p3ftn58pvrs9xlumvkuu2xet8egzkcklqte3g3atwxqjkhhmks8n4h2y",
];
/// `LEGACY_I8` without its tie: `mk address` refuses a card that names another wallet.
const LEGACY_I8_UNTIED: [&str; 2] = [
    "mk1ppfckwpqprlqqpp4sl8szqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqnehen8a7wuhwk92kdzg8hqmxfl4x67",
    "mk1ppfckwpp5p3ftn58pvrs9xlumvkuu2xet8egzkcklqtesn3vu4hs0ez039f95pudt",
];
const SENTINEL_ZERO: [&str; 2] = [
    "mk1pp6cdmpqpcqaatd7auqqqqqqlcqqgdv8euqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqyykc9dvyxsdh234v",
    "mk1pp6cdmpp0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vdvxac7yrvsvm4xklw0jj",
];
const D1_DISPLAY: &str = "origin fingerprint deadbeef is not the depth-1 key's parent fingerprint 751e76e8; at depth 1 the parent is the master";
const I8_DISPLAY: &str =
    "depth-0 key has parent fingerprint 01010101; BIP 32 requires 00000000 for a master key";

fn mk(args: &[&str]) -> Output {
    Command::cargo_bin("mk")
        .unwrap()
        .args(args)
        .output()
        .unwrap()
}
fn s(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}
fn t5(e: &str) -> String {
    format!(
        "warning: this card is invalid ({e}); it is read as written, mk verify reports it invalid, and mk encode refuses to mint it\n"
    )
}
fn warns(verb: &[&str], card: [&str; 2], e: &str) {
    let mut a = verb.to_vec();
    a.extend_from_slice(&card);
    let o = mk(&a);
    // Exit-code spec test 6 / decision 8: the card is still read and printed
    // (mk SPEC: such cards stay readable), and the code says it is invalid.
    assert_eq!(o.status.code(), Some(2), "stderr: {}", s(&o.stderr));
    assert!(!o.stdout.is_empty(), "the card is still printed");
    assert!(s(&o.stderr).contains(&t5(e)), "stderr: {}", s(&o.stderr));
}

#[test]
fn kv_cli_verify_reports_invalid_depth1() {
    let o = mk(&["verify", LEGACY_D1[0], LEGACY_D1[1]]);
    assert_eq!(o.status.code(), Some(2), "stdout: {}", s(&o.stdout));
    assert_eq!(s(&o.stdout), "");
    assert_eq!(s(&o.stderr), format!("error: {D1_DISPLAY}\n"));
}

#[test]
fn kv_cli_verify_json_kind_depth1() {
    let o = mk(&["verify", "--json", LEGACY_D1[0], LEGACY_D1[1]]);
    assert_eq!(o.status.code(), Some(2), "stdout: {}", s(&o.stdout));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "OriginParentFingerprintMismatch");
}

#[test]
fn kv_cli_decode_warns_depth1() {
    warns(&["decode"], LEGACY_D1, D1_DISPLAY);
}

#[test]
fn kv_cli_inspect_warns_i8() {
    warns(&["inspect"], LEGACY_I8, I8_DISPLAY);
}

#[test]
fn kv_cli_address_warns_i8() {
    warns(
        &["address", "--count", "1", "--address-type", "p2wpkh"],
        LEGACY_I8_UNTIED,
        I8_DISPLAY,
    );
}

#[test]
fn kv_cli_derive_warns_i8() {
    warns(&["derive", "--index", "0"], LEGACY_I8, I8_DISPLAY);
}

#[test]
fn kv_cli_derive_json_warns_depth1_stdout_json() {
    let o = mk(&[
        "derive",
        "--json",
        "--index",
        "0",
        LEGACY_D1[0],
        LEGACY_D1[1],
    ]);
    assert_eq!(o.status.code(), Some(2));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(v["parent_xpub"], D1_TPUB);
    assert!(
        s(&o.stderr).contains(&t5(D1_DISPLAY)),
        "stderr: {}",
        s(&o.stderr)
    );
}

#[test]
fn kv_cli_readers_sentinel_no_warning() {
    // mk#30 (bh-mk-C1): address and derive refuse a fixed-key card; the sentinel still gets no invalid-card warning.
    for verb in [
        &["inspect"][..],
        &["address", "--count", "1", "--address-type", "p2wpkh"][..],
        &["derive", "--index", "0"][..],
    ] {
        let mut a = verb.to_vec();
        a.extend_from_slice(&SENTINEL_ZERO);
        let o = mk(&a);
        if verb[0] == "inspect" {
            assert_eq!(
                o.status.code(),
                Some(0),
                "{verb:?} stderr: {}",
                s(&o.stderr)
            );
        } else {
            assert_eq!(
                o.status.code(),
                Some(2),
                "{verb:?} stderr: {}",
                s(&o.stderr)
            );
            assert!(
                s(&o.stderr)
                    .contains("this card holds one fixed key (depth 0, all-zero chain code;"),
                "{verb:?} stderr: {}",
                s(&o.stderr)
            );
        }
        assert!(
            !s(&o.stderr).contains("this card is invalid"),
            "{verb:?} stderr: {}",
            s(&o.stderr)
        );
    }
}

#[test]
fn kv_cli_encode_depth1_false_fp_refused_guard() {
    let o = mk(&[
        "encode",
        "--xpub",
        D1_TPUB,
        "--origin-path",
        "m/0",
        "--origin-fingerprint",
        "deadbeef",
        "--tie",
        "deadbeef",
    ]);
    assert_eq!(o.status.code(), Some(2), "stdout: {}", s(&o.stdout));
}
