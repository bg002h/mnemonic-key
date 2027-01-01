//! A path typed without quotes loses its `'` marks to the shell, and what is
//! left (`m/48/1/0/2`) reads as a good path of keys that no wallet watches.
//! Under a known purpose, the purpose and the steps down to the account (for 48
//! the script type, for 352 the step after the account, for 270028 the seat) are
//! hardened by rule. `mk encode` refuses a path where one
//! of them has no mark (2) unless `--path-exact`; a verb that reads a card only
//! says so on stderr. The steps below those are unhardened and are not looked at.

use bitcoin::bip32::{ChildNumber, DerivationPath};

use crate::error::{CliError, Result};

/// The steps that are hardened under `purpose`, the purpose included: the
/// purposes of `coin_type.rs`, and 45. 352 is BIP 352
/// (`m/352'/coin'/account'/0'` or `1'`), 270028 is Refugium
/// (`m/270028'/coin'/seat'`).
fn hardened_steps(purpose: u32) -> Option<usize> {
    match purpose {
        45 => Some(1),
        48 | 352 => Some(4),
        44 | 49 | 84 | 86 | 87 | 270028 => Some(3),
        _ => None,
    }
}

/// A path with a mark lost.
struct Lost {
    /// The path as read, in the `h` spelling.
    read: String,
    /// The first step without its mark, from 0, and its number.
    step: usize,
    index: u32,
}

impl Lost {
    /// `the path m/48/1/0/2 begins with 48 without its hardening mark`.
    fn what(&self) -> String {
        let Lost {
            read, step, index, ..
        } = self;
        if *step == 0 {
            format!("the path {read} begins with {index} without its hardening mark")
        } else {
            format!(
                "the path {read} has {index} at step {} without its hardening mark",
                step + 1
            )
        }
    }
}

fn lost(path: &DerivationPath) -> Option<Lost> {
    let steps = path.as_ref();
    let purpose = match steps.first()? {
        ChildNumber::Normal { index } | ChildNumber::Hardened { index } => *index,
    };
    let hardened = hardened_steps(purpose)?;
    let (step, index) =
        steps
            .iter()
            .take(hardened)
            .enumerate()
            .find_map(|(i, step)| match step {
                ChildNumber::Normal { index } => Some((i, *index)),
                ChildNumber::Hardened { .. } => None,
            })?;
    Some(Lost {
        read: h_path(path),
        step,
        index,
    })
}

/// `m/84h/1h/0`: the spelling a shell leaves alone.
pub(crate) fn h_path(path: &DerivationPath) -> String {
    let mut text = "m".to_string();
    for step in path {
        text += &match step {
            ChildNumber::Normal { index } => format!("/{index}"),
            ChildNumber::Hardened { index } => format!("/{index}h"),
        };
    }
    text
}

/// Refuse a path with a mark lost, unless `--path-exact`. The text proposes no
/// path: marks put in by rule make another path when the wallet's own has a step
/// without one, and a card at it has the key's depth and last step.
pub(crate) fn check(path: &DerivationPath, exact: bool, from_record: bool) -> Result<()> {
    let Some(lost) = lost(path).filter(|_| !exact) else {
        return Ok(());
    };
    let cause = if from_record {
        "Check the path in the key record."
    } else {
        "A shell takes a ' away when the path is not in quotes."
    };
    Err(CliError::Invalid(format!(
        "{what}, so nothing was made. {cause} Look \
         up the path of this key in the wallet's own software and type it with h, which means the \
         same as ' and needs no quotes. If the wallet shows {read} as it stands, add --path-exact.",
        what = lost.what(),
        read = lost.read,
    )))
}

/// Say what `--path-exact` took. Call it only for a card that is being made.
/// `of` names the key in a batch (`key 2 of 3: `) and is empty otherwise.
pub(crate) fn warn_taken(path: &DerivationPath, of: &str) {
    if let Some(lost) = lost(path) {
        eprintln!(
            "warning: --path-exact: {of}{}; mk will use it as it stands.",
            lost.what()
        );
    }
}

/// The one line of a verb that reads a card. The exit status does not change.
pub(crate) fn note_card(path: &DerivationPath) {
    note_card_in_group(path, None);
}

pub(crate) fn note_card_in_group(path: &DerivationPath, group: Option<&str>) {
    if let Some(lost) = lost(path) {
        let prefix = group.map(|g| format!("{g}: ")).unwrap_or_default();
        eprintln!(
            "note: {prefix}the mk1 card's path {} has an unusual form: {} at step {} has no hardening \
             mark. Check it against the path the wallet shows.",
            lost.read,
            lost.index,
            lost.step + 1
        );
    }
}
