"use strict";(self.rspackChunkregxmllib_rs_docs=self.rspackChunkregxmllib_rs_docs||[]).push([["a6"],{H3(e,t,n){n.N(t);var r=n.r("X"),a=n.r("l4");function i(e){let t={a:"a",code:"code",h1:"h1",h2:"h2",p:"p",...a.R(),...e.components};return(0,r.jsxs)(r.Fragment,{children:[(0,r.jsxs)(t.h1,{id:"why-rust",children:[(0,r.jsx)(t.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#why-rust",children:"#"}),"Why Rust"]}),`
`,(0,r.jsx)(t.p,{children:`The Java tool regxmllib works well, so why a second one? The reasons are about
where RegXML has to run and what it gets as input.`}),`
`,(0,r.jsxs)(t.h2,{id:"no-runtime-to-install",children:[(0,r.jsx)(t.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#no-runtime-to-install",children:"#"}),"No runtime to install"]}),`
`,(0,r.jsx)(t.p,{children:`The CLI is one native binary, and the SMPTE registers are built into it. It
runs without a JVM and without any other files. On Linux it links
dynamically against glibc.`}),`
`,(0,r.jsx)(t.p,{children:`This matters most in places where installing Java is a hurdle: build
pipelines, small containers, and other people's machines.`}),`
`,(0,r.jsxs)(t.h2,{id:"it-runs-in-the-browser",children:[(0,r.jsx)(t.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#it-runs-in-the-browser",children:"#"}),"It runs in the browser"]}),`
`,(0,r.jsxs)(t.p,{children:[`The crates have no system dependencies, so they also compile to
WebAssembly. `,(0,r.jsx)(t.a,{href:"https://github.com/jpwesselink/imferno",rel:"noopener noreferrer",target:"_blank",children:"imferno"}),`, an IMF
validator, uses them to read the header metadata of MXF files in the browser,
without uploading the files.`]}),`
`,(0,r.jsxs)(t.h2,{id:"input-you-cant-trust",children:[(0,r.jsx)(t.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#input-you-cant-trust",children:"#"}),"Input you can't trust"]}),`
`,(0,r.jsxs)(t.p,{children:[`An MXF file is binary input, often from somewhere else. A broken or hostile
file must not be able to corrupt memory. The crates contain no `,(0,r.jsx)(t.code,{children:"unsafe"}),` code,
so a bad file ends in an error or an event, not undefined behaviour. Running
out of memory or time on huge or deeply nested input is still possible and is
handled separately.`]}),`
`,(0,r.jsxs)(t.h2,{id:"one-layer-at-a-time",children:[(0,r.jsx)(t.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#one-layer-at-a-time",children:"#"}),"One layer at a time"]}),`
`,(0,r.jsxs)(t.p,{children:["Each layer is its own crate: identifiers (",(0,r.jsx)(t.code,{children:"smpte-types"}),"), KLV (",(0,r.jsx)(t.code,{children:"smpte-klv"}),`),
MXF partitions (`,(0,r.jsx)(t.code,{children:"smpte-mxf"}),"), registers and dictionaries (",(0,r.jsx)(t.code,{children:"regxml-dict"}),`), and
the RegXML mapping (`,(0,r.jsx)(t.code,{children:"regxml"}),`). A Rust program can use the KLV reader alone,
or only the dictionary, without pulling in the rest. See
`,(0,r.jsx)(t.a,{href:"/explanation/architecture.html",children:"Layers and crates"}),"."]}),`
`,(0,r.jsxs)(t.h2,{id:"what-it-doesnt-change",children:[(0,r.jsx)(t.a,{className:"rp-header-anchor","aria-hidden":"true",tabIndex:"-1",href:"#what-it-doesnt-change",children:"#"}),"What it doesn't change"]}),`
`,(0,r.jsxs)(t.p,{children:[`The output is the same RegXML as from any conforming implementation:
ST 2001-1 defines it, not the language. Where this implementation and the
Java tool differ, the reason is the spec, not Rust. See
`,(0,r.jsx)(t.a,{href:"/explanation/java-differences.html",children:"Differences from Java regxmllib"}),"."]})]})}function s(){let e=arguments.length>0&&void 0!==arguments[0]?arguments[0]:{},{wrapper:t}={...a.R(),...e.components};return t?(0,r.jsx)(t,{...e,children:(0,r.jsx)(i,{...e})}):i(e)}s.__RSPRESS_PAGE_META={},s.__RSPRESS_PAGE_META["explanation%2Fwhy-rust.md"]={toc:[{id:"no-runtime-to-install",text:"No runtime to install",depth:2},{id:"it-runs-in-the-browser",text:"It runs in the browser",depth:2},{id:"input-you-cant-trust",text:"Input you can't trust",depth:2},{id:"one-layer-at-a-time",text:"One layer at a time",depth:2},{id:"what-it-doesnt-change",text:"What it doesn't change",depth:2}],title:"Why Rust",headingTitle:"Why Rust",frontmatter:{title:"Why Rust",description:"What writing RegXML in Rust gives you, and what it doesn't."}},n.d(t,{},{default:s})}}]);