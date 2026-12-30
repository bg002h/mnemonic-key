//! bughunt-1119 F-E (design/FIX_mk_fe_keyed_policy.md): `mk encode` keyed-policy
//! membership, repeated key records and repeated ties (bh-mk-I2, bh-mk-I15,
//! sweep-1122 row 15). Each test fn is named exactly as its row in the
//! FIX's section 5; the rows' shell twin is `scripts/mk-fe-keyed-policy-rows.sh`.
//! Public keys only.

use std::path::Path;
use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;

const X0: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
const X1: &str = "xpub6DzhyrnFFYQ1HimDiM388xHnDiRPNdZJFBmmxge3Y1WWcHLtMJLfRuhRHqnQCPbTj3fGKTuKFLHzzwpJkp5Dtc3UtLKZKaVZe1yqMBXd6Vk";
const X2: &str = "xpub6EGx8sPr9FxPPE1rbZazhqWwpMXA3Hf5DYKtZbL7c4BSddzmQktp96UaTvecEkoCZysuaj79GMCFZYT1KKk7Ph2M3Kf5g8B82KZ8TZ9SKQR";
const TV1M: &str = "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8";
const LEAFM: &str = "xpub661MyMwAqRbcEYS8w7XLSVeEsBXy79zSzH1J8vCdxAZningWLdN3zgtU6QzvJsNBNF5QPBBBg1yVF2LKrcfGdJq86PeLWDMUCYatZPzQu8R";
/// X0's chain code and key re-serialized at depth 0 (parent fp 00000000, child 0).
const X0D0: &str = "xpub661MyMwAqRbcGQnC8zMGwRc4EXYJCgXrxx9kXtw1RXqu4TcW26PxHqssgp6sU4N5CR5o9QcUZPG31fzPeUHEVPkFit1WpVZTmqZLzpvZG2s";
const P0: &str = "48'/0'/0'/2'";
const M0: &str = "m/48'/0'/0'/2'";
const M1: &str = "m/48'/0'/1'/2'";
const M9: &str = "m/48'/0'/9'/2'";
const MSIG: &str = "m/48'/1'/0'/2'";

const A: [&str; 5] = [
    "md1ps5ss3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sg8ujjpvj8vjsdd",
    "md1ps5ss3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes9lww0utxdwn8q",
    "md1ps5ss3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqndn6jp35lg09y",
    "md1ps5ss3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9q79j4slhxp3rhg",
    "md1ps5ss3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfytcxvah29jql",
];
const SPARSE: [&str; 3] = [
    "md1p68djqsqypfdsssj5qqcyxppgtgfeutks2x4zjqqqqqq9m5rru59s2sux6pn27t70435j",
    "md1p68djqsy80aw2q4wgdpapgfl4pkhsdyytkwl5z8lphut2hvvpp5wl4lvu0q0yqds9shmz",
    "md1p68djqstmn058ndxfl63kufyfsjwlt2vkk2nlqmlvch5n4shwf72glx5mwfv9dt3n7",
];
const REP: [&str; 5] = [
    "md1pmv6h3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sgg7ag4a0x0dncd",
    "md1pmv6h3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes2ap5mdk8w3sjq",
    "md1pmv6h3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqq9m5rq6jhqw3ytxqe68",
    "md1pmv6h3qd72zc9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs680cmwqvfsh39q3rg",
    "md1pmv6h3q30m7umapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jjqhzyx8v4jp8gu2",
];
const NOFP: [&str; 4] = [
    "md1pe8rfqcqypfdsssj5qqcyxppf4c5sqqqqqqhwsv0jskp2rsal4egz4ep5859p875x67psyknkujqgmzf0q",
    "md1pe8rfqcxgghvalgy07r0ck4wcczrgalt7lhxlg0x6vnl4rdcjgnpya7k5edv487ph7e3gs7jv7st75lfdv",
    "md1pe8rfqct5n4shwf72vqqqqqqn9svfgll7zvw5qnkxgeal5wa4wy86389z3gq870g9n6rs9wen273zstzps",
    "md1pe8rfqcd8wq0vdczfyy55tqsd5576trsa3p40nfpd7hsyjyf7vlx6hk2j6ckr4wf0m3sqgg75yh0kdx8qh",
];
const ELIDED: [&str; 4] = [
    "md1pagutqcqyppqqxppsg2z7z883w6pt24menwnt3fqqqqqqpwaqcl9pvz58pmltjs9tjrg0g2qcceg2p05qfnk7",
    "md1pagutqcx0agd4urfpzanhaq3lcdlz64mrqgdrha0m7umapumfj075dhzfzvynh66n94j5lcygtrceackcw3eu",
    "md1pagutqc2lmx9ayav9mj0jnqqqqqqyevrz28llsnr4qya3jx00arhdt3p75feg52qpln6pv7sk37vu86f7kq6r",
    "md1pagutqcvunhq8kxupyjz229sgx620d93cwcs6he5skltczfzylx0ndtm9fdvtp6hyhacc2xv6gnptd9gvh",
];
const SIGNET: [&str; 5] = [
    "md1pnj4spqqypfds3cf2qqvzrqs59uyw0za5zk4thnxaxhzjqqqqqqza6p372zcq7v4ge62985c0w",
    "md1pnj4spqx58pmltjs9tjrg0g2z0agd4urfpzanhaq3lcdlz64mrqgdrha0m7uctpms54h0enwgz",
    "md1pnj4spqf7s7d5e8l2xm3y3xzfmadfj6e20ur0anz7jwkzae8efsqqqqqzvkpsdrzezreyu7f3n",
    "md1pnj4spqvj3lluycagp8vv3nmlgam2ug04zw29zsq0u7st858yacpa3hqfysjsg8lv68gkr8ys3",
    "md1pnj4spq3gkpqmffa5k8pmzr2lxjzma0qfygnue7d40v4943v82ujlhrqa7d2e323nl8qq",
];

/// The wallet of `A`, `NOFP`, `ELIDED` and `SIGNET`: `wsh(multi(2,X0,X1))`,
/// whatever origins they state. From the spec's own script (`tie2.py`).
const WALLET_A: &str = "7d0c6b00";

struct Out {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

/// A temp dir holding every fixture md1 file and key file of the FIX's section 5.
fn fx() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let w = |n: &str, s: String| std::fs::write(d.path().join(n), s).unwrap();
    let lines = |c: &[&str]| c.join("\n") + "\n";
    w("a.md1", lines(&A));
    w("sparse.md1", lines(&SPARSE));
    w("rep.md1", lines(&REP));
    w("nofp.md1", lines(&NOFP));
    w("elided.md1", lines(&ELIDED));
    w("signet.md1", lines(&SIGNET));
    w(
        "twice.txt",
        format!("[73c5da0a/{P0}]{X0}\n[73c5da0a/{P0}]{X0}\n"),
    );
    w(
        "twice_h.txt",
        format!("[73c5da0a/{P0}]{X0}\n# same record, h spelling\n[73c5da0a/48h/0h/0h/2h]{X0}\n"),
    );
    w(
        "rep13.txt",
        format!("[73c5da0a/{P0}]{X0}\n[73c5da0a/48'/0'/1'/2']{X1}\n[73c5da0a/{P0}]{X0}\n"),
    );
    w(
        "twoorigins.txt",
        format!("[73c5da0a/{P0}]{X0}\n[73c5da0a/48'/0'/1'/2']{X0}\n"),
    );
    w(
        "twokeys.txt",
        format!("[73c5da0a/{P0}]{X0}\n\n[73c5da0a/{P0}]{X1}\n"),
    );
    w(
        "twomasters.txt",
        format!("[3442193e/]{TV1M}\n[3442193e/]{LEAFM}\n"),
    );
    w("batch9.txt", format!("[73c5da0a/48'/0'/9'/2']{X0}\n"));
    w(
        "distinct.txt",
        format!("[73c5da0a/{P0}]{X0}\n[73c5da0a/48'/0'/1'/2']{X1}\n[73c5da0a/48'/0'/2'/2']{X2}\n"),
    );
    w(
        "cosigners.txt",
        format!("[73c5da0a/{P0}]{X0}\n[aabbccdd/{P0}]{X1}\n"),
    );
    d
}

fn run_in(dir: &Path, args: &[&str], stdin: Option<&str>) -> Out {
    use std::io::Write;
    use std::process::Stdio;
    let mut c = Command::cargo_bin("mk").unwrap();
    c.current_dir(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut ch = c.spawn().unwrap();
    {
        let mut si = ch.stdin.take().unwrap();
        if let Some(s) = stdin {
            si.write_all(s.as_bytes()).unwrap();
        }
    }
    let o = ch.wait_with_output().unwrap();
    Out {
        code: o.status.code(),
        stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
    }
}

fn run(args: &[&str]) -> Out {
    let d = fx();
    run_in(d.path(), args, None)
}

/// `--xpub` card flags followed by `extra`.
fn card<'a>(x: &'a str, path: &'a str, fp: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut v = vec![
        "encode",
        "--xpub",
        x,
        "--origin-path",
        path,
        "--origin-fingerprint",
        fp,
    ];
    v.extend_from_slice(extra);
    v
}

/// The exit-code spec §3 class of each refusal text: a card whose origin
/// contradicts its own keyed policy is a comparison that came out no (1, test
/// 4); a repeated record, key or origin, and a policy that repeats a key,
/// are invalid inputs (2).
fn class_of(text: &str) -> (i32, &'static str) {
    if text.contains("contradicts its own policy") {
        (1, "Mismatch")
    } else {
        (2, "InvalidInput")
    }
}

fn refused(o: &Out, text: &str) {
    assert_eq!(o.code, Some(class_of(text).0), "stderr: {}", o.stderr);
    assert_eq!(o.stdout, "", "nothing on stdout");
    assert_eq!(o.stderr, format!("error: {text}\n"));
}

fn mints(o: &Out) {
    assert_eq!(o.code, Some(0), "stderr: {}", o.stderr);
    assert!(o.stdout.starts_with("mk1"), "stdout: {}", o.stdout);
}

fn t_path(x: &str, n: u32, tie: &str, policy: &str, card: &str) -> String {
    format!(
        "xpub {x} is @{n} of the wallet policy with wallet tie {tie}, whose origin path for it is {policy}; the card declares {card}. A card whose origin contradicts its own policy is refused; no card was minted."
    )
}
fn t_path_std(x: &str, n: u32, tie: &str, policy: &str, card: &str) -> String {
    format!(
        "xpub {x} is @{n} of the wallet policy with wallet tie {tie}, which states no origin path for it, so its policy id uses the standard origin path for its template, {policy}; the card declares {card}. A card whose origin contradicts its own policy is refused; no card was minted. If {card} is this key's origin, re-encode the md1 with the keys' real origins (md encode --path, or the origin in the template) and mint against the new md1."
    )
}
fn t_fp(x: &str, n: u32, tie: &str, policy_fp: &str, card_fp: &str) -> String {
    format!(
        "xpub {x} is @{n} of the wallet policy with wallet tie {tie}, whose master fingerprint for it is {policy_fp}; the card declares {card_fp}. A card whose origin contradicts its own policy is refused; no card was minted."
    )
}
fn t_repkey(tie: &str, x: &str, slots: &str) -> String {
    format!(
        "the wallet policy with wallet tie {tie} holds xpub {x} at {slots}; BIP 388 requires the keys of a policy to be pairwise distinct, so the policy is refused and no card was minted."
    )
}
fn t_rec(src: &str, j: u32, i: u32) -> String {
    format!(
        "--keys {}:{j}: this record repeats line {i}; a key is carded once, so a repeated record is refused and no card was minted.",
        if src == "<stdin>" { src } else { "file" }
    )
}
fn t_key2(src: &str, j: u32, i: u32, origin: &str) -> String {
    format!(
        "--keys {}:{j}: this record's key is also on line {i}, with origin {origin}; one key has one origin, so the two records contradict each other and no card was minted.",
        if src == "<stdin>" { src } else { "file" }
    )
}
fn t_origin2(src: &str, j: u32, origin: &str, i: u32) -> String {
    format!(
        "--keys {}:{j}: this record's origin {origin} is also on line {i}, with a different key; one origin derives one key (BIP 32), so the two records contradict each other and no card was minted.",
        if src == "<stdin>" { src } else { "file" }
    )
}
/// M4 of the wallet tie spec: a policy card that lacks a key names no wallet.
fn t_no_key(place: u8) -> String {
    format!(
        "the policy card holds no key for @{place}, so the wallet has no name yet: it needs every key. Give the policy card with all keys, or make a card that names no wallet with --untied"
    )
}
fn json_err(text: &str) -> String {
    let (code, kind) = class_of(text);
    format!(
        "{{\"error\":{{\"details\":null,\"exit_code\":{code},\"kind\":\"{kind}\",\"message\":\"{text}\"}},\"schema_version\":1}}\n"
    )
}

// ---- bh-mk-I2: card origin against its own keyed policy ----

#[test]
fn fe_i2_path_contradicts_policy() {
    let o = run(&card(X0, M9, "73c5da0a", &["--from-md1-set", "a.md1"]));
    refused(&o, &t_path(X0, 0, WALLET_A, M0, M9));
}

#[test]
fn fe_i2_path_contradicts_policy_json() {
    let o = run(&card(
        X0,
        M9,
        "73c5da0a",
        &["--from-md1-set", "a.md1", "--json"],
    ));
    assert_eq!(o.code, Some(1));
    assert_eq!(o.stderr, "");
    assert_eq!(o.stdout, json_err(&t_path(X0, 0, WALLET_A, M0, M9)));
}

#[test]
fn fe_i2_fingerprint_contradicts_policy() {
    let o = run(&card(X0, M0, "deadbeef", &["--from-md1-set", "a.md1"]));
    refused(&o, &t_fp(X0, 0, WALLET_A, "73c5da0a", "deadbeef"));
}

#[test]
fn fe_i2_second_slot_contradicts_policy() {
    let o = run(&card(X1, M1, "73c5da0a", &["--from-md1-set", "a.md1"]));
    refused(&o, &t_path(X1, 1, WALLET_A, M0, M1));
}

/// A policy card without every key is refused before the origin is compared.
#[test]
fn fe_i2_sparse_policy_is_refused_for_its_missing_key() {
    for path in [M0, M9] {
        let o = run(&card(
            X0,
            path,
            "73c5da0a",
            &["--from-md1-set", "sparse.md1"],
        ));
        refused(&o, &t_no_key(1));
    }
}

#[test]
fn fe_i2_batch_record_contradicts_policy() {
    let o = run(&["encode", "--keys", "batch9.txt", "--from-md1-set", "a.md1"]);
    refused(&o, &t_path(X0, 0, WALLET_A, M0, M9));
}

#[test]
fn fe_i2_policy_repeats_key() {
    let o = run(&card(X0, M0, "73c5da0a", &["--from-md1-set", "rep.md1"]));
    refused(&o, &t_repkey("9235431a", X0, "@0, @1"));
}

#[test]
fn fe_i2_elided_origin_path_contradicts_policy() {
    let o = run(&card(X0, M9, "73c5da0a", &["--from-md1-set", "elided.md1"]));
    refused(&o, &t_path_std(X0, 0, WALLET_A, M0, M9));
}

#[test]
fn fe_i2_elided_origin_signet_card() {
    let o = run(&card(
        X0,
        MSIG,
        "73c5da0a",
        &["--from-md1-set", "elided.md1"],
    ));
    refused(&o, &t_path_std(X0, 0, WALLET_A, M0, MSIG));
}

#[test]
fn fe_i2_elided_origin_master_card() {
    let o = run(&[
        "encode",
        "--xpub",
        X0D0,
        "--origin-path",
        "m",
        "--privacy-preserving",
        "--from-md1-set",
        "elided.md1",
    ]);
    refused(&o, &t_path_std(X0D0, 0, WALLET_A, M0, "m"));
}

// ---- sweep row 15: key-record set checks ----

#[test]
fn fe_keys_identical_record_twice() {
    let o = run(&["encode", "--keys", "twice.txt", "--tie", "deadbeef"]);
    refused(&o, &t_rec("twice.txt", 2, 1));
}

#[test]
fn fe_keys_identical_record_h_spelling() {
    let o = run(&["encode", "--keys", "twice_h.txt", "--tie", "deadbeef"]);
    refused(&o, &t_rec("twice_h.txt", 3, 1));
}

#[test]
fn fe_keys_one_key_two_origins() {
    let o = run(&["encode", "--keys", "twoorigins.txt", "--tie", "deadbeef"]);
    refused(
        &o,
        &t_key2("twoorigins.txt", 2, 1, &format!("[73c5da0a/{P0}]")),
    );
}

#[test]
fn fe_keys_one_origin_two_keys() {
    let o = run(&["encode", "--keys", "twokeys.txt", "--tie", "deadbeef"]);
    refused(
        &o,
        &t_origin2("twokeys.txt", 3, &format!("[73c5da0a/{P0}]"), 1),
    );
}

#[test]
fn fe_keys_one_origin_two_masters() {
    let o = run(&["encode", "--keys", "twomasters.txt", "--tie", "deadbeef"]);
    refused(&o, &t_origin2("twomasters.txt", 2, "[3442193e/]", 1));
}

#[test]
fn fe_keys_in_flag_and_stdin_same_checks() {
    let d = fx();
    let body = std::fs::read_to_string(d.path().join("twice.txt")).unwrap();
    let o = run_in(
        d.path(),
        &["encode", "--in", "-", "--tie", "deadbeef"],
        Some(&body),
    );
    // The record checks name the flag that read standard input (MKE-W2).
    refused(&o, &t_rec("<stdin>", 2, 1).replacen("--keys", "--in", 1));
}

#[test]
fn fe_keys_identical_record_non_adjacent() {
    let o = run(&["encode", "--keys", "rep13.txt", "--tie", "deadbeef"]);
    refused(&o, &t_rec("rep13.txt", 3, 1));
}

// ---- one tie from two sources ----

/// Two sources with one tie are one tie (M7 of the wallet tie spec), and their
/// order does not matter: the refusal "is bound twice" is gone.
#[test]
fn fe_tie_from_two_sources_is_one_tie() {
    let mint = |extra: &[&str]| {
        let o = run(&card(X0, M0, "73c5da0a", extra));
        mints(&o);
        o.stdout
    };
    let one = mint(&["--from-md1-set", "a.md1"]);
    let a = ["--from-md1-set", "a.md1"];
    let tie = ["--tie", WALLET_A];
    for (x, y) in [
        (a, a),
        (a, tie),
        (tie, tie),
        (a, ["--from-md1-set", "nofp.md1"]),
    ] {
        assert_eq!(mint(&[x, y].concat()), one, "{x:?} {y:?}");
    }
    let dead = ["--tie", "deadbeef"];
    let two = mint(&[tie, dead].concat());
    assert_ne!(two, one);
    assert_eq!(mint(&[dead, tie].concat()), two);
    assert_eq!(mint(&[dead, a, dead].concat()), two);
}

// ---- controls: unchanged ----

#[test]
fn fe_control_true_origin_mints() {
    let o = run(&card(X0, M0, "73c5da0a", &["--from-md1-set", "a.md1"]));
    mints(&o);
    assert!(
        o.stderr.contains("1 of them carded here, 1 not carded"),
        "{}",
        o.stderr
    );
}

#[test]
fn fe_control_privacy_preserving_mints() {
    let o = run(&[
        "encode",
        "--xpub",
        X0,
        "--origin-path",
        M0,
        "--privacy-preserving",
        "--from-md1-set",
        "a.md1",
    ]);
    mints(&o);
}

#[test]
fn fe_control_policy_without_fingerprints_mints() {
    let o = run(&card(X0, M0, "deadbeef", &["--from-md1-set", "nofp.md1"]));
    mints(&o);
}

#[test]
fn fe_control_complete_policy_nonmember_refused() {
    let o = run(&card(
        X2,
        "m/48'/0'/2'/2'",
        "73c5da0a",
        &["--from-md1-set", "a.md1"],
    ));
    assert_eq!(o.code, Some(1));
    assert_eq!(o.stdout, "");
    assert!(
        o.stderr
            .contains("is not a cosigner of the wallet policy with wallet tie 7d0c6b00"),
        "{}",
        o.stderr
    );
}

#[test]
fn fe_control_distinct_records_mint() {
    let o = run(&["encode", "--keys", "distinct.txt", "--tie", "deadbeef"]);
    mints(&o);
    assert!(o.stderr.contains("card 3 of 3"), "{}", o.stderr);
}

#[test]
fn fe_control_both_cosigners_mint() {
    let o = run(&[
        "encode",
        "--keys",
        "cosigners.txt",
        "--from-md1-set",
        "a.md1",
    ]);
    mints(&o);
    assert!(o.stderr.contains("card 2 of 2"), "{}", o.stderr);
    assert!(
        !o.stderr.contains("not carded"),
        "no coverage note: {}",
        o.stderr
    );
}

#[test]
fn fe_control_md_default_elided_origin_mints() {
    let o = run(&card(X0, M0, "73c5da0a", &["--from-md1-set", "elided.md1"]));
    mints(&o);
    assert!(
        o.stderr
            .contains("wallet 7d0c6b00 has 2 cosigner(s); 1 of them carded here, 1 not carded"),
        "{}",
        o.stderr
    );
}

#[test]
fn fe_control_signet_card_against_path_md1_mints() {
    let o = run(&card(
        X0,
        MSIG,
        "73c5da0a",
        // X0 is an xpub at a coin-type-1 path: the network rule needs the flag.
        &[
            "--from-md1-set",
            "signet.md1",
            "--accept-coin-type-mismatch",
        ],
    ));
    mints(&o);
    assert!(
        o.stderr
            .contains("wallet 7d0c6b00 has 2 cosigner(s); 1 of them carded here, 1 not carded"),
        "{}",
        o.stderr
    );
}

// ---- bh-mk-I15: in-process fixtures, no sibling md binary ----

fn chunks_a() -> Vec<String> {
    A.iter().map(|s| s.to_string()).collect()
}

/// KEYED_POLICY_A with @1's key dropped, re-split.
fn chunks_sparse() -> Vec<String> {
    let refs: Vec<&str> = A.to_vec();
    let mut d = md_codec::reassemble(&refs).unwrap();
    let pk = d.tlv.pubkeys.as_mut().unwrap();
    assert_eq!(pk.len(), 2, "fixture must start complete");
    pk.retain(|(i, _)| *i == 0);
    md_codec::split(&d).unwrap()
}

fn mint_from(x: &str, path: &str, chunks: &[String]) -> Out {
    let mut args = vec![
        "encode",
        "--xpub",
        x,
        "--origin-fingerprint",
        "73c5da0a",
        "--origin-path",
        path,
        "--group-size",
        "0",
    ];
    for c in chunks {
        args.push("--from-md1");
        args.push(c);
    }
    let d = tempfile::tempdir().unwrap();
    run_in(d.path(), &args, None)
}

#[test]
fn fe_i15_short_coverage_note_is_printed() {
    let o = mint_from(X0, M0, &chunks_a());
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(
        o.stderr.contains("1 of them carded here, 1 not carded"),
        "{}",
        o.stderr
    );
}

#[test]
fn fe_i15_nonmember_of_complete_policy_is_refused() {
    let o = mint_from(X2, "m/48'/0'/2'/2'", &chunks_a());
    assert!(
        o.code == Some(1) && o.stderr.contains("is not a cosigner"),
        "{}",
        o.stderr
    );
}

#[test]
fn fe_i15_sparse_policy_is_refused_for_every_key() {
    let ch = chunks_sparse();
    for (key, path) in [(X0, M0), (X1, M1)] {
        refused(&mint_from(key, path, &ch), &t_no_key(1));
    }
}
