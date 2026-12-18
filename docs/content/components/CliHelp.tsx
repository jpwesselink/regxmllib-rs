// The --help output of the regxmllib-rs binary, written by
// `cargo xtask generate-docs` (it runs the binary of this workspace).
import help from './generated/cli.json';

export function CliHelp({ command }: { command: string }) {
  const text = (help as Record<string, string>)[command];
  if (text === undefined) {
    throw new Error(`no generated help for ${command}: run npm run generate`);
  }
  return (
    <pre className="cli-help">
      <code>{text.trimEnd()}</code>
    </pre>
  );
}
