//! The `--help` output of the `regxmllib-rs` binary and its subcommands,
//! for the CLI reference page.

use std::process::Command;

use serde_json::{json, Value};

/// The subcommands, in the order the binary lists them.
pub(crate) const SUBCOMMANDS: [&str; 3] = [
    "RegXMLDump",
    "XMLRegistersToDict",
    "GenerateDictionaryXMLSchema",
];

/// `regxmllib-rs <args>`, built from this workspace; its stdout.
fn run(args: &[&str]) -> String {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(cargo)
        .current_dir(crate::root())
        .args([
            "run",
            "--quiet",
            "-p",
            "regxmllib-cli",
            "--bin",
            "regxmllib-rs",
            "--",
        ])
        .args(args)
        .output()
        .expect("run regxmllib-rs");
    assert!(
        out.status.success(),
        "regxmllib-rs {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("UTF-8 help")
}

pub(crate) fn json() -> Value {
    let mut commands = serde_json::Map::new();
    commands.insert("regxmllib-rs".to_owned(), json!(run(&["--help"])));
    for sub in SUBCOMMANDS {
        commands.insert(sub.to_owned(), json!(run(&[sub, "--help"])));
    }
    Value::Object(commands)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_page_shows_the_help_of_every_subcommand() {
        let page = std::fs::read_to_string(crate::root().join("docs/content/reference/cli.mdx"))
            .expect("docs/content/reference/cli.mdx");
        for sub in std::iter::once("regxmllib-rs").chain(SUBCOMMANDS) {
            assert!(
                page.contains(&format!("<CliHelp command=\"{sub}\"")),
                "cli.mdx must show the help of {sub}"
            );
        }
    }
}
