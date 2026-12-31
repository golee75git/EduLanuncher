/** 길잡이가 안내하는 곳. 배열 순서가 이동 순서다. 화면에 없는 곳은 건너뛴다. */
export interface GuideStep {
  id: string;
  /** 런처 안의 요소. 화면에서 처음 보이는 것을 가리킨다. ||로 나누면 앞의 것부터 찾는다. */
  selector: string;
  title: string;
  text: string;
  /** 있으면 말풍선에 '자세히 보기'가 나오고, 그 화면을 열어 이어서 설명한다. */
  detail?: GuideCourseId;
}

export type GuideCourseId = "shortcuts" | "work" | "computer" | "topics" | "handover" | "text";

const step = (id: string, selector: string, title: string, text: string): GuideStep => ({ id, selector, title, text });

/** 처음 설치한 뒤의 첫 인사. 가리키는 곳 없이 가운데에 선다. */
export const GUIDE_WELCOME: GuideStep = step(
  "welcome",
  "",
  "처음 방문을 환영합니다",
  "저는 AI콩입니다. AI런처 홈 화면을 2분쯤 둘러 드릴게요. 바로 쓰시려면 그만보기를 눌러 주세요.",
);

export const GUIDE_STEPS: GuideStep[] = [
  step("search", '.home-search, input[aria-label="검색"]', "검색창", "사이트 이름, 파일 이름, 메뉴 이름을 치면 바로 찾아 줍니다. Ctrl+K를 누르면 여기로 옵니다."),
  step("lock", ".hd-lock", "PC잠금", "자리를 비울 때 누르면 Win+L처럼 이 PC 화면이 잠깁니다."),
  step("settings", '.hd-set, button[aria-label="설정"]', "설정", "시작 방식과 화면 글꼴을 정하고, 내 문서 검색에 쓸 폴더를 고릅니다."),
  step("skin", ".hd-skin", "스킨", "화면 모양을 작은 그림으로 보고 고르면 바로 바뀝니다."),
  step("add", '.hd-add, button[aria-label="도구 추가"]', "추가", "사이트나 프로그램을 새로 담습니다. 바로가기를 창 위로 끌어다 놓아도 됩니다."),
  step("sites", '[data-jump="url"]', "사이트", "담아 둔 누리집을 모두 모아 보는 곳입니다."),
  step("apps", '[data-jump="app"]', "프로그램", "자주 쓰는 프로그램을 눌러서 바로 실행합니다."),
  step("folders", '[data-jump="folder"]', "폴더", "자주 여는 폴더를 한 번에 엽니다."),
  { ...step("shortcuts", '[data-jump="shortcuts"], [data-guide="shortcuts"]', "단축키", "화면 캡처 같은 윈도우 단축키를 찾아보고, 일부는 눌러서 실행합니다."), detail: "shortcuts" },
  { ...step("computer", '[data-jump="computer"], [data-guide="computer"]', "컴퓨터도구", "IP 주소 보기, 인터넷·프린터 점검처럼 PC를 살피는 기능이 있습니다."), detail: "computer" },
  step("jump-edit", 'button[aria-label="바로가기 고치기"]', "바로가기 고치기", "점 세 개를 누르면 윗줄 아이콘을 넣고 빼거나 순서를 바꿉니다."),
  step("notice", '[data-band="notice"]', "공지", "기관이나 부서의 공지를 등록하고 팩 파일로 나눕니다."),
  step("group-url", '[data-group="url"] .skin-ghead || [data-group="url"] .skin-gname', "사이트 묶음", "별을 켠 사이트가 여기에 나옵니다. ‘모두’로 전체를 보고 +로 더합니다."),
  step("favorites", ".fav-link", "인터넷 즐겨찾기", "Edge와 Chrome의 즐겨찾기를 불러와 고릅니다."),
  step("group-app", '[data-group="app"] .skin-ghead || [data-group="app"] .skin-gname', "프로그램 묶음", "별을 켠 프로그램이 여기에 나옵니다. 제목 줄을 끌면 순서를 바꿉니다."),
  step("group-file", '[data-group="file"] .skin-ghead || [data-group="file"] .skin-gname', "파일 묶음", "자주 여는 서식이나 대장 파일을 담아 두는 곳입니다."),
  step("group-folder", '[data-group="folder"] .skin-ghead || [data-group="folder"] .skin-gname', "폴더 묶음", "업무 폴더를 담아 두고 바로 엽니다."),
  { ...step("work", '[data-group="internal"] .skin-ghead || [data-group="internal"] .skin-gname', "업무도구", "PDF 도구, 엑셀 취합, 글자 넣기 같은 업무 기능이 들어 있습니다."), detail: "work" },
  { ...step("topics", '[data-guide="topics"]', "업무자료", "업무 흐름과 매뉴얼 자료를 찾아봅니다."), detail: "topics" },
  { ...step("handover", '[data-guide="handover"]', "업무 인수인계", "업무 폴더를 읽어 인계할 일을 카드로 정리합니다."), detail: "handover" },
  { ...step("text-tool", '[data-guide="text-tool"]', "텍스트도구", "찾아 바꾸기, 빈칸 정리, 중복 지우기, 단위 기호 넣기를 합니다."), detail: "text" },
  step("todo", '[data-zone="todo"]', "일정", "오늘, 내일, 모레 할 일을 적고 끝낸 것은 표시합니다."),
  step("recent", '[data-zone="recent"]', "최근 사용", "조금 전에 쓴 도구를 다시 여는 곳입니다."),
  step("sign", '[data-zone="sign"]', "결재", "설정에서 켜면 결재 건수를 보여 줍니다."),
  step("memo", '[data-zone="memo"]', "메모", "이 PC에만 저장되는 메모입니다. +로 쪽지를 더 만들 수 있습니다."),
];

/** '자세히 보기'로 들어간 화면의 설명. 런처는 가리키기만 하고 아무것도 실행하지 않는다. */
export const GUIDE_COURSES: Record<GuideCourseId, { name: string; steps: GuideStep[] }> = {
  shortcuts: {
    name: "단축키",
    steps: [
      step("keys-intro", '[data-section="shortcuts"] h1', "단축키 화면", "이름을 눌러 열 수 있는 것과 키로만 되는 것이 있습니다. 런처가 키를 대신 보내는 것은 Edge 즐겨찾기 모음뿐입니다."),
      step("keys-snip", '[data-guide="key-win-shift-s"]', "화면 캡처 · Win+Shift+S", "화면에서 필요한 부분만 끌어서 자릅니다. 자른 그림은 문서에 Ctrl+V로 붙입니다."),
      step("keys-clip", '[data-guide="key-win-v"]', "클립보드 기록 · Win+V", "앞서 복사한 것들을 골라 붙입니다. 처음 한 번은 나오는 창에서 켜야 합니다."),
      step("keys-desk", '[data-guide="key-win-d"]', "바탕 화면 · Win+D", "열린 창을 모두 접고 바탕 화면을 봅니다. 한 번 더 누르면 돌아옵니다."),
      step("keys-task", '[data-guide="key-ctrl-shift-esc"]', "작업 관리자 · Ctrl+Shift+Esc", "프로그램이 멈췄을 때 열어서 그 프로그램을 끝냅니다."),
    ],
  },
  work: {
    name: "업무도구",
    steps: [
      step("work-intro", '[data-section="work"] h1', "업무도구 화면", "도구를 누르면 열립니다. 별을 켜 두면 홈에도 나옵니다."),
      step("work-pdf", '[data-tool="tool-pdf-pages"]', "PDF 도구", "PDF를 합치거나 나누고 페이지를 정리합니다. 파일은 끌어다 놓아도 되고, 원본은 두고 새 파일로 저장합니다."),
      step("work-merge", '[data-tool="tool-excel-merge"]', "엑셀 취합", "같은 양식으로 받은 엑셀·csv 여러 개를 새 파일 하나로 모읍니다. 원본은 바꾸지 않습니다."),
      step("work-mask", '[data-tool="tool-privacy-mask"]', "사진 모자이크", "사진 속 얼굴이나 번호를 가려 새 파일로 저장합니다."),
      step("work-caption", '[data-tool="tool-photo-caption"]', "글자 넣기", "사진을 누른 자리에 글을 넣고 새 파일로 저장합니다."),
    ],
  },
  computer: {
    name: "컴퓨터도구",
    steps: [
      step("pc-intro", '[data-section="computer"] h1', "컴퓨터도구 화면", "Windows 설정 화면을 여는 곳입니다. 오른쪽의 추가를 누르면 런처에 올려 둘 수 있습니다."),
      step("pc-trouble", '[data-guide="pc-troubleshoot"]', "PC 문제 해결", "인터넷·프린터가 안 될 때 질문에 답하면서 확인할 것을 차례로 봅니다."),
      step("pc-net", '[data-guide="pc-pc-link"]', "인터넷 연결 점검", "인터넷이 안 될 때 어디에서 끊겼는지 확인합니다."),
      step("pc-print", '[data-guide="pc-pc-print"]', "프린터 출력 점검", "인쇄가 안 될 때 프린터와 대기 중인 문서를 확인합니다."),
      step("pc-ip", '[data-guide="pc-pc-address"]', "이 PC IP 주소", "전산 담당자가 IP를 물어보면 여기에서 바로 봅니다."),
      step("pc-pin", '[data-guide="pc-window-pin"]', "창 맨앞에 두기", "보면서 옮겨 적을 때, 고른 창이 다른 창 뒤로 가지 않게 합니다."),
    ],
  },
  topics: {
    name: "업무자료",
    steps: [
      step("topic-intro", '[data-section] h1', "업무자료 화면", "업무 처리 순서와 참고 자료를 찾는 곳입니다. 인터넷에 접속하지 않고 런처에 담긴 자료를 보여 줍니다."),
      step("topic-search", 'input[placeholder="궁금한 업무를 적어 보세요"]', "업무 검색", "궁금한 업무를 낱말로 적으면 관련 자료가 나옵니다. 아래 상자로 분류를 좁힙니다."),
      step("topic-tabs", '[data-guide="topic-tabs"]', "검색결과와 업무지도", "업무지도를 누르면 업무가 어떻게 이어지는지 그림으로 봅니다."),
    ],
  },
  handover: {
    name: "인수인계",
    steps: [
      step("hand-intro", '[data-section] h1', "업무 인수인계", "업무 폴더의 문서를 이 PC 안에서 읽어 업무별 시기와 기한을 정리합니다. 원본은 바꾸지 않습니다."),
      step("hand-folder", '[data-guide="hand-actions"]', "폴더 고르기와 저장", "업무 폴더 고르기로 시작합니다. 정리한 결과는 저장해 두었다가 불러옵니다."),
      step("hand-box", '[data-guide="hand-actions"]', "인계 박스", "인계 박스 만들기로 묶어 후임자에게 넘기면, 받은 사람이 런처에서 열어 봅니다."),
      step("hand-ai", '[data-guide="hand-ai"]', "로컬 AI 도움", "선택 기능입니다. 이 PC에서 도는 모델이 있을 때만 켜고, 문서는 밖으로 나가지 않습니다."),
    ],
  },
  text: {
    name: "텍스트도구",
    steps: [
      step("text-edit", '[data-guide="text-tool"]', "글 고치기", "삽입·삭제, 찾아바꾸기, 공백·줄바꿈 정리를 한 창에서 합니다. 글을 붙여 넣고 결과를 복사합니다."),
      step("text-list", '[data-guide="text-tool"]', "목록 다듬기", "중복 제거, 정렬, 순번 추가, 합치기·분리로 엑셀에 옮기기 전의 목록을 정리합니다."),
      step("text-number", '[data-guide="text-tool"]', "번호·금액·가리기", "전화번호·사업자번호에 기호를 넣고, 금액을 한글로 함께 적고, 이름 가운데를 가립니다."),
      step("text-unit", '[data-guide="text-tool"]', "특수문자(단위)", "제곱미터나 밀리리터 같은 단위 기호를 눌러서 가져갑니다."),
    ],
  },
};
