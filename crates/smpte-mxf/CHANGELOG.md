# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.2](https://github.com/jpwesselink/regxmllib-rs/compare/smpte-mxf-v0.3.1...smpte-mxf-v0.3.2) - 2026-12-18

### Other

- Write reg.xsd from ST 2001-1 and check metadictionaries against ST 2001-1a

## [0.3.1](https://github.com/jpwesselink/regxmllib-rs/compare/smpte-mxf-v0.3.0...smpte-mxf-v0.3.1) - 2026-12-18

### Other

- Document the public API of every crate

## [0.3.0](https://github.com/jpwesselink/regxmllib-rs/compare/smpte-mxf-v0.2.3...smpte-mxf-v0.3.0) - 2026-12-18

### Other

- Generate XML Schemas per namespace, as Java regxmllib does
- Local set codings, run-in, missing PrimaryPackage, little-endian Indirect

## [0.2.2](https://github.com/jpwesselink/regxmllib-rs/compare/smpte-mxf-v0.2.1...smpte-mxf-v0.2.2) - 2026-12-16

### Other

- update Cargo.toml dependencies

## [0.2.1](https://github.com/jpwesselink/regxmllib-rs/compare/smpte-mxf-v0.2.0...smpte-mxf-v0.2.1) - 2026-12-15

### Other

- release v0.2.1

## [0.2.0](https://github.com/jpwesselink/regxmllib-rs/compare/smpte-mxf-v0.1.1...smpte-mxf-v0.2.0) - 2026-12-15

### Fixed

- *(regxml)* read only the header metadata of a partition
- *(smpte-types)* ignore the version byte in Ul::equals_ignore_version
- *(smpte-mxf)* correct Random Index Pack key per ST 377-1 Table 29

### Other

- Do not size memory from counts and lengths read from the file
- Use regxmllib's own copyright line in THIRD-PARTY-NOTICES
- ship LICENSE and THIRD-PARTY-NOTICES
- Revert "chore: bump crates to 0.1.2"
- bump crates to 0.1.2
- *(smpte-mxf)* correct ST 377-1 clause references
