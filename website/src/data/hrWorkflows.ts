/** 2026 학교행정 업무편람 PDF 34~49쪽에서 읽은 인사 순서. 공통 4단계는 넣지 않는다. */

export type FlowNodeType = "start" | "process" | "decision" | "revision" | "reference" | "end";
export type FlowFace = "start" | "receive" | "review" | "decide" | "approve" | "notify" | "revise" | "end";
export type FlowIcon = "flag" | "file" | "users" | "clipboard" | "eye" | "refresh" | "study" | "check";

export interface FlowDetails {
  description?: string;
  actor?: string;
  conditions?: string[];
  documents?: string[];
  systemPath?: string;
  cautions?: string[];
}

export interface FlowNode {
  id: string;
  type: FlowNodeType;
  title: string;
  face: FlowFace;
  icon: FlowIcon;
  details?: FlowDetails;
  sourcePages: string[];
}

export interface FlowEdge {
  id: string;
  source: string;
  target: string;
  label?: string;
  kind: "normal" | "yes" | "no" | "revision";
}

export interface HrWorkflow {
  topicId: string;
  title: string;
  summary: string;
  pages: string;
  nodes: FlowNode[];
  edges: FlowEdge[];
}

function chain(topicId: string, nodes: FlowNode[]): FlowEdge[] {
  const edges: FlowEdge[] = [];
  for (let index = 0; index < nodes.length - 1; index += 1) {
    edges.push({
      id: `${topicId}-e${index + 1}`,
      source: nodes[index].id,
      target: nodes[index + 1].id,
      kind: "normal",
    });
  }
  return edges;
}

const ratingNodes: FlowNode[] = [
  { id: "TOPIC-02-01-start", type: "start", title: "근무성적평정", face: "start", icon: "flag", sourcePages: ["34"], details: { description: "편람 2-1에 적힌 업무진행 순서의 시작입니다." } },
  {
    id: "TOPIC-02-01-plan",
    type: "process",
    title: "성과계획서 작성 및 성과 관리",
    face: "review",
    icon: "users",
    sourcePages: ["34"],
    details: {
      description: "상위 성과목표 확인, 성과면담, 성과계획 수립, 성과계획 확정 순서로 적혀 있습니다.",
      actor: "피평정자, 평정자",
      conditions: ["성과계획 확정은 2월말까지로 적혀 있습니다.", "예외 대상도 근무성적평정서는 작성한다고 적혀 있습니다."],
    },
  },
  {
    id: "TOPIC-02-01-form",
    type: "process",
    title: "근무성적평정서 작성 및 제출",
    face: "approve",
    icon: "clipboard",
    sourcePages: ["35", "36"],
    details: {
      description: "연 2회이며 6월 30일과 12월 31일 기준입니다. 작성 뒤 교육지원청에 제출하는 서류가 적혀 있습니다.",
      documents: ["근무성적평정서", "평정자별 근무성적 순위명부", "복무관리카드(해당자)", "근무성적평정예외자 및 1개월 이상 미근무자 명단", "자격증 등의 가점 대상자 명단"],
    },
  },
  {
    id: "TOPIC-02-01-open",
    type: "process",
    title: "평정결과 공개",
    face: "notify",
    icon: "eye",
    sourcePages: ["37"],
    details: {
      description: "6급 이하 일반직공무원 중 본인의 요청이 있는 사람에게 평정자가 공개합니다. 공개기간은 1월·7월 10일 전후로 적혀 있습니다.",
      actor: "평정자",
      cautions: ["결과에 이의가 있으면 이의신청서를 제출한다고 적혀 있습니다.", "이의신청 결과에 불복하면 근무성적평정소위원회에 조정을 신청할 수 있다고 적혀 있습니다."],
    },
  },
  { id: "TOPIC-02-01-end", type: "end", title: "편람 순서 끝", face: "end", icon: "check", sourcePages: ["37"], details: { description: "편람에 적힌 세 단계의 끝입니다." } },
];

const transferNodes: FlowNode[] = [
  { id: "TOPIC-02-02-start", type: "start", title: "전보", face: "start", icon: "flag", sourcePages: ["38"], details: { description: "편람 2-2에 적힌 업무진행 순서의 시작입니다." } },
  {
    id: "TOPIC-02-02-apply",
    type: "process",
    title: "전보내신서 제출",
    face: "receive",
    icon: "file",
    sourcePages: ["38", "39"],
    details: {
      description: "전보 희망자가 전보내신서를 제출합니다.",
      documents: ["보직관리 규정 별지 제1호서식"],
      conditions: ["제출 시기는 매년 4월 15일 및 10월 15일까지로 적혀 있습니다.", "제출취소는 매년 5월 31일 및 11월 30일까지 문서로 요청한다고 적혀 있습니다.", "정기전보는 매년 1월 1일과 7월 1일로 적혀 있습니다. 교육행정, 시설관리, 사무운영, 운전 외의 직렬은 매년 1월 1일입니다."],
      cautions: ["특례는 별지 제2호 또는 제3호서식과 증빙으로 같은 제출 시기에 낸다고 적혀 있습니다."],
    },
  },
  {
    id: "TOPIC-02-02-list",
    type: "process",
    title: "전보순위명부 확인",
    face: "notify",
    icon: "eye",
    sourcePages: ["40"],
    details: {
      description: "6급 이하 지방공무원 전보순위를 확인합니다. 공개 일자는 매년 2회 공개 안내 공문에 따른다고 적혀 있습니다.",
      systemPath: "지역간 전보: 강원특별자치도교육청 누리집, 행정정보, 통합업무자료실, 기타 업무자료, 총무과. 지역내 전보는 교육지원청별 공개 방법.",
    },
  },
  { id: "TOPIC-02-02-end", type: "end", title: "편람 순서 끝", face: "end", icon: "check", sourcePages: ["40"], details: { description: "편람에 적힌 두 단계의 끝입니다." } },
];

const leaveNodes: FlowNode[] = [
  { id: "TOPIC-02-03-start", type: "start", title: "휴직 및 복직", face: "start", icon: "flag", sourcePages: ["41"], details: { description: "편람 2-3에 적힌 업무진행 순서의 시작입니다. 휴직 신청과 복직은 서로 다른 세부업무로 적혀 있습니다." } },
  {
    id: "TOPIC-02-03-apply",
    type: "process",
    title: "휴직 신청",
    face: "receive",
    icon: "file",
    sourcePages: ["41", "42"],
    details: {
      description: "신분은 보유하나 직무에 종사하지 못한다고 적혀 있습니다. 종류와 기간 표는 편람에 있어 이 순서도에 숫자를 다시 적지 않습니다.",
      cautions: ["6개월 이상 휴직하면 휴직일부터 결원 보충이 가능하다고 적혀 있습니다. 육아휴직은 출산휴가와 연계하여 3개월 이상이면 가능하다고 적혀 있습니다."],
    },
  },
  {
    id: "TOPIC-02-03-watch",
    type: "process",
    title: "휴직자 복무관리",
    face: "review",
    icon: "users",
    sourcePages: ["43"],
    details: {
      description: "휴직자가 소속기관장에게 복무상황을 보고합니다.",
      actor: "휴직자, 소속기관장",
      documents: ["출입국사실증명서"],
      systemPath: "정부24, 서비스, 신청·조회·발급",
      cautions: ["2021. 7. 1.부터 복무상황 신고 시 출입국사실증명서를 첨부한다고 적혀 있습니다."],
    },
  },
  {
    id: "TOPIC-02-03-return",
    type: "process",
    title: "복직",
    face: "approve",
    icon: "refresh",
    sourcePages: ["43"],
    details: {
      description: "휴직사유가 소멸되면 30일 이내에 임용권자에게 신고한다고 적혀 있습니다. 복직원과 복직사유 증빙자료를 30일 이내 교육(지원)청에 제출합니다.",
      documents: ["복직원", "복직사유 증빙자료"],
      cautions: ["질병휴직자는 정상적인 근무가 가능하다는 진단서를 제출한다고 적혀 있습니다."],
    },
  },
  { id: "TOPIC-02-03-end", type: "end", title: "편람 순서 끝", face: "end", icon: "check", sourcePages: ["43"], details: { description: "편람에 적힌 세 단계의 끝입니다." } },
];

const trainNodes: FlowNode[] = [
  { id: "TOPIC-02-04-start", type: "start", title: "교육훈련", face: "start", icon: "flag", sourcePages: ["44"], details: { description: "편람 2-4에 적힌 업무진행 순서의 시작입니다." } },
  {
    id: "TOPIC-02-04-plan",
    type: "process",
    title: "자기개발계획 수립",
    face: "review",
    icon: "study",
    sourcePages: ["44"],
    details: {
      description: "능력개발이 필요한 분야를 확인해 계획을 수립한다고 적혀 있습니다.",
      actor: "과장급 이상 직위를 갖지 않은 일반직공무원",
      systemPath: "기본 메뉴, 상시학습, 자기개발계획 수립",
      conditions: ["매년 1월말까지로 적혀 있습니다."],
      cautions: ["직급별 시간 표는 편람 44쪽에 있습니다. 이 화면에는 표를 다시 적지 않았습니다."],
    },
  },
  {
    id: "TOPIC-02-04-do",
    type: "process",
    title: "교육훈련 실시",
    face: "approve",
    icon: "study",
    sourcePages: ["45"],
    details: { description: "자기개발계획을 참고하여 교육훈련을 이수합니다. 구분은 기본교육, 전문교육, 기타교육으로 적혀 있습니다." },
  },
  {
    id: "TOPIC-02-04-record",
    type: "process",
    title: "교육훈련 실적관리",
    face: "notify",
    icon: "clipboard",
    sourcePages: ["48"],
    details: {
      description: "의무교육 실적은 총무과 인사담당부서에서 일괄 입력하고, 기관 주관 교육과 개인학습은 개인이 입력한 뒤 부서장 결재를 받는다고 적혀 있습니다.",
      systemPath: "기본 메뉴, 상시학습, 상시학습 실적등록(개인)",
    },
  },
  { id: "TOPIC-02-04-end", type: "end", title: "편람 순서 끝", face: "end", icon: "check", sourcePages: ["48"], details: { description: "편람에 적힌 세 단계의 끝입니다." } },
];

export const HR_WORKFLOWS: HrWorkflow[] = [
  { topicId: "TOPIC-02-01", title: "근무성적평정", summary: "성과계획서 작성 및 성과 관리 → 근무성적평정서 작성 및 제출 → 평정결과 공개", pages: "34~37", nodes: ratingNodes, edges: chain("TOPIC-02-01", ratingNodes) },
  { topicId: "TOPIC-02-02", title: "전보", summary: "전보내신서 제출 → 전보순위명부 확인", pages: "38~40", nodes: transferNodes, edges: chain("TOPIC-02-02", transferNodes) },
  { topicId: "TOPIC-02-03", title: "휴직 및 복직", summary: "휴직 신청 → 휴직자 복무관리 → 복직", pages: "41~43", nodes: leaveNodes, edges: chain("TOPIC-02-03", leaveNodes) },
  { topicId: "TOPIC-02-04", title: "교육훈련", summary: "자기개발계획 수립 → 교육훈련 실시 → 교육훈련 실적관리", pages: "44~49", nodes: trainNodes, edges: chain("TOPIC-02-04", trainNodes) },
];

export function hrWorkflow(topicId: string): HrWorkflow | null {
  return HR_WORKFLOWS.find((item) => item.topicId === topicId) ?? null;
}

export function mermaidSource(workflow: HrWorkflow): string {
  const lines = ["flowchart TD"];
  for (const node of workflow.nodes) {
    const label = node.title.replace(/"/g, "'");
    if (node.type === "start" || node.type === "end") lines.push(`  ${node.id}(["${label}"])`);
    else if (node.type === "decision") lines.push(`  ${node.id}{"${label}"}`);
    else lines.push(`  ${node.id}["${label}"]`);
  }
  for (const edge of workflow.edges) lines.push(`  ${edge.source} --> ${edge.target}`);
  return lines.join("\n");
}

export function hrWorkflowProblems(): string[] {
  const problems: string[] = [];
  const topics = new Set<string>();
  for (const flow of HR_WORKFLOWS) {
    if (topics.has(flow.topicId)) problems.push(flow.topicId);
    topics.add(flow.topicId);
    const ids = new Set<string>();
    for (const node of flow.nodes) {
      if (ids.has(node.id)) problems.push(node.id);
      ids.add(node.id);
    }
    if (flow.nodes.filter((node) => node.type === "start").length !== 1) problems.push(`${flow.topicId}-start`);
    if (flow.nodes.filter((node) => node.type === "end").length !== 1) problems.push(`${flow.topicId}-end`);
    const seen = new Set<string>();
    for (const edge of flow.edges) {
      if (!ids.has(edge.source) || !ids.has(edge.target)) problems.push(edge.id);
      const key = `${edge.source}>${edge.target}`;
      if (seen.has(key)) problems.push(key);
      seen.add(key);
      if (edge.source === edge.target) problems.push(`${edge.id}-loop`);
    }
  }
  return problems;
}
