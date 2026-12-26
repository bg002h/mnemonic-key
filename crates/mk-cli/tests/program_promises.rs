//! Promises of the program as a whole: the numbers in each verb's
//! `Exit status:` line, no core file, no output that is lost with exit 0, and
//! no file outside the directory that a verb was given.

#[cfg(unix)]
use std::path::Path;
use std::process::Command;
#[cfg(unix)]
use std::process::Output;
#[cfg(target_os = "linux")]
use std::process::Stdio;

fn mk() -> Command {
    Command::new(env!("CARGO_BIN_EXE_mk"))
}

fn text(b: &[u8]) -> String {
    String::from_utf8(b.to_vec()).unwrap()
}

/// M15: the numbers that each verb's help says it can end with. A number changed
/// in a help line fails here; the runs behind the numbers are in
/// `exit_codes_spec.rs` and in the tests of each verb.
#[test]
fn each_exit_status_line_has_the_numbers_of_its_verb() {
    // The numbers a sentence begins with, and the sums it gives as examples.
    let want: [(&str, &[u32]); 10] = [
        ("encode", &[0, 1, 1, 2, 8, 32, 64]),
        ("decode", &[0, 2, 16, 32, 64]),
        ("inspect", &[0, 2, 16, 32, 64]),
        ("verify", &[0, 1, 2, 16, 16, 17, 18, 32, 64]),
        ("vectors", &[0, 8, 32, 64]),
        ("gui-schema", &[0, 32, 64]),
        ("address", &[0, 2, 8, 16, 18, 24, 32, 64]),
        ("derive", &[0, 2, 16, 18, 32, 64]),
        ("gen-man", &[0, 8, 32, 64]),
        ("repair", &[0, 16, 22, 16, 4, 2, 2, 32, 64]),
    ];
    let root = text(&mk().arg("--help").output().unwrap().stdout);
    let listed: Vec<&str> = root
        .lines()
        .skip_while(|l| *l != "Commands:")
        .skip(1)
        .take_while(|l| !l.is_empty())
        .filter_map(|l| l.split_whitespace().next())
        .filter(|verb| *verb != "help")
        .collect();
    let named: Vec<&str> = want.iter().map(|(verb, _)| *verb).collect();
    assert_eq!(listed, named[..9], "every verb, and then the hidden repair");
    for (verb, numbers) in want {
        let help = text(&mk().args([verb, "--help"]).output().unwrap().stdout);
        let line = &help[help.find("Exit status:").unwrap()..];
        let found: Vec<u32> = line
            .split(|c: char| !c.is_ascii_digit())
            .filter_map(|n| n.parse().ok())
            .collect();
        assert_eq!(found, numbers, "{verb}: {line}");
    }
}

/// N10: `mk` takes no secret, so its legend speaks of none.
#[test]
fn the_legend_names_only_what_mk_refuses() {
    let help = text(&mk().arg("--help").output().unwrap().stdout);
    assert!(
        help.contains("8 refused (network mismatch, unsafe output)"),
        "{help}"
    );
}

/// `main` turns core files off: Linux then gives the process's `environ` to
/// root. The files belong to this user before, so a call taken out of `main`
/// is seen.
#[cfg(target_os = "linux")]
#[test]
fn a_running_mk_is_not_dumpable() {
    use std::os::unix::fs::MetadataExt;
    // SAFETY: geteuid takes nothing and cannot fail.
    if unsafe { libc::geteuid() } == 0 {
        return; // root's own process cannot show the change of owner
    }
    let mut child = mk()
        .args(["decode", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let environ = format!("/proc/{}/environ", child.id());
    let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let mut owner = 1;
    while owner != 0 && std::time::Instant::now() < end {
        std::thread::sleep(std::time::Duration::from_millis(5));
        owner = std::fs::metadata(&environ).unwrap().uid();
    }
    drop(child.stdin.take());
    child.wait().unwrap();
    assert_eq!(owner, 0, "core files are on while mk waits for its input");
}

const XPUB: &str = "xpub6BmeGmRo4LosAcU21HDaGcvtaQ7GrqQcY48nBkE22qM6KVwQUjRJ1BGzk84SFVHgLcd61Vcnhr8petHexjjn5WbQ9PriVrRhphw4oCp2z6a";

fn encode(more: &[&str]) -> Vec<String> {
    [
        &[
            "encode",
            "--xpub",
            XPUB,
            "--origin-path",
            "m/84h/0h/0h",
            "--privacy-preserving",
            "--untied",
        ][..],
        more,
    ]
    .concat()
    .into_iter()
    .map(String::from)
    .collect()
}

/// A closed stdout named with `--out` loses the card as a closed stdout does,
/// and is as little a success.
#[cfg(unix)]
#[test]
fn out_to_a_closed_stdout_is_32() {
    let run = |args: &[String]| -> Output {
        Command::new("sh")
            .args(["-c", "exec \"$0\" \"$@\" >&-", env!("CARGO_BIN_EXE_mk")])
            .args(args)
            .output()
            .unwrap()
    };
    for name in ["/dev/stdout", "/dev/fd/1", "/proc/self/fd/1"] {
        if !Path::new(name).exists() {
            continue;
        }
        for more in [&["--out", name][..], &["--out", name, "--json"]] {
            let o = run(&encode(more));
            assert_eq!(o.status.code(), Some(32), "{name}: {}", text(&o.stderr));
            let lost = "mk: cannot write the output: ";
            assert_eq!(text(&o.stderr).matches(lost).count(), 1, "{name}");
        }
    }
    // Open, it takes the card.
    let o = mk()
        .args(encode(&["--out", "/dev/stdout"]))
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    assert!(text(&o.stdout).starts_with("mk1"));
}

/// M16: `gen-man` and `vectors` write plain files into the directory they were
/// given, say when they replace one, and touch nothing when a name there is a
/// link or something else.
#[cfg(unix)]
#[test]
fn the_verbs_that_fill_a_directory_do_not_follow_a_link() {
    let count = |dir: &Path| std::fs::read_dir(dir).unwrap().count();
    for (verb, name) in [
        ("gen-man", "mk-decode.1"),
        ("vectors", "V1_bip48_mainnet_1_tie_with_fp.json"),
    ] {
        let d = tempfile::tempdir().unwrap();
        let dir = d.path().join("a new/dir");
        let run = || mk().args([verb, "--out"]).arg(&dir).output().unwrap();
        let o = run();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        let all = count(&dir);
        assert!(all > 8 && dir.join(name).is_file(), "{verb}: {all}");
        assert!(!text(&o.stderr).contains("replaced"), "{}", text(&o.stderr));

        std::fs::write(dir.join(name), "old").unwrap();
        let o = run();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        let said = format!("mk: replaced {all} files in '{}'\n", dir.display());
        assert!(text(&o.stderr).contains(&said), "{}", text(&o.stderr));
        assert_eq!(count(&dir), all, "{verb} left a file behind");
        assert_ne!(std::fs::read_to_string(dir.join(name)).unwrap(), "old");

        let target = d.path().join("target");
        std::fs::write(&target, "mine").unwrap();
        for kind in ["link", "fifo", "directory"] {
            let _ = std::fs::remove_file(dir.join(name));
            match kind {
                "link" => std::os::unix::fs::symlink(&target, dir.join(name)).unwrap(),
                "fifo" => {
                    let o = Command::new("mkfifo").arg(dir.join(name)).status().unwrap();
                    assert!(o.success());
                }
                _ => std::fs::create_dir(dir.join(name)).unwrap(),
            }
            let other = dir.join(if verb == "gen-man" {
                "mk.1"
            } else {
                "N1_invalid_hrp.json"
            });
            std::fs::write(&other, "stays").unwrap();
            let o = run();
            assert_eq!(
                o.status.code(),
                Some(8),
                "{verb} {kind}: {}",
                text(&o.stderr)
            );
            assert_eq!(
                text(&o.stderr),
                format!(
                    "error: {name} in the --out directory is a link or not a regular file, so \
                     nothing was written. Move it away, or name another directory.\n"
                )
            );
            assert_eq!(std::fs::read_to_string(&other).unwrap(), "stays");
            assert_eq!(std::fs::read_to_string(&target).unwrap(), "mine");
        }
    }
}

/// The man pages are for every user of the machine, as any file that a program
/// makes: their mode is the one the shell's umask gives.
#[cfg(unix)]
#[test]
fn a_man_page_can_be_read_by_all() {
    use std::os::unix::fs::PermissionsExt;
    let d = tempfile::tempdir().unwrap();
    let o = Command::new("sh")
        .args([
            "-c",
            "umask 022; exec \"$0\" gen-man --out \"$1\"",
            env!("CARGO_BIN_EXE_mk"),
        ])
        .arg(d.path())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
    let mode = std::fs::metadata(d.path().join("mk.1"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o644);
}

/// N13: `--pretty` changes the files of `--out`; the corpus on stdout is
/// indented as it stands. The help says so, and calls the corpus by its token.
#[test]
fn the_help_of_vectors_is_true() {
    let out = |args: &[&str]| mk().args(args).output().unwrap().stdout;
    assert_eq!(out(&["vectors"]), out(&["vectors", "--pretty"]));
    let help = text(&out(&["vectors", "--help"]));
    let flat = help.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(!flat.contains("v0.1"), "{flat}");
    assert!(
        flat.contains(
            "Indent each file that `--out` writes. On stdout the corpus is indented as it stands"
        ),
        "{flat}"
    );
}

/// N9: the help of `encode` is for the person who runs it.
#[test]
fn the_help_of_encode_holds_no_note_of_its_builders() {
    let help = text(&mk().args(["encode", "--help"]).output().unwrap().stdout);
    for note in ["SPEC", "operator", "P3", "tidy", "2026"] {
        assert!(!help.contains(note), "{note}: {help}");
    }
}

/// I-2: the help says what correction does, where it ends, and what to do.
#[test]
fn the_help_says_what_correction_cannot_do() {
    for verb in ["decode", "inspect", "verify"] {
        let help = text(&mk().args([verb, "--help"]).output().unwrap().stdout);
        let flat = help.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            flat.contains(
                "Wrong characters: mk puts right up to 4 in each string and says so. With 5 or \
                 more, a string can rarely be read as another valid one; a hash over the whole \
                 card stands behind that. Compare what mk reads with the wallet."
            ),
            "{verb}: {help}"
        );
    }
}

/// N1: a card with nothing given to compare is not said to match.
#[test]
fn verify_says_what_it_compared() {
    let card = |ties: &[&str]| -> Vec<String> {
        let mut args = encode(&[]);
        args.pop();
        args.extend(ties.iter().map(|s| s.to_string()));
        let o = mk().args(args).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        text(&o.stdout).lines().map(String::from).collect()
    };
    let (tied, untied) = (card(&["--tie", "1a2b3c4d"]), card(&["--untied"]));
    let given = " (and any --xpub / --origin-* / --tie / --untied / --from-md1 inputs match)";
    for (card, more, want) in [
        (
            &tied,
            &[][..],
            ". Nothing was given to compare the card with",
        ),
        (&untied, &[], ". Nothing was given to compare the card with"),
        (&tied, &["--xpub", XPUB], given),
        (&tied, &["--tie", "1a2b3c4d"], given),
        (
            &untied,
            &["--origin-path", "m/84h/0h/0h"],
            ". The card names no wallet; only the values you gave were compared with it",
        ),
    ] {
        let o = mk().arg("verify").args(card).args(more).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        assert_eq!(
            text(&o.stdout),
            format!("OK: mk1 string(s) decode cleanly{want}\n")
        );
    }
}

/// The pinned set id: what the warning says of the card is what the verbs do,
/// and the way out makes the card without a warning.
#[test]
fn the_warning_of_a_pinned_set_id_is_true() {
    let run = |args: &[String]| {
        let o = mk().args(args).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{}", text(&o.stderr));
        (text(&o.stdout), text(&o.stderr))
    };
    let (pinned, err) = run(&encode(&["--chunk-set-id", "12345"]));
    let derived = err.split("content-derived id ").nth(1).unwrap()[..5].to_string();
    assert!(
        err.starts_with(&format!(
            "warning: --chunk-set-id pins 12345 in place of the content-derived id {derived}. mk \
             warns of it each time it reads the card. This is for test fixtures, not for a plate. \
             For a plate, leave --chunk-set-id out: mk then derives the id from the content, as \
             mnemonic bundle does for its cards. Do not type the derived id into the flag: one \
             wrong character makes a card that mk warns of.\n"
        )),
        "{err}"
    );
    for verb in [
        &["decode"][..],
        &["inspect"],
        &["verify"],
        &["address"],
        &["derive", "--index", "0"],
    ] {
        let args: Vec<String> = verb
            .iter()
            .map(|s| s.to_string())
            .chain(pinned.lines().map(String::from))
            .collect();
        assert!(
            run(&args).1.contains("stamped chunk-set id (12345)"),
            "{verb:?}"
        );
    }
    let (card, err) = run(&encode(&[]));
    assert!(!err.contains("chunk-set"), "{err}");
    let args: Vec<String> = ["decode".to_string()]
        .into_iter()
        .chain(card.lines().map(String::from))
        .collect();
    assert!(
        !run(&args).1.contains("chunk-set"),
        "the way out leads to a clean card"
    );
}
