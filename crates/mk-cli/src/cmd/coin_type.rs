//! The network rule: an origin path's coin type against its key's network
//! (mnemonic-engrave's SPEC_network_rule_rest_v0_1, §1, §2, §3.1).
//!
//! A path's **coin type** is its second step, when that is `0h` or `1h` and the
//! first step is one of [`PURPOSES`]; any other path has none and never raises
//! this check. The key's class is its version: xpub = mainnet, tpub = test
//! network. A disagreement is the *soft* mismatch: refused (8) unless
//! `--accept-coin-type-mismatch`, which adds one warning per key and changes
//! nothing else.

use bitcoin::NetworkKind;
use bitcoin::bip32::{ChildNumber, DerivationPath, Xpub};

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

/// The network the output is for when none is named: the key's.
fn output_net(key_coin: u32) -> &'static str {
    if key_coin == 0 {
        "mainnet"
    } else {
        "a test network"
    }
}

/// S-KEY (without the `error: ` prefix) and S-OK for one mismatched key.
/// `network` is the name given with `--network`, if the verb took one.
fn texts(
    who: Who,
    path: &DerivationPath,
    xpub: &Xpub,
    network: Option<&str>,
) -> Option<(String, String)> {
    let c = coin_type(path)?;
    let (c2, pfx) = match xpub.network {
        NetworkKind::Main => (0, "xpub"),
        NetworkKind::Test => (1, "tpub"),
    };
    if c == c2 {
        return None;
    }
    let (who_name, path) = (who.name(), h_path(path));
    let (path_class, key_class) = (class(c), class(c2));
    let net = network.unwrap_or_else(|| output_net(c2));
    let and_card = match who {
        Who::Key(_) => "",
        Who::Card => ", and make the mk1 card again from that key",
    };
    let refusal = format!(
        "network mismatch (coin type): {who_name}'s path {path} is a {path_class} path (coin \
         type {c}h), but {who_name} is a {key_class} key ({pfx}). Nothing was written. If this \
         wallet already exists, change neither key nor path (another path is another wallet): \
         add --accept-coin-type-mismatch; the output is then for {net} and this warning is \
         printed every time. Only for a new wallet whose path is a mistake: export the key again \
         from its signer at the {key_class} path (coin type {c2}h){and_card}."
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
    keys: impl IntoIterator<Item = (Who, &'a DerivationPath, &'a Xpub)>,
    network: Option<&str>,
    accept: bool,
    json: bool,
) -> Result<()> {
    let found: Vec<(String, String)> = keys
        .into_iter()
        .filter_map(|(who, path, xpub)| texts(who, path, xpub, network))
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
