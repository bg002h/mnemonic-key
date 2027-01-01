//! What `mk` says when it cannot read what it was given: which string is at
//! fault, that a string is missing, that the strings are of two cards, that a
//! card is of an older version or breaks the key rules. And that no refusal
//! shows a character of a value that it calls "not echoed". Signet test keys.

use std::io::Write;
use std::process::{Command, Stdio};
use std::str::FromStr;

use bitcoin::NetworkKind;
use bitcoin::bip32::{DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::Secp256k1;
use mk_codec::KeyCard;

/// Exit code, stdout, stderr.
fn mk_with(args: &[&str], stdin: &str) -> (i32, String, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_mk"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let o = child.wait_with_output().unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

fn mk(args: &[&str]) -> (i32, String, String) {
    mk_with(args, "")
}

/// The strings of a card at `path` that names `ties` wallets: 2 strings for one,
/// 3 for six and more.
fn card(path: &str, ties: u8) -> Vec<String> {
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(NetworkKind::Test, &[0x42; 32]).unwrap();
    let path = DerivationPath::from_str(path).unwrap();
    let key = master.derive_priv(&secp, &path).unwrap();
    mk_codec::encode(&KeyCard::new(
        (0..ties).map(|i| [i + 1; 4]).collect(),
        Some(master.fingerprint(&secp)),
        path,
        Xpub::from_priv(&secp, &key),
    ))
    .unwrap()
}

/// `s` with the character at `at` (counted from 1 after `mk1`) made `c`.
fn put(s: &str, at: usize, c: char) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    chars[2 + at] = c;
    chars.into_iter().collect()
}

/// `s` with eight characters wrong: more than can be put right.
fn damaged(s: &str) -> String {
    (20..28).fold(s.to_string(), |s, at| {
        let c = s.as_bytes()[2 + at];
        put(&s, at, if c == b'q' { 'p' } else { 'q' })
    })
}

/// Every verb that reads a card (`repair` aside, which keeps its own lines).
const VERBS: [&[&str]; 5] = [
    &["decode"],
    &["inspect"],
    &["verify"],
    &["address"],
    &["derive", "--index", "0"],
];

/// Each verb refuses `strings` with 2, nothing on stdout and `want`; with
/// `--json` the same sentence and the codec's name of the error.
fn refused(strings: &[String], kind: &str, want: &str) {
    let strings: Vec<&str> = strings.iter().map(String::as_str).collect();
    for verb in VERBS {
        let args = [verb, &strings].concat();
        let (code, out, err) = mk(&args);
        assert_eq!((code, out.as_str()), (2, ""), "{verb:?}: {err}");
        assert_eq!(err, format!("error: {want}\n"), "{verb:?}");
        let (code, out, err) = mk(&[&args[..], &["--json"]].concat());
        assert_eq!((code, err.as_str()), (2, ""), "{verb:?}: {out}");
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["error"]["kind"], kind, "{verb:?}");
        assert_eq!(v["error"]["message"], want, "{verb:?}");
    }
}

#[test]
fn an_error_names_the_string_and_the_position_from_1() {
    let good = card("m/84h/1h/0h", 7);
    assert_eq!(good.len(), 3);
    let mut bad = good.clone();
    bad[2] = put(&bad[2], 9, 'b');
    refused(
        &bad,
        "InvalidChar",
        "string 3 of 3, in the order given: invalid character b at position 9, counted from 1 \
         after mk1 without blanks, hyphens or commas",
    );
    // One string alone needs no number. An escape character is not sent on.
    refused(
        &[put(&good[0], 30, '\u{1b}')],
        "InvalidChar",
        "invalid character \\u{1b} at position 30, counted from 1 after mk1 without blanks, hyphens or commas",
    );
    let mut bad = good.clone();
    bad[1] = damaged(&bad[1]);
    let (code, _, err) = mk(&["decode", &bad[0], &bad[1], &bad[2]]);
    assert_eq!(code, 2);
    assert!(
        err.starts_with("error: string 2 of 3, in the order given: BCH uncorrectable"),
        "{err}"
    );
    // A file: the lines that hold no string are not counted, a text is not shown.
    let file = format!("# plate\n\n{}\nabandon ability 1 able\n", good[0]);
    let (code, _, err) = mk_with(&["decode", "-"], &file);
    assert_eq!(code, 2);
    assert_eq!(
        err.lines().last().unwrap(),
        "error: string 2 of 2, in the order given: invalid HRP (not echoed); an mk1 string starts \
         with mk1"
    );
}

#[test]
fn a_string_that_is_missing_or_given_twice_is_named() {
    let c = card("m/84h/1h/0h", 7);
    let missing = |rest: &str| format!("a string is missing: this card has 3 strings, and {rest}");
    let kind = "ChunkedHeaderMalformed";
    refused(
        &[c[2].clone(), c[0].clone()],
        kind,
        &missing("string 2 was not given"),
    );
    refused(
        &[c[1].clone()],
        kind,
        "strings are missing: this card has 3 strings, and strings 1 and 3 were not given",
    );
    refused(
        &[c[0].clone(), c[1].clone(), c[0].to_uppercase()],
        kind,
        &missing("string 3 was not given; string 1 was given twice"),
    );
    refused(
        &[c[0].clone(), c[1].clone(), c[2].clone(), c[1].clone()],
        kind,
        "this card has 3 strings, and string 2 was given twice",
    );
    // The strings of the card, each once, in any order.
    let (code, _, err) = mk(&["decode", &c[2], &c[0], &c[1]]);
    assert_eq!(code, 0, "{err}");
}

/// The file that `mk encode --keys FILE --out OUT` writes holds several cards.
#[test]
fn strings_of_several_cards_are_said_to_be_that() {
    let d = tempfile::tempdir().unwrap();
    let (keys, out) = (d.path().join("keys"), d.path().join("out"));
    let secp = Secp256k1::new();
    let master = Xpriv::new_master(NetworkKind::Test, &[0x42; 32]).unwrap();
    let mut records = String::new();
    for account in 0..6 {
        let path = DerivationPath::from_str(&format!("m/48h/1h/{account}h/2h")).unwrap();
        let key = Xpub::from_priv(&secp, &master.derive_priv(&secp, &path).unwrap());
        records += &format!("[{}/{path}]{key}\n", master.fingerprint(&secp));
    }
    std::fs::write(&keys, records).unwrap();
    let (keys, out) = (keys.to_str().unwrap(), out.to_str().unwrap());
    let (code, _, err) = mk(&["encode", "--keys", keys, "--untied", "--out", out]);
    assert_eq!(code, 0, "{err}");
    let written = std::fs::read_to_string(out).unwrap();
    let strings: Vec<&str> = written.lines().collect();
    let id = |s: &str| {
        let d = mk_codec::string_layer::decode_string(s).unwrap();
        match mk_codec::string_layer::StringLayerHeader::from_5bit_symbols(d.data())
            .unwrap()
            .0
        {
            mk_codec::string_layer::StringLayerHeader::Chunked { chunk_set_id, .. } => {
                format!("{chunk_set_id:05x}")
            }
            h => panic!("{h:?}"),
        }
    };
    let (code, _, err) = mk(&["decode", "--in", out]);
    assert_eq!(code, 2);
    let want = format!(
        "error: these are strings of 6 cards, and mk reads one card at a time. Counted in the \
         order given, card {} has strings 1 and 2, card {} has strings 3 and 4, card {} has \
         strings 5 and 6, card {} has strings 7 and 8, and 2 more. Give the strings of one card.\n",
        id(strings[0]),
        id(strings[2]),
        id(strings[4]),
        id(strings[6]),
    );
    assert_eq!(err, want);
    // What it asks for.
    let (code, _, err) = mk(&["decode", strings[2], strings[3]]);
    assert_eq!(code, 0, "{err}");
    let (code, out, _) = mk(&["decode", "--json", strings[0], strings[2]]);
    assert_eq!(code, 2);
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["error"]["kind"], "ChunkSetIdMismatch");
}

/// The strings of a card with version 0 in each.
fn old_card() -> Vec<String> {
    card("m/84h/1h/0h", 1)
        .iter()
        .map(|s| {
            let d = mk_codec::string_layer::decode_string(s).unwrap();
            let mut symbols = d.data().to_vec();
            symbols[0] = 0;
            mk_codec::string_layer::bch::encode_5bit_to_string(&symbols).unwrap()
        })
        .collect()
}

/// The strings of a card with version 0 in each: refused by every verb, and the
/// person hears what reads it. One string of two, and a string that had to be
/// mended, get the same line, so it never calls the card good.
#[test]
fn a_version_0_card_is_not_called_good_or_bad() {
    let old = old_card();
    // The sentence is the one of every tool, so the rest has a line of its own.
    let sentence = "mk1 version 0 is not one this release reads (it reads 1)";
    let note = "note: cards made before mk 0.24.0 have version 0. That is no fault: mk 0.23.0 \
        reads them, and says whether this card is whole. Download it from \
        https://github.com/bg002h/mnemonic-key/releases/tag/mk-cli-v0.23.0\n";
    for verb in VERBS {
        for strings in [&old[..], &old[..1]] {
            let strings: Vec<&str> = strings.iter().map(String::as_str).collect();
            let args = [verb, &strings].concat();
            let (code, out, err) = mk(&args);
            assert_eq!((code, out.as_str()), (2, ""), "{verb:?}");
            assert_eq!(err, format!("error: {sentence}\n{note}"), "{verb:?}");
            let (code, out, err) = mk(&[&args[..], &["--json"]].concat());
            assert_eq!((code, err.as_str()), (2, note), "{verb:?}");
            let v: serde_json::Value = serde_json::from_str(&out).unwrap();
            assert_eq!(v["error"]["message"], sentence, "{verb:?}");
        }
    }
}

/// `mk repair` mends a character of a version 0 card, and says what reads it.
#[test]
fn a_mended_version_0_card_says_what_reads_it() {
    let good = &old_card()[0];
    let c = if good.as_bytes()[42] == b'q' {
        'p'
    } else {
        'q'
    };
    let (code, out, err) = mk(&["repair", &put(good, 40, c)]);
    assert_eq!(code, 22, "{err}");
    assert!(out.contains(good.as_str()), "{out}");
    assert!(
        err.contains(
            "(it reads 1)\nnote: cards made before mk 0.24.0 have version 0. That is no fault: \
             mk 0.23.0 reads them, and says whether this card is whole. Download it from \
             https://github.com/bg002h/mnemonic-key/releases/tag/mk-cli-v0.23.0\n"
        ),
        "{err}"
    );
}

/// Three plates written by hand: a depth-0 key with a parent, and depth-0 and
/// depth-1 keys under a foreign fingerprint. No verb prints anything of them.
#[test]
fn no_verb_reads_a_card_that_breaks_the_key_rules() {
    for (strings, kind, text) in [
        (
            [
                "mk1pp5g74pqpgqaatd7allqqpp4sl8szqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqnehen8uw85a00snv0p5tec",
                "mk1pp5g74ppl8wthtz45p3ftn58pvrs9xlumvkuu2xet8egzkcklqte3g3atwxqjkhhmks8n4h2y",
            ],
            "MasterParentFingerprintNonzero",
            "depth-0 key has parent fingerprint 01010101; BIP 32 requires 00000000 for a master key. mk cannot write a version 1 card with this conflict. Check the public key, path and master fingerprint in the original wallet before making the card again",
        ),
        (
            [
                "mk1ppalykpqpcqaatd7al02m0h0lcqqgdv8euqqqqqqqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqszqgpqyqsywnv2n379zt8gp6p",
                "mk1ppalykpp0xlxvlhemja6c4dqv22uapctqupfhlxm9h8z3k2e72q4k9hcz7vwljtw2gncxku9m6h3gge",
            ],
            "MasterFingerprintMismatch",
            "origin fingerprint deadbeef is not the depth-0 key's own fingerprint 751e76e8. mk cannot write a version 1 card with this conflict. Check the public key, path and master fingerprint in the original wallet before making the card again",
        ),
        (
            [
                "mk1ppx85tpqpcqaatd7al02m0h0lcqsqpp4sl8h28nkaq2rw39uktvh6uenflm3rxqw9jllmjktc059yn75stew08xve94t28j5lwtdxfrv9s8v",
                "mk1ppx85tppqgx00lerqaq42pmr6f79l0erqcejj2g8umwpudmkpn4h093lwzzekv0gh68qj5srwxcn63f4y",
            ],
            "OriginParentFingerprintMismatch",
            "origin fingerprint deadbeef is not the depth-1 key's parent fingerprint 751e76e8; at depth 1 the parent is the master. mk cannot write a version 1 card with this conflict. Check the public key, path and master fingerprint in the original wallet before making the card again",
        ),
    ] {
        refused(&strings.map(String::from), kind, text);
        let (code, out, err) = mk(&["repair", strings[0], strings[1]]);
        assert!(err.contains("before making the card again"), "{err}");
        assert_eq!((code, out.as_str()), (2, ""));
    }
}

/// A policy card of several md1 strings: the damaged string is named, and a
/// missing one is called missing.
#[test]
fn an_md1_string_that_is_damaged_or_missing_is_named() {
    let md1 = policy();
    let n = md1.len();
    assert!(n >= 3);
    let encode = |set: &[String]| {
        let mut args = vec!["encode", "--xpub", "x", "--origin-path", "m/84h/1h/0h"];
        args.push("--privacy-preserving");
        for s in set {
            args.extend(["--from-md1", s]);
        }
        let (code, out, err) = mk(&args);
        assert_eq!((code, out.as_str()), (2, ""), "{err}");
        err
    };
    let mut bad = md1.clone();
    bad[1] = damaged(&bad[1]);
    let err = encode(&bad);
    assert!(
        err.starts_with(&format!(
            "error: md1 input rejected: string 2 of {n}, in the order given: "
        )),
        "{err}"
    );
    let mut bad = md1.clone();
    bad[0] = put(&bad[0], 20, '\u{1b}');
    let err = encode(&bad);
    assert!(
        err.contains("string 1 of") && !err.contains('\u{1b}'),
        "{err:?}"
    );
    assert_eq!(
        encode(&md1[1..]),
        format!(
            "error: md1 input rejected: a string is missing: this policy card has {n} strings, \
             and {} were given\n",
            n - 1
        )
    );
}

/// The policy card `A` of `bh1119_keyed_policy`, two published test keys.
fn policy() -> Vec<String> {
    [
        "md1ps5ss3qqypfdsssj5qqcyxppgtcgu79mg9d2h0xd6dw9yqqqqqq9m5rru59sg8ujjpvj8vjsdd",
        "md1ps5ss3q9gwrh7h9q2hyxs7s5yl6smtcxjz9m806prlsm794tkxqs6806lhaes9lww0utxdwn8q",
        "md1ps5ss3qtapumfj075dhzfzvynh66n94j5lcxlmx9ayav9mj0jnqqqqqqyevrqndn6jp35lg09y",
        "md1ps5ss3qd9rllcf36szwcer8h73mk4csl2yu529qqleaqk0gwfmsrmrwqjfp9q79j4slhxp3rhg",
        "md1ps5ss3qj3vzpkjnmfvwrkyx47dy9h67qjg38enum27e2ttzcw4e9lwxqfytcxvah29jql",
    ]
    .map(String::from)
    .to_vec()
}

/// The refusals that say "(not echoed)" show no character of what was typed.
#[test]
fn a_value_that_is_not_echoed_leaves_no_character() {
    let base = ["encode", "--xpub", "x", "--privacy-preserving"];
    for typed in [
        "Z",
        "zebra zoo",
        "Zq!7",
        "1Z345678",
        "Ω",
        "m/9999999999",
        "m/Z",
        "m/4Z",
    ] {
        for (args, want) in [
            (
                [&base[..], &["--origin-path", "m/84h/1h/0h", "--tie", typed]].concat(),
                "error: --tie: invalid hex (not echoed); give 8 hex characters\n",
            ),
            (
                vec![
                    "encode",
                    "--untied",
                    "--xpub",
                    "x",
                    "--origin-path",
                    "m/84h/1h/0h",
                    "--origin-fingerprint",
                    typed,
                ],
                "error: --origin-fingerprint: invalid hex (not echoed); give 8 hex characters\n",
            ),
            (
                [&base[..], &["--untied", "--origin-path", typed]].concat(),
                "error: --origin-path: invalid derivation path (not echoed); write it as \
                 m/84h/0h/0h\n",
            ),
        ] {
            let (code, out, err) = mk(&args);
            assert_eq!((code, out.as_str(), err.as_str()), (2, "", want), "{typed}");
        }
        let (code, _, err) = mk(&["derive", "--path", typed]);
        assert_eq!(
            (code, err.as_str()),
            (
                64,
                "error: --path invalid derivation path (not echoed); write it as m/0/5\n"
            ),
            "{typed}"
        );
    }
    let xpub = "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a";
    let (code, _, err) = mk(&[
        "encode",
        "--xpub",
        xpub,
        "--origin-path",
        "m/84h/0h/0h",
        "--privacy-preserving",
        "--untied",
        "--chunk-set-id",
        "0xZ1",
    ]);
    assert_eq!(
        (code, err.as_str()),
        (
            2,
            "error: --chunk-set-id: invalid hex (not echoed); give at most 5 hex characters\n"
        )
    );
}

/// `0x` stands before the hex value of any of the three flags, not in a record.
#[test]
fn a_hex_value_may_have_0x() {
    let xpub = "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a";
    let make = |tie: &str, fp: &str| {
        mk(&[
            "encode",
            "--xpub",
            xpub,
            "--origin-path",
            "m/84h/0h/0h",
            "--origin-fingerprint",
            fp,
            "--tie",
            tie,
        ])
    };
    let plain = make("1a2b3c4d", "deadbeef");
    assert_eq!(plain.0, 0, "{}", plain.2);
    assert_eq!(make("0x1a2b3c4d", "0XDEADBEEF"), plain);
    let (code, _, err) = mk_with(
        &["encode", "--keys", "-", "--untied"],
        &format!("[0xdeadbe/84h/0h/0h]{xpub}\n"),
    );
    assert_eq!(code, 2, "{err}");
}

/// N3, N4: what the JSON of the verbs says of wallets and of mended characters.
#[test]
fn json_says_the_wallets_and_the_mended_characters() {
    let (_, xpub) = (
        "",
        "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a",
    );
    let encode = [
        "encode",
        "--xpub",
        xpub,
        "--origin-path",
        "m/84h/0h/0h",
        "--privacy-preserving",
        "--json",
    ];
    let json = |args: &[&str], want: i32| -> serde_json::Value {
        let (code, out, err) = mk(args);
        assert_eq!(code, want, "{args:?}: {err}");
        serde_json::from_str(&out).unwrap()
    };
    let v = json(&[&encode[..], &["--untied"]].concat(), 0);
    assert_eq!(v["wallet_ties"], serde_json::json!([]));
    let v = json(
        &[&encode[..], &["--tie", "bbbbbbbb", "--tie", "aaaaaaaa"]].concat(),
        0,
    );
    assert_eq!(
        v["wallet_ties"],
        serde_json::json!(["aaaaaaaa", "bbbbbbbb"])
    );

    let clean = card("m/84h/1h/0h", 0);
    let mut mended = clean.clone();
    for (string, at) in [(0, 40), (1, 30), (1, 31)] {
        let c = mended[string].as_bytes()[2 + at];
        mended[string] = put(&mended[string], at, if c == b'q' { 'p' } else { 'q' });
    }
    for verb in VERBS {
        let read = |set: &[String], want| {
            let set: Vec<&str> = set.iter().map(String::as_str).collect();
            json(&[verb, &set, &["--json"]].concat(), want)
        };
        let v = read(&clean, 0);
        assert_eq!(v["corrected"], false, "{verb:?}");
        assert_eq!(v["corrections"], serde_json::json!([]), "{verb:?}");
        // The strings the other way round: `string` is the number on the card.
        mended.reverse();
        let v = read(&mended, 16);
        mended.reverse();
        assert_eq!(v["corrected"], true, "{verb:?}");
        assert_eq!(
            v["corrections"],
            serde_json::json!([
                {"string": 2, "characters": 2},
                {"string": 1, "characters": 1},
            ]),
            "{verb:?}"
        );
    }
}

/// N5: the note on mended characters counts the strings of the card from 1, and
/// the command that it names shows what was mended.
#[test]
fn the_note_on_mended_characters_names_a_command_that_is_kept() {
    let mut c = card("m/84h/1h/0h", 0);
    let was = c[1].as_bytes()[32];
    c[1] = put(&c[1], 30, if was == b'q' { 'p' } else { 'q' });
    let (code, _, err) = mk(&["decode", &c[0], &c[1]]);
    assert_eq!(code, 16);
    let note = "note: wrong characters on this card were corrected: 1 in string 2 of the card. The \
        card is whole, but at most 4 in one string can be put right; `mnemonic repair` with the \
        same strings shows which they were.";
    assert_eq!(err.lines().next().unwrap(), note);
}

#[test]
fn several_other_wallets_are_plural() {
    for (ties, named, none) in [
        (2, "wallets 01010101, 02020202", "neither is"),
        (3, "wallets 01010101, 02020202, 03030303", "none is"),
    ] {
        let strings = card("m/84h/1h/0h", ties);
        let mut args = vec!["address", "--network", "signet"];
        args.extend(strings.iter().map(String::as_str));
        let (code, out, err) = mk(&args);
        assert_ne!(code, 0);
        assert!(out.is_empty());
        assert!(
            err.contains(&format!("the card names {named}, and {none} the")),
            "{err}"
        );
    }
}

#[test]
fn repair_path_notes_identify_both_cards() {
    let a = card("m/84/1/0", 1);
    let b = card("m/84/1/1", 1);
    let mut args = vec!["repair"];
    args.extend(a.iter().chain(&b).map(String::as_str));
    let (_, _, err) = mk(&args);
    let notes: Vec<_> = err.lines().filter(|s| s.contains("unusual form")).collect();
    assert_eq!(notes.len(), 2, "{err}");
    for line in notes {
        assert!(line.contains("chunk_set_id"), "{line}");
    }
}

#[test]
fn malformed_options_keep_hidden_flags_out_of_usage() {
    for args in [
        ["encode", "--json", "--privacy-preserving=x"],
        ["encode", "--force-chunked", "--json=x"],
    ] {
        let (code, _, err) = mk(&args);
        assert_ne!(code, 0);
        assert!(!err.contains("--force-long-code"), "{err}");
    }
}

#[test]
fn output_directory_errors_identify_the_destination() {
    let tmp = tempfile::tempdir().unwrap();
    let blocked = tmp.path().join("blocked-output");
    std::fs::write(&blocked, "keep").unwrap();
    for verb in ["gen-man", "vectors"] {
        let (code, _, err) = mk(&[verb, "--out", blocked.to_str().unwrap()]);
        assert_eq!(code, 32, "{err}");
        assert!(err.contains("blocked-output"), "{err}");
        assert_eq!(std::fs::read(&blocked).unwrap(), b"keep");
    }
}
