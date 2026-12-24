//! The network rule in mk (SPEC_network_rule_rest_v0_1 §1, §2, §3.1): the coin
//! type of an origin path (`0h`/`1h`) against the key's network, in `mk encode`
//! and `mk address`. The `r8d_*` fns are the SPEC §5 rows of the same number.
//! Published test words only ("abandon ... about", BIP-84).

use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;
use bitcoin::NetworkKind;
use bitcoin::bip32::Xpub;

/// BIP-84 test vector, account 0 (`m/84'/0'/0'`).
const X: &str = "xpub6CatWdiZiodmUeTDp8LT5or8nmbKNcuyvz7WyksVFkKB4RHwCD3XyuvPEbvqAQY3rAPshWcMLoP2fMFMKHPJ4ZeZXYVUhLv1VMrjPC7PW6V";
const ADDR0: &str = "bc1qcr8te4kr609gcawutmrza0j4xv80jy8z306fyu";

/// `X` at `m/84'/1'/0'`, minted by mk 0.19.0 (stub 00000000, fp 73c5da0a).
const CARD_X_C1: [&str; 2] = [
    "mk1qphcqmpqqsqsqqqqqpeutks2zvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8qq24s8h4fk2lq2y6",
    "mk1qphcqmpp0f30mtxzd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6nwlqrw3uq6pjkkt34stcn",
];

const ACCEPT: &str = "--accept-coin-type-mismatch";

/// Three other published cosigner keys, depth 4, child `2'` (`bh1119_keyed_policy`).
const B0: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";
const B1: &str = "xpub6DzhyrnFFYQ1HimDiM388xHnDiRPNdZJFBmmxge3Y1WWcHLtMJLfRuhRHqnQCPbTj3fGKTuKFLHzzwpJkp5Dtc3UtLKZKaVZe1yqMBXd6Vk";
const B2: &str = "xpub6EGx8sPr9FxPPE1rbZazhqWwpMXA3Hf5DYKtZbL7c4BSddzmQktp96UaTvecEkoCZysuaj79GMCFZYT1KKk7Ph2M3Kf5g8B82KZ8TZ9SKQR";

/// A key with the test-network version bytes (the spec's `$T` role).
fn testnet(xpub: &str) -> String {
    let mut x: Xpub = xpub.parse().unwrap();
    x.network = NetworkKind::Test;
    x.to_string()
}

fn t() -> String {
    testnet(X)
}

struct Out {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

fn mk(args: &[&str]) -> Out {
    let o = Command::cargo_bin("mk")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    Out {
        code: o.status.code(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

fn encode<'a>(xpub: &'a str, path: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut a = vec![
        "encode",
        "--xpub",
        xpub,
        "--origin-path",
        path,
        "--origin-fingerprint",
        "73c5da0a",
        "--policy-id-stub",
        "00000000",
    ];
    a.extend_from_slice(extra);
    a
}

/// S-KEY without the `error: ` prefix, for a key of `mk encode`.
fn s_key(n: usize, path: &str, key_is_main: bool) -> String {
    let (pc, c, kc, pfx, c2) = if key_is_main {
        ("test-network", 1, "mainnet", "xpub", 0)
    } else {
        ("mainnet", 0, "test-network", "tpub", 1)
    };
    let net = if key_is_main {
        "mainnet"
    } else {
        "a test network"
    };
    format!(
        "network mismatch (coin type): key @{n}'s path {path} is a {pc} path (coin type {c}h), \
         but key @{n} is a {kc} key ({pfx}). Nothing was written. If this wallet already exists, \
         change neither key nor path (another path is another wallet): add \
         --accept-coin-type-mismatch; the output is then for {net} and this warning is printed \
         every time. Only for a new wallet whose path is a mistake: export the key again from its \
         signer at the {kc} path (coin type {c2}h)."
    )
}

/// S-KEY without the `error: ` prefix, for the card of `mk address`; `net` is
/// the SPEC's `<net>`.
fn s_key_card(path: &str, key_is_main: bool, net: &str) -> String {
    let (pc, c, kc, pfx, c2) = if key_is_main {
        ("test-network", 1, "mainnet", "xpub", 0)
    } else {
        ("mainnet", 0, "test-network", "tpub", 1)
    };
    format!(
        "network mismatch (coin type): the mk1 card's path {path} is a {pc} path (coin type \
         {c}h), but the mk1 card is a {kc} key ({pfx}). Nothing was written. If this wallet \
         already exists, change neither key nor path (another path is another wallet): add \
         --accept-coin-type-mismatch; the output is then for {net} and this warning is printed \
         every time. Only for a new wallet whose path is a mistake: export the key again from its \
         signer at the {kc} path (coin type {c2}h), and make the mk1 card again from that key."
    )
}

/// A tpub card at a mainnet path: `--network` names `<net>`, regtest reads
/// regtest; without it, `a test network`.
#[test]
fn netrule_address_names_the_given_network() {
    let t = t();
    let card = mk(&encode(&t, "m/84'/0'/0'", &[ACCEPT]));
    assert_eq!(card.code, Some(0), "{}", card.stderr);
    for (given, net) in [
        (Some("regtest"), "regtest"),
        (Some("signet"), "signet"),
        (Some("testnet"), "testnet"),
        (None, "a test network"),
    ] {
        let mut args = vec!["address"];
        args.extend(card.stdout.lines());
        args.extend(["--count", "1"]);
        if let Some(n) = given {
            args.extend(["--network", n]);
        }
        refused(&mk(&args), &[s_key_card("m/84h/0h/0h", false, net)]);
        args.push(ACCEPT);
        let o = mk(&args);
        assert_eq!(o.code, Some(0), "{}", o.stderr);
        assert_eq!(
            lines_of(&o.stderr)[0],
            format!(
                "warning: network mismatch (coin type) accepted with \
                 --accept-coin-type-mismatch: the mk1 card's path m/84h/0h/0h is a mainnet path; \
                 the output is for {net}. A signer or recovery tool that looks only at \
                 test-network paths will not find coins sent here."
            )
        );
    }
}

const S_OK_X_AT_1H: &str = "warning: network mismatch (coin type) accepted with \
    --accept-coin-type-mismatch: key @0's path m/84h/1h/0h is a test-network path; the output is \
    for mainnet. A signer or recovery tool that looks only at mainnet paths will not find coins \
    sent here.";

const S_OK_T_AT_0H: &str = "warning: network mismatch (coin type) accepted with \
    --accept-coin-type-mismatch: key @0's path m/84h/0h/0h is a mainnet path; the output is for a \
    test network. A signer or recovery tool that looks only at test-network paths will not find \
    coins sent here.";

fn refused(o: &Out, lines: &[String]) {
    assert_eq!(o.code, Some(8), "{}", o.stderr);
    assert_eq!(o.stdout, "");
    let want: Vec<String> = lines.iter().map(|l| format!("error: {l}\n")).collect();
    assert_eq!(o.stderr, want.concat());
}

fn lines_of(s: &str) -> Vec<&str> {
    s.lines().collect()
}

#[test]
fn r8d_3() {
    let o = mk(&encode(X, "m/84'/1'/0'", &[]));
    refused(&o, &[s_key(0, "m/84h/1h/0h", true)]);
    let o = mk(&encode(X, "m/84'/1'/0'", &[ACCEPT]));
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_eq!(lines_of(&o.stdout), CARD_X_C1, "the card is today's");
    assert_eq!(lines_of(&o.stderr)[0], S_OK_X_AT_1H);
    assert_eq!(o.stderr.matches("coin type").count(), 1, "{}", o.stderr);
}

#[test]
fn r8d_4() {
    let t = t();
    let o = mk(&encode(&t, "m/84'/0'/0'", &[]));
    refused(&o, &[s_key(0, "m/84h/0h/0h", false)]);
    let o = mk(&encode(&t, "m/84'/0'/0'", &[ACCEPT]));
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(o.stdout.starts_with("mk1qp"), "{}", o.stdout);
    assert_eq!(lines_of(&o.stderr)[0], S_OK_T_AT_0H);
}

/// A control mints, says nothing about a coin type, and the flag changes nothing.
fn control(path: &str) {
    let o = mk(&encode(X, path, &[]));
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(o.stdout.starts_with("mk1qp"), "{}", o.stdout);
    assert!(!o.stderr.contains("coin type"), "{}", o.stderr);
    let f = mk(&encode(X, path, &[ACCEPT]));
    assert_eq!((f.code, f.stdout, f.stderr), (o.code, o.stdout, o.stderr));
}

#[test]
fn r8d_5() {
    control("m/84'/0'/0'");
}

#[test]
fn r8d_6() {
    control("m/45'/1'/0'");
}

#[test]
fn r8d_8() {
    let t = t();
    let o = mk(&encode(&t, "m/84'/0'/0'", &["--json"]));
    assert_eq!(o.code, Some(8), "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "Refused");
    assert_eq!(v["error"]["exit_code"], 8);
    assert_eq!(v["error"]["message"], s_key(0, "m/84h/0h/0h", false));
    assert_eq!(o.stderr, "");

    // With the flag, stdout is the object of today and S-OK goes to stderr.
    let f = mk(&encode(&t, "m/84'/0'/0'", &["--json", ACCEPT]));
    assert_eq!(f.code, Some(0), "{}", f.stderr);
    let v: serde_json::Value = serde_json::from_str(&f.stdout).unwrap();
    assert!(v["mk1_strings"].is_array(), "{}", f.stdout);
    assert_eq!(lines_of(&f.stderr)[0], S_OK_T_AT_0H);
}

#[test]
fn r8d_10() {
    let mut args = vec!["address"];
    args.extend(CARD_X_C1);
    args.extend(["--address-type", "p2wpkh", "--count", "1"]);
    let o = mk(&args);
    refused(&o, &[s_key_card("m/84h/1h/0h", true, "mainnet")]);
    let mut j = args.clone();
    j.push("--json");
    let o = mk(&j);
    assert_eq!(o.code, Some(8), "{}", o.stderr);
    let v: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "Refused");

    args.push(ACCEPT);
    let o = mk(&args);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(o.stdout.contains(ADDR0), "{}", o.stdout);
    assert_eq!(
        lines_of(&o.stderr)[0],
        "warning: network mismatch (coin type) accepted with --accept-coin-type-mismatch: the \
         mk1 card's path m/84h/1h/0h is a test-network path; the output is for mainnet. A signer \
         or recovery tool that looks only at mainnet paths will not find coins sent here."
    );
}

/// The hard check (`--network` against the key) comes first, prints no coin-type
/// line, and the flag does not waive it.
#[test]
fn netrule_hard_mismatch_first() {
    for extra in [&[][..], &[ACCEPT][..]] {
        let mut args = vec!["address"];
        args.extend(CARD_X_C1);
        args.extend(["--address-type", "p2wpkh", "--network", "testnet"]);
        args.extend_from_slice(extra);
        let o = mk(&args);
        assert_eq!(o.code, Some(8), "{}", o.stderr);
        assert!(o.stderr.contains("disagrees with the xpub"), "{}", o.stderr);
        assert!(!o.stderr.contains("coin type"), "{}", o.stderr);
    }
}

/// One mismatched key in a batch mints no card at all; `--out` is not touched;
/// one line per mismatched key, numbered in input order.
#[test]
fn netrule_batch_mints_nothing() {
    let d = tempfile::tempdir().unwrap();
    let keys = d.path().join("keys.txt");
    let out = d.path().join("out.mk1");
    std::fs::write(
        &keys,
        format!(
            "[73c5da0a/48'/0'/0'/2']{B0}\n[73c5da0a/48'/1'/0'/2']{B1}\n\
             [deadbeef/48'/0'/0'/2']{}\n",
            testnet(B2)
        ),
    )
    .unwrap();
    std::fs::write(&out, "old\n").unwrap();
    let args = [
        "encode",
        "--keys",
        keys.to_str().unwrap(),
        "--policy-id-stub",
        "00000000",
        "--out",
        out.to_str().unwrap(),
    ];
    let o = mk(&args);
    refused(
        &o,
        &[
            s_key(1, "m/48h/1h/0h/2h", true),
            s_key(2, "m/48h/0h/0h/2h", false),
        ],
    );
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "old\n");

    // `--json`: the message is every S-KEY line, without its prefix, in input
    // order, joined by one newline.
    let mut j = args.to_vec();
    j.push("--json");
    let o = mk(&j);
    assert_eq!(o.code, Some(8), "{}", o.stderr);
    assert_eq!(o.stderr, "");
    let v: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "Refused");
    assert_eq!(
        v["error"]["message"],
        format!(
            "{}\n{}",
            s_key(1, "m/48h/1h/0h/2h", true),
            s_key(2, "m/48h/0h/0h/2h", false)
        )
    );
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "old\n");

    let mut a = args.to_vec();
    a.push(ACCEPT);
    let o = mk(&a);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_eq!(o.stderr.matches("coin type").count(), 2, "{}", o.stderr);
    assert!(o.stderr.contains("key @1's path"), "{}", o.stderr);
    assert!(o.stderr.contains("key @2's path"), "{}", o.stderr);
}

/// An xpub and a tpub, each at its own coin type, are still minted.
#[test]
fn netrule_mixed_batch_each_at_its_own_coin_type_mints() {
    let d = tempfile::tempdir().unwrap();
    let keys = d.path().join("keys.txt");
    std::fs::write(
        &keys,
        format!(
            "[73c5da0a/48'/0'/0'/2']{B0}\n[73c5da0a/48'/1'/0'/2']{}\n",
            testnet(B1)
        ),
    )
    .unwrap();
    let o = mk(&[
        "encode",
        "--keys",
        keys.to_str().unwrap(),
        "--policy-id-stub",
        "00000000",
    ]);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(!o.stderr.contains("coin type"), "{}", o.stderr);
}

#[test]
fn netrule_help_says_it() {
    let help = "Go on when an origin path's coin type (0h or 1h) disagrees with its key or the \
                network; the output is for the run's network, every path is kept as written, and \
                a warning is printed each time";
    for (verb, exit) in [
        (
            "encode",
            "8 = refused (the output is one of the inputs, or a path's coin type disagrees with \
             its key)",
        ),
        (
            "address",
            "8 = refused (--network or the card's coin type disagrees with the xpub)",
        ),
    ] {
        let o = mk(&[verb, "--help"]);
        let flat = o.stdout.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(flat.contains(ACCEPT), "{verb}: {flat}");
        assert!(flat.contains(help), "{verb}: {flat}");
        assert!(flat.contains(exit), "{verb}: {flat}");
    }
}
