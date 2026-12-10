import { useEffect, useMemo, useState } from "react";
import { ReactFlow, Controls, type Edge, type Node } from "@xyflow/react";
import "@xyflow/react/dist/style.css";
import { HR_WORKFLOWS, hrWorkflowProblems, mermaidSource, type FlowFace, type FlowNode, type HrWorkflow } from "../data/hrWorkflows";

const FACE: Record<FlowFace, { fill: string; stroke: string; text: string }> = {
  start: { fill: "var(--flow-start-bg)", stroke: "var(--flow-start-ink)", text: "var(--flow-start-ink)" },
  receive: { fill: "var(--flow-receive-bg)", stroke: "var(--flow-receive-ink)", text: "var(--flow-receive-ink)" },
  review: { fill: "var(--flow-review-bg)", stroke: "var(--flow-review-ink)", text: "var(--flow-review-ink)" },
  decide: { fill: "var(--flow-decide-bg)", stroke: "var(--flow-decide-ink)", text: "var(--flow-decide-ink)" },
  approve: { fill: "var(--flow-approve-bg)", stroke: "var(--flow-approve-ink)", text: "var(--flow-approve-ink)" },
  notify: { fill: "var(--flow-notify-bg)", stroke: "var(--flow-notify-ink)", text: "var(--flow-notify-ink)" },
  revise: { fill: "var(--flow-revise-bg)", stroke: "var(--flow-revise-ink)", text: "var(--flow-revise-ink)" },
  end: { fill: "var(--flow-end-bg)", stroke: "var(--flow-end-ink)", text: "#ffffff" },
};

function FlowCanvas({ workflow, nodeId, onSelect }: { workflow: HrWorkflow; nodeId: string; onSelect: (id: string) => void }) {
  const nodes = useMemo<Node[]>(() => workflow.nodes.map((node, index) => {
    const face = FACE[node.face];
    return {
      id: node.id,
      position: { x: 24, y: index * 84 },
      data: { label: `${index + 1}. ${node.title}` },
      selected: node.id === nodeId,
      style: {
        background: face.fill,
        color: face.text,
        border: `${node.id === nodeId ? 3 : 2}px solid ${face.stroke}`,
        borderRadius: node.type === "start" || node.type === "end" ? 999 : 16,
        width: 260,
        fontSize: 13,
      },
    };
  }), [workflow, nodeId]);
  const edges = useMemo<Edge[]>(() => workflow.edges.map((edge) => ({
    id: edge.id,
    source: edge.source,
    target: edge.target,
    label: edge.label,
  })), [workflow]);
  return (
    <div className="no-print hr-flow-canvas" style={{ height: Math.max(280, workflow.nodes.length * 92) }}>
      <ReactFlow
        nodes={nodes}
        edges={edges}
        onInit={(instance) => { instance.fitView(); }}
        nodesDraggable={false}
        nodesConnectable={false}
        elementsSelectable
        onNodeClick={(_, node) => onSelect(node.id)}
        proOptions={{ hideAttribution: false }}
      >
        <Controls showInteractive={false} />
      </ReactFlow>
    </div>
  );
}

function MermaidPrint({ workflow }: { workflow: HrWorkflow }) {
  const source = mermaidSource(workflow);
  const [svg, setSvg] = useState("");
  useEffect(() => {
    let alive = true;
    const id = `hrprint${workflow.topicId.replace(/[^a-zA-Z0-9]/g, "")}`;
    import("mermaid").then(async (mod) => {
      const mermaid = mod.default;
      mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme: "neutral" });
      const result = await mermaid.render(id, source);
      if (alive) setSvg(result.svg);
    }).catch(() => {
      if (alive) setSvg("");
    });
    return () => { alive = false; };
  }, [source, workflow.topicId]);
  if (!svg) return null;
  return <div className="print-only" dangerouslySetInnerHTML={{ __html: svg }} />;
}

function Detail({ node, topicId }: { node: FlowNode; topicId: string }) {
  const details = node.details;
  const rows: Array<[string, string]> = [];
  if (details?.description) rows.push(["이 단계에서 하는 일", details.description]);
  if (details?.actor) rows.push(["처리 주체", details.actor]);
  if (details?.conditions?.length) rows.push(["처리에 적힌 조건", details.conditions.join(" ")]);
  if (details?.documents?.length) rows.push(["필요한 서류", details.documents.join(", ")]);
  if (details?.systemPath) rows.push(["적힌 위치", details.systemPath]);
  if (details?.cautions?.length) rows.push(["주의사항", details.cautions.join(" ")]);
  return (
    <section className="guide-box guide-slate space-y-3" aria-live="polite" aria-label="선택 단계 상세설명">
      <div>
        <p className="text-xs text-quiet">선택 단계 · 편람 {node.sourcePages.join(", ")}쪽</p>
        <h2 className="text-lg font-semibold text-desk">{node.title}</h2>
      </div>
      {rows.map(([label, value]) => (
        <div key={label}>
          <h3 className="text-sm font-medium text-desk">{label}</h3>
          <p className="text-sm leading-6 text-desk">{value}</p>
        </div>
      ))}
      <p className="text-xs text-quiet">2026 학교행정 업무편람에서 읽은 내용입니다. 표의 숫자는 다시 적지 않았습니다.</p>
      <a className="inline-flex min-h-11 items-center text-sm text-ink" href={`/menu/handbook/${encodeURIComponent(topicId)}`}>상세 매뉴얼</a>
    </section>
  );
}

export function HrFlowChart({ workflow }: { workflow: HrWorkflow }) {
  const problems = hrWorkflowProblems();
  const [nodeId, setNodeId] = useState(workflow.nodes[1]?.id ?? workflow.nodes[0]?.id ?? "");
  const current = workflow.nodes.find((node) => node.id === nodeId) ?? workflow.nodes[0];
  if (problems.length > 0) return <p className="text-sm text-desk">순서도 연결을 확인하지 못했습니다.</p>;
  if (!current) return null;
  return (
    <section className="hr-flow space-y-3 rounded-2xl border border-line bg-card p-4" aria-label={`${workflow.title} 순서도`}>
      <header>
        <h2 className="text-lg font-semibold" style={{ color: "var(--flow-end-bg)" }}>{workflow.title}</h2>
        <p className="text-sm text-desk">{workflow.summary}</p>
        <p className="text-xs text-quiet">편람 {workflow.pages}쪽 · 도형을 누르면 그 단계 설명이 열립니다.</p>
      </header>
      <div className="grid items-start gap-4 lg:grid-cols-[minmax(18rem,28rem)_minmax(0,1fr)]">
        <FlowCanvas workflow={workflow} nodeId={current.id} onSelect={setNodeId} />
        <Detail node={current} topicId={workflow.topicId} />
      </div>
      <MermaidPrint workflow={workflow} />
      <div className="print-only space-y-2">
        {workflow.nodes.map((node) => (
          <p key={node.id} className="text-sm text-desk">
            {node.title}. {node.details?.description ?? ""} 편람 {node.sourcePages.join(", ")}쪽.
          </p>
        ))}
      </div>
    </section>
  );
}

export function HrCategoryChart() {
  const [topicId, setTopicId] = useState(HR_WORKFLOWS[0].topicId);
  const workflow = HR_WORKFLOWS.find((item) => item.topicId === topicId) ?? HR_WORKFLOWS[0];
  return (
    <div className="space-y-3">
      <div className="flex flex-wrap gap-2" role="tablist" aria-label="인사 업무">
        {HR_WORKFLOWS.map((item) => {
          const selected = item.topicId === workflow.topicId;
          return (
            <button
              key={item.topicId}
              type="button"
              role="tab"
              aria-selected={selected}
              className="min-h-11 rounded-full border-2 px-3 text-sm font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
              style={{
                background: selected ? "var(--flow-start-bg)" : "var(--color-card)",
                borderColor: "var(--flow-start-ink)",
                color: "var(--flow-start-ink)",
              }}
              onClick={() => setTopicId(item.topicId)}
            >
              {item.title}
            </button>
          );
        })}
      </div>
      <HrFlowChart key={workflow.topicId} workflow={workflow} />
    </div>
  );
}
