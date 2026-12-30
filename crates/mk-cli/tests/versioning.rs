//! The one version rule for `mk1` (`SPEC_versioning_v0_1`, R16-R18, R26-R29,
//! R59). Every string comes from the shared vector file, except the set of one
//! type that the file has no row for.

use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;
use mk_codec::string_layer::bch::{bytes_to_5bit, encode_5bit_to_string};

const VECTORS: &str = include_str!("../../../testdata/version-rule.tsv");

/// The exit status of a repair that used a correction and printed a string it
/// does not read: 16 + 4 + 2.
const REPAIRED_UNREAD: i32 = 22;

struct Row {
    id: &'static str,
    result: &'static str,
    strings: Vec<String>,
    sentence: &'static str,
    corrected: &'static str,
}

fn rows() -> Vec<Row> {
    VECTORS
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.split('\t');
            let id = f.next()?;
            if f.next()? != "mk1" {
                return None;
            }
            Some(Row {
                id,
                result: f.next()?,
                strings: f.next()?.split(',').map(str::to_string).collect(),
                sentence: f.next().unwrap_or(""),
                corrected: f.next().unwrap_or(""),
            })
        })
        .collect()
}

fn row(id: &str) -> Row {
    rows().into_iter().find(|r| r.id == id).unwrap()
}

/// `mk <verb> <strings>`: (code, stdout, stderr).
fn mk(verb: &str, strings: &[String]) -> (i32, String, String) {
    let o = Command::cargo_bin("mk")
        .unwrap()
        .arg(verb)
        .args(strings)
        .output()
        .unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}

/// The strings `mk repair` printed, without its report lines.
fn printed(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .filter(|l| l.starts_with("mk1"))
        .map(str::to_string)
        .collect()
}

fn t6(stderr: &str) -> Vec<&str> {
    stderr
        .lines()
        .filter(|l| l.contains("corrected, but"))
        .collect()
}

fn codec_text(strings: &[String]) -> String {
    let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
    mk_codec::decode(&refs)
        .err()
        .map(|e| e.to_string())
        .unwrap_or_default()
}

/// The codec says the sentence exactly; `mk decode` puts its usual beginning
/// before it and nothing after it (R22), exit 2, nothing on stdout.
fn refused(strings: &[String], sentence: &str) -> Result<(), String> {
    let text = codec_text(strings);
    if text != sentence {
        return Err(format!("codec: {text}"));
    }
    let (code, out, err) = mk("decode", strings);
    if code == 2 && out.is_empty() && err.lines().any(|l| l.ends_with(sentence)) {
        Ok(())
    } else {
        Err(format!("mk decode: {code}: {}", err.trim()))
    }
}

/// `mk repair` corrected a string that is then refused with `sentence`.
fn repaired_but(damaged: &[String], corrected: &[String], sentence: &str) -> Result<(), String> {
    let (code, out, err) = mk("repair", damaged);
    let line = format!("mk: repair: corrected, but {sentence}");
    let gone = ["correction UNVERIFIED", "is not an mk1 chunk"];
    if code == REPAIRED_UNREAD
        && printed(&out) == corrected
        && t6(&err) == [line.as_str()]
        && !gone.iter().any(|g| err.contains(g))
    {
        Ok(())
    } else {
        Err(format!("mk repair: {code}: {out}{}", err.trim()))
    }
}

fn check(r: &Row) -> Result<(), String> {
    match r.result {
        "ok" => {
            let (code, _, err) = mk("decode", &r.strings);
            (code == 0).then_some(()).ok_or(err)
        }
        "version" | "mismatch" | "kind" | "reserved" | "tie" => refused(&r.strings, r.sentence),
        // Refused with a text of before the version rule.
        "any" => {
            let (code, out, err) = mk("decode", &r.strings);
            (code == 2 && out.is_empty() && !err.contains("is not one this release reads"))
                .then_some(())
                .ok_or(err)
        }
        "repair" => {
            refused(&r.strings, r.sentence)?;
            let corrected = [r.corrected.to_string()];
            repaired_but(&r.strings, &corrected, r.sentence)?;
            refused(&corrected, r.sentence)
        }
        other => Err(format!("unknown result {other}")),
    }
}

#[test]
fn versioning_mk_vectors() {
    let rows = rows();
    assert_eq!(rows.len(), 120);
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|r| check(r).err().map(|e| format!("{}: {e}", r.id)))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} wrong\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// One data character changed.
fn damage(s: &str, at: usize) -> String {
    const ALPHABET: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let mut c: Vec<char> = s.chars().collect();
    let cur = ALPHABET.find(c[at]).unwrap();
    c[at] = ALPHABET.as_bytes()[(cur + 7) % 32] as char;
    c.into_iter().collect()
}

#[test]
fn versioning_repair_unread_set() {
    let r = row("mk1-version-2-set");
    assert!(r.strings.len() > 1);
    let mut damaged = r.strings.clone();
    damaged[0] = damage(&damaged[0], 20);
    repaired_but(
        &damaged,
        &r.strings,
        "mk1 version 2 is not one this release reads (it reads 1)",
    )
    .unwrap();
}

/// A string that needed no correction: the plain refusal (R28). No plan row.
#[test]
fn mk_repair_of_a_clean_unread_set_is_a_plain_refusal() {
    let r = row("mk1-version-2-set");
    let (code, out, err) = mk("repair", &r.strings);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert!(
        err.lines()
            .any(|l| l.ends_with("mk1 version 2 is not one this release reads (it reads 1)")),
        "{err}"
    );
    assert!(t6(&err).is_empty(), "{err}");
    // R22: the usual beginning, as `mk decode` says it.
    assert_eq!(
        err.lines().next(),
        mk("decode", &r.strings).2.lines().next()
    );
}

/// A string-header type that is not 0 or 1 (T4). No vector row has one.
#[test]
fn mk_type_is_named() {
    let mut data = vec![1u8, 2];
    data.extend(bytes_to_5bit(&[0u8; 8]));
    let s = vec![encode_5bit_to_string(&data).unwrap()];
    let sentence = "mk1 type 2 is not one this release reads (it reads 0, 1)";
    refused(&s, sentence).unwrap();
    repaired_but(&[damage(&s[0], 8)], &s, sentence).unwrap();
}

/// A correction that ends in a content refusal of a whole chunk set (R26, T2):
/// printed, where a set that does not reassemble is not. No plan row.
#[test]
fn mk_repair_of_a_set_with_another_content_version_says_corrected_but() {
    let r = row("mk1-content-version-2");
    let mut damaged = r.strings.clone();
    damaged[0] = damage(&damaged[0], 20);
    repaired_but(&damaged, &r.strings, r.sentence).unwrap();
}

/// One payload symbol changed and the checksum made again: what a wrong
/// correction leaves behind.
fn miscorrected(s: &str, at: usize) -> String {
    let mut data = mk_codec::string_layer::decode_string(s)
        .unwrap()
        .data()
        .to_vec();
    data[at] ^= 1;
    encode_5bit_to_string(&data).unwrap()
}

/// R29: one unread string in the batch does not turn off the check of the
/// read set beside it.
#[test]
fn versioning_repair_complete_group_still_checked() {
    let good = row("mk1-ok-set").strings;
    let unread = row("mk1-version-2-set").strings[0].clone();
    let sentence = "mk1 version 2 is not one this release reads (it reads 1)";

    let mut bad = good.clone();
    bad[0] = damage(&miscorrected(&good[0], 40), 20);
    let (code, out, alone) = mk("repair", &bad);
    assert_eq!((code, out.as_str()), (2, ""), "{alone}");
    bad.push(damage(&unread, 20));
    let (code, out, err) = mk("repair", &bad);
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    assert_eq!(err, alone);

    let mut typed = good.clone();
    typed[0] = damage(&good[0], 20);
    typed.push(damage(&unread, 20));
    let mut corrected = good.clone();
    corrected.push(unread);
    repaired_but(&typed, &corrected, sentence).unwrap();
}

/// A policy card with two keys; the test key is its `@0`.
const MD1: [&str; 5] = [
    "md1ps5ss3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sg8ujjpvj8vjsdd",
    "md1ps5ss3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes9lww0utxdwn8q",
    "md1ps5ss3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqndn6jp35lg09y",
    "md1ps5ss3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9q79j4slhxp3rhg",
    "md1ps5ss3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfytcxvah29jql",
];

/// `mk <verb>` with the BIP-84 test key and the `md1` strings: (code, stdout, stderr).
fn mk_with_md1(verb: &str, extra: &[String], md1: &[String]) -> (i32, String, String) {
    let mut args: Vec<String> = [
        "--xpub",
        "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf",
        "--origin-fingerprint",
        "73c5da0a",
        "--origin-path",
        "m/48'/0'/0'/2'",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for s in md1 {
        args.extend(["--from-md1".to_string(), s.clone()]);
    }
    args.extend_from_slice(extra);
    mk(verb, &args)
}

/// The keyless `wpkh` card of md's `testdata/old-md1.txt`: made before the
/// version rule, so its first five bits read as version 4.
const OLD_MD1: &str = "md1yqpqqxzq2qwfv8urt848e";

/// R48: `mk` reads an `md1` of the new version; one with an unknown field is
/// refused with T3 (R37), an old one with T1. `encode` and `verify` are the
/// verbs that take an `md1`.
#[test]
fn versioning_mk_reads_new_md1() {
    let good = MD1.map(str::to_string);
    let (code, out, err) = mk_with_md1("encode", &[], &good);
    assert_eq!(code, 0, "{err}");
    let card = printed(&out);
    assert!(!card.is_empty(), "{out}");
    let (code, _, err) = mk_with_md1("verify", &card, &good);
    assert_eq!(code, 0, "{err}");

    let old = [OLD_MD1.to_string()];
    for (verb, extra) in [("encode", &[][..]), ("verify", &card[..])] {
        let (code, out, err) = mk_with_md1(verb, extra, &old);
        assert_eq!(code, 2, "{verb}: {err}");
        assert_eq!(out, "", "{verb}");
        assert_eq!(
            err,
            "error: md1 input rejected: md1 version 4 is not one this release reads (it reads 1)\n",
            "{verb}"
        );
    }

    for id in ["md1-field-4-single", "md1-field-4-set"] {
        let line = VECTORS
            .lines()
            .find(|l| l.split('\t').next() == Some(id))
            .unwrap();
        let f: Vec<&str> = line.split('\t').collect();
        let md1: Vec<String> = f[3].split(',').map(str::to_string).collect();
        for (verb, extra) in [("encode", &[][..]), ("verify", &card[..])] {
            let (code, out, err) = mk_with_md1(verb, extra, &md1);
            assert_eq!(code, 2, "{id} {verb}: {err}");
            assert_eq!(out, "", "{id} {verb}");
            assert_eq!(
                err,
                format!("error: md1 input rejected: {}\n", f[4]),
                "{id} {verb}"
            );
        }
    }
}

/// Every order of the strings: six for a set of three.
fn orders(strings: &[String]) -> Vec<Vec<String>> {
    if strings.len() <= 1 {
        return vec![strings.to_vec()];
    }
    let mut all = Vec::new();
    for i in 0..strings.len() {
        let mut rest = strings.to_vec();
        let first = rest.remove(i);
        for mut order in orders(&rest) {
            order.insert(0, first.clone());
            all.push(order);
        }
    }
    all
}

/// Spec section 9 (R59) and section 11: `md1` strings of a set with versions 1
/// and 2 give T1 for 2, whichever is first; a set whose content has another
/// version names both numbers. Both are refused with exit 2 and no stdout.
#[test]
fn versioning_mk_md1_set_versions() {
    let good = MD1.map(str::to_string);
    let (code, out, err) = mk_with_md1("encode", &[], &good);
    assert_eq!(code, 0, "{err}");
    let card = printed(&out);
    for id in ["md1-version-mixed", "md1-content-version-2"] {
        let line = VECTORS
            .lines()
            .find(|l| l.split('\t').next() == Some(id))
            .unwrap();
        let f: Vec<&str> = line.split('\t').collect();
        let md1: Vec<String> = f[3].split(',').map(str::to_string).collect();
        let all = orders(&md1);
        assert_eq!(all.len(), 6, "{id}");
        for (n, order) in all.iter().enumerate() {
            for (verb, extra) in [("encode", &[][..]), ("verify", &card[..])] {
                let (code, out, err) = mk_with_md1(verb, extra, order);
                assert_eq!(code, 2, "{id} {n} {verb}: {err}");
                assert_eq!(out, "", "{id} {n} {verb}");
                assert_eq!(
                    err,
                    format!("error: md1 input rejected: {}\n", f[4]),
                    "{id} {n} {verb}"
                );
            }
        }
    }
}

#[test]
fn unread_header_has_position_but_no_chunk_index() {
    let mut damaged = row("mk1-version-2-set").strings;
    damaged[0] = damage(&damaged[0], 20);
    let (_, text, _) = mk("repair", &damaged);
    assert!(text.contains("string 1 of the input"), "{text}");
    damaged.insert(0, "--json".into());
    let (_, body, _) = mk("repair", &damaged);
    let j: serde_json::Value = serde_json::from_str(&body).unwrap();
    let r = &j["repairs"][0];
    assert_eq!(r["input_index"], 0);
    assert_eq!(r.get("chunk_index"), Some(&serde_json::Value::Null));
}
