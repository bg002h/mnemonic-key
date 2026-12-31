//! `mk` reads a key card whose path is in the short form, and says so. A card
//! in today's form is shown as before. `mk encode --short-path` writes that
//! form, and only when it is asked to. Published test keys only.

use std::io::Write as _;
use std::process::Command;

use bitcoin::Network;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;

/// Exit code, stdout, stderr.
fn run(args: &[&str]) -> (i32, String, String) {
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

/// `mk <args> <strings>`.
fn run_on(args: &[&str], strings: &[&str]) -> (i32, String, String) {
    run(&[args, strings].concat())
}

/// `m/48'/1'/1'/2'`, short (path bytes `35 01`).
const E3: [&str; 2] = [
    "mk1pphua2pqpcqhevn7haeutks2x5qsgdv8eat9julfecdn7k23zsqzp08rxv5j2x8wj78337c4h6uca4dfkqn4rp8dqu9sytkwx73t92wkd4jl",
    "mk1pphua2ppkujtcjmpq3qjhtke63865crkay8cyg828daxw9l3k2hq009tstnm7w40xce3p33wqycs0em",
];

/// `m/48'/1'/0'/3'`, written out, as every encoder wrote it before.
const LONG_E1: [&str; 3] = [
    "mk1ppsdv9zqpcqhevn7haeutks2lcztpqyqsqygrqyqsqygpqyqsqyg8qyqsqyqgdv8e7avzjpe5atps4cfpcj6s2kca4q7g3p5gcrlyd58fxuw",
    "mk1ppsdv9zplesunlrnjptll5nqh65de99r8uezm0qrnv8x7mq3tu7rcgtc58kcfymtdkgfdkfztzyakqdlvrkhdmcg3gccxxwjx4y6jnqnjy3k",
    "mk1ppsdv9zztp0pcf66ts4cllgxt9",
];

/// Cosigner 1 of one 2-of-3 wallet, its path written out and in the short form.
const LONG_1: [&str; 2] = [
    "mk1ppdjdtpqp3eutks2lcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eat9julfecdn7k23zsqzp08rxv5j2x8wj783sulajaa2ngku9phu",
    "mk1ppdjdtpplv2mawvw6k5mqf63snkswzczkujtcjmpq3qjhtke63865crkay8cyg828daxw9l3k2hq009tstnkex4m4qvw2jcmcfsyjz53c",
];
const SHORT_1: [&str; 2] = [
    "mk1ppf0gjpqp3eutks2x5qsgdv8eat9julfecdn7k23zsqzp08rxv5j2x8wj78337c4h6uca4dfkqn4rp8dqu9s9deyh39kzd300utqrhpt28qp",
    "mk1ppf0gjppq3qjhtke63865crkay8cyg828daxw9l3k2hq009tstn5h5f9syxenl94d5a9t36",
];

const V1_XPUB: &str = "xpub6Den8YwXbKQvkwukmx7Uukicw4qDgMEPuuUkhMp3Rn557YSN2uVQnCMQNSfgDtennU9nES3Wbbmz1LAPBydhNpED8NU4mf1SFF41hM7vFrc";
const E1_XPUB: &str = "tpubDFH9dgzveyD94P86sEzUzWtd2wxFkUoK78rSBqSWyXNuFq46dy4HbPTEZEP4fbSY4L5Vb2LFnm23JeGQppq5SPcPDNuHZU3JQwMSFXLdudh";

/// The line that every verb writes on stderr after a card that it showed.
const WATCH_ONLY: &str = "note: stdout is watch-only \u{2014} public keys only, cannot spend\n";

/// `mk decode` and `mk inspect` on a card in today's form print word for word
/// what `mk` printed before the short form (recorded from a build of 08b2f89).
#[test]
fn old_card_same_output() {
    let corpus: serde_json::Value =
        serde_json::from_str(mk_codec::test_vectors::V0_1_JSON).unwrap();
    let v1: Vec<&str> = corpus["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["name"] == "V1_bip48_mainnet_1_tie_with_fp")
        .unwrap()["expected"]["strings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect();

    // V1 has a set id that was chosen, not derived.
    let v1_warning = "warning: this key card's stamped chunk-set id (12345) was not derived from \
                      its content, which computes 1d2cd. The card decodes fine, but diagnostics \
                      that name plates by id will call it 12345. To fix it, re-mint: run mk \
                      encode again without --chunk-set-id and the id is derived from the key data \
                      automatically.\n";
    let v1_decode = format!(
        "xpub:                {V1_XPUB}
origin_fingerprint:  aabbccdd
origin_path:         48'/0'/0'/2'
wallet_ties:         11223344
chunks:              2 (mixed)
"
    );
    let v1_inspect = format!(
        "xpub:                {V1_XPUB}
origin_fingerprint:  aabbccdd
xpub_fingerprint:    79b00088
origin_path:         48'/0'/0'/2'
  component[0]:       48h (hardened)
  component[1]:       0h (hardened)
  component[2]:       0h (hardened)
  component[3]:       2h (hardened)
wallet_ties:         11223344
chunks:              2
  chunk[0]:           long (BCH variant)
  chunk[1]:           regular (BCH variant)
chunk_set_id:        12345 (stamped)
"
    );
    let e1_decode = format!(
        "xpub:                {E1_XPUB}
origin_fingerprint:  73c5da0a
origin_path:         48'/1'/0'/3'
wallet_ties:         7cb27ebf
chunks:              3 (mixed)
"
    );
    let e1_inspect = format!(
        "xpub:                {E1_XPUB}
origin_fingerprint:  73c5da0a
xpub_fingerprint:    375cef2e
origin_path:         48'/1'/0'/3'
  component[0]:       48h (hardened)
  component[1]:       1h (hardened)
  component[2]:       0h (hardened)
  component[3]:       3h (hardened)
wallet_ties:         7cb27ebf
chunks:              3
  chunk[0]:           long (BCH variant)
  chunk[1]:           long (BCH variant)
  chunk[2]:           regular (BCH variant)
chunk_set_id:        83585 (stamped)
"
    );
    let v1_stderr = format!("{v1_warning}{WATCH_ONLY}");

    for (verb, strings, out, err) in [
        ("decode", &v1[..], &v1_decode, v1_stderr.as_str()),
        ("inspect", &v1[..], &v1_inspect, v1_stderr.as_str()),
        ("decode", &LONG_E1[..], &e1_decode, WATCH_ONLY),
        ("inspect", &LONG_E1[..], &e1_inspect, WATCH_ONLY),
    ] {
        assert_eq!(
            run_on(&[verb], strings),
            (0, out.clone(), err.to_string()),
            "mk {verb}"
        );
    }
}

#[test]
fn short_card_is_shown() {
    for verb in ["decode", "inspect"] {
        let (code, out, err) = run_on(&[verb], &E3);
        assert_eq!(code, 0, "mk {verb}: {err}");
        assert!(
            out.contains("\npath_form:           short\nwallet_ties:"),
            "mk {verb}: {out}"
        );
        assert_eq!(err, WATCH_ONLY, "mk {verb}: no warning on the set id");
        if verb == "inspect" {
            assert!(
                out.contains("\nchunk_set_id:        bf3aa (stamped)\n"),
                "{out}"
            );
        }

        let (code, out, err) = run_on(&[verb, "--json"], &E3);
        assert_eq!(code, 0, "mk {verb} --json: {err}");
        assert!(out.contains("\"short_path\":true"), "mk {verb}: {out}");
        assert_eq!(err, WATCH_ONLY, "mk {verb} --json");
    }
}

/// A card whose path is written out is not called short.
#[test]
fn long_card_is_not_called_short() {
    for verb in ["decode", "inspect"] {
        let (code, out, err) = run_on(&[verb], &LONG_1);
        assert_eq!(code, 0, "mk {verb}: {err}");
        assert!(!out.contains("path_form"), "mk {verb}: {out}");

        let (code, out, err) = run_on(&[verb, "--json"], &LONG_1);
        assert_eq!(code, 0, "mk {verb} --json: {err}");
        assert!(out.contains("\"short_path\":false"), "mk {verb}: {out}");
    }
}

/// The other verbs take the short card as they take the long one.
#[test]
fn short_card_every_verb() {
    for (args, code) in [
        (&["address"][..], 2),
        (&["derive", "--index", "0"], 0),
        (&["verify", "--origin-path", "m/48'/1'/1'/2'"], 0),
    ] {
        let short = run_on(args, &SHORT_1);
        let long = run_on(args, &LONG_1);
        assert_eq!(short, long, "mk {args:?}");
        assert_eq!(short.0, code, "mk {args:?}: {}", short.2);
    }
}

// ---------------------------------------------------------------------------
// `mk encode --short-path`
// ---------------------------------------------------------------------------

/// The published examples: fingerprint, path, key and the card's strings in the
/// short form, tied to `7cb27ebf`.
const EXAMPLES: [(&str, &str, &[&str]); 8] = [
    (
        "48'/1'/0'/3'",
        E1_XPUB,
        &[
            "mk1ppaxgypqpcqhevn7haeutks2rqzrtp70htq5swd82cv9wzgwyk5z4k8dg8j0ucwfl3eeq4ll6fsta2xujj3n7v3dhspekjm8q0vcqtpzjzyt",
            "mk1ppaxgypppehkcy2l8s7zz79pakzfx6mdjztdjgjc38dsr0mqa4mw7zy2x85eqnut84rlx9jkwczqc",
        ],
    ),
    (
        "270028'/1'/2'",
        "tpubDCmd3DF5NCwVZuRHo7Rc3SpV3PCYVFgkESKQcvA596qyxUFm1tqYSj33WNoN7AiXguFjQQqHTBVNyupRT4gf2HJLbdVSsqnMy9wkvbyzzjN",
        &[
            "mk1ppyhznpqpcqhevn7haeutks2vgzrtp70v43adwktu8q706npzrp2wynw9t9w9ve0pxqf9m7ky7lc8y8xxjdufn7eagpzqa4zk3tp2um3xvvq",
            "mk1ppyhznppxcag9lc97athxf3pzg2p8jz72g3fuuhsdn5pkrlgsw746cl5muju2v94few9nv6fxg78y",
        ],
    ),
    (
        "48'/1'/1'/2'",
        "tpubDEYM1BmQ5rp2PWKvCgvQxNeUrEv8gu5819xRdmu6S23fYpS8x2icwAeoVaBTLyN3fGWJQcWoaiKMduTXWKtG9bXNpVrZPRF7XVxrANtAEcR",
        &E3,
    ),
    (
        "270028'/1'/33'",
        "tpubDCmd3DF5NCwWvYgoVo2GuuNqVrz8ZQVBmt1tL6LJ1TMpF3j4zYisxpxXDoeNHnKm4bYWxcovxVGeAtKs1TrErKZcTuPZe18WsLqQg7PUoAX",
        &[
            "mk1ppwj93pqpcqhevn7haeutks28yssgdv8eajk84465mwl2uhrg0xukr23xukaqr3yh3ek0una2sy7t2tmpp29lrs76musy7pq0xz4vsnffpsc",
            "mk1ppwj93ppmqev6m24s05weukpvd2h28h6p3qaetll5avfu92xuqjjz9uw5rkhfzcjfsazrxcql5dzu4v",
        ],
    ),
    (
        "270028'/1'/0'/0'",
        "tpubDEtkqZFUcdLHkxLkCqC6ZkJEMEP3QHYbTS6FzsthPVgFrnu6Cs3VEbCGP48reVDprWVhbcugwRddXKxURkGZ7GgUP2Y2qaruis3ti96omhZ",
        &[
            "mk1ppa7rtpqpcqhevn7haeutks2rgzrtp70scarux82y9ygq8ut5h4glknagmlpdwyyquqnpspsfpjgjyju3vu7fml7lypejlf89q9jagetzxvr",
            "mk1ppa7rtpp02czz0uzf7a5uaf9j7udm96mppvz5z0xarzl20j2cxly9lqxx8hcdwy6ljhm45rwjjk4y",
        ],
    ),
    (
        "270028'/1'/8'/0'",
        "tpubDEzibMDACfDD19zn67GpPseQCM9z4pWQkhY4Lg16Lh522oyZS8fvcbfsmpHXETraxh8gunoiyFZb4ZNv46ELKmhCRjuxGMQtCUMb1WPe8GR",
        &[
            "mk1pp68mxpqpcqhevn7haeutks28gyqgdv8e72rvqwssu7weapl0ukwhd4d82rw9rm7v2y509mjy7vjvj4krya06xxqpjwqy03y2eualrm7hg8q",
            "mk1pp68mxppjxyz3qxvr773cdpq8380u8vv8vvdwhsl07zct5q2nudw9xwzkkudran0pgzu2pvpm4qvwwk",
        ],
    ),
    (
        "84'/1'/200'",
        "tpubDC8msFGeGuww7mqxd6znkCEW1MJBhtBZ4MSxsXEMyPx1YvMPvKwFVwpUCpQn7t1ifrrRgXQa99cLbWHBz8XR95XohGTFKwNDjSRZNoYNDGS",
        &[
            "mk1ppmvpupqpcqhevn7haeutks2x0yqzpp4sl8saa9347yn25702kp6n6syehvd9za4tnm8k47yzza5v4zrhdn2gjenxs43k7wq2kvyk7d66a0m",
            "mk1ppmvpuppq2yn396ha9x5v6z2sg8dj2mphxvxf68m39dkvdyehqndzexv52xwpkcressss372c0cg6t6ux",
        ],
    ),
    (
        "48'/0'/0'/3'",
        "xpub6DkFAXWQ2dHxr7LX1ByDVebj6u3C5KSKTVXWkiVKb3tdYfh9t7FhXzvUVSxNSikoVTRb2bGjvYoW8PqYBReMeswi3megtqDwRCeVs3vxMeH",
        &[
            "mk1ppnyzmpqpcqhevn7haeutks2pqzg3vs7rnefw938kc27mzhsme0tj0emujwme0w4xn65eg5g7fttuc4uyp0u8se3lqpev2pf2p3hq5jlm20q",
            "mk1ppnyzmppx9fn0d4jnuw7trxprw9qc4yl7vvxugp0av5mc5nppyd7f7vmyxvstw5jg68x9dfgacfsn",
        ],
    ),
];

/// The three published test phrases of the two sets of cards.
const PHRASES: [(&str, &str); 3] = [
    (
        "73c5da0a",
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    ),
    (
        "3f635a63",
        "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
    ),
    (
        "b8688df1",
        "legal winner thank year wave sausage worth useful legal winner thank yellow",
    ),
];

/// Cosigners 2 and 3 of the wallet of `LONG_1`, and all three in the short form.
const LONG_2_3: [&str; 4] = [
    "mk1pps8qupqpslkxknrlcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eusstq5xcwqktar6w2f9r38yv7cyu9qrltndct8k5htx8wkjxjqx",
    "mk1pps8quppyynt2zqysycapldvty0evfczw523ax7uqrzrhczrh7tsgj5699v3rzw2vuvlhsw8rdqsz2pldnmcrswyeqq86zgm0acjyz540",
    "mk1pp02edpqpjux3r03lcztpqyqsqygrqyqsqygrqyqsqyg9qyqsqyqgdv8eufzsnr9lgz9qjz7frsdv80rnx87ss5rxv69qv65z52a6h2sp8cp",
    "mk1pp02edpp0padrh3c25kq6lqd5sa7skcrl6r980rsqnldyh7v5zjn5w9vc8r62vj44w6e6y6yc0zd9cx2hm4h4vkl2yluuakq4lkajz5y7",
];
const SHORT_2_3: [&str; 4] = [
    "mk1ppz6uhpqpslkxknrx5qsgdv8eusstq5xcwqktar6w2f9r38yv7cyu9qrltndcgfxk5yqfqf36r76ckgljcnsyag4r6dac2un8052e2hpnnas",
    "mk1ppz6uhppqrzrhczrh7tsgj5699v3rzw2vuvlhsw8rdqsz2pldnm3dwtjq5f9v93g49xky7z",
    "mk1ppdp0kpqpjux3r03x5qsgdv8eufzsnr9lgz9qjz7frsdv80rnx87ss5rxv69q7r6680rs4fvp47qmfpmapds8l5x2w78q8u5h9e43d8u8mn5",
    "mk1ppdp0kppqnldyh7v5zjn5w9vc8r62vj44w6e6y6yc0zd9cx2hm4kshmq45mdzcsysapmp3q",
];

/// The same three phrases at `m/48'/1'/0'/3'`, short (path byte `18`).
const TAPROOT_SHORT: [&str; 6] = [
    "mk1ppfq9fpqp3eutks2rqzrtp70htq5swd82cv9wzgwyk5z4k8dg8j0ucwfl3eeq4ll6fsta2xujj3n7v3dhspekrn0dsg47fm95urwfty3z8ey",
    "mk1ppfq9fpp8s7zz79pakzfx6mdjztdjgjc38dsr0mqa4mw7zy2x9yq48f03z9hzz4yk4zyk",
    "mk1pplfkxpqpslkxknrrqzrtp70e28wt2xv3cngnjtmckx3z45ckghghgww2n0tl964r6gd6suw8xrhtn6glsprax5tdakvgjwz0z70nxt26vgp",
    "mk1pplfkxppfsxtgks909pwa4vmedcfxzwjhpxlk6skjse2yzm6wnaxcmse0luj2xmycznw2",
    "mk1pp6zktpqpjux3r03rqzrtp70vlv9wm2k8hpdv3lu5hcvs3w6ltu0vynjgtczcflm7v97x36zddqtmwy40yp7eh0p6xqjs48vp625xneeveyv",
    "mk1pp6zktpp0cxd7ee6qay03r67334dd5x6yc7xylzdfgmyrpzgwlg2ewnlgfykm2gmxa9hs",
];

const NOTE_ONE: &str = "note: the card has its path in the short form. A program that does not know this form refuses the card (\"invalid path indicator byte\"). Read the card with each program you will use before you rely on it.\n";
const NOTE_1_OF_3: &str = "note: 1 of the 3 key cards has its path in the short form. A program that does not know this form refuses the card (\"invalid path indicator byte\"). Read the card with each program you will use before you rely on it.\n";
const NOTE_ALL_3: &str = "note: the 3 key cards have their paths in the short form. A program that does not know this form refuses them (\"invalid path indicator byte\"). Read the cards with each program you will use before you rely on them.\n";
const NOTE_2_OF_3: &str = "note: 2 of the 3 key cards have their paths in the short form. A program that does not know this form refuses them (\"invalid path indicator byte\"). Read the cards with each program you will use before you rely on them.\n";
const UNTIED_3: &str = "note: the 3 key cards name no wallet. Nothing on them will show if one is mixed up with a card of another wallet of the same kind.\n";
const GIVEN_KEYS: &str = "note: mk cannot tell whether the paths and the fingerprints belong to these keys, and took them as the key records give them. Compare them with what the wallet shows for each key.\n";

/// The note on a path and a fingerprint that `mk` took as given.
fn given(path: &str, fingerprint: &str) -> String {
    format!(
        "note: mk cannot tell whether the path {path} and the fingerprint {fingerprint} belong to this key, and took them as given. Compare both with what the wallet shows.\n"
    )
}

/// `[fingerprint/path]tpub` of the phrase `who` at `path`.
fn record(who: usize, path: &str) -> String {
    let (fingerprint, phrase) = PHRASES[who];
    let secp = Secp256k1::new();
    let seed = bip39::Mnemonic::parse(phrase).unwrap().to_seed("");
    let master = Xpriv::new_master(Network::Signet, &seed).unwrap();
    assert_eq!(master.fingerprint(&secp).to_string(), fingerprint);
    let steps: DerivationPath = path.parse().unwrap();
    let key = Xpub::from_priv(&secp, &master.derive_priv(&secp, &steps).unwrap());
    format!("[{fingerprint}/{path}]{key}")
}

/// The key of a record.
fn key_of(record: &str) -> &str {
    record.split_once(']').unwrap().1
}

/// A key file with these records.
fn key_file(records: &[String]) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    for r in records {
        writeln!(file, "{r}").unwrap();
    }
    file
}

fn lines(strings: &[&str]) -> String {
    strings.join("\n") + "\n"
}

/// `mk encode` of one key, with fingerprint `73c5da0a`.
fn encode_one(xpub: &str, path: &str, more: &[&str]) -> (i32, String, String) {
    let path = format!("m/{path}");
    let base = [
        "encode",
        "--xpub",
        xpub,
        "--origin-path",
        &path,
        "--origin-fingerprint",
        "73c5da0a",
    ];
    run(&[&base[..], more].concat())
}

/// `mk encode --untied` of the keys of a key file.
fn encode_file(records: &[String], more: &[&str]) -> (i32, String, String) {
    let file = key_file(records);
    let base = [
        "encode",
        "--keys",
        file.path().to_str().unwrap(),
        "--untied",
    ];
    run(&[&base[..], more].concat())
}

/// Without the flag `mk encode` writes what it wrote before (recorded from a
/// build before the flag), `--json` included.
#[test]
fn encode_without_flag() {
    let tie = ["--tie", "7cb27ebf"];
    assert_eq!(
        encode_one(E1_XPUB, "48'/1'/0'/3'", &tie),
        (
            0,
            lines(&LONG_E1),
            format!(
                "{}note: the card names wallet 7cb27ebf\n{WATCH_ONLY}",
                given("m/48h/1h/0h/3h", "73c5da0a")
            )
        )
    );
    let records: Vec<String> = (0..3).map(|i| record(i, "48'/1'/1'/2'")).collect();
    let cards = lines(&[&LONG_1[..], &LONG_2_3[..]].concat());
    assert_eq!(
        encode_file(&records, &[]),
        (
            0,
            cards,
            format!(
                "card 1 of 3: lines 1-2\ncard 2 of 3: lines 3-4\ncard 3 of 3: lines 5-6\n{GIVEN_KEYS}{UNTIED_3}{WATCH_ONLY}"
            )
        )
    );
    let (code, out, _) = encode_one(E1_XPUB, "48'/1'/0'/3'", &["--tie", "7cb27ebf", "--json"]);
    let strings = LONG_E1.map(|s| format!("\"{s}\"")).join(",");
    assert_eq!(
        (code, out),
        (
            0,
            format!(
                "{{\"chunk_count\":3,\"code_variant\":\"mixed\",\"mk1_strings\":[{strings}],\"origin_fingerprint\":\"73c5da0a\",\"origin_path\":\"48'/1'/0'/3'\",\"schema_version\":1,\"wallet_ties\":[\"7cb27ebf\"]}}\n"
            )
        )
    );
}

#[test]
fn encode_short() {
    for (path, xpub, strings) in EXAMPLES {
        let marked = format!("m/{}", path.replace('\'', "h"));
        assert_eq!(
            encode_one(xpub, path, &["--tie", "7cb27ebf", "--short-path"]),
            (
                0,
                lines(strings),
                format!(
                    "{}note: the card names wallet 7cb27ebf\n{NOTE_ONE}{WATCH_ONLY}",
                    given(&marked, "73c5da0a")
                )
            ),
            "{path}"
        );
    }

    // `--chunk-set-id` works as without the flag, its warning included: the
    // derived id is that of the short card, not that of the long one.
    let (path, xpub, strings) = EXAMPLES[0];
    let pinned = |id| {
        encode_one(
            xpub,
            path,
            &["--tie", "7cb27ebf", "--short-path", "--chunk-set-id", id],
        )
    };
    let (code, out, err) = pinned("e9904");
    assert_eq!((code, out), (0, lines(strings)));
    assert!(!err.contains("warning:"), "{err}");
    let (code, _, err) = pinned("83585");
    assert_eq!(code, 0, "{err}");
    assert!(
        err.starts_with(
            "warning: --chunk-set-id pins 83585 in place of the content-derived id e9904. "
        ),
        "{err}"
    );
}

#[test]
fn encode_short_batch() {
    let records = [
        record(0, "48'/1'/1'/2'"),
        record(0, "48'/1'/0'/2'"),
        record(0, "45'/0"),
    ];
    assert_eq!(key_of(&records[0]), EXAMPLES[2].1);
    let (code, without, err_without) = encode_file(&records, &[]);
    assert_eq!(code, 0, "{err_without}");
    let (code, out, err) = encode_file(&records, &["--short-path"]);
    assert_eq!(code, 0, "{err}");

    // Card 1 is the short form of the published cosigner; 2 and 3 are made as
    // without the flag.
    let long_first = lines(&LONG_1);
    assert_eq!(out, without.replacen(&long_first, &lines(&SHORT_1), 1));
    assert!(without.starts_with(&long_first));

    let notes = format!(
        "note: --short-path changed nothing for key 2 of 3: its path m/48h/1h/0h/2h is one byte on the card already.\n\
         note: --short-path changed nothing for key 3 of 3: its path m/45h/0 has no short form.\n\
         {NOTE_1_OF_3}"
    );
    assert!(
        err.ends_with(&format!("{GIVEN_KEYS}{UNTIED_3}{notes}{WATCH_ONLY}")),
        "{err}"
    );
    assert_eq!(err.replacen(&notes, "", 1), err_without);
}

#[test]
fn encode_short_batch_words() {
    // All three: the published short set, and the published taproot set.
    for (path, cards) in [
        ("48'/1'/1'/2'", [&SHORT_1[..], &SHORT_2_3[..]].concat()),
        ("48'/1'/0'/3'", TAPROOT_SHORT.to_vec()),
    ] {
        let records: Vec<String> = (0..3).map(|i| record(i, path)).collect();
        let (code, out, err) = encode_file(&records, &["--short-path"]);
        assert_eq!((code, out), (0, lines(&cards)), "{err}");
        assert!(
            err.ends_with(&format!("{UNTIED_3}{NOTE_ALL_3}{WATCH_ONLY}")),
            "{err}"
        );
    }

    let records = [
        record(0, "48'/1'/1'/2'"),
        record(1, "48'/1'/1'/2'"),
        record(0, "48'/1'/0'/2'"),
    ];
    let (code, _, err) = encode_file(&records, &["--short-path"]);
    assert_eq!(code, 0, "{err}");
    let kept = "note: --short-path changed nothing for key 3 of 3: its path m/48h/1h/0h/2h is one byte on the card already.\n";
    assert!(
        err.ends_with(&format!("{UNTIED_3}{kept}{NOTE_2_OF_3}{WATCH_ONLY}")),
        "{err}"
    );
}

#[test]
fn encode_short_json() {
    let records = [
        record(0, "48'/1'/1'/2'"),
        record(0, "48'/1'/0'/2'"),
        record(0, "45'/0"),
    ];
    let (code, out, err) = encode_file(&records, &["--short-path", "--json"]);
    assert_eq!(code, 0, "{err}");
    let doc: serde_json::Value = serde_json::from_str(&out).unwrap();
    let flags: Vec<&serde_json::Value> = doc["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| &card["short_path"])
        .collect();
    assert_eq!(flags, [true, false, false]);
    assert_eq!(doc["cards"][0]["mk1_strings"][0], SHORT_1[0]);
    assert!(
        err.ends_with(&format!(
            "note: --short-path changed nothing for key 2 of 3: its path m/48h/1h/0h/2h is one byte on the card already.\n\
             note: --short-path changed nothing for key 3 of 3: its path m/45h/0 has no short form.\n\
             {NOTE_1_OF_3}{WATCH_ONLY}"
        )),
        "{err}"
    );

    let (code, without, err_without) = encode_file(&records, &["--json"]);
    assert_eq!(code, 0, "{err_without}");
    assert!(!without.contains("short_path"), "{without}");
    assert!(!err_without.contains("short"), "{err_without}");

    // One card: the same key in the same object.
    let (path, xpub, _) = EXAMPLES[0];
    let tie = ["--tie", "7cb27ebf", "--short-path", "--json"];
    let (code, out, err) = encode_one(xpub, path, &tie);
    assert_eq!(code, 0, "{err}");
    let doc: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(doc["short_path"], true);
    assert!(err.ends_with(&format!("{NOTE_ONE}{WATCH_ONLY}")), "{err}");

    // The note is written with `--out` too.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("card.mk1");
    let out_args = ["--tie", "7cb27ebf", "--short-path", "--out"];
    let (code, out, err) = encode_one(
        xpub,
        path,
        &[&out_args[..], &[file.to_str().unwrap()]].concat(),
    );
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        lines(EXAMPLES[0].2)
    );
    assert!(err.ends_with(&format!("{NOTE_ONE}{WATCH_ONLY}")), "{err}");
}

#[test]
fn encode_short_nothing_to_do() {
    for (path, why) in [
        (
            "48'/1'/0'/2'",
            "note: --short-path changed nothing: the path m/48h/1h/0h/2h is one byte on the card already.\n",
        ),
        (
            "45'/0",
            "note: --short-path changed nothing: the path m/45h/0 has no short form.\n",
        ),
    ] {
        let records = [record(0, path)];
        let xpub = key_of(&records[0]);
        for more in [&["--untied"][..], &["--untied", "--json"]] {
            let without = encode_one(xpub, path, more);
            let with = encode_one(xpub, path, &[more, &["--short-path"]].concat());
            assert_eq!((without.0, with.0), (0, 0), "{}", with.2);
            let out = if more.contains(&"--json") {
                without.1.replacen(
                    ",\"wallet_ties\"",
                    ",\"short_path\":false,\"wallet_ties\"",
                    1,
                )
            } else {
                without.1
            };
            assert_eq!(with.1, out, "{path}");
            assert_eq!(
                with.2,
                without
                    .2
                    .replacen(WATCH_ONLY, &format!("{why}{WATCH_ONLY}"), 1),
                "{path}"
            );
        }
    }
}

/// The refusals of `mk encode` come first and are as without the flag.
#[test]
fn encode_short_after_refusals() {
    let other_coin = record(0, "84'/0'/1'");
    for (xpub, path, code) in [
        (E1_XPUB, "84/1/1", 2),
        (key_of(&other_coin), "84'/0'/1'", 8),
    ] {
        let without = encode_one(xpub, path, &["--untied"]);
        let with = encode_one(xpub, path, &["--untied", "--short-path"]);
        assert_eq!((with.0, with.1.as_str()), (code, ""), "{}", with.2);
        assert_eq!(with, without, "{path}");
        assert!(!with.2.contains("short"), "{}", with.2);
    }
}

#[test]
fn encode_short_counts() {
    let (path, xpub, _) = EXAMPLES[0];
    for (more, characters) in [
        (&["--tie", "7cb27ebf"][..], 191),
        (&["--untied"], 183),
        (&["--untied", "--privacy-preserving"], 177),
    ] {
        let path = format!("m/{path}");
        let mut args = vec!["encode", "--xpub", xpub, "--origin-path", &path];
        if !more.contains(&"--privacy-preserving") {
            args.extend(["--origin-fingerprint", "73c5da0a"]);
        }
        args.extend(more);
        args.push("--short-path");
        let (code, out, err) = run(&args);
        assert_eq!(code, 0, "{err}");
        assert_eq!(
            out.lines().map(str::len).sum::<usize>(),
            characters,
            "{more:?}"
        );
    }
}

/// The help of the flag, and its place in the flags: directly after
/// `--path-exact`.
#[test]
fn short_path_help_and_place() {
    const HELP: &str = "Write the origin path in its short form where it has one: 1 to 6 bytes in place of 17 to 22, so fewer characters to engrave. The paths are those of BIP 44, 48, 49, 84, 86, 87 and Refugium at any account number. A program that does not know the form refuses the card. Where a path has no short form, or is one byte already, the card is made as without this flag and a note says so.";
    let (code, out, err) = run(&["encode", "--help"]);
    assert_eq!(code, 0, "{err}");
    let words: Vec<&str> = out.split_whitespace().collect();
    assert!(
        words.join(" ").contains(&format!("--short-path {HELP} --")),
        "{out}"
    );

    let (code, out, err) = run(&["gui-schema"]);
    assert_eq!(code, 0, "{err}");
    let schema: serde_json::Value = serde_json::from_str(&out).unwrap();
    let flags = &schema["subcommands"][0]["flags"];
    let flags = flags.as_array().unwrap();
    let at = flags.iter().position(|f| f["name"] == "--short-path");
    let at = at.expect("--short-path in gui-schema");
    assert_eq!(flags[at - 1]["name"], "--path-exact");
    assert_eq!(flags[at]["kind"], "boolean");
    assert_eq!(flags[at]["required"], false);
}
