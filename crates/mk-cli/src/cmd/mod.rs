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

/// Parse a 4-byte hex `[u8; 4]` (8 hex chars) for a `policy_id_stub`.
pub fn parse_stub_hex(s: &str) -> Result<[u8; 4]> {
    let bytes = hex::decode(s).map_err(|e| {
        CliError::Invalid(format!("--policy-id-stub: invalid hex (not echoed): {e}"))
    })?;
    if bytes.len() != 4 {
        return Err(CliError::Invalid(format!(
            "--policy-id-stub: expected 4 bytes (8 hex chars), got {} bytes",
            bytes.len()
        )));
    }
    Ok([bytes[0], bytes[1], bytes[2], bytes[3]])
}

/// Parse `--origin-fingerprint` 8-hex-chars → `Fingerprint`.
pub fn parse_fingerprint(s: &str) -> Result<Fingerprint> {
    let bytes = hex::decode(s).map_err(|e| {
        CliError::Invalid(format!(
            "--origin-fingerprint: invalid hex (not echoed): {e}"
        ))
    })?;
    if bytes.len() != 4 {
        return Err(CliError::Invalid(format!(
            "--origin-fingerprint: expected 4 bytes (8 hex chars), got {} bytes",
            bytes.len()
        )));
    }
    Ok(Fingerprint::from([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// Parse `--origin-path` (e.g., `m/48'/0'/0'/2'`) → `DerivationPath`.
pub fn parse_derivation_path(s: &str) -> Result<DerivationPath> {
    DerivationPath::from_str(s).map_err(|e| {
        CliError::Invalid(format!(
            "--origin-path: invalid derivation path (not echoed): {e}"
        ))
    })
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
///
/// `canonical_payload_bytes`, not `encode_bytecode`: a decoded legacy card that
/// fails the depth-0 and depth-1 key rules still has a canonical re-encode, and its
/// chunk-set-id comparison must not silently vanish.
fn derived_chunk_set_id(card: &mk_codec::KeyCard) -> Option<u32> {
    let bytecode = card.canonical_payload_bytes().ok()?;
    Some(mk_codec::derive_chunk_set_id(&bytecode))
}

/// Warn on stderr when a decoded card fails `KeyCard::validate` (T5), and
/// return the exit bits: INVALID for such a card, else 0. The card is still
/// read and printed as written (mk SPEC: cards minted before mk-codec 0.6.0
/// stay readable), and the code says it is invalid (exit-code spec test 6,
/// decision 8's print-and-report pattern).
#[must_use = "the verb's exit code must carry INVALID for an invalid card"]
pub fn warn_if_invalid(card: &mk_codec::KeyCard) -> u8 {
    if let Some(w) = invalid_card_warning(card) {
        eprintln!("{w}");
        crate::exit::INVALID
    } else {
        crate::exit::OK
    }
}

/// The T5 warning for a card that fails `KeyCard::validate`, or `None`.
pub fn invalid_card_warning(card: &mk_codec::KeyCard) -> Option<String> {
    card.validate().err().map(|e| {
        format!(
            "warning: this card is invalid ({e}); it is read as written, mk verify reports it invalid, and mk encode refuses to mint it"
        )
    })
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

/// One past the highest cosigner slot a bundle can stamp: md1 holds at most
/// 32 keys (md-codec `KeyCountOutOfRange` outside `1..=32`), so slots are
/// `0..=31` and the XOR touches the low five bits only.
const BUNDLE_SLOT_LIMIT: u32 = 32;

/// `true` when `declared` is the toolkit's bundle id for `card` (BIP "Note
/// (toolkit slot-XOR)"): the leading 20 bits of the card's FIRST
/// policy_id_stub, XOR a cosigner slot below [`BUNDLE_SLOT_LIMIT`].
/// `mnemonic bundle` stamps that id on purpose, so it is not a mismatch to
/// warn about.
pub fn is_bundle_stamped(declared: u32, card: &mk_codec::KeyCard) -> bool {
    let Some(s) = card.policy_id_stubs.first() else {
        return false;
    };
    let base = ((s[0] as u32) << 12) | ((s[1] as u32) << 4) | ((s[2] as u32) >> 4);
    (declared ^ base) < BUNDLE_SLOT_LIMIT
}

/// `true` when a (declared, derived) pair should be reported: they differ
/// and the declared id is not the card's bundle id.
pub fn chunk_set_id_warns(declared: u32, derived: u32, card: &mk_codec::KeyCard) -> bool {
    declared != derived && !is_bundle_stamped(declared, card)
}

/// Emit the R2 stderr warning for a precomputed `chunk_set_id_comparison`
/// result. A no-op on a match, on a bundle-stamped id, or on `None`
/// (single-string input, or a re-encode that could not be computed).
///
/// Independently deletable per verb (P1 mutation gate): each call site
/// below is this one line, seated at that verb's own decode call, per
/// plan P1 -- NOT centralized in `read_mk1_strings`, which only reads
/// strings and never decodes.
pub fn warn_chunk_set_id_mismatch(comparison: Option<(u32, u32)>, card: &mk_codec::KeyCard) {
    if let Some((declared, derived)) = comparison {
        if chunk_set_id_warns(declared, derived, card) {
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
        .map(|(i, n)| format!("chunk {i}: {n} correction(s)"))
        .collect::<Vec<_>>()
        .join(", ");
    eprintln!(
        "note: BCH error-correction repaired this card while decoding -- {breakdown}. The card \
         is intact, but a plate consuming its correction budget (max {BCH_CORRECTION_CEILING} \
         per chunk) is degrading; run `mk repair` for the per-position detail."
    );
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
/// strings: a keyed wallet policy is 246 data symbols and the codex32 regular
/// code caps a single md1 string at 80, so every keyed card in the
/// constellation arrives as a chunk SET. Chunks are grouped by the 20-bit
/// chunk-set id in their wire header, which means they need not be adjacent or
/// in index order on the command line.
///
/// `--from-md1` remains "one card per POLICY": distinct chunk sets stay
/// distinct cards and yield one stub each, in the order their first chunk
/// appeared. That is what keeps a key card that belongs to two wallets from
/// collapsing into one stub -- see `two_chunk_sets_are_two_cards_in_order`.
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

// How `decode_md1_card` derives the 4-byte `policy_id_stub` for ONE card, supplied as either a
// single complete md1 string or the full set of its chunks.
//
// The stub is **FORM-AWARE** (matches the toolkit's `bundle_binding_stub`, #28):
//
// - a **keyed wallet-policy** md1 (`is_wallet_policy()`) → top 4 bytes of the
//   policy's **WalletPolicyId** (`md_codec::compute_wallet_policy_id`, md SPEC
//   v0.13 §5.3 canonical-expanded, encoder-divergence-free);
// - a **keyless template** md1 (`!is_wallet_policy()`, e.g. a single-sig
//   `--md1-form=template` bundle) → top 4 bytes of the key-stable
//   **WalletDescriptorTemplateId** (`md_codec::compute_wallet_descriptor_template_id`,
//   md SPEC §8.1, BIP-388 template-only identity).
//
// In both cases the stub is rooted on a canonical, encoder-divergence-free
// identity — NOT the md1 bytecode hash, which is encoding-sensitive and would
// not survive a re-encode of the same logical wallet. Discriminating on
// `is_wallet_policy()` keeps a stub minted via `mk --from-md1` byte-for-byte
// in agreement with the toolkit-emitted bundle card for the SAME md1 form
// (audit I1, 2026-06-10; toolkit #28 `bundle --md1-form=template`).
//
// Chunked input goes through `md_codec::reassemble`, which verifies per-chunk
// BCH, header consistency, index completeness, and the cross-chunk
// content-id -- so a short or doctored set is refused here rather than
// producing a stub from whatever chunks were present.

/// The 65-byte identity md1 stores for a concrete key: 32-byte chain code
/// followed by the 33-byte compressed public key (`TlvSection::pubkeys`).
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

/// One `--from-md1` card, decoded once: its binding stub, plus the cosigner set
/// it declares (`None` for a keyless template, which carries no keys).
pub struct Md1Card {
    pub stub: [u8; 4],
    pub cosigners: Option<Vec<[u8; 65]>>,
    /// The keyed slots of a wallet policy (empty for a keyless template), in
    /// `@N` order. Unlike `cosigners` this is kept for a SPARSE key list too:
    /// a slot that holds a key states that key's origin even when other slots
    /// are empty.
    pub keyed: Vec<KeyedSlot>,
}

/// One keyed `@N` slot of a wallet policy (FIX_mk_fe_keyed_policy 2.1).
pub struct KeyedSlot {
    /// Placeholder index `@N`.
    pub idx: u8,
    /// The slot's origin path as `(hardened, index)` components. An elided
    /// origin is already replaced by the template's standard origin.
    pub origin: Vec<(bool, u32)>,
    /// True when the policy states no origin for this slot and `origin` is the
    /// standard origin its policy id commits to.
    pub standard_filled: bool,
    /// The slot's master fingerprint, if the policy carries one.
    pub fingerprint: Option<[u8; 4]>,
    /// The slot's 65-byte key identity.
    pub key: [u8; 65],
}

/// Decode ONE card -- a single complete md1 string, or the full set of its
/// chunks -- into its stub and cosigner set.
///
/// Chunked input goes through `md_codec::reassemble`, which verifies per-chunk
/// BCH, header consistency, index completeness, and the cross-chunk content-id
/// -- so a short or doctored set is refused here rather than producing a stub
/// from whatever chunks were present.
pub fn decode_md1_card(card: &[&str]) -> Result<Md1Card> {
    let descriptor = match card {
        [single] if md1_chunk_set_id(single).is_none() => md_codec::decode_md1_string(single)?,
        chunks => md_codec::reassemble(chunks)?,
    };
    let id_bytes = if descriptor.is_wallet_policy() {
        *md_codec::compute_wallet_policy_id(&descriptor)?.as_bytes()
    } else {
        *md_codec::compute_wallet_descriptor_template_id(&descriptor)?.as_bytes()
    };
    let mut stub = [0u8; 4];
    stub.copy_from_slice(&id_bytes[..4]);

    // The cosigner set, but ONLY when it is complete. `None` means "membership
    // is not decidable from this card", not "the set is empty".
    //
    // `TlvSection::pubkeys` is SPARSE: a policy may carry keys for some `@N`
    // and not others, and `md` emits such a card at exit 0. Treating a partial
    // list as exhaustive refuses a legitimate cosigner whose slot simply is not
    // filled in yet -- with a message asserting they are "not a cosigner",
    // which is false. Refusing a valid mint is the expensive direction, and it
    // pushes a careful operator onto `--policy-id-stub`, which is NOT
    // membership-checked -- the very bypass this check exists to close.
    //
    // So: decidable iff every one of the descriptor's `n` placeholders has a
    // key. Found by an independent review of this check's own fold (R7/B2,
    // 2026-08-21).
    let cosigners = descriptor
        .tlv
        .pubkeys
        .as_ref()
        .filter(|v| v.len() == descriptor.n as usize)
        .map(|v| v.iter().map(|(_, k)| *k).collect());

    // The keyed slots (2.1): an elided origin is the template's standard origin,
    // the path `compute_wallet_policy_id` hashes for it. `canonical_origin` is
    // None only where `expand_per_at_n` already refused; keep the empty path.
    let mut keyed = Vec::new();
    if descriptor.is_wallet_policy() {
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
                key,
            });
        }
    }

    Ok(Md1Card {
        stub,
        cosigners,
        keyed,
    })
}

/// Format `policy_id_stub` bytes as 8 lowercase hex chars.
pub fn fmt_stub(stub: &[u8; 4]) -> String {
    hex::encode(stub)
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
                return Err(CliError::Invalid(v.mismatch_help(path)));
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
