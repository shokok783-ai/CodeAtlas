import { isDesktopRuntime } from '../lib/desktop';
import { useAtlasStore } from '../store/useAtlasStore';

export function EmptyState() {
  const openRepository = useAtlasStore((state) => state.openRepository);
  const desktop = isDesktopRuntime();

  return (
    <section className="empty-state" aria-labelledby="empty-title">
      <div className="empty-illustration" aria-hidden="true">
        <span className="node node-a" />
        <span className="node node-b" />
        <span className="node node-c" />
        <span className="node node-d" />
      </div>
      <p className="eyebrow">Architecture workspace</p>
      <h1 id="empty-title">Start with a repository</h1>
      <p className="empty-copy">
        CodeAtlas inventories your files and languages, then extracts imports,
        exports and symbols with tree-sitter. Interactive graph visualization is
        planned for Mission 003 — the analysis itself is real, not a mock-up.
      </p>
      <button className="button primary" type="button" onClick={openRepository}>
        Select a repository folder
      </button>
      {!desktop && (
        <p className="notice">
          Browser preview: the interface is interactive, but folder scanning is
          available in the desktop app only.
        </p>
      )}
      <ol className="empty-steps">
        <li>
          <strong>01</strong>
          <span>Choose a local folder</span>
        </li>
        <li>
          <strong>02</strong>
          <span>Review the file and language inventory</span>
        </li>
        <li>
          <strong>03</strong>
          <span>Inspect dependencies and unresolved imports</span>
        </li>
      </ol>
    </section>
  );
}
