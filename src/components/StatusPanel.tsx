import { formatCount } from '../lib/format';
import { useAtlasStore } from '../store/useAtlasStore';

export function StatusPanel() {
  const status = useAtlasStore((state) => state.status);
  const result = useAtlasStore((state) => state.scanResult);
  const root = useAtlasStore((state) => state.repositoryPath);
  const analysis = useAtlasStore((state) => state.analysis);
  const analysisStatus = useAtlasStore((state) => state.analysisStatus);

  const message = {
    idle: 'No repository selected',
    scanning: 'Scanning local paths…',
    ready: 'Inventory complete',
    error: 'Last scan failed',
  }[status];

  return (
    <footer className="status-panel" aria-label="Analysis status">
      <div className="status-panel-main">
        <span className={`status-dot status-dot-${status}`} aria-hidden="true" />
        <span className="status-message">{message}</span>
        {root && <span className="status-root" title={root}>{root}</span>}
      </div>
      <div className="status-panel-meta">
        {result && (
          <>
            <span>{formatCount(result.files.length)} files</span>
            <span>{formatCount(result.languages.length)} languages</span>
            {result.truncated && <span className="warn">scan truncated</span>}
            {result.warnings.length > 0 && (
              <span className="warn">{result.warnings.length} warning(s)</span>
            )}
          </>
        )}
        {analysis && (
          <>
            <span>{formatCount(analysis.summary.internalEdges)} internal edges</span>
            <span>{formatCount(analysis.summary.unresolvedImports)} unresolved</span>
            {analysis.summary.parseFailures > 0 && (
              <span className="warn">{formatCount(analysis.summary.parseFailures)} parse failures</span>
            )}
          </>
        )}
        <span>analysis: {analysisStatus === 'scanning' ? 'running' : analysisStatus}</span>
      </div>
    </footer>
  );
}
