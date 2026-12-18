// Tables of the event codes and severities of the regxml crate. The data is
// written by `cargo xtask generate-docs` from crates/regxml/src/event.rs.
import type { ReactNode } from 'react';
import events from './generated/events.json';

type Code = { code: string; severity: string; raisedBy: string[]; doc: string };
type Severity = { severity: string; doc: string };

/** Text with `code` spans. */
function inline(text: string): ReactNode[] {
  return text.split('`').map((part, i) => (i % 2 ? <code key={i}>{part}</code> : part));
}

export function EventCodeTable() {
  const codes = events.codes as Code[];
  const withDocs = codes.some((c) => c.doc);
  return (
    <table>
      <thead>
        <tr>
          <th>Code</th>
          <th>Severity</th>
          <th>Raised by</th>
          {withDocs && <th>Description</th>}
        </tr>
      </thead>
      <tbody>
        {codes.map((c) => (
          <tr key={c.code} id={c.code}>
            <td>
              <code>{c.code}</code>
            </td>
            <td className="event-severity">{c.severity}</td>
            <td>
              {c.raisedBy.length ? (
                c.raisedBy.map((b, i) => (
                  <span key={b}>
                    {i > 0 && ', '}
                    <code>{b}</code>
                  </span>
                ))
              ) : (
                <em>not raised</em>
              )}
            </td>
            {withDocs && <td>{inline(c.doc)}</td>}
          </tr>
        ))}
      </tbody>
    </table>
  );
}

/** The number of codes, and of codes regxmllib-rs raises. */
export function EventCodeCounts() {
  const codes = events.codes as Code[];
  const raised = codes.filter((c) => c.raisedBy.length).length;
  return (
    <>
      {codes.length} codes, of which regxmllib-rs raises {raised}
    </>
  );
}

export function SeverityTable({ cli }: { cli: Record<string, string> }) {
  const severities = events.severities as Severity[];
  return (
    <table>
      <thead>
        <tr>
          <th>Severity</th>
          <th>Codes</th>
          <th>The CLI</th>
        </tr>
      </thead>
      <tbody>
        {severities.map((s) => (
          <tr key={s.severity}>
            <td className="event-severity">
              <code>{s.severity}</code>
            </td>
            <td>{(events.codes as Code[]).filter((c) => c.severity === s.severity).length}</td>
            <td>{cli[s.severity]}</td>
          </tr>
        ))}
      </tbody>
    </table>
  );
}
