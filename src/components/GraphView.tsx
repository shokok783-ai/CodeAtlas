import { memo, useCallback, useEffect, useMemo, useState, type MouseEvent } from 'react';
import {
  Background,
  Controls,
  Handle,
  Position,
  ReactFlow,
  useEdgesState,
  useNodesState,
  type NodeProps,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';

import {
  buildFlowGraph,
  DEFAULT_GRAPH_FILTERS,
  edgeDetails,
  nodeDetails,
  type AtlasFlowEdge,
  type AtlasNode,
  type GraphFilters,
} from '../lib/graphView';
import { formatCount, shortenPath } from '../lib/format';
import { useAtlasStore } from '../store/useAtlasStore';

const GraphNode = memo(({ data, selected }: NodeProps<AtlasNode>) => {
  const external = data.kind === 'externalPackage';
  return (
    <div
      className={`graph-node ${external ? 'external' : 'internal'} ${data.unresolved > 0 ? 'has-unresolved' : ''} ${selected ? 'selected' : ''}`}
      role="group"
      aria-label={`${data.label}${external ? ', external package' : ''}`}
    >
      <Handle type="target" position={Position.Left} isConnectable={false} />
      <div className="graph-node-label" title={data.path ?? data.label}>
        {data.label}
      </div>
      <div className="graph-node-meta">
        <span>{data.language}</span>
        {data.unresolved > 0 && <span className="graph-warning">{data.unresolved} unresolved</span>}
        {data.symbols > 0 && <span>{formatCount(data.symbols)} symbols</span>}
      </div>
      <Handle type="source" position={Position.Right} isConnectable={false} />
    </div>
  );
});
GraphNode.displayName = 'GraphNode';

// Defined outside the component so React Flow does not re-render every node.
const nodeTypes = { atlas: GraphNode };

type Selection = { kind: 'node' | 'edge'; id: string } | null;

export function GraphView() {
  const analysis = useAtlasStore((state) => state.analysis);
  const [filters, setFilters] = useState<GraphFilters>(DEFAULT_GRAPH_FILTERS);
  const [selection, setSelection] = useState<Selection>(null);
  const [nodes, setNodes, onNodesChange] = useNodesState<AtlasNode>([]);
  const [edges, setEdges, onEdgesChange] = useEdgesState<AtlasFlowEdge>([]);

  const flow = useMemo(
    () => (analysis ? buildFlowGraph(analysis, filters) : { nodes: [], edges: [], truncated: false, omittedNodes: 0, omittedEdges: 0 }),
    [analysis, filters],
  );

  useEffect(() => {
    setNodes(flow.nodes);
    setEdges(flow.edges);
  }, [flow.nodes, flow.edges, setNodes, setEdges]);

  useEffect(() => {
    setSelection(null);
  }, [analysis]);

  const onNodeClick = useCallback((_event: MouseEvent, node: AtlasNode) => {
    setSelection({ kind: 'node', id: node.id });
  }, []);
  const onEdgeClick = useCallback((_event: MouseEvent, edge: AtlasFlowEdge) => {
    setSelection({ kind: 'edge', id: edge.id });
  }, []);

  if (!analysis) {
    return (
      <section className="message-view">
        <p className="eyebrow">Architecture graph</p>
        <h2>No graph to display</h2>
        <p className="empty-copy">Run an analysis on a repository to build the dependency graph.</p>
      </section>
    );
  }

  const languages = [...new Set(analysis.nodes.map((node) => node.language))].sort();
  const details = selection?.kind === 'node'
    ? nodeDetails(analysis, selection.id)
    : selection?.kind === 'edge'
      ? edgeDetails(analysis, selection.id)
      : null;

  return (
    <section className="graph-view" aria-label="Interactive architecture graph">
      <div className="graph-toolbar">
        <label className="graph-search">
          <span className="sr-only">Search nodes by filename or module</span>
          <input
            type="search"
            value={filters.search}
            placeholder="Search files or modules…"
            onChange={(event) => setFilters((current) => ({ ...current, search: event.target.value }))}
          />
        </label>
        <label className="graph-check">
          <input
            type="checkbox"
            checked={filters.showExternal}
            onChange={(event) =>
              setFilters((current) => ({ ...current, showExternal: event.target.checked }))
            }
          />
          External packages
        </label>
        <div className="graph-language-filters" role="group" aria-label="Language filters">
          {languages.map((language) => (
            <label className="graph-check" key={language}>
              <input
                type="checkbox"
                checked={filters.languages.includes(language)}
                onChange={(event) =>
                  setFilters((current) => ({
                    ...current,
                    languages: event.target.checked
                      ? [...current.languages, language]
                      : current.languages.filter((item) => item !== language),
                  }))
                }
              />
              {language}
            </label>
          ))}
        </div>
        <button
          className="button subtle"
          type="button"
          onClick={() => setFilters(DEFAULT_GRAPH_FILTERS)}
        >
          Reset filters
        </button>
      </div>

      {flow.truncated && (
        <p className="notice graph-notice" role="status">
          Graph limits reached: showing {formatCount(flow.nodes.length)} of{' '}
          {formatCount(flow.nodes.length + flow.omittedNodes)} nodes and {formatCount(flow.edges.length)} of{' '}
          {formatCount(flow.edges.length + flow.omittedEdges)} edges. Narrow the filters to see more.
        </p>
      )}

      {flow.nodes.length === 0 ? (
        <div className="message-view graph-empty">
          <p className="eyebrow">Architecture graph</p>
          <h2>No nodes match these filters</h2>
          <p className="empty-copy">Adjust the search or language filters, or reset them.</p>
          <button className="button primary" type="button" onClick={() => setFilters(DEFAULT_GRAPH_FILTERS)}>
            Reset filters
          </button>
        </div>
      ) : (
        <div className="graph-canvas">
          <ReactFlow<AtlasNode, AtlasFlowEdge>
            nodes={nodes}
            edges={edges}
            nodeTypes={nodeTypes}
            onNodesChange={onNodesChange}
            onEdgesChange={onEdgesChange}
            onNodeClick={onNodeClick}
            onEdgeClick={onEdgeClick}
            fitView
            minZoom={0.1}
            maxZoom={2}
            nodesConnectable={false}
            proOptions={{ hideAttribution: false }}
          >
            <Background color="#1f2a37" gap={24} />
            <Controls showInteractive={false} />
          </ReactFlow>
        </div>
      )}

      <aside className="graph-details" aria-label="Selection details" aria-live="polite">
        <div className="panel-header">
          <h3>Details</h3>
          {selection && (
            <button className="button subtle" type="button" onClick={() => setSelection(null)}>
              Clear
            </button>
          )}
        </div>
        {!selection && <p className="no-results">Select a node or an edge to inspect it.</p>}
        {selection?.kind === 'node' && details && 'node' in details && (
          <div className="graph-detail-body">
            <p className="eyebrow">Node</p>
            <h4>{details.node.label}</h4>
            <dl className="detail-list">
              <dt>Identity</dt><dd>{details.node.id}</dd>
              <dt>Language</dt><dd>{details.node.language}</dd>
              <dt>Outgoing</dt><dd>{formatCount(details.outgoing.length)}</dd>
              <dt>Incoming</dt><dd>{formatCount(details.incoming.length)}</dd>
              <dt>Unresolved</dt><dd>{formatCount(details.unresolved.length)}</dd>
            </dl>
            {details.unresolved.length > 0 && (
              <ul className="detail-list-items">
                {details.unresolved.map((item) => (
                  <li key={`${item.specifier}|${item.line}`}>
                    {item.specifier} — {item.reason}
                  </li>
                ))}
              </ul>
            )}
            {details.symbols.length > 0 && (
              <ul className="detail-list-items">
                {details.symbols.map((symbol) => <li key={symbol}>{symbol}</li>)}
              </ul>
            )}
          </div>
        )}
        {selection?.kind === 'edge' && details && 'edge' in details && (
          <div className="graph-detail-body">
            <p className="eyebrow">Edge</p>
            <h4>{details.edge.specifier}</h4>
            <dl className="detail-list">
              <dt>From</dt><dd>{shortenPath(details.edge.from, 4)}</dd>
              <dt>To</dt><dd>{shortenPath(details.edge.to, 4)}</dd>
              <dt>Kind</dt><dd>{details.edge.kind}</dd>
              <dt>Type only</dt><dd>{details.edge.typeOnly ? 'yes' : 'no'}</dd>
              <dt>Location</dt><dd>{details.edge.line}:{details.edge.column}</dd>
            </dl>
          </div>
        )}
        {selection && !details && <p className="no-results">The selected item is no longer in the analysis.</p>}
      </aside>
    </section>
  );
}
