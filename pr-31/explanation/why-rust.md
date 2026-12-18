> For AI agents: the complete documentation index is available at /regxmllib-rs/pr-31/llms.txt, the full documentation bundle is available at /regxmllib-rs/pr-31/llms-full.txt.

# Why Rust

The Java tool regxmllib works well, so why a second one? The reasons are about
where RegXML has to run and what it gets as input.

## No runtime to install

The CLI is one native binary, and the SMPTE registers are built into it. It
runs without a JVM and without any other files. On Linux it links
dynamically against glibc.

This matters most in places where installing Java is a hurdle: build
pipelines, small containers, and other people's machines.

## It runs in the browser

The crates have no system dependencies, so they also compile to
WebAssembly. [imferno](https://github.com/jpwesselink/imferno), an IMF
validator, uses them to read the header metadata of MXF files in the browser,
without uploading the files.

## Input you can't trust

An MXF file is binary input, often from somewhere else. A broken or hostile
file must not be able to corrupt memory. The crates contain no `unsafe` code,
so a bad file ends in an error or an event, not undefined behaviour. Running
out of memory or time on huge or deeply nested input is still possible and is
handled separately.

## One layer at a time

Each layer is its own crate: identifiers (`smpte-types`), KLV (`smpte-klv`),
MXF partitions (`smpte-mxf`), registers and dictionaries (`regxml-dict`), and
the RegXML mapping (`regxml`). A Rust program can use the KLV reader alone,
or only the dictionary, without pulling in the rest. See
[Layers and crates](/regxmllib-rs/pr-31/explanation/architecture.md).

## What it doesn't change

The output is the same RegXML as from any conforming implementation:
ST 2001-1 defines it, not the language. Where this implementation and the
Java tool differ, the reason is the spec, not Rust. See
[Differences from Java regxmllib](/regxmllib-rs/pr-31/explanation/java-differences.md).
