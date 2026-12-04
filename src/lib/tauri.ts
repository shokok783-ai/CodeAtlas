import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import type {
  AnalysisOptions,
  DependencyGraph,
  ScanOptions,
  ScanResult,
} from '../types/contracts';

export async function pickRepository(): Promise<string | null> {
  const selection = await open({
    directory: true,
    multiple: false,
    title: 'Select a repository to analyse',
  });
  return typeof selection === 'string' ? selection : null;
}

export async function scanRepository(
  path: string,
  options: ScanOptions,
): Promise<ScanResult> {
  return invoke<ScanResult>('scan_repository', { path, options });
}

export async function analyzeRepository(
  path: string,
  options: AnalysisOptions,
): Promise<DependencyGraph> {
  return invoke<DependencyGraph>('analyze_repository', { path, options });
}

export async function cacheAnalysis(graph: DependencyGraph): Promise<void> {
  await invoke<void>('cache_analysis', { graph });
}

export async function loadCachedAnalysis(root: string): Promise<DependencyGraph | null> {
  return invoke<DependencyGraph | null>('load_cached_analysis', { root });
}

export async function clearAnalysisCache(): Promise<void> {
  await invoke<void>('clear_analysis_cache');
}
