"use strict";(self.rspackChunkregxmllib_rs_docs=self.rspackChunkregxmllib_rs_docs||[]).push([["vj"],{hr(e,r,s){s.N(r);var t=s.r("X"),i=s.r("l4");function n(e){let r={a:"a",code:"code",h1:"h1",h2:"h2",li:"li",p:"p",strong:"strong",ul:"ul",...i.R(),...e.components};return(0,t.jsxs)(t.Fragment,{children:[(0,t.jsxs)(r.h1,{id:"differences-from-java-regxmllib",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#differences-from-java-regxmllib",children:"#"}),"Differences from Java regxmllib"]}),`
`,(0,t.jsxs)(r.p,{children:["regxmllib-rs is a port of ",(0,t.jsx)(r.a,{href:"https://github.com/sandflow/regxmllib",rel:"noopener noreferrer",target:"_blank",children:"sandflow/regxmllib"}),`
by Pierre-Anthony Lemieux. Its test suite converts the MXF files in
`,(0,t.jsx)(r.code,{children:"resources/test-mxf/"}),` and compares the result with the RegXML Java
regxmllib wrote for them: elements, attributes, text and comments.`]}),`
`,(0,t.jsx)(r.p,{children:`The aim is the same output as Java. Where Java and the text of SMPTE ST
2001-1 or ST 377-1 disagree, regxmllib-rs follows the standard. This page
lists those places, and the other differences.`}),`
`,(0,t.jsxs)(r.h2,{id:"where-regxmllib-rs-follows-the-standard",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#where-regxmllib-rs-follows-the-standard",children:"#"}),"Where regxmllib-rs follows the standard"]}),`
`,(0,t.jsxs)(r.p,{children:[(0,t.jsxs)(r.strong,{children:[(0,t.jsx)(r.code,{children:"reg:escaped"}),", not ",(0,t.jsx)(r.code,{children:"reg:escape"}),"."]}),` Text with characters XML cannot hold
is escaped as `,(0,t.jsx)(r.code,{children:"$#x…;"}),`, and the element is marked. Java marks it with
`,(0,t.jsx)(r.code,{children:'reg:escape="true"'}),`. ST 2001-1 (2013 and 2015, rules 5.1 and 5.12) and the
baseline schema `,(0,t.jsx)(r.code,{children:"reg.xsd"})," name the attribute ",(0,t.jsx)(r.code,{children:"reg:escaped"}),`, and
regxmllib-rs writes that. The `,(0,t.jsx)(r.code,{children:"escape-chars.xml"}),` reference file in the
repository was changed to match, and now validates against the schema.`]}),`
`,(0,t.jsxs)(r.p,{children:[(0,t.jsx)(r.strong,{children:"UL or UUID in an IDAU."}),` An IDAU holds either a UL or a UUID with its
halves swapped. It is a UL when bit 7 of byte 9 is clear: that byte is the
first byte of the UL's second half, or of the UUID's first half, where it
says which. Java's `,(0,t.jsx)(r.code,{children:"IDAU.isUL"}),` tests byte 10, which in a UUID can be
anything.`]}),`
`,(0,t.jsxs)(r.p,{children:[(0,t.jsx)(r.strong,{children:"Run-in and footer offsets."}),` An MXF file may start with a run-in before
the header partition. The `,(0,t.jsx)(r.code,{children:"FooterPartition"}),` offset in the header partition
pack, and the offsets in the Random Index Pack, count from the first byte of
the header partition pack key (ST 377-1:2019, 6.3, Table 30), so the run-in
length has to be added to both. Java adds it to `,(0,t.jsx)(r.code,{children:"FooterPartition"})," only."]}),`
`,(0,t.jsxs)(r.p,{children:[(0,t.jsx)(r.strong,{children:"Boolean."}),` A Boolean is true for any value but 0 (ST 377-1). Java has a
check for this, but it compares the element type (`,(0,t.jsx)(r.code,{children:"UInt8"}),") with ",(0,t.jsx)(r.code,{children:"Boolean"}),`
and so never applies.`]}),`
`,(0,t.jsxs)(r.h2,{id:"where-regxmllib-rs-does-more",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#where-regxmllib-rs-does-more",children:"#"}),"Where regxmllib-rs does more"]}),`
`,(0,t.jsxs)(r.ul,{children:[`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsxs)(r.strong,{children:[(0,t.jsx)(r.code,{children:"-auto"})," falls back to the header."]}),` It reads the footer partition if it
has header metadata, and the header partition otherwise. In Java the
retry does not happen.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Opaque, Stream and LensSerialFloat values"}),` are written as hexadecimal.
Java stops with an error.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Reading is bounded."}),` It stops at the end of the header metadata
(`,(0,t.jsx)(r.code,{children:"HeaderByteCount"}),`) or at the first essence, index or partition key, and
refuses values over 256 MiB.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Strong references."}),` An object reached by a second strong reference
stops the conversion with an error, instead of being written again; a
file crafted that way could otherwise grow to gigabytes of XML. A cycle
is cut with a `,(0,t.jsx)(r.code,{children:"CircularStrongReference"})," event, as in Java."]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Version bytes."}),` Keys are matched to register entries regardless of
the version byte, with a `,(0,t.jsx)(r.code,{children:"VersionByteMismatch"})," warning."]}),`
`]}),`
`,(0,t.jsxs)(r.h2,{id:"where-the-output-differs",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#where-the-output-differs",children:"#"}),"Where the output differs"]}),`
`,(0,t.jsxs)(r.ul,{children:[`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Baseline namespace."})," The ",(0,t.jsx)(r.code,{children:"reg:"}),` prefix is bound to
`,(0,t.jsx)(r.code,{children:"http://www.smpte-ra.org/schemas/2001-1b/2013/baseline"}),`. Java uses a
namespace under its own domain. The reference files in the repository use
the regxmllib-rs namespace.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Namespace prefixes"})," differ (",(0,t.jsx)(r.code,{children:"ns1"}),", ",(0,t.jsx)(r.code,{children:"ns2"})," where Java writes ",(0,t.jsx)(r.code,{children:"r0"}),`,
`,(0,t.jsx)(r.code,{children:"r1"}),"). Prefixes carry no meaning in XML."]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"No header comments."})," Java starts its output with comments (",(0,t.jsx)(r.code,{children:"Created"}),`,
`,(0,t.jsx)(r.code,{children:"From"}),", ",(0,t.jsx)(r.code,{children:"Partition"}),", ",(0,t.jsx)(r.code,{children:"By"}),"); regxmllib-rs writes none."]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Weak references."}),` Java renders the stored bytes as the unique
identifier type of the target class; regxmllib-rs looks up the target
object in the file and writes its unique identifier. On the test files
the result is the same.`]}),`
`]}),`
`,(0,t.jsxs)(r.h2,{id:"the-command-line",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#the-command-line",children:"#"}),"The command line"]}),`
`,(0,t.jsxs)(r.ul,{children:[`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Registers built in."}),` The SMPTE Elements, Groups, Types and Labels
registers are in the binary, so `,(0,t.jsx)(r.code,{children:"-d"})," and ",(0,t.jsx)(r.code,{children:"-l"})," are optional."]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"No compile step."})," ",(0,t.jsx)(r.code,{children:"RegXMLDump"})," and ",(0,t.jsx)(r.code,{children:"GenerateDictionaryXMLSchema"}),` read
the SMPTE registers directly; Java needs metadictionaries from
`,(0,t.jsx)(r.code,{children:"XMLRegistersToDict"})," first. Java's metadictionaries still work with ",(0,t.jsx)(r.code,{children:"-d"}),"."]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"One output file."})," ",(0,t.jsx)(r.code,{children:"XMLRegistersToDict"})," writes one ",(0,t.jsx)(r.code,{children:"metadict.xml"}),`
instead of one file per namespace. Its SchemeID and SchemeURI are
empty, and it has the 6-byte integer type `,(0,t.jsx)(r.code,{children:"UInt48"}),`, so it does not follow
the metadictionary schema of ST 2001-1 (document element ST 2001-1a).`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Metadictionaries are checked."})," Metadictionaries given with ",(0,t.jsx)(r.code,{children:"-d"}),` are
validated against document elements ST 2001-1a and ST 2001-1b; a
violation is logged as a warning and the metadictionary is used all the
same. Java does not check them. Java's metadictionaries pass.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsxs)(r.strong,{children:["No ",(0,t.jsx)(r.code,{children:"GenerateXMLSchemaDocuments"}),"."]}),` It writes the XSD of Java's
metadictionary format from its JAXB classes, and is not ported.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Extras:"})," ",(0,t.jsx)(r.code,{children:"-o"})," for the output file, several ",(0,t.jsx)(r.code,{children:"-l"}),` files, lower-case
aliases for the subcommands, and events logged to standard error.`]}),`
`]}),`
`,(0,t.jsxs)(r.h2,{id:"xml-schemas",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#xml-schemas",children:"#"}),"XML Schemas"]}),`
`,(0,t.jsxs)(r.p,{children:[(0,t.jsx)(r.code,{children:"GenerateDictionaryXMLSchema"}),` writes the same set of files as Java's. The
schemas differ in a few places:`]}),`
`,(0,t.jsxs)(r.ul,{children:[`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Indirect"})," (rule 6.5) has mixed content and ",(0,t.jsx)(r.code,{children:'processContents="skip"'}),`, as
ST 2001-1 gives it. Java leaves both out, so its schema rejects an
Indirect value that is text.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:(0,t.jsx)(r.code,{children:"reg:uid"})}),` is required on a class only if its unique identifier
property is required. If the property is optional, so is `,(0,t.jsx)(r.code,{children:"reg:uid"}),`,
because an object without the property has no value for it.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Integer types of other sizes"})," than 1, 2, 4 or 8 bytes (",(0,t.jsx)(r.code,{children:"UInt48"}),` in the
current registers) get a range check. Java does not know these types.`]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:(0,t.jsx)(r.code,{children:"reg.xsd"})}),` is written from the schema fragments of ST 2001-1 clause 9
(Rules 1, 2 and 6.8.1), not taken from Java. A comment at its top lists
where it departs from the fragments as printed: `,(0,t.jsx)(r.code,{children:"PackageIDType"}),` and
`,(0,t.jsx)(r.code,{children:"HexByteArrayType"}),` have no leading space in their patterns, and the
`,(0,t.jsx)(r.code,{children:"restriction"})," of ",(0,t.jsx)(r.code,{children:"ByteOrderType"}),` is closed. Java keeps the space in
`,(0,t.jsx)(r.code,{children:"PackageIDType"}),"."]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"The metadictionary schema."})," ",(0,t.jsx)(r.code,{children:"reg.xsd"}),` includes
`,(0,t.jsx)(r.code,{children:"st2001-1a-2013.xsd"}),`, the metadictionary schema of ST 2001-1 Annex A, as
Rule 1 asks, and the command writes that file next to it. Java's
`,(0,t.jsx)(r.code,{children:"reg.xsd"})," leaves the include out."]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.strong,{children:"Order."}),` Definitions are written in order of symbol, so the output does
not depend on hash order, and there is no `,(0,t.jsx)(r.code,{children:"Created:"})," date comment."]}),`
`]}),`
`,(0,t.jsxs)(r.h2,{id:"known-gaps",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#known-gaps",children:"#"}),"Known gaps"]}),`
`,(0,t.jsx)(r.p,{children:"Places where regxmllib-rs does not follow ST 2001-1 yet:"}),`
`,(0,t.jsxs)(r.ul,{children:[`
`,(0,t.jsx)(r.li,{children:`Extendible enumeration values are written as a UL with the name in a
comment, where rule 5.3 asks for the name. Java does the same, and the schemas
(rule 6.3) accept any AUID to match.`}),`
`,(0,t.jsxs)(r.li,{children:["Opaque values lack ",(0,t.jsx)(r.code,{children:"reg:actualType"})," and ",(0,t.jsx)(r.code,{children:"reg:byteOrder"}),` (rule 5.7), and
Stream values are written in place instead of by entity reference or
XLink (rule 5.11). Java stops with an error on both.`]}),`
`]}),`
`,(0,t.jsxs)(r.p,{children:["See ",(0,t.jsx)(r.a,{href:"/reference/rules.html",children:"ST 2001-1 rules"})," for the full list."]})]})}function a(){let e=arguments.length>0&&void 0!==arguments[0]?arguments[0]:{},{wrapper:r}={...i.R(),...e.components};return r?(0,t.jsx)(r,{...e,children:(0,t.jsx)(n,{...e})}):n(e)}a.__RSPRESS_PAGE_META={},a.__RSPRESS_PAGE_META["explanation%2Fjava-differences.md"]={toc:[{id:"where-regxmllib-rs-follows-the-standard",text:"Where regxmllib-rs follows the standard",depth:2},{id:"where-regxmllib-rs-does-more",text:"Where regxmllib-rs does more",depth:2},{id:"where-the-output-differs",text:"Where the output differs",depth:2},{id:"the-command-line",text:"The command line",depth:2},{id:"xml-schemas",text:"XML Schemas",depth:2},{id:"known-gaps",text:"Known gaps",depth:2}],title:"Differences from Java regxmllib",headingTitle:"Differences from Java regxmllib",frontmatter:{title:"Differences from Java regxmllib",description:"Where regxmllib-rs output and behaviour differ from the Java reference implementation, and why."}},s.d(r,{},{default:a})}}]);