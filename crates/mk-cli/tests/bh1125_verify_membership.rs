//! Bug hunt 2026-11-25, mk#2 — `mk verify --from-md1` said "inputs match" for
//! a key that is not a cosigner of the keyed policy it was given.
//!
//! `verify` compared only 4 bytes, so a card made with a bare `--tie` for an
//! unrelated xpub (or with a contradictory origin) verified OK against the full
//! policy, while `mk encode` refuses the same pair. Now, against a policy card:
//!
//! - a key that is not the policy's -> exit 1;
//! - a place that holds the card's key, and whose origin path or master
//!   fingerprint contradicts the card -> exit 1;
//! - a policy card that lacks a key (a template, a partial list) -> exit 2.
//!
//! Public keys only. Fixtures as in `bh1119_keyed_policy.rs`.

use std::process::{Command, Output};

use assert_cmd::cargo::CommandCargoExt;

const X0: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
const X1: &str = "xpub6DzhyrnFFYQ1HimDiM388xHnDiRPNdZJFBmmxge3Y1WWcHLtMJLfRuhRHqnQCPbTj3fGKTuKFLHzzwpJkp5Dtc3UtLKZKaVZe1yqMBXd6Vk";
const X2: &str = "xpub6EGx8sPr9FxPPE1rbZazhqWwpMXA3Hf5DYKtZbL7c4BSddzmQktp96UaTvecEkoCZysuaj79GMCFZYT1KKk7Ph2M3Kf5g8B82KZ8TZ9SKQR";
const V2_84_MAIN: &str = "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a";
/// Keyless `wpkh` template.
const TPL: &str = "md1pqqgqpssfl2l33x0yhyr7";
/// Keyed `wsh(multi(2,@0,@1))`, tie 7d0c6b00: @0 `[73c5da0a/48'/0'/0'/2']X0`,
/// @1 `[aabbccdd/48'/0'/0'/2']X1`. Complete key list.
const A: [&str; 5] = [
    "md1ps5ss3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sg8ujjpvj8vjsdd",
    "md1ps5ss3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes9lww0utxdwn8q",
    "md1ps5ss3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqndn6jp35lg09y",
    "md1ps5ss3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9q79j4slhxp3rhg",
    "md1ps5ss3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfytcxvah29jql",
];
/// Sparse keyed policy: @0 `[73c5da0a]X0`, @1 unkeyed.
const SPARSE: [&str; 3] = [
    "md1p68djqsqypfdsssj5qqcyxppgtgfeutks2x4zjqqqqqq9m5rru59s2sux6pn27t70435j",
    "md1p68djqsy80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4lvu0q0yqds9shmz",
    "md1p68djqstmn058ndxfl63kufyfsjwlt2vkk2nlqmlvch5n4shwf72glx5mwfv9dt3n7",
];

/// `wsh(multi(1,@0,@1))` with the same keys, tie 89b85338.
const B: [&str; 5] = [
    "md1pafzh3qqypfdsssj5qqcyxqpgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sgr3ynyl7pxypld",
    "md1pafzh3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaesjcxnnn7fxrv5n",
    "md1pafzh3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqy2m8wwym59skh",
    "md1pafzh3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9qfz6gvszf2uuym",
    "md1pafzh3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfvt9vnhf854aw",
];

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

/// Mint a card with a BARE tie (not membership-checked), into a temp file.
fn tied_card(
    dir: &tempfile::TempDir,
    xpub: &str,
    path: &str,
    fp: Option<&str>,
    tie: &str,
) -> String {
    let mut args = vec![
        "encode",
        "--xpub",
        xpub,
        "--origin-path",
        path,
        "--tie",
        tie,
    ];
    match fp {
        Some(fp) => args.extend(["--origin-fingerprint", fp]),
        None => args.push("--privacy-preserving"),
    }
    let o = mk().args(args).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "mint: {}", desc(&o));
    let p = dir.path().join(format!("card{}.txt", rand_suffix()));
    std::fs::write(&p, &o.stdout).unwrap();
    p.to_str().unwrap().to_string()
}

fn rand_suffix() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    N.fetch_add(1, Ordering::Relaxed)
}

fn verify(card: &str, md1: &[&str], json: bool) -> Output {
    let mut args = vec!["verify".to_string(), "--in".into(), card.into()];
    for c in md1 {
        args.push("--from-md1".into());
        args.push((*c).into());
    }
    if json {
        args.push("--json".into());
    }
    mk().args(args).output().unwrap()
}

#[test]
fn non_cosigner_against_complete_keyed_policy_fails() {
    let d = tempfile::tempdir().unwrap();
    let card = tied_card(&d, X2, "m/48'/0'/2'/2'", Some("73c5da0a"), "7d0c6b00");
    let o = verify(&card, &A, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    assert!(o.stdout.is_empty(), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("not a cosigner"), "{}", desc(&o));
    assert!(err.contains("7d0c6b00"), "{}", desc(&o));

    let o = verify(&card, &A, true);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(!out.contains("\"ok\":true"), "{}", desc(&o));
    assert!(out.contains("ContentMismatch"), "{}", desc(&o));
}

#[test]
fn cosigner_at_its_policy_origin_passes() {
    let d = tempfile::tempdir().unwrap();
    for (x, fp) in [(X0, Some("73c5da0a")), (X1, Some("aabbccdd")), (X0, None)] {
        let card = tied_card(&d, x, "m/48'/0'/0'/2'", fp, "7d0c6b00");
        let o = verify(&card, &A, false);
        assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
        assert!(String::from_utf8_lossy(&o.stdout).starts_with("OK:"));
    }
}

#[test]
fn cosigner_with_contradicting_path_fails() {
    let d = tempfile::tempdir().unwrap();
    let card = tied_card(&d, X0, "m/48'/0'/9'/2'", Some("73c5da0a"), "7d0c6b00");
    let o = verify(&card, &A, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("origin_path"), "{}", desc(&o));
    assert!(err.contains("@0"), "{}", desc(&o));
}

#[test]
fn cosigner_with_contradicting_fingerprint_fails() {
    let d = tempfile::tempdir().unwrap();
    let card = tied_card(&d, X0, "m/48'/0'/0'/2'", Some("deadbeef"), "7d0c6b00");
    let o = verify(&card, &A, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("origin_fingerprint"), "{}", desc(&o));
    assert!(err.contains("73c5da0a"), "{}", desc(&o));
}

/// A policy card without every key: nothing is compared (exit 2), whether or
/// not one of its filled places holds the card's key.
#[test]
fn policy_card_without_every_key_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let p = "m/48'/0'/0'/2'";
    for (x, path, md1, place) in [
        (V2_84_MAIN, "m/84'/0'/0'", [TPL].as_slice(), 0),
        (X0, p, SPARSE.as_slice(), 1),
        (X1, p, SPARSE.as_slice(), 1),
    ] {
        let card = tied_card(&d, x, path, Some("73c5da0a"), "7d0c6b00");
        let o = verify(&card, md1, false);
        assert_eq!(o.status.code(), Some(2), "{}", desc(&o));
        assert_eq!(
            String::from_utf8_lossy(&o.stderr),
            format!(
                "error: the policy card holds no key for @{place}; one key card cannot be compared with it. Give all key cards to md descriptor\n"
            )
        );
        assert!(o.stdout.is_empty(), "{}", desc(&o));
    }
}

/// The tie comparison still comes first.
#[test]
fn tie_mismatch_comes_first() {
    let d = tempfile::tempdir().unwrap();
    let card = tied_card(&d, X0, "m/48'/0'/0'/2'", Some("73c5da0a"), "deadbeef");
    let o = verify(&card, &A, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    assert!(
        String::from_utf8_lossy(&o.stderr).contains("wallet_ties"),
        "{}",
        desc(&o)
    );
}

/// Existing keyed-policy fixture with omitted origins in bh1119_keyed_policy.rs.
const ELIDED: [&str; 4] = [
    "md1pagutqcqyppqqxppsg2z7z883w6pt24menwnt3fqqqqqqpwaqcl9pvz58pmltjs9tjrg0g2qcceg2p05qfnk7",
    "md1pagutqcx0agd4urfpzanhaq3lcdlz64mrqgdrha0m7umapumfj075dhzfzvynh66n94j5lcygtrceackcw3eu",
    "md1pagutqc2lmx9ayav9mj0jnqqqqqqyevrz28llsnr4qya3jx00arhdt3p75feg52qpln6pv7sk37vu86f7kq6r",
    "md1pagutqcvunhq8kxupyjz229sgx620d93cwcs6he5skltczfzylx0ndtm9fdvtp6hyhacc2xv6gnptd9gvh",
];

/// `membership` has a row per policy, in the order given, and none for a bare
/// `--tie`. The results are held by `wallet_tie.rs`.
#[test]
fn membership_json_preserves_policy_order_ignoring_bare_ties() {
    let d = tempfile::tempdir().unwrap();
    let p = "m/48'/0'/0'/2'";
    let card = tied_card(&d, X0, p, Some("73c5da0a"), "7d0c6b00");
    let o = mk()
        .args(["verify", "--in", &card, "--json", "--tie", "7d0c6b00"])
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(v.get("membership").is_none());

    // `B` is `A` with threshold 1: another wallet.
    let mut encode = mk();
    encode.args(["encode", "--xpub", X0, "--origin-path", p]);
    encode.args(["--privacy-preserving", "--tie", "deadbeef"]);
    let mut sources = Vec::new();
    for c in B.iter().chain(&A) {
        sources.extend(["--from-md1", c]);
    }
    let o = encode.args(&sources).output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
    let file = d.path().join("both");
    std::fs::write(&file, o.stdout).unwrap();
    let mut cmd = mk();
    cmd.args(["verify", "--json", "--in"]).arg(file);
    cmd.args(["--tie", "deadbeef"]).args(&sources);
    let o = cmd.output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(
        v["membership"],
        serde_json::json!([
            {"wallet_tie": "89b85338", "result": "checked", "fingerprint_compared": false},
            {"wallet_tie": "7d0c6b00", "result": "checked", "fingerprint_compared": false}
        ])
    );
}

#[test]
fn verify_missing_origin_preserves_mismatch_and_explains_recovery() {
    let d = tempfile::tempdir().unwrap();
    let card = tied_card(&d, X0, "m/48'/0'/9'/2'", Some("73c5da0a"), "7d0c6b00");
    let o = verify(&card, &ELIDED, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(
        err.contains("origin_path") && err.contains("re-encode the md1"),
        "{}",
        desc(&o)
    );
    let explicit = verify(&card, &A, false);
    assert_eq!(explicit.status.code(), Some(1), "{}", desc(&explicit));
    assert!(!String::from_utf8_lossy(&explicit.stderr).contains("re-encode the md1"));
}
