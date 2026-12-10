//! Batch key-record input for `mk encode --keys` (F-223).
//!
//! `mk encode` mints ONE card per invocation, so an N-cosigner backup is N
//! invocations and every operator journey wraps it in a shell loop. This module
//! is the loop, moved inside the tool.
//!
//! **Record format is BIP-380 origin notation**, one per line:
//!
//! ```text
//! [73c5da0a/48'/0'/0'/2']xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB…
//! ```
//!
//! Chosen over three parallel repeatable flags (`--xpub` × N, `--origin-path`
//! × N, …) because parallel lists can desync, and a desync here does not fail
//! — it mints a card naming the WRONG master. The same reasoning put
//! `card-index.txt` on the mk1 string rather than on key order in
//! `mnemonic-engrave`'s pathological journey, after an ordering assumption
//! captioned 30 plates with the wrong cosigner. One record carries its
//! fingerprint, path and key together, so they cannot be misaligned BY THE
//! TOOL the way three parallel lists can.
//!
//! Records are compared pairwise (FIX_mk_fe_keyed_policy 2.2): a repeated
//! record, one key under two origins and one origin with two keys are refused.
//! What this does NOT do is check that a record is internally truthful. A
//! record pairing a real xpub with a DIFFERENT key's fingerprint and path is
//! accepted whenever the xpub's own depth still matches and no keyed policy states
//! that key's origin (the encoder checks
//! depth and child number, not whose key it is), so two same-depth cosigners
//! can be crossed by an operator editing the file. The earlier wording here
//! claimed records "cannot come apart", which over-claims a real but narrower
//! guarantee (R1, 2026-08-21). What DOES catch a crossed record is
//! `mk decode` on the emitted card, or the origin each card now reports in
//! `--json`.
//!
//! Blank lines and `#` comments are ignored, so a key list can be annotated.

use bitcoin::bip32::{DerivationPath, Fingerprint, Xpub};

use crate::cmd::{parse_derivation_path, parse_fingerprint, parse_xpub_normalized};
use crate::error::{CliError, Result};

/// One cosigner key: an xpub plus the origin it was derived at.
#[derive(Debug, Clone)]
pub struct KeyRecord {
    pub fingerprint: Fingerprint,
    pub path: DerivationPath,
    pub xpub: Xpub,
}

/// Parse one BIP-380 origin-notation record: `[fingerprint/path]xpub`.
pub fn parse_key_record(line: &str) -> Result<KeyRecord> {
    let s = line.trim();
    // Bug hunt 2026-11-25 mk#4 (and review r1 I1): no refusal here quotes the
    // record, except that an invalid key in a `[fp/path]<key>` record reaches
    // `invalid_xpub`, which shows its first four characters and its length
    // (review r2 M1, FOLLOWUPS mk-bh1125-r2-m1-keyfile-four-char-head). The
    // wrong file holds anything -- a WIF, a seed phrase, a wallet export --
    // and the caller already names the file and the line, so the shape of the
    // problem is all an error needs. A private extended key gets its own fixed
    // message first.
    if crate::slip132::contains_private_key_text(s) {
        return Err(crate::slip132::private_key_refusal());
    }
    let usage = || {
        CliError::Invalid(format!(
            "expected BIP-380 origin notation `[fingerprint/path]xpub`; this record \
             ({} characters) does not have that shape (the record is not shown)",
            s.chars().count()
        ))
    };

    let rest = s.strip_prefix('[').ok_or_else(usage)?;
    let (origin, xpub_str) = rest.split_once(']').ok_or_else(usage)?;

    // A key card always carries a path, so a bare `[fingerprint]` is refused
    // rather than defaulted to `m` -- a card engraved at the wrong depth is
    // indistinguishable from a correct one until recovery fails.
    let (fp_str, path_rest) = origin.split_once('/').ok_or_else(|| {
        // Quote the origin only when it is a fingerprint (8 hex characters).
        let fp = if origin.len() == 8 && origin.chars().all(|c| c.is_ascii_hexdigit()) {
            origin
        } else {
            "73c5da0a"
        };
        CliError::Invalid(format!(
            "the record's origin has no derivation path; a key card must declare one \
             (e.g. `[{fp}/48'/0'/0'/2']`)"
        ))
    })?;

    // Reject a use-site suffix (`…]xpub…/0/*`). That is where a key is USED in
    // a policy, not where it was derived; accepting it silently would engrave
    // an origin the wallet never had.
    if xpub_str.contains('/') {
        return Err(CliError::Invalid(
            "the record's key carries a derivation suffix; `--keys` records hold an \
             ORIGIN and a bare xpub, not a use-site path"
                .into(),
        ));
    }
    if xpub_str.is_empty() {
        return Err(CliError::Invalid(
            "the record declares an origin but no xpub".into(),
        ));
    }

    // The flag-oriented parsers quote their input; a record is not re-quoted.
    let fingerprint = parse_fingerprint(fp_str).map_err(|_| {
        CliError::Invalid(
            "the record's origin fingerprint is not 8 hex characters (the record is not shown)"
                .into(),
        )
    })?;
    let path = parse_derivation_path(&format!("m/{path_rest}")).map_err(|_| {
        CliError::Invalid(
            "the record's origin derivation path does not parse (the record is not shown)".into(),
        )
    })?;
    let xpub = parse_xpub_normalized(xpub_str, Some(&path))?;
    Ok(KeyRecord {
        fingerprint,
        path,
        xpub,
    })
}

/// Read key records from `path`, or from stdin when `path` is `-`.
///
/// Errors name the source and the 1-based LINE NUMBER. A key list is edited by
/// hand and a rejected record is the common case, so "which line" is the whole
/// value of the message.
///
/// `flag` is the flag the CALLER was given -- `--keys` or, as of P3, `--in`.
/// It is a parameter rather than a constant because printing one flag's name
/// out of another flag's mouth sends an operator to edit a command line they
/// did not type: the same defect F-294 files against the shared crate's refusal
/// text, one binary smaller.
///
/// Input encoding (B1, FIX_mk_fa_line_readers): a leading UTF-8 BOM is removed
/// and CRLF is a line end; any other CR, any other line-break character, and
/// any U+FEFF after the first character, is refused naming its line, before
/// comments are stripped.
pub fn read_key_records(path: &str, flag: &str) -> Result<Vec<KeyRecord>> {
    let (buf, source) = if path == "-" {
        crate::stdio_contract::stdin_hint("the key records, one per line,", flag);
        let mut buf = String::new();
        std::io::Read::read_to_string(&mut std::io::stdin(), &mut buf)?;
        (buf, "<stdin>".to_string())
    } else {
        let buf = std::fs::read_to_string(path)
            .map_err(|e| CliError::reading(&format!("the {flag} file"), &e))?;
        // MKE-W2: a path is argument text, so a message names it `file`.
        (buf, "file".to_string())
    };

    // A key file is authored by hand, often on another machine. Two encodings
    // used to fail with a message that never named the cause (R2, 2026-08-21):
    //
    //   * a UTF-8 BOM makes the first record start with U+FEFF, so it does not
    //     begin with `[` and was reported as bad BIP-380 notation;
    //   * a CR-only file (classic Mac line endings) has no `\n` at all, so
    //     `lines()` yields ONE line and every record after the first vanishes
    //     into it -- a SHORT BUNDLE, which is the failure mode this project
    //     most wants to be loud.
    //
    // CRLF is a line end and any other CR, line break or U+FEFF is refused: see
    // `refuse_line_encoding`, the one rule both line readers share.
    let buf = buf.strip_prefix('\u{feff}').unwrap_or(&buf);
    if buf.contains('\r') && !buf.contains('\n') {
        return Err(CliError::Invalid(format!(
            "{flag} {source}: the file uses CR-only line endings (classic Mac), so every \
             record after the first would be read as part of line 1. Convert it to LF or \
             CRLF."
        )));
    }

    refuse_line_encoding(buf, |line, o| match o {
        LineOffence::BareCr => format!(
            "{flag} {source}:{line}: this line holds a carriage return (CR) with no line feed \
             (LF) after it, so the text after the CR would be read as part of line {line} and \
             a key record after it could be lost. Convert the file to LF or CRLF line endings."
        ),
        LineOffence::StrayBom => format!("{flag} {source}:{line}: {BOM_TEXT}"),
        LineOffence::Break(what) => format!(
            "{flag} {source}:{line}: this line holds a {what}, a line break this reader does \
             not split lines on, so the text after it would be read as part of line {line} \
             and a key record after it could be lost. Replace it with an ordinary line end \
             (LF or CRLF)."
        ),
    })?;

    let mut out = Vec::new();
    // 1-based file line of each record (blank and comment lines count), for
    // the pairwise checks below.
    let mut lines: Vec<usize> = Vec::new();
    for (i, raw) in buf.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let rec = parse_key_record(line)
            .map_err(|e| e.prefixed(&format!("{flag} {source}:{}: ", i + 1)))?;
        out.push(rec);
        lines.push(i + 1);
    }
    check_record_set(&out, &lines, &format!("{flag} {source}"))?;
    if out.is_empty() {
        return Err(CliError::Invalid(format!(
            "{flag} {source}: no key records found (blank lines and `#` comments are ignored)"
        )));
    }
    Ok(out)
}

/// The text after `<flag> <source>:<n>: ` for a stray U+FEFF (both readers).
pub(crate) const BOM_TEXT: &str = "this line holds a byte-order mark (U+FEFF), which is accepted \
only as the first character of the file. Joining two files can leave the second file's mark inside \
the result: if the mark starts the line, delete it; if other text comes before it on the line, \
replace it with a line break.";

/// What `refuse_line_encoding` found.
pub(crate) enum LineOffence {
    /// A CR not immediately followed by LF (a CR last in the input counts).
    BareCr,
    /// A U+FEFF anywhere in the input it is given.
    StrayBom,
    /// VT, FF, NEL, LS or PS; the payload names it.
    Break(&'static str),
}

/// The one input-encoding rule of both line readers (B1,
/// FIX_mk_fa_line_readers). The caller has already removed a leading BOM; CRLF is
/// fine here (a CR before LF is not an offence). Scans from the
/// start for the first bare CR, other line break or stray BOM and refuses it
/// (exit 2, an invalid input) with `text(line, offence)`, where `line` is 1 plus the number of
/// LF before it. Runs before any line is parsed, stripped or skipped.
pub(crate) fn refuse_line_encoding(
    buf: &str,
    text: impl Fn(usize, &LineOffence) -> String,
) -> Result<()> {
    let mut line = 1usize;
    let mut it = buf.chars().peekable();
    while let Some(c) = it.next() {
        let o = match c {
            '\n' => {
                line += 1;
                continue;
            }
            '\r' if it.peek() == Some(&'\n') => continue,
            '\r' => LineOffence::BareCr,
            '\u{feff}' => LineOffence::StrayBom,
            '\u{000B}' => LineOffence::Break("vertical tab (U+000B)"),
            '\u{000C}' => LineOffence::Break("form feed (U+000C)"),
            '\u{0085}' => LineOffence::Break("next-line character (U+0085)"),
            '\u{2028}' => LineOffence::Break("line separator (U+2028)"),
            '\u{2029}' => LineOffence::Break("paragraph separator (U+2029)"),
            _ => continue,
        };
        return Err(CliError::Invalid(text(line, &o)));
    }
    Ok(())
}

/// An origin as BIP-380 notation, `[<fp>/<path>]` (an empty path renders `[fp/]`).
fn fmt_origin(r: &KeyRecord) -> String {
    format!(
        "[{}/{}]",
        crate::cmd::fmt_fingerprint(&r.fingerprint),
        r.path
    )
}

/// Compare every pair of records (FIX_mk_fe_keyed_policy 2.2). For j = 2nd..last
/// and i = 1st..j-1, the first matching pair is refused at record j's line.
/// Same key = equal 65-byte identity; same origin = equal fingerprint and path.
fn check_record_set(recs: &[KeyRecord], lines: &[usize], source: &str) -> Result<()> {
    for j in 1..recs.len() {
        for i in 0..j {
            let same_key = crate::cmd::xpub_identity_65(&recs[i].xpub)
                == crate::cmd::xpub_identity_65(&recs[j].xpub);
            let same_origin =
                recs[i].fingerprint == recs[j].fingerprint && recs[i].path == recs[j].path;
            let (lj, li) = (lines[j], lines[i]);
            let msg = match (same_key, same_origin) {
                (true, true) => format!(
                    "{source}:{lj}: this record repeats line {li}; a key is carded once, so a \
                     repeated record is refused and no card was minted."
                ),
                (true, false) => format!(
                    "{source}:{lj}: this record's key is also on line {li}, with origin {}; one \
                     key has one origin, so the two records contradict each other and no card \
                     was minted.",
                    fmt_origin(&recs[i])
                ),
                (false, true) => format!(
                    "{source}:{lj}: this record's origin {} is also on line {li}, with a \
                     different key; one origin derives one key (BIP 32), so the two records \
                     contradict each other and no card was minted.",
                    fmt_origin(&recs[j])
                ),
                (false, false) => continue,
            };
            return Err(CliError::Invalid(msg));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const XPUB: &str = "xpub6DkFAXWQ2dHxq2vatrt9qyA3bXYU4ToWQwCHbf5XB2mSTexcHZCeKS1VZYcPoBd5X8yVcbXFHJR9R8UCVpt82VX1VhR28mCyxUFL4r6KFrf";

    #[test]
    fn parses_bip380_origin_notation() {
        let r = parse_key_record(&format!("[73c5da0a/48'/0'/0'/2']{XPUB}")).unwrap();
        assert_eq!(r.fingerprint.to_string(), "73c5da0a");
        assert_eq!(r.path.to_string(), "48'/0'/0'/2'");
        assert_eq!(r.xpub.to_string(), XPUB);
    }

    #[test]
    fn accepts_h_hardened_marker() {
        let r = parse_key_record(&format!("[73c5da0a/48h/0h/0h/2h]{XPUB}")).unwrap();
        assert_eq!(r.path.to_string(), "48'/0'/0'/2'");
    }

    #[test]
    fn rejects_missing_brackets() {
        let e = parse_key_record(XPUB).unwrap_err();
        assert!(
            e.message().contains("BIP-380 origin notation"),
            "{}",
            e.message()
        );
    }

    #[test]
    fn rejects_origin_without_path() {
        let e = parse_key_record(&format!("[73c5da0a]{XPUB}")).unwrap_err();
        assert!(
            e.message().contains("no derivation path"),
            "{}",
            e.message()
        );
    }

    #[test]
    fn rejects_use_site_suffix() {
        let e = parse_key_record(&format!("[73c5da0a/48'/0'/0'/2']{XPUB}/0/*")).unwrap_err();
        assert!(e.message().contains("derivation suffix"), "{}", e.message());
    }

    #[test]
    fn rejects_origin_with_no_key() {
        let e = parse_key_record("[73c5da0a/48'/0'/0'/2']").unwrap_err();
        assert!(e.message().contains("no xpub"), "{}", e.message());
    }
}
