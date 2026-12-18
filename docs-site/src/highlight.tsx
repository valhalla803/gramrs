import type { ReactNode } from 'react';

const PY_KEYWORDS = new Set([
  'async', 'await', 'def', 'class', 'from', 'import', 'as', 'return',
  'if', 'elif', 'else', 'for', 'in', 'while', 'try', 'except', 'finally',
  'with', 'raise', 'pass', 'break', 'continue', 'lambda', 'and', 'or', 'not',
  'is', 'None', 'True', 'False', 'yield',
]);

const RUST_KEYWORDS = new Set([
  'use', 'pub', 'fn', 'async', 'await', 'let', 'mut', 'struct', 'enum',
  'match', 'impl', 'for', 'in', 'if', 'else', 'return', 'Some', 'None', 'Ok', 'Err',
]);

export function highlightCode(code: string, lang = 'python'): ReactNode[] {
  const lines = code.split('\n');
  return lines.map((line, lineIdx) => (
    <span key={lineIdx} className="code-line">
      {tokenizeLine(line, lang)}
      {lineIdx < lines.length - 1 ? '\n' : ''}
    </span>
  ));
}

function tokenizeLine(line: string, lang: string): ReactNode[] {
  if (lang === 'bash') {
    if (line.trimStart().startsWith('#')) {
      return [<span key="c" className="tok-comment">{line}</span>];
    }
    const parts = line.split(/(\s+)/);
    return parts.map((p, i) => {
      if (i === 0 && (p === 'pip' || p === 'python3' || p === 'git' || p === 'npm' || p === 'cargo')) {
        return <span key={i} className="tok-fn">{p}</span>;
      }
      if (p.startsWith('-')) {
        return <span key={i} className="tok-attr">{p}</span>;
      }
      return <span key={i}>{p}</span>;
    });
  }

  if (lang === 'tl') {
    const tokens: ReactNode[] = [];
    const regex = /(#[0-9a-fA-F]+|flags\d*\.\d+\?|[a-zA-Z_][a-zA-Z0-9_.]*(?=:)|(?<=:)[a-zA-Z0-9_<>.?]+|(?<==\s)[a-zA-Z0-9_<>. ]+(?=;))/g;
    let last = 0;
    let match: RegExpExecArray | null;
    let k = 0;
    while ((match = regex.exec(line)) !== null) {
      if (match.index > last) {
        tokens.push(<span key={`t${k++}`}>{line.slice(last, match.index)}</span>);
      }
      const m = match[0];
      let cls = 'tok-type';
      if (m.startsWith('#')) cls = 'tok-num';
      else if (m.startsWith('flags')) cls = 'tok-kw';
      else if (line[match.index + m.length] === ':') cls = 'tok-attr';
      tokens.push(<span key={`m${k++}`} className={cls}>{m}</span>);
      last = regex.lastIndex;
    }
    if (last < line.length) {
      tokens.push(<span key={`e${k++}`}>{line.slice(last)}</span>);
    }
    return tokens;
  }

  const kwSet = lang === 'rust' ? RUST_KEYWORDS : PY_KEYWORDS;
  const tokens: ReactNode[] = [];
  const regex = /(#.*$|\/\/.*$|@[a-zA-Z0-9_.]+|f?"(?:\\.|[^"\\])*"|f?'(?:\\.|[^'\\])*'|\b0x[0-9a-fA-F]+\b|\b\d+(?:\.\d+)?\b|\b[A-Za-z_][A-Za-z0-9_]*\b)/g;

  let last = 0;
  let match: RegExpExecArray | null;
  let k = 0;

  while ((match = regex.exec(line)) !== null) {
    if (match.index > last) {
      tokens.push(<span key={`t${k++}`}>{line.slice(last, match.index)}</span>);
    }
    const m = match[0];
    let cls = '';
    if (m.startsWith('#') || m.startsWith('//')) {
      cls = 'tok-comment';
    } else if (m.startsWith('@')) {
      cls = 'tok-dec';
    } else if (m.startsWith('"') || m.startsWith("'") || m.startsWith('f"') || m.startsWith("f'")) {
      cls = 'tok-str';
    } else if (/^(?:0x[0-9a-fA-F]+|\d)/.test(m)) {
      cls = 'tok-num';
    } else if (kwSet.has(m)) {
      cls = 'tok-kw';
    } else if (/^[A-Z][A-Za-z0-9_]*$/.test(m)) {
      cls = 'tok-type';
    } else if (line[regex.lastIndex] === '(') {
      cls = 'tok-fn';
    }

    tokens.push(cls ? <span key={`m${k++}`} className={cls}>{m}</span> : <span key={`m${k++}`}>{m}</span>);
    last = regex.lastIndex;
  }

  if (last < line.length) {
    tokens.push(<span key={`e${k++}`}>{line.slice(last)}</span>);
  }
  return tokens;
}
