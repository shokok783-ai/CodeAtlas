import { describe, expect, it } from 'vitest';
import {
  buildFlowGraph,
  DEFAULT_GRAPH_FILTERS,
  edgeDetails,
  GRAPH_LIMITS,
  layoutGraph,
  nodeDetails,
} from './graphView';
import type { DependencyGraph, DependencyNode } from '../types/contracts';

function node(id: string, language = 'TypeScript'): DependencyNode {
  return {
    id,
    label: id.split('/').pop() ?? id,
    kind: id.startsWith('external:') ? 'externalPackage' : 'file',
    language,
    path: id.startsWith('external:') ? null : id,
  };
}

function sampleGraph(): DependencyGraph {
  return {
    root: '/repo',
    nodes: [
      node('src/app.ts'),
      node('src/util.ts'),
      node('src/view.tsx', 'TSX'),
      node('external:react', 'package'),
    ],
    edges: [
      {
        from: 'src/app.ts',
        to: 'src/util.ts',
        specifier: './util',
        kind: 'named',
        typeOnly: false,
        line: 1,
        column: 1,
      },
      {
        from: 'src/app.ts',
        to: 'external:react',
        specifier: 'react',
        kind: 'default',
        typeOnly: false,
        line: 2,
        column: 1,
      },
    ],
    unresolved: [
      { source: 'src/app.ts', specifier: './missing', line: 3, reason: 'not found' },
    ],
    unsupported: [],
    external: [{ package: 'react', importers: 1 }],
    parseFailures: [],
    symbols: [
      {
        path: 'src/app.ts',
        name: 'App',
        kind: 'function',
        line: 4,
        column: 1,
        exported: true,
      },
    ],
    summary: {
      filesAnalyzed: 3,
      filesSkipped: 0,
      nodes: 4,
      internalEdges: 1,
      externalDependencies: 1,
      unresolvedImports: 1,
      unsupportedReferences: 0,
      parseFailures: 0,
      symbols: 1,
      analysisDurationMs: 3,
      truncated: false,
    },
  };
}

describe('buildFlowGraph', () => {
  it('handles an empty graph without fabricated nodes', () => {
    const empty: DependencyGraph = {
      ...sampleGraph(),
      nodes: [],
      edges: [],
      symbols: [],
      unresolved: [],
      external: [],
    };
    const result = buildFlowGraph(empty, DEFAULT_GRAPH_FILTERS);
    expect(result.nodes).toHaveLength(0);
    expect(result.edges).toHaveLength(0);
    expect(result.truncated).toBe(false);
  });

  it('uses stable ids and prevents duplicate nodes and edges', () => {
    const graph = sampleGraph();
    graph.nodes.push({ ...graph.nodes[0] });
    graph.edges.push({ ...graph.edges[0] });
    const result = buildFlowGraph(graph, DEFAULT_GRAPH_FILTERS);
    expect(result.nodes).toHaveLength(4);
    expect(result.edges).toHaveLength(2);
    expect(new Set(result.nodes.map((n) => n.id)).size).toBe(result.nodes.length);
    expect(new Set(result.edges.map((e) => e.id)).size).toBe(result.edges.length);
    expect(result.nodes.every((n) => n.type === 'atlas')).toBe(true);
  });

  it('searches by filename and by module path', () => {
    const byFile = buildFlowGraph(sampleGraph(), {
      ...DEFAULT_GRAPH_FILTERS,
      search: 'util.ts',
    });
    expect(byFile.nodes.map((n) => n.id)).toEqual(['src/util.ts']);
    const byModule = buildFlowGraph(sampleGraph(), {
      ...DEFAULT_GRAPH_FILTERS,
      search: 'app',
    });
    expect(byModule.nodes.map((n) => n.id)).toEqual(['src/app.ts']);
  });

  it('filters languages and external packages', () => {
    const tsx = buildFlowGraph(sampleGraph(), {
      ...DEFAULT_GRAPH_FILTERS,
      languages: ['TSX'],
    });
    expect(tsx.nodes.map((n) => n.id)).toEqual(['external:react', 'src/view.tsx']);
    const internalOnly = buildFlowGraph(sampleGraph(), {
      ...DEFAULT_GRAPH_FILTERS,
      showExternal: false,
    });
    expect(internalOnly.nodes.some((n) => n.id === 'external:react')).toBe(false);
    expect(internalOnly.edges).toHaveLength(1);
  });

  it('highlights sources of unresolved imports', () => {
    const result = buildFlowGraph(sampleGraph(), DEFAULT_GRAPH_FILTERS);
    const app = result.nodes.find((n) => n.id === 'src/app.ts');
    expect(app?.data.unresolved).toBe(1);
    const util = result.nodes.find((n) => n.id === 'src/util.ts');
    expect(util?.data.unresolved).toBe(0);
  });

  it('enforces large graph limits with feedback', () => {
    const big = sampleGraph();
    big.nodes = Array.from({ length: GRAPH_LIMITS.maxNodes + 10 }, (_, i) =>
      node(`src/file-${String(i).padStart(4, '0')}.ts`),
    );
    big.edges = [];
    const result = buildFlowGraph(big, DEFAULT_GRAPH_FILTERS);
    expect(result.nodes).toHaveLength(GRAPH_LIMITS.maxNodes);
    expect(result.truncated).toBe(true);
    expect(result.omittedNodes).toBe(10);
  });

  it('is deterministic for identical inputs', () => {
    const graph = sampleGraph();
    expect(buildFlowGraph(graph)).toEqual(buildFlowGraph(graph));
  });
});

describe('selection details', () => {
  it('returns node details with outgoing edges, unresolved imports and symbols', () => {
    const details = nodeDetails(sampleGraph(), 'src/app.ts');
    expect(details).not.toBeNull();
    expect(details?.outgoing).toHaveLength(2);
    expect(details?.unresolved[0]?.specifier).toBe('./missing');
    expect(details?.symbols).toContain('function App:4');
  });

  it('returns null for unknown ids and finds edges by stable id', () => {
    const graph = sampleGraph();
    expect(nodeDetails(graph, 'nope')).toBeNull();
    const utilEdge = graph.edges.find((edge) => edge.specifier === './util');
    const id = [
      utilEdge?.from,
      utilEdge?.to,
      utilEdge?.specifier,
      utilEdge?.kind,
      utilEdge?.line,
      utilEdge?.column,
    ].join('|');
    expect(edgeDetails(graph, id)?.edge.specifier).toBe('./util');
    expect(edgeDetails(graph, 'missing')).toBeNull();
  });
});

describe('layout', () => {
  it('places disconnected components without overlap and keeps ids stable', () => {
    const graph = buildFlowGraph(sampleGraph(), DEFAULT_GRAPH_FILTERS);
    const positions = graph.nodes.map((n) => `${n.id}:${n.position.x},${n.position.y}`);
    expect(new Set(positions).size).toBe(positions.length);
    expect(layoutGraph(graph.nodes, graph.edges)).toEqual(graph.nodes);
  });
});

describe('performance budget', () => {
  it('projects a representative 400-node graph within 1000 ms', () => {
    const graph = sampleGraph();
    graph.nodes = Array.from({ length: 400 }, (_, i) =>
      node(`src/module-${String(i).padStart(4, '0')}.ts`),
    );
    graph.edges = graph.nodes.slice(1).map((target, index) => ({
      from: graph.nodes[index].id,
      to: target.id,
      specifier: `./module-${String(index).padStart(4, '0')}`,
      kind: 'named',
      typeOnly: false,
      line: index + 1,
      column: 1,
    }));
    const started = performance.now();
    const result = buildFlowGraph(graph, DEFAULT_GRAPH_FILTERS);
    const elapsed = performance.now() - started;
    expect(result.truncated).toBe(true);
    expect(elapsed).toBeLessThan(1000);
  });
});
