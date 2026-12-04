/** Mirrors `src-tauri/src/models.rs`, `analysis/mod.rs` and `graph/mod.rs`. */

export interface ScanOptions {
  maxFileBytes: number;
  maxFiles: number;
  includeHidden: boolean;
}

export interface FileRecord {
  path: string;
  language: string;
  sizeBytes: number;
}

export interface LanguageStat {
  language: string;
  files: number;
  bytes: number;
}

export interface ScanResult {
  root: string;
  scannedAt: string;
  files: FileRecord[];
  languages: LanguageStat[];
  skipped: number;
  truncated: boolean;
  warnings: string[];
}

export type ScanStatus = 'idle' | 'scanning' | 'ready' | 'error';

export const DEFAULT_SCAN_OPTIONS: ScanOptions = {
  maxFileBytes: 2_000_000,
  maxFiles: 50_000,
  includeHidden: false,
};

export type SymbolKind = 'function' | 'class' | 'interface' | 'type' | 'enum' | 'variable' | 'module';

export interface SymbolRecord {
  path: string;
  name: string;
  kind: SymbolKind;
  line: number;
  column: number;
  exported: boolean;
}

export type ImportKind =
  | 'default'
  | 'named'
  | 'namespace'
  | 'sideEffect'
  | 'reexport'
  | 'dynamic'
  | 'require';

export interface ImportRecord {
  source: string;
  names: string[];
  line: number;
  column: number;
  kind: ImportKind;
  typeOnly: boolean;
}

export type ExportKind = 'named' | 'default' | 'reexport';

export interface ExportRecord {
  name: string;
  kind: ExportKind;
  line: number;
}

export interface UnsupportedSource {
  expression: string;
  line: number;
}

export interface FileAnalysis {
  path: string;
  language: string;
  imports: ImportRecord[];
  exports: ExportRecord[];
  symbols: SymbolRecord[];
  unsupported: UnsupportedSource[];
  parseFailed: boolean;
  parseError: string | null;
  truncated: boolean;
}

export type NodeKind = 'file' | 'module' | 'directory' | 'externalPackage';

export interface DependencyNode {
  id: string;
  label: string;
  kind: NodeKind;
  language: string;
  path: string | null;
}

export type EdgeKind =
  | 'default'
  | 'named'
  | 'namespace'
  | 'sideEffect'
  | 'reexport'
  | 'dynamic'
  | 'require';

export interface DependencyEdge {
  from: string;
  to: string;
  specifier: string;
  kind: EdgeKind;
  typeOnly: boolean;
  line: number;
  column: number;
}

export interface UnresolvedImport {
  source: string;
  specifier: string;
  line: number;
  reason: string;
}

export interface UnsupportedImport {
  source: string;
  specifier: string;
  line: number;
  reason: string;
}

export interface ParseFailure {
  path: string;
  message: string;
}

export interface ExternalDependency {
  package: string;
  importers: number;
}

export interface AnalysisSummary {
  filesAnalyzed: number;
  filesSkipped: number;
  nodes: number;
  internalEdges: number;
  externalDependencies: number;
  unresolvedImports: number;
  unsupportedReferences: number;
  parseFailures: number;
  symbols: number;
  analysisDurationMs: number;
  truncated: boolean;
}

export interface DependencyGraph {
  root: string;
  nodes: DependencyNode[];
  edges: DependencyEdge[];
  unresolved: UnresolvedImport[];
  unsupported: UnsupportedImport[];
  external: ExternalDependency[];
  parseFailures: ParseFailure[];
  symbols: SymbolRecord[];
  summary: AnalysisSummary;
}

export interface AnalysisOptions {
  maxSourceBytes: number;
  maxFiles: number;
  maxEdges: number;
  includeTypeOnly: boolean;
}

export const DEFAULT_ANALYSIS_OPTIONS: AnalysisOptions = {
  maxSourceBytes: 1_000_000,
  maxFiles: 5_000,
  maxEdges: 100_000,
  includeTypeOnly: true,
};

export const PLANNED_SECTIONS = [
  { key: 'docs', label: 'Documentation', detail: 'Planned' },
  { key: 'ai', label: 'AI explanations', detail: 'Opt-in, planned' },
] as const;
