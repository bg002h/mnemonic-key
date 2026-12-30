//! `mk encode` and `mk verify` with random md1 cards that hold their keys: single
//! key, `wsh`, `sh(wsh)` and `tr`, 1 to 15 keys, paths of 1 to 5 steps. The parent
//! fingerprint on the md1 card is that of the key, not known (`00000000`) or another
//! one: the key is the same key each time, so the tie, the mk1 strings and what
//! `mk verify` says are the same. A key, a path or a fingerprint that the policy
//! does not hold is refused, by `mk verify` and by `mk encode --from-md1`.
//! The keys come from a counter and hold nothing.
//!
//! More wallets: `MK_WALLETS=2000 cargo test --test keyed_card_random_wallets`.

use std::process::Command;

use assert_cmd::cargo::CommandCargoExt;
use bitcoin::NetworkKind;
use bitcoin::bip32::{ChainCode, ChildNumber, Fingerprint, Xpub};
use bitcoin::secp256k1::{PublicKey, Secp256k1, SecretKey};
use md_codec::tree::{Body, InternalKey, Node};
use md_codec::use_site_path::UseSitePath;
use md_codec::{
    AccountKey, Descriptor, OriginPath, PathComponent, PathDecl, PathDeclPaths, Tag, TlvSection,
};

/// Pseudo-random numbers, the same in every run (xorshift64).
struct Rng(u64);
impl Rng {
    fn new(wallet: u64) -> Self {
        Rng(0x9e37_79b9_7f4a_7c15 ^ (wallet + 1).wrapping_mul(0xd134_2543_de82_ef95))
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        ((self.next() >> 16) % n as u64) as usize
    }
    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        std::array::from_fn(|_| (self.next() >> 32) as u8)
    }
}

/// An account key with its origin.
#[derive(Clone)]
struct Key {
    fingerprint: [u8; 4],
    path: Vec<ChildNumber>,
    xpub: Xpub,
}

impl Key {
    /// A path that no standard names, so that `mk` has no word on its marks.
    fn random(r: &mut Rng) -> Self {
        let mut path = vec![ChildNumber::Hardened {
            index: 1000 + r.below(9) as u32,
        }];
        for _ in 0..r.below(5) {
            let index = r.below(100) as u32;
            path.push(match r.below(2) {
                0 => ChildNumber::Normal { index },
                _ => ChildNumber::Hardened { index },
            });
        }
        let fingerprint = r.bytes();
        let secret = SecretKey::from_slice(&r.bytes::<32>()).unwrap();
        let xpub = Xpub {
            network: NetworkKind::Test,
            depth: 0,
            // Below the master key itself the parent is the master key.
            parent_fingerprint: Fingerprint::from(if path.len() == 1 {
                fingerprint
            } else {
                r.bytes()
            }),
            child_number: ChildNumber::Normal { index: 0 },
            public_key: PublicKey::from_secret_key(&Secp256k1::new(), &secret),
            chain_code: ChainCode::from(r.bytes::<32>()),
        };
        let key = Self {
            fingerprint,
            path: Vec::new(),
            xpub,
        };
        key.at(path)
    }

    /// The same key, said to stand at `path`.
    fn at(&self, path: Vec<ChildNumber>) -> Self {
        let mut key = self.clone();
        key.xpub.depth = path.len() as u8;
        key.xpub.child_number = *path.last().unwrap();
        key.path = path;
        key
    }

    fn origin(&self) -> OriginPath {
        let step = |c: &ChildNumber| match *c {
            ChildNumber::Normal { index } => (false, index),
            ChildNumber::Hardened { index } => (true, index),
        };
        OriginPath {
            components: (self.path.iter().map(step))
                .map(|(hardened, value)| PathComponent { hardened, value })
                .collect(),
        }
    }

    fn args(&self) -> Vec<String> {
        let path: Vec<String> = self.path.iter().map(ToString::to_string).collect();
        ["--xpub", &self.xpub.to_string(), "--origin-fingerprint"]
            .map(String::from)
            .into_iter()
            .chain([hex::encode(self.fingerprint), "--origin-path".into()])
            .chain([format!("m/{}", path.join("/"))])
            .collect()
    }
}

/// The policy of wallet `kind` over `n` keys, as its tree.
fn tree(r: &mut Rng, kind: usize, n: u8) -> Node {
    let node = |tag, body| Node { tag, body };
    let mut multi = |tag, from: u8| {
        let indices: Vec<u8> = (from..n).collect();
        let k = 1 + r.below(indices.len()) as u8;
        node(tag, Body::MultiKeys { k, indices })
    };
    let around = |tag, inner| node(tag, Body::Children(vec![inner]));
    let tap = |internal_key, leaf: Option<Node>| {
        let tree = leaf.map(Box::new);
        node(Tag::Tr, Body::Tr { internal_key, tree })
    };
    match kind {
        0 => node(Tag::Wpkh, Body::KeyArg { index: 0 }),
        1 => tap(InternalKey::Slot(0), None),
        2 => around(Tag::Wsh, multi(Tag::SortedMulti, 0)),
        3 => around(Tag::Sh, around(Tag::Wsh, multi(Tag::Multi, 0))),
        4 => tap(InternalKey::Slot(0), Some(multi(Tag::MultiA, 1))),
        _ => tap(InternalKey::NumsPoint, Some(multi(Tag::SortedMultiA, 0))),
    }
}

/// The md1 card of `keys`, its parent fingerprints given by `parent`, as flags.
fn card(
    tree: &Node,
    keys: &[Key],
    stated: &[bool],
    mut parent: impl FnMut(&Key) -> [u8; 4],
) -> (Vec<String>, [u8; 4]) {
    let slots = || (0u8..).zip(keys);
    let mut tlv = TlvSection::new_empty();
    let entry = |(i, k): (u8, &Key)| {
        let mut entry = AccountKey::from_xpub(&k.xpub);
        entry.parent_fingerprint = parent(k);
        (i, entry)
    };
    tlv.pubkeys = Some(slots().map(entry).collect());
    let fingerprints: Vec<_> = slots()
        .filter(|(i, _)| stated[usize::from(*i)])
        .map(|(i, k)| (i, k.fingerprint))
        .collect();
    tlv.fingerprints = (!fingerprints.is_empty()).then_some(fingerprints);
    let d = Descriptor {
        n: keys.len() as u8,
        path_decl: PathDecl {
            n: keys.len() as u8,
            paths: match keys {
                [one] => PathDeclPaths::Shared(one.origin()),
                _ => PathDeclPaths::Divergent(keys.iter().map(Key::origin).collect()),
            },
        },
        use_site_path: UseSitePath::standard_multipath(),
        tree: tree.clone(),
        tlv,
    };
    let strings = md_codec::split(&d).unwrap();
    let flags = strings
        .into_iter()
        .flat_map(|s| ["--from-md1".to_string(), s])
        .collect();
    (flags, md_codec::compute_wallet_tie(&d).unwrap())
}

/// The exit code of `mk`, its stdout and its stderr.
fn mk(verb: &str, args: &[&[String]]) -> (Option<i32>, String, String) {
    let mut c = Command::cargo_bin("mk").expect("mk binary");
    let out = c.arg(verb).args(args.concat()).output().expect("mk runs");
    let text = |b| String::from_utf8(b).unwrap();
    (out.status.code(), text(out.stdout), text(out.stderr))
}

fn lines(mk1: &str) -> Vec<String> {
    mk1.lines().map(String::from).collect()
}

#[test]
fn random_keyed_cards_name_their_keys_whatever_parent_they_state() {
    let wallets = std::env::var("MK_WALLETS").map_or(24, |n| n.parse().unwrap());
    for w in 0..wallets {
        let mut r = Rng::new(w);
        let kind = w as usize % 6;
        let n = match kind {
            0 | 1 => 1,
            4 => 2 + r.below(14),
            _ => 1 + r.below(15),
        };
        let keys: Vec<Key> = (0..n).map(|_| Key::random(&mut r)).collect();
        let stated: Vec<bool> = keys.iter().map(|_| r.below(4) != 0).collect();
        let tree = tree(&mut r, kind, n as u8);
        let own = |k: &Key| k.xpub.parent_fingerprint.to_bytes();
        let (known, tie) = card(&tree, &keys, &stated, own);
        let (unknown, tie_unknown) = card(&tree, &keys, &stated, |_| [0; 4]);
        let (another, tie_another) = card(&tree, &keys, &stated, |_| r.bytes());
        assert_eq!((tie_unknown, tie_another), (tie, tie), "wallet {w}");
        let by_tie = ["--tie".to_string(), hex::encode(tie)];

        let i = r.below(n);
        let key = &keys[i];
        let named = mk("encode", &[&key.args(), &by_tie]);
        assert_eq!(named.0, Some(0), "wallet {w}: {}", named.2);
        let json = ["--json".to_string()];
        for policy in [&known, &unknown, &another] {
            let made = mk("encode", &[&key.args(), policy]);
            assert_eq!((made.0, &made.1), (Some(0), &named.1), "{w}: {}", made.2);
            let v = mk("verify", &[&lines(&named.1), policy, &json]);
            assert_eq!(v.0, Some(0), "wallet {w}: {}", v.2);
            let v: serde_json::Value = serde_json::from_str(&v.1).unwrap();
            assert_eq!(v["ok"], true, "wallet {w}");
            let member = &v["membership"][0];
            assert_eq!(member["wallet_tie"], hex::encode(tie), "wallet {w}");
            assert_eq!(member["fingerprint_compared"], stated[i], "wallet {w}");
        }

        // One thing wrong: another key, chain code or path, another fingerprint
        // where the policy states one.
        let mut other_key = key.clone();
        other_key.xpub.public_key = Key::random(&mut r).xpub.public_key;
        let mut other_chain_code = key.clone();
        other_chain_code.xpub.chain_code = ChainCode::from(r.bytes::<32>());
        let at = r.below(key.path.len());
        let mut path = key.path.clone();
        path[at] = match path[at] {
            ChildNumber::Normal { index } => ChildNumber::Normal { index: index + 1 },
            ChildNumber::Hardened { index } => ChildNumber::Hardened { index: index + 1 },
        };
        let mut wrong = vec![other_key, other_chain_code, key.at(path)];
        if stated[i] && key.path.len() > 1 {
            let mut other = key.clone();
            other.fingerprint[0] ^= 1;
            wrong.push(other);
        }
        for (what, key) in wrong.iter().enumerate() {
            let made = mk("encode", &[&key.args(), &by_tie]);
            assert_eq!(made.0, Some(0), "wallet {w}, {what}: {}", made.2);
            for policy in [&known, &unknown, &another] {
                let v = mk("verify", &[&lines(&made.1), policy, &json]);
                assert_eq!(v.0, Some(1), "wallet {w}, {what}: {}", v.1);
                assert!(!v.1.contains(r#""ok":true"#), "wallet {w}, {what}: {}", v.1);
                let made = mk("encode", &[&key.args(), policy]);
                assert_eq!((made.0, &*made.1), (Some(1), ""), "wallet {w}, {what}");
            }
        }
    }
}
