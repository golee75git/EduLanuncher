import { leadMarkScore, searchForms } from "./keyLine";
import type { SchoolItem } from "../types/school";
import type { Topic } from "../types/topic";
import type { ToolItem } from "../types/tool";

export interface SearchHit<T> {
  item: T;
  score: number;
}

export interface SearchResults {
  query: string;
  schools: SearchHit<SchoolItem>[];
  tools: SearchHit<ToolItem>[];
  recents: SearchHit<ToolItem>[];
}

function normalize(value: string): string {
  return value.trim().toLowerCase().replace(/\s+/g, "");
}

export function scoreText(query: string, ...fields: Array<string | undefined>): number {
  const forms = searchForms(query);
  if (forms.length === 0) {
    return 0;
  }
  return Math.max(...forms.map((form) => scoreOne(form, fields)));
}

function scoreOne(query: string, fields: Array<string | undefined>): number {
  const q = normalize(query);
  if (!q) {
    return 0;
  }
  let best = 0;
  for (const field of fields) {
    if (!field) {
      continue;
    }
    const text = normalize(field);
    if (text === q) {
      best = Math.max(best, 100);
    } else if (text.startsWith(q)) {
      best = Math.max(best, 80);
    } else if (text.includes(q)) {
      best = Math.max(best, 60);
    }
    best = Math.max(best, leadMarkScore(q, text));
  }
  return best;
}

export function searchAll(
  query: string,
  tools: ToolItem[],
  schools: SchoolItem[],
): SearchResults {
  const q = query.trim();
  if (!q) {
    return { query: q, schools: [], tools: [], recents: [] };
  }

  const enabledTools = tools.filter((tool) => tool.enabled !== false);

  const schoolHits = schools
    .map((school) => ({
      item: school,
      score: scoreText(q, school.name, school.type, school.address, ...(school.keywords ?? [])),
    }))
    .filter((hit) => hit.score > 0)
    .sort((a, b) => b.score - a.score);

  const toolHits = enabledTools
    .map((tool) => ({
      item: tool,
      score: scoreText(
        q,
        tool.name,
        tool.description,
        tool.category,
        tool.target,
        ...(tool.keywords ?? []),
      ),
    }))
    .filter((hit) => hit.score > 0)
    .sort((a, b) => b.score - a.score);

  const recents = enabledTools
    .filter((tool) => tool.lastUsedAt)
    .map((tool) => ({
      item: tool,
      score: scoreText(q, tool.name, tool.description, tool.target, ...(tool.keywords ?? [])),
    }))
    .filter((hit) => hit.score > 0)
    .sort((a, b) => {
      const byTime =
        new Date(b.item.lastUsedAt ?? 0).getTime() - new Date(a.item.lastUsedAt ?? 0).getTime();
      return byTime !== 0 ? byTime : b.score - a.score;
    });

  return {
    query: q,
    schools: schoolHits,
    tools: toolHits,
    recents,
  };
}

export interface TopicSearchHit {
  item: Topic;
  score: number;
  reason: string;
}

const TOPIC_SCORE = {
  titleExact: 800,
  titlePartial: 700,
  category: 650,
  official: 600,
  workflow: 580,
  situation: 560,
  warning: 540,
  exception: 530,
  security: 520,
  general: 500,
  beginner: 400,
  naturalQuery: 450,
  related: 380,
  example: 300,
  resourceTitle: 200,
  resourceOrg: 150,
  beginnerSummary: 120,
  resourceBody: 100,
} as const;

const QUERY_SKIP = new Set(["하면", "어떻게", "되나", "부터", "해야", "무엇", "있나", "있는지"]);

function withStem(piece: string): string[] {
  const stem = piece.replace(/(을|를|은|는|이|가|의|와|과|도|만)$/u, "");
  if (stem && stem !== piece && stem.length >= 2) {
    return [piece, stem];
  }
  return [piece];
}

function queryPieces(query: string): string[] {
  const folded = normalize(query);
  const parts = query
    .trim()
    .toLowerCase()
    .split(/\s+/)
    .map((part) => normalize(part))
    .filter((part) => part.length >= 2 && !QUERY_SKIP.has(part))
    .flatMap(withStem)
    .filter((part) => part.length >= 2 && !QUERY_SKIP.has(part));
  const unique = new Set<string>([folded, ...parts]);
  return [...unique];
}

function containsFold(haystack: string, needle: string): boolean {
  if (!haystack || !needle) {
    return false;
  }
  return normalize(haystack).includes(normalize(needle));
}

function bestKeywordMatch(pieces: string[], keywords: string[]): string {
  let best = "";
  for (const keyword of keywords) {
    const folded = normalize(keyword);
    if (!folded) {
      continue;
    }
    if (pieces.some((piece) => piece.includes(folded) || folded.includes(piece))) {
      if (folded.length > normalize(best).length) {
        best = keyword;
      }
    }
  }
  return best;
}

function foldPhrase(value: string): string {
  return normalize(value).replace(/[?.!！？]/g, "");
}

function phraseHit(query: string, topic: Topic): { score: number; reason: string } | null {
  const folded = foldPhrase(query);
  if (folded.length < 4) {
    return null;
  }
  const fields: Array<{ label: string; values: string[] }> = [
    { label: "공식 키워드", values: topic.keywords.official },
    { label: "일반 키워드", values: topic.keywords.general },
    { label: "초보자 검색어", values: topic.keywords.beginner },
    { label: "예시 질문", values: topic.exampleQuestions },
    { label: "쉬운 질문", values: topic.detail?.naturalQueries ?? [] },
  ];
  let best: { score: number; reason: string } | null = null;
  for (const field of fields) {
    for (const value of field.values) {
      const text = foldPhrase(value);
      if (!text.includes(folded)) {
        continue;
      }
      const extra = text.length - folded.length;
      if (extra > 24) {
        continue;
      }
      const score = Math.min(790, 720 + Math.max(0, 24 - extra));
      if (!best || score > best.score) {
        best = { score, reason: `${field.label} "${value}" 일치` };
      }
    }
  }
  return best;
}

function topicTitleScore(query: string, title: string): number {
  const q = normalize(query);
  const text = normalize(title);
  if (!q || !text) {
    return 0;
  }
  if (text === q) {
    return TOPIC_SCORE.titleExact;
  }
  if (text.includes(q) || q.includes(text)) {
    return TOPIC_SCORE.titlePartial;
  }
  if (leadMarkScore(q, text) > 0) {
    return TOPIC_SCORE.titlePartial;
  }
  return 0;
}

export function searchTopics(query: string, topics: Topic[]): TopicSearchHit[] {
  const forms = searchForms(query);
  if (forms.length === 0) {
    return [];
  }
  if (forms.length === 1) {
    return searchTopicsOne(forms[0], topics);
  }
  const found = new Map<string, TopicSearchHit>();
  for (const form of forms) {
    for (const hit of searchTopicsOne(form, topics)) {
      const prev = found.get(hit.item.id);
      if (!prev || hit.score > prev.score) {
        found.set(hit.item.id, hit);
      }
    }
  }
  return [...found.values()].sort((a, b) => b.score - a.score || a.item.title.localeCompare(b.item.title, "ko"));
}

function searchTopicsOne(query: string, topics: Topic[]): TopicSearchHit[] {
  const q = query.trim();
  if (!q) {
    return [];
  }
  const pieces = queryPieces(q);
  const hits: TopicSearchHit[] = [];

  for (const topic of topics) {
    const titleScore = topicTitleScore(q, topic.title);
    if (titleScore === TOPIC_SCORE.titleExact) {
      hits.push({ item: topic, score: titleScore, reason: "일치 항목: 제목 정확 일치" });
      continue;
    }
    if (titleScore === TOPIC_SCORE.titlePartial) {
      hits.push({ item: topic, score: titleScore, reason: "일치 항목: 제목" });
      continue;
    }

    const phrase = phraseHit(q, topic);
    if (phrase) {
      hits.push({ item: topic, score: phrase.score, reason: phrase.reason });
      continue;
    }

    if (containsFold(topic.category, q) || containsFold(topic.subcategory, q)) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.category,
        reason: `일치 항목: 분류 \`${topic.subcategory || topic.category}\``,
      });
      continue;
    }

    const official = bestKeywordMatch(pieces, topic.keywords.official);
    if (official) {
      hits.push({ item: topic, score: TOPIC_SCORE.official, reason: `일치 항목: 공식용어 \`${official}\`` });
      continue;
    }

    const flowTitles = [
      ...topic.workflow.map((step) => step.title),
      ...(topic.detail?.flowchart ?? []).map((step) => step.title),
    ];
    const flowHit = flowTitles.find((title) =>
      pieces.some((piece) => containsFold(title, piece) || containsFold(piece, title)),
    );
    if (flowHit) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.workflow,
        reason: `일치 항목: 처리절차 \`${flowHit}\``,
      });
      continue;
    }

    const situation = bestKeywordMatch(pieces, topic.situations ?? []);
    if (situation) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.situation,
        reason: `일치 항목: 적용 상황 \`${situation}\``,
      });
      continue;
    }

    const warningHit = (topic.warnings ?? []).find((line) =>
      pieces.some((piece) => containsFold(line, piece) || containsFold(piece, line)),
    );
    if (warningHit) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.warning,
        reason: `일치 항목: 주의사항 \`${warningHit}\``,
      });
      continue;
    }

    const exceptionHit = (topic.exceptions ?? []).find((line) =>
      pieces.some((piece) => containsFold(line, piece) || containsFold(piece, line)),
    );
    if (exceptionHit) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.exception,
        reason: `일치 항목: 예외 \`${exceptionHit}\``,
      });
      continue;
    }

    const securityHit = (topic.securityNotes ?? []).find((line) =>
      pieces.some((piece) => containsFold(line, piece) || containsFold(piece, line)),
    );
    if (securityHit) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.security,
        reason: "일치 항목: 보안 안내",
      });
      continue;
    }

    const general = bestKeywordMatch(pieces, topic.keywords.general);
    if (general) {
      hits.push({ item: topic, score: TOPIC_SCORE.general, reason: `일치 항목: 일반 검색어 \`${general}\`` });
      continue;
    }

    const natural = bestKeywordMatch(pieces, topic.detail?.naturalQueries ?? []);
    if (natural) {
      hits.push({ item: topic, score: TOPIC_SCORE.naturalQuery, reason: `일치 항목: 쉬운 질문 \`${natural}\`` });
      continue;
    }

    const beginner = bestKeywordMatch(pieces, topic.keywords.beginner);
    if (beginner) {
      hits.push({ item: topic, score: TOPIC_SCORE.beginner, reason: `일치 항목: 초보자 질문 \`${beginner}\`` });
      continue;
    }

    const related = bestKeywordMatch(pieces, topic.keywords.related);
    if (related) {
      hits.push({ item: topic, score: TOPIC_SCORE.related, reason: `일치 항목: 관련 검색어 \`${related}\`` });
      continue;
    }

    const example = topic.exampleQuestions.find((question) =>
      pieces.some((piece) => containsFold(question, piece) || containsFold(piece, question)),
    );
    if (example) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.example,
        reason: `일치 항목: 초보자 질문 \`${example}\``,
      });
      continue;
    }

    const resourceTitle = topic.resources.find((resource) =>
      pieces.some((piece) => containsFold(resource.title, piece)),
    );
    if (resourceTitle) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.resourceTitle,
        reason: `일치 항목: 자료 제목 \`${resourceTitle.title}\``,
      });
      continue;
    }

    const resourceOrg = topic.resources.find((resource) =>
      pieces.some(
        (piece) => containsFold(resource.organization, piece) || containsFold(resource.document, piece),
      ),
    );
    if (resourceOrg) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.resourceOrg,
        reason: `일치 항목: 출처 \`${resourceOrg.document || resourceOrg.organization}\``,
      });
      continue;
    }

    const easyText = [topic.beginnerSummary, topic.detail?.easyExplanation, topic.detail?.purpose]
      .filter(Boolean)
      .join(" ");
    if (easyText && pieces.some((piece) => containsFold(easyText, piece))) {
      hits.push({ item: topic, score: TOPIC_SCORE.beginnerSummary, reason: "일치 항목: 쉬운 설명" });
      continue;
    }

    if (pieces.some((piece) => containsFold(topic.description, piece))) {
      hits.push({ item: topic, score: TOPIC_SCORE.resourceBody, reason: "일치 항목: 설명" });
      continue;
    }

    const resourceBody = topic.resources.find((resource) =>
      pieces.some((piece) => containsFold(resource.summary, piece) || containsFold(resource.pages, piece)),
    );
    if (resourceBody) {
      hits.push({
        item: topic,
        score: TOPIC_SCORE.resourceBody,
        reason: "일치 항목: 자료 본문",
      });
    }
  }

  return hits.sort((a, b) => b.score - a.score || a.item.title.localeCompare(b.item.title, "ko"));
}

export function highlightParts(text: string, query: string): Array<{ text: string; match: boolean }> {
  const forms = searchForms(query).sort((a, b) => b.length - a.length);
  if (forms.length === 0) {
    return [{ text, match: false }];
  }
  const lower = text.toLowerCase();
  for (const form of forms) {
    const needle = form.toLowerCase();
    const index = lower.indexOf(needle);
    if (index < 0) {
      continue;
    }
    return [
      { text: text.slice(0, index), match: false },
      { text: text.slice(index, index + form.length), match: true },
      { text: text.slice(index + form.length), match: false },
    ].filter((part) => part.text.length > 0);
  }
  return [{ text, match: false }];
}

export function highlightLoose(text: string, query: string): Array<{ text: string; match: boolean }> {
  const needles = searchForms(query)
    .map((form) => form.replace(/\s+/g, "").toLowerCase())
    .filter(Boolean);
  let hay = "";
  const places: number[] = [];
  for (let at = 0; at < text.length; at += 1) {
    if (!/\s/.test(text[at])) {
      hay += text[at].toLowerCase().charAt(0);
      places.push(at);
    }
  }
  const marked = new Array<boolean>(text.length).fill(false);
  for (const needle of needles) {
    for (let found = hay.indexOf(needle); found >= 0; found = hay.indexOf(needle, found + needle.length)) {
      marked.fill(true, places[found], places[found + needle.length - 1] + 1);
    }
  }
  const parts: Array<{ text: string; match: boolean }> = [];
  for (let at = 0; at < text.length; at += 1) {
    const last = parts[parts.length - 1];
    if (last && last.match === marked[at]) {
      last.text += text[at];
    } else {
      parts.push({ text: text[at], match: marked[at] });
    }
  }
  return parts;
}
