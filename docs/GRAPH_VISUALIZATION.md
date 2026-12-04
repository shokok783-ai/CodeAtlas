# Graph Visualization

Mission 003 renders the deterministic `DependencyGraph` produced by the static analyzer as an interactive canvas. The renderer never invents dependencies and never executes repository code: every node and edge is projected from the real Rust analysis result. Related reading: [ARCHITECTURE.md](../ARCHITECTURE.md), [STATIC_ANALYSIS.md](STATIC_ANALYSIS.md), [DECISIONS.md](DECISIONS.md) (ADR-010, ADR-012), [ROADMAP.md](../ROADMAP.md).

## Decision and technology

The visualization layer uses **`@xyflow/react` 13.0.3** (React Flow), recorded in **ADR-012**. Alternatives considered were Cytoscape.js and D3/Sigma; `@xyflow/react` was preferred because it is React-native, TypeScript-friendly, actively maintained, MIT-licensed, and already planned in ADR-002.

Verification facts: MIT license; peer dependencies React / react-dom / `@types` >= 18 (the project uses React 19.3.1); engines Node >= 20; repository `github.com/xyflow/xyflow`; npm last modified 2026-11-23 (actively maintained). Context7 MCP was unavailable during verification (invalid API key), so the decision was validated against npm registry metadata and the official reactflow.dev documentation rather than Context7 docs.

Official guidance applied: React Flow 13 is compiled with React Compiler, so custom node and edge components are declared outside the parent component or memoized; callbacks are memoized with `useCallback`; and components avoid reading the `nodes`/`edges` arrays from the store to prevent unnecessary re-renders.

## Data flow

```text
analyze_repository (Rust) -> DependencyGraph (shared contract)
  -> useAtlasStore.analysis
  -> buildFlowGraph(analysis, filters)        [src/lib/graphView.ts, pure]
       filter -> dedup -> enforce limits -> layoutGraph
  -> useMemo -> useNodesState / useEdgesState
  -> GraphView (ReactFlow + Controls + Background)
  -> selection -> nodeDetails / edgeDetails -> details panel
```

`buildFlowGraph` is a pure function of the graph and the current filters. `GraphView` memoizes it with `useMemo` keyed on `[analysis, filters]` and pushes the result into React Flow's node/edge state. The projection stores all display data in each node's `data` object, so the node component does not read graph arrays from the React Flow store.

## Node and edge identity

- **Internal nodes** use the normalized repository-relative path as their id (forward slashes), matching the Rust contract.
- **External nodes** use `external:<package>` as their id.
- **Edges** point from importer to dependency, preserving the ADR-010 direction. Their React Flow id is a stable composite: `from|to|specifier|kind|line|column`.
- Nodes and edges are defensively deduplicated in the projection by id and composite id respectively, even though the Rust graph is already deduplicated.
- Node display data includes label, path, language, kind, unresolved count, and symbol count; edge display data includes specifier, kind, type-only flag, and line/column.

No dependency is synthesized for display: if an edge is not in the `DependencyGraph`, it is not shown.

## Visual distinction

- Internal nodes have a solid border.
- External-package nodes have a dashed gray border.
- Source nodes with unresolved imports have an amber border and a badge showing the unresolved count.
- Selected nodes/edges receive a selected style; edges to external nodes use a muted stroke color.

## Interactions

- **Selection:** clicking a node or edge opens the details panel; the Clear button dismisses the selection. Selection resets when the analysis changes.
- **Pan and zoom:** provided by `ReactFlow` with `Controls` (interactive toggle hidden) and `Background`; zoom is clamped to 0.1–2 and the initial view is fitted.
- **Details panel:** for a node — identity, language, outgoing and incoming counts, unresolved list with reasons, and symbol list; for an edge — from, to, kind, type-only flag, and `line:column`. The panel uses `aria-live="polite"` so changes are announced.
- **States:** empty (no analysis), no-nodes-match-filters (with Reset filters), and truncation notice when limits are hit.

## Filters

- **Search:** case-insensitive substring match over node id, label, and path (filename / module / path).
- **Languages:** checkboxes derived from the analysis; when any are selected, only internal nodes of those languages are shown (external packages are unaffected).
- **External packages:** a checkbox toggles `external:*` nodes.
- **Reset filters:** restores the defaults (`search: ''`, no language selection, `showExternal: true`).
- Filtering is applied before limits, so narrowing filters can reveal nodes that were previously truncated.

## Unresolved highlighting

Unresolved imports are counted per source node from the `graph.unresolved` list. A node with a nonzero count is marked with an amber border and an `N unresolved` badge; the details panel lists each unresolved specifier with its reason. This mirrors the tabular Unresolved section in the Analysis view and does not change resolution behavior.

## Layout strategy

`layoutGraph` is a pure, deterministic left-to-right layered layout with no `dagre` or `elkjs` dependency:

1. Build indegree and adjacency maps from the visible edges (edges referencing filtered-out nodes are ignored).
2. Seed a queue with zero-indegree nodes at depth 0 and assign each successor `depth + 1`; a node keeps the first depth assigned.
3. Nodes in cycles or unreachable from a root receive a stable fallback depth derived from their index (`index % 8 + 1`), so disconnected components and cycles still render deterministically.
4. Position nodes at `x = column * 280`, `y = row * 104`, with rows assigned in node order within each column.

Because the layout is derived only from graph structure and filter output, the same input always produces the same positions.

## Limits and measured budget

| Limit | Value | Behavior |
| --- | --- | --- |
| `GRAPH_LIMITS.maxNodes` | 250 | Extra nodes are omitted; `omittedNodes` is reported |
| `GRAPH_LIMITS.maxEdges` | 500 | Extra edges are omitted; `omittedEdges` is reported |

When either limit is exceeded, a notice shows the visible and total counts and suggests narrowing filters. A generated representative **400-node graph** was projected and laid out in **1.18 ms in Node** on the Windows development baseline; the Vitest performance-budget test asserts **< 1000 ms**. This is a projection + layout measurement only — **browser rendering FPS was not measured**.

## Accessibility

- The section is labelled "Interactive architecture graph"; node groups expose `role="group"` and an `aria-label` that includes the label and marks external packages.
- The search input has an `sr-only` label; the language checkboxes are wrapped in a `role="group"` with an `aria-label`.
- Truncation notices use `role="status"`; the details panel uses `aria-live="polite"`.
- React Flow nodes and edges are focusable; the canvas supports keyboard-accessible controls via `Controls`.

## Test coverage

Frontend Vitest coverage (19 tests total after M003, including the graph tests) includes: projection from a real `DependencyGraph`, defensive node/edge deduplication, search, language filtering, external-package toggle, unresolved highlighting, node/edge limits and truncation counts, node/edge selection details, deterministic layout, the performance budget, and the persisted contract shape. Rust tests for the graph assembly itself are described in [STATIC_ANALYSIS.md](STATIC_ANALYSIS.md).

## Limitations

- Browser rendering FPS was **not** measured; only projection + layout time (1.18 ms for 400 nodes in Node) is documented.
- No cycle detection or cycle-aware layout optimization: cyclic/unreachable nodes use a stable fallback column.
- Rendering is capped at 250 nodes and 500 edges; large graphs require narrower filters.
- The graph is syntactic, not type-aware; re-export chains are edges, not inlined.
- The workspace does not yet expose cluster summaries, and the `load_cached_analysis` command is not wired into automatic session restore (see [PERSISTENCE.md](PERSISTENCE.md)).
- No browser-end-to-end desktop-window verification was performed in this environment.
