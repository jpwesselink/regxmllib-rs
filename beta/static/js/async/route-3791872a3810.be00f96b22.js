"use strict";(self.rspackChunkregxmllib_rs_docs=self.rspackChunkregxmllib_rs_docs||[]).push([["c8"],{PY(e,s,t){t.N(s);var r=t.r("X"),i=t.r("l4");function a(e){let s={a:"a",code:"code",h1:"h1",h2:"h2",li:"li",ol:"ol",p:"p",pre:"pre",span:"span",strong:"strong",...i.R(),...e.components};return(0,r.jsxs)(r.Fragment,{children:[(0,r.jsxs)(s.h1,{id:"layers-and-crates",children:[(0,r.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#layers-and-crates",children:"#"}),"Layers and crates"]}),`
`,(0,r.jsx)(s.p,{children:`regxmllib-rs follows the structure of Java regxmllib, split into one crate
per layer. Each crate depends only on the layers below it, so a program
that only reads MXF partitions does not pull in the RegXML code.`}),`
`,(0,r.jsx)(r.Fragment,{children:(0,r.jsx)(s.pre,{className:"shiki css-variables",style:{backgroundColor:"var(--shiki-background)",color:"var(--shiki-foreground)"},tabIndex:"0",lang:"txt",children:(0,r.jsx)(s.code,{children:(0,r.jsx)(s.span,{className:"line",children:(0,r.jsx)(s.span,{children:"smpte-types → smpte-klv → smpte-mxf → regxml-dict → regxml → regxmllib-cli"})})})})}),`
`,(0,r.jsxs)(s.h2,{id:"the-layers",children:[(0,r.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#the-layers",children:"#"}),"The layers"]}),`
`,(0,r.jsxs)(s.p,{children:[(0,r.jsx)(s.strong,{children:"smpte-types"})," holds the identifiers: ",(0,r.jsx)(s.code,{children:"Ul"})," (Universal Label), ",(0,r.jsx)(s.code,{children:"Uuid"}),`,
`,(0,r.jsx)(s.code,{children:"Auid"})," (either of the two), ",(0,r.jsx)(s.code,{children:"Idau"}),", ",(0,r.jsx)(s.code,{children:"Umid"}),", and ",(0,r.jsx)(s.code,{children:"HalfFloat"}),`. They parse from
and print to the URN forms RegXML uses (`,(0,r.jsx)(s.code,{children:"urn:smpte:ul:…"}),", ",(0,r.jsx)(s.code,{children:"urn:uuid:…"}),`,
`,(0,r.jsx)(s.code,{children:"urn:smpte:umid:…"}),")."]}),`
`,(0,r.jsxs)(s.p,{children:[(0,r.jsx)(s.strong,{children:"smpte-klv"}),` reads KLV (ST 336): keys, BER lengths, values, and local sets
whose two-byte tags a `,(0,r.jsx)(s.code,{children:"LocalTagRegister"}),` maps back to full keys. It reads a
stream one triplet at a time and limits the size of a value it will load.`]}),`
`,(0,r.jsxs)(s.p,{children:[(0,r.jsx)(s.strong,{children:"smpte-mxf"}),` knows the MXF file structure (ST 377-1): partition packs,
the primer pack, the Random Index Pack, fill items, and how to find the
header and footer partitions, including past a run-in.`]}),`
`,(0,r.jsxs)(s.p,{children:[(0,r.jsx)(s.strong,{children:"regxml-dict"}),` knows the definitions: it imports the SMPTE registers or
metadictionaries into class, property and type definitions, and answers
lookups through the `,(0,r.jsx)(s.code,{children:"DefinitionResolver"}),` trait. It also reads the Labels
register.`]}),`
`,(0,r.jsxs)(s.p,{children:[(0,r.jsx)(s.strong,{children:"regxml"})," does the conversion. ",(0,r.jsx)(s.code,{children:"FragmentBuilder"}),` applies the data mapping
rules to one object and what it references. `,(0,r.jsx)(s.code,{children:"MxfFragmentBuilder"}),` drives a
whole file: find the partition, read its metadata, pick the root, call the
fragment builder. `,(0,r.jsx)(s.code,{children:"XmlSchemaBuilder"})," applies the model mapping rules."]}),`
`,(0,r.jsxs)(s.p,{children:[(0,r.jsx)(s.strong,{children:"regxmllib-cli"})," is the ",(0,r.jsx)(s.code,{children:"regxmllib-rs"}),` command. It parses Java-style flags,
loads the built-in or given registers, logs events, and writes the files.`]}),`
`,(0,r.jsxs)(s.h2,{id:"a-conversion-step-by-step",children:[(0,r.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#a-conversion-step-by-step",children:"#"}),"A conversion, step by step"]}),`
`,(0,r.jsxs)(s.p,{children:["For ",(0,r.jsx)(s.code,{children:"regxmllib-rs RegXMLDump -i video1.mxf"}),":"]}),`
`,(0,r.jsxs)(s.ol,{children:[`
`,(0,r.jsxs)(s.li,{children:[`The command loads the built-in Elements, Groups and Types registers into
one dictionary (`,(0,r.jsx)(s.code,{children:"regxml-dict"}),"), and the Labels register for names."]}),`
`,(0,r.jsxs)(s.li,{children:[(0,r.jsx)(s.code,{children:"MxfFragmentBuilder"})," seeks to the header partition (",(0,r.jsx)(s.code,{children:"smpte-mxf"}),`),
skipping a run-in if there is one.`]}),`
`,(0,r.jsxs)(s.li,{children:["It reads the KLVs of the header metadata (",(0,r.jsx)(s.code,{children:"smpte-klv"}),`): the primer pack
first, then each set, stopping at the end of the header metadata or at
the first essence, index or partition key. Fill items are skipped.`]}),`
`,(0,r.jsxs)(s.li,{children:["It finds the root: the ",(0,r.jsx)(s.code,{children:"Preface"}),", or with ",(0,r.jsx)(s.code,{children:"-ed"}),` the first essence
descriptor.`]}),`
`,(0,r.jsxs)(s.li,{children:[(0,r.jsx)(s.code,{children:"FragmentBuilder"}),` writes the root as XML. For each property it looks up
the definition, writes the value by its type, and follows strong
references into nested objects. What it cannot handle becomes an event
and, where Java does the same, a comment.`]}),`
`]}),`
`,(0,r.jsxs)(s.p,{children:[`The definitions decide the names and types. Apart from the keys it needs to
find the root (the `,(0,r.jsx)(s.code,{children:"Preface"}),` and the essence descriptor classes), the code
has no built-in list of MXF classes. That is why other registers or
metadictionaries change the output (see
`,(0,r.jsx)(s.a,{href:"/how-to/own-registers.html",children:"Use your own registers"}),")."]}),`
`,(0,r.jsxs)(s.h2,{id:"safety-limits",children:[(0,r.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#safety-limits",children:"#"}),"Safety limits"]}),`
`,(0,r.jsx)(s.p,{children:`MXF files come from anywhere, so the reader bounds what it does: it stops at
the end of the header metadata, refuses a value larger than 256 MiB, and
stops when an object is reached by a second strong reference, which would
otherwise let a small file expand into a very large output.`})]})}function n(){let e=arguments.length>0&&void 0!==arguments[0]?arguments[0]:{},{wrapper:s}={...i.R(),...e.components};return s?(0,r.jsx)(s,{...e,children:(0,r.jsx)(a,{...e})}):a(e)}n.__RSPRESS_PAGE_META={},n.__RSPRESS_PAGE_META["explanation%2Farchitecture.md"]={toc:[{id:"the-layers",text:"The layers",depth:2},{id:"a-conversion-step-by-step",text:"A conversion, step by step",depth:2},{id:"safety-limits",text:"Safety limits",depth:2}],title:"Layers and crates",headingTitle:"Layers and crates",frontmatter:{title:"Layers and crates",description:"How a conversion flows through the six crates of regxmllib-rs."}},t.d(s,{},{default:n})}}]);