import { useAtlasStore } from '../store/useAtlasStore';
import { shortenPath } from '../lib/format';

const STATUS_LABELS: Record<string, string> = {
  idle: 'Idle',
  scanning: 'Scanning',
  ready: 'Ready',
  error: 'Error',
};

export function TopBar() {
  const repositoryPath = useAtlasStore((state) => state.repositoryPath);
  const status = useAtlasStore((state) => state.status);
  const openRepository = useAtlasStore((state) => state.openRepository);
  const rescan = useAtlasStore((state) => state.rescan);

  return (
    <header className="topbar">
      <div className="breadcrumb">
        <span>Workspace</span>
        <span className="breadcrumb-separator">/</span>
        <span className="breadcrumb-current">
          {repositoryPath ? shortenPath(repositoryPath.replaceAll('\\', '/'), 3) : 'Architecture'}
        </span>
      </div>
      <div className="topbar-actions">
        <span className={`status-chip status-${status}`}>
          <span className="status-dot" aria-hidden="true" />
          {STATUS_LABELS[status]}
        </span>
        <button
          className="button subtle"
          type="button"
          onClick={rescan}
          disabled={!repositoryPath || status === 'scanning'}
        >
          Rescan
        </button>
        <button className="button outlined" type="button" onClick={openRepository}>
          Open repository
        </button>
      </div>
    </header>
  );
}
