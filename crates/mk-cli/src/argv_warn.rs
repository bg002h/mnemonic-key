//! An argument that holds an ms1 string, or a BIP-39 phrase, is public the moment it is typed
//! (`mk-md-argv-ms1-unwarned`). `mk` takes neither, so the call runs on as before and stderr gets
//! a warning and the history purge block first. No message holds any part of an argument.

use std::io::Write;

use unicode_normalization::UnicodeNormalization;

const TOOL: &str = "mk";
const PHRASE_RUN: usize = 12;

const LINE_BREAK: &str = "A line break was typed inside that argument: bash and zsh keep such an \
entry on more than one history line, and the `sed` in the purge steps removes only the line that names the \
command. In those steps, in place of the `sed`, open the file \"$HISTFILE\" in an editor, delete every line \
of that entry, and save.";

/// `ms1`, then data-alphabet characters, 48 or more in all, anywhere in the argument, with
/// display separators dropped and in either case (`ms`'s rule).
fn holds_ms1(raw: &str) -> bool {
    const DATA: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
    let (mut back2, mut back1, mut run) = ('\0', '\0', 0usize);
    for c in raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-' && *c != ',')
    {
        let c = c.to_ascii_lowercase();
        if (back2, back1, c) == ('m', 's', '1') {
            run = 3;
        } else if run > 0 {
            run = if DATA.contains(c) { run + 1 } else { 0 };
        }
        if run >= 48 {
            return true;
        }
        (back2, back1) = (back1, c);
    }
    false
}

/// [`PHRASE_RUN`] or more words of one BIP-39 list in a row, anywhere in the argument.
fn holds_phrase(raw: &str) -> bool {
    let words: Vec<String> = raw
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '='))
        .map(|w| w.trim_matches(|c: char| c.is_ascii_punctuation()))
        .filter(|w| !w.is_empty())
        .map(|w| w.nfkd().collect::<String>().to_lowercase())
        .collect();
    words.len() >= PHRASE_RUN
        && bip39::Language::ALL.iter().any(|lang| {
            let mut run = 0;
            words.iter().any(|w| {
                run = if lang.find_word(w).is_some() {
                    run + 1
                } else {
                    0
                };
                run >= PHRASE_RUN
            })
        })
}

/// The warning block for this command line (`argv[0]` is the tool), or `None`. `verbs` are the
/// tool's own: only one of them is ever written into the purge pattern.
fn block(argv: &[String], verbs: &[String]) -> Option<String> {
    let surface = match argv.get(1) {
        Some(v) if verbs.contains(v) => format!("{TOOL} {v}"),
        _ => TOOL.to_string(),
    };
    let mut out = String::new();
    let mut channels: Vec<String> = Vec::new();
    let mut broken = false;
    for (position, arg) in argv.iter().enumerate().skip(1) {
        let (what, reader, channel) = if holds_ms1(arg) {
            (
                "a secret (an ms1 share)",
                "ms1 input",
                format!(
                    "none on `{surface}`, which takes no ms1 card; `ms inspect -` and \
                     `ms decode -` read one from stdin"
                ),
            )
        } else if holds_phrase(arg) {
            (
                "a secret (a BIP-39 phrase)",
                "phrase input",
                format!(
                    "none on `{surface}`, which takes no phrase; `ms encode --phrase -` reads one \
                     from stdin"
                ),
            )
        } else {
            continue;
        };
        out.push_str(&format!(
            "warning: argument {position} ({} characters) looks like {what}; it is now in your \
             shell history. It was not taken as {reader}; the channel below names what reads \
             it.\n",
            arg.chars().count()
        ));
        if !channels.contains(&channel) {
            channels.push(channel);
        }
        broken |= arg.contains('\n');
    }
    if out.is_empty() {
        return None;
    }
    out.push_str("  Use a private channel next time:\n");
    for c in channels {
        out.push_str(&format!("        {c}\n"));
    }
    out.push('\n');
    if broken {
        out.push_str(&format!("  {LINE_BREAK}\n"));
    }
    for l in mnemonic_io_lib::remedy::history_purge_block(&surface).lines() {
        out.push_str(&format!("  {l}\n"));
    }
    Some(out)
}

/// Print the warning, if this call needs one. A stderr that cannot be written adds nothing.
pub fn announce(command: &clap::Command) {
    let argv: Vec<String> = std::env::args_os()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    let verbs: Vec<String> = command
        .get_subcommands()
        .map(|s| s.get_name().to_string())
        .collect();
    if let Some(b) = block(&argv, &verbs) {
        let _ = std::io::stderr().write_all(b.as_bytes());
    }
}
