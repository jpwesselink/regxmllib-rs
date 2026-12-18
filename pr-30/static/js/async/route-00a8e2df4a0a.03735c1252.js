"use strict";(self.rspackChunkregxmllib_rs_docs=self.rspackChunkregxmllib_rs_docs||[]).push([["a"],{lM(e,r,s){s.N(r);var t=s.r("X"),a=s.r("l4");function i(e){let r={a:"a",code:"code",h1:"h1",h2:"h2",li:"li",p:"p",ul:"ul",...a.R(),...e.components};return(0,t.jsxs)(t.Fragment,{children:[(0,t.jsxs)(r.h1,{id:"what-regxml-is",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#what-regxml-is",children:"#"}),"What RegXML is"]}),`
`,(0,t.jsxs)(r.p,{children:[`An MXF file (SMPTE ST 377-1) starts with header metadata: a set of objects
that describe the file. There is a `,(0,t.jsx)(r.code,{children:"Preface"}),`, packages for the material and
its source, tracks with sequences of clips, and descriptors that say what
the essence is (picture size, sample rate, compression). The objects are
stored as KLV local sets (SMPTE ST 336): binary keys, lengths and values,
with two-byte tags that a primer pack maps to full 16-byte keys.`]}),`
`,(0,t.jsx)(r.p,{children:`None of that is readable without knowing what each key means. The meaning is
in the SMPTE Metadata Registers: the Groups register defines the classes,
the Elements register the properties, the Types register the data types,
and the Labels register the labels used as values.`}),`
`,(0,t.jsx)(r.p,{children:`RegXML, defined by SMPTE ST 2001-1, is the XML form of this data. Its data
mapping rules say how each object, property and value becomes XML:`}),`
`,(0,t.jsxs)(r.ul,{children:[`
`,(0,t.jsxs)(r.li,{children:[`an object becomes an element named after its class
(`,(0,t.jsx)(r.code,{children:"<SourcePackage>"}),");"]}),`
`,(0,t.jsxs)(r.li,{children:[`a property becomes a child element named after the property
(`,(0,t.jsx)(r.code,{children:"<PackageID>"}),");"]}),`
`,(0,t.jsxs)(r.li,{children:[`a value is written according to its type: integers as numbers, ULs and
UUIDs as URNs, enumerations by name, records such as `,(0,t.jsx)(r.code,{children:"Rational"}),` as text
(`,(0,t.jsx)(r.code,{children:"24000/1001"}),"), strong references as the nested object."]}),`
`]}),`
`,(0,t.jsxs)(r.p,{children:[`Names are qualified by the namespace of the register entry they come from,
for example `,(0,t.jsx)(r.code,{children:"http://www.smpte-ra.org/reg/335/2012"}),` for properties of the
2012 Elements register. ST 2001-1 also has model mapping rules, which turn
the definitions into an XML Schema that RegXML can be validated against.`]}),`
`,(0,t.jsx)(r.p,{children:`The result is the same metadata in a form that ordinary XML tools can read,
compare, search and validate, without an MXF parser.`}),`
`,(0,t.jsxs)(r.h2,{id:"fragments-and-documents",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#fragments-and-documents",children:"#"}),"Fragments and documents"]}),`
`,(0,t.jsxs)(r.p,{children:[`ST 2001-1 describes whole RegXML documents and fragments of them. Like Java
regxmllib, regxmllib-rs writes fragments: one root object (the `,(0,t.jsx)(r.code,{children:"Preface"}),`,
or an essence descriptor with `,(0,t.jsx)(r.code,{children:"-ed"}),`) and everything it references. See
`,(0,t.jsx)(r.a,{href:"/reference/rules.html",children:"ST 2001-1 rules"})," for the rules it applies."]}),`
`,(0,t.jsxs)(r.h2,{id:"metadictionaries",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#metadictionaries",children:"#"}),"Metadictionaries"]}),`
`,(0,t.jsxs)(r.p,{children:[`ST 2001-1 describes definitions in metadictionaries: XML files with the
classes, properties and types of one namespace. Java regxmllib's
`,(0,t.jsx)(r.code,{children:"XMLRegistersToDict"}),` makes them from the SMPTE registers, and its
`,(0,t.jsx)(r.code,{children:"RegXMLDump"}),` reads them. regxmllib-rs reads the registers directly, or
metadictionaries when you give them. See
`,(0,t.jsx)(r.a,{href:"/how-to/own-registers.html",children:"Use your own registers"}),"."]}),`
`,(0,t.jsxs)(r.h2,{id:"further-reading",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#further-reading",children:"#"}),"Further reading"]}),`
`,(0,t.jsxs)(r.ul,{children:[`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.a,{href:"https://github.com/sandflow/regxmllib",rel:"noopener noreferrer",target:"_blank",children:"sandflow/regxmllib"}),`, the Java
reference implementation by Pierre-Anthony Lemieux.`]}),`
`,(0,t.jsx)(r.li,{children:"SMPTE ST 2001-1, XML Representation of SMPTE Registered Data (RegXML)."}),`
`,(0,t.jsx)(r.li,{children:"SMPTE ST 377-1, MXF File Format Specification."}),`
`,(0,t.jsxs)(r.li,{children:[`The SMPTE Metadata Registers at
`,(0,t.jsx)(r.a,{href:"https://registry.smpte-ra.org",rel:"noopener noreferrer",target:"_blank",children:"registry.smpte-ra.org"}),"."]}),`
`]})]})}function n(){let e=arguments.length>0&&void 0!==arguments[0]?arguments[0]:{},{wrapper:r}={...a.R(),...e.components};return r?(0,t.jsx)(r,{...e,children:(0,t.jsx)(i,{...e})}):i(e)}n.__RSPRESS_PAGE_META={},n.__RSPRESS_PAGE_META["explanation%2Fregxml.md"]={toc:[{id:"fragments-and-documents",text:"Fragments and documents",depth:2},{id:"metadictionaries",text:"Metadictionaries",depth:2},{id:"further-reading",text:"Further reading",depth:2}],title:"What RegXML is",headingTitle:"What RegXML is",frontmatter:{title:"What RegXML is",description:"How SMPTE ST 2001-1 maps the binary metadata of MXF files to XML."}},s.d(r,{},{default:n})}}]);