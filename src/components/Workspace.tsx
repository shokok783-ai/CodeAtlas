import { AnalysisView } from './AnalysisView';
import { GraphView } from './GraphView';
import { EmptyState } from './EmptyState';
import { InventoryView } from './InventoryView';
import { useAtlasStore } from '../store/useAtlasStore';

export function Workspace() {
  const status = useAtlasStore((state) => state.status);
  const error = useAtlasStore((state) => state.error);
  const result = useAtlasStore((state) => state.scanResult);
  const analysis = useAtlasStore((state) => state.analysis);
  const analysisStatus = useAtlasStore((state) => state.analysisStatus);
  const view = useAtlasStore((state) => state.view);
  const setView = useAtlasStore((state) => state.setView);
  const openRepository = useAtlasStore((state) => state.openRepository);

  if (status === 'error') {
    return (
      <section className="message-view" role="alert">
        <p className="eyebrow">Scan failed</p>
        <h2>We could not read that folder</h2>
        <p className="empty-copy">{error}</p>
        <button className="button primary" type="button" onClick={openRepository}>
          Choose another folder
        </button>
      </section>
    );
  }

  if (status === 'scanning' && !result) {
    return (
      <section className="message-view" aria-live="polite">
        <p className="eyebrow">Working locally</p>
        <h2>Indexing repository…</h2>
        <p className="empty-copy">
          Reading paths and file sizes only. No source content is opened or sent anywhere.
        </p>
        <div className="progress-track" aria-hidden="true">
          <div className="progress-fill" />
        </div>
      </section>
    );
  }

  if (status === 'ready' && result) {
    return (
      <>
        {(analysis || analysisStatus !== 'idle') && (
          <div className="workspace-tabs" role="tablist" aria-label="Workspace views">
            <button
              className={`workspace-tab ${view === 'inventory' ? 'active' : ''}`}
              type="button"
              role="tab"
              aria-selected={view === 'inventory'}
              onClick={() => setView('inventory')}
            >
              Inventory
            </button>
            <button
              className={`workspace-tab ${view === 'analysis' ? 'active' : ''}`}
              type="button"
              role="tab"
              aria-selected={view === 'analysis'}
              onClick={() => setView('analysis')}
            >
              Analysis
              {analysisStatus === 'scanning' && <span className="tab-spinner" aria-label="running" />}
            </button>
            <button
              className={`workspace-tab ${view === 'graph' ? 'active' : ''}`}
              type="button"
              role="tab"
              aria-selected={view === 'graph'}
              disabled={!analysis}
              onClick={() => setView('graph')}
            >
              Graph
            </button>
          </div>
        )}
        {view === 'graph' && analysis ? (
          <GraphView />
        ) : view === 'analysis' || (!analysis && analysisStatus === 'scanning') ? (
          <AnalysisView />
        ) : (
          <InventoryView />
        )}
      </>
    );
  }

  return <EmptyState />;
}
