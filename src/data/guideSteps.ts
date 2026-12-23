/** 길잡이가 안내하는 곳. 배열 순서가 이동 순서다. 화면에 없는 곳은 건너뛴다. */
export interface GuideStep {
  id: string;
  /** 런처 안의 요소. 화면에서 처음 보이는 것을 가리킨다. ||로 나누면 앞의 것부터 찾는다. */
  selector: string;
  title: string;
  text: string;
}

const step = (id: string, selector: string, title: string, text: string): GuideStep => ({ id, selector, title, text });

export const GUIDE_STEPS: GuideStep[] = [
  step("search", '.home-search, input[aria-label="검색"]', "검색창", "사이트 이름, 파일 이름, 메뉴 이름을 치면 바로 찾아 줍니다. Ctrl+K를 누르면 여기로 옵니다."),
  step("lock", ".hd-lock", "PC잠금", "자리를 비울 때 누르면 Win+L처럼 이 PC 화면이 잠깁니다."),
  step("settings", '.hd-set, button[aria-label="설정"]', "설정", "시작 방식과 화면 글꼴을 정하고, 내 문서 검색에 쓸 폴더를 고릅니다."),
  step("skin", ".hd-skin", "스킨", "화면 모양을 작은 그림으로 보고 고르면 바로 바뀝니다."),
  step("add", '.hd-add, button[aria-label="도구 추가"]', "추가", "사이트나 프로그램을 새로 담습니다. 바로가기를 창 위로 끌어다 놓아도 됩니다."),
  step("sites", '[data-jump="url"]', "사이트", "담아 둔 누리집을 모두 모아 보는 곳입니다."),
  step("apps", '[data-jump="app"]', "프로그램", "자주 쓰는 프로그램을 눌러서 바로 실행합니다."),
  step("folders", '[data-jump="folder"]', "폴더", "자주 여는 폴더를 한 번에 엽니다."),
  step("shortcuts", '[data-jump="shortcuts"], [data-guide="shortcuts"]', "단축키", "화면 캡처 같은 윈도우 단축키를 찾아보고, 일부는 눌러서 실행합니다."),
  step("computer", '[data-jump="computer"], [data-guide="computer"]', "컴퓨터도구", "IP 주소 보기, 인터넷·프린터 점검처럼 PC를 살피는 기능이 있습니다."),
  step("jump-edit", 'button[aria-label="바로가기 고치기"]', "바로가기 고치기", "점 세 개를 누르면 윗줄 아이콘을 넣고 빼거나 순서를 바꿉니다."),
  step("notice", '[data-band="notice"]', "공지", "기관이나 부서의 공지를 등록하고 팩 파일로 나눕니다."),
  step("group-url", '[data-group="url"] .skin-ghead || [data-group="url"] .skin-gname', "사이트 묶음", "별을 켠 사이트가 여기에 나옵니다. ‘모두’로 전체를 보고 +로 더합니다."),
  step("favorites", ".fav-link", "인터넷 즐겨찾기", "Edge와 Chrome의 즐겨찾기를 불러와 고릅니다."),
  step("group-app", '[data-group="app"] .skin-ghead || [data-group="app"] .skin-gname', "프로그램 묶음", "별을 켠 프로그램이 여기에 나옵니다. 제목 줄을 끌면 순서를 바꿉니다."),
  step("group-file", '[data-group="file"] .skin-ghead || [data-group="file"] .skin-gname', "파일 묶음", "자주 여는 서식이나 대장 파일을 담아 두는 곳입니다."),
  step("group-folder", '[data-group="folder"] .skin-ghead || [data-group="folder"] .skin-gname', "폴더 묶음", "업무 폴더를 담아 두고 바로 엽니다."),
  step("work", '[data-group="internal"] .skin-ghead || [data-group="internal"] .skin-gname', "업무도구", "PDF 도구, 엑셀 취합, 글자 넣기 같은 업무 기능이 들어 있습니다."),
  step("topics", '[data-guide="topics"]', "업무자료", "업무 흐름과 매뉴얼 자료를 찾아봅니다."),
  step("handover", '[data-guide="handover"]', "업무 인수인계", "업무 폴더를 읽어 인계할 일을 카드로 정리합니다."),
  step("text-tool", '[data-guide="text-tool"]', "텍스트도구", "찾아 바꾸기, 빈칸 정리, 중복 지우기, 단위 기호 넣기를 합니다."),
  step("todo", '[data-zone="todo"]', "일정", "오늘, 내일, 모레 할 일을 적고 끝낸 것은 표시합니다."),
  step("recent", '[data-zone="recent"]', "최근 사용", "조금 전에 쓴 도구를 다시 여는 곳입니다."),
  step("sign", '[data-zone="sign"]', "결재", "설정에서 켜면 결재 건수를 보여 줍니다."),
  step("memo", '[data-zone="memo"]', "메모", "이 PC에만 저장되는 메모입니다. +로 쪽지를 더 만들 수 있습니다."),
];
