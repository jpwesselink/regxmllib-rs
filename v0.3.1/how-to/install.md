> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.1/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.1/llms-full.txt.

# Install

The command is called `regxmllib-rs`. The SMPTE registers are built into
it, so it needs no other files.

## With cargo

Needs Rust 1.86 or later.

```bash
cargo install regxmllib-cli
```

The crate `regxmllib-cli` installs the `regxmllib-rs` binary into
`~/.cargo/bin`.

## With npm

The npm package ships prebuilt binaries for macOS (x64, arm64), Linux (x64,
arm64) and Windows (x64, arm64). It needs Node.js 18 or later.

Run it without installing:

```bash
npx regxmllib-rs RegXMLDump -i video.mxf
```

Or install it:

```bash
npm install -g regxmllib-rs
```

npm installs only the binary of your platform, from one of the
`@regxmllib-rs/<os>-<arch>` packages. The Linux binaries link dynamically
against glibc.

The npm packages are released separately from the crates and can be on an
older version. `npm view regxmllib-rs version` shows the published one;
the crates' version is on [crates.io](https://crates.io/crates/regxmllib-cli).

## From source

There are no binary downloads on the GitHub releases. To get a binary
without cargo install, build it from the repository:

```bash
git clone https://github.com/jpwesselink/regxmllib-rs
cd regxmllib-rs
cargo build --release -p regxmllib-cli
```

The binary is `target/release/regxmllib-rs` (`regxmllib-rs.exe` on
Windows). Copy it anywhere on your `PATH`.

## Check

```bash
regxmllib-rs --help
```

lists the three commands. See [CLI](/regxmllib-rs/v0.3.1/reference/cli.md) for their flags.

## The library crates

To use the conversion from Rust, add the crates instead of installing the
command:

```bash
cargo add regxml regxml-dict
```

See [Embed the crates in Rust](/regxmllib-rs/v0.3.1/how-to/embed.md).
