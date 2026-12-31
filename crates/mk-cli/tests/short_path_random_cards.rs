//! `mk encode` with and without `--short-path` on random key cards: the card
//! read back has the same key, fingerprint, path and wallet, and says it is
//! short exactly when its path has a short form. Keys of published test
//! phrases, signet. The start of the random numbers is fixed and printed.
//!
//! Part one is wallets: one to three cosigners at one path, the card naming the
//! wallet by its policy card. `vectors/short-path-md-addresses.tsv` holds the
//! addresses that the released `md` (md-cli 0.28.0, which cannot read a short
//! card) gives for each wallet, from the cards made without the flag and from
//! the keys. To compare with such a program again, and to write that file:
//!
//! ```text
//! MK_MD=/path/to/md cargo test --test short_path_random_cards
//! ```
//!
//! Part two is key files of several paths, one card for each key: the strings
//! of a card without a short form are unchanged, and the notes name exactly
//! the keys that the flag did not change.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::process::Command;

use bitcoin::bip32::{ChildNumber, DerivationPath, Xpriv, Xpub};
use bitcoin::secp256k1::{PublicKey, Secp256k1};
use bitcoin::{Address, KnownHrp, Network, ScriptBuf};
use md_codec::tree::{Body, Node};
use md_codec::use_site_path::UseSitePath;
use md_codec::{
    AccountKey, Descriptor, OriginPath, PathComponent, PathDecl, PathDeclPaths, Tag, TlvSection,
};

const START: u64 = 0x5107_2026_1231_00f1;
const FROM_MD: &str = include_str!("vectors/short-path-md-addresses.tsv");
const WALLETS: u64 = 60;
const KEY_FILES: u64 = 60;
const WATCH_ONLY: &str = "note: stdout is watch-only \u{2014} public keys only, cannot spend\n";

const PHRASES: [&str; 3] = [
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo wrong",
    "legal winner thank year wave sausage worth useful legal winner thank yellow",
];

/// Pseudo-random numbers, the same in every run (xorshift64).
struct Rng(u64);
impl Rng {
    fn new(case: u64) -> Self {
        Rng(START ^ (case + 1).wrapping_mul(0xd134_2543_de82_ef95))
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        (self.next() >> 16) % n
    }
}

// ---------------------------------------------------------------------------
// Paths, and what the spec says of each (written here a second time, so that
// `mk` is not compared with itself).
// ---------------------------------------------------------------------------

/// The testnet rows with an account number: indicator, purpose, last step.
const ACCOUNT_ROWS: [(u8, u32, Option<u32>); 11] = [
    (0x31, 44, None),
    (0x32, 49, None),
    (0x33, 84, None),
    (0x34, 86, None),
    (0x35, 48, Some(2)),
    (0x36, 48, Some(1)),
    (0x37, 87, None),
    (0x38, 48, Some(3)),
    (0x39, 270028, None),
    (0x3a, 270028, Some(0)),
    (0x3b, 270028, Some(1)),
];

/// The testnet bytes that are a whole path: 3 defaults and 32 seats.
fn one_byte_rows() -> Vec<(u8, DerivationPath)> {
    let mut rows = vec![
        (0x18, hardened(&[48, 1, 0, 3])),
        (0x1a, hardened(&[270028, 1, 0, 0])),
        (0x1b, hardened(&[270028, 1, 0, 1])),
    ];
    for seat in 0..32 {
        rows.push((0x60 + seat as u8, hardened(&[270028, 1, seat])));
    }
    rows
}

fn hardened(steps: &[u32]) -> DerivationPath {
    let steps: Vec<ChildNumber> = steps
        .iter()
        .map(|&index| ChildNumber::from_hardened_idx(index).unwrap())
        .collect();
    DerivationPath::from(steps)
}

#[derive(Debug, PartialEq)]
enum Want {
    /// The path bytes of the short form.
    Short(Vec<u8>),
    /// One byte of the standard table already.
    OneByte,
    /// No short form.
    NoForm,
}

fn want(path: &DerivationPath) -> Want {
    let table = mk_codec::bytecode::STANDARD_PATHS;
    if table
        .iter()
        .any(|(_, p)| p.parse::<DerivationPath>().unwrap() == *path)
    {
        return Want::OneByte;
    }
    if let Some((byte, _)) = one_byte_rows().iter().find(|(_, p)| p == path) {
        return Want::Short(vec![*byte]);
    }
    let mut steps = Vec::new();
    for step in path {
        match step {
            ChildNumber::Hardened { index } => steps.push(*index),
            ChildNumber::Normal { .. } => return Want::NoForm,
        }
    }
    let (purpose, account, last) = match steps[..] {
        [purpose, 1, account] => (purpose, account, None),
        [purpose, 1, account, last] => (purpose, account, Some(last)),
        _ => return Want::NoForm,
    };
    let Some(row) = ACCOUNT_ROWS
        .iter()
        .find(|row| (row.1, row.2) == (purpose, last))
    else {
        return Want::NoForm;
    };
    let mut bytes = vec![row.0];
    let mut left = account;
    loop {
        let more = left >= 0x80;
        bytes.push((left & 0x7f) as u8 | if more { 0x80 } else { 0 });
        left >>= 7;
        if !more {
            return Want::Short(bytes);
        }
    }
}

/// An account number, often at an edge of its length on the card.
fn account(r: &mut Rng) -> u32 {
    const EDGES: [u32; 9] = [
        0,
        1,
        127,
        128,
        16_383,
        16_384,
        2_097_152,
        268_435_456,
        2_147_483_647,
    ];
    match r.below(3) {
        0 => EDGES[r.below(EDGES.len() as u64) as usize],
        1 => r.below(300) as u32,
        _ => (r.next() >> 33) as u32,
    }
}

/// Path number `n`: the first ones go through every testnet row of the short
/// form, the others are random.
fn path(n: u64, r: &mut Rng) -> DerivationPath {
    let fixed = one_byte_rows();
    let rows = (fixed.len() + ACCOUNT_ROWS.len()) as u64;
    let kind = if n % 2 == 0 { (n / 2) % rows } else { rows };
    if let Some((_, path)) = fixed.get(kind as usize) {
        return path.clone();
    }
    let with_account = |row: &(u8, u32, Option<u32>), account: u32| {
        let mut steps = vec![row.1, 1, account];
        steps.extend(row.2);
        hardened(&steps)
    };
    if let Some(row) = ACCOUNT_ROWS.get(kind as usize - fixed.len()) {
        // Not account 0: that may be one byte.
        return with_account(row, 1 + account(r) % 2_147_483_647);
    }
    let a = account(r);
    match r.below(10) {
        0 => fixed[r.below(fixed.len() as u64) as usize].1.clone(),
        1 | 2 => with_account(&ACCOUNT_ROWS[r.below(11) as usize], a),
        3 => {
            let table = mk_codec::bytecode::STANDARD_PATHS;
            let testnet: Vec<DerivationPath> = table
                .iter()
                .map(|(_, p)| p.parse::<DerivationPath>().unwrap())
                .filter(|p| p.into_iter().nth(1) == Some(&ChildNumber::Hardened { index: 1 }))
                .collect();
            testnet[r.below(testnet.len() as u64) as usize].clone()
        }
        4 => hardened(&[48, 1, a, 4]),
        5 => hardened(&[270028, 1, a, 2]),
        6 => hardened(&[84, 1, a, 0]),
        7 => format!("m/48h/1h/{}h/2h/{}", a % 1000, r.below(100))
            .parse()
            .unwrap(),
        8 => format!("m/45h/{}", r.below(1000)).parse().unwrap(),
        _ => hardened(&[1000 + r.below(9) as u32, a]),
    }
}

// ---------------------------------------------------------------------------
// Keys, cards and the programs.
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct Key {
    fingerprint: String,
    path: DerivationPath,
    xpub: Xpub,
}

fn key(who: usize, path: &DerivationPath) -> Key {
    let secp = Secp256k1::new();
    let seed = bip39::Mnemonic::parse(PHRASES[who]).unwrap().to_seed("");
    let master = Xpriv::new_master(Network::Signet, &seed).unwrap();
    Key {
        fingerprint: master.fingerprint(&secp).to_string(),
        path: path.clone(),
        xpub: Xpub::from_priv(&secp, &master.derive_priv(&secp, path).unwrap()),
    }
}

/// The exit code of a program, its stdout and its stderr.
fn run(program: &str, args: &[&str]) -> (i32, String, String) {
    let o = Command::new(program).args(args).output().unwrap();
    (
        o.status.code().unwrap(),
        String::from_utf8(o.stdout).unwrap(),
        String::from_utf8(o.stderr).unwrap(),
    )
}

fn mk(args: &[&str]) -> (i32, String, String) {
    run(env!("CARGO_BIN_EXE_mk"), args)
}

fn temp(lines: &[String]) -> tempfile::NamedTempFile {
    let mut file = tempfile::NamedTempFile::new().unwrap();
    for line in lines {
        writeln!(file, "{line}").unwrap();
    }
    file
}

/// One card as `mk encode --json` gives it, and as `mk decode` reads it.
struct Card {
    strings: Vec<String>,
    /// `short_path` of `mk encode --json`: absent without the flag.
    made_short: Option<bool>,
    read: serde_json::Value,
}

/// `mk encode --keys FILE <more>`: the cards, and the stderr.
fn encode(keys: &[Key], more: &[&str], what: &str) -> (Vec<Card>, String) {
    let records: Vec<String> = keys
        .iter()
        .map(|k| format!("[{}/{}]{}", k.fingerprint, k.path, k.xpub))
        .collect();
    let file = temp(&records);
    let base = ["encode", "--keys", file.path().to_str().unwrap()];
    let args = [&base[..], more].concat();
    let (code, out, err) = mk(&[&args[..], &["--json"]].concat());
    assert_eq!(code, 0, "{what}: {err}");
    let doc: serde_json::Value = serde_json::from_str(&out).unwrap();
    let cards: Vec<Card> = doc["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|card| {
            let strings: Vec<String> = card["mk1_strings"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s.as_str().unwrap().to_string())
                .collect();
            let mut decode = vec!["decode", "--json"];
            decode.extend(strings.iter().map(String::as_str));
            let (code, out, err) = mk(&decode);
            assert_eq!(code, 0, "{what}: {err}");
            Card {
                made_short: card.get("short_path").map(|v| v.as_bool().unwrap()),
                read: serde_json::from_str(&out).unwrap(),
                strings,
            }
        })
        .collect();
    assert_eq!(cards.len(), keys.len(), "{what}");
    // Without `--json`, the same strings on stdout.
    let (code, out, _) = mk(&args);
    let all: Vec<&str> = cards
        .iter()
        .flat_map(|c| c.strings.iter().map(String::as_str))
        .collect();
    assert_eq!(code, 0, "{what}");
    assert_eq!(out.lines().collect::<Vec<_>>(), all, "{what}");
    (cards, err)
}

/// The path bytes stand on the card directly after the fingerprint.
fn path_bytes(strings: &[String], fingerprint: &str, len: usize) -> Vec<u8> {
    let parts: Vec<&str> = strings.iter().map(String::as_str).collect();
    let card = mk_codec::decode(&parts).unwrap();
    assert_eq!(
        mk_codec::encode(&card).unwrap(),
        strings,
        "what is looked at below is what mk wrote"
    );
    let bytes = mk_codec::bytecode::encode_bytecode(&card).unwrap();
    let fingerprint = hex::decode(fingerprint).unwrap();
    let at = bytes.windows(4).position(|w| w == fingerprint).unwrap() + 4;
    bytes[at..at + len].to_vec()
}

/// The note on the short cards, for `short` cards of `n`.
fn short_note(short: usize, n: usize) -> Option<String> {
    const ONE: &str = "A program that does not know this form refuses the card (\"invalid path indicator byte\"). Read the card with each program you will use before you rely on it.";
    const MANY: &str = "A program that does not know this form refuses them (\"invalid path indicator byte\"). Read the cards with each program you will use before you rely on them.";
    Some(match short {
        0 => return None,
        1 if n == 1 => format!("note: the card has its path in the short form. {ONE}\n"),
        1 => format!("note: 1 of the {n} key cards has its path in the short form. {ONE}\n"),
        k if k == n => {
            format!("note: the {n} key cards have their paths in the short form. {MANY}\n")
        }
        k => format!("note: {k} of the {n} key cards have their paths in the short form. {MANY}\n"),
    })
}

/// Makes the cards of `keys` without and with the flag and compares them.
/// Gives both sets, and the indicator of each short card.
fn both(keys: &[Key], more: &[&str], what: &str) -> (Vec<Card>, Vec<Card>, Vec<u8>) {
    let (long, long_err) = encode(keys, more, what);
    let (short, short_err) = encode(keys, &[more, &["--short-path"]].concat(), what);
    let n = keys.len();
    let mut notes = String::new();
    let mut indicators = Vec::new();
    for (i, ((key, long), short)) in keys.iter().zip(&long).zip(&short).enumerate() {
        let what = format!("{what}, key {} at {}", i + 1, key.path);
        for field in ["xpub", "origin_fingerprint", "origin_path", "wallet_ties"] {
            assert_eq!(short.read[field], long.read[field], "{what}: {field}");
        }
        assert_eq!(long.read["xpub"], key.xpub.to_string(), "{what}");
        assert_eq!(long.read["origin_fingerprint"], key.fingerprint, "{what}");
        assert_eq!(long.read["origin_path"], key.path.to_string(), "{what}");

        let wanted = want(&key.path);
        let is_short = matches!(wanted, Want::Short(_));
        assert_eq!(long.made_short, None, "{what}");
        assert_eq!(long.read["short_path"], false, "{what}");
        assert_eq!(short.made_short, Some(is_short), "{what}");
        assert_eq!(short.read["short_path"], is_short, "{what}");

        let marked = format!("m/{}", key.path.to_string().replace('\'', "h"));
        let which = |why: &str| match n {
            1 => format!("note: --short-path changed nothing: the path {marked} {why}.\n"),
            _ => format!(
                "note: --short-path changed nothing for key {} of {n}: its path {marked} {why}.\n",
                i + 1
            ),
        };
        match wanted {
            Want::Short(bytes) => {
                assert_eq!(
                    path_bytes(&short.strings, &key.fingerprint, bytes.len()),
                    bytes,
                    "{what}"
                );
                let characters = |c: &Card| c.strings.iter().map(String::len).sum::<usize>();
                assert!(characters(short) < characters(long), "{what}");
                indicators.push(bytes[0]);
            }
            Want::OneByte => {
                assert_eq!(short.strings, long.strings, "{what}");
                notes += &which("is one byte on the card already");
            }
            Want::NoForm => {
                assert_eq!(short.strings, long.strings, "{what}");
                notes += &which("has no short form");
            }
        }
    }
    notes += &short_note(indicators.len(), n).unwrap_or_default();
    assert!(long_err.ends_with(WATCH_ONLY), "{what}: {long_err}");
    assert_eq!(
        short_err,
        long_err.replace(WATCH_ONLY, &format!("{notes}{WATCH_ONLY}")),
        "{what}"
    );
    (long, short, indicators)
}

// ---------------------------------------------------------------------------
// Wallets.
// ---------------------------------------------------------------------------

/// `wpkh(@0)` for one key, else `wsh(sortedmulti(k,...))`, as a template.
fn template(k: usize, n: usize) -> String {
    let keys: Vec<String> = (0..n).map(|i| format!("@{i}/<0;1>/*")).collect();
    match n {
        1 => format!("wpkh({})", keys[0]),
        _ => format!("wsh(sortedmulti({k},{}))", keys.join(",")),
    }
}

/// `--from-md1` with the policy card that holds every key.
fn policy_card(k: usize, keys: &[Key]) -> Vec<String> {
    let n = keys.len() as u8;
    let tree = match n {
        1 => Node {
            tag: Tag::Wpkh,
            body: Body::KeyArg { index: 0 },
        },
        _ => Node {
            tag: Tag::Wsh,
            body: Body::Children(vec![Node {
                tag: Tag::SortedMulti,
                body: Body::MultiKeys {
                    k: k as u8,
                    indices: (0..n).collect(),
                },
            }]),
        },
    };
    let mut tlv = TlvSection::new_empty();
    tlv.pubkeys = Some(
        (0..n)
            .zip(keys)
            .map(|(i, key)| (i, AccountKey::from_xpub(&key.xpub)))
            .collect(),
    );
    tlv.fingerprints = Some(
        (0..n)
            .zip(keys)
            .map(|(i, key)| {
                (
                    i,
                    hex::decode(&key.fingerprint).unwrap().try_into().unwrap(),
                )
            })
            .collect(),
    );
    let components = (&keys[0].path)
        .into_iter()
        .map(|step| match *step {
            ChildNumber::Normal { index } => PathComponent {
                hardened: false,
                value: index,
            },
            ChildNumber::Hardened { index } => PathComponent {
                hardened: true,
                value: index,
            },
        })
        .collect();
    let d = Descriptor {
        n,
        path_decl: PathDecl {
            n,
            paths: PathDeclPaths::Shared(OriginPath { components }),
        },
        use_site_path: UseSitePath::standard_multipath(),
        tree,
        tlv,
    };
    md_codec::split(&d)
        .unwrap()
        .into_iter()
        .flat_map(|s| ["--from-md1".to_string(), s])
        .collect()
}

/// The first two receive addresses of the wallet, from these keys.
fn addresses(k: usize, keys: &[Xpub]) -> Vec<String> {
    let secp = Secp256k1::new();
    (0..2)
        .map(|index| {
            let steps = [0, index].map(|index| ChildNumber::Normal { index });
            let mut at: Vec<PublicKey> = keys
                .iter()
                .map(|x| x.derive_pub(&secp, &steps).unwrap().public_key)
                .collect();
            if at.len() == 1 {
                let key = bitcoin::CompressedPublicKey(at[0]);
                return Address::p2wpkh(&key, KnownHrp::Testnets).to_string();
            }
            at.sort_by_key(PublicKey::serialize);
            let mut script = bitcoin::script::Builder::new().push_int(k as i64);
            for key in &at {
                script = script.push_key(&bitcoin::PublicKey::new(*key));
            }
            let script: ScriptBuf = script
                .push_int(at.len() as i64)
                .push_opcode(bitcoin::opcodes::all::OP_CHECKMULTISIG)
                .into_script();
            Address::p2wsh(&script, KnownHrp::Testnets).to_string()
        })
        .collect()
}

/// A path of a cosigner of a multisig wallet (BIP 45, 48, 87).
fn cosigner_path(path: &DerivationPath) -> bool {
    matches!(
        path.into_iter().next(),
        Some(&ChildNumber::Hardened {
            index: 45 | 48 | 87
        })
    )
}

/// What the released `md` prints from the keys; and from the cards made without
/// the flag with a template card of its own, which must agree. `md` takes no
/// card of a cosigner path for a wallet of one key, so there are only the keys.
fn from_md(md: &str, template: &str, keys: &[Key], long: &[Card], what: &str) -> Vec<String> {
    let slots: Vec<String> = keys
        .iter()
        .enumerate()
        .map(|(i, k)| format!("@{i}={}", k.xpub))
        .collect();
    let mut args = vec!["address", "--template", template];
    for slot in &slots {
        args.extend(["--key", slot]);
    }
    args.extend(["--network", "signet", "--count", "2"]);
    let (code, by_keys, err) = run(md, &args);
    assert_eq!(code, 0, "{what}: md address with the keys: {err}");

    let by_keys: Vec<String> = by_keys.lines().map(String::from).collect();

    if keys.len() == 1 && cosigner_path(&keys[0].path) {
        return by_keys;
    }
    let path = format!("m/{}", keys[0].path);
    let (code, out, err) = run(
        md,
        &["encode", template, "--path", &path, "--network", "signet"],
    );
    assert_eq!(code, 0, "{what}: md encode: {err}");
    let card: Vec<&str> = out.lines().filter(|l| l.starts_with("md1")).collect();

    let strings: Vec<String> = long.iter().flat_map(|c| c.strings.clone()).collect();
    let file = temp(&strings);
    let mut args = vec!["address"];
    args.extend(&card);
    args.extend(["--from-mk1-file", file.path().to_str().unwrap()]);
    args.extend(["--network", "signet", "--count", "2"]);
    let (code, by_cards, err) = run(md, &args);
    assert_eq!(code, 0, "{what}: md address with the cards: {err}");
    let by_cards: Vec<String> = by_cards.lines().map(String::from).collect();
    assert_eq!(by_cards, by_keys, "{what}");
    by_keys
}

/// Wallet cards without and with the flag are the same wallet, and the keys
/// read from the short cards give the released `md`'s addresses.
#[test]
fn short_path_random_wallets_give_mds_addresses() {
    println!("short_path_random_wallets: start {START:#018x}");
    let md = std::env::var("MK_MD").ok();
    let mut kept: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for line in FROM_MD.lines().filter(|l| !l.starts_with('#')) {
        let (n, address) = line.split_once('\t').unwrap();
        let n = n.parse().unwrap();
        kept.entry(n).or_default().push(address.to_string());
    }
    let (mut file, mut shorts) = (String::new(), 0);
    for w in 0..WALLETS {
        let mut r = Rng::new(w);
        let n = 1 + (w % 3) as usize;
        let k = 1 + r.below(n as u64) as usize;
        // `md` takes an account key, at three or four steps, and md1 holds no
        // index of 2^29 or more: the key files have the paths left out here.
        let fits = |step: &ChildNumber| {
            let (ChildNumber::Normal { index } | ChildNumber::Hardened { index }) = *step;
            index < 1 << 29
        };
        let path = loop {
            let next = path(w, &mut r);
            if matches!(next.len(), 3 | 4) && (&next).into_iter().all(fits) {
                break next;
            }
        };
        let keys: Vec<Key> = (0..n).map(|i| key(i, &path)).collect();
        let what = format!("start {START:#x}, wallet {w}, {k} of {n} at {path}");
        let policy = policy_card(k, &keys);
        let policy: Vec<&str> = policy.iter().map(String::as_str).collect();
        let (long, short, indicators) = both(&keys, &policy, &what);
        shorts += indicators.len();

        let template = template(k, n);
        let want = match &md {
            Some(md) => from_md(md, &template, &keys, &long, &what),
            None => kept.get(&w).cloned().unwrap_or_default(),
        };
        let read: Vec<Xpub> = short
            .iter()
            .map(|c| c.read["xpub"].as_str().unwrap().parse().unwrap())
            .collect();
        assert_eq!(addresses(k, &read), want, "{what}");
        for a in &want {
            file += &format!("{w}\t{a}\n");
        }

        // `mk address` says the same of both cards.
        let address = |card: &Card| {
            let mut args = vec!["address", "--address-type", "p2wpkh", "--count", "2"];
            args.extend(["--network", "signet"]);
            args.extend(card.strings.iter().map(String::as_str));
            mk(&args)
        };
        for (i, (long, short)) in long.iter().zip(&short).enumerate() {
            let (by_long, by_short) = (address(long), address(short));
            assert_eq!(by_short, by_long, "{what}, key {}", i + 1);
            if n == 1 && !cosigner_path(&path) {
                assert_eq!(by_short.0, 0, "{what}: {}", by_short.2);
                for a in &want {
                    assert!(by_short.1.contains(a.as_str()), "{what}: {}", by_short.1);
                }
            } else {
                assert_eq!((by_short.0, by_short.1.as_str()), (2, ""), "{what}");
            }
        }
    }
    assert!(shorts > 40, "only {shorts} short cards");
    if md.is_some() {
        let head =
            "# wallet number of short_path_random_cards.rs, address that md-cli 0.28.0 gives\n";
        let to = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/vectors/short-path-md-addresses.tsv"
        );
        std::fs::write(to, format!("{head}{file}")).unwrap();
    }
}

/// Key files of one to four keys at paths of their own: every testnet row of
/// the short form is met, and the notes name the right keys.
#[test]
fn short_path_random_key_files() {
    println!("short_path_random_key_files: start {START:#018x}");
    let mut met: BTreeSet<u8> = BTreeSet::new();
    let mut number = 0u64;
    for f in 0..KEY_FILES {
        let mut r = Rng::new(1_000_000 + f);
        let n = 1 + (f % 4) as usize;
        let mut keys: Vec<Key> = Vec::new();
        while keys.len() < n {
            let next = key(r.below(3) as usize, &path(number, &mut r));
            number += 1;
            if keys.iter().all(|k| k.xpub != next.xpub) {
                keys.push(next);
            }
        }
        let what = format!("start {START:#x}, key file {f}");
        let (_, _, indicators) = both(&keys, &["--untied"], &what);
        met.extend(indicators);
    }
    let all: BTreeSet<u8> = one_byte_rows()
        .iter()
        .map(|(byte, _)| *byte)
        .chain(ACCOUNT_ROWS.iter().map(|row| row.0))
        .collect();
    assert_eq!(all.len(), 46);
    assert_eq!(met, all, "after {number} paths");
}
