//! `mk gen-man` — self-emit roff man pages from the compiled clap `Command`
//! tree.
//!
//! Writes one `*.1` page per (nested) subcommand into `--out <DIR>`. The pages
//! are clap-generated, hence **binary-faithful by construction** — there is no
//! content-fidelity gate (the page cannot drift from the binary's actual flag
//! surface).
//!
//! [`pages`] walks the tree as `clap_mangen::generate_to` does and keeps the
//! pages in memory: `generate_to` opens each file itself and writes through a
//! link. `disable_help_subcommand(true)` comes BEFORE `cmd.build()`; the other
//! way round `build` has made a `help` pseudo-subcommand tree by then, and the
//! output gets spurious `*-help*.1` pages.

use std::path::PathBuf;

use clap::CommandFactory;

use crate::error::Result;

/// `mk gen-man` arguments.
#[derive(clap::Args, Debug)]
pub struct GenManArgs {
    /// Directory to write `*.1` man pages into (created if absent). Pages that are there are replaced, and
    /// `mk: replaced N files in DIR` on stderr says so; a link there is refused, exit 8.
    #[arg(long, value_name = "DIR")]
    pub out: PathBuf,
}

/// Run `mk gen-man`.
pub fn run(args: GenManArgs) -> Result<u8> {
    let mut root = crate::Cli::command().disable_help_subcommand(true);
    root.build();
    let mut files = Vec::new();
    pages(&root, &mut files)?;
    crate::fill_dir::fill_dir(&args.out, &files)?;
    Ok(0)
}

/// The page of `cmd` and of every subcommand that is not hidden.
fn pages(cmd: &clap::Command, files: &mut Vec<(String, Vec<u8>)>) -> Result<()> {
    for sub in cmd.get_subcommands().filter(|s| !s.is_hide_set()) {
        pages(sub, files)?;
    }
    let man = clap_mangen::Man::new(cmd.clone());
    let mut page = Vec::new();
    man.render(&mut page)?;
    files.push((man.get_filename(), page));
    Ok(())
}
