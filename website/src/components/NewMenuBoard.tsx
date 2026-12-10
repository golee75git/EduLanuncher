import { useState } from "react";
import { ColoredWorkMap, categoryMind, handbookMind, indexMind, searchMind } from "./ColoredWorkMap";
import { ManualPartList, linkedManual } from "./FieldGuide";
import { HrCategoryChart, HrFlowChart } from "./HrFlowChart";
import { hrWorkflow } from "../data/hrWorkflows";
import { HandbookWorkGuide, handbookOverview } from "./WorkGuide";
import { fieldCardState, fieldStateLabel, visibleParts } from "../services/manualField";
import type { MenuData } from "../services/menuContent";
import { shelfTarget } from "../services/manualShelf";
import { useManualShelf } from "../services/useManualShelf";

const BOX_TONES = [
  { fill: "var(--guide-blue-bg)", stroke: "var(--guide-blue-ink)" },
  { fill: "var(--guide-green-bg)", stroke: "var(--guide-green-ink)" },
  { fill: "var(--guide-orange-bg)", stroke: "var(--guide-orange-ink)" },
  { fill: "var(--guide-purple-bg)", stroke: "var(--guide-purple-ink)" },
  { fill: "var(--guide-red-bg)", stroke: "var(--guide-red-ink)" },
  { fill: "var(--guide-teal-bg)", stroke: "var(--guide-teal-ink)" },
];

function newTopicHref(id: string): string {
  return `/menu/newmenu/${encodeURIComponent(id)}`;
}

function mapHref(topicId: string): string | null {
  if (topicId === "TOPIC-EPKI-01") return "/menu/epki";
  if (topicId.startsWith("CAT-") || topicId.startsWith("TOPIC-")) return newTopicHref(topicId);
  return null;
}

function shelfHref(id: string): string {
  if (id.startsWith("TOPIC-") && id !== "TOPIC-EPKI-01") return newTopicHref(id);
  return shelfTarget(id) ?? "/menu";
}

function workTitle(data: MenuData, id: string): string {
  const handbook = data.handbook.topics.find((topic) => topic.id === id);
  if (handbook) return handbook.officialName || handbook.title;
  const manual = data.manual.find((topic) => topic.id === id);
  if (manual) return manual.legacyLabel || manual.title;
  const row = data.topics.find((topic) => topic.id === id);
  return row?.title ?? id;
}

export function NewMenuBoard({ data, itemId }: { data: MenuData; itemId: string }) {
  const [query, setQuery] = useState("");
  const shelf = useManualShelf();
  const needle = query.trim();
  const selected = data.handbook.topics.find((topic) => topic.id === itemId);
  const categoryId = itemId.startsWith("CAT-") ? itemId : selected?.categoryId ?? "";
  const category = data.handbook.categories.find((item) => item.id === categoryId);
  const listed = data.handbook.topics.filter((topic) => {
    if (needle) return `${topic.officialName}\n${topic.title}`.includes(needle);
    return categoryId !== "" && topic.categoryId === categoryId;
  });
  const categoryTopics = category
    ? data.handbook.topics.filter((topic) => topic.categoryId === category.id)
    : [];
  const mapRoot = needle
    ? listed.length > 0
      ? searchMind(listed)
      : null
    : selected?.id === "TOPIC-EPKI-01"
      ? null
      : selected
        ? handbookMind(selected, category)
        : category
          ? categoryMind(category, categoryTopics)
          : indexMind(data.handbook.categories);
  const mapHits = needle
    ? listed.map((topic) => topic.id)
    : selected
      ? [selected.id]
      : [];
  return (
    <div className="grid items-start gap-4 lg:grid-cols-[18rem_minmax(0,1fr)]">
      <aside className="no-print space-y-3 lg:sticky lg:top-4 lg:max-h-[calc(100vh-2rem)] lg:overflow-auto">
        <div>
          <p className="text-sm font-semibold text-desk">AI런처</p>
          <p className="text-xs text-quiet">학교행정 업무 지식베이스</p>
        </div>
        <input
          className="min-h-11 w-full rounded-lg border border-line bg-card px-3 text-sm text-desk focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
          value={query}
          placeholder="업무 검색"
          aria-label="업무 검색"
          onChange={(event) => setQuery(event.target.value)}
        />
        <nav aria-label="기존 메뉴" className="flex flex-wrap gap-2">
          <a className="inline-flex min-h-11 items-center text-sm text-ink" href="/menu/handbook">편람별 보기</a>
          <a className="inline-flex min-h-11 items-center text-sm text-ink" href="/menu/topic">주제별 보기</a>
        </nav>
        <section className="space-y-1" aria-label="즐겨찾기">
          <h2 className="text-xs font-medium text-quiet">즐겨찾기</h2>
          {shelf.favorites.length === 0 ? <p className="text-sm text-quiet">아직 없습니다.</p> : null}
          {shelf.favorites.slice(0, 8).map((id) => (
            <a key={id} className="block text-sm text-desk" href={shelfHref(id)}>{workTitle(data, id)}</a>
          ))}
        </section>
        <section className="space-y-1" aria-label="최근 본 업무">
          <h2 className="text-xs font-medium text-quiet">최근 본 업무</h2>
          {shelf.recent.length === 0 ? <p className="text-sm text-quiet">아직 없습니다.</p> : null}
          {shelf.recent.slice(0, 8).map((row) => (
            <a key={row.id} className="block text-sm text-desk" href={shelfHref(row.id)}>{workTitle(data, row.id)}</a>
          ))}
        </section>
        <nav aria-label="분야" className="space-y-1">
          {data.handbook.categories.map((item, index) => {
            const tone = BOX_TONES[index % BOX_TONES.length];
            const current = item.id === categoryId;
            return (
              <a
                key={item.id}
                aria-current={current ? "page" : undefined}
                className="block rounded-xl border-2 px-3 py-2 text-sm focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
                style={{
                  background: current ? tone.fill : "var(--color-card)",
                  borderColor: tone.stroke,
                  color: tone.stroke,
                  outline: current ? `2px solid ${tone.stroke}` : undefined,
                  outlineOffset: current ? "2px" : undefined,
                }}
                href={`/menu/newmenu/${encodeURIComponent(item.id)}`}
              >
                {item.name}
              </a>
            );
          })}
        </nav>
        <nav aria-label="이 분야 업무" className="space-y-1">
          {listed.map((topic) => {
            const current = topic.id === itemId;
            return (
              <a
                key={topic.id}
                aria-current={current ? "page" : undefined}
                className="block rounded-xl border px-3 py-2 text-sm text-desk focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
                style={current ? { background: "var(--guide-blue-bg)", borderColor: "var(--guide-blue-ink)", color: "var(--guide-blue-ink)" } : undefined}
                href={newTopicHref(topic.id)}
              >
                {topic.officialName || topic.title}
              </a>
            );
          })}
          {!needle && !categoryId ? <p className="text-sm text-quiet">분야를 고르면 업무가 나옵니다.</p> : null}
          {needle && listed.length === 0 ? <p className="text-sm text-quiet">해당하는 업무가 없습니다.</p> : null}
        </nav>
      </aside>
      <div className="min-w-0 space-y-3">
        {mapRoot ? <ColoredWorkMap root={mapRoot} query={needle} hitIds={mapHits} hrefFor={mapHref} /> : null}
        {selected?.id === "TOPIC-EPKI-01" ? (
          <section className="guide-box guide-slate space-y-2">
            <h1 className="text-2xl font-semibold text-desk">인증서</h1>
            <p className="text-sm text-desk">인증서 안내는 기존 화면에서 봅니다. 갱신 시기와 백업 방법은 이 화면에 새로 적지 않습니다.</p>
            <a className="inline-flex min-h-11 items-center text-sm text-ink" href="/menu/epki">인증서 화면</a>
          </section>
        ) : null}
        {selected && selected.id !== "TOPIC-EPKI-01" ? (
          <TopicMain data={data} topicId={selected.id} />
        ) : null}
        {!selected && category ? (
          <section className="space-y-3">
            <h1 className="text-2xl font-semibold text-desk">{category.name}</h1>
            {category.id === "CAT-02" ? <HrCategoryChart /> : null}
            <p className="text-sm text-quiet">분야에서 업무를 고르는 목록입니다. 업무 절차가 아닙니다.</p>
            <ul className="grid gap-2 sm:grid-cols-2">
              {data.handbook.topics.filter((topic) => topic.categoryId === category.id).map((topic, index) => {
                const tone = BOX_TONES[index % BOX_TONES.length];
                return (
                  <li key={topic.id}>
                    <a
                      className="block rounded-xl border-2 px-3 py-3 text-sm font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
                      style={{ background: tone.fill, borderColor: tone.stroke, color: tone.stroke }}
                      href={newTopicHref(topic.id)}
                    >
                      {topic.officialName || topic.title}
                    </a>
                  </li>
                );
              })}
            </ul>
          </section>
        ) : null}
        {!selected && !category ? (
          <section className="space-y-3">
            <h1 className="text-2xl font-semibold text-desk">편람 업무 보기</h1>
            <p className="text-sm text-quiet">기존 편람 분류를 색 상자로 다시 보여 줍니다. 첨부 원문의 반복 문구는 확정 절차로 넣지 않았습니다.</p>
            {itemId ? <p className="text-sm text-desk">이 주소의 업무는 자료에 없습니다.</p> : null}
            <ul className="grid gap-2 sm:grid-cols-2">
              {data.handbook.categories.map((item, index) => {
                const tone = BOX_TONES[index % BOX_TONES.length];
                return (
                  <li key={item.id}>
                    <a
                      className="block rounded-xl border-2 px-3 py-3 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
                      style={{ background: tone.fill, borderColor: tone.stroke, color: tone.stroke }}
                      href={`/menu/newmenu/${encodeURIComponent(item.id)}`}
                    >
                      <span className="block text-sm font-medium">{item.name}</span>
                      {item.pages ? <span className="text-xs">쪽수 {item.pages}</span> : null}
                    </a>
                  </li>
                );
              })}
            </ul>
          </section>
        ) : null}
      </div>
    </div>
  );
}

function TopicMain({ data, topicId }: { data: MenuData; topicId: string }) {
  const topic = data.handbook.topics.find((item) => item.id === topicId);
  if (!topic) return null;
  const state = fieldCardState(topic.id);
  const manual = state === "review" ? linkedManual(data.manual, topic.id) : null;
  const opened = manual ? visibleParts(manual.parts) : [];
  const category = data.handbook.categories.find((item) => item.id === topic.categoryId);
  const siblings = (category?.topicIds ?? []).flatMap((id) => {
    const item = data.handbook.topics.find((row) => row.id === id);
    return item && item.id !== "TOPIC-EPKI-01" ? [item] : [];
  });
  const flow = hrWorkflow(topic.id);
  return (
    <div className="space-y-3">
    {flow ? <HrFlowChart workflow={flow} /> : null}
    <HandbookWorkGuide
      topic={topic}
      categoryName={category?.name ?? ""}
      siblings={siblings}
      stateLabel={fieldStateLabel(state)}
      overview={handbookOverview(opened[0]?.body ?? "", fieldStateLabel(state))}
      starId={topic.id}
      hideAside
      showDesk
      topicHref={newTopicHref}
      body={manual ? <ManualPartList parts={manual.parts} /> : null}
    />
    </div>
  );
}
