import { useMemo, useState } from 'react';
import { formatCount, formatDuration, shortenPath } from '../lib/format';
import { useAtlasStore } from '../store/useAtlasStore';
import type { SymbolRecord } from '../types/contracts';

type Section = 'dependencies' | 'unresolved' | 'failures' | 'symbols' | 'unsupported';

const SECTIONS: { key: Section; label: string }[] = [
  { key: 'dependencies', label: 'Dependencies' },
  { key: 'unresolved', label: 'Unresolved' },
  { key: 'failures', label: 'Parse failures' },
  { key: 'symbols', label: 'Symbols' },
  { key: 'unsupported', label: 'Dynamic' },
];

const SYMBOL_LABELS: Record<SymbolRecord['kind'], string> = {
  function: 'function',
  class: 'class',
  interface: 'interface',
  type: 'type alias',
  enum: 'enum',
  variable: 'variable',
  module: 'module',
};

export function AnalysisView() {
  const analysis = useAtlasStore((state) => state.analysis);
  const status = useAtlasStore((state) => state.analysisStatus);
  const error = useAtlasStore((state) => state.analysisError);
  const runAnalysis = useAtlasStore((state) => state.runAnalysis);
  const cacheStatus = useAtlasStore((state) => state.cacheStatus);
  const clearCache = useAtlasStore((state) => state.clearCache);
  const [section, setSection] = useState<Section>('dependencies');
  const [query, setQuery] = useState('');

  const symbols = useMemo(() => {
    if (!analysis) return [];
    const needle = query.trim().toLowerCase();
    return needle
      ? analysis.symbols.filter((symbol) => symbol.name.toLowerCase().includes(needle))
      : analysis.symbols;
  }, [analysis, query]);

  if (status === 'scanning') {
    return (
      <section className="message-view" aria-live="polite">
        <p className="eyebrow">Static analysis</p>
        <h2>Parsing local source files…</h2>
        <p className="empty-copy">
          Imports, exports and symbols are extracted with tree-sitter. Source code never
          leaves this device and is never executed.
        </p>
        <div className="progress-track" aria-hidden="true">
          <div className="progress-fill" />
        </div>
      </section>
    );
  }

  if (status === 'error') {
    return (
      <section className="message-view" role="alert">
        <p className="eyebrow">Analysis failed</p>
        <h2>The analysis engine could not finish</h2>
        <p className="empty-copy">{error}</p>
        <button className="button primary" type="button" onClick={runAnalysis}>
          Try again
        </button>
      </section>
    );
  }

  if (!analysis) {
    return (
      <section className="message-view">
        <p className="eyebrow">Static analysis</p>
        <h2>No analysis results yet</h2>
        <p className="empty-copy">
          Select a repository or re-run analysis to build the dependency graph.
        </p>
        <button className="button primary" type="button" onClick={runAnalysis}>
          Run analysis
        </button>
      </section>
    );
  }

  const { summary } = analysis;
  const totals = [
    { label: 'Files analysed', value: formatCount(summary.filesAnalyzed) },
    { label: 'Nodes', value: formatCount(summary.nodes) },
    { label: 'Internal edges', value: formatCount(summary.internalEdges) },
    { label: 'External packages', value: formatCount(summary.externalDependencies) },
    { label: 'Unresolved', value: formatCount(summary.unresolvedImports) },
    { label: 'Parse failures', value: formatCount(summary.parseFailures) },
    { label: 'Symbols', value: formatCount(summary.symbols) },
    { label: 'Duration', value: formatDuration(summary.analysisDurationMs) },
  ];

  return (
    <section className="inventory" aria-label="Static analysis results">
      <div className="section-heading">
        <div>
          <p className="eyebrow">Static analysis</p>
          <h2>Dependency intelligence</h2>
        </div>
        <div className="topbar-actions">
          <span className="panel-hint">cache: {cacheStatus}</span>
          <button className="button subtle" type="button" onClick={clearCache}>
            Clear cache
          </button>
          <button className="button subtle" type="button" onClick={runAnalysis}>
            Re-run analysis
          </button>
        </div>
      </div>

      {summary.truncated && (
        <p className="notice">Analysis limits were reached; results are partial.</p>
      )}

      <div className="metric-grid metric-grid-analysis">
        {totals.map((metric) => (
          <div className="metric" key={metric.label}>
            <span className="metric-label">{metric.label}</span>
            <span className="metric-value">{metric.value}</span>
          </div>
        ))}
      </div>

      <div className="panel-grid">
        <section className="panel">
          <div className="panel-header">
            <h3>External packages</h3>
            <span className="panel-hint">{formatCount(analysis.external.length)}</span>
          </div>
          <ul className="language-list">
            {analysis.external.slice(0, 30).map((dependency) => (
              <li key={dependency.package}>
                <div className="language-row">
                  <span className="language-name">{dependency.package}</span>
                  <span className="language-count">
                    {formatCount(dependency.importers)} importer(s)
                  </span>
                </div>
              </li>
            ))}
            {analysis.external.length === 0 && <li className="no-results">No external packages found.</li>}
          </ul>
        </section>

        <section className="panel">
          <div className="panel-header">
            <h3>Analysis findings</h3>
            <span className="panel-hint">direction: importer → dependency</span>
          </div>
          <div className="section-tabs" role="tablist">
            {SECTIONS.map((item) => (
              <button
                key={item.key}
                className={`section-tab ${section === item.key ? 'active' : ''}`}
                type="button"
                role="tab"
                aria-selected={section === item.key}
                onClick={() => setSection(item.key)}
              >
                {item.label}
              </button>
            ))}
          </div>
          <div className="findings">
            {section === 'dependencies' && (
              <div className="file-table" role="table">
                <div className="file-row file-row-head" role="row">
                  <span role="columnheader">Importer → dependency</span>
                  <span role="columnheader">Specifier</span>
                  <span role="columnheader">Location</span>
                </div>
                <div className="file-body">
                  {analysis.edges.slice(0, 500).map((edge) => (
                    <div className="file-row" role="row" key={`${edge.from}|${edge.to}|${edge.line}|${edge.column}|${edge.specifier}`}>
                      <span role="cell" title={`${edge.from} -> ${edge.to}`}>
                        {shortenPath(edge.from, 3)} → {shortenPath(edge.to, 3)}
                      </span>
                      <span role="cell" className="mono-muted">{edge.specifier}</span>
                      <span role="cell" className="mono-muted">{edge.line}:{edge.column}</span>
                    </div>
                  ))}
                  {analysis.edges.length === 0 && <p className="no-results">No internal or external dependencies found.</p>}
                  {analysis.edges.length > 500 && (
                    <p className="no-results">Showing the first 500 of {formatCount(analysis.edges.length)} edges.</p>
                  )}
                </div>
              </div>
            )}

            {section === 'unresolved' && (
              <ul className="findings-list">
                {analysis.unresolved.map((item, index) => (
                  <li key={`${item.source}|${item.specifier}|${item.line}|${index}`}>
                    <span className="mono-muted">{shortenPath(item.source, 3)}:{item.line}</span>
                    <span>{item.specifier}</span>
                    <span className="mono-muted">{item.reason}</span>
                  </li>
                ))}
                {analysis.unresolved.length === 0 && <li className="no-results">No unresolved imports.</li>}
              </ul>
            )}

            {section === 'failures' && (
              <ul className="findings-list">
                {analysis.parseFailures.map((item) => (
                  <li key={`${item.path}|${item.message}`}>
                    <span className="mono-muted">{shortenPath(item.path, 4)}</span>
                    <span>{item.message}</span>
                  </li>
                ))}
                {analysis.parseFailures.length === 0 && <li className="no-results">No parse failures.</li>}
              </ul>
            )}

            {section === 'symbols' && (
              <div>
                <input
                  className="search-input"
                  type="search"
                  value={query}
                  placeholder="Filter symbols…"
                  onChange={(event) => setQuery(event.target.value)}
                  aria-label="Filter symbols"
                />
                <ul className="findings-list">
                  {symbols.map((symbol, index) => (
                    <li key={`${symbol.path}|${symbol.name}|${index}`}>
                      <span className="mono-muted">{SYMBOL_LABELS[symbol.kind]}</span>
                      <span>{symbol.name}{symbol.exported ? ' (exported)' : ''}</span>
                      <span className="mono-muted">{shortenPath(symbol.path, 3)}:{symbol.line}</span>
                    </li>
                  ))}
                  {symbols.length === 0 && (
                    <li className="no-results">
                      {query.trim()
                        ? 'No symbols match this filter.'
                        : 'No statically identifiable symbols found.'}
                    </li>
                  )}
                </ul>
              </div>
            )}

            {section === 'unsupported' && (
              <ul className="findings-list">
                {analysis.unsupported.map((item, index) => (
                  <li key={`${item.source}|${item.specifier}|${item.line}|${index}`}>
                    <span className="mono-muted">{shortenPath(item.source, 3)}:{item.line}</span>
                    <span>{item.specifier}</span>
                    <span className="mono-muted">{item.reason}</span>
                  </li>
                ))}
                {analysis.unsupported.length === 0 && <li className="no-results">No dynamic references.</li>}
              </ul>
            )}
          </div>
        </section>
      </div>
    </section>
  );
}
