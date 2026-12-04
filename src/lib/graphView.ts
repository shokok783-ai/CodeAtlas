import type { Edge, Node } from '@xyflow/react';
import type {
  DependencyGraph,
  DependencyNode,
  EdgeKind,
  NodeKind,
  UnresolvedImport,
} from '../types/contracts';

export const GRAPH_LIMITS = {
  maxNodes: 250,
  maxEdges: 500,
} as const;

export interface GraphFilters {
  search: string;
  languages: string[];
  showExternal: boolean;
}

export const DEFAULT_GRAPH_FILTERS: GraphFilters = {
  search: '',
  languages: [],
  showExternal: true,
};

export type AtlasNodeData = {
  label: string;
  path: string | null;
  language: string;
  kind: NodeKind;
  unresolved: number;
  symbols: number;
};

export type AtlasNode = Node<AtlasNodeData, 'atlas'>;

export type AtlasEdgeData = {
  specifier: string;
  kind: EdgeKind;
  typeOnly: boolean;
  line: number;
  column: number;
};

export type AtlasFlowEdge = Edge<AtlasEdgeData>;

export interface FlowGraph {
  nodes: AtlasNode[];
  edges: AtlasFlowEdge[];
  truncated: boolean;
  omittedNodes: number;
  omittedEdges: number;
}

function unresolvedCounts(graph: DependencyGraph): Map<string, number> {
  const counts = new Map<string, number>();
  for (const item of graph.unresolved) {
    counts.set(item.source, (counts.get(item.source) ?? 0) + 1);
  }
  return counts;
}

function matchesSearch(node: DependencyNode, needle: string): boolean {
  if (!needle) return true;
  return [node.id, node.label, node.path ?? '']
    .some((value) => value.toLowerCase().includes(needle));
}

/** Project a Rust DependencyGraph into memoizable React Flow data. */
export function buildFlowGraph(
  graph: DependencyGraph,
  filters: GraphFilters = DEFAULT_GRAPH_FILTERS,
): FlowGraph {
  const needle = filters.search.trim().toLowerCase();
  const unresolved = unresolvedCounts(graph);
  const symbolCounts = new Map<string, number>();
  for (const symbol of graph.symbols) {
    symbolCounts.set(symbol.path, (symbolCounts.get(symbol.path) ?? 0) + 1);
  }

  const included = new Map<string, DependencyNode>();
  for (const node of graph.nodes) {
    if (!filters.showExternal && node.kind === 'externalPackage') continue;
    if (filters.languages.length > 0 && node.kind !== 'externalPackage') {
      if (!filters.languages.includes(node.language)) continue;
    }
    if (!matchesSearch(node, needle)) continue;
    if (!included.has(node.id)) included.set(node.id, node); // defensive dedup
  }

  const sortedNodes = [...included.values()].sort((a, b) => a.id.localeCompare(b.id));
  const omittedNodes = Math.max(0, sortedNodes.length - GRAPH_LIMITS.maxNodes);
  const visibleNodes = sortedNodes.slice(0, GRAPH_LIMITS.maxNodes);
  const visibleIds = new Set(visibleNodes.map((node) => node.id));

  const seenEdges = new Set<string>();
  const edges: AtlasFlowEdge[] = [];
  for (const edge of graph.edges) {
    if (!visibleIds.has(edge.from) || !visibleIds.has(edge.to)) continue;
    const key = [edge.from, edge.to, edge.specifier, edge.kind, edge.line, edge.column].join('|');
    if (seenEdges.has(key)) continue;
    seenEdges.add(key);
    edges.push({
      id: key,
      source: edge.from,
      target: edge.to,
      type: 'smoothstep',
      data: {
        specifier: edge.specifier,
        kind: edge.kind,
        typeOnly: edge.typeOnly,
        line: edge.line,
        column: edge.column,
      },
      style: {
        stroke: edge.to.startsWith('external:') ? '#8b9bad' : '#4da3ff',
        strokeWidth: 1.4,
      },
    });
  }
  edges.sort((a, b) => a.id.localeCompare(b.id));
  const omittedEdges = Math.max(0, edges.length - GRAPH_LIMITS.maxEdges);

  const nodes = layoutGraph(
    visibleNodes.map((node) => ({
      id: node.id,
      type: 'atlas' as const,
      position: { x: 0, y: 0 },
      data: {
        label: node.label,
        path: node.path,
        language: node.language,
        kind: node.kind,
        unresolved: unresolved.get(node.id) ?? 0,
        symbols: symbolCounts.get(node.id) ?? 0,
      },
    })),
    edges,
  );

  return {
    nodes,
    edges: edges.slice(0, GRAPH_LIMITS.maxEdges),
    truncated: omittedNodes > 0 || omittedEdges > 0,
    omittedNodes,
    omittedEdges,
  };
}

/** Deterministic left-to-right layered layout; no external layout dependency. */
export function layoutGraph(nodes: AtlasNode[], edges: AtlasFlowEdge[]): AtlasNode[] {
  const byId = new Map(nodes.map((node) => [node.id, node]));
  const indegree = new Map(nodes.map((node) => [node.id, 0]));
  const outgoing = new Map<string, string[]>(nodes.map((node) => [node.id, []]));
  for (const edge of edges) {
    if (!byId.has(edge.source) || !byId.has(edge.target)) continue;
    outgoing.get(edge.source)?.push(edge.target);
    indegree.set(edge.target, (indegree.get(edge.target) ?? 0) + 1);
  }

  const depth = new Map<string, number>();
  const queue = nodes.filter((node) => (indegree.get(node.id) ?? 0) === 0).map((node) => node.id);
  queue.forEach((id) => depth.set(id, 0));
  for (let index = 0; index < queue.length; index += 1) {
    const id = queue[index];
    const nextDepth = (depth.get(id) ?? 0) + 1;
    for (const target of outgoing.get(id) ?? []) {
      if (depth.has(target)) continue;
      depth.set(target, nextDepth);
      queue.push(target);
    }
  }
  // Cycles and unreachable nodes get a stable fallback depth.
  nodes.forEach((node, index) => {
    if (!depth.has(node.id)) depth.set(node.id, (index % 8) + 1);
  });

  const rows = new Map<number, number>();
  return nodes.map((node) => {
    const column = depth.get(node.id) ?? 0;
    const row = rows.get(column) ?? 0;
    rows.set(column, row + 1);
    return {
      ...node,
      position: { x: column * 280, y: row * 104 },
    };
  });
}

export interface NodeDetails {
  node: DependencyNode;
  outgoing: AtlasFlowEdge[];
  incoming: AtlasFlowEdge[];
  unresolved: UnresolvedImport[];
  symbols: string[];
}

export function nodeDetails(graph: DependencyGraph, id: string): NodeDetails | null {
  const node = graph.nodes.find((item) => item.id === id);
  if (!node) return null;
  return {
    node,
    outgoing: graph.edges
      .filter((edge) => edge.from === id)
      .map((edge) => ({
        id: `${edge.from}|${edge.to}|${edge.specifier}|${edge.kind}|${edge.line}|${edge.column}`,
        source: edge.from,
        target: edge.to,
        type: 'smoothstep' as const,
        data: {
          specifier: edge.specifier,
          kind: edge.kind,
          typeOnly: edge.typeOnly,
          line: edge.line,
          column: edge.column,
        },
      })),
    incoming: graph.edges
      .filter((edge) => edge.to === id)
      .map((edge) => ({
        id: `${edge.from}|${edge.to}|${edge.specifier}|${edge.kind}|${edge.line}|${edge.column}`,
        source: edge.from,
        target: edge.to,
        type: 'smoothstep' as const,
        data: {
          specifier: edge.specifier,
          kind: edge.kind,
          typeOnly: edge.typeOnly,
          line: edge.line,
          column: edge.column,
        },
      })),
    unresolved: graph.unresolved.filter((item) => item.source === id),
    symbols: graph.symbols
      .filter((symbol) => symbol.path === id)
      .map((symbol) => `${symbol.kind} ${symbol.name}:${symbol.line}`),
  };
}

export function edgeDetails(graph: DependencyGraph, id: string) {
  const key = id.split('|');
  const edge = graph.edges.find(
    (item) =>
      [item.from, item.to, item.specifier, item.kind, item.line, item.column]
        .join('|') === id,
  );
  if (!edge) return null;
  return { edge, parts: key.length };
}
