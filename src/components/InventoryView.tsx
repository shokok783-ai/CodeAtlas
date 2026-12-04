import { useMemo, useState } from 'react';
import { formatBytes, formatCount, formatTimestamp, shortenPath } from '../lib/format';
import { useAtlasStore } from '../store/useAtlasStore';

export function InventoryView() {
  const result = useAtlasStore((state) => state.scanResult);
  const [query, setQuery] = useState('');

  const files = useMemo(() => {
    if (!result) return [];
    const needle = query.trim().toLowerCase();
    if (!needle) return result.files;
    return result.files.filter(
      (file) =>
        file.path.toLowerCase().includes(needle) ||
        file.language.toLowerCase().includes(needle),
    );
  }, [result, query]);

  if (!result) return null;

  const totalBytes = result.languages.reduce((sum, language) => sum + language.bytes, 0);
  const maxFiles = Math.max(1, ...result.languages.map((language) => language.files));

  return (
    <section className="inventory" aria-label="Repository inventory">
      <div className="section-heading">
        <div>
          <p className="eyebrow">Repository inventory</p>
          <h2>Architecture workspace</h2>
        </div>
        <span className="scan-time">Scanned {formatTimestamp(result.scannedAt)}</span>
      </div>

      <div className="metric-grid">
        <div className="metric">
          <span className="metric-label">Files indexed</span>
          <span className="metric-value">{formatCount(result.files.length)}</span>
        </div>
        <div className="metric">
          <span className="metric-label">Languages</span>
          <span className="metric-value">{formatCount(result.languages.length)}</span>
        </div>
        <div className="metric">
          <span className="metric-label">Source size</span>
          <span className="metric-value">{formatBytes(totalBytes)}</span>
        </div>
        <div className="metric">
          <span className="metric-label">Skipped</span>
          <span className="metric-value">{formatCount(result.skipped)}</span>
        </div>
      </div>

      <div className="panel-grid">
        <section className="panel">
          <div className="panel-header">
            <h3>Language distribution</h3>
            <span className="panel-hint">by file count</span>
          </div>
          <ul className="language-list">
            {result.languages.map((language) => (
              <li key={language.language}>
                <div className="language-row">
                  <span className="language-name">{language.language}</span>
                  <span className="language-count">
                    {formatCount(language.files)} · {formatBytes(language.bytes)}
                  </span>
                </div>
                <div className="bar-track">
                  <div
                    className="bar-fill"
                    style={{ width: `${(language.files / maxFiles) * 100}%` }}
                  />
                </div>
              </li>
            ))}
          </ul>
        </section>

        <section className="panel">
          <div className="panel-header">
            <h3>Indexed files</h3>
            <span className="panel-hint">
              {formatCount(files.length)} shown
            </span>
          </div>
          <input
            className="search-input"
            type="search"
            value={query}
            placeholder="Filter by path or language…"
            onChange={(event) => setQuery(event.target.value)}
            aria-label="Filter indexed files"
          />
          <div className="file-table" role="table" aria-label="Indexed files">
            <div className="file-row file-row-head" role="row">
              <span role="columnheader">Path</span>
              <span role="columnheader">Language</span>
              <span role="columnheader">Size</span>
            </div>
            <div className="file-body">
              {files.slice(0, 500).map((file) => (
                <div className="file-row" role="row" key={file.path}>
                  <span role="cell" title={file.path}>
                    {shortenPath(file.path, 5)}
                  </span>
                  <span role="cell" className="mono-muted">
                    {file.language}
                  </span>
                  <span role="cell" className="mono-muted">
                    {formatBytes(file.sizeBytes)}
                  </span>
                </div>
              ))}
              {files.length === 0 && <p className="no-results">No files match this filter.</p>}
              {files.length > 500 && (
                <p className="no-results">Showing the first 500 of {formatCount(files.length)} files.</p>
              )}
            </div>
          </div>
        </section>
      </div>
    </section>
  );
}
