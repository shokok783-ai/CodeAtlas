import { describe, expect, it } from 'vitest';
import {
  DEFAULT_ANALYSIS_OPTIONS,
  DEFAULT_SCAN_OPTIONS,
  type DependencyGraph,
} from './contracts';

describe('contract defaults', () => {
  it('mirrors the Rust analysis bounds', () => {
    expect(DEFAULT_ANALYSIS_OPTIONS).toEqual({
      maxSourceBytes: 1_000_000,
      maxFiles: 5_000,
      maxEdges: 100_000,
      includeTypeOnly: true,
    });
    expect(DEFAULT_SCAN_OPTIONS.maxFileBytes).toBe(2_000_000);
  });

  it('accepts a camelCase graph payload shaped like the Rust contract', () => {
    const graph: DependencyGraph = {
      root: 'C:/repo',
      nodes: [
        {
          id: 'src/a.ts',
          label: 'a.ts',
          kind: 'file',
          language: 'TypeScript',
          path: 'src/a.ts',
        },
      ],
      edges: [
        {
          from: 'src/a.ts',
          to: 'external:react',
          specifier: 'react',
          kind: 'named',
          typeOnly: false,
          line: 1,
          column: 1,
        },
      ],
      unresolved: [],
      unsupported: [],
      external: [{ package: 'react', importers: 1 }],
      parseFailures: [],
      symbols: [
        {
          path: 'src/a.ts',
          name: 'main',
          kind: 'function',
          line: 3,
          column: 1,
          exported: true,
        },
      ],
      summary: {
        filesAnalyzed: 1,
        filesSkipped: 0,
        nodes: 1,
        internalEdges: 0,
        externalDependencies: 1,
        unresolvedImports: 0,
        unsupportedReferences: 0,
        parseFailures: 0,
        symbols: 1,
        analysisDurationMs: 4,
        truncated: false,
      },
    };

    expect(graph.edges[0]?.specifier).toBe('react');
    expect(graph.summary.analysisDurationMs).toBe(4);
    expect(graph.symbols[0]?.exported).toBe(true);
  });
});
