//! FIX_stdio_contract (§6j J2, J3, J4, J8): the pieces `mk`'s stdin and `--out`
//! handling share: the J2 refusal texts and ordinals (D1, D3), the J3 terminal
//! hint (D5), the J4 BOM strip (D6), the §6h path word for the replace notice
//! (D11) and the stream-alias test (D10).

use std::io::IsTerminal;
use std::path::Path;

use crate::error::CliError;

/// The place word for the `n`th place (1-based): `first` to `tenth`, then the
/// numeral with its English suffix (`11th`, `12th`, `13th`, `21st`, `22nd`,
/// `23rd`, `101st`, `111th`).
pub fn ordinal(n: usize) -> String {
    const WORDS: [&str; 10] = [
        "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
        "tenth",
    ];
    if (1..=10).contains(&n) {
        return WORDS[n - 1].to_string();
    }
    let suffix = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// `<J2p>` (D1): two places read stdin and one of them is an mk1 positional,
/// which is never a file name, so the remedy is to give `-` once.
pub fn j2p_error(a: &str, b: &str) -> CliError {
    CliError::UsageError(format!(
        "{a} and {b} both read stdin, and stdin can be read once. Give `-` once."
    ))
}

/// `<J2>` (D3): both places take a file, so the §6j J2 remedy applies.
pub fn j2_error(a: &str, b: &str) -> CliError {
    CliError::UsageError(format!(
        "{a} and {b} both read stdin, and stdin can be read once. Give `-` to one of them and a file to the other."
    ))
}

/// D5 (§6j J3): when stdin is a terminal, one stderr line saying what is read
/// and how to end it. The terminal is not touched, so what is typed is shown.
/// The line holds no input.
pub fn stdin_hint(what: &str, flag: &str) {
    if std::io::stdin().is_terminal() {
        eprintln!(
            "mk: reading {what} from stdin — end with Ctrl-D. (Or give it with {flag} FILE.)"
        );
    }
}

/// D6 (§6j J4): one leading U+FEFF removed, as a borrowed slice, so no second
/// copy of the text is made.
pub fn strip_bom(s: &str) -> &str {
    s.strip_prefix('\u{feff}').unwrap_or(s)
}

/// One shell word for a path printed in a line (§6h; the same rule as me's
/// `shell_word`). `None` is the placeholder: a path that is not UTF-8, or holds
/// an ASCII control character or a backslash, is not rendered, so the line never
/// names a different file. A leading `-` gets `./`. A path made only of
/// `A-Z a-z 0-9 _ . / , : @ + -` prints as is; anything else is single-quoted,
/// each `'` written `'\''`. An empty path is quoted too, so it stays one word.
pub fn shell_word(path: &Path) -> Option<String> {
    let s = path.to_str()?;
    if s.chars().any(|c| c.is_ascii_control() || c == '\\') {
        return None;
    }
    let s = if s.starts_with('-') {
        format!("./{s}")
    } else {
        s.to_string()
    };
    let plain = |c: char| c.is_ascii_alphanumeric() || "_./,:@+-".contains(c);
    Some(if !s.is_empty() && s.chars().all(plain) {
        s
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    })
}

// `stdio_alias_of`, `spelled_alias` and `alias_fd` are a copy, kept line for
// line, of the private functions of the same names in the vendored
// mnemonic-io-lib (`vendor/mnemonic-io-lib/src/write.rs`, lines 157-237), which
// `write_private` uses to decide whether `--out` is a stream alias. Drop the
// copy when io-lib exports them. On a target that is not unix there is no alias.

/// The descriptor `p` names: as given, or as its canonical parent joined with
/// its name (`/dev/./stdout`, or `d/1` with `d` -> `/dev/fd`).
#[cfg(unix)]
fn spelled_alias(p: &Path) -> Option<i32> {
    if let Some(n) = alias_fd(p) {
        return Some(n);
    }
    let dir = match p.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    // The name itself must exist: `/dev/fd/1/.` has file_name `1` but is
    // ENOTDIR to the kernel.
    std::fs::symlink_metadata(p).ok()?;
    alias_fd(&std::fs::canonicalize(dir).ok()?.join(p.file_name()?))
}

/// The descriptor `path` reaches: itself, or a hop of its last component's
/// symlink chain (at most 40 hops). `Some` means `path` names a standard
/// stream (or another descriptor of this process).
#[cfg(unix)]
pub fn stdio_alias_of(path: &Path) -> Option<i32> {
    let mut p = path.to_path_buf();
    for _ in 0..=40 {
        if let Some(n) = spelled_alias(&p) {
            return Some(n);
        }
        if !std::fs::symlink_metadata(&p).ok()?.file_type().is_symlink() {
            return None;
        }
        let link = std::fs::read_link(&p).ok()?;
        p = if link.is_absolute() {
            link
        } else {
            p.parent()?.join(link)
        };
    }
    None
}

#[cfg(not(unix))]
pub fn stdio_alias_of(_path: &Path) -> Option<i32> {
    None
}

/// The descriptor of THIS process `p` names as spelled: 0, 1, 2 for
/// `/dev/stdin|stdout|stderr`; N for `/dev/fd/N` and `/proc/W/fd/N`, W = `self`,
/// `thread-self`, this pid, `self/task/T` or `<this pid>/task/T`. N and T are
/// digits, and the name must exist, so a closed N, another process's thread T
/// or `/dev/fd/01` is `None`. So is every other path.
#[cfg(unix)]
fn alias_fd(p: &Path) -> Option<i32> {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let s = p.to_str()?;
    match s {
        "/dev/stdin" => return Some(0),
        "/dev/stdout" => return Some(1),
        "/dev/stderr" => return Some(2),
        _ => {}
    }
    let n = match s.strip_prefix("/dev/fd/") {
        Some(n) => n,
        None => {
            let (who, n) = s.strip_prefix("/proc/")?.rsplit_once("/fd/")?;
            let who = match who.split_once("/task/") {
                Some((w, t)) if digits(t) && w != "thread-self" => w,
                Some(_) => return None,
                None => who,
            };
            // This process's pid as THIS /proc numbers it: getpid() differs in a
            // pid namespace that kept its parent's /proc.
            let me = std::fs::read_link("/proc/self").ok()?;
            if who != "self" && who != "thread-self" && Path::new(who) != me {
                return None;
            }
            n
        }
    };
    if !digits(n) {
        return None;
    }
    let fd = n.parse().ok()?;
    std::fs::symlink_metadata(p).ok()?;
    Some(fd)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bom_removed_once() {
        assert_eq!(strip_bom("\u{feff}x"), "x");
        assert_eq!(strip_bom("\u{feff}\u{feff}x"), "\u{feff}x");
        assert_eq!(strip_bom("x"), "x");
    }

    #[test]
    fn shell_word_quotes_and_prefixes() {
        let w = |s: &str| shell_word(Path::new(s));
        assert_eq!(w("r.txt").as_deref(), Some("r.txt"));
        assert_eq!(w("-r.txt").as_deref(), Some("./-r.txt"));
        assert_eq!(w("a b.txt").as_deref(), Some("'a b.txt'"));
        assert_eq!(w("it's").as_deref(), Some("'it'\\''s'"));
    }

    #[test]
    fn shell_word_placeholder_for_unprintable_paths() {
        for s in ["a\tb", "a\nb", "a\u{1b}b", "a\u{7f}b", "a\\b"] {
            assert_eq!(shell_word(Path::new(s)), None, "{s:?}");
        }
    }

    #[test]
    fn stdin_ordinals() {
        let want = [
            (1, "first"),
            (10, "tenth"),
            (11, "11th"),
            (12, "12th"),
            (13, "13th"),
            (21, "21st"),
            (22, "22nd"),
            (23, "23rd"),
            (101, "101st"),
            (111, "111th"),
        ];
        for (n, w) in want {
            assert_eq!(ordinal(n), w, "{n}");
        }
    }

    #[test]
    #[cfg(unix)]
    fn stdio_alias_matches_io_lib() {
        assert_eq!(stdio_alias_of(Path::new("/dev/stdin")), Some(0));
        assert_eq!(stdio_alias_of(Path::new("/dev/fd/0")), Some(0));
        assert_eq!(stdio_alias_of(Path::new("/dev/stdout")), Some(1));
        #[cfg(target_os = "linux")]
        assert_eq!(stdio_alias_of(Path::new("/proc/self/fd/1")), Some(1));
        assert_eq!(stdio_alias_of(Path::new("/dev/shm/x")), None);
        assert_eq!(stdio_alias_of(Path::new("r.txt")), None);
    }
}
