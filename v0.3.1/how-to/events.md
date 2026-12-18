> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.1/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.1/llms-full.txt.

# Read the events

While it converts, regxmllib-rs reports what it runs into: a property the
registers do not know, a value of the wrong length, a strong reference to
an object that is not in the file. These reports are events. They use the
codes and severities of Java regxmllib; [Event codes](/regxmllib-rs/v0.3.1/reference/events.md)
lists them all.

## On the command line

Events go to standard error, one line each, from `INFO` up:

```bash
regxmllib-rs RegXMLDump -i resources/test-mxf/class14.mxf -o class14.xml
```

```
2026-12-18T19:21:58.087715Z  WARN regxmllib_cli: VersionByteMismatch: Property UL urn:smpte:ul:060e2b34.01010105.04030302.00000000 in file does not have the same version as in the register (0x03) (Group IADataEssenceDescriptor)
```

Each line has the code (`VersionByteMismatch`), the reason, and in brackets
where it happened. The RegXML on standard output or in `-o` is not
affected, so you can redirect the two separately.

What the command does per severity:

| Severity | Logged as | Conversion |
| - | - | - |
| Info | `INFO` | goes on |
| Warn | `WARN` | goes on |
| Error | `ERROR` | goes on |
| Fatal | `ERROR` | stops; the command exits with an error |

`Info` events are common: every property the registers do not define gives
an `UnknownProperty`. `resources/test-mxf/indirect.mxf` gives twelve.

### Filter them

`RUST_LOG` sets the level. Only warnings and errors:

```bash
RUST_LOG=warn regxmllib-rs RegXMLDump -i resources/test-mxf/indirect.mxf -o indirect.xml
```

Nothing at all:

```bash
RUST_LOG=off regxmllib-rs RegXMLDump -i resources/test-mxf/indirect.mxf -o indirect.xml
```

`NO_COLOR=1` turns off the colours, for logs that go to a file.

### Comments in the output

Where Java regxmllib keeps a note in the RegXML, regxmllib-rs writes the
same comment: an unknown property with its key and bytes, an Indirect value
of an unknown type, a strong reference whose target is missing, and so on.
The comment is next to the place it is about, so the event and the comment
tell the same thing from two sides. Some events, such as
`VersionByteMismatch`, have no comment, as in Java.

### Errors that are not events

A file the converter cannot read at all stops the command with an error
message instead of an event, for example when the partition has no header
metadata:

```
Error: RegXMLDump

Caused by:
    0: MXF to RegXML conversion
    1: no primer pack found
```

The `MissingPartitionPack`, `MissingPrimerPack` and `MissingRootObject`
codes exist for parity with Java, but regxmllib-rs reports these cases as
errors like this one.

## From Rust

Implement `EventHandler` and pass it in `MxfFragmentOptions`. The handler
sees each event and returns `Continue` or `Abort`. This one prints events
and stops at the first `Error`:

```rust
use regxml::event::EventHandlerDecision;
use regxml::{EventHandler, EventSeverity, FragmentEvent, MxfFragmentOptions};

struct StopOnError;

impl EventHandler for StopOnError {
    fn handle(&mut self, e: &FragmentEvent) -> EventHandlerDecision {
        eprintln!("{:?} {:?}: {} ({})", e.severity, e.code, e.reason, e.location);
        match e.severity {
            EventSeverity::Error | EventSeverity::Fatal => EventHandlerDecision::Abort,
            _ => EventHandlerDecision::Continue,
        }
    }
}

let options = MxfFragmentOptions {
    event_handler: Some(Box::new(StopOnError)),
    ..Default::default()
};
```

On `Abort`, `MxfFragmentBuilder::from_reader` returns an error and the
output stops where it was. Without a handler (`event_handler: None`) events
are dropped and the conversion goes on; the comments are still written.

`FragmentEvent` has four fields: `code` (an `EventCode`), `severity`,
`reason` (the message) and `location` (where, such as
`Group IADataEssenceDescriptor`).

`XmlSchemaBuilder::with_event_handler` takes the same kind of handler for
schema generation, where `UnknownType` can occur.
