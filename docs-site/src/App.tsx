import { useEffect, useMemo, useRef, useState } from 'react';
import {
  ArrowLeft,
  Check,
  ChevronRight,
  Copy,
  ExternalLink,
  Layers,
  Menu,
  Moon,
  Search,
  Sun,
  Terminal,
  X,
} from 'lucide-react';
import rawApiDocs from './data/api-docs.json';
import rawTlSchema from './data/tl-schema.json';
import { GUIDES } from './guides';
import { highlightCode } from './highlight';
import type { ApiDocsData, MethodDoc, TlEntry, TlSchemaData, TypeDoc } from './types';

const docs = rawApiDocs as ApiDocsData;
const tl = rawTlSchema as TlSchemaData;

const TOTAL_SYMBOLS =
  docs.meta.counts.methods +
  docs.meta.counts.types +
  docs.meta.counts.handlers +
  docs.meta.counts.filters +
  docs.meta.counts.enums +
  docs.meta.counts.errors +
  docs.meta.counts.functions +
  tl.functions.length +
  tl.constructors.length;

type SearchScope =
  | 'all'
  | 'method'
  | 'type'
  | 'tl-fn'
  | 'tl-type'
  | 'error'
  | 'filter'
  | 'guide';

type ViewState =
  | { kind: 'overview' }
  | { kind: 'guide'; id: string }
  | { kind: 'methods'; category: string }
  | { kind: 'method-detail'; name: string }
  | { kind: 'types' }
  | { kind: 'type-detail'; name: string }
  | { kind: 'handlers' }
  | { kind: 'filters' }
  | { kind: 'enums' }
  | { kind: 'errors' }
  | { kind: 'functions' }
  | { kind: 'db' }
  | { kind: 'http' }
  | { kind: 'crypto' }
  | { kind: 'browser' }
  | { kind: 'tl-functions'; ns: string }
  | { kind: 'tl-constructors'; ns: string; filterType?: string }
  | { kind: 'tl-detail'; section: 'fn' | 'type'; name: string }
  | { kind: 'search'; query: string; scope: SearchScope };

function parseHash(): ViewState {
  const hash = window.location.hash.replace(/^#/, '');
  if (!hash || hash === 'overview') return { kind: 'overview' };
  const [section, ...rest] = hash.split('/');
  const param = decodeURIComponent(rest.join('/'));

  if (section === 'guide' && GUIDES.some((g) => g.id === param)) {
    return { kind: 'guide', id: param };
  }
  if (section === 'methods') return { kind: 'methods', category: param || 'All' };
  if (section === 'method' && param) return { kind: 'method-detail', name: param };
  if (section === 'types') return { kind: 'types' };
  if (section === 'type' && param) return { kind: 'type-detail', name: param };
  if (section === 'handlers') return { kind: 'handlers' };
  if (section === 'filters') return { kind: 'filters' };
  if (section === 'enums') return { kind: 'enums' };
  if (section === 'errors') return { kind: 'errors' };
  if (section === 'functions') return { kind: 'functions' };
  if (section === 'db') return { kind: 'db' };
  if (section === 'http') return { kind: 'http' };
  if (section === 'crypto') return { kind: 'crypto' };
  if (section === 'browser') return { kind: 'browser' };
  if (section === 'tl-functions') return { kind: 'tl-functions', ns: param || 'All' };
  if (section === 'tl-constructors') return { kind: 'tl-constructors', ns: param || 'All' };
  if (section === 'tl-boxed' && param) {
    return { kind: 'tl-constructors', ns: 'All', filterType: param };
  }
  if (section === 'tl-fn' && param) return { kind: 'tl-detail', section: 'fn', name: param };
  if (section === 'tl-type' && param) return { kind: 'tl-detail', section: 'type', name: param };
  if (section === 'search') return { kind: 'search', query: param, scope: 'all' };
  return { kind: 'overview' };
}

function viewToHash(view: ViewState): string {
  switch (view.kind) {
    case 'overview':
      return '#overview';
    case 'guide':
      return `#guide/${encodeURIComponent(view.id)}`;
    case 'methods':
      return `#methods/${encodeURIComponent(view.category)}`;
    case 'method-detail':
      return `#method/${encodeURIComponent(view.name)}`;
    case 'types':
      return '#types';
    case 'type-detail':
      return `#type/${encodeURIComponent(view.name)}`;
    case 'tl-functions':
      return `#tl-functions/${encodeURIComponent(view.ns)}`;
    case 'tl-constructors':
      return view.filterType
        ? `#tl-boxed/${encodeURIComponent(view.filterType)}`
        : `#tl-constructors/${encodeURIComponent(view.ns)}`;
    case 'tl-detail':
      return `#${view.section === 'fn' ? 'tl-fn' : 'tl-type'}/${encodeURIComponent(view.name)}`;
    case 'search':
      return `#search/${encodeURIComponent(view.query)}`;
    default:
      return `#${view.kind}`;
  }
}

function BrandMark() {
  return (
    <svg width="28" height="28" viewBox="0 0 32 32" fill="none" aria-hidden="true">
      <rect width="32" height="32" rx="8" fill="url(#gramrs_grad)" />
      <path
        d="M22.8 11.1A7.6 7.6 0 1 0 23.7 16h-7.3v3.1h3.9a4.4 4.4 0 1 1-1.3-5.6l2.3-2.4h1.5Z"
        fill="#FFFFFF"
      />
      <defs>
        <linearGradient id="gramrs_grad" x1="0" y1="0" x2="32" y2="32" gradientUnits="userSpaceOnUse">
          <stop stopColor="#F97316" />
          <stop offset="1" stopColor="#C2410C" />
        </linearGradient>
      </defs>
    </svg>
  );
}

function CodeCard({
  code,
  lang = 'python',
  title,
}: {
  code: string;
  lang?: string;
  title?: string;
}) {
  const [copied, setCopied] = useState(false);

  const handleCopy = () => {
    navigator.clipboard.writeText(code).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 1600);
    });
  };

  return (
    <div className="code-card">
      <div className="code-bar">
        <span>{title || lang}</span>
        <button type="button" className="copy-mini" onClick={handleCopy}>
          {copied ? <Check size={13} /> : <Copy size={13} />}
          {copied ? 'Copied' : 'Copy'}
        </button>
      </div>
      <pre>
        <code>{highlightCode(code, lang)}</code>
      </pre>
    </div>
  );
}

interface SearchEntry {
  scope: Exclude<SearchScope, 'all'>;
  badge: string;
  badgeClass: string;
  title: string;
  subtitle: string;
  searchBlob: string;
  target: ViewState;
}

function stripVector(typeName: string): string {
  const m = typeName.match(/^Vector<(.+)>$/);
  return m ? m[1] : typeName;
}

const PRIMITIVE_TL = new Set([
  'int', 'long', 'double', 'string', 'bytes', 'true', 'Bool', '#', 'int128', 'int256', '!X', 'Object',
]);

export default function App() {
  const [theme, setTheme] = useState<'dark' | 'light'>(() =>
    localStorage.getItem('gramrs-docs-theme') === 'light' ? 'light' : 'dark'
  );
  const [view, setView] = useState<ViewState>(() => parseHash());
  const [sidebarMode, setSidebarMode] = useState<'python' | 'tl'>(() =>
    parseHash().kind.startsWith('tl-') ? 'tl' : 'python'
  );
  const [sidebarOpen, setSidebarOpen] = useState(false);
  const [paletteOpen, setPaletteOpen] = useState(false);
  const [paletteQuery, setPaletteQuery] = useState('');
  const [paletteScope, setPaletteScope] = useState<SearchScope>('all');
  const [paletteIndex, setPaletteIndex] = useState(0);
  const [localFilter, setLocalFilter] = useState('');
  const [visibleLimit, setVisibleLimit] = useState(60);
  const [copiedPip, setCopiedPip] = useState(false);
  const [copiedLink, setCopiedLink] = useState(false);
  const [showAllRefs, setShowAllRefs] = useState(false);

  const paletteInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    document.documentElement.setAttribute('data-theme', theme);
    localStorage.setItem('gramrs-docs-theme', theme);
  }, [theme]);

  useEffect(() => {
    const onHash = () => {
      const next = parseHash();
      setView(next);
      if (next.kind.startsWith('tl-')) setSidebarMode('tl');
    };
    window.addEventListener('hashchange', onHash);
    return () => window.removeEventListener('hashchange', onHash);
  }, []);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        setPaletteOpen((prev) => !prev);
      } else if (
        e.key === '/' &&
        document.activeElement?.tagName !== 'INPUT' &&
        document.activeElement?.tagName !== 'TEXTAREA'
      ) {
        e.preventDefault();
        setPaletteOpen(true);
      } else if (e.key === 'Escape') {
        setPaletteOpen(false);
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  useEffect(() => {
    if (paletteOpen) {
      setPaletteIndex(0);
      setTimeout(() => paletteInputRef.current?.focus(), 20);
    }
  }, [paletteOpen]);

  const navigate = (next: ViewState) => {
    setView(next);
    setLocalFilter('');
    setVisibleLimit(60);
    setSidebarOpen(false);
    setShowAllRefs(false);
    if (next.kind.startsWith('tl-')) setSidebarMode('tl');
    else if (
      next.kind === 'methods' ||
      next.kind === 'method-detail' ||
      next.kind === 'types' ||
      next.kind === 'type-detail' ||
      next.kind === 'guide'
    ) {
      setSidebarMode('python');
    }
    window.location.hash = viewToHash(next);
    window.scrollTo({ top: 0 });
  };

  // Precompute counts
  const methodCatCounts = useMemo(() => {
    const m: Record<string, number> = {};
    for (const item of docs.methods) m[item.category] = (m[item.category] || 0) + 1;
    return m;
  }, []);

  const tlFnNsCounts = useMemo(() => {
    const m: Record<string, number> = {};
    for (const item of tl.functions) m[item.ns] = (m[item.ns] || 0) + 1;
    return m;
  }, []);

  const tlCtNsCounts = useMemo(() => {
    const m: Record<string, number> = {};
    for (const item of tl.constructors) m[item.ns] = (m[item.ns] || 0) + 1;
    return m;
  }, []);

  // Map boxed TL return type -> list of constructors for clickable links
  const tlByBoxedType = useMemo(() => {
    const m = new Map<string, TlEntry[]>();
    for (const c of tl.constructors) {
      const list = m.get(c.ret) || [];
      list.push(c);
      m.set(c.ret, list);
    }
    return m;
  }, []);

  // Map boxed TL type -> functions returning that type
  const tlFunctionsByRet = useMemo(() => {
    const m = new Map<string, TlEntry[]>();
    for (const fn of tl.functions) {
      const inner = stripVector(fn.ret);
      if (PRIMITIVE_TL.has(inner)) continue;
      const list = m.get(inner) || [];
      list.push(fn);
      m.set(inner, list);
    }
    return m;
  }, []);

  // Map boxed TL type -> functions accepting that type as a parameter
  const tlFunctionsByParam = useMemo(() => {
    const m = new Map<string, TlEntry[]>();
    for (const fn of tl.functions) {
      const seen = new Set<string>();
      for (const p of fn.params) {
        const inner = stripVector(p.type);
        if (PRIMITIVE_TL.has(inner) || seen.has(inner)) continue;
        seen.add(inner);
        const list = m.get(inner) || [];
        list.push(fn);
        m.set(inner, list);
      }
    }
    return m;
  }, []);

  // Map boxed TL type -> constructors using that type as a field
  const tlConstructorsByParam = useMemo(() => {
    const m = new Map<string, TlEntry[]>();
    for (const ct of tl.constructors) {
      const seen = new Set<string>();
      for (const p of ct.params) {
        const inner = stripVector(p.type);
        if (PRIMITIVE_TL.has(inner) || seen.has(inner)) continue;
        seen.add(inner);
        const list = m.get(inner) || [];
        list.push(ct);
        m.set(inner, list);
      }
    }
    return m;
  }, []);

  // Python API type/enum lookup sets & bidirectional cross-reference maps
  const pyTypeSet = useMemo(() => new Set(docs.types.map((t) => t.name)), []);
  const pyEnumSet = useMemo(() => new Set(docs.enums.map((e) => e.name)), []);

  const extractPyTypeNames = (rawType: string): string[] => {
    const found: string[] = [];
    const seen = new Set<string>();
    const matches = rawType.match(/[A-Za-z_][A-Za-z0-9_]*/g) || [];
    for (const tok of matches) {
      if (pyTypeSet.has(tok) && !seen.has(tok)) {
        seen.add(tok);
        found.push(tok);
      }
    }
    return found;
  };

  const pyMethodsByRet = useMemo(() => {
    const m = new Map<string, MethodDoc[]>();
    for (const fn of docs.methods) {
      for (const t of extractPyTypeNames(fn.returns)) {
        const list = m.get(t) || [];
        list.push(fn);
        m.set(t, list);
      }
    }
    return m;
  }, [pyTypeSet]);

  const pyMethodsByParam = useMemo(() => {
    const m = new Map<string, MethodDoc[]>();
    for (const fn of docs.methods) {
      const seen = new Set<string>();
      for (const p of fn.params) {
        for (const t of extractPyTypeNames(p.type)) {
          if (seen.has(t)) continue;
          seen.add(t);
          const list = m.get(t) || [];
          list.push(fn);
          m.set(t, list);
        }
      }
    }
    return m;
  }, [pyTypeSet]);

  const pyTypesByField = useMemo(() => {
    const m = new Map<string, TypeDoc[]>();
    for (const td of docs.types) {
      const seen = new Set<string>();
      for (const f of td.fields) {
        for (const t of extractPyTypeNames(f.type)) {
          if (t === td.name || seen.has(t)) continue;
          seen.add(t);
          const list = m.get(t) || [];
          list.push(td);
          m.set(t, list);
        }
      }
    }
    return m;
  }, [pyTypeSet]);

  // Build unified global search index across ALL 2,787+ items
  const globalIndex = useMemo<SearchEntry[]>(() => {
    const list: SearchEntry[] = [];

    for (const g of GUIDES) {
      list.push({
        scope: 'guide',
        badge: 'Guide',
        badgeClass: 'muted',
        title: g.title,
        subtitle: g.summary,
        searchBlob: `${g.title} ${g.summary}`.toLowerCase(),
        target: { kind: 'guide', id: g.id },
      });
    }

    for (const m of docs.methods) {
      const paramNames = m.params.map((p) => p.name).join(' ');
      list.push({
        scope: 'method',
        badge: m.is_async ? 'async method' : 'method',
        badgeClass: m.is_async ? 'async' : 'sync',
        title: `Client.${m.name}`,
        subtitle: `${m.category} — ${m.doc}`,
        searchBlob: `${m.name} client.${m.name} ${m.category} ${m.doc} ${paramNames}`.toLowerCase(),
        target: { kind: 'method-detail', name: m.name },
      });
    }

    for (const t of docs.types) {
      const fieldNames = t.fields.map((f) => f.name).join(' ');
      list.push({
        scope: 'type',
        badge: 'Python Type',
        badgeClass: 'tl-type',
        title: t.name,
        subtitle: `${t.fields.length} fields — ${t.doc}`,
        searchBlob: `${t.name} ${t.doc} ${fieldNames}`.toLowerCase(),
        target: { kind: 'type-detail', name: t.name },
      });
    }

    for (const f of docs.functions) {
      list.push({
        scope: 'method',
        badge: 'Helper',
        badgeClass: 'async',
        title: `gramrs.${f.name}`,
        subtitle: f.doc,
        searchBlob: `${f.name} ${f.doc}`.toLowerCase(),
        target: { kind: 'functions' },
      });
    }


    for (const fn of docs.db?.functions ?? []) {
      list.push({
        scope: 'method',
        badge: 'DB Function',
        badgeClass: 'sync',
        title: `gramrs.db.${fn.name}`,
        subtitle: fn.doc || fn.signature,
        searchBlob: `db redb ${fn.name} ${fn.signature} ${fn.doc}`.toLowerCase(),
        target: { kind: 'db' },
      });
    }

    for (const cls of docs.db?.classes ?? []) {
      list.push({
        scope: 'type',
        badge: 'DB Class',
        badgeClass: 'tl-type',
        title: `db.${cls.name}`,
        subtitle: cls.doc || `${cls.methods.length} methods`,
        searchBlob: `db redb ${cls.name} ${cls.doc}`.toLowerCase(),
        target: { kind: 'db' },
      });
      for (const m of cls.methods) {
        list.push({
          scope: 'method',
          badge: `db.${cls.name}`,
          badgeClass: 'sync',
          title: `${cls.name}.${m.name}`,
          subtitle: m.doc || m.signature,
          searchBlob: `db redb ${cls.name} ${m.name} ${m.signature} ${m.doc}`.toLowerCase(),
          target: { kind: 'db' },
        });
      }
    }


    for (const fn of docs.http?.functions ?? []) {
      list.push({
        scope: 'method',
        badge: 'HTTP Function',
        badgeClass: 'async',
        title: `gramrs.http.${fn.name}`,
        subtitle: fn.doc || fn.signature,
        searchBlob: `http reqwest rustls ${fn.name} ${fn.signature} ${fn.doc}`.toLowerCase(),
        target: { kind: 'http' },
      });
    }

    for (const cls of docs.http?.classes ?? []) {
      list.push({
        scope: 'type',
        badge: 'HTTP Class',
        badgeClass: 'tl-type',
        title: `http.${cls.name}`,
        subtitle: cls.doc || `${cls.methods.length} methods`,
        searchBlob: `http reqwest rustls ${cls.name} ${cls.doc}`.toLowerCase(),
        target: { kind: 'http' },
      });
      for (const m of cls.methods) {
        list.push({
          scope: 'method',
          badge: `http.${cls.name}`,
          badgeClass: 'async',
          title: `${cls.name}.${m.name}`,
          subtitle: m.doc || m.signature,
          searchBlob: `http reqwest rustls ${cls.name} ${m.name} ${m.signature} ${m.doc}`.toLowerCase(),
          target: { kind: 'http' },
        });
      }
    }

    for (const fn of docs.crypto?.functions ?? []) {
      list.push({
        scope: 'method',
        badge: 'Crypto',
        badgeClass: 'sync',
        title: `gramrs.crypto.${fn.name}`,
        subtitle: fn.doc || fn.signature,
        searchBlob: `crypto aes rsa jwt fernet ed25519 x25519 argon2 blake3 x509 webapp ${fn.name} ${fn.signature} ${fn.doc}`.toLowerCase(),
        target: { kind: 'crypto' },
      });
    }

    for (const cls of docs.crypto?.classes ?? []) {
      list.push({
        scope: 'type',
        badge: 'Crypto Class',
        badgeClass: 'tl-type',
        title: `crypto.${cls.name}`,
        subtitle: cls.doc || `${cls.methods.length} methods`,
        searchBlob: `crypto aes rsa jwt fernet ed25519 x25519 p256 secp256k1 ${cls.name} ${cls.doc}`.toLowerCase(),
        target: { kind: 'crypto' },
      });
      for (const m of cls.methods) {
        list.push({
          scope: 'method',
          badge: `crypto.${cls.name}`,
          badgeClass: 'sync',
          title: `${cls.name}.${m.name}`,
          subtitle: m.doc || m.signature,
          searchBlob: `crypto ${cls.name} ${m.name} ${m.signature} ${m.doc}`.toLowerCase(),
          target: { kind: 'crypto' },
        });
      }
    }
    for (const fn of docs.browser?.functions ?? []) {
      list.push({
        scope: 'method',
        badge: 'Browser',
        badgeClass: fn.is_async ? 'async' : 'sync',
        title: `gramrs.browser.${fn.name}`,
        subtitle: fn.doc || fn.signature,
        searchBlob: `browser cdp chrome chromium brave headless js spa screenshot pdf cookies ${fn.name} ${fn.signature} ${fn.doc}`.toLowerCase(),
        target: { kind: 'browser' },
      });
    }
    for (const cls of docs.browser?.classes ?? []) {
      list.push({
        scope: 'type',
        badge: 'Browser Class',
        badgeClass: 'tl-type',
        title: `browser.${cls.name}`,
        subtitle: cls.doc || `${cls.methods.length} methods`,
        searchBlob: `browser cdp chrome chromium brave headless page element ${cls.name} ${cls.doc}`.toLowerCase(),
        target: { kind: 'browser' },
      });
      for (const m of cls.methods) {
        list.push({
          scope: 'method',
          badge: `browser.${cls.name}`,
          badgeClass: 'async',
          title: `${cls.name}.${m.name}`,
          subtitle: m.doc || m.signature,
          searchBlob: `browser ${cls.name} ${m.name} ${m.signature} ${m.doc}`.toLowerCase(),
          target: { kind: 'browser' },
        });
      }
    }

    for (const h of docs.handlers) {
      list.push({
        scope: 'filter',
        badge: 'Handler',
        badgeClass: 'filter',
        title: h.name,
        subtitle: h.doc,
        searchBlob: `${h.name} ${h.doc}`.toLowerCase(),
        target: { kind: 'handlers' },
      });
    }

    for (const f of docs.filters) {
      list.push({
        scope: 'filter',
        badge: 'Filter',
        badgeClass: 'filter',
        title: f.signature,
        subtitle: f.doc || 'Built-in update filter',
        searchBlob: `${f.name} filters.${f.name} ${f.doc || ''}`.toLowerCase(),
        target: { kind: 'filters' },
      });
    }

    for (const e of docs.enums) {
      const mems = e.members.map((x) => x.name).join(' ');
      list.push({
        scope: 'type',
        badge: 'Enum',
        badgeClass: 'muted',
        title: e.name,
        subtitle: `${e.members.length} values`,
        searchBlob: `${e.name} ${mems}`.toLowerCase(),
        target: { kind: 'enums' },
      });
    }

    for (const err of docs.errors) {
      list.push({
        scope: 'error',
        badge: 'Error',
        badgeClass: 'error',
        title: err.name,
        subtitle: `${err.base} — ${err.doc}`,
        searchBlob: `${err.name} ${err.base} ${err.doc}`.toLowerCase(),
        target: { kind: 'errors' },
      });
    }

    for (const fn of tl.functions) {
      const pNames = fn.params.map((p) => `${p.name} ${p.type}`).join(' ');
      list.push({
        scope: 'tl-fn',
        badge: `TL Fn ${fn.id}`,
        badgeClass: 'tl-fn',
        title: fn.name,
        subtitle: `→ ${fn.ret} (${fn.params.length} params)`,
        searchBlob: `${fn.name} ${fn.id} ${fn.id.slice(2)} ${fn.ret} ${pNames}`.toLowerCase(),
        target: { kind: 'tl-detail', section: 'fn', name: fn.name },
      });
    }

    for (const ct of tl.constructors) {
      const pNames = ct.params.map((p) => `${p.name} ${p.type}`).join(' ');
      list.push({
        scope: 'tl-type',
        badge: `TL ${ct.id}`,
        badgeClass: 'tl-type',
        title: ct.name,
        subtitle: `= ${ct.ret} (${ct.params.length} fields)`,
        searchBlob: `${ct.name} ${ct.id} ${ct.id.slice(2)} ${ct.ret} ${pNames}`.toLowerCase(),
        target: { kind: 'tl-detail', section: 'type', name: ct.name },
      });
    }

    return list;
  }, []);

  const runSearch = (query: string, scope: SearchScope, limit: number) => {
    const q = query.trim().toLowerCase();
    const pool = scope === 'all' ? globalIndex : globalIndex.filter((x) => x.scope === scope);
    if (!q) return pool.slice(0, limit);
    const terms = q.split(/\s+/).filter(Boolean);

    const exact: SearchEntry[] = [];
    const prefix: SearchEntry[] = [];
    const rest: SearchEntry[] = [];

    for (const item of pool) {
      if (!terms.every((t) => item.searchBlob.includes(t))) continue;
      const lowerTitle = item.title.toLowerCase();
      if (lowerTitle === q || item.badge.toLowerCase().includes(q)) {
        exact.push(item);
      } else if (lowerTitle.startsWith(q) || lowerTitle.includes(`.${q}`)) {
        prefix.push(item);
      } else {
        rest.push(item);
      }
      if (exact.length + prefix.length + rest.length >= limit * 2 && limit < 100) {
        // fast path for modal
      }
    }
    return [...exact, ...prefix, ...rest].slice(0, limit);
  };

  const paletteResults = useMemo(
    () => runSearch(paletteQuery, paletteScope, 30),
    [paletteQuery, paletteScope, globalIndex]
  );

  const fullSearchResults = useMemo(() => {
    if (view.kind !== 'search') return [];
    return runSearch(view.query, view.scope, 200);
  }, [view, globalIndex]);

  const copyInstall = () => {
    navigator.clipboard.writeText('pip install gramrs').then(() => {
      setCopiedPip(true);
      setTimeout(() => setCopiedPip(false), 1600);
    });
  };

  const copyPermalink = () => {
    navigator.clipboard.writeText(window.location.href).then(() => {
      setCopiedLink(true);
      setTimeout(() => setCopiedLink(false), 1600);
    });
  };

  const renderTlTypeLink = (rawType: string) => {
    const inner = stripVector(rawType);
    if (PRIMITIVE_TL.has(inner) || !tlByBoxedType.has(inner)) {
      return <span className="type-plain">{rawType}</span>;
    }
    return (
      <button
        type="button"
        className="type-link"
        onClick={() => navigate({ kind: 'tl-constructors', ns: 'All', filterType: inner })}
        title={`View all constructors of ${inner}`}
      >
        {rawType}
      </button>
    );
  };

  const renderPyTypeLink = (rawType: string) => {
    const parts = rawType.split(/([A-Za-z_][A-Za-z0-9_]*)/g);
    return (
      <span className="type-plain">
        {parts.map((part, idx) => {
          if (pyTypeSet.has(part)) {
            return (
              <button
                key={`${part}-${idx}`}
                type="button"
                className="type-link"
                onClick={() => navigate({ kind: 'type-detail', name: part })}
                title={`View Python type ${part}`}
              >
                {part}
              </button>
            );
          }
          if (pyEnumSet.has(part)) {
            return (
              <button
                key={`${part}-${idx}`}
                type="button"
                className="type-link"
                onClick={() => navigate({ kind: 'enums' })}
                title={`View enum ${part}`}
              >
                {part}
              </button>
            );
          }
          return <span key={idx}>{part}</span>;
        })}
      </span>
    );
  };

  // Filtered lists for catalog pages
  const filteredMethods = useMemo(() => {
    if (view.kind !== 'methods') return [];
    const q = localFilter.trim().toLowerCase();
    return docs.methods.filter((m) => {
      if (view.category !== 'All' && m.category !== view.category) return false;
      if (!q) return true;
      return (
        m.name.toLowerCase().includes(q) ||
        m.doc.toLowerCase().includes(q) ||
        m.signature.toLowerCase().includes(q)
      );
    });
  }, [view, localFilter]);

  const filteredTypes = useMemo(() => {
    const q = localFilter.trim().toLowerCase();
    if (!q) return docs.types;
    return docs.types.filter(
      (t) =>
        t.name.toLowerCase().includes(q) ||
        t.doc.toLowerCase().includes(q) ||
        t.fields.some((f) => f.name.toLowerCase().includes(q))
    );
  }, [localFilter]);

  const filteredTlFunctions = useMemo(() => {
    if (view.kind !== 'tl-functions') return [];
    const q = localFilter.trim().toLowerCase();
    return tl.functions.filter((fn) => {
      if (view.ns !== 'All' && fn.ns !== view.ns) return false;
      if (!q) return true;
      return (
        fn.name.toLowerCase().includes(q) ||
        fn.id.includes(q) ||
        fn.ret.toLowerCase().includes(q)
      );
    });
  }, [view, localFilter]);

  const filteredTlConstructors = useMemo(() => {
    if (view.kind !== 'tl-constructors') return [];
    const q = localFilter.trim().toLowerCase();
    return tl.constructors.filter((ct) => {
      if (view.filterType && ct.ret !== view.filterType) return false;
      if (view.ns !== 'All' && ct.ns !== view.ns) return false;
      if (!q) return true;
      return (
        ct.name.toLowerCase().includes(q) ||
        ct.id.includes(q) ||
        ct.ret.toLowerCase().includes(q)
      );
    });
  }, [view, localFilter]);

  const filteredErrors = useMemo(() => {
    const q = localFilter.trim().toLowerCase();
    if (!q) return docs.errors;
    return docs.errors.filter(
      (e) =>
        e.name.toLowerCase().includes(q) ||
        e.base.toLowerCase().includes(q) ||
        e.doc.toLowerCase().includes(q)
    );
  }, [localFilter]);

  return (
    <>
      <header className="topbar">
        <div className="topbar-left">
          <button
            type="button"
            className="nav-action mobile-menu-btn"
            onClick={() => setSidebarOpen((v) => !v)}
            aria-label="Toggle navigation"
          >
            {sidebarOpen ? <X size={17} /> : <Menu size={17} />}
          </button>

          <button
            type="button"
            className="brand-btn"
            onClick={() => navigate({ kind: 'overview' })}
          >
            <BrandMark />
            <span>GramRs</span>
          </button>

          <span className="version-pill">
            v{docs.meta.version} · Layer {docs.meta.layer}
          </span>
        </div>

        <button
          type="button"
          className="global-search-box"
          onClick={() => setPaletteOpen(true)}
        >
          <Search size={15} />
          <span className="global-search-text">
            Search all {TOTAL_SYMBOLS.toLocaleString()} methods, types, hex IDs, TL schemas...
          </span>
          <kbd className="kbd-badge hide-sm">Ctrl K</kbd>
        </button>

        <div className="topbar-right">
          <a
            className="nav-action hide-sm"
            href={docs.meta.pypi}
            target="_blank"
            rel="noreferrer"
          >
            PyPI
            <ExternalLink size={13} />
          </a>
          <a
            className="nav-action"
            href={docs.meta.repo}
            target="_blank"
            rel="noreferrer"
          >
            GitHub
            <ExternalLink size={13} />
          </a>
          <button
            type="button"
            className="nav-action"
            onClick={() => setTheme((t) => (t === 'dark' ? 'light' : 'dark'))}
            aria-label="Toggle color theme"
          >
            {theme === 'dark' ? <Sun size={15} /> : <Moon size={15} />}
          </button>
        </div>
      </header>

      <div
        className={`sidebar-overlay${sidebarOpen ? ' open' : ''}`}
        onClick={() => setSidebarOpen(false)}
      />

      <div className="shell">
        <aside className={`sidebar${sidebarOpen ? ' open' : ''}`}>
          <div className="mode-switch">
            <button
              type="button"
              className={`mode-btn${sidebarMode === 'python' ? ' active' : ''}`}
              onClick={() => setSidebarMode('python')}
            >
              Python API
            </button>
            <button
              type="button"
              className={`mode-btn${sidebarMode === 'tl' ? ' active' : ''}`}
              onClick={() => setSidebarMode('tl')}
            >
              Raw TL {tl.layer}
            </button>
          </div>

          <div className="sidebar-scroll">
            {sidebarMode === 'python' ? (
              <>
                <div className="nav-section">
                  <div className="nav-section-label">Getting Started</div>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'overview' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'overview' })}
                  >
                    <span>Overview</span>
                  </button>
                  {GUIDES.map((g) => (
                    <button
                      key={g.id}
                      type="button"
                      className={`nav-item${
                        view.kind === 'guide' && view.id === g.id ? ' active' : ''
                      }`}
                      onClick={() => navigate({ kind: 'guide', id: g.id })}
                    >
                      <span>{g.title}</span>
                    </button>
                  ))}
                </div>

                <div className="nav-section">
                  <div className="nav-section-label">Client Methods</div>
                  <button
                    type="button"
                    className={`nav-item${
                      view.kind === 'methods' && view.category === 'All' ? ' active' : ''
                    }`}
                    onClick={() => navigate({ kind: 'methods', category: 'All' })}
                  >
                    <span>All Methods</span>
                    <span className="nav-count">{docs.meta.counts.methods}</span>
                  </button>
                  {docs.categories.map((cat) => (
                    <button
                      key={cat}
                      type="button"
                      className={`nav-item${
                        view.kind === 'methods' && view.category === cat ? ' active' : ''
                      }`}
                      onClick={() => navigate({ kind: 'methods', category: cat })}
                    >
                      <span>{cat}</span>
                      <span className="nav-count">{methodCatCounts[cat] || 0}</span>
                    </button>
                  ))}
                </div>

                <div className="nav-section">
                  <div className="nav-section-label">Python Reference</div>
                  <button
                    type="button"
                    className={`nav-item${
                      view.kind === 'types' || view.kind === 'type-detail' ? ' active' : ''
                    }`}
                    onClick={() => navigate({ kind: 'types' })}
                  >
                    <span>Types</span>
                    <span className="nav-count">{docs.meta.counts.types}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'handlers' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'handlers' })}
                  >
                    <span>Handlers</span>
                    <span className="nav-count">{docs.meta.counts.handlers}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'filters' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'filters' })}
                  >
                    <span>Filters</span>
                    <span className="nav-count">{docs.meta.counts.filters}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'enums' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'enums' })}
                  >
                    <span>Enums</span>
                    <span className="nav-count">{docs.meta.counts.enums}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'errors' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'errors' })}
                  >
                    <span>Errors</span>
                    <span className="nav-count">{docs.meta.counts.errors}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'db' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'db' })}
                  >
                    <span>Database (redb)</span>
                    <span className="nav-count">{docs.db?.classes.length ?? 0}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'http' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'http' })}
                  >
                    <span>HTTP Client (rustls)</span>
                    <span className="nav-count">{(docs.http?.classes.length ?? 0) + (docs.http?.functions.length ?? 0)}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'crypto' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'crypto' })}
                  >
                    <span>Crypto (Pure Rust)</span>
                    <span className="nav-count">{(docs.crypto?.classes.length ?? 0) + (docs.crypto?.functions.length ?? 0)}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'browser' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'browser' })}
                  >
                    <span>Browser (Pure Rust)</span>
                    <span className="nav-count">{(docs.browser?.classes.length ?? 0) + (docs.browser?.functions.length ?? 0)}</span>
                  </button>
                  <button
                    type="button"
                    className={`nav-item${view.kind === 'functions' ? ' active' : ''}`}
                    onClick={() => navigate({ kind: 'functions' })}
                  >
                    <span>Top-level Helpers</span>
                    <span className="nav-count">{docs.functions.length}</span>
                  </button>
                </div>
              </>
            ) : (
              <>
                <div className="nav-section">
                  <div className="nav-section-label">TL Functions ({tl.functions.length})</div>
                  <button
                    type="button"
                    className={`nav-item${
                      view.kind === 'tl-functions' && view.ns === 'All' ? ' active' : ''
                    }`}
                    onClick={() => navigate({ kind: 'tl-functions', ns: 'All' })}
                  >
                    <span>All TL Functions</span>
                    <span className="nav-count">{tl.functions.length}</span>
                  </button>
                  {tl.function_namespaces.map((ns) => (
                    <button
                      key={`fn-${ns}`}
                      type="button"
                      className={`nav-item nav-item-mono${
                        view.kind === 'tl-functions' && view.ns === ns ? ' active' : ''
                      }`}
                      onClick={() => navigate({ kind: 'tl-functions', ns })}
                    >
                      <span>{ns}</span>
                      <span className="nav-count">{tlFnNsCounts[ns] || 0}</span>
                    </button>
                  ))}
                </div>

                <div className="nav-section">
                  <div className="nav-section-label">
                    TL Constructors ({tl.constructors.length})
                  </div>
                  <button
                    type="button"
                    className={`nav-item${
                      view.kind === 'tl-constructors' && view.ns === 'All' && !view.filterType
                        ? ' active'
                        : ''
                    }`}
                    onClick={() => navigate({ kind: 'tl-constructors', ns: 'All' })}
                  >
                    <span>All TL Constructors</span>
                    <span className="nav-count">{tl.constructors.length}</span>
                  </button>
                  {tl.constructor_namespaces.map((ns) => (
                    <button
                      key={`ct-${ns}`}
                      type="button"
                      className={`nav-item nav-item-mono${
                        view.kind === 'tl-constructors' && view.ns === ns ? ' active' : ''
                      }`}
                      onClick={() => navigate({ kind: 'tl-constructors', ns })}
                    >
                      <span>{ns}</span>
                      <span className="nav-count">{tlCtNsCounts[ns] || 0}</span>
                    </button>
                  ))}
                </div>
              </>
            )}
          </div>
        </aside>

        <div className="main-wrap">
          {view.kind === 'overview' && <div className="hero-glow" />}
          <main className="content">
            {view.kind === 'overview' && (
              <>
                <section className="hero">
                  <div className="hero-tag">
                    <Layers size={14} />
                    <span>
                      Telegram MTProto 2.0 · Layer {docs.meta.layer} · {TOTAL_SYMBOLS.toLocaleString()} Symbols
                    </span>
                  </div>
                  <h1>From-scratch Rust Telegram engine. Pyrogram-compatible Python API.</h1>
                  <p className="hero-lead">
                    GramRs combines a zero-TDLib Tokio MTProto 2.0 core with an ergonomic async
                    Python facade—plus complete schema coverage for every single Layer {tl.layer}{' '}
                    constructor and RPC function.
                  </p>

                  <div className="hero-actions">
                    <div className="install-pill">
                      <Terminal size={15} style={{ color: 'var(--accent-bright)' }} />
                      <code>pip install gramrs</code>
                      <button type="button" className="copy-mini" onClick={copyInstall}>
                        {copiedPip ? <Check size={13} /> : <Copy size={13} />}
                        {copiedPip ? 'Copied' : 'Copy'}
                      </button>
                    </div>
                    <button
                      type="button"
                      className="btn-primary"
                      onClick={() => navigate({ kind: 'guide', id: 'quick-start' })}
                    >
                      Quick Start
                    </button>
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => {
                        setSidebarMode('tl');
                        navigate({ kind: 'tl-functions', ns: 'All' });
                      }}
                    >
                      Explore Raw TL {tl.layer}
                    </button>
                  </div>
                </section>

                <div className="bento-grid">
                  <button
                    type="button"
                    className="bento-card"
                    onClick={() => navigate({ kind: 'methods', category: 'All' })}
                  >
                    <div className="bento-num" style={{ color: 'var(--accent-bright)' }}>
                      {docs.meta.counts.methods}
                    </div>
                    <div className="bento-label">Client Methods</div>
                    <div className="bento-sub">High-level async Python API</div>
                  </button>

                  <button
                    type="button"
                    className="bento-card"
                    onClick={() => navigate({ kind: 'types' })}
                  >
                    <div className="bento-num" style={{ color: 'var(--sky)' }}>
                      {docs.meta.counts.types}
                    </div>
                    <div className="bento-label">Python Types</div>
                    <div className="bento-sub">PyO3 native classes</div>
                  </button>

                  <button
                    type="button"
                    className="bento-card"
                    onClick={() => navigate({ kind: 'tl-functions', ns: 'All' })}
                  >
                    <div className="bento-num" style={{ color: 'var(--emerald)' }}>
                      {tl.functions.length}
                    </div>
                    <div className="bento-label">Raw TL Functions</div>
                    <div className="bento-sub">All {tl.function_namespaces.length} namespaces</div>
                  </button>

                  <button
                    type="button"
                    className="bento-card"
                    onClick={() => navigate({ kind: 'tl-constructors', ns: 'All' })}
                  >
                    <div className="bento-num" style={{ color: 'var(--violet)' }}>
                      {tl.constructors.length.toLocaleString()}
                    </div>
                    <div className="bento-label">Raw TL Constructors</div>
                    <div className="bento-sub">Full Layer {tl.layer} schema</div>
                  </button>

                  <button
                    type="button"
                    className="bento-card"
                    onClick={() => navigate({ kind: 'errors' })}
                  >
                    <div className="bento-num" style={{ color: 'var(--rose)' }}>
                      {docs.meta.counts.errors}
                    </div>
                    <div className="bento-label">Typed Exceptions</div>
                    <div className="bento-sub">FloodWait, RPCError, &amp; more</div>
                  </button>
                </div>

                <h2 className="guide-h2">Instant Example</h2>
                <p className="guide-p">
                  Press <code>Ctrl + K</code> or <code>/</code> from anywhere to search across all{' '}
                  {TOTAL_SYMBOLS.toLocaleString()} methods, types, errors, filters, and raw TL hex IDs
                  (try searching <code>send_message</code>, <code>0x545cd15a</code>, or{' '}
                  <code>inputMedia</code>).
                </p>

                <CodeCard
                  lang="python"
                  title="bot.py"
                  code={`from gramrs import Client, filters

app = Client("my_bot", api_id=123456, api_hash="your_hash", bot_token="123:ABC")

@app.on_message(filters.command("start") & filters.private)
async def start(client, message):
    chat = await client.get_chat(message.chat.id)
    await message.reply(f"Running on GramRs! Chat type: {chat.type}")

app.run()`}
                />
              </>
            )}

            {view.kind === 'guide' && (() => {
              const guide = GUIDES.find((g) => g.id === view.id) || GUIDES[0];
              return (
                <>
                  <header className="page-header">
                    <h1>{guide.title}</h1>
                    <p>{guide.summary}</p>
                  </header>
                  {guide.blocks.map((block, idx) => {
                    if (block.type === 'heading') {
                      return <h2 key={idx} className="guide-h2">{block.text}</h2>;
                    }
                    if (block.type === 'paragraph') {
                      return <p key={idx} className="guide-p">{block.text}</p>;
                    }
                    if (block.type === 'code') {
                      return (
                        <CodeCard
                          key={idx}
                          code={block.code}
                          lang={block.lang}
                          title={block.title}
                        />
                      );
                    }
                    if (block.type === 'callout') {
                      return (
                        <div key={idx} className="callout">
                          <div className="callout-title">{block.title}</div>
                          <div className="callout-body">{block.text}</div>
                        </div>
                      );
                    }
                    return null;
                  })}
                </>
              );
            })()}

            {view.kind === 'methods' && (
              <>
                <header className="page-header">
                  <h1>{view.category === 'All' ? 'All Client Methods' : view.category}</h1>
                  <p>Select any method to open its full parameter table, signature, and example.</p>
                </header>
                <div className="toolbar">
                  <div className="search-field">
                    <Search size={15} />
                    <input
                      placeholder="Filter methods in this view..."
                      value={localFilter}
                      onChange={(e) => {
                        setLocalFilter(e.target.value);
                        setVisibleLimit(60);
                      }}
                    />
                  </div>
                  <span className="count-text">{filteredMethods.length} methods</span>
                </div>
                <div className="catalog-list">
                  {filteredMethods.slice(0, visibleLimit).map((m) => (
                    <button
                      key={m.name}
                      type="button"
                      className="catalog-row"
                      onClick={() => navigate({ kind: 'method-detail', name: m.name })}
                    >
                      <div style={{ minWidth: 0 }}>
                        <div className="catalog-title-row">
                          <span className="catalog-name">{m.name}</span>
                          <span className={`pill ${m.is_async ? 'async' : 'sync'}`}>
                            {m.is_async ? 'async' : 'sync'}
                          </span>
                          <span className="pill muted">{m.category}</span>
                        </div>
                        <div className="catalog-desc">{m.doc}</div>
                      </div>
                      <span className="catalog-ret">→ {m.returns}</span>
                    </button>
                  ))}
                </div>
                {filteredMethods.length > visibleLimit && (
                  <div className="load-more-wrap">
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => setVisibleLimit((v) => v + 80)}
                    >
                      Show more ({filteredMethods.length - visibleLimit} remaining)
                    </button>
                  </div>
                )}
              </>
            )}

            {view.kind === 'method-detail' && (() => {
              const method: MethodDoc | undefined = docs.methods.find((m) => m.name === view.name);
              if (!method) {
                return <p className="guide-p">Method "{view.name}" not found.</p>;
              }
              return (
                <>
                  <div className="breadcrumb">
                    <button
                      type="button"
                      className="crumb-btn"
                      onClick={() => navigate({ kind: 'methods', category: method.category })}
                    >
                      <ArrowLeft size={13} style={{ verticalAlign: '-2px', marginRight: 4 }} />
                      {method.category}
                    </button>
                    <ChevronRight size={13} />
                    <span>{method.name}</span>
                  </div>

                  <header className="page-header">
                    <div className="page-header-row">
                      <div style={{ display: 'flex', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
                        <h1 style={{ margin: 0 }}>Client.{method.name}</h1>
                        <span className={`pill ${method.is_async ? 'async' : 'sync'}`}>
                          {method.is_async ? 'async' : 'sync'}
                        </span>
                      </div>
                      <button type="button" className="nav-action" onClick={copyPermalink}>
                        {copiedLink ? <Check size={14} /> : <Copy size={14} />}
                        {copiedLink ? 'Link copied' : 'Copy link'}
                      </button>
                    </div>
                    <p style={{ marginTop: 10 }}>{method.doc}</p>
                  </header>

                  <CodeCard code={method.signature} lang="python" title="Signature" />

                  <section className="detail-section">
                    <h2>Parameters ({method.params.length})</h2>
                    {method.params.length === 0 ? (
                      <p className="guide-p">This method takes no parameters.</p>
                    ) : (
                      <table className="data-table">
                        <thead>
                          <tr>
                            <th>Name</th>
                            <th>Type</th>
                            <th>Default</th>
                          </tr>
                        </thead>
                        <tbody>
                          {method.params.map((p) => (
                            <tr key={p.name}>
                              <td>
                                <span className="mono-strong">{p.name}</span>{' '}
                                {p.required && <span className="pill tl-fn">required</span>}
                              </td>
                              <td>{renderPyTypeLink(p.type)}</td>
                              <td className="type-plain">{p.default ?? '—'}</td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    )}
                  </section>

                  <section className="detail-section">
                    <h2>Return Type</h2>
                    <div className="tl-returns-card">
                      <div className="tl-returns-type">{renderPyTypeLink(method.returns)}</div>
                      {(() => {
                        const retTypes = extractPyTypeNames(method.returns);
                        if (retTypes.length === 0) return null;
                        return (
                          <>
                            <p className="tl-returns-sub">
                              Referenced Python {retTypes.length === 1 ? 'type' : 'types'}:
                            </p>
                            <div className="tl-instance-grid">
                              {retTypes.map((rt) => (
                                <button
                                  key={rt}
                                  type="button"
                                  className="tl-instance-chip"
                                  onClick={() => navigate({ kind: 'type-detail', name: rt })}
                                >
                                  <span className="tl-instance-name">{rt}</span>
                                  <span className="pill tl-type">type</span>
                                </button>
                              ))}
                            </div>
                          </>
                        );
                      })()}
                    </div>
                  </section>

                  <section className="detail-section">
                    <h2>Example</h2>
                    <CodeCard code={method.example} lang="python" title="Python Usage" />
                  </section>

                  {(() => {
                    const retTypes = extractPyTypeNames(method.returns);
                    if (retTypes.length === 0) return null;
                    const primaryRet = retTypes[0];
                    const otherMethods = (pyMethodsByRet.get(primaryRet) || []).filter(
                      (m) => m.name !== method.name
                    );
                    if (otherMethods.length === 0) return null;
                    const cap = showAllRefs ? 500 : 12;
                    return (
                      <section className="detail-section">
                        <h2>
                          Other Methods Returning {primaryRet} ({otherMethods.length})
                        </h2>
                        <div className="tl-instance-grid">
                          {otherMethods.slice(0, cap).map((om) => (
                            <button
                              key={om.name}
                              type="button"
                              className="tl-instance-chip"
                              onClick={() => navigate({ kind: 'method-detail', name: om.name })}
                            >
                              <span className="tl-instance-name">Client.{om.name}</span>
                              <span className="pill muted">{om.category}</span>
                            </button>
                          ))}
                        </div>
                        {otherMethods.length > 12 && (
                          <button
                            type="button"
                            className="tl-ref-more-btn"
                            onClick={() => setShowAllRefs((v) => !v)}
                          >
                            {showAllRefs ? 'Show fewer' : `Show all ${otherMethods.length} methods`}
                          </button>
                        )}
                      </section>
                    );
                  })()}
                </>
              );
            })()}

            {view.kind === 'types' && (
              <>
                <header className="page-header">
                  <h1>Python Types ({docs.meta.counts.types})</h1>
                  <p>Native PyO3 classes returned by Client methods and update handlers.</p>
                </header>
                <div className="toolbar">
                  <div className="search-field">
                    <Search size={15} />
                    <input
                      placeholder="Filter types or attribute names..."
                      value={localFilter}
                      onChange={(e) => setLocalFilter(e.target.value)}
                    />
                  </div>
                  <span className="count-text">{filteredTypes.length} types</span>
                </div>
                <div className="catalog-list">
                  {filteredTypes.map((t) => (
                    <button
                      key={t.name}
                      type="button"
                      className="catalog-row"
                      onClick={() => navigate({ kind: 'type-detail', name: t.name })}
                    >
                      <div>
                        <div className="catalog-title-row">
                          <span className="catalog-name">{t.name}</span>
                          <span className="pill muted">{t.fields.length} fields</span>
                          {t.methods.length > 0 && (
                            <span className="pill async">{t.methods.length} methods</span>
                          )}
                        </div>
                        <div className="catalog-desc">{t.doc}</div>
                      </div>
                      <ChevronRight size={16} style={{ color: 'var(--ink-muted)' }} />
                    </button>
                  ))}
                </div>
              </>
            )}

            {view.kind === 'type-detail' && (() => {
              const item: TypeDoc | undefined = docs.types.find((t) => t.name === view.name);
              if (!item) return <p className="guide-p">Type "{view.name}" not found.</p>;
              return (
                <>
                  <div className="breadcrumb">
                    <button
                      type="button"
                      className="crumb-btn"
                      onClick={() => navigate({ kind: 'types' })}
                    >
                      <ArrowLeft size={13} style={{ verticalAlign: '-2px', marginRight: 4 }} />
                      Python Types
                    </button>
                    <ChevronRight size={13} />
                    <span>{item.name}</span>
                  </div>

                  <header className="page-header">
                    <div className="page-header-row">
                      <h1 style={{ margin: 0 }}>{item.name}</h1>
                      <button type="button" className="nav-action" onClick={copyPermalink}>
                        {copiedLink ? <Check size={14} /> : <Copy size={14} />}
                        {copiedLink ? 'Link copied' : 'Copy link'}
                      </button>
                    </div>
                    <p style={{ marginTop: 10 }}>{item.doc}</p>
                  </header>

                  {item.fields.length > 0 && (
                    <section className="detail-section">
                      <h2>Attributes ({item.fields.length})</h2>
                      <table className="data-table">
                        <thead>
                          <tr>
                            <th>Attribute</th>
                            <th>Type</th>
                          </tr>
                        </thead>
                        <tbody>
                          {item.fields.map((f) => (
                            <tr key={f.name}>
                              <td className="mono-strong">{f.name}</td>
                              <td>{renderPyTypeLink(f.type)}</td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </section>
                  )}

                  {item.methods.length > 0 && (
                    <section className="detail-section">
                      <h2>Bound Methods ({item.methods.length})</h2>
                      {item.methods.map((m) => (
                        <CodeCard key={m.name} code={m.signature} lang="python" title={m.name} />
                      ))}
                    </section>
                  )}

                  {(() => {
                    const retBy = pyMethodsByRet.get(item.name) || [];
                    const usedInParams = pyMethodsByParam.get(item.name) || [];
                    const usedInTypes = pyTypesByField.get(item.name) || [];
                    const cap = showAllRefs ? 500 : 12;
                    return (
                      <>
                        {retBy.length > 0 && (
                          <section className="detail-section">
                            <h2>Returned By Methods ({retBy.length})</h2>
                            <div className="tl-instance-grid">
                              {retBy.slice(0, cap).map((m) => (
                                <button
                                  key={m.name}
                                  type="button"
                                  className="tl-instance-chip"
                                  onClick={() => navigate({ kind: 'method-detail', name: m.name })}
                                >
                                  <span className="tl-instance-name">Client.{m.name}</span>
                                  <span className="pill muted">{m.category}</span>
                                </button>
                              ))}
                            </div>
                            {retBy.length > 12 && (
                              <button
                                type="button"
                                className="tl-ref-more-btn"
                                onClick={() => setShowAllRefs((v) => !v)}
                              >
                                {showAllRefs ? 'Show fewer' : `Show all ${retBy.length} methods`}
                              </button>
                            )}
                          </section>
                        )}

                        {usedInParams.length > 0 && (
                          <section className="detail-section">
                            <h2>Used As Parameter In Methods ({usedInParams.length})</h2>
                            <div className="tl-instance-grid">
                              {usedInParams.slice(0, cap).map((m) => (
                                <button
                                  key={m.name}
                                  type="button"
                                  className="tl-instance-chip"
                                  onClick={() => navigate({ kind: 'method-detail', name: m.name })}
                                >
                                  <span className="tl-instance-name">Client.{m.name}</span>
                                  <span className="pill muted">{m.category}</span>
                                </button>
                              ))}
                            </div>
                            {usedInParams.length > 12 && (
                              <button
                                type="button"
                                className="tl-ref-more-btn"
                                onClick={() => setShowAllRefs((v) => !v)}
                              >
                                {showAllRefs ? 'Show fewer' : `Show all ${usedInParams.length} methods`}
                              </button>
                            )}
                          </section>
                        )}

                        {usedInTypes.length > 0 && (
                          <section className="detail-section">
                            <h2>Used As Attribute In Types ({usedInTypes.length})</h2>
                            <div className="tl-instance-grid">
                              {usedInTypes.slice(0, cap).map((td) => (
                                <button
                                  key={td.name}
                                  type="button"
                                  className="tl-instance-chip"
                                  onClick={() => navigate({ kind: 'type-detail', name: td.name })}
                                >
                                  <span className="tl-instance-name">{td.name}</span>
                                  <span className="pill tl-type">{td.fields.length} fields</span>
                                </button>
                              ))}
                            </div>
                            {usedInTypes.length > 12 && (
                              <button
                                type="button"
                                className="tl-ref-more-btn"
                                onClick={() => setShowAllRefs((v) => !v)}
                              >
                                {showAllRefs ? 'Show fewer' : `Show all ${usedInTypes.length} types`}
                              </button>
                            )}
                          </section>
                        )}
                      </>
                    );
                  })()}
                </>
              );
            })()}

            {view.kind === 'tl-functions' && (
              <>
                <header className="page-header">
                  <h1>
                    {view.ns === 'All'
                      ? `All Raw TL Functions (Layer ${tl.layer})`
                      : `TL Functions · ${view.ns}`}
                  </h1>
                  <p>
                    Every raw MTProto RPC function defined in <code>crates/gramrs-tl/tl/api.tl</code>.
                    Click any function to inspect its constructor ID, flags, parameters, and return type.
                  </p>
                </header>

                <div className="toolbar">
                  <div className="search-field">
                    <Search size={15} />
                    <input
                      placeholder="Filter by name, hex ID (0x...), or return type..."
                      value={localFilter}
                      onChange={(e) => {
                        setLocalFilter(e.target.value);
                        setVisibleLimit(60);
                      }}
                    />
                  </div>
                  <span className="count-text">{filteredTlFunctions.length} functions</span>
                </div>

                <div className="catalog-list">
                  {filteredTlFunctions.slice(0, visibleLimit).map((fn) => (
                    <button
                      key={`${fn.name}-${fn.id}`}
                      type="button"
                      className="catalog-row"
                      onClick={() => navigate({ kind: 'tl-detail', section: 'fn', name: fn.name })}
                    >
                      <div style={{ minWidth: 0 }}>
                        <div className="catalog-title-row">
                          <span className="catalog-name">{fn.name}</span>
                          <span className="pill tl-fn">{fn.id}</span>
                          <span className="pill muted">{fn.params.length} params</span>
                        </div>
                      </div>
                      <span className="catalog-ret">→ {fn.ret}</span>
                    </button>
                  ))}
                </div>

                {filteredTlFunctions.length > visibleLimit && (
                  <div className="load-more-wrap">
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => setVisibleLimit((v) => v + 100)}
                    >
                      Show more ({filteredTlFunctions.length - visibleLimit} remaining)
                    </button>
                  </div>
                )}
              </>
            )}

            {view.kind === 'tl-constructors' && (
              <>
                <header className="page-header">
                  <div className="page-header-row">
                    <h1>
                      {view.filterType
                        ? `TL Type: ${view.filterType}`
                        : view.ns === 'All'
                        ? `All Raw TL Constructors (Layer ${tl.layer})`
                        : `TL Constructors · ${view.ns}`}
                    </h1>
                    {view.filterType && (
                      <button
                        type="button"
                        className="nav-action"
                        onClick={() => navigate({ kind: 'tl-constructors', ns: 'All' })}
                      >
                        Clear type filter
                      </button>
                    )}
                  </div>
                  <p>
                    {view.filterType
                      ? `All Layer ${tl.layer} constructors implementing the boxed TL type ${view.filterType}.`
                      : `Complete Layer ${tl.layer} TL constructor catalog (${tl.constructors.length.toLocaleString()} constructors).`}
                  </p>
                </header>

                <div className="toolbar">
                  <div className="search-field">
                    <Search size={15} />
                    <input
                      placeholder="Filter by constructor name, hex ID (0x...), or boxed type..."
                      value={localFilter}
                      onChange={(e) => {
                        setLocalFilter(e.target.value);
                        setVisibleLimit(60);
                      }}
                    />
                  </div>
                  <span className="count-text">{filteredTlConstructors.length} constructors</span>
                </div>

                <div className="catalog-list">
                  {filteredTlConstructors.slice(0, visibleLimit).map((ct) => (
                    <button
                      key={`${ct.name}-${ct.id}`}
                      type="button"
                      className="catalog-row"
                      onClick={() =>
                        navigate({ kind: 'tl-detail', section: 'type', name: ct.name })
                      }
                    >
                      <div style={{ minWidth: 0 }}>
                        <div className="catalog-title-row">
                          <span className="catalog-name">{ct.name}</span>
                          <span className="pill tl-type">{ct.id}</span>
                          <span className="pill muted">{ct.params.length} fields</span>
                        </div>
                      </div>
                      <span className="catalog-ret">= {ct.ret}</span>
                    </button>
                  ))}
                </div>

                {filteredTlConstructors.length > visibleLimit && (
                  <div className="load-more-wrap">
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => setVisibleLimit((v) => v + 100)}
                    >
                      Show more ({filteredTlConstructors.length - visibleLimit} remaining)
                    </button>
                  </div>
                )}
              </>
            )}

            {view.kind === 'tl-detail' && (() => {
              const pool = view.section === 'fn' ? tl.functions : tl.constructors;
              const entry: TlEntry | undefined = pool.find((x) => x.name === view.name);
              if (!entry) return <p className="guide-p">TL item "{view.name}" not found.</p>;
              const retInner = stripVector(entry.ret);
              const siblings = tlByBoxedType.get(retInner) || [];
              const returnedByFns = (tlFunctionsByRet.get(retInner) || []).filter(
                (f) => view.section === 'type' || f.name !== entry.name
              );
              const usedInFns = view.section === 'type' ? (tlFunctionsByParam.get(retInner) || []) : [];
              const usedInCtors =
                view.section === 'type'
                  ? (tlConstructorsByParam.get(retInner) || []).filter((c) => c.name !== entry.name)
                  : [];
              const refCap = showAllRefs ? 500 : 12;
              const pascalShort = entry.short.charAt(0).toUpperCase() + entry.short.slice(1);
              const rustPath =
                view.section === 'fn'
                  ? entry.ns === 'core'
                    ? `gramrs_tl::functions::${pascalShort}`
                    : `gramrs_tl::functions::${entry.ns}::${pascalShort}`
                  : entry.ns === 'core'
                  ? `gramrs_tl::types::${pascalShort}`
                  : `gramrs_tl::types::${entry.ns}::${pascalShort}`;

              return (
                <>
                  <div className="breadcrumb">
                    <button
                      type="button"
                      className="crumb-btn"
                      onClick={() =>
                        navigate(
                          view.section === 'fn'
                            ? { kind: 'tl-functions', ns: entry.ns }
                            : { kind: 'tl-constructors', ns: entry.ns }
                        )
                      }
                    >
                      <ArrowLeft size={13} style={{ verticalAlign: '-2px', marginRight: 4 }} />
                      {view.section === 'fn' ? 'TL Functions' : 'TL Constructors'} / {entry.ns}
                    </button>
                    <ChevronRight size={13} />
                    <span>{entry.name}</span>
                  </div>

                  <header className="page-header">
                    <div className="page-header-row">
                      <div style={{ display: 'flex', alignItems: 'center', gap: 10, flexWrap: 'wrap' }}>
                        <h1 style={{ margin: 0 }}>{entry.name}</h1>
                        <span className="hex-badge">{entry.id}</span>
                        <span className={`pill ${view.section === 'fn' ? 'tl-fn' : 'tl-type'}`}>
                          {view.section === 'fn' ? 'TL Function' : 'TL Constructor'}
                        </span>
                      </div>
                      <button type="button" className="nav-action" onClick={copyPermalink}>
                        {copiedLink ? <Check size={14} /> : <Copy size={14} />}
                        {copiedLink ? 'Link copied' : 'Copy link'}
                      </button>
                    </div>
                    <p style={{ marginTop: 10 }}>
                      Layer {tl.layer} {view.section === 'fn' ? 'RPC method returning ' : 'constructor of boxed type '}
                      {renderTlTypeLink(entry.ret)}.
                    </p>
                  </header>

                  <CodeCard code={entry.raw} lang="tl" title={`api.tl · Layer ${tl.layer}`} />

                  {view.section === 'fn' && (
                    <section className="detail-section">
                      <h2>Returns</h2>
                      <div className="tl-returns-card">
                        <div className="tl-returns-type">{renderTlTypeLink(entry.ret)}</div>
                        {siblings.length > 0 && (
                          <>
                            <p className="tl-returns-sub">
                              This type can be an instance of {siblings.length === 1 ? 'this constructor' : 'either'}:
                            </p>
                            <div className="tl-instance-grid">
                              {siblings.map((inst) => (
                                <button
                                  key={inst.id}
                                  type="button"
                                  className="tl-instance-chip"
                                  onClick={() =>
                                    navigate({ kind: 'tl-detail', section: 'type', name: inst.name })
                                  }
                                >
                                  <span className="tl-instance-name">{inst.name}</span>
                                  <span className="pill tl-type">{inst.id}</span>
                                </button>
                              ))}
                            </div>
                          </>
                        )}
                      </div>
                    </section>
                  )}

                  <section className="detail-section">
                    <h2>
                      {view.section === 'fn' ? 'Parameters' : 'Fields'} ({entry.params.length})
                    </h2>
                    {entry.params.length === 0 ? (
                      <p className="guide-p">No parameters (empty constructor).</p>
                    ) : (
                      <table className="data-table">
                        <thead>
                          <tr>
                            <th>Name</th>
                            <th>TL Type</th>
                            <th>Flag</th>
                          </tr>
                        </thead>
                        <tbody>
                          {entry.params.map((p) => (
                            <tr key={p.name}>
                              <td className="mono-strong">{p.name}</td>
                              <td>
                                <div>{renderTlTypeLink(p.type)}</div>
                                {(() => {
                                  const pInner = stripVector(p.type);
                                  const pInsts = tlByBoxedType.get(pInner) || [];
                                  if (pInsts.length === 0 || pInsts.length > 5) return null;
                                  return (
                                    <div className="tl-param-instances">
                                      {pInsts.map((pi) => (
                                        <button
                                          key={pi.id}
                                          type="button"
                                          className="tl-mini-link"
                                          onClick={() =>
                                            navigate({ kind: 'tl-detail', section: 'type', name: pi.name })
                                          }
                                        >
                                          {pi.name}
                                        </button>
                                      ))}
                                    </div>
                                  );
                                })()}
                              </td>
                              <td>
                                {p.flag ? (
                                  <span className="pill muted">{p.flag}</span>
                                ) : p.type === '#' ? (
                                  <span className="pill muted">bitmask</span>
                                ) : (
                                  <span className="pill tl-fn">required</span>
                                )}
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    )}
                  </section>

                  <section className="detail-section">
                    <h2>High-Level Python Usage (Rust-Native)</h2>
                    <CodeCard
                      lang="python"
                      title="Python (app.api)"
                      code={(() => {
                        const snake = entry.short.replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/([A-Z]+)([A-Z][a-z])/g, '$1_$2').toLowerCase();
                        const reqParams = entry.params.filter((p) => p.type !== '#' && !p.optional && p.name !== 'random_id');
                        const args = reqParams.slice(0, 4).map((p) => {
                          if (p.type === 'InputPeer' || p.type === 'InputUser' || p.type === 'InputChannel') return `${p.name}="me"`;
                          if (p.type === 'string') return `${p.name}="..."`;
                          if (p.type === 'int' || p.type === 'long') return `${p.name}=0`;
                          if (p.type === 'Bool') return `${p.name}=True`;
                          if (p.type.startsWith('Vector<')) return `${p.name}=[]`;
                          return `${p.name}=app.api.types.${p.type.charAt(0).toLowerCase() + p.type.slice(1)}()`;
                        }).join(', ');
                        if (view.section === 'fn') {
                          const callPath = entry.ns === 'core' ? `app.api.${snake}` : `app.api.${entry.ns}.${snake}`;
                          return `result = await ${callPath}(${args})`;
                        }
                        const ctorPath = entry.ns === 'core' ? `app.api.types.${snake}` : `app.api.types.${entry.ns}.${snake}`;
                        return `obj = ${ctorPath}(${args})`;
                      })()}
                    />
                  </section>

                  <section className="detail-section">
                    <h2>Rust Crate Path</h2>
                    <CodeCard
                      lang="rust"
                      title="crates/gramrs-tl"
                      code={`use ${rustPath};\n// Constructor ID: ${entry.id}`}
                    />
                  </section>

                  {view.section === 'type' && siblings.length > 1 && (
                    <section className="detail-section">
                      <h2>Other Constructors of {entry.ret} ({siblings.length})</h2>
                      <div className="tl-instance-grid">
                        {siblings.map((sib) => (
                          <button
                            key={sib.id}
                            type="button"
                            className={`tl-instance-chip${sib.name === entry.name ? ' current' : ''}`}
                            onClick={() =>
                              navigate({ kind: 'tl-detail', section: 'type', name: sib.name })
                            }
                          >
                            <span className="tl-instance-name">{sib.name}</span>
                            <span className="pill tl-type">{sib.id}</span>
                          </button>
                        ))}
                      </div>
                    </section>
                  )}

                  {returnedByFns.length > 0 && (
                    <section className="detail-section">
                      <h2>
                        {view.section === 'type'
                          ? `Returned By Functions (${returnedByFns.length})`
                          : `Other Functions Returning ${retInner} (${returnedByFns.length})`}
                      </h2>
                      <div className="tl-instance-grid">
                        {returnedByFns.slice(0, refCap).map((fn) => (
                          <button
                            key={fn.id}
                            type="button"
                            className="tl-instance-chip"
                            onClick={() =>
                              navigate({ kind: 'tl-detail', section: 'fn', name: fn.name })
                            }
                          >
                            <span className="tl-instance-name">{fn.name}</span>
                            <span className="pill tl-fn">{fn.id}</span>
                          </button>
                        ))}
                      </div>
                      {returnedByFns.length > 12 && (
                        <button
                          type="button"
                          className="tl-ref-more-btn"
                          onClick={() => setShowAllRefs((v) => !v)}
                        >
                          {showAllRefs ? 'Show fewer' : `Show all ${returnedByFns.length} functions`}
                        </button>
                      )}
                    </section>
                  )}

                  {usedInFns.length > 0 && (
                    <section className="detail-section">
                      <h2>Used As Parameter In Functions ({usedInFns.length})</h2>
                      <div className="tl-instance-grid">
                        {usedInFns.slice(0, refCap).map((fn) => (
                          <button
                            key={fn.id}
                            type="button"
                            className="tl-instance-chip"
                            onClick={() =>
                              navigate({ kind: 'tl-detail', section: 'fn', name: fn.name })
                            }
                          >
                            <span className="tl-instance-name">{fn.name}</span>
                            <span className="pill tl-fn">{fn.id}</span>
                          </button>
                        ))}
                      </div>
                      {usedInFns.length > 12 && (
                        <button
                          type="button"
                          className="tl-ref-more-btn"
                          onClick={() => setShowAllRefs((v) => !v)}
                        >
                          {showAllRefs ? 'Show fewer' : `Show all ${usedInFns.length} functions`}
                        </button>
                      )}
                    </section>
                  )}

                  {usedInCtors.length > 0 && (
                    <section className="detail-section">
                      <h2>Used As Field In Constructors ({usedInCtors.length})</h2>
                      <div className="tl-instance-grid">
                        {usedInCtors.slice(0, refCap).map((ct) => (
                          <button
                            key={ct.id}
                            type="button"
                            className="tl-instance-chip"
                            onClick={() =>
                              navigate({ kind: 'tl-detail', section: 'type', name: ct.name })
                            }
                          >
                            <span className="tl-instance-name">{ct.name}</span>
                            <span className="pill tl-type">{ct.id}</span>
                          </button>
                        ))}
                      </div>
                      {usedInCtors.length > 12 && (
                        <button
                          type="button"
                          className="tl-ref-more-btn"
                          onClick={() => setShowAllRefs((v) => !v)}
                        >
                          {showAllRefs ? 'Show fewer' : `Show all ${usedInCtors.length} constructors`}
                        </button>
                      )}
                    </section>
                  )}
                </>
              );
            })()}

            {view.kind === 'handlers' && (
              <>
                <header className="page-header">
                  <h1>Handlers ({docs.meta.counts.handlers})</h1>
                  <p>Pass handler classes to <code>client.add_handler()</code> or use matching decorators.</p>
                </header>
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Handler Class</th>
                      <th>Description</th>
                    </tr>
                  </thead>
                  <tbody>
                    {docs.handlers.map((h) => (
                      <tr key={h.name}>
                        <td className="mono-strong">{h.name}</td>
                        <td>{h.doc}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </>
            )}

            {view.kind === 'filters' && (
              <>
                <header className="page-header">
                  <h1>Filters ({docs.meta.counts.filters})</h1>
                  <p>Compose filters with <code>&amp;</code>, <code>|</code>, and <code>~</code>.</p>
                </header>
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Filter</th>
                      <th>Kind</th>
                      <th>Description</th>
                    </tr>
                  </thead>
                  <tbody>
                    {docs.filters.map((f) => (
                      <tr key={f.name}>
                        <td className="mono-strong">{f.signature}</td>
                        <td><span className="pill filter">{f.kind}</span></td>
                        <td>{f.doc || 'Built-in update predicate.'}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </>
            )}

            {view.kind === 'enums' && (
              <>
                <header className="page-header">
                  <h1>Enums ({docs.meta.counts.enums})</h1>
                  <p>Typed enumerations exported from <code>gramrs.enums</code>.</p>
                </header>
                {docs.enums.map((en) => (
                  <section key={en.name} className="detail-section">
                    <h2>{en.name}</h2>
                    <table className="data-table">
                      <thead>
                        <tr>
                          <th>Member</th>
                          <th>Value</th>
                        </tr>
                      </thead>
                      <tbody>
                        {en.members.map((mem) => (
                          <tr key={mem.name}>
                            <td className="mono-strong">{mem.name}</td>
                            <td className="type-plain">{mem.value}</td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </section>
                ))}
              </>
            )}

            {view.kind === 'errors' && (
              <>
                <header className="page-header">
                  <h1>Errors ({docs.meta.counts.errors})</h1>
                  <p>Rust-native exception classes exported from <code>gramrs.errors</code>.</p>
                </header>
                <div className="toolbar">
                  <div className="search-field">
                    <Search size={15} />
                    <input
                      placeholder="Filter exceptions..."
                      value={localFilter}
                      onChange={(e) => setLocalFilter(e.target.value)}
                    />
                  </div>
                  <span className="count-text">{filteredErrors.length} errors</span>
                </div>
                <table className="data-table">
                  <thead>
                    <tr>
                      <th>Exception</th>
                      <th>Inherits From</th>
                      <th>Description</th>
                    </tr>
                  </thead>
                  <tbody>
                    {filteredErrors.map((err) => (
                      <tr key={err.name}>
                        <td className="mono-strong">{err.name}</td>
                        <td className="type-plain">{err.base}</td>
                        <td>{err.doc}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </>
            )}

            {view.kind === 'db' && (
              <>
                <header className="page-header">
                  <h1>Database (redb)</h1>
                  <p>
                    Pure-Rust embedded ACID key-value store exposed as <code>from gramrs import db</code>.
                  </p>
                </header>
                {(docs.db?.functions ?? []).length > 0 && (
                  <section className="detail-section">
                    <h2>Module Functions</h2>
                    {docs.db.functions.map((fn) => (
                      <div key={fn.name} style={{ marginBottom: '1rem' }}>
                        <p className="guide-p"><strong>{fn.name}</strong>{fn.doc ? ` — ${fn.doc}` : ''}</p>
                        <CodeCard code={fn.signature} lang="python" title={`db.${fn.name}`} />
                      </div>
                    ))}
                  </section>
                )}
                {(docs.db?.classes ?? []).map((cls) => (
                  <section key={cls.name} className="detail-section">
                    <h2>{cls.name}{cls.base ? `(${cls.base})` : ''}</h2>
                    {cls.doc && <p className="guide-p">{cls.doc}</p>}
                    {cls.properties.length > 0 && (
                      <table className="ref-table">
                        <thead>
                          <tr>
                            <th>Property</th>
                            <th>Type</th>
                          </tr>
                        </thead>
                        <tbody>
                          {cls.properties.map((pr) => (
                            <tr key={pr.name}>
                              <td className="mono">{pr.name}</td>
                              <td className="type-plain">{pr.type}</td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    )}
                    {cls.methods.map((m) => (
                      <div key={m.name} style={{ marginTop: '0.85rem' }}>
                        {m.doc && <p className="guide-p">{m.doc}</p>}
                        <CodeCard code={m.signature} lang="python" title={`${cls.name}.${m.name}`} />
                      </div>
                    ))}
                  </section>
                ))}
              </>
            )}

            {view.kind === 'http' && (
              <>
                <header className="page-header">
                  <h1>HTTP Client (reqwest + rustls)</h1>
                  <p>
                    Pure-Rust async HTTP/2 client with zero OpenSSL dependencies, exposed as{' '}
                    <code>from gramrs import http</code>.
                  </p>
                </header>
                {(docs.http?.functions ?? []).length > 0 && (
                  <section className="detail-section">
                    <h2>Module Functions</h2>
                    {docs.http.functions.map((fn) => (
                      <div key={fn.name} style={{ marginBottom: '1rem' }}>
                        <p className="guide-p"><strong>{fn.name}</strong>{fn.doc ? ` — ${fn.doc}` : ''}</p>
                        <CodeCard code={fn.signature} lang="python" title={`http.${fn.name}`} />
                      </div>
                    ))}
                  </section>
                )}
                {(docs.http?.classes ?? []).map((cls) => (
                  <section key={cls.name} className="detail-section">
                    <h2>{cls.name}{cls.base ? `(${cls.base})` : ''}</h2>
                    {cls.doc && <p className="guide-p">{cls.doc}</p>}
                    {cls.properties.length > 0 && (
                      <table className="ref-table">
                        <thead>
                          <tr>
                            <th>Property</th>
                            <th>Type</th>
                          </tr>
                        </thead>
                        <tbody>
                          {cls.properties.map((pr) => (
                            <tr key={pr.name}>
                              <td className="mono">{pr.name}</td>
                              <td className="type-plain">{pr.type}</td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    )}
                    {cls.methods.map((m) => (
                      <div key={m.name} style={{ marginTop: '0.85rem' }}>
                        {m.doc && <p className="guide-p">{m.doc}</p>}
                        <CodeCard code={m.signature} lang="python" title={`${cls.name}.${m.name}`} />
                      </div>
                    ))}
                  </section>
                ))}
              </>
            )}

            {view.kind === 'crypto' && (
              <>
                <header className="page-header">
                  <h1>Cryptography Suite (Pure Rust)</h1>
                  <p>
                    Full-featured, zero-OpenSSL cryptography module exposed as{' '}
                    <code>from gramrs import crypto</code> — covering AEAD (AES-GCM, ChaCha20, XChaCha20, SecretBox),
                    wire-compatible Fernet, AES-CBC/CTR, RSA, Ed25519, X25519, P-256, secp256k1, X.509, Argon2id,
                    bcrypt, scrypt, PBKDF2, HKDF, Streaming Hasher, BLAKE3, JWT, and Telegram WebApp / Login Widget verification.
                  </p>
                </header>
                {(docs.crypto?.classes ?? []).map((cls) => (
                  <section key={cls.name} className="detail-section">
                    <h2>{cls.name}{cls.base ? `(${cls.base})` : ''}</h2>
                    {cls.doc && <p className="guide-p">{cls.doc}</p>}
                    {cls.properties.length > 0 && (
                      <table className="ref-table">
                        <thead>
                          <tr>
                            <th>Property</th>
                            <th>Type</th>
                          </tr>
                        </thead>
                        <tbody>
                          {cls.properties.map((pr) => (
                            <tr key={pr.name}>
                              <td className="mono">{pr.name}</td>
                              <td className="type-plain">{pr.type}</td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    )}
                    {cls.methods.map((m) => (
                      <div key={m.name} style={{ marginTop: '0.85rem' }}>
                        {m.doc && <p className="guide-p">{m.doc}</p>}
                        <CodeCard code={m.signature} lang="python" title={`${cls.name}.${m.name}`} />
                      </div>
                    ))}
                  </section>
                ))}
                {(docs.crypto?.functions ?? []).length > 0 && (
                  <section className="detail-section">
                    <h2>Module Functions ({docs.crypto?.functions.length ?? 0})</h2>
                    {(docs.crypto?.functions ?? []).map((fn) => (
                      <div key={fn.name} style={{ marginBottom: '1rem' }}>
                        <p className="guide-p"><strong>{fn.name}</strong>{fn.doc ? ` — ${fn.doc}` : ''}</p>
                        <CodeCard code={fn.signature} lang="python" title={`crypto.${fn.name}`} />
                      </div>
                    ))}
                  </section>
                )}
              </>
            )}

            {view.kind === 'browser' && (
              <>
                <header className="page-header">
                  <h1>Headless Browser (Pure Rust CDP)</h1>
                  <p>
                    Focused Pure-Rust Chrome DevTools Protocol wrapper exposed as{' '}
                    <code>from gramrs import browser</code> — featuring one-line launch with automatic
                    Chrome/Chromium/Brave/Edge detection &amp; Chrome for Testing auto-download,
                    stealth mode, dynamic JS waits, DOM interaction, screenshots/PDFs, and{' '}
                    <code>gramrs.http</code> cookie handoff.
                  </p>
                </header>
                {(docs.browser?.classes ?? []).map((cls) => (
                  <section key={cls.name} className="detail-section">
                    <h2>{cls.name}{cls.base ? `(${cls.base})` : ''}</h2>
                    {cls.doc && <p className="guide-p">{cls.doc}</p>}
                    {cls.methods.map((m) => (
                      <div key={m.name} style={{ marginTop: '0.85rem' }}>
                        {m.doc && <p className="guide-p">{m.doc}</p>}
                        <CodeCard code={m.signature} lang="python" title={`${cls.name}.${m.name}`} />
                      </div>
                    ))}
                  </section>
                ))}
                {(docs.browser?.functions ?? []).length > 0 && (
                  <section className="detail-section">
                    <h2>Module Functions ({docs.browser?.functions.length ?? 0})</h2>
                    {(docs.browser?.functions ?? []).map((fn) => (
                      <div key={fn.name} style={{ marginBottom: '1rem' }}>
                        <p className="guide-p"><strong>{fn.name}</strong>{fn.doc ? ` — ${fn.doc}` : ''}</p>
                        <CodeCard code={fn.signature} lang="python" title={`browser.${fn.name}`} />
                      </div>
                    ))}
                  </section>
                )}
              </>
            )}

            {view.kind === 'functions' && (
              <>
                <header className="page-header">
                  <h1>Top-level Helpers ({docs.functions.length})</h1>
                  <p>Standalone utilities exported directly from <code>gramrs</code>.</p>
                </header>
                {docs.functions.map((fn) => (
                  <section key={fn.name} className="detail-section">
                    <h2>{fn.name}</h2>
                    <p className="guide-p">{fn.doc}</p>
                    <CodeCard code={fn.signature} lang="python" title={fn.name} />
                  </section>
                ))}
              </>
            )}

            {view.kind === 'search' && (
              <>
                <header className="page-header">
                  <h1>Global Search</h1>
                  <p>
                    Searching across all {TOTAL_SYMBOLS.toLocaleString()} methods, types, errors,
                    filters, guides, and Layer {tl.layer} TL functions &amp; constructors.
                  </p>
                </header>

                <div className="toolbar">
                  <div className="search-field">
                    <Search size={15} />
                    <input
                      placeholder="Type a method, TL name, or hex ID (e.g. 0x545cd15a)..."
                      value={view.query}
                      onChange={(e) =>
                        setView({ kind: 'search', query: e.target.value, scope: view.scope })
                      }
                    />
                  </div>
                  <span className="count-text">{fullSearchResults.length} results</span>
                </div>

                <div className="modal-tabs" style={{ borderRadius: 10, border: '1px solid var(--border)', marginBottom: 18 }}>
                  {(
                    [
                      ['all', 'All'],
                      ['method', 'Methods'],
                      ['type', 'Types'],
                      ['tl-fn', 'TL Functions'],
                      ['tl-type', 'TL Constructors'],
                      ['error', 'Errors'],
                      ['filter', 'Filters & Handlers'],
                      ['guide', 'Guides'],
                    ] as const
                  ).map(([key, label]) => (
                    <button
                      key={key}
                      type="button"
                      className={`tab-chip${view.scope === key ? ' active' : ''}`}
                      onClick={() => setView({ kind: 'search', query: view.query, scope: key })}
                    >
                      {label}
                    </button>
                  ))}
                </div>

                <div className="catalog-list">
                  {fullSearchResults.map((item, idx) => (
                    <button
                      key={`${item.scope}-${item.title}-${idx}`}
                      type="button"
                      className="catalog-row"
                      onClick={() => navigate(item.target)}
                    >
                      <div style={{ minWidth: 0 }}>
                        <div className="catalog-title-row">
                          <span className="catalog-name">{item.title}</span>
                          <span className={`pill ${item.badgeClass}`}>{item.badge}</span>
                        </div>
                        <div className="catalog-desc">{item.subtitle}</div>
                      </div>
                      <ChevronRight size={16} style={{ color: 'var(--ink-muted)' }} />
                    </button>
                  ))}
                </div>
              </>
            )}
          </main>
        </div>
      </div>

      {paletteOpen && (
        <div
          className="modal-backdrop"
          onClick={() => setPaletteOpen(false)}
          role="dialog"
          aria-modal="true"
          aria-label="Global search"
        >
          <div className="modal-panel" onClick={(e) => e.stopPropagation()}>
            <div className="modal-input-row">
              <Search size={18} style={{ color: 'var(--accent-bright)' }} />
              <input
                ref={paletteInputRef}
                className="modal-input"
                placeholder="Search everything: send_message, 0x545cd15a, inputPeer, FloodWait..."
                value={paletteQuery}
                onChange={(e) => {
                  setPaletteQuery(e.target.value);
                  setPaletteIndex(0);
                }}
                onKeyDown={(e) => {
                  if (e.key === 'ArrowDown') {
                    e.preventDefault();
                    setPaletteIndex((i) => Math.min(i + 1, Math.max(0, paletteResults.length - 1)));
                  } else if (e.key === 'ArrowUp') {
                    e.preventDefault();
                    setPaletteIndex((i) => Math.max(i - 1, 0));
                  } else if (e.key === 'Enter' && paletteResults[paletteIndex]) {
                    e.preventDefault();
                    navigate(paletteResults[paletteIndex].target);
                    setPaletteOpen(false);
                  }
                }}
              />
              <kbd className="kbd-badge">Esc</kbd>
            </div>

            <div className="modal-tabs">
              {(
                [
                  ['all', 'All'],
                  ['method', 'Methods'],
                  ['type', 'Types'],
                  ['tl-fn', 'TL Functions'],
                  ['tl-type', 'TL Constructors'],
                  ['error', 'Errors'],
                  ['filter', 'Filters'],
                ] as const
              ).map(([key, label]) => (
                <button
                  key={key}
                  type="button"
                  className={`tab-chip${paletteScope === key ? ' active' : ''}`}
                  onClick={() => {
                    setPaletteScope(key);
                    setPaletteIndex(0);
                  }}
                >
                  {label}
                </button>
              ))}
            </div>

            <div className="modal-results">
              {paletteResults.length === 0 ? (
                <div style={{ padding: '28px 16px', textAlign: 'center', color: 'var(--ink-muted)' }}>
                  No results for "{paletteQuery}".
                </div>
              ) : (
                paletteResults.map((item, idx) => (
                  <button
                    key={`${item.scope}-${item.title}-${idx}`}
                    type="button"
                    className={`modal-item${idx === paletteIndex ? ' selected' : ''}`}
                    onMouseEnter={() => setPaletteIndex(idx)}
                    onClick={() => {
                      navigate(item.target);
                      setPaletteOpen(false);
                    }}
                  >
                    <div style={{ minWidth: 0 }}>
                      <div className="modal-item-title">{item.title}</div>
                      <div className="modal-item-sub">{item.subtitle}</div>
                    </div>
                    <span className={`pill ${item.badgeClass}`}>{item.badge}</span>
                  </button>
                ))
              )}
            </div>

            <div className="modal-footer">
              <span>{TOTAL_SYMBOLS.toLocaleString()} indexed symbols</span>
              <button
                type="button"
                className="crumb-btn"
                onClick={() => {
                  setPaletteOpen(false);
                  navigate({ kind: 'search', query: paletteQuery, scope: paletteScope });
                }}
              >
                Open full search page →
              </button>
            </div>
          </div>
        </div>
      )}
    </>
  );
}
