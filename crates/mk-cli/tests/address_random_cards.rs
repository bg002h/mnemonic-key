//! `mk address` on random cards: with and without wallets on them, at every
//! standard path and at paths of their own, on both networks. Each run either
//! prints the addresses that Bitcoin Core gives for the key alone, or refuses
//! with a reason; a card that names a wallet of several keys never gives an
//! address. The keys come from a counter and hold nothing.
//!
//! `vectors/core-addresses.tsv` holds what Bitcoin Core v31.1 printed for the
//! first cards. To compare more cards with a running node, and to write that
//! file again:
//!
//! ```text
//! MK_CORE='bitcoin-cli -datadir=DIR' MK_CARDS=2000 cargo test --test address_random_cards
//! ```
//!
//! The node may be on any chain that knows the key's version bytes; it needs
//! no blocks. For the three chains `MK_CORE` is called with `-chain=main`,
//! `-chain=signet` and `-chain=regtest`.

use std::collections::BTreeMap;
use std::process::Command;
use std::str::FromStr;

use bitcoin::bip32::{ChainCode, ChildNumber, DerivationPath, Fingerprint, Xpub};
use bitcoin::hashes::{Hash, sha256};
use bitcoin::secp256k1::{PublicKey, Secp256k1, SecretKey};
use bitcoin::{Address, KnownHrp, NetworkKind, ScriptBuf};
use mk_codec::KeyCard;

const FROM_CORE: &str = include_str!("vectors/core-addresses.tsv");
const KINDS: [&str; 4] = ["p2pkh", "p2sh-p2wpkh", "p2wpkh", "p2tr"];

/// Pseudo-random numbers, the same in every run (xorshift64).
struct Rng(u64);
impl Rng {
    fn new(card: u64) -> Self {
        Rng(0x9e37_79b9_7f4a_7c15 ^ (card + 1).wrapping_mul(0xd134_2543_de82_ef95))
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
    fn pick<'a>(&mut self, of: &[&'a str]) -> &'a str {
        of[self.below(of.len())]
    }
    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        std::array::from_fn(|_| (self.next() >> 32) as u8)
    }
    fn key(&mut self, net: NetworkKind, path: &DerivationPath) -> Xpub {
        let secret = SecretKey::from_slice(&self.bytes::<32>()).unwrap();
        Xpub {
            network: net,
            depth: path.len() as u8,
            parent_fingerprint: Fingerprint::from(if path.is_empty() {
                [0; 4]
            } else {
                self.bytes()
            }),
            child_number: path
                .into_iter()
                .last()
                .copied()
                .unwrap_or(ChildNumber::Normal { index: 0 }),
            public_key: PublicKey::from_secret_key(&Secp256k1::new(), &secret),
            chain_code: ChainCode::from(self.bytes::<32>()),
        }
    }
}

fn child(key: &Xpub, chain: u32, index: u32) -> Xpub {
    let steps = [chain, index].map(|index| ChildNumber::Normal { index });
    key.derive_pub(&Secp256k1::new(), &steps).unwrap()
}

/// The wallet tie as SPEC §3.3 writes it, of a wallet with the paths `<0;1>/*`:
/// written here a second time, so that `mk` is not compared with itself.
fn tie(scripts: [ScriptBuf; 2], keys: &[&Xpub]) -> [u8; 4] {
    let mut bytes = b"mk1 wallet tie\x02".to_vec();
    for s in &scripts {
        bytes.push(s.len() as u8);
        bytes.extend(s.as_bytes());
    }
    let mut keys: Vec<Vec<u8>> = keys
        .iter()
        .map(|k| [&k.chain_code.to_bytes()[..], &k.public_key.serialize()].concat())
        .collect();
    keys.sort();
    bytes.push(keys.len() as u8);
    bytes.extend(keys.concat());
    sha256::Hash::hash(&bytes).to_byte_array()[..4]
        .try_into()
        .unwrap()
}

fn tie_alone(key: &Xpub, kind: &str) -> [u8; 4] {
    let secp = Secp256k1::new();
    let script = |chain| {
        let c = child(key, chain, 0);
        match kind {
            "p2pkh" => Address::p2pkh(c.to_pub(), NetworkKind::Main).script_pubkey(),
            "p2sh-p2wpkh" => Address::p2shwpkh(&c.to_pub(), NetworkKind::Main).script_pubkey(),
            "p2wpkh" => Address::p2wpkh(&c.to_pub(), KnownHrp::Mainnet).script_pubkey(),
            _ => Address::p2tr(&secp, c.to_x_only_pub(), None, KnownHrp::Mainnet).script_pubkey(),
        }
    };
    tie([script(0), script(1)], &[key])
}

/// The tie of `wsh(sortedmulti(2,A/<0;1>/*,B/<0;1>/*))`.
fn tie_of_two(a: &Xpub, b: &Xpub) -> [u8; 4] {
    let script = |chain| {
        let mut keys = [a, b].map(|k| child(k, chain, 1).public_key.serialize());
        keys.sort();
        let mut s = vec![0x52];
        for k in &keys {
            s.push(33);
            s.extend(k);
        }
        s.extend([0x52, 0xae]);
        ScriptBuf::from_bytes(s).to_p2wsh()
    };
    tie([script(0), script(1)], &[a, b])
}

struct Case {
    card: KeyCard,
    args: Vec<String>,
    /// What `mk` prints, or why it refuses.
    want: Result<Printed, (i32, &'static str)>,
}

struct Printed {
    kind: &'static str,
    chain: &'static str,
    chains: &'static [u32],
    from: u32,
    to: u32,
}

/// Card `n`, how `mk address` is called on it, and what the rules say of that.
fn case(n: u64) -> Case {
    let mut r = Rng::new(n);
    let net = if r.below(2) == 0 {
        NetworkKind::Main
    } else {
        NetworkKind::Test
    };
    let coin = if net == NetworkKind::Main { 0 } else { 1 };
    let account = r.below(3);
    let path = match r.below(8) {
        0..=3 => {
            let purpose = r.pick(&["44", "49", "84", "86"]);
            format!("m/{purpose}h/{coin}h/{account}h")
        }
        4 => match r.below(4) {
            0 => format!("m/48h/{coin}h/{account}h/{}h", 1 + r.below(2)),
            1 => format!("m/87h/{coin}h/{account}h"),
            2 => "m/45h".to_string(),
            _ => format!("m/45h/{account}/7"),
        },
        5 => format!("m/84h/{}h/{account}h", 1 - coin),
        6 => {
            let mut path = "m".to_string();
            for _ in 0..r.below(6) {
                let mark = if r.below(2) == 0 { "h" } else { "" };
                path += &format!("/{}{mark}", r.next() as u32 >> (1 + r.below(31)));
            }
            path
        }
        _ => [
            "m",
            "m/0h",
            "m/84h",
            "m/84h/0h/0h/0/5",
            "m/49h/2h/0h",
            "m/86/0/0",
        ][r.below(6)]
        .to_string(),
    };
    let path = DerivationPath::from_str(&path).unwrap();
    let mut key = r.key(net, &path);
    if path.is_empty() && r.below(3) == 0 {
        key.chain_code = ChainCode::from([0; 32]);
    }

    let steps: Vec<ChildNumber> = path.into_iter().copied().collect();
    let hardened = |i: usize| match steps.get(i) {
        Some(ChildNumber::Hardened { index }) => Some(*index),
        _ => None,
    };
    let inferred = match (hardened(0), steps.len()) {
        (Some(44), 3) => Some(KINDS[0]),
        (Some(49), 3) => Some(KINDS[1]),
        (Some(84), 3) => Some(KINDS[2]),
        (Some(86), 3) => Some(KINDS[3]),
        _ => None,
    };
    let given =
        (r.below(3) == 0 || (inferred.is_none() && r.below(4) != 0)).then(|| KINDS[r.below(4)]);
    let kind = given.or(inferred);

    // The wallets on the card: none, a made-up one, one of two keys, the one of
    // this key alone, or that one among others.
    let alone = tie_alone(&key, kind.unwrap_or("p2wpkh"));
    let other = r.key(net, &path);
    let ties = match r.below(6) {
        0 | 1 => vec![],
        2 => vec![r.bytes()],
        3 => vec![tie_of_two(&key, &other)],
        4 => vec![alone],
        _ => vec![r.bytes(), alone, tie_of_two(&key, &other)],
    };
    let fits = ties.is_empty() || ties.contains(&alone);

    let accept = r.below(2) == 0;
    let chain = ["receive", "change", "both"][r.below(3)];
    let (from, to) = if r.below(2) == 0 {
        (0, r.below(4) as u32)
    } else {
        let from = r.next() as u32 >> (1 + r.below(31));
        (
            from,
            from.saturating_add(r.below(3) as u32).min(0x7fff_ffff),
        )
    };
    let network = match (net, r.below(4)) {
        (_, 0) => None,
        (NetworkKind::Main, _) => Some("mainnet"),
        (_, i) => Some(["testnet", "signet", "regtest"][i - 1]),
    };

    let mut args = vec!["address".to_string(), "--chain".into(), chain.into()];
    if from == 0 {
        args.extend(["--count".into(), (to + 1).to_string()]);
    } else {
        args.extend(["--range".into(), format!("{from},{to}")]);
    }
    if let Some(kind) = given {
        args.extend(["--address-type".into(), kind.into()]);
    }
    if let Some(network) = network {
        args.extend(["--network".into(), network.into()]);
    }
    if accept {
        args.push("--accept-coin-type-mismatch".into());
    }

    let wrong_coin = [44, 48, 49, 84, 86, 87, 352, 270_028]
        .map(Some)
        .contains(&hardened(0))
        && hardened(1) == Some(1 - coin);
    let want = if key.depth == 0 && key.chain_code == ChainCode::from([0; 32]) {
        Err((2, "one fixed key"))
    } else if [45, 48, 87].map(Some).contains(&hardened(0)) {
        Err((2, "multisig cosigner"))
    } else if !fits && kind.is_some() {
        Err((2, "the card names wallet"))
    } else if wrong_coin && !accept && kind.is_some() {
        Err((8, "network mismatch (coin type)"))
    } else if let Some(kind) = kind {
        Ok(Printed {
            kind,
            chain: match network {
                Some("regtest") => "regtest",
                _ if net == NetworkKind::Main => "main",
                _ => "signet",
            },
            chains: match chain {
                "receive" => &[0],
                "change" => &[1],
                _ => &[0, 1],
            },
            from,
            to,
        })
    } else {
        Err((2, "--address-type required"))
    };
    let fingerprint = (r.below(4) != 0).then(|| match key.depth {
        0 => key.fingerprint(),
        1 => key.parent_fingerprint,
        _ => Fingerprint::from(r.bytes()),
    });
    let mut ties = ties;
    ties.sort();
    ties.dedup();
    Case {
        card: KeyCard::new(ties, fingerprint, path, key),
        args,
        want,
    }
}

fn mk(args: &[String]) -> (i32, String, String) {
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

/// The addresses of a text output.
fn addresses(out: &str) -> Vec<&str> {
    out.lines()
        .filter(|l| l.starts_with("  "))
        .map(|l| l.split_whitespace().last().unwrap())
        .collect()
}

/// One call of Bitcoin Core.
fn core(cli: &str, chain: &str, args: &[&str]) -> serde_json::Value {
    let mut words = cli.split_whitespace();
    let o = Command::new(words.next().unwrap())
        .args(words)
        .arg(format!("-chain={chain}"))
        .args(args)
        .output()
        .unwrap();
    assert!(
        o.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    serde_json::from_slice(&o.stdout).unwrap()
}

/// The addresses that Bitcoin Core gives for the key of `case` alone.
fn from_core(cli: &str, key: &Xpub, p: &Printed) -> Vec<String> {
    let mut all = Vec::new();
    for chain in p.chains {
        let key = format!("{key}/{chain}/*");
        let descriptor = match p.kind {
            "p2pkh" => format!("pkh({key})"),
            "p2sh-p2wpkh" => format!("sh(wpkh({key}))"),
            "p2wpkh" => format!("wpkh({key})"),
            _ => format!("tr({key})"),
        };
        let info = core(cli, p.chain, &["getdescriptorinfo", &descriptor]);
        let range = format!("[{},{}]", p.from, p.to);
        let list = core(
            cli,
            p.chain,
            &[
                "deriveaddresses",
                info["descriptor"].as_str().unwrap(),
                &range,
            ],
        );
        all.extend(
            list.as_array()
                .unwrap()
                .iter()
                .map(|a| a.as_str().unwrap().to_string()),
        );
    }
    all
}

#[test]
fn each_random_card_gives_cores_addresses_or_a_reason() {
    let cli = std::env::var("MK_CORE").ok();
    let mut kept: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for line in FROM_CORE.lines().filter(|l| !l.starts_with('#')) {
        let (n, address) = line.split_once('\t').unwrap();
        kept.entry(n.parse().unwrap())
            .or_default()
            .push(address.to_string());
    }
    let cards: u64 = match &cli {
        Some(_) => std::env::var("MK_CARDS").map_or(1200, |n| n.parse().unwrap()),
        None => 300,
    };
    let mut seen: BTreeMap<String, u32> = BTreeMap::new();
    let (mut compared, mut file) = (0, String::new());
    for n in 0..cards {
        let case = case(n);
        let mut args = case.args.clone();
        args.extend(mk_codec::encode(&case.card).unwrap());
        let (code, out, err) = mk(&args);
        match &case.want {
            Err((want, reason)) => {
                assert_eq!((code, out.as_str()), (*want, ""), "card {n}: {err}");
                assert!(err.contains(reason), "card {n}: {err}");
                *seen.entry(reason.to_string()).or_default() += 1;
            }
            Ok(p) => {
                assert_eq!(code, 0, "card {n}: {err}");
                let printed = addresses(&out);
                assert_eq!(
                    printed.len(),
                    p.chains.len() * (p.to - p.from + 1) as usize,
                    "card {n}"
                );
                let want = match &cli {
                    Some(cli) => Some(from_core(cli, &case.card.xpub, p)),
                    None => kept.get(&n).cloned(),
                };
                if let Some(want) = want {
                    assert_eq!(printed, want, "card {n}: {args:?}");
                    compared += 1;
                    if n < 300 {
                        for a in want {
                            file += &format!("{n}\t{a}\n");
                        }
                    }
                }
                let untied = case.card.wallet_ties.is_empty();
                assert_eq!(
                    err.contains("the card names no wallet"),
                    untied,
                    "card {n}: {err}"
                );
                *seen.entry(format!("printed {}", p.kind)).or_default() += 1;
            }
        }
    }
    println!("{cards} cards, {compared} with addresses of Bitcoin Core: {seen:#?}");
    assert_eq!(seen.len(), 9, "{seen:#?}");
    assert!(compared > 100, "{compared}");
    if cli.is_some() {
        let head =
            "# card number of address_random_cards.rs, address that Bitcoin Core v31 gives\n";
        let to = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/vectors/core-addresses.tsv"
        );
        std::fs::write(to, format!("{head}{file}")).unwrap();
    }
}

/// A card of a wallet of several keys gives no address, whatever is asked.
#[test]
fn a_card_of_a_wallet_of_two_keys_never_gives_an_address() {
    for n in 0..60 {
        let mut r = Rng::new(1_000_000 + n);
        let path =
            DerivationPath::from_str(r.pick(&["m/84h/1h/0h", "m/86h/1h/0h", "m/1/2"])).unwrap();
        let (a, b) = (
            r.key(NetworkKind::Test, &path),
            r.key(NetworkKind::Test, &path),
        );
        let card = KeyCard::new(vec![tie_of_two(&a, &b)], None, path, a);
        let strings = mk_codec::encode(&card).unwrap();
        for kind in KINDS {
            let mut args = ["address", "--address-type", kind]
                .map(String::from)
                .to_vec();
            args.push(["--accept-coin-type-mismatch", "--json"][r.below(2)].to_string());
            args.extend(strings.clone());
            let (code, out, err) = mk(&args);
            assert_eq!(code, 2, "{n} {kind}: {out}{err}");
            assert!(!out.contains("\"address\""), "{n} {kind}: {out}");
        }
    }
}

/// A card may name the wallet of its key alone and others beside it. The
/// addresses are of the first, and the person hears which one that is.
#[test]
fn a_card_of_several_wallets_says_whose_addresses_these_are() {
    let path = DerivationPath::from_str("m/84h/1h/0h").unwrap();
    let mut r = Rng::new(8);
    let (key, other) = (
        r.key(NetworkKind::Test, &path),
        r.key(NetworkKind::Test, &path),
    );
    let own = tie_alone(&key, "p2wpkh");
    let both = [own, tie_of_two(&key, &other)];
    for (named, note) in [(1, false), (2, true)] {
        let mut ties = both[..named].to_vec();
        ties.sort();
        let card = KeyCard::new(ties, None, path.clone(), key);
        let mut args = vec!["address".to_string()];
        args.extend(mk_codec::encode(&card).unwrap());
        for json in [false, true] {
            if json {
                args.push("--json".into());
            }
            let (code, out, err) = mk(&args);
            assert_eq!(code, 0, "{err}");
            assert!(out.contains("tb1q"), "{out}");
            let line = format!(
                "note: the card names 2 wallets: these are the addresses of {}, the p2wpkh \
                 wallet of this key alone. The others have other addresses; take those from \
                 their policy cards with md address.\n",
                hex::encode(own)
            );
            assert_eq!(err.contains(&line), note, "{err}");
        }
    }
}

/// M12: the note of a card that names no wallet says the kind and the network.
#[test]
fn an_untied_card_says_whose_addresses_these_are() {
    let mut r = Rng::new(7);
    for (net, path, network, kind) in [
        (NetworkKind::Test, "m/84h/1h/0h", Some("signet"), "p2wpkh"),
        (NetworkKind::Test, "m/86h/1h/0h", None, "p2tr"),
        (NetworkKind::Main, "m/49h/0h/0h", None, "p2sh-p2wpkh"),
    ] {
        let path = DerivationPath::from_str(path).unwrap();
        let key = r.key(net, &path);
        let mut args = vec!["address".to_string()];
        args.extend(
            network
                .iter()
                .flat_map(|n| ["--network".to_string(), n.to_string()]),
        );
        args.extend(mk_codec::encode(&KeyCard::new(vec![], None, path, key)).unwrap());
        let (code, _, err) = mk(&args);
        assert_eq!(code, 0, "{err}");
        let network = network.unwrap_or(if net == NetworkKind::Main {
            "mainnet"
        } else {
            "testnet"
        });
        let note = format!(
            "note: the card names no wallet: these are the addresses of its key alone ({kind}, \
             {network}). A wallet with more keys or other rules has other addresses; take those \
             from its policy card with md address. Before you use any of these, compare one with \
             the wallet's own list: if the path on the card is wrong, the wallet may not watch \
             them. An address that agrees does not prove the path.\n"
        );
        assert_eq!(err.matches(&note).count(), 1, "{err}");
    }
}

/// M11: a card at 45h is refused in the words of 48h and 87h.
#[test]
fn a_bip_45_card_is_refused_as_a_cosigner() {
    let mut r = Rng::new(8);
    for path in ["m/45h", "m/45h/0/0", "m/48h/1h/0h/2h", "m/87h/1h/0h"] {
        let at = DerivationPath::from_str(path).unwrap();
        let key = r.key(NetworkKind::Test, &at);
        let fp = (at.len() == 1).then_some(key.parent_fingerprint);
        let mut args = ["address", "--address-type", "p2wpkh"]
            .map(String::from)
            .to_vec();
        args.extend(mk_codec::encode(&KeyCard::new(vec![], fp, at.clone(), key)).unwrap());
        let (code, out, err) = mk(&args);
        assert_eq!((code, out.as_str()), (2, ""), "{path}: {err}");
        assert!(
            err.contains(&format!(
                "error: card origin {at} is a multisig cosigner xpub (BIP-45/BIP-48/BIP-87); \
                 single-key addresses would not match the wallet. "
            )),
            "{path}: {err}"
        );
    }
}
