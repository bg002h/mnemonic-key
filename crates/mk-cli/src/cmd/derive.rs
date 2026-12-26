//! `mk derive` — derive a child xpub at a relative (unhardened) path from a card.
//!
//! Read-only public derivation: an xpub can only derive unhardened children
//! (it has no private key). The child xpub is composable — pipe it back into
//! `mk encode`. No signing.

use std::str::FromStr;

use bitcoin::NetworkKind;
use bitcoin::bip32::{ChildNumber, DerivationPath};
use clap::Args;
use serde_json::json;

use crate::cmd::derive_support::{fixed_key_refusal, is_fixed_key_card, secp_verify};
use crate::cmd::{
    chunk_set_id_comparison, correction_counts, corrections_json, decode_card, fmt_fingerprint,
    read_mk1_strings, warn_chunk_set_id_mismatch, warn_corrections_applied,
};
use crate::error::{CliError, Result};

/// `mk derive` arguments. Exactly one of `--path` / `--index` is required.
#[derive(Args, Debug)]
#[command(group(
    clap::ArgGroup::new("target").required(true).args(["path", "index"])
))]
pub struct DeriveArgs {
    /// One or more mk1 strings. Use `-` to read one string per line from stdin.
    pub mk1_strings: Vec<String>,

    /// Read mk1 strings from FILE, one per line, instead of (or in addition to)
    /// the positional arguments. Lines starting with `#` are skipped. Display separators are stripped, so a card
    /// transcribed in grouped form re-ingests. `-` reads stdin; a file named `-` is `./-`. SPEC §6b.
    #[arg(long = "in", value_name = "FILE")]
    pub in_file: Option<String>,

    /// Relative derivation path from the card's xpub, unhardened only (e.g. `m/0/5`).
    #[arg(long)]
    pub path: Option<String>,

    /// Single external-chain index: sugar for `--path m/0/<INDEX>`.
    #[arg(long)]
    pub index: Option<u32>,

    /// Emit a structured JSON object on stdout instead of multi-line text.
    #[arg(long)]
    pub json: bool,
}

/// Run `mk derive`.
pub fn run(args: DeriveArgs) -> Result<u8> {
    // Exit-code spec R2: `--path`/`--index` are settings judged from the
    // command line alone, so a bad one is 64 before any input is read.
    let rel: DerivationPath = match (args.path.as_deref(), args.index) {
        (Some(s), None) => parse_relative_unhardened(s)?,
        (None, Some(i)) => {
            // `--index N` = m/0/N. N must be a valid BIP-32 normal index (< 2^31);
            // map the error rather than `.unwrap()` so a huge index is exit 64, not a panic (C1).
            let leaf = ChildNumber::from_normal_idx(i).map_err(|_| {
                CliError::UsageError(format!(
                    "--index {i} out of BIP-32 normal range (0..2147483647)"
                ))
            })?;
            vec![ChildNumber::from_normal_idx(0).unwrap(), leaf].into()
        }
        // ArgGroup(required, !multiple) guarantees exactly one.
        _ => unreachable!("clap ArgGroup target is required + exclusive"),
    };

    let strings = read_mk1_strings(&args.mk1_strings, args.in_file.as_deref())?;
    let card = decode_card(&strings)?;
    // SPEC R2 (contract 2): recompute-and-warn, chunked input only.
    warn_chunk_set_id_mismatch(chunk_set_id_comparison(&strings, &card));
    crate::cmd::path_mark::note_card(&card.origin_path);
    // Exit-code spec R6: a correction this verb used sets REPAIRED (16).
    let corrections = correction_counts(&strings);
    warn_corrections_applied(&corrections);
    // bh-mk-C1: a fixed-key card has no child keys any wallet watches; refuse first.
    if is_fixed_key_card(&card.xpub) {
        return Err(fixed_key_refusal(&card.xpub, None, None));
    }
    super::coin_type::warn_card(&card);

    let secp = secp_verify();
    let child = card
        .xpub
        .derive_pub(&secp, &rel)
        .map_err(|e| CliError::Invalid(format!("derivation failed at m/{rel}: {e}")))?;

    let network = match card.xpub.network {
        NetworkKind::Main => "mainnet",
        NetworkKind::Test => "testnet",
    };

    if args.json {
        let envelope = json!({
            "schema_version": 1,
            "parent_xpub": card.xpub.to_string(),
            "parent_origin_path": card.origin_path.to_string(),
            "relative_path": format!("m/{rel}"),
            "child_xpub": child.to_string(),
            "child_fingerprint": fmt_fingerprint(&child.fingerprint()),
            "depth": child.depth,
            "network": network,
            "corrected": !corrections.is_empty(),
            "corrections": corrections_json(&corrections),
        });
        let s = serde_json::to_string(&envelope)
            .map_err(|e| CliError::Internal(format!("json serialization: {e}")))?;
        println!("{s}");
    } else {
        println!("parent_xpub:          {}", card.xpub);
        println!("parent_origin_path:   {}", card.origin_path);
        println!("relative_path:        m/{rel}");
        println!("child_xpub:           {child}");
        println!(
            "child_fingerprint:    {}",
            fmt_fingerprint(&child.fingerprint())
        );
        println!("depth:                {}", child.depth);
        println!("network:              {network}");
    }
    crate::output_advisory::emit_output_class_advisory(
        crate::output_advisory::OutputClass::WatchOnly,
        &mut std::io::stderr(),
    );
    Ok(0)
}

/// Parse a relative derivation path and reject any hardened component (an xpub
/// cannot derive hardened children — it has no private key).
fn parse_relative_unhardened(s: &str) -> Result<DerivationPath> {
    let path = DerivationPath::from_str(s).map_err(|_| {
        CliError::UsageError(
            "--path invalid derivation path (not echoed); write it as m/0/5".into(),
        )
    })?;
    if path.as_ref().is_empty() {
        return Err(CliError::UsageError(
            "--path has no steps: derive needs at least one step (e.g. m/0/5); \
             the card's own key is shown by `mk decode`"
                .to_string(),
        ));
    }
    if path.as_ref().iter().any(ChildNumber::is_hardened) {
        return Err(CliError::UsageError(format!(
            "--path {s}: cannot derive hardened children from an xpub (no private key); \
             use only unhardened components"
        )));
    }
    Ok(path)
}
