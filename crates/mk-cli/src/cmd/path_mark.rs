//! A path typed without quotes loses its `'` marks to the shell, and what is
//! left (`m/48/1/0/2`) reads as a good path of keys that no wallet watches.
//! Under a known purpose, the purpose and the steps down to the account (for 48
//! the script type) are hardened by rule. `mk encode` refuses a path where one
//! of them has no mark (2) unless `--path-exact`; a verb that reads a card only
//! says so on stderr. The steps below those are unhardened and are not looked at.

use bitcoin::bip32::{ChildNumber, DerivationPath};

use crate::error::{CliError, Result};

/// The steps that are hardened under `purpose`, the purpose included. These are
/// the toolkit's purposes (`key_claims.rs`).
fn hardened_steps(purpose: u32) -> Option<usize> {
    match purpose {
        45 => Some(1),
        48 => Some(4),
        44 | 49 | 84 | 86 | 87 => Some(3),
        _ => None,
    }
}

/// A path with a mark lost.
struct Lost {
    /// The path as read, in the `h` spelling.
    read: String,
    /// The path probably meant.
    meant: String,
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
        read: h_path(steps, 0),
        meant: h_path(steps, hardened),
        step,
        index,
    })
}

/// `m/84h/1h/0`: the spelling a shell leaves alone, the first `hardened` steps
/// marked whether they are or not.
fn h_path(steps: &[ChildNumber], hardened: usize) -> String {
    let mut text = "m".to_string();
    for (i, step) in steps.iter().enumerate() {
        text += &match step {
            ChildNumber::Normal { index } if i >= hardened => format!("/{index}"),
            ChildNumber::Normal { index } | ChildNumber::Hardened { index } => {
                format!("/{index}h")
            }
        };
    }
    text
}

/// Refuse a path with a mark lost, unless `--path-exact`.
pub(crate) fn check(path: &DerivationPath, exact: bool) -> Result<()> {
    let Some(lost) = lost(path).filter(|_| !exact) else {
        return Ok(());
    };
    Err(CliError::Invalid(format!(
        "{what}, so nothing was made. A shell takes a ' away when the path is not in quotes. The \
         path is probably {meant}: h means the same as ' and needs no quotes. If {read} is right \
         as it stands, add --path-exact.",
        what = lost.what(),
        meant = lost.meant,
        read = lost.read,
    )))
}

/// Say what `--path-exact` took. Call it only for a card that is being made.
/// `of` names the key in a batch (`key @1: `) and is empty otherwise.
pub(crate) fn warn_taken(path: &DerivationPath, of: &str) {
    if let Some(lost) = lost(path) {
        eprintln!(
            "warning: --path-exact: {of}{}; the card is made at it as it stands.",
            lost.what()
        );
    }
}

/// The one line of a verb that reads a card. The exit status does not change.
pub(crate) fn note_card(path: &DerivationPath) {
    if let Some(lost) = lost(path) {
        eprintln!(
            "note: the mk1 card's path {} has an unusual form: {} at step {} has no hardening \
             mark. Check it against the path the wallet shows.",
            lost.read,
            lost.index,
            lost.step + 1
        );
    }
}
