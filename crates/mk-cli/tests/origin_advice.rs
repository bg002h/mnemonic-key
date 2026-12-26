//! What `mk` says about the path, the network and the fingerprint of a key, and
//! that each way out it prints leads to the card or the address asked for: every
//! one is run here as printed, with the other options of the refused command.
//! Signet test keys of a fixed seed.

use std::process::Command;
use std::str::FromStr;

use bitcoin::NetworkKind;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;

const ACCEPT: &str = "--accept-coin-type-mismatch";

/// Exit code, stdout, stderr.
fn mk(args: &[&str]) -> (i32, String, String) {
    let o = Command::new(env!("CARGO_BIN_EXE_mk"))
        .args(args)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

/// The master fingerprint and the key at `path`, with the version bytes of `net`.
fn key(path: &str, net: NetworkKind) -> (String, String) {
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(net, &[0x42; 32]).unwrap();
    let path = DerivationPath::from_str(path).unwrap();
    let child = master.derive_priv(&secp, &path).unwrap();
    (
        master.fingerprint(&secp).to_string(),
        Xpub::from_priv(&secp, &child).to_string(),
    )
}

/// `mk encode` of the key at `path`; `typed` is the path given on the command line.
fn encode(path: &str, net: NetworkKind, typed: &str, more: &[&str]) -> (i32, String, String) {
    let (fp, xpub) = key(path, net);
    let mut args = vec!["encode", "--xpub", &xpub, "--origin-path", typed];
    if !more.contains(&"--privacy-preserving") {
        args.extend(["--origin-fingerprint", &fp]);
    }
    args.extend(more);
    mk(&args)
}

/// The key and the path on the card that `strings` make.
fn read(strings: &str) -> (String, String) {
    let refs: Vec<&str> = strings.lines().filter(|l| l.starts_with("mk1")).collect();
    let card = mk_codec::decode(&refs).unwrap();
    let path = card.origin_path.to_string().replace('\'', "h");
    (card.xpub.to_string(), format!("m/{path}"))
}

/// A key that the wallet has at a hand-made path with a step in the middle that
/// is not hardened. A path worked out by a rule is another wallet's; the text
/// names none, and both ways out make the card with the path the wallet shows.
#[test]
fn a_lost_mark_is_refused_without_a_guessed_path() {
    let t = NetworkKind::Test;
    for (real, typed, what) in [
        ("m/84h/1/0h", "m/84h/1/0h", "has 1 at step 2"),
        ("m/48h/1h/0h/2h", "m/48/1/0/2", "begins with 48"),
        ("m/45h/3/7", "m/45/3/7", "begins with 45"),
    ] {
        for more in [
            &["--untied"][..],
            &["--tie", "11223344", "--privacy-preserving"][..],
        ] {
            let (code, out, err) = encode(real, t, typed, more);
            assert_eq!((code, out.as_str()), (2, ""), "{typed}: {err}");
            assert_eq!(
                err,
                format!(
                    "error: the path {typed} {what} without its hardening mark, so nothing was \
                     made. A shell takes a ' away when the path is not in quotes. Look up the \
                     path of this key in the wallet's own software and type it with h, which \
                     means the same as ' and needs no quotes. If the wallet shows {typed} as it \
                     stands, add --path-exact.\n"
                )
            );
            // The wallet shows `real`.
            let mut more = more.to_vec();
            if real == typed {
                more.push("--path-exact");
            }
            let (code, out, err) = encode(real, t, real, &more);
            assert_eq!(code, 0, "{real}: {err}");
            assert_eq!(read(&out), (key(real, t).1, real.to_string()));
        }
    }
}

/// The refusal of a path whose coin type is not that of the key.
fn refusal(
    of: &str,
    its: &str,
    look_up: &str,
    path: &str,
    key_is_main: bool,
    card: bool,
) -> String {
    let (pc, c, kc, pfx, c2, net, path_net, pfx2) = if key_is_main {
        (
            "test-network",
            1,
            "mainnet",
            "xpub",
            0,
            "mainnet",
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
            "a test network",
            "mainnet",
            "an xpub",
        )
    };
    let (again, with_it) = if card {
        (
            "make the mk1 card again with the key and the path it shows",
            "make the mk1 card again from that key and its path",
        )
    } else {
        (
            "rerun with the key and the path it shows",
            "rerun with that key and its path",
        )
    };
    format!(
        "network mismatch (coin type): the path {path} of {of} is a {pc} path (coin type {c}h), \
         but {its} is a {kc} key ({pfx}). Nothing was written. If the key belongs to a wallet that \
         exists, look up the path of {look_up} in the wallet's own software. If it shows another \
         path, {again}. If it shows {path} and the wallet is on {net}, change neither key nor path \
         (another path is another wallet): add {ACCEPT}; the output is then for {net} and a \
         warning is printed every time. If it shows {path} and the wallet is on {path_net}, export \
         the key again at {path} with its signer set to {path_net} ({pfx2}), and {with_it}. For a \
         new wallet, export the key from its signer, on {net} at a path with coin type {c2}h or on \
         {path_net} at one with coin type {c}h, and {with_it}."
    )
}

#[test]
fn a_coin_type_refusal_names_the_key_and_no_wrong_way_out() {
    for (net, path, right) in [
        (NetworkKind::Main, "m/84h/1h/0h", "m/84h/0h/0h"),
        (NetworkKind::Test, "m/84h/0h/0h", "m/84h/1h/0h"),
    ] {
        let main = net == NetworkKind::Main;
        let other = if main {
            NetworkKind::Test
        } else {
            NetworkKind::Main
        };
        let (fp, xpub) = key(path, net);
        let known = format!("the key with fingerprint {fp}");
        for (more, look_up) in [
            (&["--untied"][..], known.as_str()),
            (
                &["--tie", "11223344", "--privacy-preserving"][..],
                "this key",
            ),
        ] {
            let (code, out, err) = encode(path, net, path, more);
            assert_eq!((code, out.as_str()), (8, ""), "{err}");
            let want = refusal("the key", "the key", look_up, path, main, false);
            assert_eq!(err, format!("error: {want}\n"));

            // The wallet shows another path: that path, and the key at it.
            let (code, out, err) = encode(right, net, right, more);
            assert_eq!(code, 0, "{err}");
            assert_eq!(read(&out), (key(right, net).1, right.to_string()));
            // It shows this path and is on the network of the key.
            let mut accept = more.to_vec();
            accept.push(ACCEPT);
            let (code, card, err) = encode(path, net, path, &accept);
            assert_eq!(code, 0, "{err}");
            assert_eq!(read(&card), (xpub.clone(), path.to_string()));
            assert!(
                err.contains(&format!(
                    "accepted with {ACCEPT}: the path {path} of the key is a "
                )),
                "{err}"
            );
            // It shows this path and is on the network of the path.
            let (code, out, err) = encode(path, other, path, more);
            assert_eq!(code, 0, "{err}");
            assert_eq!(read(&out), (key(path, other).1, path.to_string()));

            // The same card given to `mk address`.
            if more == ["--untied"] {
                let strings: Vec<&str> = card.lines().collect();
                let mut args = vec!["address", "--count", "2", "--chain", "change"];
                args.extend(&strings);
                let (code, out, err) = mk(&args);
                assert_eq!((code, out.as_str()), (8, ""), "{err}");
                let want = refusal("the mk1 card", "its key", look_up, path, main, true);
                assert_eq!(err.lines().last().unwrap(), format!("error: {want}"));
                args.push(ACCEPT);
                let (code, out, err) = mk(&args);
                assert_eq!((code, out.lines().count()), (0, 2), "{err}");
            }
        }
    }
}

/// In a key file the keys are counted as people count, `key 2 of 3`, and the
/// fingerprint stands beside the number: `@1` is a place in a policy, and a key
/// file has its own order.
#[test]
fn a_key_of_a_file_is_named_by_its_number_and_fingerprint() {
    let d = tempfile::tempdir().unwrap();
    let file = d.path().join("keys.txt");
    let t = NetworkKind::Test;
    let record = |path: &str, net| {
        let (fp, xpub) = key(path, net);
        format!("[{fp}/{}]{xpub}\n", path.trim_start_matches("m/"))
    };
    let (good, bad) = ("m/48h/1h/0h/2h", "m/48h/1h/3h/2h");
    let write = |second| {
        std::fs::write(
            &file,
            [record(good, t), second, record("m/48h/1h/5h/2h", t)].concat(),
        )
        .unwrap();
    };
    let f = file.to_str().unwrap();
    write(record(bad, NetworkKind::Main));
    let (code, out, err) = mk(&["encode", "--keys", f, "--untied"]);
    assert_eq!((code, out.as_str()), (8, ""), "{err}");
    let (fp, _) = key(bad, NetworkKind::Main);
    let want = refusal(
        &format!("key 2 of 3 (fingerprint {fp})"),
        "the key",
        &format!("the key with fingerprint {fp}"),
        bad,
        true,
        false,
    );
    assert_eq!(err, format!("error: {want}\n"));
    assert!(!err.contains('@'), "{err}");

    // `--path-exact` says which record it took.
    write(record("m/48h/1h/3/2h", t));
    let (code, _, err) = mk(&["encode", "--in", f, "--untied", "--path-exact"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(
        err.lines().next().unwrap(),
        "warning: --path-exact: key 2 of 3: the path m/48h/1h/3/2h has 3 at step 3 without its \
         hardening mark; the card is made at it as it stands."
    );
}

const ZERO_FP: &str = "the origin fingerprint 00000000, which stands for \"not known\". A signer \
    finds its key by the master fingerprint and will not find this one. If the wallet shows the \
    fingerprint, make the card with that one.";

/// D4: 00000000 at depth 2 and more is said by the verb that makes the card and
/// by each one that reads it, and the exit status stays.
#[test]
fn a_fingerprint_that_is_not_known_is_said() {
    let path = "m/84h/1h/0h";
    let (_, xpub) = key(path, NetworkKind::Test);
    let make = |path: &str, xpub: &str, fp: &str| {
        mk(&[
            "encode",
            "--xpub",
            xpub,
            "--origin-path",
            path,
            "--origin-fingerprint",
            fp,
            "--untied",
        ])
    };
    let (code, card, err) = make(path, &xpub, "00000000");
    assert_eq!(code, 0, "{err}");
    assert!(
        err.contains(&format!("warning: the key has {ZERO_FP}\n")),
        "{err}"
    );
    let strings: Vec<&str> = card.lines().collect();
    let each_reader = |strings: &[&str]| {
        [
            &["decode"][..],
            &["inspect"],
            &["verify"],
            &["derive", "--index", "0"],
            &["address"],
            &["repair"],
        ]
        .map(|verb| {
            let (code, _, err) = mk(&[verb, strings].concat());
            assert_eq!(code, 0, "{verb:?}: {err}");
            (verb[0], err)
        })
    };
    let said = format!("warning: the mk1 card has {ZERO_FP}\n");
    for (verb, err) in each_reader(&strings) {
        assert_eq!(err.matches(&said).count(), 1, "{verb}: {err}");
    }
    // Known, and at depth 0 the rule of BIP 32: not said.
    let (_, good, err) = make(path, &xpub, "deadbeef");
    assert!(!err.contains("not known"), "{err}");
    for (verb, err) in each_reader(&good.lines().collect::<Vec<_>>()) {
        assert!(!err.contains("not known"), "{verb}: {err}");
    }
}

/// D4, N7: a card whose coin type is not that of its key, or no network's.
#[test]
fn every_reading_verb_says_a_coin_type_that_does_not_fit() {
    let make = |path: &str, net| {
        let (code, out, err) = encode(path, net, path, &["--untied", ACCEPT]);
        assert_eq!(code, 0, "{err}");
        (out, err)
    };
    let (card, _) = make("m/84h/0h/0h", NetworkKind::Test);
    let mismatch = "warning: network mismatch (coin type): the mk1 card's path m/84h/0h/0h is a \
        mainnet path (coin type 0h), but the mk1 card is a test-network key (tpub). mk encode \
        refuses this key with this path.\n";
    let (odd, err) = make("m/84h/2h/0h", NetworkKind::Test);
    let neither = |who: &str| {
        format!(
            "warning: the path m/84h/2h/0h of {who} has coin type 2h, which is neither mainnet's \
             (0h) nor that of the test networks (1h). Check it against the path the wallet shows.\n"
        )
    };
    assert!(err.contains(&neither("the key")), "{err}");
    for verb in [
        &["decode"][..],
        &["inspect"],
        &["verify"],
        &["derive", "--index", "0"],
        &["repair"],
    ] {
        for (card, want) in [(&card, mismatch), (&odd, &neither("the mk1 card"))] {
            let (code, _, err) = mk(&[verb, &card.lines().collect::<Vec<_>>()].concat());
            assert_eq!(code, 0, "{verb:?}: {err}");
            assert_eq!(err.matches(want).count(), 1, "{verb:?}: {err}");
        }
    }
    let (code, _, err) = mk(&[&["address"][..], &odd.lines().collect::<Vec<_>>()].concat());
    assert_eq!(code, 0, "{err}");
    assert!(err.contains(&neither("the mk1 card")), "{err}");
}
