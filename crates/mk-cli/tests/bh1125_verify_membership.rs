//! Bug hunt 2026-11-25, mk#2 — `mk verify --from-md1` said "inputs match" for
//! a key that is not a cosigner of the keyed policy it was given.
//!
//! `verify` compared only the 4-byte stub, so a card minted with a bare
//! `--policy-id-stub` for an unrelated xpub (or with a contradictory origin)
//! verified OK against the full keyed policy, while `mk encode` refuses the
//! same pair. Now, against a `--from-md1` policy:
//!
//! - a COMPLETE key list that does not hold the card's key -> exit 1;
//! - a slot holding the card's key whose origin path or master fingerprint
//!   contradicts the card -> exit 1;
//! - a keyless template, or a partial key list that does not hold the key:
//!   membership cannot be decided, so only the stub is compared, as before,
//!   and a stderr note says so (a partial list is never proof either way).
//!
//! Public keys only. Fixtures as in `bh1119_keyed_policy.rs`.

use std::process::{Command, Output};

use assert_cmd::cargo::CommandCargoExt;

const X0: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
const X1: &str = "xpub6DzhyrnFFYQ1HimDiM388xHnDiRPNdZJFBmmxge3Y1WWcHLtMJLfRuhRHqnQCPbTj3fGKTuKFLHzzwpJkp5Dtc3UtLKZKaVZe1yqMBXd6Vk";
const X2: &str = "xpub6EGx8sPr9FxPPE1rbZazhqWwpMXA3Hf5DYKtZbL7c4BSddzmQktp96UaTvecEkoCZysuaj79GMCFZYT1KKk7Ph2M3Kf5g8B82KZ8TZ9SKQR";
const V2_84_MAIN: &str = "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a";
/// Keyless `wpkh` template, stub 559e64b2.
const TPL: &str = "md1pqqgqpssfl2l33x0yhyr7";
/// Keyed `wsh(multi(2,@0,@1))`, stub 38bd7cec: @0 `[73c5da0a/48'/0'/0'/2']X0`,
/// @1 `[aabbccdd/48'/0'/0'/2']X1`. Complete key list.
const A: [&str; 4] = [
    "md1phfqjscqypfdsssj5qqcyxppgtcgu79mg9d2h0xd69wpyhwsv0jskp2rsal4egz4ep5859tgszz6nfrmxxu",
    "md1phfqjscyyl6smtcxjz9m806prlsm794tkxqs6806lhaeh6reknylagmwyjycf8044xtt9f2sh8s2qmluz9k",
    "md1phfqjsct7ph7e30f8tpwunu5uevrz28llsnr4qya3jx00arhdt3p75feg52qpln6pv7sunxm82xcuvzwz77",
    "md1phfqjscwuq7cmsyjgffgkpqmffa5k8pmzr2lxjzma0qfygnue7d40v4943v82ujlhrqtpecdsed8lzy4",
];
/// Sparse keyed policy, stub 3a7f6520: @0 `[73c5da0a]X0`, @1 unkeyed.
const SPARSE: [&str; 3] = [
    "md1phfdfqsqypfdsssj5qqcyxppgtgfeutks2z4qjhwsv0jskp2rsalste8t7q4ug6lc9",
    "md1phfdfqsxu5p2us6r6zsnl2rd0q6gghvalgy07r0ck4wcczrgalt7cflapwe20dhlce",
    "md1phfdfqstmn058ndxfl63kufyfsjwlt2vkk2nlqmlvch5n4shwf72gmypvsn5w37vsc",
];

const UNDECIDED: &str = "only its stub was compared";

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

/// Mint a card with a BARE stub (not membership-checked), into a temp file.
fn stub_card(
    dir: &tempfile::TempDir,
    xpub: &str,
    path: &str,
    fp: Option<&str>,
    stub: &str,
) -> String {
    let mut args = vec![
        "encode",
        "--xpub",
        xpub,
        "--origin-path",
        path,
        "--policy-id-stub",
        stub,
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
    let card = stub_card(&d, X2, "m/48'/0'/2'/2'", Some("73c5da0a"), "38bd7cec");
    let o = verify(&card, &A, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    assert!(o.stdout.is_empty(), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("not a cosigner"), "{}", desc(&o));
    assert!(err.contains("38bd7cec"), "{}", desc(&o));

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
        let card = stub_card(&d, x, "m/48'/0'/0'/2'", fp, "38bd7cec");
        let o = verify(&card, &A, false);
        assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
        assert!(String::from_utf8_lossy(&o.stdout).starts_with("OK:"));
        assert!(!String::from_utf8_lossy(&o.stderr).contains(UNDECIDED));
    }
}

#[test]
fn cosigner_with_contradicting_path_fails() {
    let d = tempfile::tempdir().unwrap();
    let card = stub_card(&d, X0, "m/48'/0'/9'/2'", Some("73c5da0a"), "38bd7cec");
    let o = verify(&card, &A, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("origin_path"), "{}", desc(&o));
    assert!(err.contains("@0"), "{}", desc(&o));
}

#[test]
fn cosigner_with_contradicting_fingerprint_fails() {
    let d = tempfile::tempdir().unwrap();
    let card = stub_card(&d, X0, "m/48'/0'/0'/2'", Some("deadbeef"), "38bd7cec");
    let o = verify(&card, &A, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("origin_fingerprint"), "{}", desc(&o));
    assert!(err.contains("73c5da0a"), "{}", desc(&o));
}

/// A keyless template carries no keys: stub-only, as before, and said so.
#[test]
fn keyless_template_is_stub_only_and_says_so() {
    let d = tempfile::tempdir().unwrap();
    let card = stub_card(&d, V2_84_MAIN, "m/84'/0'/0'", Some("73c5da0a"), "559e64b2");
    let o = verify(&card, &[TPL], false);
    assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
    assert!(
        String::from_utf8_lossy(&o.stderr).contains(UNDECIDED),
        "{}",
        desc(&o)
    );
    assert!(
        String::from_utf8_lossy(&o.stderr).contains("559e64b2"),
        "{}",
        desc(&o)
    );
}

/// A partial key list is never proof: a key outside its filled slots is
/// neither refused nor claimed, only noted. A key IN a filled slot is
/// checked against that slot.
#[test]
fn sparse_policy_never_claims_membership() {
    let d = tempfile::tempdir().unwrap();
    let card = stub_card(&d, X1, "m/48'/0'/0'/2'", Some("aabbccdd"), "3a7f6520");
    let o = verify(&card, &SPARSE, false);
    assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains(UNDECIDED), "{}", desc(&o));
    assert!(err.contains("3a7f6520"), "{}", desc(&o));

    let card = stub_card(&d, X0, "m/48'/0'/0'/2'", Some("73c5da0a"), "3a7f6520");
    let o = verify(&card, &SPARSE, false);
    assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
    assert!(
        !String::from_utf8_lossy(&o.stderr).contains(UNDECIDED),
        "{}",
        desc(&o)
    );
}

/// The stub comparison still comes first and is unchanged.
#[test]
fn stub_mismatch_unchanged() {
    let d = tempfile::tempdir().unwrap();
    let card = stub_card(&d, X0, "m/48'/0'/0'/2'", Some("73c5da0a"), "deadbeef");
    let o = verify(&card, &A, false);
    assert_eq!(o.status.code(), Some(1), "{}", desc(&o));
    assert!(
        String::from_utf8_lossy(&o.stderr).contains("policy_id_stubs"),
        "{}",
        desc(&o)
    );
}

/// Existing keyed-policy fixture with omitted origins in bh1119_keyed_policy.rs.
const ELIDED: [&str; 4] = [
    "md1p6exgqcqyppqqxppsg2z7z883w6pt24menw3tsf9m5rru59s2su80aw2q4wgdpapgfl4qfc9rz7fun3ljt",
    "md1p6exgqcymtcxjz9m806prlsm794tkxqs6806lhaeh6reknylagmwyjycf8044xtt9flsgykya2c8r5dns9",
    "md1p6exgqc2lmx9ayav9mj0jnn9svfgll7zvw5qnkxgeal5wa4wy86389z3gq870g9n6rjwcwymn7ze269dn3",
    "md1p6exgqcwq0vdczfyy55tqsd5576trsa3p40nfpd7hsyjyf7vlx6hk2j6ckr4wf0m3sxfhltklhr5l70",
];

// JSON readers must distinguish the scope of the check, without relying on stderr.
#[test]
fn membership_json_distinguishes_checked_and_stub_only() {
    let d = tempfile::tempdir().unwrap();
    for (xpub, path, fp, policy, stub, result) in [
        (
            X0,
            "m/48'/0'/0'/2'",
            "73c5da0a",
            A.as_slice(),
            "38bd7cec",
            "checked",
        ),
        (
            X0,
            "m/48'/0'/0'/2'",
            "73c5da0a",
            SPARSE.as_slice(),
            "3a7f6520",
            "checked",
        ),
        (
            X1,
            "m/48'/0'/0'/2'",
            "aabbccdd",
            SPARSE.as_slice(),
            "3a7f6520",
            "stub_only",
        ),
        (
            V2_84_MAIN,
            "m/84'/0'/0'",
            "73c5da0a",
            [TPL].as_slice(),
            "559e64b2",
            "stub_only",
        ),
    ] {
        let card = stub_card(&d, xpub, path, Some(fp), stub);
        let o = verify(&card, policy, true);
        assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!(v["schema_version"], 1);
        assert_eq!(v["ok"], true);
        assert_eq!(
            v["membership"],
            serde_json::json!([{"policy_id_stub":stub, "result":result}])
        );
        assert_eq!(
            String::from_utf8_lossy(&o.stderr).contains(UNDECIDED),
            result == "stub_only"
        );

        let o = mk()
            .args(["verify", "--in", &card, "--json", "--policy-id-stub", stub])
            .output()
            .unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
        let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
        assert!(v.get("membership").is_none());
    }
}

#[test]
fn membership_json_preserves_policy_order_ignoring_bare_stubs() {
    let o = mk()
        .args([
            "encode",
            "--xpub",
            X0,
            "--origin-path",
            "m/48'/0'/0'/2'",
            "--origin-fingerprint",
            "73c5da0a",
            "--policy-id-stub",
            "38bd7cec",
            "--policy-id-stub",
            "deadbeef",
            "--policy-id-stub",
            "559e64b2",
        ])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("card");
    std::fs::write(&file, o.stdout).unwrap();
    let mut cmd = mk();
    cmd.args(["verify", "--json", "--in"]).arg(file).args([
        "--policy-id-stub",
        "deadbeef",
        "--from-md1",
        TPL,
    ]);
    for c in A {
        cmd.args(["--from-md1", c]);
    }
    let o = cmd.output().unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", desc(&o));
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(
        v["membership"],
        serde_json::json!([
            {"policy_id_stub":"559e64b2","result":"stub_only"},
            {"policy_id_stub":"38bd7cec","result":"checked"}
        ])
    );
}

#[test]
fn verify_missing_origin_preserves_mismatch_and_explains_recovery() {
    let d = tempfile::tempdir().unwrap();
    let card = stub_card(&d, X0, "m/48'/0'/9'/2'", Some("73c5da0a"), "38bd7cec");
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
