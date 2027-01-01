//! `mk address` — render N receive/change addresses controlled by a card's xpub.
//!
//! Read-only public derivation: decode the card, resolve the address type
//! (heuristic from the origin-path purpose at account depth, or explicit
//! `--address-type`; multisig cosigner cards are refused), derive `m/chain/index`
//! relative to the card's xpub, and render. No private keys, no signing.

use bitcoin::NetworkKind;
use bitcoin::bip32::{ChildNumber, DerivationPath, Xpub};
use clap::Args;
use mk_codec::KeyCard;
use serde_json::json;

use crate::cmd::derive_support::{
    AddressType, AddressTypeInference, CliNetwork, fixed_key_refusal, infer_address_type,
    is_fixed_key_card, render_address, secp_verify, single_key_wallet_tie,
};
use crate::cmd::{
    chunk_set_id_comparison, correction_counts, corrections_json, decode_card, fmt_ties,
    read_mk1_strings, warn_chunk_set_id_mismatch, warn_corrections_applied,
};
use crate::error::{CliError, Result};

/// How to get the addresses of a wallet that is not one key alone.
const WALLET_ADDRESSES: &str = "Derive the wallet's addresses from its md1 policy card and every \
     cosigner's mk1 card: `md address <MD1>... --from-mk1-file FILE`, where <MD1>... is the policy \
     card and FILE holds the cosigners' mk1 strings, one per line. If md refuses to seat the cards, \
     it prints why and how to fix it: follow that and run the command again";

/// `mk address` arguments.
#[derive(Args, Debug)]
pub struct AddressArgs {
    /// One or more mk1 strings. Use `-` to read one string per line from stdin.
    pub mk1_strings: Vec<String>,

    /// Read mk1 strings from FILE, one per line, instead of (or in addition to)
    /// the positional arguments. Lines starting with `#` are skipped. Display separators are stripped, so a card
    /// transcribed in grouped form re-ingests. `-` reads stdin; a file named `-` is `./-`. SPEC §6b.
    #[arg(long = "in", value_name = "FILE")]
    pub in_file: Option<String>,

    /// Address type. Defaults to the origin-path heuristic at account depth
    /// (m/44'→p2pkh, 49'→p2sh-p2wpkh, 84'→p2wpkh, 86'→p2tr); required otherwise.
    #[arg(long, value_enum)]
    pub address_type: Option<AddressType>,

    /// Number of addresses per chain, starting at index 0 (1 to 1,000,000). Conflicts with `--range`.
    #[arg(long, conflicts_with = "range")]
    pub count: Option<u32>,

    /// Inclusive index range `A,B`, at most 1000000 indices (alternative to `--count`). Conflicts with `--count`.
    #[arg(long, conflicts_with = "count")]
    pub range: Option<String>,

    /// Which chain(s) to render. `receive` (0), `change` (1), or `both`.
    #[arg(long, value_enum, default_value = "receive")]
    pub chain: ChainSel,

    /// Network override. Defaults to the xpub's version bytes (mainnet/testnet);
    /// must agree with the xpub's network kind. Needed to distinguish signet/regtest.
    #[arg(long, value_enum)]
    pub network: Option<CliNetwork>,

    /// Go on when an origin path's coin type (0h or 1h) disagrees with its key or the network; the output is for the run's network, every path is kept as written, and a warning is printed each time
    #[arg(long)]
    pub accept_coin_type_mismatch: bool,

    /// Emit a structured JSON object on stdout instead of multi-line text.
    #[arg(long)]
    pub json: bool,
}

/// Chain selector for `mk address`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, clap::ValueEnum)]
#[clap(rename_all = "lower")]
pub enum ChainSel {
    Receive,
    Change,
    Both,
}

impl ChainSel {
    fn chains(self) -> &'static [u32] {
        match self {
            ChainSel::Receive => &[0],
            ChainSel::Change => &[1],
            ChainSel::Both => &[0, 1],
        }
    }
}

/// Run `mk address`.
pub fn run(args: AddressArgs) -> Result<u8> {
    // Exit-code spec R2: `--count`/`--range` are settings judged from the
    // command line alone, so a bad one is 64 before any input is read.
    let indices = resolve_indices(args.count, args.range.as_deref())?;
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
        return Err(fixed_key_refusal(
            &card.xpub,
            args.address_type,
            args.network,
        ));
    }

    let addr_type = resolve_address_type(&card.origin_path, args.address_type)?;
    let network = resolve_network(&card.xpub, args.network)?;

    // The addresses below are those of the wallet of this key alone. A card that
    // names its wallets says whether that is one of them; no flag waives it.
    let own_wallet = single_key_wallet_tie(&card.xpub, addr_type)?;
    if !card.wallet_ties.is_empty() && !card.wallet_ties.contains(&own_wallet) {
        return Err(CliError::Invalid(format!(
            "the card names {} {}, and {} the {} wallet of this key alone; its \
             addresses would not match the wallet. {WALLET_ADDRESSES}",
            if card.wallet_ties.len() == 1 {
                "wallet"
            } else {
                "wallets"
            },
            fmt_ties(&card.wallet_ties),
            match card.wallet_ties.len() {
                1 => "that is not",
                2 => "neither is",
                _ => "none is",
            },
            addr_type.label(),
        )));
    }

    // I2 depth advisory: addresses are derived relative to the card's xpub; if it is
    // not at the canonical single-sig account depth (3), they may not match a wallet.
    if card.xpub.depth != 3 {
        eprintln!(
            "warning: card xpub is at depth {} (not the canonical account depth 3); \
             addresses are derived relative to this xpub and may not match a standard wallet",
            card.xpub.depth
        );
    }

    // The network rule: the card's own path against its key, after every other
    // check (the `--network` refusal above first) and before the first output.
    crate::cmd::coin_type::check(
        [(
            crate::cmd::coin_type::Who::Card,
            card.origin_fingerprint,
            &card.origin_path,
            &card.xpub,
        )],
        args.network.map(|n| n.label()),
        args.accept_coin_type_mismatch,
        args.json,
    )?;
    if card.wallet_ties.is_empty() {
        eprintln!(
            "note: the card names no wallet: these are the addresses of its key alone ({}, {}). A \
             wallet with more keys or other rules has other addresses; take those from its policy \
             card with md address. Before you use any of these, compare one with the wallet's own \
             list: if the path on the card is wrong, the wallet may not watch them. \
             An address that agrees does not prove the path.",
            addr_type.label(),
            network.label()
        );
    } else if card.wallet_ties.len() > 1 {
        eprintln!(
            "note: the card names {} wallets: these are the addresses of {}, the {} wallet of \
             this key alone. The others have other addresses; take those from their policy cards \
             with md address.",
            card.wallet_ties.len(),
            fmt_ties([&own_wallet]),
            addr_type.label(),
        );
    }

    let secp = secp_verify();

    // (chain, index, address) in chain-major order (receive before change).
    let mut rows: Vec<(u32, u32, String)> = Vec::new();
    for &chain in args.chain.chains() {
        for &index in &indices {
            // `chain` is 0/1 (in-range); `index` is bounded < 2^31 by
            // `resolve_indices`, but map the error rather than `.unwrap()` (no
            // panic on user-derived values — C1).
            let dp: DerivationPath = vec![
                ChildNumber::from_normal_idx(chain).unwrap(),
                ChildNumber::from_normal_idx(index).map_err(|_| {
                    CliError::UsageError(format!(
                        "index {index} out of BIP-32 normal range (0..2147483647)"
                    ))
                })?,
            ]
            .into();
            let child = card.xpub.derive_pub(&secp, &dp).map_err(|e| {
                CliError::Invalid(format!("derivation failed at m/{chain}/{index}: {e}"))
            })?;
            rows.push((
                chain,
                index,
                render_address(&secp, &child, addr_type, network),
            ));
        }
    }

    if args.json {
        emit_json(&card, addr_type, network, &rows, &corrections)?;
    } else {
        emit_text(args.chain, &rows);
    }
    crate::output_advisory::emit_output_class_advisory(
        crate::output_advisory::OutputClass::WatchOnly,
        &mut std::io::stderr(),
    );
    Ok(0)
}

/// §3.1 address-type resolution: multisig-refuse FIRST, then explicit, then
/// account-depth heuristic, then require-explicit.
fn resolve_address_type(
    origin_path: &DerivationPath,
    explicit: Option<AddressType>,
) -> Result<AddressType> {
    match infer_address_type(origin_path) {
        // The card is wrong for this verb and no flag waives it: INVALID.
        AddressTypeInference::Multisig => Err(CliError::Invalid(format!(
            "card origin {origin_path} is a multisig cosigner xpub (BIP-45/BIP-48/BIP-87); \
             single-key addresses would not match the wallet. {WALLET_ADDRESSES}"
        ))),
        inference => {
            if let Some(t) = explicit {
                return Ok(t);
            }
            match inference {
                AddressTypeInference::Inferred(t) => Ok(t),
                // The card's origin does not say: insufficient input for
                // the verb (spec §3 test 6), 2. `--address-type` supplies it.
                _ => Err(CliError::Invalid(format!(
                    "--address-type required: cannot infer an address type from card origin \
                     {origin_path} (only canonical single-sig account paths \
                     m/{{44,49,84,86}}'/<coin>'/<account>' auto-infer)"
                ))),
            }
        }
    }
}

/// Resolve the render network from the xpub version bytes + optional override.
/// The override must agree with the xpub's network KIND (main vs test).
fn resolve_network(xpub: &Xpub, explicit: Option<CliNetwork>) -> Result<CliNetwork> {
    let kind = xpub.network;
    match explicit {
        None => Ok(match kind {
            NetworkKind::Main => CliNetwork::Mainnet,
            NetworkKind::Test => CliNetwork::Testnet,
        }),
        Some(net) => {
            if net.network_kind() != kind {
                // A network mismatch: REFUSED (8, spec decision 1).
                return Err(CliError::Refused(format!(
                    "--network {} disagrees with the xpub's network ({}); refusing to render \
                     wrong-network addresses",
                    net.label(),
                    if kind == NetworkKind::Main {
                        "mainnet"
                    } else {
                        "testnet"
                    }
                )));
            }
            Ok(net)
        }
    }
}

/// `--count N` → `0..N`; `--range A,B` → `A..=B`; neither → `0..10`.
///
/// The highest generated index is validated against the BIP-32 normal-index
/// ceiling (`< 2^31`) before any allocation (C1), then the index count is
/// capped at 1,000,000 per chain: an out-of-range or oversized `--count` /
/// `--range` is a `UsageError` (exit 64), never a `from_normal_idx` panic or
/// a multi-gigabyte allocation.
fn resolve_indices(count: Option<u32>, range: Option<&str>) -> Result<Vec<u32>> {
    // Valid BIP-32 normal indices are 0..=2^31-1.
    const MAX_NORMAL: u32 = (1u32 << 31) - 1;
    match (count, range) {
        (Some(_), Some(_)) => unreachable!("clap conflicts_with"),
        (Some(c), None) => {
            // indices 0..c → highest is c-1; require c-1 <= MAX_NORMAL.
            if c > MAX_NORMAL.saturating_add(1) {
                return Err(CliError::UsageError(format!(
                    "--count {c} exceeds the BIP-32 normal-index ceiling (max 2147483648)"
                )));
            }
            if !(1..=1_000_000).contains(&c) {
                return Err(CliError::UsageError(format!(
                    "--count {c} must be in the range 1 to 1,000,000"
                )));
            }
            Ok((0..c).collect())
        }
        (None, Some(r)) => {
            let (a, b) = r.split_once(',').ok_or_else(|| {
                CliError::UsageError("--range value (not echoed); want `A,B`".to_string())
            })?;
            let a: u32 = a
                .trim()
                .parse()
                .map_err(|e| CliError::UsageError(format!("--range start (not echoed): {e}")))?;
            let b: u32 = b
                .trim()
                .parse()
                .map_err(|e| CliError::UsageError(format!("--range end (not echoed): {e}")))?;
            if a > b {
                return Err(CliError::UsageError(format!(
                    "--range start {a} must be <= end {b}"
                )));
            }
            if b > MAX_NORMAL {
                return Err(CliError::UsageError(format!(
                    "--range end {b} exceeds the BIP-32 normal-index ceiling (2147483647)"
                )));
            }
            if (b - a) >= 1_000_000 {
                return Err(CliError::UsageError(
                    "--range too large (max 1000000)".into(),
                ));
            }
            Ok((a..=b).collect())
        }
        (None, None) => Ok((0..10).collect()),
    }
}

fn emit_text(chain: ChainSel, rows: &[(u32, u32, String)]) {
    let grouped = matches!(chain, ChainSel::Both);
    let mut cur_chain: Option<u32> = None;
    for (c, idx, addr) in rows {
        if grouped && cur_chain != Some(*c) {
            let label = if *c == 0 { "receive" } else { "change" };
            println!("{label} (m/{c}/i):");
            cur_chain = Some(*c);
        }
        println!("  {idx}  {addr}");
    }
}

fn emit_json(
    card: &KeyCard,
    addr_type: AddressType,
    network: CliNetwork,
    rows: &[(u32, u32, String)],
    corrections: &[(usize, usize)],
) -> Result<()> {
    let addresses: Vec<_> = rows
        .iter()
        .map(|(c, i, a)| json!({ "chain": c, "index": i, "address": a }))
        .collect();
    let envelope = json!({
        "schema_version": 1,
        "xpub": card.xpub.to_string(),
        "origin_path": card.origin_path.to_string(),
        "address_type": addr_type.label(),
        "network": network.label(),
        "addresses": addresses,
        "corrected": !corrections.is_empty(),
        "corrections": corrections_json(corrections),
    });
    let s = serde_json::to_string(&envelope)
        .map_err(|e| CliError::Internal(format!("json serialization: {e}")))?;
    println!("{s}");
    Ok(())
}
