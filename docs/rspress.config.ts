import fs from "node:fs";
import path from "node:path";
import { defineConfig, type RspressPlugin } from "@rspress/core";

const docsVersion = process.env.DOCS_VERSION;
const base = docsVersion ? `/regxmllib-rs/${docsVersion}/` : "/regxmllib-rs/";

/** The text of a generated data file, for the search index: its strings. */
function dataText(file: string): string {
  const out: string[] = [];
  const walk = (v: unknown) => {
    if (typeof v === "string") out.push(v);
    else if (Array.isArray(v)) v.forEach(walk);
    else if (v && typeof v === "object") Object.values(v).forEach(walk);
  };
  walk(JSON.parse(fs.readFileSync(path.join(__dirname, "content/components/generated", file), "utf8")));
  return out.join("\n");
}

// The tables of these pages are rendered from generated data, which the
// search index does not see in the page's source: add their text.
const generatedSearchText: RspressPlugin = {
  name: "generated-search-text",
  modifySearchIndexData(pages) {
    const files: Record<string, string> = {
      "/reference/events": "events.json",
      "/reference/cli": "cli.json",
    };
    for (const page of pages) {
      const file = files[page.routePath];
      if (file) page.content += `\n${dataText(file)}`;
    }
  },
};

export default defineConfig({
  root: "content",
  base,
  plugins: [generatedSearchText],
  route: {
    exclude: ["components/**"],
  },
  title: "regxmllib-rs",
  description: "SMPTE ST 2001-1 RegXML from MXF header metadata, in Rust. A port of sandflow/regxmllib.",
  globalStyles: path.join(__dirname, "content/styles/index.css"),
  head: [["script", { src: `${base}version-switcher.js`, defer: "" }]],
  themeConfig: {
    socialLinks: [
      { icon: "github", mode: "link", content: "https://github.com/jpwesselink/regxmllib-rs" },
    ],
    nav: [
      { text: "Tutorials", link: "/tutorials/" },
      { text: "How-to guides", link: "/how-to/" },
      { text: "Reference", link: "/reference/" },
      { text: "Explanation", link: "/explanation/" },
    ],
    search: {
      mode: "local",
    },
    sidebar: {
      "/tutorials/": [
        { text: "Tutorials", link: "/tutorials/" },
        { text: "Your first RegXML dump", link: "/tutorials/first-dump" },
        { text: "RegXML from Rust code", link: "/tutorials/first-dump-library" },
      ],
      "/how-to/": [
        { text: "How-to guides", link: "/how-to/" },
        { text: "Install", link: "/how-to/install" },
        { text: "Replace a Java regxmllib call", link: "/how-to/replace-java" },
        { text: "Dump only the EssenceDescriptor", link: "/how-to/essence-descriptor" },
        { text: "Use your own registers", link: "/how-to/own-registers" },
        { text: "Generate XML Schemas", link: "/how-to/generate-xsd" },
        { text: "Embed the crates in Rust", link: "/how-to/embed" },
        { text: "Read the events", link: "/how-to/events" },
      ],
      "/reference/": [
        { text: "Reference", link: "/reference/" },
        { text: "CLI", link: "/reference/cli" },
        { text: "Crates", link: "/reference/crates" },
        { text: "Event codes", link: "/reference/events" },
        { text: "ST 2001-1 rules", link: "/reference/rules" },
      ],
      "/explanation/": [
        { text: "Explanation", link: "/explanation/" },
        { text: "What RegXML is", link: "/explanation/regxml" },
        { text: "Why Rust", link: "/explanation/why-rust" },
        { text: "Layers and crates", link: "/explanation/architecture" },
        { text: "Differences from Java regxmllib", link: "/explanation/java-differences" },
        { text: "Built-in registers", link: "/explanation/registers" },
      ],
    },
  },
});
