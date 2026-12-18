//! Repository tasks: `cargo xtask <command>`.

mod cli_help;
mod events;
mod links;

use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let mut args = std::env::args().skip(1);
    match args.next().as_deref() {
        Some("generate-docs") => generate_docs(),
        Some(cmd) => {
            eprintln!("unknown command: {cmd}");
            usage();
            std::process::exit(1);
        }
        None => {
            usage();
            std::process::exit(1);
        }
    }
}

fn usage() {
    eprintln!("usage: cargo xtask <command>");
    eprintln!();
    eprintln!("commands:");
    eprintln!("  generate-docs  generate the docs data: event codes, CLI help");
}

/// The workspace root.
pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask is in the workspace root")
        .to_path_buf()
}

/// Where the generated docs data goes. Not committed: `npm run dev` and
/// `npm run build` in `docs/` generate it.
pub(crate) fn out_dir() -> PathBuf {
    root().join("docs/content/components/generated")
}

fn generate_docs() {
    let dir = out_dir();
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("create {}: {e}", dir.display()));
    let files = [
        ("events.json", events::json()),
        ("cli.json", cli_help::json()),
    ];
    for (name, value) in files {
        let path = dir.join(name);
        let text = serde_json::to_string_pretty(&value).expect("serialize") + "\n";
        fs::write(&path, text).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
        eprintln!("wrote {}", path.display());
    }
}
