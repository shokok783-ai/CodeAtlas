import { Sidebar } from './components/Sidebar';
import { TopBar } from './components/TopBar';
import { Workspace } from './components/Workspace';
import { StatusPanel } from './components/StatusPanel';

export default function App() {
  return (
    <div className="app-shell">
      <Sidebar />
      <div className="main-area">
        <TopBar />
        <main className="workspace-scroll">
          <Workspace />
        </main>
        <StatusPanel />
      </div>
    </div>
  );
}
