import { base } from './base';
import './Homepage.css';

const sections = [
  {
    href: 'tutorials/',
    title: 'Tutorials',
    text: 'Turn an MXF file into RegXML, first with the command line, then from Rust code.',
  },
  {
    href: 'how-to/',
    title: 'How-to guides',
    text: 'Install, replace a Java regxmllib call, use other registers, generate XML Schemas, read events.',
  },
  {
    href: 'reference/',
    title: 'Reference',
    text: 'Commands and flags, the crates, the event codes, and the ST 2001-1 rules that are implemented.',
  },
  {
    href: 'explanation/',
    title: 'Explanation',
    text: 'What RegXML is, how the crates fit together, and where the output differs from Java regxmllib.',
  },
];

export default function Homepage() {
  return (
    <div className="homepage">
      <section className="hero-section">
        <h1 className="hero-title">regxmllib-rs</h1>
        <p className="hero-desc">
          Converts the header metadata of an MXF file into RegXML, the XML form
          defined by SMPTE ST 2001-1. It is a Rust port of{' '}
          <a href="https://github.com/sandflow/regxmllib">sandflow/regxmllib</a>,
          the Java reference implementation by Pierre-Anthony Lemieux, and takes
          the same commands and flags.
        </p>
      </section>

      <section className="section">
        <pre className="hp-code">
          <code>
            <span className="hp-prompt">$ </span>cargo install regxmllib-cli{'\n'}
            <span className="hp-prompt">$ </span>regxmllib-rs RegXMLDump -i video.mxf -o video.xml
          </code>
        </pre>
      </section>

      <section className="section">
        <div className="card-grid four">
          {sections.map((s) => (
            <a key={s.href} className="feat-card" href={`${base}${s.href}`}>
              <h3>{s.title}</h3>
              <p>{s.text}</p>
            </a>
          ))}
        </div>
      </section>
    </div>
  );
}
