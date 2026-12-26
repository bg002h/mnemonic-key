//! `mk vectors` — emit the SHA-pinned mk-codec test-vector corpus. Its file name
//! holds `v0.1`, the number of the first corpus; the cards in it are version 1.
//!
//! Re-exports the conformance corpus of SPEC §10 (Reference implementation).
//!
//! The corpus JSON is re-exported from
//! `mk_codec::test_vectors::V0_1_JSON` (since mk-codec 0.3.0 / mk-cli
//! 0.3.2); the canonical file lives at `crates/mk-codec/src/test_vectors/v0.1.json`
//! and is `include_str!`-baked into mk-codec at compile time. Runtime
//! requires no fixture-path access — `cargo install mk-cli` produces a
//! fully self-contained binary.
//!
//! (Was a `SPEC §3.5.x` cite. The mk SPEC's §3.5 is "Origin path encoding"
//! and has no subsections -- that whole family of cites referred to nothing.
//! A 2026-06-10 audit repointed four of them; a 2026-08-21 review found a
//! fifth, and sweeping the class found nine. See FOLLOWUPS F-224.)

use std::path::PathBuf;

use clap::Args;
use serde_json::Value;

use crate::error::{CliError, Result};

const VECTORS_V0_1_JSON: &str = mk_codec::test_vectors::V0_1_JSON;

/// `mk vectors` arguments.
#[derive(Args, Debug)]
pub struct VectorsArgs {
    /// Indent each file that `--out` writes. On stdout the corpus is indented as it stands.
    #[arg(long)]
    pub pretty: bool,

    /// Write one `<name>.json` file for each vector into this directory (created if absent) instead of the
    /// corpus to stdout. Files that are there are replaced, and `mk: replaced N files in DIR` on stderr
    /// says so; a link there is refused, exit 8.
    #[arg(long)]
    pub out: Option<PathBuf>,
}

/// Run `mk vectors`.
pub fn run(args: VectorsArgs) -> Result<u8> {
    if let Some(dir) = args.out {
        return write_per_fixture_files(dir, args.pretty).map(|()| 0);
    }

    if args.pretty {
        let parsed: Value = serde_json::from_str(VECTORS_V0_1_JSON)
            .map_err(|e| CliError::Internal(format!("vector corpus parse: {e}")))?;
        let pretty = serde_json::to_string_pretty(&parsed)
            .map_err(|e| CliError::Internal(format!("vector corpus serialize: {e}")))?;
        println!("{pretty}");
    } else {
        print!("{VECTORS_V0_1_JSON}");
        if !VECTORS_V0_1_JSON.ends_with('\n') {
            println!();
        }
    }
    Ok(0)
}

fn write_per_fixture_files(dir: PathBuf, pretty: bool) -> Result<()> {
    let parsed: Value = serde_json::from_str(VECTORS_V0_1_JSON)
        .map_err(|e| CliError::Internal(format!("vector corpus parse: {e}")))?;
    let vectors = parsed
        .get("vectors")
        .and_then(|v| v.as_array())
        .ok_or_else(|| {
            CliError::Internal("vector corpus missing top-level `vectors` array".into())
        })?;

    let mut files = Vec::with_capacity(vectors.len());
    for v in vectors {
        let name = v
            .get("name")
            .and_then(|n| n.as_str())
            .ok_or_else(|| CliError::Internal("vector entry missing `name` field".into()))?;
        let body = if pretty {
            serde_json::to_string_pretty(v)
        } else {
            serde_json::to_string(v)
        }
        .map_err(|e| CliError::Internal(format!("vector serialize: {e}")))?;
        files.push((format!("{name}.json"), body.into_bytes()));
    }
    crate::fill_dir::fill_dir(&dir, &files)?;
    eprintln!("wrote {} vector file(s) to {}", files.len(), dir.display());
    Ok(())
}
