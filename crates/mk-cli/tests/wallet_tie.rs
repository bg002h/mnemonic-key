//! The key card's wallet tie: the step 2 rows of
//! `SPEC_mk1_optional_wallet_tie_v0_4` (sections 3.3, 4.1, 5.5), one test per
//! row under the row's name. Each runs the printed command. The md1 fixtures
//! were made with `md` 0.27.0; the card of the example and its ties come from
//! the spec's own script, not from this code. Published signet test keys only.

use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;
use mk_codec::string_layer::bch::{
    bytes_to_5bit, decode_string, encode_5bit_to_string, five_bit_to_bytes,
};

const A: &str = "tpubDFH9dgzveyD8zTbPUFuLrGmCydNvxehyNdUXKJAQN8x4aZ4j6UZqGfnqFrD4NqyaTVGKbvEW54tsvPTK2UoSbCC1PJY8iCNiwTL3RWZEheQ";
const B: &str = "tpubDEfobrrtptRTbKf4gysDhoabneABDTAcdj3Vbn4XwPsLE2pmqpizSPRG6zHsbAMuiSgWmWPsYCLHTKTPpyrGJ5rAoTpKoQNZcxodiPf2tSJ";
const C: &str = "tpubDEwqCvJxKwKWX9xvRe48uofWJn1Y89Jn8UeH1Efrjb1UEVjUDy3URYTiqWaVCW7WdvHrL8XrSihHEhTwv5H3VDJoakjuCHiAnr6xcF2Xm4s";
const D: &str = "tpubDFPtPArj4GzBEFHohegg1Xatrc1Fi9oSox5LzuSRX91miwQxuUrEpBxpvDRsmZYJKYFhgdK3UStsjC8JKXfUbMinjFqiEM4uNwzVaCaHpys";
const PATH: &str = "m/48'/1'/0'/2'";

const ONE_TIE: &str = "7cb27ebf";
const TWO_TIE: &str = "4bb3aabd";
const MIX_TIE: &str = "4ecb83de";

/// Wallet one: `wsh(sortedmulti(2,A,B,C))`.
const ONE: &str = "\
md1p5m4y3gqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcc5xg5qxxhn7qqqqqqq820h67ajelp5sjfskzgt540kk
md1p5m4y3g9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5g62syzm5ymg54
md1p5m4y3gfrnsvqajsz7npnjl9q0jjx992d365sqqqqqznu9qjj4flxl5puadal5n2whp75s5vj3vq3es898ltz
md1p5m4y3gdyl2y4a667n6mt70rfefgf2qu3dnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yuh2u6m5472998
md1p5m4y3gsruvktrj0d6jqqqqqqxew36cgra3ahjmh5y92aa4x58vtlw20u02juallz9xkqh8s9w8qw42wdpxwg
md1p5m4y3ghghmlqpcy4g8yaelkm05pemsecz00p56ug9utu92lhq6m40wga8rw0z790cqpd25h4nvyllyf
";
/// Keys A, C, D.
const MIX: &str = "\
md1pk3udpgqyzfds3cf2qqvzrs3pstucw0za5zj2ry2qrglkxknrxhn7qqqqqqq820h67ajelp549qgq9xgwgv8r
md1pk3udpg9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5y7v67mz6yfv99
md1pk3udpgfrnsvqajsz7npnjl9q0jjx992d365sqqqqqrvhgavyp7c7medm6zz4w76n2rk9lhyg5fm2td37z76n
md1pk3udpgd8784fwwll3zntqtne5talsquz25rjwulmdh6quacvup8hs6dwyz797z40msdd6h5m7tda52ue2m3p
md1pk3udpgnywn3h830zh7qqqqqqqf495r0n6q7qw99uv9n5zjhnweg7yju4d3k6k2t2ft0pyusvq8ht82jwypr0
md1pk3udpg55jy9gp8tam8lfvjkktcc6t38nsw9s4rs4qwunumhpjm40ndg4pflhc4ycqq3t82gjxnmau6y
";
/// Wallet two: keys A, B, D.
const TWO: &str = "\
md1psxxupgqyzfds3cf2qqvzrs3pstucw0za5znwrg3hcclkxknrxhn7qqqqqqq820h67ajelp5jgluv4dz0mcme
md1psxxupg9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5dsl3ajz54qjxl
md1psxxupgfrnsvqajsz7npnjl9q0jjx992d365sqqqqqznu9qjj4flxl5puadal5n2whp75s5vhmepgff85u9eg
md1psxxupgdyl2y4a667n6mt70rfefgf2qu3dnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yealartd403lhd
md1psxxupgsruvktrj0d6jqqqqqqqf495r0n6q7qw99uv9n5zjhnweg7yju4d3k6k2t2ft0pyus56yu2wcaaznmh
md1psxxupg55jy9gp8tam8lfvjkktcc6t38nsw9s4rs4qwunumhpjm40ndg4pflhc4ycqqgv8pwzag7m9ly
";
/// Wallet one's template, without keys.
const TEMPLATE: &str = "md1pqjtvywz2sqrqsuygvrnqv59gg4qcv0";
/// Wallet one without `@2`.
const PARTIAL: &str = "\
md1pah5ypqqyzfds3cf2qqvzrs3pstcsw0za5znwrg3hcnt32qqqqqqqr48ma0wc32snftl2tjzrj
md1pah5ypqyk0cd0w9xqn97n3l8kwz6ua8fsrszypw7v8d4zp6mhy8qr2682rumq9r2v2lukagxek
md1pah5ypqg9rytw6xmfpsu7z25wwpsrk2qt6vxwtu5p72gc54fk82jqqqqqq20s2j02gmgjuc8ax
md1pah5ypqv2p992n7dlgre6mmlfx5awrafpg6f75ftm44a84khu7xnjjsj5pezcj7w9rmjkxnvuh
md1pah5ypq3nlz3ernec66754la7d7dd8sg9jyglu2mx3hg2yruvktrj0d6sqhv8ndv589s2f7
";
/// Wallet one with a hardened wildcard (`<0;1>/*h`); `md` does not write it, so
/// it was made with md-codec.
const HARDENED: &str = "\
md1pj5n0pgqyzfds3cf2qqwzrs3pstucw0za5znwrg3hcc5xg5qxxhn7qqqqqqq820h67ajelp5t00rjddlke4u5
md1pj5n0pg9ac5czvh6w8u7ecttn5axqwqgs9mesak5g8twusuqdtgag0nvpgezmk3k6gv88sj5l3pefqqcxr8h7
md1pj5n0pgfrnsvqajsz7npnjl9q0jjx992d365sqqqqqznu9qjj4flxl5puadal5n2whp75s5v968fumtt8lsgf
md1pj5n0pgdyl2y4a667n6mt70rfefgf2qu3dnlz3ernec66754la7d7dd8sg9jyglu2mx3hg2ytup4he0euj2xv
md1pj5n0pgsruvktrj0d6jqqqqqqxew36cgra3ahjmh5y92aa4x58vtlw20u02juallz9xkqh8sj9vfrh3z0efdr
md1pj5n0pghghmlqpcy4g8yaelkm05pemsecz00p56ug9utu92lhq6m40wga8rw0z790cqrxmtwlknw54up
";

const TIED_A: [&str; 2] = [
    "mk1ppwh20pqpcqhevn7haeutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4v3raepqeznq5p8ty",
    "mk1ppwh20pp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4f6af738rhal2ncejetd2",
];
const UNTIED_A: [&str; 2] = [
    "mk1ppuvmvpqp3eutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4dr4p7ds9zahurplhexyuxhvp",
    "mk1ppuvmvppj9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr4t3ndjh7fw7g5uljvvc08",
];
/// Key A's card as mk 0.23.0 writes it.
const VERSION_0_A: [&str; 2] = [
    "mk1qpn5m7pqqsq4kj90x4eutks2z5zrtp70htq5swgaf7ltmkt8uxhhznqfjlfclnm8pdwwn5cpcpzqh0xrk63qadmjrsp4v6dmqrrm2fy672lc",
    "mk1qpn5m7pp36slxcz3j9hdrd5scw0p9288qcpm9q9axr8972ql9yv225mr42wn06dwa4caqlq4hpw7y",
];

const M9: &str = "note: the card names no wallet. Nothing on it will show if it is mixed up with a card of another wallet of the same kind.";
const UNTIED_OK: &str = "OK: mk1 string(s) decode cleanly. The card names no wallet; only the values you gave were compared with it\n";
const TIED_OK: &str = "OK: mk1 string(s) decode cleanly (and any --xpub / --origin-* / --tie / --untied / --from-md1 inputs match)\n";

struct Out {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Out {
    /// The strings on stdout.
    fn strings(&self) -> Vec<&str> {
        assert_eq!(self.code, 0, "{}", self.stderr);
        self.stdout.lines().collect()
    }

    /// Refused with exactly this text, and nothing on stdout.
    fn refused(&self, code: i32, text: &str) {
        assert_eq!(self.stderr, format!("error: {text}\n"));
        assert_eq!((self.code, self.stdout.as_str()), (code, ""));
    }

    fn says(&self, line: &str) -> bool {
        self.stderr.lines().any(|l| l == line)
    }
}

fn mk(args: &[&str]) -> Out {
    let o = Command::cargo_bin("mk")
        .unwrap()
        .args(args)
        .output()
        .unwrap();
    Out {
        code: o.status.code().unwrap(),
        stdout: String::from_utf8(o.stdout).unwrap(),
        stderr: String::from_utf8(o.stderr).unwrap(),
    }
}

/// `mk encode` for one of the keys, with its origin.
fn encode(key: &str, extra: &[&str]) -> Out {
    let fp = match key {
        A => "73c5da0a",
        B => "b8688df1",
        C => "28645006",
        _ => "3f635a63",
    };
    let mut args = vec!["encode", "--xpub", key, "--origin-fingerprint", fp];
    args.extend(["--origin-path", PATH]);
    args.extend(extra);
    mk(&args)
}

fn verify(card: &[&str], extra: &[&str]) -> Out {
    let mut args = vec!["verify"];
    args.extend(card);
    args.extend(extra);
    mk(&args)
}

/// `--from-md1` for every string of a policy card.
fn from_md1(policy: &str) -> Vec<&str> {
    policy.lines().flat_map(|l| ["--from-md1", l]).collect()
}

/// `mk verify --json`: the parsed document.
fn verify_json(card: &[&str], extra: &[&str]) -> serde_json::Value {
    let mut args = extra.to_vec();
    args.push("--json");
    let o = verify(card, &args);
    assert_eq!(o.code, 0, "{}", o.stderr);
    serde_json::from_str(&o.stdout).unwrap()
}

/// The content bytes of a card's strings, without the joined hash.
fn content(strings: &[&str]) -> Vec<u8> {
    let mut all = Vec::new();
    for s in strings {
        let d = decode_string(s).unwrap();
        all.extend(five_bit_to_bytes(&d.data()[8..]).unwrap());
    }
    all.truncate(all.len() - 4);
    all
}

/// Version 1 strings around any content, written here so that a content which
/// the encoder refuses can be read.
fn wrap(content: &[u8]) -> Vec<String> {
    use bitcoin::hashes::{Hash, sha256};
    let hash = sha256::Hash::hash(content).to_byte_array();
    let stream = [content, &hash[..4]].concat();
    let id = mk_codec::derive_chunk_set_id(content);
    let pieces: Vec<&[u8]> = stream.chunks(53).collect();
    pieces
        .iter()
        .enumerate()
        .map(|(i, piece)| {
            let mut data = vec![1u8, 1];
            data.extend([15, 10, 5, 0].map(|s| (id >> s) as u8 & 31));
            data.extend([pieces.len() as u8 - 1, i as u8]);
            data.extend(bytes_to_5bit(piece));
            encode_5bit_to_string(&data).unwrap()
        })
        .collect()
}

fn decode_content(content: &[u8]) -> Out {
    let strings = wrap(content);
    let mut args = vec!["decode"];
    args.extend(strings.iter().map(String::as_str));
    mk(&args)
}

/// Key A's content after the ties.
fn after_ties() -> Vec<u8> {
    content(&UNTIED_A)[1..].to_vec()
}

#[test]
fn card_example_tied_and_untied() {
    let mut from_policy = from_md1(ONE);
    from_policy.extend(["--group-size", "0"]);
    let o = encode(A, &from_policy);
    assert_eq!(o.strings(), TIED_A);
    assert!(
        o.says("note: the card names wallet 7cb27ebf"),
        "{}",
        o.stderr
    );
    assert_eq!(encode(A, &["--tie", ONE_TIE]).strings(), TIED_A);
    assert_eq!(encode(A, &["--untied"]).strings(), UNTIED_A);
    assert_eq!(content(&TIED_A)[..6], [0x0e, 1, 0x7c, 0xb2, 0x7e, 0xbf]);
    assert_eq!(wrap(&content(&TIED_A)), TIED_A);

    let o = mk(&["decode", TIED_A[0], TIED_A[1]]);
    assert!(o.stdout.contains("\nwallet_ties:         7cb27ebf\n"));
    for verb in ["decode", "inspect"] {
        let o = mk(&[verb, UNTIED_A[0], UNTIED_A[1]]);
        assert!(
            o.stdout
                .contains("\nwallet_ties:         none (the card names no wallet)\n"),
            "{}",
            o.stdout
        );
        for (card, ties) in [
            (TIED_A, serde_json::json!([ONE_TIE])),
            (UNTIED_A, serde_json::json!([])),
        ] {
            let o = mk(&[verb, "--json", card[0], card[1]]);
            let doc: serde_json::Value = serde_json::from_str(&o.stdout).unwrap();
            assert_eq!(doc["wallet_ties"], ties);
            assert!(doc.get("policy_id_stubs").is_none());
        }
    }
}

#[test]
fn card_ties_sorted_and_single() {
    let o = encode(A, &["--tie", ONE_TIE, "--tie", TWO_TIE, "--tie", ONE_TIE]);
    let want = [0x0e, 2, 0x4b, 0xb3, 0xaa, 0xbd, 0x7c, 0xb2, 0x7e, 0xbf];
    assert_eq!(content(&o.strings())[..10], want);
    assert!(o.says("note: the card names wallets 4bb3aabd, 7cb27ebf"));

    // The same wallet from every kind of source is one tie.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("one.md1");
    std::fs::write(&file, ONE).unwrap();
    let mut args = from_md1(ONE);
    args.extend(["--from-md1-set", file.to_str().unwrap(), "--tie", ONE_TIE]);
    assert_eq!(encode(A, &args).strings(), TIED_A);

    // Also when one of them is written in capitals, as in a QR code.
    std::fs::write(&file, ONE.to_uppercase()).unwrap();
    assert_eq!(encode(A, &args).strings(), TIED_A);
}

#[test]
fn card_refuses_count_zero() {
    let bytes = [&[0x0e, 0][..], &after_ties()].concat();
    decode_content(&bytes).refused(
        2,
        "mk1: the card says that it names a wallet, and names none",
    );
}

#[test]
fn card_refuses_ties_out_of_order() {
    let card = |ties: &[&str]| {
        let mut bytes = vec![0x0e, ties.len() as u8];
        bytes.extend(ties.iter().flat_map(|t| hex::decode(t).unwrap()));
        bytes.extend(after_ties());
        decode_content(&bytes)
    };
    let text = "mk1: the wallets on the card are not in order";
    card(&[ONE_TIE, TWO_TIE]).refused(2, text);
    card(&[ONE_TIE, ONE_TIE]).refused(2, text);
    assert_eq!(card(&[TWO_TIE, ONE_TIE]).code, 0);
    // The reserved bit is refused as today, tied or not.
    for first in [0x0d, 0x0f] {
        let mut bytes = content(if first == 0x0d { &UNTIED_A } else { &TIED_A });
        bytes[0] = first;
        let o = decode_content(&bytes);
        assert_eq!((o.code, o.stdout.as_str()), (2, ""));
        assert_eq!(
            o.stderr,
            "error: mk1: reserved bits are not 0\nnote: the card may come from a newer mk than this one.\n"
        );
    }
}

#[test]
fn card_of_version_0_is_refused() {
    for verb in ["decode", "inspect", "verify", "address", "derive"] {
        let mut args = vec![verb, VERSION_0_A[0], VERSION_0_A[1]];
        if verb == "derive" {
            args.extend(["--index", "0"]);
        }
        mk(&args).refused(
            2,
            "mk1 version 0 is not one this release reads (it reads 1)\nnote: cards made \
             before mk 0.24.0 have version 0. That is no fault: mk 0.23.0 reads them, and says \
             whether this card is whole. Download it from \
             https://github.com/bg002h/mnemonic-key/releases/tag/mk-cli-v0.23.0",
        );
    }
    let o = mk(&["repair", VERSION_0_A[0], VERSION_0_A[1]]);
    assert_eq!((o.code, o.stdout.as_str()), (2, ""));
    assert!(o.says("error: mk1 version 0 is not one this release reads (it reads 1)"));
}

#[test]
fn encode_needs_a_choice() {
    encode(A, &[]).refused(
        64,
        "say which wallet the card names: --from-md1 or --from-md1-set with the policy card that holds every key, or --tie as mr create printed it for this plate; or --untied for a shorter card that names none",
    );
}

#[test]
fn encode_untied_excludes_ties() {
    let text = "--untied makes a card that names no wallet; leave out --tie, --from-md1 and --from-md1-set";
    encode(A, &["--untied", "--tie", ONE_TIE]).refused(64, text);
    encode(A, &["--untied", "--from-md1", TEMPLATE]).refused(64, text);
    // Refused before the file is looked for.
    encode(A, &["--untied", "--from-md1-set", "no-such-file"]).refused(64, text);
}

fn m4(place: u8) -> String {
    format!(
        "the policy card holds no key for @{place}, so the wallet has no name yet: it needs every key. Give the policy card with all keys, or make a card that names no wallet with --untied"
    )
}

#[test]
fn encode_from_keyless_md1_is_refused() {
    encode(A, &["--from-md1", TEMPLATE]).refused(2, &m4(0));
}

#[test]
fn encode_from_partly_keyed_md1_is_refused() {
    encode(A, &from_md1(PARTIAL)).refused(2, &m4(2));
}

#[test]
fn encode_untied_from_nothing_else() {
    let o = encode(A, &["--untied"]);
    assert_eq!(o.strings().concat().len(), 183);
    assert_eq!(o.stderr.lines().nth(1), Some(M9));

    // Several cards in one run: one note, after the last card.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("keys");
    let line = |fp: &str, key: &str| format!("[{fp}/48'/1'/0'/2']{key}\n");
    let keys = line("73c5da0a", A) + &line("b8688df1", B) + &line("28645006", C);
    std::fs::write(&file, keys).unwrap();
    let batch = |extra: &[&str]| {
        let mut args = vec!["encode", "--keys", file.to_str().unwrap()];
        args.extend(extra);
        mk(&args)
    };
    let notes = |o: &Out| -> Vec<String> {
        assert_eq!(o.code, 0, "{}", o.stderr);
        let lines = o.stderr.lines().filter(|l| l.contains("name"));
        lines.map(str::to_string).collect()
    };
    assert_eq!(
        notes(&batch(&["--untied"])),
        [
            "note: the 3 key cards name no wallet. Nothing on them will show if one is mixed up with a card of another wallet of the same kind."
        ]
    );
    assert_eq!(
        notes(&batch(&["--tie", ONE_TIE])),
        ["note: the 3 key cards name wallet 7cb27ebf"]
    );
    assert_eq!(
        notes(&batch(&["--tie", ONE_TIE, "--tie", TWO_TIE])),
        ["note: the 3 key cards name wallets 4bb3aabd, 7cb27ebf"]
    );
}

const COMPARED_KEY_ONLY: &str =
    "note: the card names no wallet; only its key and path were compared";

#[test]
fn verify_untied_says_what_it_compared() {
    let o = verify(&UNTIED_A, &from_md1(ONE));
    assert_eq!(o.code, 0, "{}", o.stderr);
    assert!(o.says(COMPARED_KEY_ONLY), "{}", o.stderr);
    // `--from-md1-set` reads the file as `mk encode` does.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("one.md1");
    std::fs::write(&file, format!("chunk-set-id: 0x12345\n{ONE}")).unwrap();
    let o = verify(&UNTIED_A, &["--from-md1-set", file.to_str().unwrap()]);
    assert_eq!((o.code, o.stdout.as_str()), (0, UNTIED_OK), "{}", o.stderr);
    assert!(o.says(COMPARED_KEY_ONLY), "{}", o.stderr);
    // The key is still compared.
    let untied_d = encode(D, &["--untied"]);
    let o = verify(&untied_d.strings(), &from_md1(ONE));
    assert_eq!(o.code, 1);
    assert!(o.stderr.contains("verify mismatch on cosigner"));
}

#[test]
fn verify_untied_stdout_line() {
    assert_eq!(verify(&UNTIED_A, &from_md1(ONE)).stdout, UNTIED_OK);
    assert_eq!(verify(&UNTIED_A, &["--untied"]).stdout, UNTIED_OK);
    assert_eq!(verify(&TIED_A, &from_md1(ONE)).stdout, TIED_OK);
    let mut both = from_md1(ONE);
    both.push("--untied");
    assert_eq!(verify(&UNTIED_A, &both).stdout, UNTIED_OK);
}

#[test]
fn verify_wrong_tie() {
    let tied_d = encode(D, &from_md1(TWO));
    assert!(tied_d.says("note: the card names wallet 4bb3aabd"));
    let o = verify(&tied_d.strings(), &from_md1(MIX));
    o.refused(
        1,
        &format!("verify mismatch on wallet_ties: expected {MIX_TIE}, got {TWO_TIE}"),
    );
}

#[test]
fn verify_tie_flags() {
    let mismatch = |o: Out| {
        assert_eq!((o.code, o.stdout.as_str()), (1, ""));
        assert!(
            o.stderr
                .starts_with("error: verify mismatch on wallet_ties: "),
            "{}",
            o.stderr
        );
    };
    mismatch(verify(&UNTIED_A, &["--tie", ONE_TIE]));
    mismatch(verify(&TIED_A, &["--untied"]));
    mismatch(verify(&TIED_A, &["--tie", ONE_TIE, "--tie", TWO_TIE]));
    let mut both = from_md1(ONE);
    both.push("--untied");
    mismatch(verify(&TIED_A, &both));
    verify(&TIED_A, &["--untied", "--tie", ONE_TIE]).refused(
        64,
        "--untied asks that the card names no wallet, and --tie that it names one; give one of them",
    );
    assert_eq!(verify(&TIED_A, &["--tie", ONE_TIE]).code, 0);

    let doc = verify_json(&UNTIED_A, &from_md1(ONE));
    let row = |result| serde_json::json!([{"wallet_tie": ONE_TIE, "result": result, "fingerprint_compared": true}]);
    assert_eq!(doc["membership"], row("key_only"));
    assert_eq!(doc["wallet_ties"], serde_json::json!([]));
    assert!(doc["chunk_set_id"].get("bundle_stamped").is_none());
    let doc = verify_json(&TIED_A, &from_md1(ONE));
    assert_eq!(doc["membership"], row("checked"));
    assert_eq!(doc["wallet_ties"], serde_json::json!([ONE_TIE]));

    // A further tie on the card is said, and is no mismatch.
    let two = encode(A, &["--tie", ONE_TIE, "--tie", TWO_TIE]);
    for extra in [from_md1(ONE), vec!["--tie", ONE_TIE]] {
        let o = verify(&two.strings(), &extra);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(o.says("note: the card also names 4bb3aabd"), "{}", o.stderr);
    }
    let o = verify(&two.strings(), &["--tie", ONE_TIE, "--tie", TWO_TIE]);
    assert!(o.code == 0 && !o.stderr.contains("also names"));
}

#[test]
fn verify_keyless_md1() {
    let text = |place| {
        format!(
            "the policy card holds no key for @{place}; one key card cannot be compared with it. Give all key cards to md descriptor"
        )
    };
    verify(&TIED_A, &["--from-md1", TEMPLATE]).refused(2, &text(0));
    verify(&TIED_A, &from_md1(PARTIAL)).refused(2, &text(2));
    verify(&UNTIED_A, &["--from-md1", TEMPLATE]).refused(2, &text(0));
}

#[test]
fn encode_tie_zero() {
    encode(A, &["--tie", "00000000"]).refused(2, "--tie 00000000 names no wallet; use --untied");
    encode(A, &["--tie", "7cb27e"])
        .refused(2, "--tie: expected 4 bytes (8 hex chars), got 3 bytes");
    let o = encode(A, &["--tie", "7cb27ebx"]);
    assert_eq!(o.code, 2);
    assert!(
        o.stderr
            .starts_with("error: --tie: invalid hex (not echoed); ")
    );
}

/// The flag that the tie replaced is refused, and the refusal says what took its
/// place. Its value is not echoed.
#[test]
fn policy_id_stub_says_what_took_its_place() {
    let gone = "--policy-id-stub is gone since mk 0.24.0. A card now names a wallet by its tie, \
                which is another value: do not give the old one to --tie. Give the policy card \
                that holds every key with --from-md1 or --from-md1-set";
    let encode_text = format!(
        "{gone}, or use --untied for a card that names no wallet. A program that prints \
         --policy-id-stub is older than this mk and may refuse the new card: update it first"
    );
    for extra in [
        &["--policy-id-stub", ONE_TIE][..],
        &["--policy-id-stub=7cb27ebf"],
        &["--policy-id-stub"],
        &["--policy-id-stub", ONE_TIE, "--policy-id-stub", TWO_TIE],
        &["--policy-id-stub", ONE_TIE, "--tie", ONE_TIE],
    ] {
        encode(A, extra).refused(64, &encode_text);
        verify(&TIED_A, extra).refused(64, gone);
    }
    for verb in ["encode", "verify"] {
        let help = mk(&[verb, "--help"]);
        assert!(help.code == 0 && !help.stdout.contains("policy-id-stub"));
    }
    assert!(!mk(&["gui-schema"]).stdout.contains("policy-id-stub"));
}

/// The strings of `policy` without the master fingerprints of its keys: the same
/// wallet, with the same tie.
fn without_fingerprints(policy: &str) -> String {
    let strings: Vec<&str> = policy.lines().collect();
    let mut d = md_codec::reassemble(&strings).unwrap();
    assert!(d.tlv.fingerprints.take().is_some());
    md_codec::split(&d).unwrap().join("\n") + "\n"
}

const MATCH_BUT: &str = "OK: mk1 string(s) decode cleanly (and any --xpub / --origin-* / --tie / --untied / --from-md1 inputs match, but no fingerprint was compared)\n";

#[test]
fn verify_says_when_no_fingerprint_was_compared() {
    let bare = without_fingerprints(ONE);
    let (bare, full) = (from_md1(&bare), from_md1(ONE));
    let fp = |o: &Out| o.stderr.contains("fingerprint");
    let compared = |card: &[&str], extra: &[&str]| {
        verify_json(card, extra)["membership"][0]["fingerprint_compared"].clone()
    };

    // The card has a wrong fingerprint and the policy card has none.
    let mut args = vec!["encode", "--xpub", A, "--origin-path", PATH];
    args.extend(["--origin-fingerprint", "deadbeef"]);
    args.extend(&bare);
    let wrong = mk(&args);
    let wrong = wrong.strings();
    let o = verify(&wrong, &bare);
    assert_eq!((o.code, o.stdout.as_str()), (0, MATCH_BUT), "{}", o.stderr);
    assert!(o.says("note: the card's fingerprint deadbeef was not compared: no policy card given here holds one for this key. Compare it with what the wallet shows."), "{}", o.stderr);
    assert_eq!(compared(&wrong, &bare), false);

    // One policy card of two has the fingerprint: it was compared.
    let two = [&bare[..], &full].concat();
    let o = verify(&TIED_A, &two);
    assert_eq!((o.code, o.stdout.as_str()), (0, TIED_OK), "{}", o.stderr);
    assert!(!fp(&o), "{}", o.stderr);
    let doc = verify_json(&TIED_A, &two);
    assert_eq!(doc["membership"][0]["fingerprint_compared"], false);
    assert_eq!(doc["membership"][1]["fingerprint_compared"], true);

    // Compared with --origin-fingerprint, or with the policy card.
    let typed = [&bare[..], &["--origin-fingerprint", "73c5da0a"]].concat();
    for extra in [&typed, &full] {
        let o = verify(&TIED_A, extra);
        assert_eq!((o.code, o.stdout.as_str()), (0, TIED_OK), "{}", o.stderr);
        assert!(!fp(&o), "{}", o.stderr);
    }

    // The card has none.
    let mut args = vec!["encode", "--xpub", A, "--origin-path", PATH];
    args.extend(["--privacy-preserving", "--tie", ONE_TIE]);
    let private = mk(&args);
    let private = private.strings();
    for (policy, note) in [
        (
            &full,
            "note: no fingerprint was compared: the card holds none. The policy card has 73c5da0a for this key.",
        ),
        (
            &bare,
            "note: no fingerprint was compared: neither the card nor a policy card given here holds one for this key.",
        ),
    ] {
        let o = verify(&private, policy);
        assert_eq!((o.code, o.stdout.as_str()), (0, MATCH_BUT), "{}", o.stderr);
        assert!(o.says(note), "{}", o.stderr);
        assert_eq!(compared(&private, policy), false);
    }

    // A card that names no wallet keeps its line on stdout and gets the note.
    let o = verify(&UNTIED_A, &bare);
    assert_eq!((o.code, o.stdout.as_str()), (0, UNTIED_OK), "{}", o.stderr);
    assert!(o.says(COMPARED_KEY_ONLY) && fp(&o), "{}", o.stderr);
    // Without a policy card nothing is said of it.
    assert!(!fp(&verify(&TIED_A, &["--tie", ONE_TIE])));
}

/// What `mk encode` took as given is said once, before the note on the wallet.
#[test]
fn encode_says_what_it_took_as_given() {
    let bare = without_fingerprints(ONE);
    let said = |o: &Out| -> Vec<String> {
        assert_eq!(o.code, 0, "{}", o.stderr);
        let lines = o
            .stderr
            .lines()
            .filter(|l| l.contains("as given") || l.contains("give them"));
        lines.map(str::to_string).collect()
    };
    let typed = "note: mk cannot tell whether the path m/48h/1h/0h/2h and the fingerprint 73c5da0a belong to this key, and took them as given. Compare both with what the wallet shows.";
    for extra in [
        &["--untied"][..],
        &["--tie", ONE_TIE],
        &["--untied", "--json"],
    ] {
        assert_eq!(said(&encode(A, extra)), [typed]);
    }
    let mut args = vec!["encode", "--xpub", A, "--origin-path", PATH];
    args.push("--privacy-preserving");
    let private = |extra: &[&str]| said(&mk(&[&args[..], extra].concat()));
    assert_eq!(
        private(&["--untied"]),
        [
            "note: mk cannot tell whether the path m/48h/1h/0h/2h belongs to this key, and took it as given. Compare it with what the wallet shows."
        ]
    );

    // A policy card compares the path, and the fingerprint when it has one.
    assert_eq!(said(&encode(A, &from_md1(ONE))), [""; 0]);
    assert_eq!(private(&from_md1(&bare)), [""; 0]);
    assert_eq!(
        said(&encode(A, &[from_md1(&bare), from_md1(ONE)].concat())),
        [""; 0]
    );
    assert_eq!(
        said(&encode(A, &from_md1(&bare))),
        [
            "note: the fingerprint 73c5da0a was taken as given: no policy card given here holds one for its key. Compare it with what the wallet shows."
        ]
    );

    // A key file: one line for all cards.
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("keys");
    let line = |fp: &str, key: &str| format!("[{fp}/48'/1'/0'/2']{key}\n");
    std::fs::write(&file, line("73c5da0a", A) + &line("b8688df1", B)).unwrap();
    let batch = |extra: &[&str]| {
        said(&mk(
            &[&["encode", "--keys", file.to_str().unwrap()], extra].concat()
        ))
    };
    assert_eq!(
        batch(&["--untied"]),
        [
            "note: mk cannot tell whether the paths and the fingerprints belong to these keys, and took them as the key records give them. Compare them with what the wallet shows for each key."
        ]
    );
    assert_eq!(
        batch(&from_md1(&bare)),
        [
            "note: the fingerprints 73c5da0a, b8688df1 were taken as given: no policy card given here holds one for their keys. Compare each with what the wallet shows for its key."
        ]
    );
    assert_eq!(batch(&from_md1(ONE)), [""; 0]);
}

/// A key at depth 0 or 1 proves its path and its fingerprint: nothing is said.
#[test]
fn encode_is_silent_for_a_key_that_proves_its_origin() {
    // BIP 32, test vector 1: the master key, and the key at m/0h.
    for (path, key) in [
        (
            "m",
            "xpub661MyMwAqRbcFtXgS5sYJABqqG9YLmC4Q1Rdap9gSE8NqtwybGhePY2gZ29ESFjqJoCu1Rupje8YtGqsefD265TMg7usUDFdp6W1EGMcet8",
        ),
        (
            "m/0h",
            "xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw",
        ),
    ] {
        let mut args = vec!["encode", "--xpub", key, "--origin-path", path];
        args.extend(["--origin-fingerprint", "3442193e", "--untied"]);
        let o = mk(&args);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert!(!o.stderr.contains("cannot tell"), "{}", o.stderr);
    }
}

#[test]
fn tie_no_first_address() {
    encode(A, &from_md1(HARDENED)).refused(
        2,
        "this wallet's first address cannot be worked out from public keys, so no card can name it; use --untied",
    );
    // An untied card is compared by key and path; a tied one is a mismatch.
    let o = verify(&UNTIED_A, &from_md1(HARDENED));
    assert_eq!((o.code, o.stdout.as_str()), (0, UNTIED_OK), "{}", o.stderr);
    assert!(o.says(COMPARED_KEY_ONLY), "{}", o.stderr);
    let doc = verify_json(&UNTIED_A, &from_md1(HARDENED));
    assert_eq!(
        doc["membership"],
        serde_json::json!([{"wallet_tie": null, "result": "key_only", "fingerprint_compared": true}])
    );
    let o = verify(&TIED_A, &from_md1(HARDENED));
    assert_eq!((o.code, o.stdout.as_str()), (1, ""));
    assert!(o.stderr.contains("verify mismatch on wallet_ties: "));
}

#[test]
fn no_checked_word_for_untied() {
    let runs = [
        encode(A, &["--untied"]),
        mk(&["decode", UNTIED_A[0], UNTIED_A[1]]),
        mk(&["inspect", UNTIED_A[0], UNTIED_A[1]]),
        verify(&UNTIED_A, &["--untied"]),
        verify(&UNTIED_A, &from_md1(ONE)),
    ];
    for o in runs {
        assert_eq!(o.code, 0, "{}", o.stderr);
        let text = format!("{}{}", o.stdout, o.stderr);
        assert!(text.contains("names no wallet"), "{text}");
        for word in [
            "checked",
            "confirmed",
            "matches",
            "verified",
            "belongs to this",
            "\u{2713}",
        ] {
            assert!(!text.contains(word), "{word}: {text}");
        }
    }
}

/// `policy` with a fingerprint for `@n` alone.
fn only_fingerprint_of(policy: &str, n: u8) -> String {
    let strings: Vec<&str> = policy.lines().collect();
    let mut d = md_codec::reassemble(&strings).unwrap();
    d.tlv
        .fingerprints
        .as_mut()
        .unwrap()
        .retain(|(i, _)| *i == n);
    assert_eq!(d.tlv.fingerprints.as_ref().unwrap().len(), 1);
    md_codec::split(&d).unwrap().join("\n") + "\n"
}

/// The fingerprint of another key of the policy is no comparison, and the note on
/// the wallet comes first.
#[test]
fn a_fingerprint_of_another_key_compares_nothing() {
    let other = only_fingerprint_of(ONE, 1);
    let other = from_md1(&other);
    let mut args = vec!["encode", "--xpub", A, "--origin-path", PATH];
    args.extend(["--origin-fingerprint", "deadbeef"]);
    let tied = mk(&[&args[..], &other].concat());
    assert!(tied.says("note: the fingerprint deadbeef was taken as given: no policy card given here holds one for its key. Compare it with what the wallet shows."), "{}", tied.stderr);
    let o = verify(&tied.strings(), &other);
    assert_eq!((o.code, o.stdout.as_str()), (0, MATCH_BUT), "{}", o.stderr);
    let note = "note: the card's fingerprint deadbeef was not compared: no policy card given here holds one for this key. Compare it with what the wallet shows.";
    assert_eq!(o.stderr, format!("{note}\n"));
    let untied = mk(&[&args[..], &["--untied"]].concat());
    let o = verify(&untied.strings(), &other);
    assert_eq!(o.stderr, format!("{COMPARED_KEY_ONLY}\n{note}\n"));
    // A typed value is no comparison with this policy.
    let typed = [&other[..], &["--origin-fingerprint", "deadbeef"]].concat();
    assert_eq!(verify(&tied.strings(), &typed).stdout, TIED_OK);
    let doc = verify_json(&tied.strings(), &typed);
    assert_eq!(doc["membership"][0]["fingerprint_compared"], false);
}

/// A key at depth 1 proves its fingerprint: `mk verify` says nothing of it. One at
/// depth 2 does not.
#[test]
fn verify_is_silent_for_a_key_that_proves_its_fingerprint() {
    // BIP 32, test vector 1: the keys at m/0h and at m/0h/1.
    for (path, key, noted) in [
        (
            "m/0h",
            "xpub68Gmy5EdvgibQVfPdqkBBCHxA5htiqg55crXYuXoQRKfDBFA1WEjWgP6LHhwBZeNK1VTsfTFUHCdrfp1bgwQ9xv5ski8PX9rL2dZXvgGDnw",
            false,
        ),
        (
            "m/0h/1",
            "xpub6ASuArnXKPbfEwhqN6e3mwBcDTgzisQN1wXN9BJcM47sSikHjJf3UFHKkNAWbWMiGj7Wf5uMash7SyYq527Hqck2AxYysAA7xmALppuCkwQ",
            true,
        ),
    ] {
        let strings: Vec<&str> = ONE.lines().collect();
        let mut d = md_codec::reassemble(&strings).unwrap();
        d.tlv.fingerprints = None;
        let xpub: bitcoin::bip32::Xpub = key.parse().unwrap();
        d.tlv.pubkeys.as_mut().unwrap()[0].1 = md_codec::AccountKey::from_xpub(&xpub);
        let md_codec::origin_path::PathDeclPaths::Shared(shared) = &mut d.path_decl.paths else {
            panic!("one path for all keys");
        };
        shared.components.truncate(path.matches('/').count());
        shared.components[0].value = 0;
        if noted {
            shared.components[1].hardened = false;
        }
        let policy = md_codec::split(&d).unwrap().join("\n");
        let policy = from_md1(&policy);
        let mut args = vec!["encode", "--xpub", key, "--origin-path", path];
        args.extend(["--origin-fingerprint", "3442193e"]);
        args.extend(&policy);
        let card = mk(&args);
        assert_eq!(
            card.stderr.contains("taken as given"),
            noted,
            "{}",
            card.stderr
        );
        let o = verify(&card.strings(), &policy);
        assert_eq!(o.code, 0, "{}", o.stderr);
        assert_eq!(o.stderr.contains("was not compared"), noted, "{}", o.stderr);
        assert_eq!(o.stdout, if noted { MATCH_BUT } else { TIED_OK });
    }
}
