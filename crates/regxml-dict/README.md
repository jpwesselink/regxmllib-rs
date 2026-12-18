# regxml-dict

The definitions that RegXML is built from: classes, properties and types
(SMPTE ST 2001-1 §6.1). This crate reads them from two sources:

- metadictionaries, the `Extension` documents of ST 2001-1 Annex A, as Java
  regxmllib's `XMLRegistersToDict` writes them (`MetaDictionary::from_xml`,
  `MetaDictionaryCollection`);
- the SMPTE Metadata Registers themselves, the Elements (ST 335), Groups
  (ST 395) and Types (ST 2003) registers in XML (`importer::import_registers`), mapped to
  definitions as ST 2001-1 Annex C describes.

Both implement `DefinitionResolver`, which the `regxml` crate uses to look up
a definition by AUID. `LabelsRegister` reads the Labels register (ST 400) to
name the values of extendible enumerations.

A metadictionary can also be written back out (`MetaDictionary::to_xml`) or
split into one dictionary per namespace (`MetaDictionary::split_by_namespace`).

`schema` has the metadictionary schemas SMPTE publishes with ST 2001-1
(document elements ST 2001-1a and ST 2001-1b, unchanged), and
`schema::validate_metadictionary` checks a metadictionary against them.

This crate is part of [regxmllib-rs](https://github.com/jpwesselink/regxmllib-rs),
a Rust port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib) by
Pierre-Anthony Lemieux. API documentation is on
[docs.rs](https://docs.rs/regxml-dict).

## Example

Read a metadictionary and look up a class and its properties:

```rust
use regxml_dict::{Definition, DefinitionResolver, MetaDictionary};
use smpte_types::Auid;

let xml = br#"<Extension xmlns="http://www.smpte-ra.org/schemas/2001-1b/2013/metadict">
  <SchemeID>urn:uuid:e9ad45b5-abdb-5f16-7ffc-ff560e475a87</SchemeID>
  <SchemeURI>http://www.smpte-ra.org/reg/335/2012</SchemeURI>
  <MetaDefinitions>
    <ClassDefinition>
      <Identification>urn:smpte:ul:060e2b34.027f0101.05310101.00000000</Identification>
      <Symbol>DMCVTGenericSet1</Symbol>
      <IsConcrete>false</IsConcrete>
    </ClassDefinition>
    <PropertyDefinition>
      <Identification>urn:smpte:ul:060e2b34.0101010e.05310101.00000000</Identification>
      <Symbol>ApplicationIdentifier</Symbol>
      <Type>urn:smpte:ul:060e2b34.01040101.01010100.00000000</Type>
      <IsOptional>false</IsOptional>
      <IsUniqueIdentifier>false</IsUniqueIdentifier>
      <LocalIdentification>13825</LocalIdentification>
      <MemberOf>urn:smpte:ul:060e2b34.027f0101.05310101.00000000</MemberOf>
    </PropertyDefinition>
  </MetaDefinitions>
</Extension>"#;

let dict = MetaDictionary::from_xml(xml).unwrap();
assert_eq!(dict.definition_count(), 2);

// The key of a local set (byte 6 = 53h) finds the class too.
let key = Auid::from_urn("urn:smpte:ul:060e2b34.02530101.05310101.00000000").unwrap();
let Some(Definition::Class(class)) = dict.get_definition(&key) else {
    panic!("not a class");
};
assert_eq!(class.symbol, "DMCVTGenericSet1");

for id in dict.get_members_of(class) {
    let property = dict.get_definition(&id).unwrap();
    assert_eq!(property.symbol(), "ApplicationIdentifier");
}
```

## Licence

MIT. Third-party material and its licences are listed in
[THIRD-PARTY-NOTICES](https://github.com/jpwesselink/regxmllib-rs/blob/main/THIRD-PARTY-NOTICES).
