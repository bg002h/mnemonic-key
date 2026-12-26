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

/// `X` at `m/84'/1'/0'`, naming no wallet, fp 73c5da0a.
const CARD_X_C1: [&str; 2] = [
    "mk1ppv9jupqp3eutks2zvzg3vs70mejhk622ws2kgdemj2cd8zwj2skzx2wq0qw70l4q99vdyh5x0z8v4yslsp8q7nzlkkvyfljwl0fpa4kcymy",
    "mk1ppv9juppd65mvwcur9usdatwuqvq6z70r9nwrgk6xn6l8gy6ndskts9vp2daxd5krxfl0",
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
        "--untied",
    ];
    a.extend_from_slice(extra);
    a
}

/// S-KEY without the `error: ` prefix (SPEC section 2 with Amendment 3, C1).
/// `of` and `its` name the key, `key` is the one to look up; the last two are
/// the row of C1's table.
#[allow(clippy::too_many_arguments)]
fn s_key_text(
    of: &str,
    its: &str,
    key: &str,
    path: &str,
    key_is_main: bool,
    net: &str,
    again: &str,
    with_it: &str,
) -> String {
    let (pc, c, kc, pfx, c2, path_net, pfx2) = if key_is_main {
        (
            "test-network",
            1,
            "mainnet",
            "xpub",
            0,
            "a test network",
            "a tpub",
        )
    } else {
        (
            "mainnet",
            0,
            "test-network",
            "tpub",
            1,
            "mainnet",
            "an xpub",
        )
    };
    format!(
        "network mismatch (coin type): the path {path} of {of} is a {pc} path (coin type {c}h), \
         but {its} is a {kc} key ({pfx}). Nothing was written. If the key belongs to a wallet \
         that exists, look up the path of {key} in the wallet's own software. If it shows another \
         path, {again}. If it shows {path} and the wallet is on {net}, change neither key nor \
         path (another path is another wallet): add --accept-coin-type-mismatch; the output is \
         then for {net} and a warning is printed every time. If it shows {path} and the wallet is \
         on {path_net}, export the key again at {path} with its signer set to {path_net} \
         ({pfx2}), and {with_it}. For a new wallet, export the key from its signer, on {net} at a \
         path with coin type {c2}h or on {path_net} at one with coin type {c}h, and {with_it}."
    )
}

const FP: &str = "the key with fingerprint 73c5da0a";
const NO_FP: &str = "this key";
const THE_KEY: &str = "the key";

/// S-KEY for a key of `mk encode`: typed key and path.
fn s_key(of: &str, key: &str, path: &str, key_is_main: bool) -> String {
    let net = if key_is_main {
        "mainnet"
    } else {
        "a test network"
    };
    s_key_text(
        of,
        "the key",
        key,
        path,
        key_is_main,
        net,
        "rerun with the key and the path it shows",
        "rerun with that key and its path",
    )
}

/// S-KEY for the card of `mk address`: one mk1 card. `net` is the SPEC's `<net>`.
fn s_key_card(key: &str, path: &str, key_is_main: bool, net: &str) -> String {
    s_key_text(
        "the mk1 card",
        "its key",
        key,
        path,
        key_is_main,
        net,
        "make the mk1 card again with the key and the path it shows",
        "make the mk1 card again from that key and its path",
    )
}

/// `mk encode` of a card without a fingerprint.
fn encode_private<'a>(xpub: &'a str, path: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut a = vec![
        "encode",
        "--xpub",
        xpub,
        "--origin-path",
        path,
        "--privacy-preserving",
        "--untied",
    ];
    a.extend_from_slice(extra);
    a
}

/// `mk encode` of a card whose fingerprint is 00000000.
fn encode_zero_fp<'a>(xpub: &'a str, path: &'a str, extra: &[&'a str]) -> Vec<&'a str> {
    let mut a = vec![
        "encode",
        "--xpub",
        xpub,
        "--origin-path",
        path,
        "--origin-fingerprint",
        "00000000",
        "--untied",
    ];
    a.extend_from_slice(extra);
    a
}

/// `--json`: exit 8, nothing on stderr, and the message is exactly `want`.
fn refused_json(args: &[&str], want: &str) {
    let mut a = args.to_vec();
    a.push("--json");
    let o = mk(&a);
    assert_eq!(o.code, Some(8), "{}", o.stderr);
    assert_eq!(o.stderr, "");
    let v: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
    assert_eq!(v["error"]["kind"], "Refused");
    assert_eq!(v["error"]["exit_code"], 8);
    assert_eq!(v["error"]["message"], want);
}

/// `mk address` on a card minted with the flag, with and without a fingerprint:
/// refused with the card's own S-KEY, plain and with `--json`.
fn address_refuses(
    mint: &[&str],
    key: &str,
    path: &str,
    key_is_main: bool,
    net: &str,
    network: &[&str],
) -> Vec<String> {
    let card = mk(mint);
    assert_eq!(card.code, Some(0), "{}", card.stderr);
    let mut args: Vec<String> = vec!["address".into()];
    args.extend(card.stdout.lines().map(String::from));
    args.extend(["--count", "1"].map(String::from));
    args.extend(network.iter().map(|s| s.to_string()));
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let want = s_key_card(key, path, key_is_main, net);
    refused(&mk(&a), std::slice::from_ref(&want));
    refused_json(&a, &want);
    args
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
        let want = s_key_card(FP, "m/84h/0h/0h", false, net);
        refused(&mk(&args), std::slice::from_ref(&want));
        refused_json(&args, &want);
        args.push(ACCEPT);
        let o = mk(&args);
        assert_eq!(o.code, Some(0), "{}", o.stderr);
        assert_eq!(
            lines_of(&o.stderr)[0],
            format!(
                "warning: network mismatch (coin type) accepted with \
                 --accept-coin-type-mismatch: the path m/84h/0h/0h of the mk1 card is a mainnet path; \
                 the output is for {net}. A signer or recovery tool that looks only at \
                 test-network paths will not find coins sent here."
            )
        );
    }

    // A card without a fingerprint.
    let mint = encode_private(&t, "m/84'/0'/0'", &[ACCEPT]);
    for (network, net) in [
        (&["--network", "regtest"][..], "regtest"),
        (&[][..], "a test network"),
    ] {
        address_refuses(&mint, NO_FP, "m/84h/0h/0h", false, net, network);
    }
}

const S_OK_X_AT_1H: &str = "warning: network mismatch (coin type) accepted with \
    --accept-coin-type-mismatch: the path m/84h/1h/0h of the key is a test-network path; the output is \
    for mainnet. A signer or recovery tool that looks only at mainnet paths will not find coins \
    sent here.";

const S_OK_T_AT_0H: &str = "warning: network mismatch (coin type) accepted with \
    --accept-coin-type-mismatch: the path m/84h/0h/0h of the key is a mainnet path; the output is for a \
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
    refused(&o, &[s_key(THE_KEY, FP, "m/84h/1h/0h", true)]);
    refused_json(
        &encode(X, "m/84'/1'/0'", &[]),
        &s_key(THE_KEY, FP, "m/84h/1h/0h", true),
    );
    // Without a fingerprint.
    let p = encode_private(X, "m/84'/1'/0'", &[]);
    let want = s_key(THE_KEY, NO_FP, "m/84h/1h/0h", true);
    refused(&mk(&p), std::slice::from_ref(&want));
    refused_json(&p, &want);
    // A fingerprint of 00000000 is not known (Amendment 5, D4).
    let z = encode_zero_fp(X, "m/84'/1'/0'", &[]);
    refused(&mk(&z), std::slice::from_ref(&want));
    refused_json(&z, &want);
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
    refused(&o, &[s_key(THE_KEY, FP, "m/84h/0h/0h", false)]);
    // Without a fingerprint.
    let p = encode_private(&t, "m/84'/0'/0'", &[]);
    let want = s_key(THE_KEY, NO_FP, "m/84h/0h/0h", false);
    refused(&mk(&p), std::slice::from_ref(&want));
    refused_json(&p, &want);
    let o = mk(&encode(&t, "m/84'/0'/0'", &[ACCEPT]));
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(o.stdout.starts_with("mk1pp"), "{}", o.stdout);
    assert_eq!(lines_of(&o.stderr)[0], S_OK_T_AT_0H);
}

/// A control mints, says nothing about a coin type, and the flag changes nothing.
fn control(path: &str) {
    let o = mk(&encode(X, path, &[]));
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(o.stdout.starts_with("mk1pp"), "{}", o.stdout);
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
    assert_eq!(
        v["error"]["message"],
        s_key(THE_KEY, FP, "m/84h/0h/0h", false)
    );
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
    let want = s_key_card(FP, "m/84h/1h/0h", true, "mainnet");
    refused(&o, std::slice::from_ref(&want));
    refused_json(&args, &want);
    // A card without a fingerprint.
    let mint = encode_private(X, "m/84'/1'/0'", &[ACCEPT]);
    address_refuses(&mint, NO_FP, "m/84h/1h/0h", true, "mainnet", &[]);
    // A fingerprint of 00000000 is not known (Amendment 5, D4).
    let mint = encode_zero_fp(X, "m/84'/1'/0'", &[ACCEPT]);
    address_refuses(&mint, NO_FP, "m/84h/1h/0h", true, "mainnet", &[]);
    args.push(ACCEPT);
    let o = mk(&args);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert!(o.stdout.contains(ADDR0), "{}", o.stdout);
    assert_eq!(
        lines_of(&o.stderr)[0],
        "warning: network mismatch (coin type) accepted with --accept-coin-type-mismatch: the \
         path m/84h/1h/0h of the mk1 card is a test-network path; the output is for mainnet. A signer \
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
        "--tie",
        "deadbeef",
        "--out",
        out.to_str().unwrap(),
    ];
    let o = mk(&args);
    refused(
        &o,
        &[
            s_key(
                "key 2 of 3 (fingerprint 73c5da0a)",
                FP,
                "m/48h/1h/0h/2h",
                true,
            ),
            s_key(
                "key 3 of 3 (fingerprint deadbeef)",
                "the key with fingerprint deadbeef",
                "m/48h/0h/0h/2h",
                false,
            ),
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
            s_key(
                "key 2 of 3 (fingerprint 73c5da0a)",
                FP,
                "m/48h/1h/0h/2h",
                true
            ),
            s_key(
                "key 3 of 3 (fingerprint deadbeef)",
                "the key with fingerprint deadbeef",
                "m/48h/0h/0h/2h",
                false
            )
        )
    );
    assert_eq!(std::fs::read_to_string(&out).unwrap(), "old\n");

    let mut a = args.to_vec();
    a.push(ACCEPT);
    let o = mk(&a);
    assert_eq!(o.code, Some(0), "{}", o.stderr);
    assert_eq!(o.stderr.matches("coin type").count(), 2, "{}", o.stderr);
    assert!(
        o.stderr.contains("of key 2 of 3 (fingerprint 73c5da0a) is"),
        "{}",
        o.stderr
    );
    assert!(
        o.stderr.contains("of key 3 of 3 (fingerprint deadbeef) is"),
        "{}",
        o.stderr
    );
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
        "--tie",
        "deadbeef",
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
