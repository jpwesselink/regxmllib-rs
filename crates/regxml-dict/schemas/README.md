# SMPTE ST 2001-1 document elements

The two XML Schemas that SMPTE publishes with ST 2001-1, unchanged:

| File | Document element | SHA-256 |
|---|---|---|
| `st2001-1a-2013.xsd` | ST 2001-1a, the metadictionary schema (Annex A, normative) | `a5d50fd986599460c0082ef8a59bc80310c0b6b5cb1121e87f4dca36abf4d121` |
| `st2001-1b-2013.xsd` | ST 2001-1b, the schema of baseline metadictionaries (Annex B, informative) | `00de54988e73f151c138b4a293fd647b837abaa53f41b3553c3ec792f29ef672` |

Source: <https://pub.smpte.org/pub/st2001-1/st2001-1-20150830-pub.zip>.

SMPTE licenses its XML Schemas under the BSD 3-Clause License; the
licence text is in `THIRD-PARTY-NOTICES`.

`st2001-1a-2013.xsd` has no target namespace: a schema that includes it
gives its definitions a namespace. `st2001-1b-2013.xsd` includes it in
`http://www.smpte-ra.org/schemas/2001-1b/2013/metadict`, the namespace of
metadictionary files, and `reg.xsd` of the regxml crate includes it in the
baseline namespace (ST 2001-1 §9.1 Rule 1).
