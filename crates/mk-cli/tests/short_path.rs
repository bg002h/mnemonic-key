//! `mk` reads a key card whose path is in the short form, and says so. A card
//! in today's form is shown as before. Published test keys only.

use std::process::Command;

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
