//! The network rule: an origin path's coin type against its key's network
//! (mnemonic-engrave's SPEC_network_rule_rest_v0_1, §1, §2, §3.1 and Amendment 3).
//!
//! A path's **coin type** is its second step, when that is `0h` or `1h` and the
//! first step is one of [`PURPOSES`]; any other path has none and never raises
//! this check. The key's class is its version: xpub = mainnet, tpub = test
//! network. A disagreement is the *soft* mismatch: refused (8) unless
//! `--accept-coin-type-mismatch`, which adds one warning per key and changes
//! nothing else. Derive only warns, as it reports child keys.

use bitcoin::NetworkKind;
use bitcoin::bip32::{ChildNumber, DerivationPath, Fingerprint, Xpub};

use crate::cmd::fmt_fingerprint;
use crate::error::{CliError, Result};

/// The purposes whose second step is a SLIP-44 coin type.
const PURPOSES: [u32; 8] = [44, 48, 49, 84, 86, 87, 352, 270028];

/// The key being checked, as the message names it.
#[derive(Clone, Copy)]
pub(crate) enum Who {
    /// `mk encode`: `key @<i>`, in input order.
    Key(usize),
    /// `mk address`: `the mk1 card`.
    Card,
}

impl Who {
    fn name(self) -> String {
        match self {
            Who::Key(i) => format!("key @{i}"),
            Who::Card => "the mk1 card".to_string(),
        }
    }
}

/// The path's coin type, `0` or `1`, if it has one.
fn coin_type(path: &DerivationPath) -> Option<u32> {
    let mut steps = path.into_iter();
    match (steps.next()?, steps.next()?) {
        (ChildNumber::Hardened { index: purpose }, ChildNumber::Hardened { index: coin })
            if PURPOSES.contains(purpose) && *coin <= 1 =>
        {
            Some(*coin)
        }
        _ => None,
    }
}

/// `m/84h/1h/0h`.
fn h_path(path: &DerivationPath) -> String {
    let mut out = String::from("m");
    for step in path {
        match step {
            ChildNumber::Normal { index } => out.push_str(&format!("/{index}")),
            ChildNumber::Hardened { index } => out.push_str(&format!("/{index}h")),
        }
    }
    out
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

/// Derivation is descriptive. Preserve the output and warn about the parent.
pub(crate) fn warn_derive(path: &DerivationPath, xpub: &Xpub) {
    if let Some((coin, key, prefix)) = mismatch(path, xpub) {
        eprintln!(
            "warning: network mismatch (coin type): the mk1 card's path {} is a {} path (coin type {coin}h), but the mk1 card is a {} key ({prefix}). mk encode refuses this key with this path.",
            h_path(path),
            class(coin),
            class(key)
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
    let (who_name, path) = (who.name(), h_path(path));
    let (path_class, key_class) = (class(c), class(c2));
    let net = network.unwrap_or_else(|| output_net(c2));
    // Amendment 3, C1: the key is typed (`mk encode`) or comes from one mk1
    // card (`mk address`).
    let (again, remake_same, remake_new) = match who {
        Who::Key(_) => (
            "rerun with the key and the path it shows, without the flag",
            ", and rerun with that key",
            "rerun with that key and that path",
        ),
        Who::Card => (
            "make the mk1 card again with the key and the path it shows",
            ", and make the mk1 card again from that key",
            "make the mk1 card again from that key, with that path",
        ),
    };
    // The fingerprint, not `@<i>`, finds the key: a wallet numbers by slot.
    // Amendment 5, D4: 00000000 counts as not known.
    let key = fp.filter(|f| f.to_bytes() != [0; 4]).map_or_else(
        || "this key".to_string(),
        |f| format!("the key with fingerprint {}", fmt_fingerprint(&f)),
    );
    let path_net = output_net(c);
    let pfx2 = if c == 0 { "an xpub" } else { "a tpub" };
    let refusal = format!(
        "network mismatch (coin type): {who_name}'s path {path} is a {path_class} path (coin \
         type {c}h), but {who_name} is a {key_class} key ({pfx}). Nothing was written. If this \
         wallet already exists, first look up the path of {key} in the wallet's own software. \
         If it shows another path, {again}. If it shows {path} and the wallet is on {net}, change \
         neither key nor path (another path is another wallet): add \
         --accept-coin-type-mismatch; the output is then for {net} and this warning is printed \
         every time. If the wallet, old or new, is for {path_net}, export the key again at \
         {path} with its signer set to {path_net} ({pfx2}){remake_same}. For a new wallet on \
         {net}, export the key again from its signer at the {key_class} path (coin type {c2}h), \
         and {remake_new}."
    );
    let looks_at = class(c2);
    let accepted = format!(
        "warning: network mismatch (coin type) accepted with --accept-coin-type-mismatch: \
         {who_name}'s path {path} is a {path_class} path; the output is for {net}. A signer or \
         recovery tool that looks only at {looks_at} paths will not find coins sent here."
    );
    Some((refusal, accepted))
}

/// Check every key against its origin path, in the order given. Call it after
/// the verb's other checks and before its first output.
///
/// Refused: one `error:` line per mismatched key; with `json`, the lines are
/// the envelope's message. Accepted: one warning per mismatched key on stderr.
pub(crate) fn check<'a>(
    keys: impl IntoIterator<Item = (Who, Option<Fingerprint>, &'a DerivationPath, &'a Xpub)>,
    network: Option<&str>,
    accept: bool,
    json: bool,
) -> Result<()> {
    let found: Vec<(String, String)> = keys
        .into_iter()
        .filter_map(|(who, fp, path, xpub)| texts(who, fp, path, xpub, network))
        .collect();
    if accept {
        for (_, accepted) in &found {
            eprintln!("{accepted}");
        }
        return Ok(());
    }
    let mut lines: Vec<String> = found.into_iter().map(|(refusal, _)| refusal).collect();
    if json {
        if lines.is_empty() {
            return Ok(());
        }
        return Err(CliError::Refused(lines.join("\n")));
    }
    // The last line is the error `main` prints; the others go out before it.
    let Some(last) = lines.pop() else {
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
