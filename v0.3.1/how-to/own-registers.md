> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.1/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.1/llms-full.txt.

# Use your own registers

By default `regxmllib-rs` uses the SMPTE registers built into it. Use your
own when the file has properties or classes the built-in registers lack,
or to pin the output to a given version of the registers.

## With SMPTE register files

Pass the Elements, Groups and Types registers with `-d`, as files or as a
directory:

```bash
regxmllib-rs RegXMLDump -d resources/registers/ -i resources/test-mxf/video1.mxf
```

```bash
regxmllib-rs RegXMLDump \
  -d my-registers/Elements.xml my-registers/Groups.xml my-registers/Types.xml \
  -i video.mxf
```

A directory stands for all `*.xml` files in it. The registers are the XML
files published at [registry.smpte-ra.org](https://registry.smpte-ra.org).

## With metadictionaries

`-d` also takes metadictionaries, the files Java regxmllib's
`XMLRegistersToDict` writes, one per namespace. The repository has the set
Java's tests use:

```bash
regxmllib-rs RegXMLDump -d resources/regxml-dicts/ -i resources/test-mxf/video1.mxf
```

regxmllib-rs tells the two kinds apart by their content. Give one kind per
call; a mix is refused:

```
-d mixes metadictionaries (…) and SMPTE registers (…); give one kind
```

## Label names

The names in the comments after extendible enumeration values come from the
Labels register. To use another one, pass it with `-l`; you can pass more
than one, and their entries are merged:

```bash
regxmllib-rs RegXMLDump -l my-registers/Labels.xml -i video.mxf
```

`-d` and `-l` are independent: `-d` alone still uses the built-in Labels
register, `-l` alone the built-in Elements, Groups and Types.

## Unknown properties

A property the registers do not define is not dropped. It becomes a comment
with its key and bytes, and an `UnknownProperty` event. From
`resources/test-mxf/indirect.mxf`, which has private properties:

```xml
<!--Unknown property
Key: urn:uuid:f36546b1-387c-4ee9-8c70-a718467ae486
Data: 0000001900000001-->
```

Many such comments mean the registers do not fit the file, or (with
metadictionaries) that a namespace is missing.

## For schemas

`GenerateDictionaryXMLSchema` takes the same `-d`. See
[Generate XML Schemas](/regxmllib-rs/v0.3.1/how-to/generate-xsd.md).

## From Rust

Load the files yourself and pass the dictionary to the builder:

```rust
use regxml_dict::importer::import_registers;
use regxml_dict::MetaDictionaryCollection;

// SMPTE registers: one dictionary.
let dict = import_registers(&[&elements, &groups, &types])?;

// Metadictionaries: one per namespace, in a collection.
let dicts = MetaDictionaryCollection::from_xml_slices(&[&md1, &md2])?;
```

Both implement `DefinitionResolver`, which `MxfFragmentBuilder` takes.
