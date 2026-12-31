//! `mk verify` — BCH check + optional content match against expected fields.
//!
//! Realizes the reader's side of SPEC §3.3 (the wallet tie) and §5 (Linkage to
//! MD): the texts and verdicts are `SPEC_mk1_optional_wallet_tie_v0_4` §5.5.

use clap::Args;
use mk_codec::KeyCard;
use serde_json::json;

use crate::cmd::{
    chunk_set_id_comparison, correction_counts, corrections_json, decode_card, fmt_fingerprint,
    fmt_tie, fmt_ties, parse_derivation_path, parse_fingerprint, parse_tie_hex,
    parse_xpub_normalized, read_mk1_strings, read_policies, wallet_ties_json,
    warn_chunk_set_id_mismatch, warn_corrections_applied,
};
use crate::error::{CliError, Result};

/// `mk verify` arguments.
#[derive(Args, Debug)]
pub struct VerifyArgs {
    /// One or more mk1 strings. Use `-` to read one string per line from stdin.
    pub mk1_strings: Vec<String>,

    /// Read mk1 strings from FILE, one per line, instead of (or in addition to)
    /// the positional arguments. Lines starting with `#` are skipped. Display separators are stripped, so a card
    /// transcribed in grouped form re-ingests. `-` reads stdin; a file named `-` is `./-`. SPEC §6b.
    #[arg(long = "in", value_name = "FILE")]
    pub in_file: Option<String>,

    /// Expected xpub. If supplied, must match the decoded card. An extended private key is refused.
    #[arg(long)]
    pub xpub: Option<String>,

    /// Expected master fingerprint (8 hex chars).
    #[arg(long)]
    pub origin_fingerprint: Option<String>,

    /// Expected derivation path.
    #[arg(long)]
    pub origin_path: Option<String>,

    /// A wallet that the card must name, by its tie: 8 hex chars (repeatable). The order does not matter.
    /// A further tie on the card is named in a note.
    #[arg(long)]
    pub tie: Vec<String>,

    /// The card must name no wallet.
    #[arg(long)]
    pub untied: bool,

    /// An md1 string of a policy card that holds every key (repeatable). The card's key, its path and any shared
    /// fingerprint are compared with the policy (a note says so when no fingerprint could be compared), and a card that names a wallet must name this one. A card that
    /// names none is compared by its key and path. A missing or repeated cosigner, a conflicting
    /// origin or a wallet tie mismatch fails verification (exit 1). Supply ASCII md1 strings of
    /// version 1 with all keys. An unreadable or incomplete policy is invalid input (exit 2).
    /// See the membership array in `--json` output.
    #[arg(long)]
    pub from_md1: Vec<String>,

    /// Read md1 strings from FILE (repeatable), as `mk encode --from-md1-set` does: every line that is not an md1
    /// string is skipped. `-` reads stdin; a file named `-` is `./-`.
    #[arg(long, value_name = "FILE")]
    pub from_md1_set: Vec<String>,

    /// Hidden and refused (exit 64): the flag of `mk` before 0.24.0. Kept in the
    /// parser only so the refusal can say what took its place.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "")]
    pub policy_id_stub: Vec<String>,

    /// Emit a JSON envelope on stdout instead of plain "OK"/error text.
    #[arg(long)]
    pub json: bool,
}

/// Run `mk verify`.
pub fn run(args: VerifyArgs) -> Result<u8> {
    if !args.policy_id_stub.is_empty() {
        return Err(CliError::UsageError(crate::cmd::POLICY_ID_STUB_GONE.into()));
    }
    if args.untied && !args.tie.is_empty() {
        return Err(CliError::UsageError(
            "--untied asks that the card names no wallet, and --tie that it names one; give one \
             of them"
                .into(),
        ));
    }
    refuse_two_stdin_places(&args)?;
    let strings = read_mk1_strings(&args.mk1_strings, args.in_file.as_deref())?;
    let card = decode_card(&strings)?;
    // SPEC R2 (contract 2) + contract 4: recompute-and-warn on stderr like
    // the other four read verbs, AND report the pair on `emit_ok`'s own
    // stdout verdict / `--json` envelope below (contract 4 -- BOTH modes).
    let csid = chunk_set_id_comparison(&strings, &card);
    warn_chunk_set_id_mismatch(csid);
    crate::cmd::path_mark::note_card(&card.origin_path);
    crate::cmd::coin_type::warn_card(&card);
    // Diagnostics followup `mk-decode-silent-correction-reporting`: same
    // placement/pattern as the R2 warning above -- non-fatal, additive,
    // independently deletable (mutation gate: delete this one line).
    let corrections = correction_counts(&strings);
    warn_corrections_applied(&corrections);

    // Parse origin_path once; both the xpub normalization check and the
    // content-match block below consume it (no double-parse).
    let want_path: Option<bitcoin::bip32::DerivationPath> = args
        .origin_path
        .as_deref()
        .map(parse_derivation_path)
        .transpose()?;

    if let Some(expected) = &args.xpub {
        let want = parse_xpub_normalized(expected, want_path.as_ref())?;
        if want != card.xpub {
            return Err(CliError::ContentMismatch {
                field: "xpub".into(),
                expected: want.to_string(),
                actual: card.xpub.to_string(),
            });
        }
    }

    if let Some(expected) = &args.origin_fingerprint {
        let want = parse_fingerprint(expected)?;
        match &card.origin_fingerprint {
            Some(got) if got == &want => {}
            Some(got) => {
                return Err(CliError::ContentMismatch {
                    field: "origin_fingerprint".into(),
                    expected: fmt_fingerprint(&want),
                    actual: fmt_fingerprint(got),
                });
            }
            None => {
                return Err(CliError::ContentMismatch {
                    field: "origin_fingerprint".into(),
                    expected: fmt_fingerprint(&want),
                    actual: "(omitted, privacy-preserving mode)".into(),
                });
            }
        }
    }

    if let Some(want) = &want_path {
        if *want != card.origin_path {
            return Err(CliError::ContentMismatch {
                field: "origin_path".into(),
                expected: want.to_string(),
                actual: card.origin_path.to_string(),
            });
        }
    }

    let mut from_md1 = args.from_md1.clone();
    from_md1.extend(crate::cmd::encode::read_md1_sets(&args.from_md1_set)?);
    let given = args
        .tie
        .iter()
        .map(|s| parse_tie_hex(s))
        .collect::<Result<Vec<_>>>()?;
    let policies = read_policies(&from_md1, |i| {
        format!(
            "the policy card holds no key for @{i}; one key card cannot be compared with it. \
             Give all key cards to md descriptor"
        )
    })?;
    let also_named = check_ties(&card, args.untied, given, &policies)?;

    let membership = check_card_against_policies(&card, &policies)?;
    if !also_named.is_empty() {
        eprintln!("note: the card also names {}", fmt_ties(&also_named));
    }
    if card.wallet_ties.is_empty() && !policies.is_empty() {
        eprintln!("note: the card names no wallet; only its key and path were compared");
    }

    let fingerprint_note = fingerprint_note(&card, &policies, args.origin_fingerprint.is_some());
    if let Some(note) = &fingerprint_note {
        eprintln!("{note}");
    }

    emit_ok(
        &card,
        &strings,
        &args,
        csid,
        &corrections,
        membership,
        fingerprint_note.is_some(),
    )?;
    Ok(0)
}

/// Stdin can be read once: the mk1 strings (`--in -`, a positional `-`) and
/// each `--from-md1-set -` are its places, in that order. Two mk1 places are
/// [`read_mk1_strings`]' own refusal.
fn refuse_two_stdin_places(args: &VerifyArgs) -> Result<()> {
    use crate::stdio_contract::{j2_error, j2p_error, ordinal};
    let sets = crate::cmd::encode::md1_set_stdin_places(&args.from_md1_set);
    let Some(set) = sets.first() else {
        return Ok(());
    };
    if args.in_file.as_deref() == Some("-") {
        return Err(j2_error("--in", set));
    }
    if let Some(i) = args.mk1_strings.iter().position(|a| a == "-") {
        let place = format!("the {} positional", ordinal(i + 1));
        return Err(j2p_error(&place, set));
    }
    match sets.as_slice() {
        [a, b, ..] => Err(j2_error(a, b)),
        _ => Ok(()),
    }
}

/// Compare the wallets the card names with what was asked for, and return the
/// further ones it names.
///
/// `--untied` asks for none, `--tie` for each value given, also of a card that
/// names none. A policy asks for its tie only of a card that names a wallet;
/// a policy without a computable address has none, so no such card fits it.
fn check_ties(
    card: &KeyCard,
    untied: bool,
    mut wanted: Vec<[u8; 4]>,
    policies: &[crate::cmd::Md1Card],
) -> Result<Vec<[u8; 4]>> {
    let on_card = &card.wallet_ties;
    let mismatch = |expected: String| CliError::ContentMismatch {
        field: "wallet_ties".into(),
        expected,
        actual: list_or_none(on_card),
    };
    if !on_card.is_empty() {
        if untied || policies.iter().any(|p| p.tie.is_none()) {
            return Err(mismatch(list_or_none(&[])));
        }
        wanted.extend(policies.iter().filter_map(|p| p.tie));
    }
    if wanted.iter().any(|tie| !on_card.contains(tie)) {
        return Err(mismatch(list_or_none(&wanted)));
    }
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    Ok(on_card
        .iter()
        .copied()
        .filter(|tie| !wanted.contains(tie))
        .collect())
}

/// Ties in a mismatch: joined with `,`, or `none`.
fn list_or_none(ties: &[[u8; 4]]) -> String {
    if ties.is_empty() {
        return "none".into();
    }
    ties.iter().map(fmt_tie).collect::<Vec<_>>().join(",")
}

/// Bug hunt 2026-11-25 mk#2: the card against each policy's keys, not only its
/// tie -- the checks `mk encode` runs on the same input pair.
///
/// - The card's key in exactly one place: that place's origin path and
///   master fingerprint must be the card's (a missing fingerprint on either
///   side is not compared), else exit 1.
/// - The key in no place: not a cosigner, exit 1.
/// - The key in two places: BIP 388 keys are pairwise distinct, exit 1.
fn check_card_against_policies(
    card: &KeyCard,
    policies: &[crate::cmd::Md1Card],
) -> Result<Vec<serde_json::Value>> {
    let ident = crate::cmd::xpub_identity_65(&card.xpub);
    let card_path: Vec<(bool, u32)> = card
        .origin_path
        .into_iter()
        .map(|c| match c {
            bitcoin::bip32::ChildNumber::Normal { index } => (false, *index),
            bitcoin::bip32::ChildNumber::Hardened { index } => (true, *index),
        })
        .collect();
    let mut membership = Vec::with_capacity(policies.len());
    for policy in policies {
        let name = policy.name();
        let slots: Vec<&crate::cmd::KeyedSlot> =
            policy.keyed.iter().filter(|s| s.key == ident).collect();
        match slots.as_slice() {
            [] => {
                return Err(CliError::ContentMismatch {
                    field: "cosigner".into(),
                    expected: format!("one of the {} key(s) of the {name}", policy.keyed.len()),
                    actual: format!(
                        "xpub {} is not a cosigner of that policy (a card stamped with a \
                         policy it is not in is refused at recovery)",
                        card.xpub
                    ),
                });
            }
            [slot] => {
                let n = slot.idx;
                if card_path != slot.origin {
                    let std_note = if slot.standard_filled {
                        "; the policy states no origin for it, so this is the standard origin \
                         its policy id uses. Keep the original backup. If the card has the correct path, \
                         re-encode the md1 with the keys' real origins and mint against the new md1. \
                         Verify the replacement before retiring any backup"
                    } else {
                        ""
                    };
                    return Err(CliError::ContentMismatch {
                        field: "origin_path".into(),
                        expected: format!(
                            "{} (the origin of @{n} of the {name}{std_note})",
                            crate::cmd::encode::fmt_origin_path(&slot.origin)
                        ),
                        actual: crate::cmd::encode::fmt_origin_path(&card_path),
                    });
                }
                if let (Some(pfp), Some(cfp)) = (slot.fingerprint, card.origin_fingerprint.as_ref())
                {
                    if pfp != cfp.to_bytes() {
                        return Err(CliError::ContentMismatch {
                            field: "origin_fingerprint".into(),
                            expected: format!(
                                "{} (the master fingerprint of @{n} of the {name})",
                                hex::encode(pfp)
                            ),
                            actual: fmt_fingerprint(cfp),
                        });
                    }
                }
            }
            many => {
                let list = many
                    .iter()
                    .map(|s| format!("@{}", s.idx))
                    .collect::<Vec<_>>()
                    .join(", ");
                return Err(CliError::ContentMismatch {
                    field: "cosigner".into(),
                    expected: "a wallet policy whose keys are pairwise distinct (BIP 388)".into(),
                    actual: format!("the {name} holds this card's xpub at {list}"),
                });
            }
        }
        // The error arms above have returned: the key and its origin are the
        // policy's, and a card that names a wallet names this one.
        membership.push(json!({
            "wallet_tie": policy.tie.as_ref().map(fmt_tie),
            "result": if card.wallet_ties.is_empty() { "key_only" } else { "checked" },
            "fingerprint_compared":
                slots[0].fingerprint.is_some() && card.origin_fingerprint.is_some(),
        }));
    }
    Ok(membership)
}

/// Said when a policy card was given and the card's fingerprint was compared with
/// nothing. A card at depth 0 or 1 proves its own, so it is left out.
fn fingerprint_note(
    card: &KeyCard,
    policies: &[crate::cmd::Md1Card],
    fingerprint_given: bool,
) -> Option<String> {
    if policies.is_empty() || fingerprint_given || card.origin_path.len() < 2 {
        return None;
    }
    let of_policy = policies.iter().find_map(|p| p.fingerprint_of(&card.xpub));
    match (&card.origin_fingerprint, of_policy) {
        (Some(_), Some(_)) => None,
        (Some(fp), None) => Some(format!(
            "note: the card's fingerprint {} was not compared: no policy card given here holds \
             one for this key. Compare it with what the wallet shows.",
            fmt_fingerprint(fp)
        )),
        (None, Some(fp)) => Some(format!(
            "note: no fingerprint was compared: the card holds none. The policy card has {} for \
             this key.",
            hex::encode(fp)
        )),
        (None, None) => Some(
            "note: no fingerprint was compared: neither the card nor a policy card given here \
             holds one for this key."
                .to_string(),
        ),
    }
}

fn emit_ok(
    card: &KeyCard,
    strings: &[String],
    args: &VerifyArgs,
    csid: Option<(u32, u32)>,
    corrections: &[(usize, usize)],
    membership: Vec<serde_json::Value>,
    fingerprint_noted: bool,
) -> Result<()> {
    let corrected = !corrections.is_empty();
    if args.json {
        let mut envelope = json!({
            "schema_version": 1,
            "ok": true,
            // Additive (R5 for JSON readers): the card was read after a BCH
            // correction, so the exit status has 16 set.
            "corrected": corrected,
            "corrections": corrections_json(corrections),
            "chunks": strings.len(),
            "wallet_ties": wallet_ties_json(card),
        });
        // Bare ties do not imply a policy was supplied or checked.
        if !membership.is_empty() {
            envelope["membership"] = serde_json::Value::Array(membership);
        }
        // Contract 4: additive `chunk_set_id` object, present for chunked
        // input (declared vs. content-derived, always -- even on a match),
        // absent for single-string input (`csid == None`, nothing declared
        // to report). `schema_version` stays the integer 1; no other
        // envelope field changes.
        if let Some((declared, derived)) = csid {
            envelope["chunk_set_id"] = json!({
                "declared": format!("{declared:05x}"),
                "derived": format!("{derived:05x}"),
                "matches": declared == derived,
            });
        }
        let s = serde_json::to_string(&envelope)
            .map_err(|e| CliError::Internal(format!("json serialization: {e}")))?;
        println!("{s}");
    } else {
        // Exit-code spec R5: the verdict agrees with the code, which has 16
        // set when a correction was used.
        println!(
            "OK: mk1 string(s) decode {}{}",
            if corrected {
                "after BCH correction"
            } else {
                "cleanly"
            },
            expected_match_suffix(card, args, fingerprint_noted)
        );
        // Contract 4: text mode's OK verdict must carry the mismatch on
        // STDOUT too (not just the stderr R2 warning above) -- same frozen
        // content (R6), so a consumer reading only stdout still sees it.
        if let Some((declared, derived)) = csid {
            if declared != derived {
                println!(
                    "{}",
                    crate::cmd::chunk_set_id_mismatch_warning(declared, derived)
                );
            }
        }
    }
    Ok(())
}

/// What was compared. A card that names no wallet never reads "match", nor does
/// a run that was given nothing to compare.
fn expected_match_suffix(
    card: &KeyCard,
    args: &VerifyArgs,
    fingerprint_noted: bool,
) -> &'static str {
    let given = args.xpub.is_some()
        || args.origin_fingerprint.is_some()
        || args.origin_path.is_some()
        || args.untied
        || !(args.tie.is_empty() && args.from_md1.is_empty() && args.from_md1_set.is_empty());
    if !given {
        ". Nothing was given to compare the card with"
    } else if card.wallet_ties.is_empty() {
        ". The card names no wallet; only the values you gave were compared with it"
    } else if fingerprint_noted {
        " (and any --xpub / --origin-* / --tie / --untied / --from-md1 inputs match, but no \
         fingerprint was compared)"
    } else {
        " (and any --xpub / --origin-* / --tie / --untied / --from-md1 inputs match)"
    }
}
