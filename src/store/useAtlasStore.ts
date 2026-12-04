import { create } from 'zustand';
import { isDesktopRuntime } from '../lib/desktop';
import {
  analyzeRepository,
  cacheAnalysis,
  clearAnalysisCache,
  pickRepository,
  scanRepository,
} from '../lib/tauri';
import {
  DEFAULT_ANALYSIS_OPTIONS,
  DEFAULT_SCAN_OPTIONS,
  type AnalysisOptions,
  type DependencyGraph,
  type ScanOptions,
  type ScanResult,
  type ScanStatus,
} from '../types/contracts';

export type WorkspaceView = 'inventory' | 'analysis' | 'graph';

interface AtlasState {
  repositoryPath: string | null;
  scanResult: ScanResult | null;
  status: ScanStatus;
  error: string | null;
  options: ScanOptions;
  analysis: DependencyGraph | null;
  analysisStatus: ScanStatus;
  analysisError: string | null;
  cacheStatus: 'idle' | 'saving' | 'saved' | 'error';
  analysisOptions: AnalysisOptions;
  view: WorkspaceView;
  openRepository: () => Promise<void>;
  rescan: () => Promise<void>;
  runAnalysis: () => Promise<void>;
  clearRepository: () => void;
  clearCache: () => Promise<void>;
  setView: (view: WorkspaceView) => void;
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export const useAtlasStore = create<AtlasState>((set, get) => {
  const runAnalysis = async (path: string): Promise<void> => {
    set({ analysisStatus: 'scanning', analysisError: null, analysis: null });
    try {
      const analysis = await analyzeRepository(path, get().analysisOptions);
      set({ analysis, analysisStatus: 'ready', view: 'analysis', cacheStatus: 'saving' });
      try {
        await cacheAnalysis(analysis);
        set({ cacheStatus: 'saved' });
      } catch {
        // Persistence is optional; analysis results remain fully usable.
        set({ cacheStatus: 'error' });
      }
    } catch (error) {
      set({ analysis: null, analysisStatus: 'error', analysisError: messageOf(error) });
    }
  };

  const runScan = async (path: string): Promise<boolean> => {
    set({ status: 'scanning', error: null, repositoryPath: path, analysis: null });
    try {
      const result = await scanRepository(path, get().options);
      set({ scanResult: result, status: 'ready' });
      return true;
    } catch (error) {
      set({ scanResult: null, status: 'error', error: messageOf(error) });
      return false;
    }
  };

  return {
    repositoryPath: null,
    scanResult: null,
    status: 'idle',
    error: null,
    options: DEFAULT_SCAN_OPTIONS,
    analysis: null,
    analysisStatus: 'idle',
    analysisError: null,
    cacheStatus: 'idle',
    analysisOptions: DEFAULT_ANALYSIS_OPTIONS,
    view: 'inventory',

    openRepository: async () => {
      if (!isDesktopRuntime()) {
        set({
          status: 'error',
          error: 'Repository scanning requires the CodeAtlas desktop runtime.',
        });
        return;
      }
      try {
        const path = await pickRepository();
        if (path && (await runScan(path))) {
          await runAnalysis(path);
        }
      } catch (error) {
        set({ status: 'error', error: messageOf(error) });
      }
    },

    rescan: async () => {
      const path = get().repositoryPath;
      if (path && (await runScan(path))) {
        await runAnalysis(path);
      }
    },

    runAnalysis: async () => {
      const path = get().repositoryPath;
      if (path) await runAnalysis(path);
    },

    clearRepository: () =>
      set({
        repositoryPath: null,
        scanResult: null,
        status: 'idle',
        error: null,
        analysis: null,
        analysisStatus: 'idle',
        analysisError: null,
        cacheStatus: 'idle',
        view: 'inventory',
      }),

    clearCache: async () => {
      try {
        await clearAnalysisCache();
        set({ cacheStatus: 'idle' });
      } catch {
        set({ cacheStatus: 'error' });
      }
    },

    setView: (view) => set({ view }),
  };
});
