"use strict";(self.rspackChunkregxmllib_rs_docs=self.rspackChunkregxmllib_rs_docs||[]).push([[8],{Fu(e,s,r){r.N(s);var i=r.r("X"),a=r.r("l4");function n(e){let s={a:"a",code:"code",h1:"h1",h2:"h2",li:"li",p:"p",pre:"pre",span:"span",ul:"ul",...a.R(),...e.components};return(0,i.jsxs)(i.Fragment,{children:[(0,i.jsxs)(s.h1,{id:"generate-xml-schemas",children:[(0,i.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#generate-xml-schemas",children:"#"}),"Generate XML Schemas"]}),`
`,(0,i.jsxs)(s.p,{children:[(0,i.jsx)(s.code,{children:"GenerateDictionaryXMLSchema"}),` writes XML Schemas (XSD) for RegXML made with
a set of registers, following the model mapping rules of ST 2001-1.`]}),`
`,(0,i.jsxs)(s.h2,{id:"write-the-schemas",children:[(0,i.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#write-the-schemas",children:"#"}),"Write the schemas"]}),`
`,(0,i.jsx)(s.p,{children:"Make an output directory first; the command does not create it."}),`
`,(0,i.jsx)(i.Fragment,{children:(0,i.jsx)(s.pre,{className:"shiki css-variables",style:{backgroundColor:"var(--shiki-background)",color:"var(--shiki-foreground)"},tabIndex:"0",lang:"bash",children:(0,i.jsxs)(s.code,{children:[(0,i.jsxs)(s.span,{className:"line",children:[(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-function)"},children:"mkdir"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" xsd"})]}),`
`,(0,i.jsxs)(s.span,{className:"line",children:[(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-function)"},children:"regxmllib-rs"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" GenerateDictionaryXMLSchema"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" -o"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" xsd/"})]})]})})}),`
`,(0,i.jsx)(s.p,{children:"This uses the built-in registers. The directory then holds:"}),`
`,(0,i.jsxs)(s.ul,{children:[`
`,(0,i.jsxs)(s.li,{children:[`one XSD per namespace, named after the namespace URI, for example
`,(0,i.jsx)(s.code,{children:"www-smpte-ra-org-reg-335-2012.xsd"}),";"]}),`
`,(0,i.jsxs)(s.li,{children:[(0,i.jsx)(s.code,{children:"reg.xsd"}),", the baseline schema for the ",(0,i.jsx)(s.code,{children:"reg:"}),` attributes and data types,
in the namespace `,(0,i.jsx)(s.code,{children:"http://www.smpte-ra.org/schemas/2001-1b/2013/baseline"}),`.
ST 2001-1 gives this namespace no fixed name (it is the SchemeURI of the
baseline metadictionary); the name is regxmllib-rs's own;`]}),`
`,(0,i.jsxs)(s.li,{children:[(0,i.jsx)(s.code,{children:"st2001-1a-2013.xsd"}),`, the metadictionary schema of ST 2001-1 Annex A,
which `,(0,i.jsx)(s.code,{children:"reg.xsd"})," includes;"]}),`
`,(0,i.jsxs)(s.li,{children:[(0,i.jsx)(s.code,{children:"include.xsd"}),", which imports all of them. Validate against this one."]}),`
`]}),`
`,(0,i.jsxs)(s.p,{children:["With the built-in registers it also logs four ",(0,i.jsx)(s.code,{children:"UnknownType"}),` errors on
standard error, for strong reference types such as `,(0,i.jsx)(s.code,{children:"EntryStrongReference"}),`
whose target classes are not in the Groups register. The schemas are
written all the same.`]}),`
`,(0,i.jsxs)(s.h2,{id:"with-other-registers-or-metadictionaries",children:[(0,i.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#with-other-registers-or-metadictionaries",children:"#"}),"With other registers or metadictionaries"]}),`
`,(0,i.jsxs)(s.p,{children:[(0,i.jsx)(s.code,{children:"-d"}),` takes SMPTE registers (split by namespace) or Java's metadictionaries,
as files or directories:`]}),`
`,(0,i.jsx)(i.Fragment,{children:(0,i.jsx)(s.pre,{className:"shiki css-variables",style:{backgroundColor:"var(--shiki-background)",color:"var(--shiki-foreground)"},tabIndex:"0",lang:"bash",children:(0,i.jsx)(s.code,{children:(0,i.jsxs)(s.span,{className:"line",children:[(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-function)"},children:"regxmllib-rs"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" GenerateDictionaryXMLSchema"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" -d"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" resources/regxml-dicts/"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" -o"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" xsd/"})]})})})}),`
`,(0,i.jsx)(s.p,{children:"Use the same definitions you convert with, so the schemas match the RegXML."}),`
`,(0,i.jsxs)(s.p,{children:["The single ",(0,i.jsx)(s.code,{children:"metadict.xml"})," that ",(0,i.jsx)(s.code,{children:"XMLRegistersToDict"}),` writes does not work
here: its definitions have no namespace, and the command stops with
`,(0,i.jsx)(s.code,{children:"… definitions have no namespace, so no target namespace for their XSD"}),"."]}),`
`,(0,i.jsxs)(s.p,{children:[`Metadictionaries are checked against the metadictionary schema of
ST 2001-1. One that does not follow it gives a warning such as
`,(0,i.jsx)(s.code,{children:"dicts/x.xml: does not conform to ST 2001-1a: line 3: …"}),`, and is used all
the same.`]}),`
`,(0,i.jsxs)(s.h2,{id:"validate-regxml",children:[(0,i.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#validate-regxml",children:"#"}),"Validate RegXML"]}),`
`,(0,i.jsxs)(s.p,{children:["Use an XSD 1.0 validator, for example ",(0,i.jsx)(s.code,{children:"xmllint"}),`. The schemas import the
XLink schema from `,(0,i.jsx)(s.code,{children:"http://www.w3.org/1999/xlink.xsd"}),`, so the validator
needs the network, or a catalog with a local copy:`]}),`
`,(0,i.jsx)(i.Fragment,{children:(0,i.jsx)(s.pre,{className:"shiki css-variables",style:{backgroundColor:"var(--shiki-background)",color:"var(--shiki-foreground)"},tabIndex:"0",lang:"bash",children:(0,i.jsxs)(s.code,{children:[(0,i.jsxs)(s.span,{className:"line",children:[(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-function)"},children:"regxmllib-rs"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" RegXMLDump"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" -i"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" resources/test-mxf/video1.mxf"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" -o"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" video1.xml"})]}),`
`,(0,i.jsxs)(s.span,{className:"line",children:[(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-function)"},children:"xmllint"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" --noout"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" --schema"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" xsd/include.xsd"}),(0,i.jsx)(s.span,{style:{color:"var(--shiki-token-string)"},children:" video1.xml"})]})]})})}),`
`,(0,i.jsx)(i.Fragment,{children:(0,i.jsx)(s.pre,{className:"shiki css-variables",style:{backgroundColor:"var(--shiki-background)",color:"var(--shiki-foreground)"},tabIndex:"0",lang:"txt",children:(0,i.jsx)(s.code,{children:(0,i.jsx)(s.span,{className:"line",children:(0,i.jsx)(s.span,{children:"video1.xml validates"})})})})}),`
`,(0,i.jsxs)(s.p,{children:[`Not every file validates, and that is usually the file: the RegXML of
`,(0,i.jsx)(s.code,{children:"resources/test-mxf/indirect.mxf"}),` does not, because its
`,(0,i.jsx)(s.code,{children:"TaggedValueDefinition"})," objects lack ",(0,i.jsx)(s.code,{children:"TaggedValueParentProperties"}),`, which
the Groups register marks as required.`]}),`
`,(0,i.jsxs)(s.h2,{id:"how-the-schemas-differ-from-javas",children:[(0,i.jsx)(s.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#how-the-schemas-differ-from-javas",children:"#"}),"How the schemas differ from Java's"]}),`
`,(0,i.jsxs)(s.p,{children:[`The command writes the same set of files as Java's
`,(0,i.jsx)(s.code,{children:"GenerateDictionaryXMLSchema"}),`, with a few differences listed in
`,(0,i.jsx)(s.a,{href:"/explanation/java-differences.html#xml-schemas",children:"Differences from Java regxmllib"}),"."]})]})}function t(){let e=arguments.length>0&&void 0!==arguments[0]?arguments[0]:{},{wrapper:s}={...a.R(),...e.components};return s?(0,i.jsx)(s,{...e,children:(0,i.jsx)(n,{...e})}):n(e)}t.__RSPRESS_PAGE_META={},t.__RSPRESS_PAGE_META["how-to%2Fgenerate-xsd.md"]={toc:[{id:"write-the-schemas",text:"Write the schemas",depth:2},{id:"with-other-registers-or-metadictionaries",text:"With other registers or metadictionaries",depth:2},{id:"validate-regxml",text:"Validate RegXML",depth:2},{id:"how-the-schemas-differ-from-javas",text:"How the schemas differ from Java's",depth:2}],title:"Generate XML Schemas",headingTitle:"Generate XML Schemas",frontmatter:{title:"Generate XML Schemas",description:"Write the XML Schemas of the registers and validate RegXML against them."}},r.d(s,{},{default:t})}}]);