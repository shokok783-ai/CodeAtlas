import { useAtlasStore } from '../store/useAtlasStore';
import { formatCount, shortenPath } from '../lib/format';
import { PLANNED_SECTIONS } from '../types/contracts';

export function Sidebar() {
  const repositoryPath = useAtlasStore((state) => state.repositoryPath);
  const scanResult = useAtlasStore((state) => state.scanResult);
  const status = useAtlasStore((state) => state.status);
  const openRepository = useAtlasStore((state) => state.openRepository);
  const clearRepository = useAtlasStore((state) => state.clearRepository);
  const view = useAtlasStore((state) => state.view);
  const setView = useAtlasStore((state) => state.setView);
  const analysis = useAtlasStore((state) => state.analysis);

  return (
    <aside className="sidebar">
      <div className="brand">
        <div className="brand-mark" aria-hidden="true">
          <span />
          <span />
          <span />
        </div>
        <div>
          <div className="brand-name">CodeAtlas</div>
          <div className="brand-subtitle">Codebase intelligence</div>
        </div>
      </div>

      <nav className="nav" aria-label="Primary">
        <div className="nav-heading">Workspace</div>
        <button
          className={`nav-item ${view === 'inventory' ? 'active' : ''}`}
          type="button"
          aria-current={view === 'inventory' ? 'page' : undefined}
          onClick={() => setView('inventory')}
        >
          <span className="nav-glyph" aria-hidden="true">◫</span>
          <span>Architecture</span>
        </button>
        <button
          className={`nav-item ${view === 'analysis' ? 'active' : ''}`}
          type="button"
          disabled={!analysis}
          title={analysis ? 'Dependency analysis' : 'Run analysis on a repository first'}
          onClick={() => setView('analysis')}
        >
          <span className="nav-glyph" aria-hidden="true">◈</span>
          <span>Analysis</span>
        </button>
        <button
          className={`nav-item ${view === 'graph' ? 'active' : ''}`}
          type="button"
          disabled={!analysis}
          title={analysis ? 'Interactive architecture graph' : 'Run analysis on a repository first'}
          onClick={() => setView('graph')}
        >
          <span className="nav-glyph" aria-hidden="true">◇</span>
          <span>Graph</span>
        </button>
        {PLANNED_SECTIONS.map((section) => (
          <button
            className="nav-item disabled"
            type="button"
            disabled
            key={section.key}
            title={`${section.label} — ${section.detail}`}
          >
            <span className="nav-glyph" aria-hidden="true">○</span>
            <span>{section.label}</span>
            <span className="nav-badge">{section.detail}</span>
          </button>
        ))}
      </nav>

      <div className="sidebar-repository">
        <div className="nav-heading">Repository</div>
        {repositoryPath ? (
          <div className="repo-card">
            <div className="repo-name" title={repositoryPath}>
              {shortenPath(repositoryPath.replaceAll('\\', '/'), 2)}
            </div>
            <div className="repo-meta">
              {scanResult
                ? `${formatCount(scanResult.files.length)} files indexed`
                : status === 'scanning'
                  ? 'Scanning…'
                  : 'No inventory'}
            </div>
            <div className="repo-actions">
              <button className="button subtle" type="button" onClick={openRepository}>
                Change
              </button>
              <button className="button subtle" type="button" onClick={clearRepository}>
                Clear
              </button>
            </div>
          </div>
        ) : (
          <button className="button primary full" type="button" onClick={openRepository}>
            Open repository
          </button>
        )}
      </div>

      <div className="sidebar-footer">
        <span className="privacy-dot" aria-hidden="true" />
        Local-first · source stays on this device
        <span className="version">v0.1.0</span>
      </div>
    </aside>
  );
}
