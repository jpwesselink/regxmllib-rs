"use strict";(self.rspackChunkregxmllib_rs_docs=self.rspackChunkregxmllib_rs_docs||[]).push([["y"],{Ys(e,r,s){s.N(r);var t=s.r("X"),i=s.r("l4");function n(e){let r={a:"a",code:"code",h1:"h1",h2:"h2",li:"li",p:"p",table:"table",tbody:"tbody",td:"td",th:"th",thead:"thead",tr:"tr",ul:"ul",...i.R(),...e.components};return(0,t.jsxs)(t.Fragment,{children:[(0,t.jsxs)(r.h1,{id:"built-in-registers",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#built-in-registers",children:"#"}),"Built-in registers"]}),`
`,(0,t.jsxs)(r.p,{children:["The ",(0,t.jsx)(r.code,{children:"regxmllib-rs"}),` binary contains four SMPTE Metadata Registers, compiled
in from `,(0,t.jsx)(r.code,{children:"crates/regxmllib-cli/registers/"}),":"]}),`
`,(0,t.jsxs)(r.table,{children:[(0,t.jsx)(r.thead,{children:(0,t.jsxs)(r.tr,{children:[(0,t.jsx)(r.th,{children:"Register"}),(0,t.jsx)(r.th,{children:"Defines"}),(0,t.jsx)(r.th,{children:"Used for"})]})}),(0,t.jsxs)(r.tbody,{children:[(0,t.jsxs)(r.tr,{children:[(0,t.jsx)(r.td,{children:(0,t.jsx)(r.code,{children:"Elements.xml"})}),(0,t.jsx)(r.td,{children:"Properties (and other elements)"}),(0,t.jsx)(r.td,{children:"Property names and types"})]}),(0,t.jsxs)(r.tr,{children:[(0,t.jsx)(r.td,{children:(0,t.jsx)(r.code,{children:"Groups.xml"})}),(0,t.jsx)(r.td,{children:"Classes (groups) and their members"}),(0,t.jsx)(r.td,{children:"Object names, which properties belong to which class"})]}),(0,t.jsxs)(r.tr,{children:[(0,t.jsx)(r.td,{children:(0,t.jsx)(r.code,{children:"Types.xml"})}),(0,t.jsx)(r.td,{children:"Data types"}),(0,t.jsx)(r.td,{children:"How each value is decoded and written"})]}),(0,t.jsxs)(r.tr,{children:[(0,t.jsx)(r.td,{children:(0,t.jsx)(r.code,{children:"Labels.xml"})}),(0,t.jsx)(r.td,{children:"Labels"}),(0,t.jsx)(r.td,{children:"Names in comments after extendible enumeration values"})]})]})]}),`
`,(0,t.jsxs)(r.p,{children:["They come from ",(0,t.jsx)(r.a,{href:"https://registry.smpte-ra.org",rel:"noopener noreferrer",target:"_blank",children:"registry.smpte-ra.org"}),`. Each
file's header marks it as a draft register. The repository keeps identical
copies in `,(0,t.jsx)(r.code,{children:"resources/registers/"})," for the tests."]}),`
`,(0,t.jsxs)(r.h2,{id:"why-built-in",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#why-built-in",children:"#"}),"Why built in"]}),`
`,(0,t.jsxs)(r.p,{children:[`Java regxmllib needs register files, compiled into metadictionaries, on
every run. With the registers in the binary, `,(0,t.jsx)(r.code,{children:"regxmllib-rs RegXMLDump -i file.mxf"}),` works with nothing else installed, and the output does not depend
on which register files happen to be on the machine.`]}),`
`,(0,t.jsxs)(r.h2,{id:"what-it-means-for-the-output",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#what-it-means-for-the-output",children:"#"}),"What it means for the output"]}),`
`,(0,t.jsxs)(r.p,{children:[`The registers decide the names, namespaces and types in the RegXML. A
property that is not in the built-in registers becomes an "Unknown property"
comment with an `,(0,t.jsx)(r.code,{children:"UnknownProperty"}),` event. A newer register version can add
names or move entries, so the same file can give different RegXML with
another register version.`]}),`
`,(0,t.jsxs)(r.p,{children:[`The built-in registers change only with a release of regxmllib-rs. To use
another version, pass it with `,(0,t.jsx)(r.code,{children:"-d"})," (and ",(0,t.jsx)(r.code,{children:"-l"}),` for labels); see
`,(0,t.jsx)(r.a,{href:"/how-to/own-registers.html",children:"Use your own registers"}),"."]}),`
`,(0,t.jsxs)(r.p,{children:[`The library crates do not contain the registers. A Rust program that uses
`,(0,t.jsx)(r.code,{children:"regxml"})," loads them itself; see ",(0,t.jsx)(r.a,{href:"/how-to/embed.html",children:"Embed the crates in Rust"}),"."]}),`
`,(0,t.jsxs)(r.h2,{id:"namespaces",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#namespaces",children:"#"}),"Namespaces"]}),`
`,(0,t.jsxs)(r.p,{children:[`Entries in the registers carry a namespace. When the built-in registers are
split by namespace (as `,(0,t.jsx)(r.code,{children:"GenerateDictionaryXMLSchema"}),` does), they give 29
namespaces, the same set as the metadictionaries of Java regxmllib's tests
in `,(0,t.jsx)(r.code,{children:"resources/regxml-dicts/"}),". The main ones are:"]}),`
`,(0,t.jsxs)(r.ul,{children:[`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.code,{children:"http://www.smpte-ra.org/reg/335/2012"}),": elements (properties);"]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.code,{children:"http://www.smpte-ra.org/reg/395/2014/13/1/aaf"}),`: groups of the AAF/MXF
object model (`,(0,t.jsx)(r.code,{children:"Preface"}),", ",(0,t.jsx)(r.code,{children:"SourcePackage"}),", descriptors);"]}),`
`,(0,t.jsxs)(r.li,{children:[(0,t.jsx)(r.code,{children:"http://www.smpte-ra.org/reg/2003/2012"}),": types."]}),`
`]}),`
`,(0,t.jsxs)(r.h2,{id:"licence",children:[(0,t.jsx)(r.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#licence",children:"#"}),"Licence"]}),`
`,(0,t.jsxs)(r.p,{children:[`The register files carry no copyright or licence text. They are listed in
`,(0,t.jsx)(r.code,{children:"THIRD-PARTY-NOTICES"})," with their source."]})]})}function h(){let e=arguments.length>0&&void 0!==arguments[0]?arguments[0]:{},{wrapper:r}={...i.R(),...e.components};return r?(0,t.jsx)(r,{...e,children:(0,t.jsx)(n,{...e})}):n(e)}h.__RSPRESS_PAGE_META={},h.__RSPRESS_PAGE_META["explanation%2Fregisters.md"]={toc:[{id:"why-built-in",text:"Why built in",depth:2},{id:"what-it-means-for-the-output",text:"What it means for the output",depth:2},{id:"namespaces",text:"Namespaces",depth:2},{id:"licence",text:"Licence",depth:2}],title:"Built-in registers",headingTitle:"Built-in registers",frontmatter:{title:"Built-in registers",description:"Which SMPTE registers are compiled into regxmllib-rs, and what that means for the output."}},s.d(r,{},{default:h})}}]);