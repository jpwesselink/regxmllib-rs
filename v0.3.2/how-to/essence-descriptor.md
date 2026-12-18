> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.2/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.2/llms-full.txt.

# Dump only the EssenceDescriptor

To get the description of the essence (picture size, sample rate, coding)
without the packages and tracks around it, use `-ed`:

```bash
regxmllib-rs RegXMLDump -ed -i resources/test-mxf/video1.mxf -o video1-ed.xml
```

The root element is now the descriptor, with its sub-descriptors inside it:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<ns1:CDCIDescriptor xmlns:reg="http://www.smpte-ra.org/schemas/2001-1b/2013/baseline" xmlns:ns1="http://www.smpte-ra.org/reg/395/2014/13/1/aaf">
  <ns2:InstanceID xmlns:ns2="http://www.smpte-ra.org/reg/335/2012">urn:uuid:43d44909-14fa-4248-4589-f561298eae7f</ns2:InstanceID>
  <ns2:ContainerFormat xmlns:ns2="http://www.smpte-ra.org/reg/335/2012">urn:smpte:ul:060e2b34.04010107.0d010301.020c0100</ns2:ContainerFormat>
  <ns2:LinkedTrackID xmlns:ns2="http://www.smpte-ra.org/reg/335/2012">2</ns2:LinkedTrackID>
  <ns2:SubDescriptors xmlns:ns2="http://www.smpte-ra.org/reg/335/2012">
    <ns1:JPEG2000SubDescriptor ...>
```

`-ed` takes the first essence descriptor set in the header metadata, in
file order. It recognises the descriptor classes of the MXF baseline, such
as `CDCIDescriptor`, `RGBADescriptor` and `WAVEPCMDescriptor`. A descriptor
of a class outside that group is not found at present: for
`resources/test-mxf/class14.mxf`, whose descriptor is an
`IADataEssenceDescriptor`, the command stops with
`no root object found in header metadata`. Use `-all` for such a file; the
descriptor is in the output under its track's package.

## Take it from the footer

The header partition of a file that was still being written can be
incomplete. The footer partition, when it has header metadata, holds the
final version. A common call for the descriptor is:

```bash
regxmllib-rs RegXMLDump -ed -auto -i resources/test-mxf/video1.mxf
```

`-auto` uses the footer partition if it has header metadata, and the
header partition otherwise. `-footer` uses the footer only and fails when
it has no header metadata:

```bash
regxmllib-rs RegXMLDump -ed -footer -i resources/test-mxf/escape-chars.mxf
```

```
Error: RegXMLDump

Caused by:
    0: MXF to RegXML conversion
    1: no primer pack found
```

`-header` (the default) uses the header partition.

## From Rust

Set `root_mode` to `RootMode::EssenceDescriptor`:

```rust
use regxml::{MxfFragmentOptions, PartitionTarget, RootMode};

let options = MxfFragmentOptions {
    partition: PartitionTarget::Auto,
    root_mode: RootMode::EssenceDescriptor,
    ..Default::default()
};
```

The rest is as in [RegXML from Rust code](/regxmllib-rs/v0.3.2/tutorials/first-dump-library.md).
