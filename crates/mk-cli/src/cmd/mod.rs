//! Subcommand handlers for `mk-cli`. Each module is independent and consumes
//! the foundation modules + the `mk-codec` and `md-codec` libraries.

pub mod address;
pub mod coin_type;
pub mod decode;
pub mod derive;
pub mod derive_support;
pub mod encode;
pub mod gen_man;
pub mod gui_schema;
pub mod inspect;
pub mod path_mark;
pub mod repair;
pub mod vectors;
pub mod verify;

use std::str::FromStr;

use bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};

use crate::error::{CliError, Result};

/// `s` without a leading `0x`, which every hex flag takes.
pub fn strip_0x(s: &str) -> &str {
    s.strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s)
}

/// Four bytes given as 8 hex characters, `0x` optional. The refusals show no
/// character of the value: what is typed in the wrong place may be a secret.
fn parse_hex_4(flag: &str, s: &str) -> Result<[u8; 4]> {
    let bytes = hex::decode(strip_0x(s)).map_err(|_| {
        CliError::Invalid(format!(
            "{flag}: invalid hex (not echoed); give 8 hex characters"
        ))
    })?;
    let n = bytes.len();
    bytes.try_into().map_err(|_| {
        CliError::Invalid(format!(
            "{flag}: expected 4 bytes (8 hex chars), got {n} bytes"
        ))
    })
}

/// Parse a `--tie` value: 8 hex chars.
pub fn parse_tie_hex(s: &str) -> Result<[u8; 4]> {
    parse_hex_4("--tie", s)
}

/// Parse `--origin-fingerprint` 8-hex-chars → `Fingerprint`.
pub fn parse_fingerprint(s: &str) -> Result<Fingerprint> {
    parse_hex_4("--origin-fingerprint", s).map(Fingerprint::from)
}

/// Parse `--origin-path` (e.g., `m/48'/0'/0'/2'`) → `DerivationPath`.
pub fn parse_derivation_path(s: &str) -> Result<DerivationPath> {
    DerivationPath::from_str(s).map_err(|_| {
        CliError::Invalid(
            "--origin-path: invalid derivation path (not echoed); write it as m/84h/0h/0h".into(),
        )
    })
}

/// The string-layer header of one mk1 string, read as `mk_codec::decode` reads
/// it: checksum, header, and the bits left over.
fn mk1_header(s: &str) -> mk_codec::Result<mk_codec::string_layer::StringLayerHeader> {
    use mk_codec::string_layer::{StringLayerHeader, bch, decode_string};
    let decoded = decode_string(s)?;
    let (header, consumed) = StringLayerHeader::from_5bit_symbols(decoded.data())?;
    bch::five_bit_to_bytes(&decoded.data()[consumed..])
        .ok_or(mk_codec::Error::MalformedPayloadPadding)?;
    Ok(header)
}

/// Decode the strings of one card. A refusal names the string that is at fault
/// and says when a string is missing, stands there twice or is of another card.
pub fn decode_card(strings: &[String]) -> Result<mk_codec::KeyCard> {
    let refs: Vec<&str> = strings.iter().map(String::as_str).collect();
    mk_codec::decode(&refs).map_err(|e| match why_unread(strings, &e) {
        Some(message) => CliError::Unread {
            kind: e.name(),
            message,
            note: codec_note(&e),
        },
        None => CliError::Codec(e),
    })
}

/// `string 3 of 4, in the order given: `, or nothing for one string alone.
pub fn string_n_of(i: usize, n: usize) -> String {
    if n < 2 {
        String::new()
    } else {
        format!("string {} of {n}, in the order given: ", i + 1)
    }
}

/// `string 2` or `strings 1, 2 and 3`.
fn numbered(numbers: &[usize]) -> String {
    let text: Vec<String> = numbers.iter().map(usize::to_string).collect();
    match text.as_slice() {
        [one] => format!("string {one}"),
        [first @ .., last] => format!("strings {} and {last}", first.join(", ")),
        [] => String::new(),
    }
}

/// What `e` means for the strings that were given, or `None` when the codec's
/// own sentence says it.
fn why_unread(strings: &[String], e: &mk_codec::Error) -> Option<String> {
    use mk_codec::string_layer::StringLayerHeader::Chunked;
    let read: Vec<_> = strings.iter().map(|s| mk1_header(s)).collect();
    let own = codec_message(e);
    let at_fault = |r: &mk_codec::Result<_>| r.as_ref().is_err_and(|o| codec_message(o) == own);
    if let Some(i) = read.iter().position(at_fault) {
        // A card of another version: each string says the same, and none is wrong.
        let number = if read.iter().all(at_fault) {
            String::new()
        } else {
            string_n_of(i, read.len())
        };
        return Some(format!("{number}{own}"));
    }

    /// A string: its place in the order given, and its index on the card.
    type Place = (usize, u8);
    // Each chunk-set id with its total and its strings.
    let mut cards: Vec<(u32, u8, Vec<Place>)> = Vec::new();
    for (i, header) in read.iter().enumerate() {
        let Ok(Chunked {
            chunk_set_id,
            total_chunks,
            chunk_index,
            ..
        }) = header
        else {
            return None;
        };
        match cards.iter_mut().find(|(id, ..)| id == chunk_set_id) {
            Some((_, total, of)) if total == total_chunks => of.push((i, *chunk_index)),
            Some(_) => return None,
            None => cards.push((*chunk_set_id, *total_chunks, vec![(i, *chunk_index)])),
        }
    }
    let [(_, total, of)] = cards.as_slice() else {
        const LISTED: usize = 4;
        let mut list: Vec<String> = cards
            .iter()
            .take(LISTED)
            .map(|(id, _, of)| {
                let places: Vec<usize> = of.iter().map(|(i, _)| i + 1).collect();
                format!("card {id:05x} has {}", numbered(&places))
            })
            .collect();
        if cards.len() > LISTED {
            list.push(format!("and {} more", cards.len() - LISTED));
        }
        return Some(format!(
            "these are strings of {} cards, and mk reads one card at a time. Counted in the \
             order given, {}. Give the strings of one card.",
            cards.len(),
            list.join(", "),
        ));
    };
    if !matches!(e, mk_codec::Error::ChunkedHeaderMalformed(_)) {
        return None;
    }
    let times = |index: u8| of.iter().filter(|(_, at)| *at == index).count();
    let which = |keep: fn(usize) -> bool| -> Vec<usize> {
        (0..*total)
            .filter(|index| keep(times(*index)))
            .map(|index| index as usize + 1)
            .collect()
    };
    let (missing, twice) = (which(|n| n == 0), which(|n| n > 1));
    let was = |numbers: &[usize]| if numbers.len() == 1 { "was" } else { "were" };
    let given_twice = format!("{} {} given twice", numbered(&twice), was(&twice));
    let card = format!("this card has {total} strings, and");
    match (missing.is_empty(), twice.is_empty()) {
        (true, true) => None, // the content is at fault, e.g. an empty string
        (true, false) => Some(format!("{card} {given_twice}")),
        (false, _) => {
            let what = if missing.len() == 1 {
                "a string is"
            } else {
                "strings are"
            };
            let more = if twice.is_empty() {
                String::new()
            } else {
                format!("; {given_twice}")
            };
            Some(format!(
                "{what} missing: {card} {} {} not given{more}",
                numbered(&missing),
                was(&missing),
            ))
        }
    }
}

/// What `mk encode` and `mk verify` say of the flag that the wallet tie replaced.
pub(crate) const POLICY_ID_STUB_GONE: &str = "--policy-id-stub is gone since mk 0.24.0. A card now \
     names a wallet by its tie, which is another value: do not give the old one to --tie. Give the \
     policy card that holds every key with --from-md1 or --from-md1-set";

/// The line that goes with a refusal by the version rule ([`CliError::note`]).
/// It is said on the version alone, before the strings are put together, so it
/// must not call the card good: one string of two gets it as well.
pub fn codec_note(e: &mk_codec::Error) -> Option<&'static str> {
    match e {
        mk_codec::Error::UnsupportedVersion(0) => Some(
            "note: cards made before mk 0.24.0 have version 0. That is no fault: mk 0.23.0 reads \
             them, and says whether this card is whole. Download it from \
             https://github.com/bg002h/mnemonic-key/releases/tag/mk-cli-v0.23.0",
        ),
        mk_codec::Error::ReservedBitsSet => {
            Some("note: the card may come from a newer mk than this one.")
        }
        _ => None,
    }
}

/// Leave other codec diagnostics alone, including repair's own wording.
fn key_rule_message(e: &mk_codec::Error) -> String {
    match e {
        mk_codec::Error::MasterParentFingerprintNonzero { .. }
        | mk_codec::Error::MasterFingerprintMismatch { .. }
        | mk_codec::Error::OriginParentFingerprintMismatch { .. } => format!(
            "{e}. mk cannot write a version 1 card with this conflict. Check the public \
             key, path and master fingerprint in the original wallet before making the card again"
        ),
        _ => e.to_string(),
    }
}

/// The codec's sentence as `mk` prints it.
pub fn codec_message(e: &mk_codec::Error) -> String {
    match e {
        // MKE-W4: the codec's HRP error carries the text before the last `1` (a
        // whole phrase, when it has none); it is not echoed.
        mk_codec::Error::InvalidHrp(_) => {
            "invalid HRP (not echoed); an mk1 string starts with mk1".to_string()
        }
        // The blanks, commas and hyphens of a grouped string were taken out before.
        mk_codec::Error::InvalidChar { .. } => format!("{e} without blanks, hyphens or commas"),
        e => key_rule_message(e),
    }
}

/// The 20-bit chunk-set id of `s`, or `None` when `s` is a complete
/// single-string md1 rather than one chunk of a set.
///
/// Reads the wire header directly instead of inferring from a failed decode:
/// a chunk's header opens with `[version:5][chunked:1]`, and
/// `ChunkHeader::read` refuses anything whose chunked-flag is clear. A string
/// that is not a chunk therefore returns `None` here without being decoded,
/// and a malformed string returns `None` too -- it is passed through to the
/// codec so the real error text reaches the operator, rather than being
/// reported as a grouping failure.
fn md1_chunk_set_id(s: &str) -> Option<u32> {
    let (bytes, _bit_len) = md_codec::codex32::unwrap_string(s).ok()?;
    let mut r = md_codec::bitstream::BitReader::new(&bytes);
    md_codec::ChunkHeader::read(&mut r)
        .ok()
        .map(|h| h.chunk_set_id)
}

/// The chunk-set id declared on the wire header of a CHUNKED mk1 set, or
/// `None` for single-string (unchunked) input -- there is nothing to compare
/// there.
///
/// Reads only the FIRST string's string-layer header: `strings` has already
/// decoded cleanly via `mk_codec::decode`, whose `reassemble_from_chunks`
/// already proved every chunk agrees on `chunk_set_id`
/// (`Error::ChunkSetIdMismatch` otherwise per SPEC §4 rule 12), so reading
/// one chunk's header is sufficient -- this is not a shortcut that skips
/// that check, only a re-read of a value the codec already verified.
fn declared_chunk_set_id(strings: &[String]) -> Option<u32> {
    let first = strings.first()?;
    let decoded = mk_codec::string_layer::decode_string(first).ok()?;
    let (header, _consumed) =
        mk_codec::string_layer::StringLayerHeader::from_5bit_symbols(decoded.data()).ok()?;
    match header {
        mk_codec::string_layer::StringLayerHeader::Chunked { chunk_set_id, .. } => {
            Some(chunk_set_id)
        }
        // `StringLayerHeader` is `#[non_exhaustive]`; `SingleString` and any
        // future variant alike carry no `chunk_set_id` to compare.
        _ => None,
    }
}

/// SPEC "The comparison": `derive_chunk_set_id(encode_bytecode(decoded_card))`
/// -- the canonical RE-ENCODE of the successfully decoded card, not the raw
/// reassembled bytes (a foreign encoder whose bytecode canonicalization
/// drifts stamps an id consistent with its own bytes; only the re-encode
/// route detects that drift -- SPEC "The comparison").
///
/// `mk_codec::derive_chunk_set_id` fully qualified: `md_codec` exports a
/// same-named function and this crate links both.
fn derived_chunk_set_id(card: &mk_codec::KeyCard) -> Option<u32> {
    let bytecode = card.canonical_payload_bytes().ok()?;
    Some(mk_codec::derive_chunk_set_id(&bytecode))
}

/// Compare the declared vs. content-derived `chunk_set_id` for a decoded
/// mk1 set (SPEC R2 / contracts 2-4). `None` for single-string input
/// (nothing declared to compare against). `Some((declared, derived))`
/// otherwise, REGARDLESS of whether they agree -- `mk verify --json`
/// reports the pair even on a match (contract 4), so callers decide what a
/// match vs. a mismatch means.
pub fn chunk_set_id_comparison(strings: &[String], card: &mk_codec::KeyCard) -> Option<(u32, u32)> {
    let declared = declared_chunk_set_id(strings)?;
    let derived = derived_chunk_set_id(card)?;
    Some((declared, derived))
}

/// The frozen R2 mismatch-warning content (SPEC contract 2 draft / R6 "same
/// warning everywhere"): byte-identical to the extension corpus's
/// `warning_text` for the pinned `12345`/`ef12f` row. `{:05x}`: exactly
/// five lowercase hex digits, zero-padded -- the rendering
/// `GroupId::Display` prints and `md --seat @i=` accepts (SPEC "Behavior
/// contracts, per surface").
pub fn chunk_set_id_mismatch_warning(declared: u32, derived: u32) -> String {
    format!(
        "warning: this key card's stamped chunk-set id ({declared:05x}) was not derived from \
         its content, which computes {derived:05x}. The card decodes fine, but diagnostics that \
         name plates by id will call it {declared:05x}. To fix it, re-mint: run mk encode again \
         without --chunk-set-id and the id is derived from the key data automatically."
    )
}

/// Emit the R2 stderr warning for a precomputed `chunk_set_id_comparison`
/// result. A no-op on a match or on `None` (single-string input, or a
/// re-encode that could not be computed).
///
/// Independently deletable per verb (P1 mutation gate): each call site
/// below is this one line, seated at that verb's own decode call, per
/// plan P1 -- NOT centralized in `read_mk1_strings`, which only reads
/// strings and never decodes.
pub fn warn_chunk_set_id_mismatch(comparison: Option<(u32, u32)>) {
    if let Some((declared, derived)) = comparison {
        if declared != derived {
            eprintln!("{}", chunk_set_id_mismatch_warning(declared, derived));
        }
    }
}

/// BCH `t = 4` per-chunk correction ceiling (SPEC-cited on
/// `mk_codec::string_layer::decode_string`'s own doc comment: "up to four
/// substitutions ... BCH(93, 80, 8) regular code and ... BCH(108, 93, 8)
/// long code"), named in [`warn_corrections_applied`]'s note so budget
/// consumption is legible against the real ceiling, not just "it decoded".
const BCH_CORRECTION_CEILING: usize = 4;

/// Plate number from the corrected header, independent of input order.
fn plate_index(header: &mk_codec::string_layer::StringLayerHeader) -> Option<usize> {
    use mk_codec::string_layer::StringLayerHeader;
    match header {
        StringLayerHeader::Chunked { chunk_index, .. } => Some(*chunk_index as usize),
        StringLayerHeader::SingleString { .. } => Some(0),
        _ => None,
    }
}

/// Per-chunk BCH correction counts for a decoded mk1 set (diagnostics
/// followup `mk-decode-silent-correction-reporting`, `design/FOLLOWUPS.md`):
/// `mk decode`/`mk verify` apply BCH error-correction silently today, so a
/// plate near its `t = 4` per-chunk budget passes as pristine with no
/// signal -- only `mk repair` names a correction. Returns one `(chunk
/// index, corrections_applied)` entry per input string whose count is
/// nonzero, in input order; empty when every chunk decoded clean.
///
/// Re-runs `mk_codec::string_layer::decode_string` on each RAW input
/// string. Cheap (the same string-layer decode `mk_codec::decode` already
/// performs internally) and gives per-chunk counts the aggregate decode
/// path (`KeyCard`) discards. `.ok()` mirrors `declared_chunk_set_id`
/// above: every string here already round-tripped through the SAME
/// decode inside the caller's successful `mk_codec::decode(&refs)` call,
/// so a `None` here is defensive, not expected.
pub fn correction_counts(strings: &[String]) -> Vec<(usize, usize)> {
    strings
        .iter()
        .filter_map(|s| {
            let decoded = mk_codec::string_layer::decode_string(s).ok()?;
            if decoded.corrections_applied == 0 {
                return None;
            }
            let (header, _) =
                mk_codec::string_layer::StringLayerHeader::from_5bit_symbols(decoded.data())
                    .ok()?;
            Some((plate_index(&header)?, decoded.corrections_applied))
        })
        .collect()
}

/// Set when a verb used a BCH-corrected card (exit-code spec R6).
static CORRECTION_USED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether this run used a BCH-corrected value: `main` then adds REPAIRED
/// (16) to the verb's code, whatever else it reports (spec R1, R6, decision
/// 5). Set only through [`warn_corrections_applied`], so the stderr note and
/// the bit cannot disagree (R5).
pub fn correction_used() -> bool {
    CORRECTION_USED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Emit the diagnostics-followup stderr note when ANY chunk in `counts`
/// required BCH correction. No-op on an empty slice (silent on clean
/// input). Non-fatal, additive: mirrors `warn_chunk_set_id_mismatch`'s own
/// placement and pattern -- one line at each read verb's own decode call,
/// independently deletable per verb (mutation gate: delete the call site).
pub fn warn_corrections_applied(counts: &[(usize, usize)]) {
    if counts.is_empty() {
        return;
    }
    CORRECTION_USED.store(true, std::sync::atomic::Ordering::Relaxed);
    let breakdown = counts
        .iter()
        .map(|(i, n)| format!("{n} in string {} of the card", i + 1))
        .collect::<Vec<_>>()
        .join(", ");
    eprintln!(
        "note: wrong characters on this card were corrected: {breakdown}. The card is whole, but \
         at most {BCH_CORRECTION_CEILING} in one string can be put right; `mnemonic repair` with \
         the same strings shows which they were."
    );
}

/// The mended characters in `--json`: `string` is the number on the card, from 1.
pub fn corrections_json(counts: &[(usize, usize)]) -> Vec<serde_json::Value> {
    counts
        .iter()
        .map(|(i, n)| serde_json::json!({ "string": i + 1, "characters": n }))
        .collect()
}

pub fn refuse_unread_md1_version(values: &[String]) -> Result<()> {
    // Every string's checksum, then every string's version, before the strings
    // are grouped: a chunk of another version has no chunk header to group by
    // (spec section 11: T1, whichever is first).
    let Ok(unwrapped) = values
        .iter()
        .map(|s| md_codec::codex32::unwrap_string(s))
        .collect::<std::result::Result<Vec<_>, _>>()
    else {
        return Ok(()); // the codec names the fault when the card is decoded
    };
    for (bytes, bits) in &unwrapped {
        let mut r = md_codec::bitstream::BitReader::with_bit_limit(bytes, *bits);
        let got = r.read_bits(5)? as u8;
        if !md_codec::Header::is_supported_version(got) {
            return Err(CliError::MdCodec(md_codec::Error::WireVersionMismatch {
                got,
            }));
        }
    }
    Ok(())
}

/// Partition `--from-md1` values into CARDS, preserving first-appearance order.
///
/// One `--from-md1` value is one md1 STRING, but one card may be several
/// strings: a keyed wallet policy is 259 data symbols and the codex32 regular
/// code caps a single md1 string at 80, so every keyed card in the
/// constellation arrives as a chunk SET. Chunks are grouped by the 20-bit
/// chunk-set id in their wire header, which means they need not be adjacent or
/// in index order on the command line.
///
/// `--from-md1` remains "one card per POLICY": distinct chunk sets stay
/// distinct cards and give one tie each, in the order their first chunk
/// appeared.
pub fn group_md1_cards(values: &[String]) -> Vec<Vec<&str>> {
    let mut groups: Vec<(Option<u32>, Vec<&str>)> = Vec::new();
    for v in values {
        let key = md1_chunk_set_id(v);
        match key.and_then(|k| groups.iter_mut().find(|(g, _)| *g == Some(k))) {
            Some((_, chunks)) => chunks.push(v.as_str()),
            // A non-chunk (`key == None`) always starts its own group: two
            // identical single-string cards are two cards, and `None` is not a
            // set id to merge on.
            None => groups.push((key, vec![v.as_str()])),
        }
    }
    groups.into_iter().map(|(_, v)| v).collect()
}

/// The 65 bytes by which md1 names a concrete key: 32-byte chain code followed
/// by the 33-byte compressed public key (`md_codec::AccountKey::key`).
///
/// Compared as bytes rather than as a base58 xpub string so the check cannot be
/// defeated by an equivalent re-serialization (a SLIP-132 `Zpub`, or a differing
/// depth/child byte) that names the same key.
pub fn xpub_identity_65(x: &Xpub) -> [u8; 65] {
    let mut out = [0u8; 65];
    out[..32].copy_from_slice(&x.chain_code.to_bytes());
    out[32..].copy_from_slice(&x.public_key.serialize());
    out
}

/// One `--from-md1` card, decoded once: a policy with a key in every place.
pub struct Md1Card {
    /// The tie of the wallet, or `None` when its first address cannot be
    /// worked out from public keys.
    pub tie: Option<[u8; 4]>,
    /// The places of the policy, in `@N` order.
    pub keyed: Vec<KeyedSlot>,
}

impl Md1Card {
    /// The policy in a message: with its tie, if it has one.
    pub fn name(&self) -> String {
        match &self.tie {
            Some(tie) => format!("wallet policy with wallet tie {}", fmt_tie(tie)),
            None => "wallet policy".to_string(),
        }
    }

    /// The master fingerprint that the policy holds for this key, if any.
    pub fn fingerprint_of(&self, xpub: &Xpub) -> Option<[u8; 4]> {
        let ident = xpub_identity_65(xpub);
        self.keyed.iter().find(|s| s.key == ident)?.fingerprint
    }
}

/// One keyed `@N` slot of a wallet policy (FIX_mk_fe_keyed_policy 2.1).
pub struct KeyedSlot {
    /// Placeholder index `@N`.
    pub idx: u8,
    /// The slot's origin path as `(hardened, index)` components. An elided
    /// origin is already replaced by the template's standard origin.
    pub origin: Vec<(bool, u32)>,
    /// True when the policy states no origin for this slot and `origin` is the
    /// standard origin its policy id uses.
    pub standard_filled: bool,
    /// The slot's master fingerprint, if the policy carries one.
    pub fingerprint: Option<[u8; 4]>,
    /// The slot's 65-byte key identity.
    pub key: [u8; 65],
}

/// Decode ONE card -- a single complete md1 string, or the full set of its
/// chunks -- into its tie and its keyed places. A policy card that lacks a key
/// is refused with the text `missing_key` gives for the first such place.
///
/// Chunked input goes through `md_codec::reassemble`, which verifies per-chunk
/// BCH, header consistency, index completeness, and the cross-chunk content-id
/// -- so a short or doctored set is refused here rather than giving a tie from
/// whatever chunks were present.
pub fn decode_md1_card(card: &[&str], missing_key: fn(u8) -> String) -> Result<Md1Card> {
    let descriptor = match card {
        [single] if md1_chunk_set_id(single).is_none() => md_codec::decode_md1_string(single)?,
        chunks => md_codec::reassemble(chunks)?,
    };
    // A template has no keys, and a policy card can lack some: neither has a
    // wallet yet, so there is no tie, and no other id takes its place.
    let tie = match md_codec::compute_wallet_tie(&descriptor) {
        Ok(tie) => Some(tie),
        Err(md_codec::Error::WalletTieNoAddress) => None,
        Err(md_codec::Error::WalletTieKeysMissing { idx }) => {
            return Err(CliError::Invalid(missing_key(idx)));
        }
        Err(e) => return Err(e.into()),
    };

    // An elided origin is the template's standard origin. `canonical_origin` is
    // None only where `expand_per_at_n` already refused; keep the empty path.
    let mut keyed = Vec::new();
    for e in md_codec::canonicalize::expand_per_at_n(&descriptor)? {
        let Some(key) = e.xpub else { continue };
        let standard_filled = e.origin_path.components.is_empty();
        let path = if standard_filled {
            md_codec::canonical_origin::canonical_origin(&descriptor.tree)
                .unwrap_or_else(|| e.origin_path.clone())
        } else {
            e.origin_path.clone()
        };
        keyed.push(KeyedSlot {
            idx: e.idx,
            origin: path
                .components
                .iter()
                .map(|c| (c.hardened, c.value))
                .collect(),
            standard_filled,
            fingerprint: e.fingerprint,
            key: key.key,
        });
    }

    Ok(Md1Card { tie, keyed })
}

/// The policy cards among `--from-md1` strings: display separators stripped,
/// every version checked first, then one card per chunk set.
pub fn read_policies(from_md1: &[String], missing_key: fn(u8) -> String) -> Result<Vec<Md1Card>> {
    // A string given twice, in capitals or not, is the same policy card given twice.
    let mut strings: Vec<String> = Vec::with_capacity(from_md1.len());
    for s in from_md1 {
        let s = crate::format::strip_display_separators(s);
        if !strings.iter().any(|t| t.eq_ignore_ascii_case(&s)) {
            strings.push(s);
        }
    }
    for (i, s) in strings.iter().enumerate() {
        if let Err(e) = md_codec::codex32::unwrap_string(s) {
            let number = string_n_of(i, strings.len());
            return Err(CliError::Unread {
                kind: "MdCodec",
                message: format!("md1 input rejected: {number}{e}"),
                note: None,
            });
        }
    }
    refuse_unread_md1_version(&strings)?;
    group_md1_cards(&strings)
        .iter()
        .map(|card| decode_md1_card(card, missing_key))
        .collect()
}

/// A tie as 8 lowercase hex chars.
pub fn fmt_tie(tie: &[u8; 4]) -> String {
    hex::encode(tie)
}

/// Ties joined with `, `.
pub fn fmt_ties<'a>(ties: impl IntoIterator<Item = &'a [u8; 4]>) -> String {
    let ties: Vec<String> = ties.into_iter().map(fmt_tie).collect();
    ties.join(", ")
}

/// The `wallet_ties` of a card as `mk decode` and `mk inspect` print them.
pub fn wallet_ties_text(card: &mk_codec::KeyCard) -> String {
    if card.wallet_ties.is_empty() {
        "none (the card names no wallet)".to_string()
    } else {
        fmt_ties(&card.wallet_ties)
    }
}

/// The `wallet_ties` of a card in `--json`: empty when it names no wallet.
pub fn wallet_ties_json(card: &mk_codec::KeyCard) -> Vec<String> {
    card.wallet_ties.iter().map(fmt_tie).collect()
}

/// Format a `Fingerprint` as 8 lowercase hex chars.
pub fn fmt_fingerprint(fp: &Fingerprint) -> String {
    hex::encode(fp.to_bytes())
}

/// Read a list of mk1 strings from `--in FILE`, from positional `args`, and
/// from stdin via a positional `"-"`.
///
/// `"-"` may appear as any positional value, or as `--in -`, but stdin is read
/// once, so two of them are refused before any read (§6j J2, FIX_stdio_contract
/// D1). `--in` is read FIRST so a mixed invocation has one obvious order, and
/// every channel goes through the same per-line strip: mstring display-grouping
/// (SPEC §3.2) means a grouped card and an unbroken card must both re-ingest,
/// which is exactly what a human transcribing from a plate produces.
pub fn read_mk1_strings(args: &[String], in_file: Option<&str>) -> Result<Vec<String>> {
    const EXPECTED: &str =
        "expected at least one mk1 string (positional, via --in FILE, or via stdin with '-')";
    // Exit-code spec decision 3: no channel named at all is a missing
    // required argument, 64, refused before anything is read (R2).
    if args.is_empty() && in_file.is_none() {
        return Err(CliError::UsageError(EXPECTED.into()));
    }
    // FIX_stdio_contract D1 (§6j J2): stdin can be read once, so two places that
    // read it are refused before anything is read (and before any J3 hint).
    // The places, in order: `--in -`, then each positional that is exactly `-`.
    let mut places: Vec<String> = Vec::new();
    if in_file == Some("-") {
        places.push("--in".to_string());
    }
    for (i, a) in args.iter().enumerate() {
        if a == "-" {
            places.push(format!(
                "the {} positional",
                crate::stdio_contract::ordinal(i + 1)
            ));
        }
    }
    if let [a, b, ..] = places.as_slice() {
        return Err(crate::stdio_contract::j2p_error(a, b));
    }
    let mut out = Vec::with_capacity(args.len());
    if let Some(path) = in_file {
        if path == "-" {
            push_stdin(&mut out)?;
        } else {
            let buf = std::fs::read_to_string(path)
                .map_err(|e| CliError::reading("the --in file", &e))?;
            push_stripped_lines(&mut out, crate::stdio_contract::strip_bom(&buf));
        }
    }
    for a in args {
        if a == "-" {
            push_stdin(&mut out)?;
        } else {
            out.push(crate::format::strip_display_separators(a));
        }
    }
    if out.is_empty() {
        // SPEC §6h: the remedy must be executable, so it names only channels
        // that exist. `--in FILE` is one of them as of P3. A named channel
        // that yields nothing is an empty input, INVALID (2), not usage
        // (exit-code spec decision 3): in a pipeline an empty stdin means
        // the step before failed.
        return Err(CliError::Invalid(EXPECTED.into()));
    }
    Ok(out)
}

fn push_stdin(out: &mut Vec<String>) -> Result<()> {
    crate::stdio_contract::stdin_hint("the mk1 strings, one per line,", "--in");
    let mut buf = String::new();
    std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)?;
    push_stripped_lines(out, crate::stdio_contract::strip_bom(&buf));
    Ok(())
}

/// Push each non-empty line of `buf`, with display separators stripped.
///
/// mstring display-grouping (SPEC §3.2): strip ALL whitespace + `-` + `,` so a
/// grouped or unbroken card both re-ingest. A line that strips to empty --- a
/// blank, or a run of separators --- contributes nothing rather than becoming an
/// empty "string" the codec would then reject.
fn push_stripped_lines(out: &mut Vec<String>, buf: &str) {
    for mut line in buf.lines() {
        // Repair reports prefix each explanatory line with '#'. Inline
        // markers are part of the supplied string and must not be stripped.
        // A comment ends at any line break (bare CR included): what follows
        // is input, and must not vanish with the comment.
        while line.trim_start().starts_with('#') {
            let breaks = ['\r', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}'];
            line = line.split_once(breaks).map_or("", |(_, rest)| rest);
        }
        let s = crate::format::strip_display_separators(line);
        if !s.is_empty() {
            out.push(s);
        }
    }
}

/// The variant of one card's strings: theirs if they agree, else `mixed`.
pub fn set_code_variant(strings: &[String]) -> &'static str {
    let mut variants = strings.iter().map(|s| classify_code_variant(s));
    let first = variants.next().unwrap_or("regular");
    if variants.all(|v| v == first) {
        first
    } else {
        "mixed"
    }
}

/// Detect the BCH code variant for a single mk1 string by its length.
///
/// Boundaries mirror the authoritative `mk_codec::string_layer::bch::
/// bch_code_for_length` (BIP-93/codex32): a **regular** code `BCH(93,80,8)`
/// has a data-part of 14..=93 symbols, and a **long** code `BCH(108,93,8)`
/// has 96..=108 (94–95 are reserved-invalid and never reach a decoded string).
/// An mk1 string adds the `mk1` HRP+separator (3 chars), so the total-length
/// regular ceiling is `93 + "mk1".len()` = 96; anything longer is long.
pub fn classify_code_variant(s: &str) -> &'static str {
    // Regular data-part caps at 93 symbols ⇒ total length ≤ 96. A 96-symbol
    // long-code data-part is total length 99 ⇒ correctly classified "long".
    if s.len() <= 93 + "mk1".len() {
        "regular"
    } else {
        "long"
    }
}

/// Parse an xpub, accepting SLIP-0132 prefixes (normalized to canonical xpub/tpub).
/// Emits a stderr note on normalization; refuses (`Invalid`) if a non-canonical
/// prefix's implied script type contradicts `origin_path` (when supplied).
/// The value itself is never echoed in an error.
pub fn parse_xpub_normalized(s: &str, origin_path: Option<&DerivationPath>) -> Result<Xpub> {
    let (xpub, variant) = crate::slip132::detect_and_normalize(s)?;
    if let Some(v) = variant {
        eprintln!(
            "note: the xpub was a SLIP-0132 {}; normalized to canonical {} — script type is conveyed by the origin path, not the key prefix",
            v.label(),
            v.canonical_label()
        );
        if let Some(path) = origin_path {
            if !v.path_matches(path) {
                return Err(CliError::Invalid(v.mismatch_help(path, &xpub)));
            }
        }
    }
    Ok(xpub)
}

#[cfg(test)]
mod tests {
    use super::classify_code_variant;

    /// Build a synthetic `mk1<data>` string whose *data-part* (chars after the
    /// `mk1` HRP+separator) has exactly `data_len` symbols. `classify_code_variant`
    /// only looks at the total length, so the data content is irrelevant.
    fn mk1_with_data_len(data_len: usize) -> String {
        format!("mk1{}", "q".repeat(data_len))
    }

    /// L20 — authoritative `mk_codec::bch_code_for_length` boundaries
    /// (`crates/mk-codec/src/string_layer/bch.rs`): regular = 14..=93,
    /// 94..=95 reserved-invalid, long = 96..=108.
    ///
    /// A 96-symbol data-part is `BchCode::Long`, but the pre-fix threshold
    /// (`s.len() <= 96 + "mk1".len()` ⇒ ≤99) mislabeled it "regular".
    #[test]
    fn classify_96_symbol_data_part_is_long() {
        // 96 data symbols → total length 99. Authoritative: Long.
        let s = mk1_with_data_len(96);
        assert_eq!(
            s.len(),
            99,
            "fixture: total length 99 (96 data + 3 hrp/sep)"
        );
        assert_eq!(
            classify_code_variant(&s),
            "long",
            "96-symbol data-part is BCH(108,93,8) long, not regular"
        );
    }

    /// The upper edge of the regular band: a 93-symbol data-part (total 96)
    /// is `BchCode::Regular`.
    #[test]
    fn classify_93_symbol_data_part_is_regular() {
        let s = mk1_with_data_len(93);
        assert_eq!(
            s.len(),
            96,
            "fixture: total length 96 (93 data + 3 hrp/sep)"
        );
        assert_eq!(
            classify_code_variant(&s),
            "regular",
            "93-symbol data-part is BCH(93,80,8) regular"
        );
    }

    /// The maximum long-code data-part (108 symbols, total 111) classifies long.
    #[test]
    fn classify_108_symbol_data_part_is_long() {
        let s = mk1_with_data_len(108);
        assert_eq!(classify_code_variant(&s), "long");
    }
}
