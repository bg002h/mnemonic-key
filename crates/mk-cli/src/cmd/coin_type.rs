//! The network rule: an origin path's coin type against its key's network
//! (mnemonic-engrave's SPEC_network_rule_rest_v0_1, §1, §2, §3.1 and Amendment 3).
//!
//! A path's **coin type** is its second step, when that is `0h` or `1h` and the
//! first step is one of [`PURPOSES`]; any other path has none and never raises
//! this check. The key's class is its version: xpub = mainnet, tpub = test
//! network. A disagreement is the *soft* mismatch: refused (8) unless
//! `--accept-coin-type-mismatch`, which adds one warning per key and changes
//! nothing else. A verb that reads a card without making addresses only warns.

use bitcoin::NetworkKind;
use bitcoin::bip32::{ChildNumber, DerivationPath, Fingerprint, Xpub};

use crate::cmd::fmt_fingerprint;
use crate::cmd::path_mark::h_path;
use crate::error::{CliError, Result};

/// The purposes whose second step is a SLIP-44 coin type.
const PURPOSES: [u32; 8] = [44, 48, 49, 84, 86, 87, 352, 270028];

/// The key being checked, as the message names it.
#[derive(Clone, Copy)]
pub(crate) enum Who {
    /// `mk encode`: key `n` of `of`, counted from 1 in input order. Not `@<i>`:
    /// that is a place in a wallet's policy, and a key file has its own order.
    Key { n: usize, of: usize },
    /// `mk address`: `the mk1 card`.
    Card,
}

impl Who {
    /// `the key`, or in a batch `key 2 of 3`.
    pub(crate) fn name(self) -> String {
        match self {
            Who::Key { of: 1, .. } => "the key".to_string(),
            Who::Key { n, of } => format!("key {n} of {of}"),
            Who::Card => "the mk1 card".to_string(),
        }
    }

    /// The same, with the fingerprint beside the number of a key in a batch.
    fn found_by(self, fp: Option<Fingerprint>) -> String {
        match (self, fp) {
            (Who::Key { of: 2.., .. }, Some(fp)) => {
                format!("{} (fingerprint {})", self.name(), fmt_fingerprint(&fp))
            }
            _ => self.name(),
        }
    }
}

/// The number of the second step, whichever it is, when the path has a coin type
/// there by the rule of its purpose.
fn coin_step(path: &DerivationPath) -> Option<u32> {
    let mut steps = path.into_iter();
    match (steps.next()?, steps.next()?) {
        (ChildNumber::Hardened { index: purpose }, ChildNumber::Hardened { index: coin })
            if PURPOSES.contains(purpose) =>
        {
            Some(*coin)
        }
        _ => None,
    }
}

/// The path's coin type, `0` or `1`, if it has one.
fn coin_type(path: &DerivationPath) -> Option<u32> {
    coin_step(path).filter(|coin| *coin <= 1)
}

fn class(coin: u32) -> &'static str {
    if coin == 0 { "mainnet" } else { "test-network" }
}

/// The network of a coin type: the output's when none is named (the key's),
/// and the path's.
fn output_net(coin: u32) -> &'static str {
    if coin == 0 {
        "mainnet"
    } else {
        "a test network"
    }
}

fn mismatch(path: &DerivationPath, xpub: &Xpub) -> Option<(u32, u32, &'static str)> {
    let c = coin_type(path)?;
    let (c2, pfx) = match xpub.network {
        NetworkKind::Main => (0, "xpub"),
        NetworkKind::Test => (1, "tpub"),
    };
    if c == c2 {
        return None;
    }
    Some((c, c2, pfx))
}

/// What a verb says of a card that it reads and does not turn into addresses:
/// a coin type that is not the key's, and all of [`warn_origin`].
pub(crate) fn warn_card(card: &mk_codec::KeyCard) {
    if let Some((coin, key, prefix)) = mismatch(&card.origin_path, &card.xpub) {
        eprintln!(
            "warning: network mismatch (coin type): the mk1 card's path {} is a {} path (coin type {coin}h), but the mk1 card is a {} key ({prefix}). mk encode refuses this key with this path.",
            h_path(&card.origin_path),
            class(coin),
            class(key)
        );
    }
    warn_origin(
        Who::Card,
        card.origin_fingerprint,
        &card.origin_path,
        &card.xpub,
    );
}

/// What is odd of an origin and never refused: the fingerprint 00000000 at depth
/// 2 and more (at depth 0 it marks a fixed key, at depth 1 it is the parent's),
/// and a coin type of neither network.
pub(crate) fn warn_origin(who: Who, fp: Option<Fingerprint>, path: &DerivationPath, xpub: &Xpub) {
    if fp.is_some_and(|f| f.to_bytes() == [0; 4]) && xpub.depth >= 2 {
        eprintln!(
            "warning: {} has the origin fingerprint 00000000, which stands for \"not known\". A \
             signer finds its key by the master fingerprint and will not find this one. If the \
             wallet shows the fingerprint, make the card with that one.",
            who.name()
        );
    }
    if let Some(coin) = coin_step(path).filter(|coin| *coin > 1) {
        eprintln!(
            "warning: the path {} of {} has coin type {coin}h, which is neither mainnet's (0h) nor \
             that of the test networks (1h). Check it against the path the wallet shows.",
            h_path(path),
            who.name()
        );
    }
}

/// S-KEY (without the `error: ` prefix) and S-OK for one mismatched key.
/// `network` is the name given with `--network`, if the verb took one.
fn texts(
    who: Who,
    fp: Option<Fingerprint>,
    path: &DerivationPath,
    xpub: &Xpub,
    network: Option<&str>,
) -> Option<(String, String)> {
    let (c, c2, pfx) = mismatch(path, xpub)?;
    // Amendment 5, D4: 00000000 counts as not known.
    let fp = fp.filter(|f| f.to_bytes() != [0; 4]);
    let (of, path) = (who.found_by(fp), h_path(path));
    let (path_class, key_class) = (class(c), class(c2));
    let net = network.unwrap_or_else(|| output_net(c2));
    // Amendment 3, C1: the key is typed (`mk encode`) or comes from one mk1
    // card (`mk address`).
    let (its, again, with_it) = match who {
        Who::Key { .. } => (
            "the key",
            "rerun with the key and the path it shows",
            "rerun with that key and its path",
        ),
        Who::Card => (
            "its key",
            "make the mk1 card again with the key and the path it shows",
            "make the mk1 card again from that key and its path",
        ),
    };
    let look_up = fp.map_or_else(
        || "this key".to_string(),
        |f| format!("the key with fingerprint {}", fmt_fingerprint(&f)),
    );
    let path_net = output_net(c);
    let pfx2 = if c == 0 { "an xpub" } else { "a tpub" };
    let refusal = format!(
        "network mismatch (coin type): the path {path} of {of} is a {path_class} path (coin type \
         {c}h), but {its} is a {key_class} key ({pfx}). Nothing was written. If the key belongs to \
         a wallet that exists, look up the path of {look_up} in the wallet's own software. If it \
         shows another path, {again}. If it shows {path} and the wallet is on {net}, change \
         neither key nor path (another path is another wallet): add --accept-coin-type-mismatch; \
         the output is then for {net} and a warning is printed every time. If it shows {path} and \
         the wallet is on {path_net}, export the key again at {path} with its signer set to \
         {path_net} ({pfx2}), and {with_it}. For a new wallet, export the key from its signer, on \
         {net} at a path with coin type {c2}h or on {path_net} at one with coin type {c}h, and \
         {with_it}."
    );
    let looks_at = class(c2);
    let accepted = format!(
        "warning: network mismatch (coin type) accepted with --accept-coin-type-mismatch: the path \
         {path} of {of} is a {path_class} path; the output is for {net}. A signer or recovery tool \
         that looks only at {looks_at} paths will not find coins sent here."
    );
    Some((refusal, accepted))
}

/// Check every key against its origin path, in the order given. Call it after
/// the verb's other checks and before its first output.
///
/// Refused: one `error:` line per mismatched key; with `json`, the lines are
/// the envelope's message. Accepted: one warning per mismatched key on stderr.
/// What [`warn_origin`] has to say of a key comes after, when none is refused.
pub(crate) fn check<'a>(
    keys: impl IntoIterator<Item = (Who, Option<Fingerprint>, &'a DerivationPath, &'a Xpub)>,
    network: Option<&str>,
    accept: bool,
    json: bool,
) -> Result<()> {
    let keys: Vec<_> = keys.into_iter().collect();
    let mut found: Vec<(String, String)> = keys
        .iter()
        .filter_map(|(who, fp, path, xpub)| texts(*who, *fp, path, xpub, network))
        .collect();
    if accept {
        for (_, accepted) in found.drain(..) {
            eprintln!("{accepted}");
        }
    }
    let mut lines: Vec<String> = found.into_iter().map(|(refusal, _)| refusal).collect();
    if json && !lines.is_empty() {
        return Err(CliError::Refused(lines.join("\n")));
    }
    // The last line is the error `main` prints; the others go out before it.
    let Some(last) = lines.pop() else {
        for (who, fp, path, xpub) in keys {
            warn_origin(who, fp, path, xpub);
        }
        return Ok(());
    };
    for line in lines {
        eprintln!("error: {line}");
    }
    Err(CliError::Refused(last))
}

#[cfg(test)]
mod tests {
    use super::coin_type;
    use bitcoin::bip32::DerivationPath;
    use std::str::FromStr;

    fn of(path: &str) -> Option<u32> {
        coin_type(&DerivationPath::from_str(path).unwrap())
    }

    /// SPEC §1, "Coin type".
    #[test]
    fn netrule_coin_type_of_a_path() {
        for purpose in [44, 48, 49, 84, 86, 87, 352, 270028] {
            assert_eq!(of(&format!("m/{purpose}'/0'/0'")), Some(0), "{purpose}");
            assert_eq!(of(&format!("m/{purpose}'/1'/0'")), Some(1), "{purpose}");
        }
        for none in [
            "m",
            "m/84'",
            "m/45'/1'/0'",
            "m/84/1'/0'",
            "m/84'/1/0'",
            "m/84'/2'/0'",
            "m/0'/1'",
        ] {
            assert_eq!(of(none), None, "{none}");
        }
    }
}
