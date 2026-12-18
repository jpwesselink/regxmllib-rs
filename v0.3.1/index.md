> For AI agents: the complete documentation index is available at /regxmllib-rs/v0.3.1/llms.txt, the full documentation bundle is available at /regxmllib-rs/v0.3.1/llms-full.txt.

# regxmllib-rs

Converts the header metadata of an MXF file into RegXML, the XML form defined by SMPTE ST 2001-1. It is a Rust port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib), the Java reference implementation by Pierre-Anthony Lemieux, and takes the same commands and flags.


````
$ cargo install regxmllib-cli
$ regxmllib-rs RegXMLDump -i video.mxf -o video.xml
````

[### Tutorials

Turn an MXF file into RegXML, first with the command line, then from Rust code.

](/regxmllib-rs/v0.3.1/tutorials/)[### How-to guides

Install, replace a Java regxmllib call, use other registers, generate XML Schemas, read events.

](/regxmllib-rs/v0.3.1/how-to/)[### Reference

Commands and flags, the crates, the event codes, and the ST 2001-1 rules that are implemented.

](/regxmllib-rs/v0.3.1/reference/)[### Explanation

What RegXML is, how the crates fit together, and where the output differs from Java regxmllib.

](/regxmllib-rs/v0.3.1/explanation/)