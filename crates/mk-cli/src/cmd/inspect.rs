//! `mk inspect` — decode + structural commentary.
//!
//! Presents a card decoded per SPEC §2 + §3; the presentation itself is a CLI
//! surface with no SPEC section, pinned by its tests.
//!
//! v0.2 inspect output is intentionally less rich
//! than md-cli's: mk-codec's bytecode-layer surface isn't public yet
//! (see plan §3.7 — `bytecode` subcommand deferred to v0.3 alongside
//! the public-bytecode-API decision). Future enhancement opportunity.
//!
//! (Was a `SPEC §3.5.x` cite. The mk SPEC's §3.5 is "Origin path encoding"
//! and has no subsections -- that whole family of cites referred to nothing.
//! A 2026-06-10 audit repointed four of them; a 2026-08-21 review found a
//! fifth, and sweeping the class found nine. See FOLLOWUPS F-224.)

use bitcoin::bip32::ChildNumber;
use clap::Args;
use mk_codec::KeyCard;
use serde_json::json;

use crate::cmd::{
    chunk_set_id_comparison, classify_code_variant, correction_counts, corrections_json,
    decode_card, fmt_fingerprint, read_mk1_strings, wallet_ties_json, wallet_ties_text,
    warn_chunk_set_id_mismatch, warn_corrections_applied,
};
use crate::error::{CliError, Result};

/// `mk inspect` arguments.
#[derive(Args, Debug)]
pub struct InspectArgs {
    /// One or more mk1 strings. Use `-` to read one string per line from stdin.
    pub mk1_strings: Vec<String>,

    /// Read mk1 strings from FILE, one per line, instead of (or in addition to)
    /// the positional arguments. Lines starting with `#` are skipped. Display separators are stripped, so a card
    /// transcribed in grouped form re-ingests. `-` reads stdin; a file named `-` is `./-`. SPEC §6b.
    #[arg(long = "in", value_name = "FILE")]
    pub in_file: Option<String>,

    /// Emit structured JSON on stdout instead of multi-line text.
    #[arg(long)]
    pub json: bool,
}

/// Run `mk inspect`.
pub fn run(args: InspectArgs) -> Result<u8> {
    let strings = read_mk1_strings(&args.mk1_strings, args.in_file.as_deref())?;
    let card = decode_card(&strings)?;
    // SPEC R2 (contract 2): recompute-and-warn, chunked input only. Also
    // contract 3: the stamped id prints unconditionally in text mode below
    // (matched or not), so the warning's value has a cross-check surface.
    let csid = chunk_set_id_comparison(&strings, &card);
    warn_chunk_set_id_mismatch(csid);
    crate::cmd::path_mark::note_card(&card.origin_path);
    crate::cmd::coin_type::warn_card(&card);
    // Exit-code spec R6: a correction this verb used sets REPAIRED (16).
    let corrections = correction_counts(&strings);
    warn_corrections_applied(&corrections);
    let declared_csid = csid.map(|(declared, _)| declared);

    let per_chunk_variants: Vec<&str> = strings.iter().map(|s| classify_code_variant(s)).collect();

    if args.json {
        // Contract 3: the unconditional stamped-id print is TEXT MODE
        // only; `--json` gains nothing this cycle (SPEC "Behavior
        // contracts" item 4).
        emit_json(&card, &strings, &per_chunk_variants, &corrections)?;
    } else {
        emit_text(&card, &strings, &per_chunk_variants, declared_csid);
    }
    crate::output_advisory::emit_output_class_advisory(
        crate::output_advisory::OutputClass::WatchOnly,
        &mut std::io::stderr(),
    );
    Ok(0)
}

fn xpub_fingerprint_hex(card: &KeyCard) -> String {
    fmt_fingerprint(&card.xpub.fingerprint())
}

fn path_components_text(card: &KeyCard) -> Vec<String> {
    card.origin_path
        .into_iter()
        .map(|c| match c {
            ChildNumber::Hardened { index } => format!("{index}h (hardened)"),
            ChildNumber::Normal { index } => format!("{index} (normal)"),
        })
        .collect()
}

fn emit_text(card: &KeyCard, strings: &[String], variants: &[&str], declared_csid: Option<u32>) {
    println!("xpub:                {}", card.xpub);
    match &card.origin_fingerprint {
        Some(fp) => println!("origin_fingerprint:  {}", fmt_fingerprint(fp)),
        None => println!("origin_fingerprint:  (omitted, privacy-preserving mode)"),
    }
    println!("xpub_fingerprint:    {}", xpub_fingerprint_hex(card));
    println!("origin_path:         {}", card.origin_path);
    for (i, comp) in path_components_text(card).into_iter().enumerate() {
        println!("  component[{i}]:       {comp}");
    }
    if card.short_path {
        println!("path_form:           short");
    }
    println!("wallet_ties:         {}", wallet_ties_text(card));
    println!("chunks:              {}", strings.len());
    for (i, v) in variants.iter().enumerate() {
        println!("  chunk[{i}]:           {v} (BCH variant)");
    }
    // SPEC contract 3: printed UNCONDITIONALLY (matched or not) so the R2
    // warning's value has a cross-check surface. `None` on single-string
    // (unchunked) input, which has no chunk_set_id field.
    if let Some(id) = declared_csid {
        println!("chunk_set_id:        {id:05x} (stamped)");
    }
}

fn emit_json(
    card: &KeyCard,
    strings: &[String],
    variants: &[&str],
    corrections: &[(usize, usize)],
) -> Result<()> {
    let path_components = path_components_text(card);
    let envelope = json!({
        "schema_version": 1,
        "xpub": card.xpub.to_string(),
        "xpub_fingerprint": xpub_fingerprint_hex(card),
        "origin_fingerprint": card.origin_fingerprint.as_ref().map(fmt_fingerprint),
        "origin_path": card.origin_path.to_string(),
        "origin_path_components": path_components,
        "short_path": card.short_path,
        "wallet_ties": wallet_ties_json(card),
        "chunks": strings.len(),
        "chunk_variants": variants,
        "corrected": !corrections.is_empty(),
        "corrections": corrections_json(corrections),
    });
    let s = serde_json::to_string(&envelope)
        .map_err(|e| CliError::Internal(format!("json serialization: {e}")))?;
    println!("{s}");
    Ok(())
}
