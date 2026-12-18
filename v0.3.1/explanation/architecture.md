> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.1/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.1/llms-full.txt.

# Layers and crates

regxmllib-rs follows the structure of Java regxmllib, split into one crate
per layer. Each crate depends only on the layers below it, so a program
that only reads MXF partitions does not pull in the RegXML code.

```
smpte-types → smpte-klv → smpte-mxf → regxml-dict → regxml → regxmllib-cli
```

## The layers

**smpte-types** holds the identifiers: `Ul` (Universal Label), `Uuid`,
`Auid` (either of the two), `Idau`, `Umid`, and `HalfFloat`. They parse from
and print to the URN forms RegXML uses (`urn:smpte:ul:…`, `urn:uuid:…`,
`urn:smpte:umid:…`).

**smpte-klv** reads KLV (ST 336): keys, BER lengths, values, and local sets
whose two-byte tags a `LocalTagRegister` maps back to full keys. It reads a
stream one triplet at a time and limits the size of a value it will load.

**smpte-mxf** knows the MXF file structure (ST 377-1): partition packs,
the primer pack, the Random Index Pack, fill items, and how to find the
header and footer partitions, including past a run-in.

**regxml-dict** knows the definitions: it imports the SMPTE registers or
metadictionaries into class, property and type definitions, and answers
lookups through the `DefinitionResolver` trait. It also reads the Labels
register.

**regxml** does the conversion. `FragmentBuilder` applies the data mapping
rules to one object and what it references. `MxfFragmentBuilder` drives a
whole file: find the partition, read its metadata, pick the root, call the
fragment builder. `XmlSchemaBuilder` applies the model mapping rules.

**regxmllib-cli** is the `regxmllib-rs` command. It parses Java-style flags,
loads the built-in or given registers, logs events, and writes the files.

## A conversion, step by step

For `regxmllib-rs RegXMLDump -i video1.mxf`:

1. The command loads the built-in Elements, Groups and Types registers into
   one dictionary (`regxml-dict`), and the Labels register for names.
2. `MxfFragmentBuilder` seeks to the header partition (`smpte-mxf`),
   skipping a run-in if there is one.
3. It reads the KLVs of the header metadata (`smpte-klv`): the primer pack
   first, then each set, stopping at the end of the header metadata or at
   the first essence, index or partition key. Fill items are skipped.
4. It finds the root: the `Preface`, or with `-ed` the first essence
   descriptor.
5. `FragmentBuilder` writes the root as XML. For each property it looks up
   the definition, writes the value by its type, and follows strong
   references into nested objects. What it cannot handle becomes an event
   and, where Java does the same, a comment.

The definitions decide the names and types. Apart from the keys it needs to
find the root (the `Preface` and the essence descriptor classes), the code
has no built-in list of MXF classes. That is why other registers or
metadictionaries change the output (see
[Use your own registers](/regxmllib-rs/v0.3.1/how-to/own-registers.md)).

## Safety limits

MXF files come from anywhere, so the reader bounds what it does: it stops at
the end of the header metadata, refuses a value larger than 256 MiB, and
stops when an object is reached by a second strong reference, which would
otherwise let a small file expand into a very large output.
