//! `mk encode` — produce one or more mk1 strings from xpub + origin metadata.
//!
//! Which wallet a card names is SPEC §3.3 (the wallet tie); the flags and their
//! texts are `SPEC_mk1_optional_wallet_tie_v0_4` §4.1.

use std::collections::BTreeSet;

use bitcoin::bip32::{
    DerivationPath as DerivationPath2, Fingerprint as Fingerprint2, Xpub as Xpub2,
};
use clap::Args;
use mk_codec::KeyCard;
use mk_codec::bytecode::{encode_short_path, lookup_path};
use mk_codec::string_layer::header::MAX_CHUNK_SET_ID;
use serde_json::json;

use crate::cmd::{
    chunk_set_id_comparison, fmt_fingerprint, fmt_ties, parse_derivation_path, parse_fingerprint,
    parse_tie_hex, parse_xpub_normalized, read_policies, set_code_variant, wallet_ties_json,
};
use crate::error::{CliError, Result};

/// `mk encode` arguments.
#[derive(Args, Debug)]
pub struct EncodeArgs {
    /// BIP 32 extended public key (xpub-prefixed string). Required unless
    /// `--keys` supplies the keys in a file.
    #[arg(long, required_unless_present_any = ["keys", "in_file"])]
    pub xpub: Option<String>,

    /// 8-hex-char master fingerprint. Mutually exclusive with `--privacy-preserving`; a single-card encode needs one of the two (exit 64 otherwise); refused with `--keys`/`--in`, whose records carry their own.
    #[arg(long)]
    pub origin_fingerprint: Option<String>,

    /// Derivation path (e.g., `m/48'/0'/0'/2'`). Required unless `--keys`
    /// supplies the origins in a file.
    #[arg(long, required_unless_present_any = ["keys", "in_file"])]
    pub origin_path: Option<String>,

    /// Mint ONE card per key record in FILE (`-` for stdin), instead of the
    /// single card described by `--xpub`/`--origin-path`.
    ///
    /// Each record is BIP-380 origin notation on its own line --
    /// `[fingerprint/path]xpub` -- so a key cannot be separated from the origin
    /// it was derived at. Blank lines and `#` comments are ignored. Every card
    /// names the same wallets (`--tie`, `--from-md1`, `--from-md1-set`), or none (`--untied`).
    #[arg(long, value_name = "FILE")]
    pub keys: Option<String>,

    /// Read the key records from FILE (`-` for stdin). The same as `--keys`; give one of the two.
    #[arg(long = "in", value_name = "FILE")]
    pub in_file: Option<String>,

    /// Write the mk1 artifact to FILE, created 0600, instead of to stdout.
    /// OVERWRITES an existing file; a failed write
    /// leaves it unchanged. Refused when FILE is one of the inputs (`--in`,
    /// `--keys`, `--from-md1-set`); stdin read through `-` counts only when FILE names stdin's
    /// own stream (`/dev/stdin`, `/dev/fd/0`). Replacing an existing file prints
    /// `mk: replaced FILE` on stderr. `--out -` is stdout (with --json it is refused, exit 64);
    /// a file named `-` is `./-`. With --json, FILE gets the mk1 strings and the JSON goes to stdout.
    // `mk vectors --out` and `mk gen-man --out` mean a DIRECTORY. Both meanings
    // are right for their verbs; do not unify them.
    #[arg(long = "out", value_name = "FILE")]
    pub out_file: Option<String>,

    /// Repeatable. A wallet that the card names, by its tie: 8 hex chars, as `mr create` prints it. It is not
    /// checked against the key. One of `--tie`, `--from-md1`, `--from-md1-set` or `--untied` is needed.
    #[arg(long)]
    pub tie: Vec<String>,

    /// Make a shorter card that names no wallet. Nothing on it will show if it is mixed up with a card of another wallet of the same kind.
    /// Not together with `--tie`, `--from-md1` or `--from-md1-set`.
    #[arg(long)]
    pub untied: bool,

    /// Repeatable. Each value is an md1 string of a policy card that holds every key; the card names its wallet.
    #[arg(long)]
    pub from_md1: Vec<String>,

    /// Repeatable. Read md1 strings from FILE -- what `md encode --out` writes
    /// -- and name their wallets exactly as repeated `--from-md1` does. `-` reads stdin; a file named `-` is `./-`.
    ///
    /// Every line that is not an md1 string is SKIPPED, so a file carrying
    /// a `chunk-set-id:` header, blank lines or `#` comments works. Display
    /// separators are stripped, so a grouped file works too. A file containing
    /// no md1 string at all is refused.
    #[arg(long, value_name = "FILE")]
    pub from_md1_set: Vec<String>,

    /// Encode without master fingerprint. Mutually exclusive with `--origin-fingerprint`; a single-card encode needs one of the two (exit 64 otherwise).
    #[arg(long)]
    pub privacy_preserving: bool,

    /// Go on when an origin path's coin type (0h or 1h) disagrees with its key or the network; the output is for the run's network, every path is kept as written, and a warning is printed each time
    #[arg(long)]
    pub accept_coin_type_mismatch: bool,

    /// Take an origin path as it stands, also when it begins with 44, 45, 48, 49, 84, 86, 87, 352 or 270028 and the purpose, coin type, account (for 270028 the seat), (for 48) script type or (for 352) the step after the account has no hardening mark (`h` or `'`); under 45 only the purpose counts. Without this flag such a path is refused (exit 2): a shell takes a `'` away when the path is not in quotes
    #[arg(long)]
    pub path_exact: bool,

    /// Write the origin path in its short form where it has one (BIP, "Origin
    /// path encoding", Cases C and D). `help` keeps the final period.
    #[arg(
        long,
        help = "Write the origin path in its short form where it has one: 1 to 6 bytes in place of 17 to 22, so fewer characters to engrave. The paths are those of BIP 44, 48, 49, 84, 86, 87 and Refugium at any account number. A program that does not know the form refuses the card. Where a path has no short form, or is one byte already, the card is made as without this flag and a note says so."
    )]
    pub short_path: bool,

    /// Hidden and refused (exit 64): mk-codec picks single-string or chunked
    /// output from the card's size and cannot be forced. Kept in the parser
    /// only so the refusal can name the flag (dead-code sweep mk-1).
    #[arg(long, hide = true, num_args = 0..=1, require_equals = true, default_missing_value = "")]
    pub force_chunked: Option<String>,

    /// Hidden and refused (exit 64): mk-codec picks the regular or long BCH
    /// code from each string's length and cannot be forced. Kept in the parser
    /// only so the refusal can name the flag (dead-code sweep mk-1).
    #[arg(long, hide = true, num_args = 0..=1, require_equals = true, default_missing_value = "")]
    pub force_long_code: Option<String>,

    /// Hidden and refused (exit 64): the flag of `mk` before 0.24.0. Kept in the
    /// parser only so the refusal can say what took its place; its value is not
    /// a wallet tie.
    #[arg(long, hide = true, num_args = 0..=1, default_missing_value = "")]
    pub policy_id_stub: Vec<String>,

    /// Pin the 20-bit `chunk_set_id` (hex, `0x` prefix optional) instead of
    /// deriving it from the payload. Chunked output only — single-string
    /// encodings carry no such field. For vector regeneration and conformance
    /// fixtures; the derived default is already deterministic, so ordinary
    /// encoding never needs this.
    #[arg(long)]
    pub chunk_set_id: Option<String>,

    /// Group each mk1 string on stdout every N characters, for hand engraving
    /// (0 = unbroken, the default). `--out` receives the same bytes; `--json`
    /// stays unbroken.
    #[arg(long, default_value_t = 0)]
    pub group_size: u16,

    /// Separator to use with `--group-size`: `space`, or the literal " ".
    /// Whitespace only; `hyphen` and `comma` were removed.
    #[arg(long, default_value = "space", value_parser = crate::format::parse_separator)]
    pub separator: char,

    /// Emit a single JSON object on stdout instead of one mk1 string per line.
    #[arg(long)]
    pub json: bool,
}

/// Run `mk encode`.
pub fn run(mut args: EncodeArgs) -> Result<u8> {
    // FIX_stdio_contract D7 (§6j J6): `--out -` is stdout, and `--json` already
    // writes to stdout, so the pair is a usage error. First check of `run`.
    if args.json && args.out_file.as_deref() == Some("-") {
        return Err(CliError::UsageError(
            "--out - and --json both write to stdout; give --out FILE, or leave out --out.".into(),
        ));
    }
    // D8: otherwise `--out -` is "no `--out`", before every other use of it.
    if args.out_file.as_deref() == Some("-") {
        args.out_file = None;
    }
    if args.force_chunked.is_some() {
        return Err(CliError::UsageError(
            "--force-chunked has no effect: mk encode picks single-string or chunked output \
             from the card's size; drop the flag"
                .into(),
        ));
    }
    if args.force_long_code.is_some() {
        return Err(CliError::UsageError(
            "--force-long-code has no effect: mk encode picks the regular or long BCH code \
             from each string's length; drop the flag"
                .into(),
        ));
    }
    if !args.policy_id_stub.is_empty() {
        return Err(CliError::UsageError(format!(
            "{}, or use --untied for a card that names no wallet. A program that prints \
             --policy-id-stub is older than this mk and may refuse the new card: update it first",
            crate::cmd::POLICY_ID_STUB_GONE
        )));
    }
    if args.privacy_preserving && args.origin_fingerprint.is_some() {
        return Err(CliError::UsageError(
            "--privacy-preserving and --origin-fingerprint are mutually exclusive".into(),
        ));
    }

    if args.keys.is_some() && args.in_file.is_some() {
        return Err(CliError::UsageError(
            "--in and --keys are mutually exclusive; both name the key-record file, so \
             supplying two would leave it ambiguous which one minted the cards. Use --in."
                .into(),
        ));
    }
    // From here the two channels are ONE source, so every check below (the
    // single-card flag refusals, the batch mint path, the JSON envelope shape)
    // sees `--in` exactly as it has always seen `--keys`.
    let key_source: Option<(&str, &str)> = match (&args.in_file, &args.keys) {
        (Some(p), None) => Some((p.as_str(), "--in")),
        (None, Some(p)) => Some((p.as_str(), "--keys")),
        (None, None) => None,
        (Some(_), Some(_)) => unreachable!("guarded above"),
    };

    if let Some((_, given)) = key_source {
        // Each --keys record carries its own origin, so a global one would have
        // to either override it (engraving an origin the key was not derived
        // at) or be ignored. Both are worse than refusing.
        for (flag, present) in [
            ("--xpub", args.xpub.is_some()),
            ("--origin-path", args.origin_path.is_some()),
            ("--origin-fingerprint", args.origin_fingerprint.is_some()),
            // --chunk-set-id pins ONE card's 20-bit id; N cards cannot share it.
            ("--chunk-set-id", args.chunk_set_id.is_some()),
            ("--privacy-preserving", args.privacy_preserving),
        ] {
            if present {
                return Err(CliError::UsageError(format!(
                    "{given} and {flag} are mutually exclusive; {}",
                    if flag == "--privacy-preserving" {
                        "a key record always declares a fingerprint, and dropping it \
                         silently is how a card gets engraved wrong -- mint \
                         privacy-preserving cards one at a time"
                    } else {
                        "each key record carries its own origin"
                    }
                )));
            }
        }
    }

    // Exit-code spec R2: every check on the command line alone (64) runs
    // before any input is read or any output refused.
    let ties_given =
        !(args.tie.is_empty() && args.from_md1.is_empty() && args.from_md1_set.is_empty());
    if args.untied && ties_given {
        return Err(CliError::UsageError(
            "--untied makes a card that names no wallet; leave out --tie, --from-md1 and \
             --from-md1-set"
                .into(),
        ));
    }
    if !args.untied && !ties_given {
        return Err(CliError::UsageError(
            "say which wallet the card names: --from-md1 or --from-md1-set with the policy card \
             that holds every key, or --tie as mr create printed it for this plate; or --untied \
             for a shorter card that names none"
                .into(),
        ));
    }
    if key_source.is_none() {
        if args.origin_fingerprint.is_none() && !args.privacy_preserving {
            return Err(CliError::UsageError(
                "pass --origin-fingerprint <hex> or --privacy-preserving explicitly".into(),
            ));
        }
        if args.origin_path.is_none() {
            return Err(CliError::UsageError(
                "--origin-path is required (or use --keys)".into(),
            ));
        }
        if args.xpub.is_none() {
            return Err(CliError::UsageError(
                "--xpub is required (or use --keys)".into(),
            ));
        }
    }

    // FIX_stdio_contract D3 (§6j J2): stdin can be read once, so two of its
    // places (the key source, then each --from-md1-set) are refused before the
    // same-file guard, as mk's usage errors come before its refusals.
    {
        let mut places: Vec<String> = Vec::new();
        if let Some((value, flag)) = key_source {
            if value == "-" {
                places.push(flag.to_string());
            }
        }
        places.extend(md1_set_stdin_places(&args.from_md1_set));
        if let [a, b, ..] = places.as_slice() {
            return Err(crate::stdio_contract::j2_error(a, b));
        }
    }

    // FIX_bh1119_mk_out_writes R2/R4: before anything is read or written, no
    // output (stdout, or the --out file) may be one of the inputs.
    if let Some(code) = refuse_output_that_is_an_input(&args)? {
        return Ok(code);
    }

    // The wallets the card names, each once and in ascending order, whichever
    // sources gave them.
    let mut ties: BTreeSet<[u8; 4]> = BTreeSet::new();
    for s in &args.tie {
        let tie = parse_tie_hex(s)?;
        if tie == [0; 4] {
            return Err(CliError::Invalid(
                "--tie 00000000 names no wallet; use --untied".into(),
            ));
        }
        ties.insert(tie);
    }
    // One card per POLICY, not one per string: a keyed wallet policy always
    // arrives as a chunk set. The places are kept, so that the keys can be
    // checked against the policy below.
    let mut from_md1 = args.from_md1.clone();
    from_md1.extend(read_md1_sets(&args.from_md1_set)?);
    let policies = read_policies(&from_md1, |i| {
        format!(
            "the policy card holds no key for @{i}, so the wallet has no name yet: it needs \
             every key. Give the policy card with all keys, or make a card that names no wallet \
             with --untied"
        )
    })?;
    for policy in &policies {
        ties.insert(policy.tie.ok_or_else(|| {
            CliError::Invalid(
                "this wallet's first address cannot be worked out from public keys, so no card \
                 can name it; use --untied"
                    .into(),
            )
        })?);
    }

    let fingerprint = match (&args.origin_fingerprint, args.privacy_preserving) {
        (Some(s), false) => Some(parse_fingerprint(s)?),
        (None, true) => None,
        (None, false) if key_source.is_none() => {
            return Err(CliError::UsageError(
                "pass --origin-fingerprint <hex> or --privacy-preserving explicitly".into(),
            ));
        }
        (None, false) => None,
        (Some(_), true) => unreachable!("guarded above"),
    };

    let cards: Vec<(Option<Fingerprint2>, DerivationPath2, Xpub2)> = match key_source {
        Some((path, flag)) => crate::keyfile::read_key_records(path, flag, args.path_exact)?
            .into_iter()
            .map(|r| {
                // --privacy-preserving is refused alongside --keys (guarded
                // above), so every batch record engraves its own fingerprint.
                (Some(r.fingerprint), r.path, r.xpub)
            })
            .collect(),
        None => {
            let path = parse_derivation_path(args.origin_path.as_deref().ok_or_else(|| {
                CliError::UsageError("--origin-path is required (or use --keys)".into())
            })?)?;
            // Before the key is read: the lost mark is named, not what the
            // key says about the path.
            crate::cmd::path_mark::check(&path, args.path_exact)?;
            let xpub_str = args
                .xpub
                .as_deref()
                .ok_or_else(|| CliError::UsageError("--xpub is required (or use --keys)".into()))?;
            let xpub = parse_xpub_normalized(xpub_str, Some(&path))?;
            vec![(fingerprint, path, xpub)]
        }
    };

    // The declared origin fingerprint, checked where it is PROVABLE from the
    // xpub itself.
    //
    // A record pairs a fingerprint, a path and a key, and nothing checked that
    // they describe the same thing -- so two same-depth cosigners could be
    // crossed by an operator editing the file, and the card would mint. Most
    // depths cannot be checked (the xpub carries its PARENT's fingerprint, not
    // the master's), but two can:
    //   depth 0 -- the xpub IS the master, so its own fingerprint must match;
    //   depth 1 -- its parent IS the master, so parent_fingerprint must match.
    // Narrow, but it is the only mechanical check on whether a record is
    // internally truthful, and it costs nothing (R2, 2026-08-21).
    for (fp, path, xpub) in &cards {
        // R2 (BIP 32 test vector 5): a depth-0 key must have parent fingerprint
        // 00000000. Checked before the origin-fingerprint comparison below, so a
        // key with both defects reports this one.
        if xpub.depth == 0
            && path.into_iter().count() == 0
            && xpub.parent_fingerprint != bitcoin::bip32::Fingerprint::from([0u8; 4])
        {
            return Err(CliError::Invalid(format!(
                "xpub {xpub} is at depth 0 but carries parent fingerprint {}; BIP 32 \
                 requires 00000000 for a master key, so the xpub is not a valid BIP 32 key \
                 and no card was minted.",
                fmt_fingerprint(&xpub.parent_fingerprint),
            )));
        }
        let Some(declared) = fp else { continue };
        let depth = path.into_iter().count();
        // Only when the xpub's own depth agrees with the declared path. If they
        // disagree the record is structurally inconsistent and THAT is the real
        // error (the encoder reports it precisely); comparing a fingerprint
        // across a depth mismatch compares against a key that is not the one
        // the path describes, and would report a misleading cause. Caught by
        // this fix's own first test.
        if xpub.depth as usize != depth {
            continue;
        }
        let provable = match depth {
            0 => Some(("the xpub is the master key", xpub.fingerprint())),
            1 => Some((
                "the xpub's parent is the master key",
                xpub.parent_fingerprint,
            )),
            _ => None,
        };
        if let Some((why, actual)) = provable {
            if actual != *declared {
                return Err(CliError::Invalid(format!(
                    "origin fingerprint {} does not match the xpub: at depth {depth} {why}, \
                     so the fingerprint must be {}. The record pairs a key with an origin \
                     that is not its own.",
                    fmt_fingerprint(declared),
                    fmt_fingerprint(&actual),
                )));
            }
        }
    }

    // Membership: a card that names a wallet by its policy card must hold one of
    // that policy's keys, at that key's origin (FIX_mk_fe_keyed_policy 2.1),
    // and a policy that holds the key in two places is refused. A card that
    // names a wallet its key is not in would be refused at recovery: a wasted
    // plate, and in a batch an invisible one. Per card (record order), per
    // policy (the order given).
    for (fp, path, xpub) in &cards {
        let ident = crate::cmd::xpub_identity_65(xpub);
        for policy in &policies {
            check_card_against_slots(policy, fp, path, xpub, &ident)?;
            if !policy.keyed.iter().any(|slot| slot.key == ident) {
                // A plan it should belong to (spec §3 test 4): NO, 1.
                return Err(CliError::Mismatch(format!(
                    "xpub {xpub} (origin {path}) is not a cosigner of the {}; that policy \
                     declares {} key(s). A card stamped with a policy it is not in is refused \
                     at recovery.",
                    policy.name(),
                    policy.keyed.len(),
                )));
            }
        }
    }

    // Coverage: say so when the keys being carded do not cover every cosigner.
    //
    // A NOTE, not a refusal. Minting one card at a time is a legitimate and
    // common workflow -- a cosigner cards their own key without the others'
    // xpubs in hand -- so refusing an incomplete set would break the ordinary
    // case. But a --keys BATCH that silently produces N cards for N+1
    // cosigners is a short bundle, and a short bundle discovered at recovery
    // is the expensive way to find out. Membership is already enforced above,
    // so every card here is a genuine member; this is only about how many of
    // them are present (R2/I, 2026-08-21).
    for policy in &policies {
        let carded: std::collections::HashSet<[u8; 65]> = cards
            .iter()
            .map(|(_, _, x)| crate::cmd::xpub_identity_65(x))
            .collect();
        let missing = policy
            .keyed
            .iter()
            .filter(|s| !carded.contains(&s.key))
            .count();
        if missing > 0 {
            eprintln!(
                "note: wallet {} has {} cosigner(s); {} of them carded here, {} not carded",
                fmt_ties(&policy.tie),
                policy.keyed.len(),
                policy.keyed.len() - missing,
                missing,
            );
        }
    }

    // One mint path for both routes: a batch card and a single card differ only
    // in where their (fingerprint, path, xpub) came from, so they cannot drift.
    let mut minted: Vec<MintedCard> = Vec::with_capacity(cards.len());
    for (i, (fp, path, xpub)) in cards.into_iter().enumerate() {
        let mut card = KeyCard::new(ties.iter().copied().collect(), fp, path.clone(), xpub);
        // A path without a short form, or one byte already, is written as
        // without the flag; a note says so below.
        card.short_path = args.short_path && encode_short_path(&path).is_some();
        let encoded = match &args.chunk_set_id {
            Some(s) => mk_codec::encode_with_chunk_set_id(&card, parse_chunk_set_id(s)?),
            None => mk_codec::encode(&card),
        };
        // Name the RECORD. A parse failure already reports its line number, but
        // a failure here happens after parsing -- and without the record an
        // operator has to bisect an 11-line key file to find which cosigner
        // broke (R1, 2026-08-21).
        let strings = encoded.map_err(|e| {
            if let Some((_, flag)) = key_source {
                CliError::Invalid(format!(
                    "{flag} record {} ([{}/{}]): {}",
                    i + 1,
                    fp.as_ref()
                        .map(fmt_fingerprint)
                        .unwrap_or_else(|| "-".into()),
                    path,
                    CliError::from(e).message()
                ))
            } else {
                CliError::from(e)
            }
        })?;

        // SPEC contract 5: `--chunk-set-id` mint-time warning, on mismatch
        // only. Reuses the SAME (declared, derived) comparison the P1
        // read-side verbs use (`crate::cmd::chunk_set_id_comparison`),
        // read back from the strings JUST MINTED -- `declared` comes out
        // `None` when the bytecode was short enough for single-string
        // output, where mk-codec's pinned arm silently ignores
        // `--chunk-set-id` (`encode_with_chunk_set_id`'s own doc comment:
        // "only consulted on the chunked path"), so there is no field to
        // compare and no warning fires there either -- correctly, since
        // the pin was never written anywhere.
        if args.chunk_set_id.is_some() {
            warn_pinned_chunk_set_id_mismatch(chunk_set_id_comparison(&strings, &card));
        }

        minted.push(MintedCard {
            fingerprint: fp,
            path,
            xpub,
            wallet_ties: wallet_ties_json(&card),
            short_path: args.short_path.then_some(card.short_path),
            strings,
        });
    }

    // The network rule, after every other check and before the first output:
    // one mismatched key mints no card at all.
    let who = |i: usize| crate::cmd::coin_type::Who::Key {
        n: i + 1,
        of: minted.len(),
    };
    crate::cmd::coin_type::check(
        minted
            .iter()
            .enumerate()
            .map(|(i, c)| (who(i), c.fingerprint, &c.path, &c.xpub)),
        None,
        args.accept_coin_type_mismatch,
        args.json,
    )?;
    if args.path_exact {
        for (i, c) in minted.iter().enumerate() {
            let of = if minted.len() > 1 {
                format!("{}: ", who(i).name())
            } else {
                String::new()
            };
            crate::cmd::path_mark::warn_taken(&c.path, &of);
        }
    }

    // Each mk1 string is printed ONCE, on stdout (Brian 2026-11-22, reversing
    // D4): there is no stderr engraving card. `--group-size` groups stdout on
    // request, as `mt encode` and `mnemonic bundle` do; the default (0) is the
    // canonical, unbroken artifact `me sysw pack` reads. `--out` receives the
    // same bytes stdout would have carried, built once so the two cannot drift.
    let body = {
        let mut body = String::new();
        for card in &minted {
            for s in &card.strings {
                body.push_str(&crate::format::render_grouped(
                    s,
                    args.group_size as usize,
                    args.separator,
                ));
                body.push('\n');
            }
        }
        body
    };
    let json_doc = if args.json {
        Some(if key_source.is_some() {
            json_batch(&minted)?
        } else {
            json_single(&minted[0])?
        })
    } else {
        None
    };

    // SPEC §6b: stdout is used when --out is not given; with --out the strings go to the file, and with --json the JSON also goes to stdout (T7).
    match &args.out_file {
        Some(path) => {
            // `/dev/stdout` when stdout cannot be written: descriptor 1 is then
            // the `/dev/null` that took its place (`out::read_only`), and the
            // card would be lost with exit 0. `main` prints the error and adds 32.
            if crate::stdio_contract::stdio_alias_of(std::path::Path::new(path)) == Some(1)
                && crate::out::read_only()
            {
                return Ok(crate::exit::OK);
            }
            let before = file_state(path);
            // D11: decided before the write, and only for a name that is not a
            // standard stream.
            let replaces = matches!(before, FileState::Regular(_))
                && crate::stdio_contract::stdio_alias_of(std::path::Path::new(path)).is_none();
            if let Err(e) =
                mnemonic_io_lib::write::write_private(std::path::Path::new(path), body.as_bytes())
            {
                // R3: one line on stderr, exit 32 (IO), nothing on stdout in either mode.
                let after = file_state(path);
                let state = match (&before, &after) {
                    (FileState::Regular(b), FileState::Regular(a)) if b == a => {
                        ". It is unchanged.".to_string()
                    }
                    (FileState::Absent, FileState::Absent) => ". Nothing was written.".to_string(),
                    _ => String::new(),
                };
                crate::out::stderr_write(format_args!(
                    "mk: cannot write the output: the --out file: {e}{state}\n"
                ));
                return Ok(crate::exit::IO);
            }
            // FIX_stdio_contract D11/D12 (§6j J8): the write replaced an
            // existing regular file (a symlink to one counts; a standard-stream
            // name never does). Printed right after the write, before the JSON
            // document, the `card i of n` lines and the watch-only note.
            if replaces {
                match crate::stdio_contract::shell_word(std::path::Path::new(path)) {
                    Some(w) => eprintln!("mk: replaced {w}"),
                    None => eprintln!("mk: replaced the --out file"),
                }
            }
            if let Some(doc) = &json_doc {
                print!("{doc}");
            }
        }
        None => match &json_doc {
            Some(doc) => print!("{doc}"),
            None => print!("{body}"),
        },
    }

    // F-311: cards of one key file can share a chunk-set id, so the card
    // boundary is not recoverable from the strings. (The same record twice is
    // now refused, FIX_mk_fe_keyed_policy 2.2.) With two or more cards, stderr
    // names each card's line range. `--json` carries the cards as separate objects.
    if !args.json && minted.len() > 1 {
        let mut first = 1usize;
        for (i, card) in minted.iter().enumerate() {
            let last = first + card.strings.len() - 1;
            eprintln!("card {} of {}: lines {first}-{last}", i + 1, minted.len());
            first = last + 1;
        }
    }
    if let Some(note) = given_note(&policies, &minted) {
        eprintln!("{note}");
    }
    eprintln!("{}", wallet_note(&ties, minted.len()));
    for note in short_path_notes(&minted) {
        eprintln!("{note}");
    }
    crate::output_advisory::emit_output_class_advisory(
        crate::output_advisory::OutputClass::WatchOnly,
        &mut std::io::stderr(),
    );
    Ok(0)
}

/// (dev, ino, len, mtime) on Unix, (len, mtime) elsewhere.
#[cfg(unix)]
type FileId = (u64, u64, u64, i64, i64);
#[cfg(not(unix))]
type FileId = (u64, Option<std::time::SystemTime>);

/// What `--out` was before a write, for R3's state sentence: a regular file
/// keeps its identity, an absent path is `Absent`, anything else `Other`.
#[derive(PartialEq, Debug)]
enum FileState {
    Regular(FileId),
    Absent,
    Other,
}

/// `std::fs::metadata` (symlinks followed): (dev, ino, len, mtime) on Unix,
/// (len, mtime) elsewhere (std has no stable file id on Windows).
fn file_state(path: &str) -> FileState {
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                FileState::Regular((m.dev(), m.ino(), m.len(), m.mtime(), m.mtime_nsec()))
            }
            #[cfg(not(unix))]
            {
                FileState::Regular((m.len(), m.modified().ok()))
            }
        }
        Ok(_) => FileState::Other,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => FileState::Absent,
        Err(_) => FileState::Other,
    }
}

/// FIX_bh1119_mk_out_writes R2, R4: refuse an output that is one of the inputs.
/// Returns `Ok(Some(8))` (REFUSED: a different destination waives it) after
/// printing X2 on stderr (stdout is an input, so
/// no envelope may go there), `Err` for X1 and X3 (the usual error, an envelope
/// on stdout in `--json` mode), `Ok(None)` when nothing matches.
fn refuse_output_that_is_an_input(args: &EncodeArgs) -> Result<Option<u8>> {
    use mnemonic_io_lib::write::Endpoint;
    use std::path::Path;

    // Inputs in this order: --in, --keys, then every --from-md1-set.
    let mut inputs: Vec<Endpoint<'_>> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for (flag, v) in [("--in", &args.in_file), ("--keys", &args.keys)] {
        if let Some(p) = v {
            if p == "-" {
                inputs.push(Endpoint::Stdin);
                names.push(format!("standard input ({flag} -)"));
            } else {
                inputs.push(Endpoint::Path(Path::new(p)));
                names.push(format!("the {flag} file"));
            }
        }
    }
    let n_sets = args.from_md1_set.len();
    for (k, p) in args.from_md1_set.iter().enumerate() {
        if p == "-" {
            inputs.push(Endpoint::Stdin);
            names.push("standard input (--from-md1-set -)".to_string());
        } else {
            inputs.push(Endpoint::Path(Path::new(p)));
            names.push(format!("the --from-md1-set {}", md1_set_name(k, n_sets)));
        }
    }

    // R4: stdout is an output when --out is absent, or with --json.
    if args.out_file.is_none() || args.json {
        if let Some(i) = same_file(Endpoint::Stdout, &inputs) {
            crate::out::stderr_write(format_args!(
                "error: standard output is the same file as {}, so the card would go into the file mk reads its input from. A > redirect empties that file before mk starts, so check that it still holds what you expect. Write to a new name.\n",
                names[i]
            ));
            return Ok(Some(crate::exit::REFUSED));
        }
    }
    if let Some(out) = &args.out_file {
        // R2: --out names an input. FIX_stdio_contract D10 (§6j J8): `-` is
        // never the same file as an --out path, so a stdin input is left out
        // unless --out names a standard stream (`/dev/stdin`, `/dev/fd/0`).
        let out_is_stream = crate::stdio_contract::stdio_alias_of(Path::new(out)).is_some();
        let candidates: Vec<(usize, Endpoint<'_>)> = inputs
            .iter()
            .copied()
            .enumerate()
            .filter(|(_, e)| out_is_stream || !matches!(e, Endpoint::Stdin))
            .collect();
        let eps: Vec<Endpoint<'_>> = candidates.iter().map(|(_, e)| *e).collect();
        if let Some(j) = same_file(Endpoint::Path(Path::new(out)), &eps) {
            let i = candidates[j].0;
            return Err(CliError::Refused(format!(
                "the --out file is the same file as {}, so writing the card would replace the input mk is reading. Write to a new name.",
                names[i]
            )));
        }
        // X3: --json with stdout redirected into the --out file.
        if args.json && same_file(Endpoint::Stdout, &[Endpoint::Path(Path::new(out))]).is_some() {
            return Err(CliError::Refused(                "the --out file and standard output are the same file (the same path, a symlink or a hard link), so what mk prints on stdout would go into the file it writes. A > redirect empties that file before mk starts, so check that it still holds what you expect. Write to a new name."
            .to_string()));
        }
    }
    Ok(None)
}

/// Each `--from-md1-set -`, as the refusal of two stdin places names it.
pub(crate) fn md1_set_stdin_places(files: &[String]) -> Vec<String> {
    let stdin = files.iter().enumerate().filter(|(_, p)| *p == "-");
    stdin
        .map(|(k, _)| {
            if files.len() == 1 {
                "--from-md1-set".to_string()
            } else {
                format!(
                    "the {} --from-md1-set",
                    crate::stdio_contract::ordinal(k + 1)
                )
            }
        })
        .collect()
}

/// How a message names the `k`th (from 0) of `n` `--from-md1-set` files
/// (MKE-W2): `file`, or `file 2` when more than one is given.
fn md1_set_name(k: usize, n: usize) -> String {
    if n == 1 {
        "file".to_string()
    } else {
        format!("file {}", k + 1)
    }
}

/// Render a path as `m` then `/<index>` per component, `'` after a hardened one.
pub(crate) fn fmt_origin_path(components: &[(bool, u32)]) -> String {
    let mut out = String::from("m");
    for (hardened, value) in components {
        out.push_str(&format!("/{value}{}", if *hardened { "'" } else { "" }));
    }
    out
}

/// FIX_mk_fe_keyed_policy 2.1: the card's origin against the keyed slots of one
/// policy that hold the card's key. Order: repeated key (c), path (a), master
/// fingerprint (b). A missing fingerprint on either side is not compared.
fn check_card_against_slots(
    policy: &crate::cmd::Md1Card,
    fp: &Option<Fingerprint2>,
    path: &DerivationPath2,
    xpub: &Xpub2,
    ident: &[u8; 65],
) -> Result<()> {
    let slots: Vec<&crate::cmd::KeyedSlot> =
        policy.keyed.iter().filter(|s| &s.key == ident).collect();
    let policy_name = policy.name();
    match slots.as_slice() {
        [] => Ok(()),
        [slot] => {
            let card_path: Vec<(bool, u32)> = path
                .into_iter()
                .map(|c| match c {
                    bitcoin::bip32::ChildNumber::Normal { index } => (false, *index),
                    bitcoin::bip32::ChildNumber::Hardened { index } => (true, *index),
                })
                .collect();
            let n = slot.idx;
            if card_path != slot.origin {
                let (policy_path, card_decl) =
                    (fmt_origin_path(&slot.origin), fmt_origin_path(&card_path));
                // The card does not match its own policy (spec §3 test 4): NO.
                return Err(CliError::Mismatch(if slot.standard_filled {
                    format!(
                        "xpub {xpub} is @{n} of the {policy_name}, which \
                         states no origin path for it, so its policy id uses the standard \
                         origin path for its template, {policy_path}; the card declares \
                         {card_decl}. A card whose origin contradicts its own policy is \
                         refused; no card was minted. If {card_decl} is this key's origin, \
                         re-encode the md1 with the keys' real origins (md encode --path, or \
                         the origin in the template) and mint against the new md1."
                    )
                } else {
                    format!(
                        "xpub {xpub} is @{n} of the {policy_name}, whose \
                         origin path for it is {policy_path}; the card declares {card_decl}. \
                         A card whose origin contradicts its own policy is refused; no card \
                         was minted."
                    )
                }));
            }
            if let (Some(pfp), Some(cfp)) = (slot.fingerprint, fp) {
                if pfp != cfp.to_bytes() {
                    return Err(CliError::Mismatch(format!(
                        "xpub {xpub} is @{n} of the {policy_name}, whose \
                         master fingerprint for it is {}; the card declares {}. A card whose \
                         origin contradicts its own policy is refused; no card was minted.",
                        hex::encode(pfp),
                        fmt_fingerprint(cfp),
                    )));
                }
            }
            Ok(())
        }
        many => {
            let list = many
                .iter()
                .map(|s| format!("@{}", s.idx))
                .collect::<Vec<_>>()
                .join(", ");
            // A BIP-388 distinctness violation is an invalid input (spec §3).
            Err(CliError::Invalid(format!(
                "the {policy_name} holds xpub {xpub} at {list}; BIP 388 \
                 requires the keys of a policy to be pairwise distinct, so the policy is \
                 refused and no card was minted."
            )))
        }
    }
}

/// What `mk` took as given: without a policy card the path and the fingerprint,
/// with one the fingerprint that no policy card holds. A key at depth 0 or 1
/// proves both, so it is left out.
fn given_note(policies: &[crate::cmd::Md1Card], cards: &[MintedCard]) -> Option<String> {
    let deep: Vec<&MintedCard> = cards.iter().filter(|c| c.path.len() > 1).collect();
    if policies.is_empty() {
        return match (deep.first()?, cards.len()) {
            (card, 1) => {
                let path = crate::cmd::path_mark::h_path(&card.path);
                Some(match &card.fingerprint {
                    Some(fp) => format!(
                        "note: mk cannot tell whether the path {path} and the fingerprint {} \
                         belong to this key, and took them as given. Compare both with what the \
                         wallet shows.",
                        fmt_fingerprint(fp)
                    ),
                    None => format!(
                        "note: mk cannot tell whether the path {path} belongs to this key, and \
                         took it as given. Compare it with what the wallet shows."
                    ),
                })
            }
            _ => Some(
                "note: mk cannot tell whether the paths and the fingerprints belong to these \
                 keys, and took them as the key records give them. Compare them with what the \
                 wallet shows for each key."
                    .to_string(),
            ),
        };
    }
    let given: Vec<String> = deep
        .iter()
        .filter(|c| !policies.iter().any(|p| p.fingerprint_of(&c.xpub).is_some()))
        .filter_map(|c| c.fingerprint.as_ref().map(fmt_fingerprint))
        .collect();
    match given.as_slice() {
        [] => None,
        [fp] => Some(format!(
            "note: the fingerprint {fp} was taken as given: no policy card given here holds one \
             for its key. Compare it with what the wallet shows."
        )),
        fps => Some(format!(
            "note: the fingerprints {} were taken as given: no policy card given here holds one \
             for their keys. Compare each with what the wallet shows for its key.",
            fps.join(", ")
        )),
    }
}

/// What the cards of one run name (M8, M9), in the singular or the plural.
fn wallet_note(ties: &BTreeSet<[u8; 4]>, cards: usize) -> String {
    let who = if cards == 1 {
        "the card names".to_string()
    } else {
        format!("the {cards} key cards name")
    };
    match ties.len() {
        0 if cards == 1 => format!(
            "note: {who} no wallet. Nothing on it will show if it is mixed up with a card of \
             another wallet of the same kind."
        ),
        0 => format!(
            "note: {who} no wallet. Nothing on them will show if one is mixed up with a card of \
             another wallet of the same kind."
        ),
        1 => format!("note: {who} wallet {}", fmt_ties(ties)),
        _ => format!("note: {who} wallets {}", fmt_ties(ties)),
    }
}

/// What `--short-path` did, nothing without the flag: a line for each key whose
/// card it did not change, in input order, then one on the cards in the short
/// form.
fn short_path_notes(cards: &[MintedCard]) -> Vec<String> {
    let of = cards.len();
    let mut notes = Vec::new();
    for (i, card) in cards.iter().enumerate() {
        if card.short_path != Some(false) {
            continue;
        }
        let path = crate::cmd::path_mark::h_path(&card.path);
        let why = if lookup_path(&card.path).is_some() {
            "is one byte on the card already"
        } else {
            "has no short form"
        };
        notes.push(match of {
            1 => format!("note: --short-path changed nothing: the path {path} {why}."),
            _ => format!(
                "note: --short-path changed nothing for key {} of {of}: its path {path} {why}.",
                i + 1
            ),
        });
    }
    let short = cards.iter().filter(|c| c.short_path == Some(true)).count();
    let which = match short {
        0 => return notes,
        1 if of == 1 => "the card has its path".to_string(),
        1 => format!("1 of the {of} key cards has its path"),
        k if k == of => format!("the {of} key cards have their paths"),
        k => format!("{k} of the {of} key cards have their paths"),
    };
    let (them, read) = if short == 1 {
        (
            "the card",
            "Read the card with each program you will use before you rely on it.",
        )
    } else {
        (
            "them",
            "Read the cards with each program you will use before you rely on them.",
        )
    };
    notes.push(format!(
        "note: {which} in the short form. A program that does not know this form refuses {them} \
         (\"invalid path indicator byte\"). {read}"
    ));
    notes
}

/// The md1 strings of every `--from-md1-set` file, in the order given.
pub(crate) fn read_md1_sets(files: &[String]) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for (k, path) in files.iter().enumerate() {
        let name = if path == "-" {
            "stdin".to_string()
        } else {
            md1_set_name(k, files.len())
        };
        out.extend(read_md1_set(path, &name)?);
    }
    Ok(out)
}

/// Read the md1 strings out of a `--from-md1-set` file.
///
/// **Every line that is not an md1 string is skipped**, which is what makes this
/// flag independent of which era wrote the file: today `md encode` prints a
/// `chunk-set-id: 0x…` header on stdout ahead of the artifact, and after SPEC
/// §6a that header is on stderr. Blank lines, `#` comments and an operator's own
/// annotations are skipped for the same reason. Display separators are stripped
/// first, so a grouped file and an unbroken file bind identically -- measured on
/// a real four-chunk set, byte-identical mk1 out.
///
/// **A file with NO md1 string in it is refused**, naming the file. Skipping is
/// what makes the flag tolerant; unguarded, it is also what would let a mistyped
/// path to a README name no wallet and then fail with a message about flags the
/// operator did supply -- or mint with a `--tie` they also passed, silently
/// dropping the wallet they meant to name.
///
/// Input encoding (B1, FIX_mk_fa_line_readers): a leading UTF-8 BOM is removed
/// and CRLF is a line end; any other CR, any other line-break character, and
/// any U+FEFF after the first character, is refused naming its line, before any
/// line is skipped. `name` is [`md1_set_name`]: a path is argument text, so a
/// message never prints it (MKE-W2).
fn read_md1_set(path: &str, name: &str) -> Result<Vec<String>> {
    let buf = if path == "-" {
        crate::stdio_contract::stdin_hint("the md1 strings, one per line,", "--from-md1-set");
        let mut s = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut s)
            .map_err(|e| CliError::reading("the --from-md1-set stdin", &e))?;
        s
    } else {
        std::fs::read_to_string(path)
            .map_err(|e| CliError::reading(&format!("the --from-md1-set {name}"), &e))?
    };
    let buf = buf.strip_prefix('\u{feff}').unwrap_or(&buf);
    crate::keyfile::refuse_line_encoding(buf, |line, o| match o {
        crate::keyfile::LineOffence::BareCr => format!(
            "--from-md1-set {name}:{line}: this line holds a carriage return (CR) with no line \
             feed (LF) after it, so the text after the CR would be read as part of line {line} \
             and an md1 string after it could be skipped. Convert the file to LF or CRLF line \
             endings."
        ),
        crate::keyfile::LineOffence::StrayBom => {
            format!("--from-md1-set {name}:{line}: {}", crate::keyfile::BOM_TEXT)
        }
        crate::keyfile::LineOffence::Break(what) => format!(
            "--from-md1-set {name}:{line}: this line holds a {what}, a line break this reader \
             does not split lines on, so the text after it would be read as part of line {line} \
             and an md1 string after it could be skipped. Replace it with an ordinary line end \
             (LF or CRLF)."
        ),
    })?;
    let mut out = Vec::new();
    for line in buf.lines() {
        let s = crate::format::strip_display_separators(line);
        if s.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("md1")) {
            out.push(s);
        }
    }
    if out.is_empty() {
        return Err(CliError::Invalid(format!(
            "--from-md1-set {name}: no md1 strings found (every line that does not start \
             with `md1` is skipped, so check the path and that the file holds `md encode` \
             output)"
        )));
    }
    Ok(out)
}

/// Parse `--chunk-set-id`: hex, `0x` prefix optional, and it must FIT.
///
/// A value over 20 bits is refused here rather than masked. Silently truncating
/// would emit a card under an id the caller did not ask for, and the caller's
/// whole reason for pinning is that the exact value matters.
fn parse_chunk_set_id(s: &str) -> Result<u32> {
    let v = u32::from_str_radix(crate::cmd::strip_0x(s), 16).map_err(|_| {
        CliError::Invalid(
            "--chunk-set-id: invalid hex (not echoed); give at most 5 hex characters".into(),
        )
    })?;
    if v > MAX_CHUNK_SET_ID {
        return Err(CliError::Invalid(format!(
            "--chunk-set-id: the value (not echoed) exceeds the 20-bit field (max 0x{MAX_CHUNK_SET_ID:05x})"
        )));
    }
    Ok(v)
}

/// SPEC contract 5: the `mk encode --chunk-set-id` mint-time warning.
/// `comparison` is `None` when there is nothing to compare (single-string
/// output, where the pin was silently ignored) or when `declared == derived`
/// (the pin happens to equal what would have been derived anyway -- not a
/// mismatch).
///
/// Every card that a bundle makes has the derived id, so a pin that differs is
/// never one of those. The last sentence is there because a person copied
/// `ef21f` for `ef12f` while this text was tried (W14).
fn warn_pinned_chunk_set_id_mismatch(comparison: Option<(u32, u32)>) {
    if let Some((declared, derived)) = comparison {
        if declared != derived {
            eprintln!(
                "warning: --chunk-set-id pins {declared:05x} in place of the content-derived \
                 id {derived:05x}. mk warns of it each time it reads the card. This is for test \
                 fixtures, not for a plate. For a plate, leave --chunk-set-id out: mk then \
                 derives the id from the content, as mnemonic bundle does for its cards. Do not \
                 type the derived id into the flag: one wrong character makes a card that mk \
                 warns of."
            );
        }
    }
}

/// JSON for `--keys`: a `cards` array whose entries are exactly the object
/// single-card `--json` emits. Additive, so a consumer of the single form can
/// read a batch entry without changes.
fn json_batch(minted: &[MintedCard]) -> Result<String> {
    let cards: Vec<_> = minted.iter().map(card_json).collect();
    let envelope = json!({
        "schema_version": 1,
        "card_count": cards.len(),
        "cards": cards,
    });
    let s = serde_json::to_string(&envelope)
        .map_err(|e| CliError::Internal(format!("json serialization: {e}")))?;
    Ok(format!("{s}\n"))
}

/// The per-card JSON object, shared by the single and batch emitters.
///
/// Carries the card's ORIGIN as well as its strings. Without it the batch hands
/// back N interchangeable blocks whose only link to the input records is
/// position -- so a consumer captioning plates has no choice but to assume card
/// order still matches file order. That assumption is exactly the one this
/// project already has an incident for: 30 plates captioned with the wrong
/// cosigner. Naming each card lets a consumer JOIN on identity instead of
/// counting (R2/I + R3/I, 2026-08-21).
fn card_json(card: &MintedCard) -> serde_json::Value {
    let variant = set_code_variant(&card.strings);
    let mut object = json!({
        "mk1_strings": card.strings,
        "chunk_count": card.strings.len(),
        "code_variant": variant,
        "origin_fingerprint": card.fingerprint.as_ref().map(fmt_fingerprint),
        "origin_path": card.path.to_string(),
        "wallet_ties": card.wallet_ties,
    });
    // Only with `--short-path`: without it the object is as before the flag.
    if let Some(short_path) = card.short_path {
        object["short_path"] = json!(short_path);
    }
    object
}

/// One minted card: the strings, plus the origin they were minted for.
pub struct MintedCard {
    pub fingerprint: Option<Fingerprint2>,
    pub path: DerivationPath2,
    pub xpub: Xpub2,
    /// As `mk decode --json` gives them: empty when the card names no wallet.
    pub wallet_ties: Vec<String>,
    /// Whether the card is in the short form; `None` without `--short-path`.
    pub short_path: Option<bool>,
    pub strings: Vec<String>,
}

fn json_single(card: &MintedCard) -> Result<String> {
    let mut envelope = card_json(card);
    envelope["schema_version"] = json!(1);
    let s = serde_json::to_string(&envelope)
        .map_err(|e| CliError::Internal(format!("json serialization: {e}")))?;
    Ok(format!("{s}\n"))
}

// Use the open descriptor for aliases. On macOS /dev/fd/N can stat as
// a device even when the descriptor refers to a regular file.
fn same_file(
    out: mnemonic_io_lib::write::Endpoint<'_>,
    inputs: &[mnemonic_io_lib::write::Endpoint<'_>],
) -> Option<usize> {
    use mnemonic_io_lib::write::same_file as by_path;
    #[cfg(not(unix))]
    {
        by_path(out, inputs)
    }
    #[cfg(unix)]
    {
        use mnemonic_io_lib::write::Endpoint;
        use std::os::fd::{FromRawFd, OwnedFd};
        use std::os::unix::fs::MetadataExt;
        fn alias(e: Endpoint<'_>) -> Option<i32> {
            match e {
                Endpoint::Path(p) => crate::stdio_contract::stdio_alias_of(p),
                _ => None,
            }
        }
        fn regular(e: Endpoint<'_>) -> Option<(u64, u64)> {
            let fd = match e {
                Endpoint::Path(p) => match crate::stdio_contract::stdio_alias_of(p) {
                    Some(fd) => fd,
                    None => {
                        let m = std::fs::metadata(p).ok()?;
                        return m.is_file().then(|| (m.dev(), m.ino()));
                    }
                },
                Endpoint::Stdin => 0,
                Endpoint::Stdout => 1,
            };
            // SAFETY: F_DUPFD_CLOEXEC takes an integer minimum fd. An invalid
            // descriptor returns -1 and is never wrapped as an OwnedFd.
            let dup = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 3) };
            if dup < 0 {
                return None;
            }
            // SAFETY: fcntl returned a fresh descriptor owned by this call.
            let file = std::fs::File::from(unsafe { OwnedFd::from_raw_fd(dup) });
            let m = file.metadata().ok()?;
            m.is_file().then(|| (m.dev(), m.ino()))
        }
        let is_alias = alias(out).is_some();
        inputs.iter().position(|&input| {
            if is_alias || alias(input).is_some() {
                regular(out).is_some_and(|id| regular(input) == Some(id))
            } else {
                by_path(out, &[input]).is_some()
            }
        })
    }
}
