import { useMemo } from "react";
import { elbowPath, layoutWorkMap } from "../../../src/services/workMapLayout.ts";
import type { MindMapNode } from "../../../src/types/mindmap.ts";
import type { FlowNode, HandbookCategory, HandbookTopic } from "../services/menuContent";

const TONES = [
  { fill: "var(--guide-blue-bg)", stroke: "var(--guide-blue-ink)" },
  { fill: "var(--guide-green-bg)", stroke: "var(--guide-green-ink)" },
  { fill: "var(--guide-orange-bg)", stroke: "var(--guide-orange-ink)" },
  { fill: "var(--guide-purple-bg)", stroke: "var(--guide-purple-ink)" },
  { fill: "var(--guide-red-bg)", stroke: "var(--guide-red-ink)" },
  { fill: "var(--guide-teal-bg)", stroke: "var(--guide-teal-ink)" },
];

const WIDE_STEP = 148 + 36;

function mindFromFlow(node: FlowNode, prefix: string): MindMapNode {
  return {
    id: `${prefix}-${node.id}`,
    label: node.label,
    nodeType: "process",
    topicId: node.topicId,
    children: node.children.map((child) => mindFromFlow(child, prefix)),
    needsReview: false,
  };
}

function topicMind(topic: HandbookTopic): MindMapNode {
  if (topic.picture) {
    const mind = mindFromFlow(topic.picture, topic.id);
    if (!mind.topicId) mind.topicId = topic.id;
    return mind;
  }
  return {
    id: topic.id,
    label: topic.title,
    nodeType: "topic",
    topicId: topic.id,
    children: [],
    needsReview: false,
  };
}

export function categoryMind(category: HandbookCategory, topics: HandbookTopic[]): MindMapNode {
  if (category.picture) return mindFromFlow(category.picture, category.id);
  return {
    id: category.id,
    label: category.name,
    nodeType: "category",
    topicId: category.id,
    children: topics
      .filter((topic) => topic.id !== "TOPIC-EPKI-01")
      .map((topic) => topicMind(topic)),
    needsReview: false,
  };
}

export function indexMind(categories: HandbookCategory[]): MindMapNode {
  return {
    id: "newmenu-root",
    label: "편람 업무",
    nodeType: "category",
    children: categories.map((category) =>
      category.picture
        ? mindFromFlow(category.picture, category.id)
        : {
            id: category.id,
            label: category.name,
            nodeType: "category",
            topicId: category.id,
            children: [],
            needsReview: false,
          },
    ),
    needsReview: false,
  };
}

export function searchMind(topics: HandbookTopic[]): MindMapNode {
  return {
    id: "newmenu-search",
    label: "검색",
    nodeType: "category",
    children: topics.filter((topic) => topic.id !== "TOPIC-EPKI-01").map((topic) => topicMind(topic)),
    needsReview: false,
  };
}

export function handbookMind(topic: HandbookTopic, category: HandbookCategory | undefined): MindMapNode {
  if (topic.picture) return topicMind(topic);
  if (category?.picture) return mindFromFlow(category.picture, category.id);
  return topicMind(topic);
}

function fullLabels(node: MindMapNode, out: Map<string, string>) {
  out.set(node.id, node.label);
  for (const child of node.children) fullLabels(child, out);
}

export function ColoredWorkMap({
  root,
  query = "",
  hitIds = [],
  hrefFor,
}: {
  root: MindMapNode;
  query?: string;
  hitIds?: string[];
  hrefFor: (topicId: string) => string | null;
}) {
  const layout = useMemo(() => layoutWorkMap(root, "wide", hitIds, query), [root, hitIds, query]);
  const names = useMemo(() => {
    const out = new Map<string, string>();
    fullLabels(root, out);
    return out;
  }, [root]);
  const hits = useMemo(() => new Set(hitIds), [hitIds]);
  const byId = useMemo(() => new Map(layout.boxes.map((box) => [box.id, box])), [layout.boxes]);

  return (
    <section className="guide-box guide-slate space-y-2">
      <h2 className="text-sm font-semibold text-desk">업무 그림 · {root.label}</h2>
      <p className="text-xs text-quiet">왼쪽이 상위 업무이고 오른쪽이 하위 업무입니다. 연결된 상자를 누르면 그 업무로 이동합니다.</p>
      <div className="max-h-[28rem] overflow-auto">
        <svg
          role="img"
          aria-label={`${root.label} 업무 그림`}
          viewBox={`0 0 ${layout.width} ${layout.height}`}
          className="block h-auto w-full"
          style={{ fontFamily: '"Segoe UI Variable", "Segoe UI", "Malgun Gothic", sans-serif' }}
        >
          {layout.links.map((link) => {
            const from = byId.get(link.from);
            const to = byId.get(link.to);
            if (!from || !to) return null;
            return (
              <path key={`${link.from}-${link.to}`} d={elbowPath(from, to)} fill="none" stroke="var(--color-line)" strokeWidth={1.4} />
            );
          })}
          {layout.boxes.map((box) => {
            const tone = TONES[Math.max(0, Math.round(box.x / WIDE_STEP)) % TONES.length];
            const marked = Boolean(box.topicId && hits.has(box.topicId));
            const href = box.topicId ? hrefFor(box.topicId) : null;
            const shape = (
              <>
                <title>{names.get(box.id) ?? box.label}</title>
                <rect
                  x={box.x}
                  y={box.y}
                  width={box.w}
                  height={box.h}
                  rx={6}
                  fill={tone.fill}
                  stroke={tone.stroke}
                  strokeWidth={marked ? 3 : 1.5}
                />
                <text x={box.x + 8} y={box.y + box.h / 2 + 4} fill={tone.stroke} fontSize={12}>
                  {box.label}
                </text>
              </>
            );
            return href ? (
              <a key={box.id} href={href}>
                {shape}
              </a>
            ) : (
              <g key={box.id}>{shape}</g>
            );
          })}
        </svg>
      </div>
    </section>
  );
}
