# IP design log

Feature: Explorer folder tree

Purpose:
탐색기 왼쪽에 런처 항목을 두고 그 아래에 넣어 둔 폴더를 보여 준다

Design source:
내부 요구사항. 이 저장소의 폴더 목록과 설정 저장

Implementation:
이 사용자 계정의 레지스트리에 이 프로그램의 항목을 등록하고, 탐색기가 불러 목록 파일의 폴더만 보여 준다. 설정 기본은 사용이다. 끄면 등록만 지운다. 빠른 액세스 한 줄 고정은 넣지 않고, 이전에 고정한 폴더는 한 번 해제한다

External code:
없음. 운영체제가 제공하는 폴더 항목 인터페이스와 레지스트리 값 이름만 사용한다

Difference:
폴더 이름 뒤에 런처를 붙이지 않는다. 항목을 지워도 PC의 폴더와 파일은 지우지 않는다

PATENT_REVIEW:
탐색기 왼쪽 트리에 가상 폴더를 두는 구성. 검증된 특허 청구항 원문과 대조하지 않음. 특허 비침해를 보장하지 않음

---

Feature: Save places for launcher folders

Purpose:
런처에 넣어 둔 폴더를 이 PC의 빠른 액세스에 두어 Windows 저장 창에서 고르게 한다

Design source:
내부 요구사항. 이 저장소의 폴더 바로가기 목록

Implementation:
폴더가 목록에 있으면 셸의 고정 동작으로 빠른 액세스에 두고, 목록에서 빠지면 그 고정만 해제한다. 폴더와 파일은 지우지 않는다

External code:
없음. 셸이 제공하는 고정 동작만 호출한다

Difference:
한글의 자체 저장 창에는 나오지 않을 수 있다. 탐색기 빠른 액세스와 저장 창이 같은 목록을 쓴다

PATENT_REVIEW:
기존 셸 고정 동작의 호출. 검증된 특허 청구항 원문과 대조하지 않음. 특허 비침해를 보장하지 않음

---

Feature: Upgrade uninstall data notice

Purpose:
업그레이드로 연 제거 창에서 데이터 삭제 칸을 켰을 때 처음 상태로 설치되고, 그 칸 아래에 그 사실을 보여 준다

Design source:
내부 요구사항. 이 저장소의 제거 확인 창에 이미 있는 칸

Implementation:
그 칸이 켜져 있으면 업그레이드 중에도 이 런처의 목록·메모·설정 폴더만 지운다. 안내 두 줄은 그 창 안, 칸 바로 아래에 둔다

External code:
없음

Difference:
가져온 폴더와 파일은 지우지 않음

PATENT_REVIEW:
확인 칸과 안내 문장. 검증된 특허 청구항 원문과 대조하지 않음. 특허 비침해를 보장하지 않음

---

Feature: Home memo hide

Purpose:
홈의 메모 칸만 화면에서 빼고, 같은 자리에서 다시 보이게 한다

Design source:
내부 요구사항. 이 저장소의 홈 영역 감추기 설정과 같은 참·거짓 저장

Implementation:
설정에 홈 메모 표시 여부만 두고, 감추면 칸 대신 보이기 단추를 남긴다. 메모 글과 별도 창은 건드리지 않는다

External code:
없음

Difference:
다른 프로그램의 스티커 메모나 창 숨김을 가져오지 않음. 홈 칸의 표시만 바꿈

PATENT_REVIEW:
화면의 한 칸을 켜고 끄는 일반 표시 설정. 검증된 특허 청구항 원문과 대조하지 않음. 특허 비침해를 보장하지 않음

---

Feature: Entity Search (school sample)

Purpose:
업무 대상을 이름으로 찾아 관련 작업 진입점을 보여주기 위함

Design source:
내부 요구사항

Implementation:
독립 구현 (소문자 정규화, prefix/포함 점수)

External code:
없음

Potential similar products:
범용 검색 런처

Difference:
프로그램 목록이 아니라 학교 등 업무 대상 중심 검색

---

Feature: Tray work panel

Purpose:
평소 화면을 가리지 않고, 필요할 때만 작은 패널을 연다

Design source:
내부 요구사항

Implementation:
Tauri 2 공식 tray / window API로 독립 구현

External code:
없음 (공식 API 호출만)

Potential similar products:
트레이 상주 유틸리티 일반

Difference:
즐겨찾기 카드, 오늘 할 일, 학교 업무 진입을 한 패널에 둔 업무 허브 형태

---

Feature: Local launch

Purpose:
URL, 파일, 폴더, 등록된 프로그램을 이 PC에서 연다

Design source:
내부 요구사항

Implementation:
opener / process spawn, 경로 없으면 안내

External code:
없음

IP_REVIEW_REQUIRED:
파일 드롭 후 업무 자동 판단, 학교-시스템 자동 연결, 매크로/AI 추천은 아직 미구현. 추가 시 별도 검토.

---

Feature: Local memo pad

Purpose:
런처 패널 하단에 짧은 업무 메모를 적어 이 PC에만 보관

Design source:
내부 요구사항

Implementation:
단일 텍스트 입력 + plugin-store 로컬 저장. 독립 구현

External code:
없음

Potential similar products:
스티커 메모, 노트 앱, 일부 런처의 노트 플러그인

Difference:
노란색 스티커/핀/여러 장 메모/클라우드 동기화/리치텍스트가 아님. 패널 하단 고정 평문 한 칸만 제공

---

Feature: Desk panel visual theme

Purpose:
교육업무 패널을 차분한 지색·잉크 틸 톤으로 정리

Design source:
내부 요구사항

Implementation:
배경/테두리/카드 정렬만 조정. 레이아웃·기능 구조 유지. 독립 색과 여백

External code:
없음

Potential similar products:
Windows 시작 메뉴, 커맨드 팔레트 런처, Fluent 아크릴 UI

Difference:
아크릴/블러/시작 메뉴 타일/중앙 커맨드 팔레트를 쓰지 않음. 카드는 왼쪽 정렬의 낮은 업무 목록 형태

---

Feature: Organization notice pack

Purpose:
기관 담당자가 작성한 공지 JSON을 직원이 가져와 홈에 최근 안내를 표시

Design source:
내부 요구사항

Implementation:
로컬 JSON 가져오기. 클릭 시 원문 URL만 브라우저로 연다. 게시판 수집·로그인 없음. Pack 작성 화면에서 기관(담당자)/부서를 구분해 파일을 만듦. 직원이 가져오면 고른 항목만 이 PC 목록에 더함.

External code:
없음

Potential similar products:
그룹웨어 위젯, 피드 리더

Difference:
약속된 Pack 파일에서 고른 항목만 추가. 같은 id는 건너뜀. 스크래핑·실시간 동기화·게시판 UI 복제 없음. .edupack 클릭·드롭 후 선택. 시작 시 HKCU에 설치본 연결

---

Feature: Local IPv4 range helper

Purpose:
업무도구 Network에서 주소와 마스크로 네트워크 구간을 계산

Design source:
내부 요구사항

Implementation:
로컬 비트 연산. 이 PC 주소·공인 IP 조회. 사용자가 연 구간의 ICMP 응답 목록

External code:
없음. 공인 IP는 ipify / icanhazip / checkip.amazonaws.com 중 응답 텍스트만 사용

Potential similar products:
IP 계산기, 구간 생존 확인 유틸리티

Difference:
런처 내부 업무도구. /24보다 넓은 자동 검색·포트 스캔·구성도 자동 생성 없음

---

Feature: Local range reply check and public IP

Purpose:
학교 LAN에서 응답하는 IPv4와 NAT 바깥 공인 IP를 확인

Design source:
내부 요구사항

Implementation:
Windows ping/arp/ipconfig, DNS·NetBIOS 이름, HTTPS 공인 IP 조회. 사용자가 계산기에 연 구간만, 최대 256개

External code:
없음

Potential similar products:
Angry IP Scanner, Advanced IP Scanner

Difference:
해당 제품 UI/워크플로 복제 없음. 포트 스캔·벤더 배너·자동 매핑 없음. 계산 화면의 보조 확인만 제공. 종류는 이 PC·게이트웨이·이름 규칙 추정. 목록은 UTF-8 CSV로 저장. 검색 구간의 미연결 주소도 상태 열에 포함

---

Feature: Local CCTV list

Purpose:
업무도구 CCTV에서 이 PC 구간의 카메라로 보이는 주소를 확인

Design source:
내부 요구사항

Implementation:
/24 ICMP와 이름 단서, RTSP 554 연결 여부만. 로그인·영상 스트림 없음

External code:
없음

Potential similar products:
NVR/VMS 검색 도구

Difference:
전용 관제 UI·제조사 SDK·기본 암호 접속 없음. 추정 목록만 표시

---

Feature: Shortcut pack icons

Purpose:
담당자가 공통 사이트 바로가기의 아이콘을 Pack으로 나눠 같은 도구 ID에 적용

Design source:
내부 요구사항

Implementation:
LauncherPack JSON에 런처 내장 아이콘 id만 넣음. 가져오면 같은 id의 아이콘을 바꾸고, 없는 바로가기는 추가. 파비콘·사이트 그림 수집 없음

External code:
없음

Potential similar products:
브라우저 즐겨찾기 내보내기, 런처 스킨 팩

Difference:
공식 로고 복사·파비콘 스크래핑 없음. 런처가 가진 아이콘 이름만 전달

---

Feature: Drop current site URL

Purpose:
보고 있는 웹 주소를 패널에 놓아 URL 바로가기로 넣기

Design source:
내부 요구사항

Implementation:
Windows에서는 웹뷰 HTML5 드롭을 사용. http(s) 텍스트, text/html 링크 글자, .url/.website의 URL= 만 읽음. 페이지 요청·파비콘·로고 없음. 표시 이름은 브라우저가 넘긴 문서 제목을 쓰고, 없을 때만 호스트명. 호스트 이름으로 먼저 저장된 항목은 제목이 오면 갱신

External code:
없음

Potential similar products:
브라우저 즐겨찾기 드래그, 런처 URL 드롭

Difference:
타 런처 UI 복제 없음. 기존 Pack 드롭 패널에 주소만 추가. 확장 프로그램·사이트 수집 없음

---

Feature: Per-kind favorite groups

Purpose:
사이트·파일·업무도구 칸에서 해당 종류만 더 보거나 추가

Design source:
내부 요구사항

Implementation:
홈은 종류마다 즐겨찾기 3개만. 모두를 누르면 해당 종류 목록 화면. 카드에 Pack/이 PC 표시. 시작 메뉴·런처 서랍 UI 없음

External code:
없음

Potential similar products:
시작 메뉴 모든 앱, 런처 카테고리 탭

Difference:
패널 안 기존 칸에서 종류별 목록만 연다. 별도 앱 서랍·검색 UI 복제 없음

---

Feature: Pack vs local origin label

Purpose:
바로가기가 Pack으로 들어왔는지 이 PC에서 만들었는지 구분

Design source:
내부 요구사항

Implementation:
도구에 origin pack|local. Pack extras만 packName 부여. 끌어놓기·직접 추가는 local. 카드 아래 Pack 또는 이 PC

External code:
없음

Potential similar products:
스토어 앱 vs 로컬 설치 표시

Difference:
스토어·서명 UI 없음. 출처 글자만

---

Feature: Drop local file shortcut

Purpose:
탐색기의 파일·폴더·실행 파일을 패널에 놓아 경로 바로가기로 넣기

Design source:
내부 요구사항

Implementation:
내용은 복사하지 않고 경로만 저장. 주소/Pack은 웹 드롭, 탐색기 파일은 창 OLE 놓기. 폴더는 folder, .exe는 app, .lnk는 대상이 exe면 app·폴더면 folder·아니면 file. 어디에 넣을지 묻지 않음. 표시 이름은 놓은 항목 이름. 한 번에 10개

External code:
없음

Potential similar products:
바로가기 만들기, 런처 파일 드롭

Difference:
파일을 앱 폴더로 가져오지 않음. 시작 메뉴 고정 UI 없음

---

Feature: Memo full view

Purpose:
홈 아래 짧은 메모를 같은 내용으로 패널 한 화면에 크게 보기

Design source:
내부 요구사항

Implementation:
홈 메모 칸의 크게만 추가. 메모는 하나, 이 PC 저장 그대로. 별도 메모 앱·여러 장 없음

External code:
없음

Potential similar products:
스티커 메모, 노트 앱

Difference:
런처 패널 안 기존 메모만 확대. 새 창·여러 메모 목록 없음

---

Feature: Cool paper palette

Purpose:
패널 배경과 글자색을 서류에 가까운 차가운 톤으로 정리

Design source:
내부 요구사항

Implementation:
index.css 토큰만 교체. 시스템 글꼴 유지. 아크릴·마이카·어두운 검색창 없음

External code:
없음

Potential similar products:
밝은 런처, 사무용 패널

Difference:
타 런처 레이아웃·블러 효과 복제 없음. 색만 변경

---

Feature: Cloudflare Pages product site

Purpose:
제품 소개, 웹 화면 미리보기, 데스크톱 설치 안내를 정적 사이트로 두기 위함

Design source:
내부 요구사항. 호스팅은 Cloudflare Pages 문서의 Git 연결·정적 dist 배포

Implementation:
website/ 별도 Vite+React. 소개·미리보기·다운로드 세 경로. 미리보기는 정적 목업. 설치파일은 GitHub Releases 링크

External code:
없음. Pages 설정값만 문서화

Potential similar products:
제품 랜딩 + 다운로드 페이지 일반

Difference:
타사 런처 스토어·랜딩 레이아웃 복제 없음. 웹은 실행기가 아님을 명시

---

Feature: Local backup for another PC

Purpose:
이 PC의 바로가기·공지·메모·할 일·표시 설정을 파일로 옮겨 새 PC에서 이어쓰기 위함

Design source:
내부 요구사항

Implementation:
설정에서 JSON 내보내기/가져오기. 기존 파일 대화상자·read/write_json_file만 사용. 프로그램·파일 복사는 하지 않음. Pack과 구분하는 kind 필드

External code:
없음

Potential similar products:
브라우저 북마크보내기, 앱 설정보내기 일반

Difference:
클라우드 동기화·프로필 로밍 없음. URL과 설정만 옮기고 로컬 경로는 안내만 함

---

Feature: Local path tools as list rows

Purpose:
프로그램·파일·폴더·업무도구를 좁은 3칸 카드 대신 한 줄로 읽어 구분하기 위함

Design source:
내부 요구사항

Implementation:
홈 사이트만 3칸 유지. 모두 보기(사이트 포함)와 프로그램·파일·폴더는 한 줄 목록. 이름+파일명(경로 끝)+Pack/이 PC. 전체 경로는 title만. 시작 메뉴형 큰 아이콘 격자 없음

External code:
없음

Potential similar products:
파일 목록, 바로가기 목록

Difference:
시작 메뉴·탐색기 타일 복제 없음. 홈 3개 제한과 기존 카드 메뉴 유지

---

Feature: Folder drop path recovery

Purpose:
탐색기에서 폴더를 놓아도 바로가기에 안 들어가던 문제를 줄이기 위함

Design source:
내부 요구사항. HTML5는 폴더에 File.path가 없고, OLE 훅이 WebView 재생성 후 빠질 수 있음

Implementation:
file:// 여러 줄 경로 수집. 패널을 열 때와 시작 후 몇 차례 IDropTarget을 다시 붙임. 폴더 내용을 복사하지 않음

External code:
없음

Potential similar products:
파일 끌어놓기 일반

Difference:
폴더 내용을 런처로 복사하지 않고 경로 바로가기만 추가

---

Feature: Home notice board rows

Purpose:
기관 공지와 공통 알림을 홈 한 칸에서 제목·날짜와 기관/부서 표시로 정리

Design source:
내부 요구사항

Implementation:
테두리 칸 안에 기관/부서 표시, 제목, 날짜. 홈 3개. 모두 목록에서 넣기·수정·빼기. Pack은 고르기 추가. 게시판 수집·조회수·첨부 아이콘 없음

External code:
없음

Potential similar products:
학교 홈페이지 게시판, 인트라넷 공지 목록

Difference:
특정 교육청·나이스 게시판 HTML/CSS 복제 없음. Pack 또는 이 PC에서 넣은 제목·날짜만 표시

---

Feature: List row overflow menu stacking

Purpose:
목록 오른쪽 점세개 메뉴가 아래 줄에 가리지 않게 함

Design source:
내부 요구사항. 기존 ToolCard 메뉴 유지

Implementation:
메뉴가 열린 카드만 z-index를 올리고 호버 이동을 끈다.
스크롤 아래쪽이면 같은 메뉴를 위로 연다.
새 컴포넌트·외부 메뉴 라이브러리 없음

External code:
없음

Potential similar products:
목록 행 부가 메뉴 일반

Difference:
시작 메뉴·탐색기·타 런처 액션 패널 복제 없음.
기존 네 항목 한글 메뉴만 같은 카드 스타일로 표시

---

Feature: Local shell icons on drop

Purpose:
파일·폴더·프로그램·이 PC의 .url/.lnk를 끌어넣을 때 탐색기가 보여 주는 아이콘을 카드에도 씀

Design source:
내부 요구사항. Windows SHGetFileInfoW 공식 API

Implementation:
끌어넣은 로컬 경로의 현재 셸 아이콘만 PNG로 이 PC tools.json에 저장.
사이트 서버 요청·파비콘 URL·Google 아이콘 API 없음.
브라우저 탭만 놓으면 경로가 없어 지구본 유지.
Pack·백업 JSON에는 그림을 넣지 않음 (내장 아이콘 이름만)

External code:
없음 (Win32 공식 API 호출과 PNG 인코딩만)

Potential similar products:
탐색기 아이콘 표시, 바로가기 속성

Difference:
웹에서 로고를 수집하지 않음. 이 PC에 이미 있는 항목의 표시 아이콘만 씀. 타 런처 UI 복제 없음

---

Feature: This PC internet shortcut list

Purpose:
사이트 칸에서 이 PC에 있는 인터넷 바로가기를 보고 기본 브라우저로 연다

Design source:
내부 요구사항

Implementation:
Windows `Favorites`의 `.url`과, 이 PC `%LOCALAPPDATA%` 아래 Edge·Chrome `User Data` 프로필의 `Bookmarks` 파일만 읽음.
JSON에서 `url` 문자열이 http(s)인 항목과 `children` 배열만 재귀적으로 모음. 쿠키·로그인·방문 기록 파일은 열지 않음.
파일 크기 2MB, 프로필 8개, 항목 400개, 심볼릭 링크 제외. 파비콘 없음. 클릭 시 opener. 선택 시에만 런처에 넣기

External code:
없음

Potential similar products:
브라우저 즐겨찾기 창

Difference:
브라우저 UI 복제 없음. 공식 로고 복사 없음. 실시간 동기화·클라우드 계정 없음. 메뉴를 눌렀을 때만 로컬 파일 읽기

PATENT_REVIEW:
로컬 브라우저 북마크 파일과 인터넷 바로가기 파일을 읽어 폴더별로 나열하고 브라우저로 여는 구성

---

Feature: Range check elapsed bar

Purpose:
네트워크·CCTV 구간 확인이 끝날 때까지 처리 개수와 경과 시간을 보여 답답함을 줄임

Design source:
내부 요구사항

Implementation:
기존 ping/554 확인 루프에서 처리한 주소 수를 이벤트로 보냄. 화면은 막대와 예상·경과·남은 초를 표시. 시작 직후에도 구간 개수와 대기 시간으로 예상을 보여 줌. 검색 알고리즘 변경 없음

External code:
없음

Potential similar products:
구간 생존 확인 유틸리티의 상태 표시

Difference:
해당 제품 표·상태바 레이아웃 복제 없음. 기존 패널 카드 안에 막대와 숫자만 추가

PATENT_REVIEW:
호스트 구간 확인 중 완료 비율과 경과 시간을 표시하는 구성

---

Feature: Halt range check

Purpose:
네트워크·CCTV 구간 확인을 사용자가 중간에 멈춤

Design source:
내부 요구사항

Implementation:
검색 시작 시 중지 표시를 끄고, 중지 명령으로 켬. 작업 스레드가 다음 주소를 꺼내기 전에 표시를 읽음. 이미 나간 ping은 끝날 수 있음. 그 시점까지 찾은 목록을 돌려줌. 화면을 나가도 중지 명령을 보냄

External code:
없음

Potential similar products:
구간 확인 유틸리티의 정지

Difference:
해당 제품 UI 복제 없음. 기존 검색 버튼 아래에 중지만 추가

PATENT_REVIEW:
구간 확인 작업을 사용자 요청으로 중단하는 구성

---

Feature: Computer tools list

Purpose:
학교 전산에서 자주 여는 Windows 설정 화면(컴퓨터 이름 등)을 업무도구 옆에서 바로 열기 위함

Design source:
내부 요구사항. 홈 칸을 늘리지 않고 업무도구 옆에 목록을 둠

Implementation:
고정된 `C:\Windows\System32` 파일명만 허용. 이름 바꾸기 exe는 파일로 열어 셸이 권한 확인을 띄울 수 있게 함. 프로그램 실행이 740이면 같은 경로를 `open_path`로 다시 연다. 선택 시에만 런처 목록에 추가. 새 도구 유형 없음. 인자·스크립트·ms-settings URL 없음

External code:
없음

Potential similar products:
제어판, 설정 앱, 시스템 유틸리티 모음

Difference:
Windows 설정 앱·제어판 화면을 복제하지 않음. 시작 메뉴형 앱 격자 없음. 이 PC 파일만 열고 이름을 대신 바꾸지 않음

PATENT_REVIEW:
운영체제 설정 화면을 고정 경로로 열어 주는 구성

---

Feature: Home pin star

Purpose:
홈 칸에 둘지 말지를 메뉴 없이 바꾸기 위함

Design source:
내부 요구사항

Implementation:
기존 `favorite` 필드와 `toggleFavorite`만 사용. 카드에 별 단추. 오른쪽 클릭 메뉴는 기존과 같고 커서 근처에 염. 목록에서 제거하지 않음

External code:
없음

Potential similar products:
즐겨찾기 별 표시가 있는 목록

Difference:
시작 메뉴·독 레이아웃 복제 없음. 기존 카드에 별만 추가

---

Feature: Confirm shortcut removal

Purpose:
런처 목록에서 바로가기를 빼기 전에 홈 숨기기와 구분해 확인

Design source:
내부 요구사항

Implementation:
삭제 전에 이름과 짧은 안내를 보여 줌. 확인 시에만 `removeTool`. 프로그램·파일 본체는 건드리지 않음. 즐겨찾기 해제에는 확인 없음

External code:
없음

Potential similar products:
목록 항목 삭제 확인

Difference:
탐색기 휴지통·다른 런처 삭제 UI 복제 없음

PATENT_REVIEW:
목록 항목 삭제 전 확인 안내

---

Feature: Three panel skins

Purpose:
패널 분위기를 서류·밝은 화면·어두운 화면으로 고르고, 홈 구역을 읽기 쉽게 나눔

Design source:
내부 요구사항. 칸마다 색 고르기 없음

Implementation:
settings.json의 `panelSkin` 세 값만 허용. html data-skin으로 기존 색 토큰을 통째로 바꿈. 홈 구역 제목은 14px 세미볼드. 구역 배경은 스킨별 연한 토큰. 아크릴·블러·커맨드 팔레트 없음. 창 테두리는 OS

External code:
없음

Potential similar products:
OS 밝기/어두움 설정, 테마 상점이 있는 런처

Difference:
시작 메뉴·Fluent·다른 런처 스킨 UI 복제 없음. 이름과 팔레트는 이 패널용으로 정함. 색상표 편집기 없음

PATENT_REVIEW:
미리 정한 몇 가지 화면 색 묶음을 고르는 구성

---

Feature: Home list and all-view columns

Purpose:
사이트도 한 줄 목록으로 보고, 모두 화면은 1·2열을 고르며, 패널이 넓으면 2·3열로 보이게 하기 위함

Design source:
내부 요구사항. 패널 너비는 기존 settings.panelWidth

Implementation:
FavoriteGrid list 배치가 1·2·3열. 홈은 `homeListColumns`(560px 미만 2열, 이상 3열). 모두는 `allListColumns`(설정 1열 유지, 2열이면 너비에 따라 2·3열). `listColumns` 설정값은 1·2만. 원격 파비콘 없음

External code:
없음

Potential similar products:
목록 열 수가 있는 설정 화면

Difference:
시작 메뉴·독 복제 없음. 너비에 따른 열만 바꿈

PATENT_REVIEW:
목록을 너비에 맞춰 늘어놓는 일반 배치. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: This PC address view

Purpose:
이 PC IPv4와 공인(NAT 바깥) 주소만 바로 보기 위함

Design source:
내부 요구사항. 구간 검색 화면과 분리

Implementation:
컴퓨터도구 목록의 한 항목. 기존 `this_pc_ipv4`와 `lookup_public_ipv4`만 호출. 이름·마스크·게이트웨이·구간 검색은 이 화면에 없음. 새 네트워크 API·라이브러리 없음

External code:
없음

Potential similar products:
운영체제 네트워크 상태, 공인 IP 확인 사이트

Difference:
Windows 설정 화면을 복제하지 않음. 기존 Network 검색 도구를 바꾸지 않음. 값 두 가지만 표시

PATENT_REVIEW:
사설 IP와 공인 IP를 나란히 보여 주는 구성

---

Feature: Control Panel and system info shortcuts

Purpose:
학교 사무에서 자주 여는 제어판·시스템 정보 화면을 컴퓨터도구에서 바로 열기 위함

Design source:
내부 요구사항. 인자 없는 System32 파일만

Implementation:
기존 컴퓨터도구 목록에 `control.exe`, `msinfo32.exe`를 파일로 추가. 새 명령·인자·ms-settings 없음

External code:
없음

Potential similar products:
시작 메뉴의 제어판·시스템 정보

Difference:
시작 메뉴·설정 앱 UI 복제 없음. 고정 경로만 연다

---

Feature: Sound, Internet Options, Task Manager shortcuts

Purpose:
학교 사무에서 자주 여는 소리·인터넷 옵션·작업 관리자 화면을 컴퓨터도구에서 바로 열기 위함

Design source:
내부 요구사항. 인자 없는 System32 파일만

Implementation:
기존 컴퓨터도구 목록에 `mmsys.cpl`, `inetcpl.cpl`, `taskmgr.exe`를 파일로 추가. 새 명령·인자·ms-settings 없음. 홈 칸은 늘리지 않음

External code:
없음

Potential similar products:
시작 메뉴의 소리·인터넷 옵션·작업 관리자

Difference:
시작 메뉴·설정 앱 UI 복제 없음. 고정 경로만 연다. 시작프로그램 등록 기능은 넣지 않음

PATENT_REVIEW:
고정 System32 파일 실행은 일반 OS 호출. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Internet Explorer reset confirm

Purpose:
학교 PC에서 익스플로러 설정을 되돌리는 Windows 확인 화면을 바로 열기 위함

Design source:
내부 요구사항. 인자 일반화 없음

Implementation:
프론트는 인자 없이 `open_ie_reset`만 호출. Rust에서 `C:\Windows\System32\rundll32.exe`와 고정 인자 `inetcpl.cpl,ResetIEtoDefaults`만 실행. 사용자 문자열을 명령에 넣지 않음. 확인 전에는 설정을 바꾸지 않음

External code:
없음

Potential similar products:
인터넷 옵션의 원래대로 단추

Difference:
설정 앱·인터넷 옵션 화면을 복제하지 않음. 확인 창만 연다

PATENT_REVIEW:
운영체제 복원 확인 화면을 고정 호출로 여는 구성

---

Feature: QR Code mark and crate notice

Purpose:
주소 무늬 기능을 넣기 전에 상표·크레이트 라이선스를 고지

Design source:
내부 요구사항. 크레이트는 아직 빌드에 없음

Implementation:
THIRD_PARTY_NOTICES.md에 `qrcode` 0.14.1 (MIT OR Apache-2.0) 채택 예정 고지. 설정 프로그램 정보에 QR Code 상표 표기. Cargo.toml 미변경

External code:
없음 (크레이트 소스 미포함)

PATENT_REVIEW:
그림 위에 주소 무늬를 합성하는 구성은 아직 미구현. 이 고지가 특허 비침해를 의미하지 않음

---

Feature: 주소 무늬 screen (UI: QR코드 넣기)

Purpose:
이 PC 그림 오른쪽 아래에 http(s) 주소 QR코드를 넣고 PNG로 저장

Design source:
내부 요구사항. 모듈 행렬은 crates.io `qrcode` 0.14.1 (MIT OR Apache-2.0, default-features = false). 그림 읽기·합성·저장은 이 저장소 코드

Implementation:
`src-tauri/src/url_mark.rs`가 주소 검사 후 모듈 행렬만 반환. 프론트 캔버스가 오른쪽 아래 흰 칸에 그림. PNG만 저장. 원본 그림은 덮지 않음. 인터넷 생성기 없음

External code:
크레이트 소스를 복사하지 않음. Cargo.toml로 링크만 함. 합성·파일 읽기·base64는 이 저장소에서 작성

Difference:
외부 QR 웹 서비스·npm 패키지·다른 런처 화면을 쓰지 않음. 메뉴명은 QR코드 넣기

PATENT_REVIEW:
그림 위에 QR 모듈을 합성하고 PNG로 저장하는 구성. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Shortcut hover text

Purpose:
바로가기 위에 마우스를 올리면 주소 대신 설명을 보여 줌

Design source:
내부 요구사항. HTML title만 사용

Implementation:
`ToolCard` 실행 단추의 title을 설명, 없으면 이름으로. 주소·경로는 넣지 않음

External code:
없음

PATENT_REVIEW:
해당 없음

---

Feature: Education work topics

Purpose:
학교 사무 직원이 문서 이름이 아니라 궁금한 말로 업무주제를 찾고, 처리 흐름과 자료 유형을 주제 단위로 본다

Design source:
내부 요구사항. 원본 안내는 이 저장소 `HelpMake/EDU` JSON. 화면·검색 점수는 이 저장소에서 작성

Implementation:
번들 JSON을 `topicService`가 검사해 읽음. 검색은 제목·키워드·예시 질문·자료 제목 순. 홈 검색의 「관련 업무」 구역과 업무도구 「업무자료」에서 연다. http/https 주소만 바깥에서 연다. AI 호출 없음

External code:
없음. 다른 런처 화면을 베끼지 않음

Difference:
실행·최근·폴더·학교 뒤에 관련 업무 카드를 둔다. 자료 PDF 목록을 검색 첫 화면에 펼치지 않음
화면 이름은 「관련 업무」(옛 「업무 주제」)

PATENT_REVIEW:
키워드로 업무를 묶어 보여주는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Home jump, official links, work flow boxes

Purpose:
안쪽 화면에서 첫 화면으로 돌아가고, 확인된 공식 누리집만 바깥에서 열며, 처리 단계를 상자 순서로 보여 줌

Design source:
내부 요구사항. 법령 검색은 국가법령정보센터 주소. 학교알리미·나라장터·교육시설 통합정보망은 각 공식 누리집. 흐름은 기존 workflow 배열을 세로 상자로 표시

Implementation:
`HomeJumpButton`. 법령 유형만 법령정보센터 검색 URL. 나머지 자료는 JSON url 또는 제목으로 아는 공식 주소만. http/https만. 처리 흐름은 CSS 상자+아래 화살표. 마인드맵 라이브러리 없음

External code:
없음

Difference:
원문 PDF를 넣거나 게시판을 긁지 않음. 다른 마인드맵 제품 화면을 쓰지 않음

PATENT_REVIEW:
단계를 상자로 나열하는 구성, 공식 사이트 검색 연결. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Recent opened topics

Purpose:
홈의 최근 사용에 실행한 바로가기와 함께, 열어 본 업무주제만 시간 순으로 보여 줌

Design source:
내부 요구사항. 검색창에 친 말은 저장하지 않음

Implementation:
주제 상세를 열 때 `recent-topics.json`에 id와 시각만 저장. 홈에서 바로가기의 lastUsedAt과 섞어 설정 개수만큼 표시

External code:
없음

Difference:
검색어 기록·자동완성이 아님. 연 주제만 남김

PATENT_REVIEW:
최근 연 항목 목록. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Settings intro site link

Purpose:
설정 하단에서 이 프로그램 소개 웹 주소를 연다

Design source:
내부 요구사항. Cloudflare `website/` 소개 페이지

Implementation:
`APP_CONFIG.siteUrl`을 설정 하단에 그대로 보여 주고 `launchQuickUrl`로 연다

External code:
없음

PATENT_REVIEW:
해당 없음

---

Feature: Dated local todos and calendar site open

Purpose:
홈 할 일을 오늘·내일·모레에 나눠 적고, 구글·네이버 캘린더 누리집만 연다

Design source:
내부 요구사항. 날짜는 이 PC 달력. 캘린더는 공식 https 주소만

Implementation:
할 날에 YYYY-MM-DD만 저장. 화면 이름은 오늘(9.20)처럼 그날 시계로 붙임. 백업 JSON에도 상대 말(오늘)을 넣지 않음. 캘린더 단추는 오늘·내일·모레 줄 오른쪽에 두고, 누르면 고정 https만 고른다. `launchQuickUrl`로 연다. 계정 연동·일정 읽기 없음

External code:
없음. 구글·네이버 화면·로고를 쓰지 않음

Difference:
클라우드 할 일·캘린더 동기화가 아님. 이 PC 목록과 사이트 열기만 함

PATENT_REVIEW:
날짜를 붙여 할 일을 나누고 외부 캘린더 사이트를 여는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Single local notice list with source mark

Purpose:
홈 공지를 한 칸으로 두고, 기관(담당자)과 부서를 줄에 표시하며 이 PC에서 넣기·수정·빼기

Design source:
내부 요구사항. 기존 NoticeItem.kind(org/alert)를 화면 이름만 기관/부서로 씀

Implementation:
한 목록. Pack은 같은 id를 건너뛰고 고른 항목만 추가. origin pack/local. 클릭 시 적어 둔 http(s)만 염. 게시판 수집·권한 서버 없음

External code:
없음

Difference:
피드 동기화가 아님. 이 PC JSON 목록

PATENT_REVIEW:
로컬 목록에 출처 표시를 두고 파일에서 고른 줄을 더하는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: User folder name find

Purpose:
이 사용자 폴더에서 파일·폴더 **이름**만 찾아 연다. 홈 검색 맨 아래와 컴퓨터도구 전용 화면

Design source:
내부 요구사항. 기존 USERPROFILE·path_inside·깊이 제한 패턴

Implementation:
고정 루트(바탕화면·문서·다운로드, 선택 시 사진·음악·동영상). 이름 접기(소문자·공백 제거) 후 정확/접두/포함 점수. 내용 미열람. 심볼릭 링크 제외. 검색어에 경로 문자 거부. 홈은 5건, 전용 화면은 40건. 중지는 네트워크 검색과 다른 AtomicBool. 열기는 기존 launch_tool

External code:
없음. Everything·Windows 검색·시작 메뉴 UI/로고/인덱서를 쓰지 않음

Difference:
디스크 전체 검색·내용 색인이 아님. 이 사용자 알려진 폴더의 이름만 봄

PATENT_REVIEW:
사용자 폴더 안에서 이름으로 항목을 나열하는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Education topic search and work map list

Purpose:
업무주제를 검색하고, 마인드맵 계층을 목록으로 눌러 상세를 연다

Design source:
내부 요구사항. 기존 topics.json. 마인드맵은 계층 표만 로컬 JSON으로 옮김

Implementation:
업무자료 탭 검색결과·업무지도. 접이식 목록, 키보드 이동. 클릭 시 기존 Topic 상세. 원문 금액·기한을 Topic에 합치지 않음. NotebookLM URL 수집 없음. 그래프 라이브러리 없음

External code:
없음. NotebookLM 화면·로고를 쓰지 않음

Difference:
마인드맵 캔버스 제품이 아님. 로컬 주제 목록과 접이식 탐색

PATENT_REVIEW:
계층 목록에서 업무 주제로 이동하는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Local manual JSON work tree (EPKI first)

Purpose:
매뉴얼 JSON 하나에서 검색, 접이식 업무지도, 상세, 관련 업무를 만든다. 첫 자료는 교육행정전자서명(EPKI) 인증서

Design source:
내부 요구사항. 기존 Topic·WorkMapList·searchTopics

Implementation:
`src/data/manuals/*.json`을 Vite glob으로 읽고 Topic·MindMapNode로 바꿈. 패널 440px 접이식 목록. React Flow/Markmap/D3 없음. 인증서 파일 실행·원격 수집 없음. 비밀번호를 찾거나 복구하는 기능 없음

External code:
없음

Difference:
마인드맵 캔버스·외부 지식 서비스가 아님. 이 PC에 넣은 JSON 목록

PATENT_REVIEW:
계층 JSON에서 검색하고 같은 항목 상세를 여는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Local work-tree picture and extra window

Purpose:
검색된 업무의 가지를 그림으로 보고, 필요할 때 큰 창에서 본다

Design source:
내부 요구사항. 기존 MindMapNode JSON과 패널 스킨 색

Implementation:
자체 SVG 상자·꺾은 선. 미리보기는 홈 검색·업무자료 검색 상단. 크게 보기는 Tauri `work-map` 창. React Flow/D3/Markmap 없음. 노드 id는 영문·숫자·하이픈만 허용

External code:
없음. ChatGPT·NotebookLM 화면을 쓰지 않음

Difference:
외부 마인드맵 제품·생성기 연동이 아님. 로컬 JSON을 상자 그림으로 표시

PATENT_REVIEW:
계층을 그림으로 그리고 다른 창에서 항목을 여는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Extra window loads without panel store

Purpose:
크게 보기 창이 패널과 같은 저장소를 열다가 비어 보이지 않게 한다

Design source:
내부 요구사항. 기존 work-map 창과 정적 매뉴얼 JSON

Implementation:
work-map 창은 화면만 그리고 plugin-store 초기화를 건너뜀. SVG는 배치 크기만큼 그린다. 설치본은 패널과 같이 index.html을 연다. 이미 있는 창은 지우고 다시 연다. 개발 중에는 패널과 같은 개발 주소를 연다

External code:
없음

Difference:
외부 마인드맵 창·브라우저 복제가 아님

PATENT_REVIEW:
같은 프로그램을 두 창으로 나누는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Restore last search after topic detail

Purpose:
검색에서 연 업무를 닫으면 방금 보던 검색 화면이 다시 나오게 한다

Design source:
내부 요구사항. 기존 View 전환

Implementation:
home·topics 화면에 검색어를 잠깐 두고 상세의 뒤로와 Escape가 그 화면으로 돌아간다. 검색어는 파일에 쓰지 않음. 제어 문자 제거, 120자 제한

External code:
없음

Difference:
검색 기록 DB·클라우드 동기화가 아님

PATENT_REVIEW:
이전화면 검색어를 메모리에 두고 되돌리는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음



---

Feature: Async work map window command

Purpose:
크게 보기 창이 흰 화면으로 멈추는 문제를 고친다

Design source:
내부 결함 수정. Tauri 2 공개 문서의 "Windows에서 동기 커맨드로 창을 만들면 교착" 안내

Implementation:
`open_work_map_window` 커맨드를 `async fn`으로 바꿈. 창 생성 로직은 그대로

External code:
없음. 외부 코드 복사 없음

Difference:
새 기능이 아니라 기존 커맨드의 실행 방식만 바꿈

PATENT_REVIEW:
커맨드 실행 방식 변경. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Mouse-wheel zoom for work map

Purpose:
패널의 업무 그림과 크게 보기 창을 마우스 휠로 확대·축소한다

Design source:
내부 요구사항. 브라우저 표준 wheel 이벤트와 CSS 공개 사양

Implementation:
wheel 이벤트로 배율을 바꾸고 마우스 위치가 제자리에 있도록 스크롤을 보정. 패널은 100~400%, 큰 창은 45~300%. 외부 지도·마인드맵 라이브러리 없음

External code:
없음. 외부 코드 복사 없음

Difference:
외부 지도 뷰어·마인드맵 도구의 화면·코드를 가져오지 않음

PATENT_REVIEW:
휠 입력으로 배율을 바꾸는 일반 기법. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Work picture sits beside the launcher panel

Purpose:
크게 보기 그림 창을 런처와 같은 높이로 옆에 붙여 본다

Design source:
내부 요구사항. 기존 패널 위치 계산과 work-map 창

Implementation:
그림 창을 숨긴 채 런처 자리에 두고, 보인 뒤 가로를 패널의 1.4배로 늘리며 옆으로 옮긴다. 자리는 모니터 작업 영역 안으로 맞춘다. SVG는 창 안을 채운다. 다른 런처·시작 메뉴 화면을 쓰지 않음

External code:
없음

Difference:
외부 런처의 옆면 서랍·스냅 레이아웃 복제가 아님. 이미 있는 두 창의 좌표만 맞춤

PATENT_REVIEW:
창 둘을 같은 높이로 옆에 두는 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Work picture window scale by button and wheel

Purpose:
크게 보기 창에서 단추와 마우스 휠로 그림 크기를 바꾼다

Design source:
내부 요구사항. 기존 크게 보기 창

Implementation:
창 칸 픽셀 크기에 배율을 곱한 상자를 두고 SVG가 그 상자를 채운다. CSS zoom은 쓰지 않음. 휠은 그림 칸에서만 받는다

External code:
없음

Difference:
외부 지도 뷰어 확대 UI를 베끼지 않음

PATENT_REVIEW:
배율과 스크롤을 맞추는 일반 기법. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Work picture window pointer drag move

Purpose:
크게 보기 창에서 마우스 끌기로 그림 칸을 옮긴다

Design source:
내부 요구사항. 기존 크게 보기 창의 overflow 스크롤

Implementation:
그림 칸에서 왼쪽 단추를 누른 채 움직이면 scrollLeft·scrollTop을 바꾼다. 조금 움직인 뒤에만 옮기고, 그때는 상자 누르기를 열지 않는다. 외부 지도·캔버스 라이브러리 없음

External code:
없음

Difference:
외부 지도 뷰어 끌기 UI를 베끼지 않음

PATENT_REVIEW:
포인터로 스크롤 위치를 바꾸는 일반 기법. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Work picture window stable pane and box click

Purpose:
크게 보기 그림이 깜빡이지 않게 하고, 상자 누르기로 패널 상세를 연다

Design source:
내부 요구사항. 기존 크게 보기 창

Implementation:
칸 크기는 스크롤이 없는 바깥 틀에서만 잰다. 그림 상자는 그 칸에 배율을 곱한 정수 픽셀이다. 포인터 잡기는 조금 움직인 뒤에만 한다. 상자 클릭은 SVG onClick이 그대로 패널 열기로 간다

External code:
없음

Difference:
외부 지도 뷰어의 안정화·클릭 처리를 베끼지 않음

PATENT_REVIEW:
칸 크기와 스크롤을 나누는 일반 화면 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Topic detail previous-screen jump

Purpose:
업무 상세 오른쪽 아래에 이전화면을 두고 직전 화면으로 바로 간다

Design source:
내부 요구사항. 기존 처음 화면 단추와 상세 위쪽 뒤로

Implementation:
처음 화면과 같은 알약 단추에 글자만 이전화면. 누르면 이미 있는 backTo 화면으로 간다. 위쪽 화살표 뒤로는 그대로 둔다

External code:
없음

Difference:
외부 앱의 하단 이중 탐색 막대를 베끼지 않음

PATENT_REVIEW:
화면 전환 단추 배치. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Empty first-run shortcuts except common work tools

Purpose:
처음 설치에 사이트 샘플을 넣지 않고, 업무도구·컴퓨터도구는 공통으로 둔다

Design source:
내부 요구사항. 기존 시드와 설정 Pack 칸

Implementation:
목록이 비어 있을 때만 Network·CCTV·QR코드 넣기를 넣는다. 교육 Pack 3개와 나이스 등 샘플은 넣지 않는다. 설정의 교육 바로가기 추가 단추를 뺀다. 이미 있는 목록 파일은 지우지 않는다

External code:
없음

Difference:
외부 런처의 기본 바로가기 세트를 베끼지 않음

PATENT_REVIEW:
빈 칸에서 사용자가 넣고 Pack으로 나누는 일반 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Empty first-run todos

Purpose:
처음 설치에 할 일 샘플을 넣지 않는다

Design source:
내부 요구사항. 기존 할 일 칸

Implementation:
목록이 비어 있으면 빈 배열만 저장한다. 오늘·내일·모레 칸은 그대로 둔다. 이미 있는 할 일 파일은 지우지 않는다

External code:
없음

Difference:
외부 할 일 앱의 예시 목록을 베끼지 않음

PATENT_REVIEW:
빈 목록으로 시작하는 일반 구성. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Desk leftover mini window

Purpose:
패널을 닫아 둔 동안에도 오늘 남은 할 일 개수만 작은 창으로 본다

Design source:
내부 요구사항. 기존 할 일 칸과 work-map 별도 창 방식

Implementation:
설정이 켜져 있을 때만 220×140 창을 만든다. 오늘 날짜, 오늘·지난 미완료 건수, 런처 열기만 둔다. 작업 영역 왼쪽 아래에 둔다. 패널 숨김은 이 창을 건드리지 않는다. 제목 줄 X는 창만 숨긴다. 홈을 연 뒤에 창을 만들고, 할 일 숫자는 메인 창 이벤트로만 받는다. 미니 창은 저장 파일을 열지 않는다. Windows 위젯 보드·Rainmeter·아이콘 뒤 붙이기를 쓰지 않는다

External code:
없음 (Tauri 공식 창 API)

Potential similar products:
바탕화면 위젯, 할 일 스티커 메모

Difference:
별도 작은 창일 뿐이며 바탕화면 셸이나 위젯 보드에 넣지 않는다. 할 일 목록 전체가 아니라 남은 건수만 보여 준다

PATENT_REVIEW:
별도 창에 요약 숫자를 두는 일반 UI. 바탕화면 셸 삽입·항상 위·아이콘 뒤 배치와는 다르다. 청구항 대조 없음. 특허 비침해를 보장하지 않음

Removed:
0.1.59에서 미니 창과 설정 칸을 뺀다. 홈 빈 칸 안내로 대체한다.

---

Feature: Home favorite two-column preview

Purpose:
자주 쓰는 바로가기를 종류별로 조금 더 많이 한눈에 본다

Design source:
내부 요구사항. 기존 FavoriteGrid 2열과 홈 종류 칸

Implementation:
홈 자주 사용하는 도구만 2열 목록으로 두고 종류마다 6개까지 보여 준다. 칸 안 스크롤은 넣지 않는다. 나머지는 모두 화면

External code:
없음

Difference:
모두 화면의 열 설정과 별개로 홈 미리보기만 고정한다

PATENT_REVIEW:
목록을 잘라 보여 주는 일반 UI. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: Memo side window

Purpose:
홈 아래 짧은 메모를 런처 옆 창에서 더 크게 보고, 그 창만 옮겨 두기 위함

Design source:
내부 요구사항. 기존 업무 그림 옆 창과 홈 메모 칸

Implementation:
`memo-pad` 창을 패널 옆에서 연다. 처음 열 때만 옆으로 옮기며 조금 더 넓게 한다. 창 제목 줄로 옮기고, 모서리로 크기를 바꾼다. 바꾼 너비·높이는 이 PC `settings.json`의 `memoWidth`/`memoHeight`에 남긴다. 패널을 숨기면 창도 숨기고 크기를 저장한다. 다시 열면 창 위치·크기는 그대로 둔다. 제목 줄 X로 닫으면 크기를 저장하고, 다음 크게는 다시 옆에서 연다. 글은 패널이 저장하고, 창은 짧게 받아 보여 준다. 창은 메모 본문 저장 파일을 열지 않는다. 여러 장·노란 스티커·항상 위는 없다

External code:
없음 (Tauri 공식 창 API)

Potential similar products:
스티커 메모, 노트 앱

Difference:
런처와 같이 숨는 한 칸 메모일 뿐이며 바탕 스티커나 메모 앱이 아니다

PATENT_REVIEW:
별도 창·크기 조절·위치 유지는 일반 OS 창 동작. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Extra plain memo windows

Purpose:
홈 메모 한 칸 옆에, 같은 PC에만 두는 짧은 평문 창을 4개까지 두고 옮긴 자리를 화면 안에 남기기 위함

Design source:
내부 요구사항. 기존 홈 메모와 memo-pad 창

Implementation:
홈 메모 글자와 크게 보기는 memo-pad 창 하나다. `+`가 notes 항목을 만들고 `memo-n-` 창을 연다. 제목은 메모 2부터 메모 5까지. 처음 자리는 패널이 놓인 모니터의 작업 영역 안이다. 저장된 x, y가 있으면 그 값을 같은 작업 영역 안으로 맞춘 뒤 연다. 제목 줄로 옮기거나 모서리로 크기를 바꾸면 notes의 x, y, width, height에 남긴다. 패널을 숨기면 같이 숨긴다. X는 창만 닫고 글은 남긴다. 빼기는 그 항목을 지운다. 글 저장 파일은 메인 패널만 연다. 입력 중인 창에는 그 글을 다시 보내지 않는다. 노란 종이, 접힌 모서리, 핀, 항상 위, 여러 서식은 없다. 새 라이브러리 없음

External code:
없음 (Tauri 공식 창 API)

Potential similar products:
스티커 메모, 노트 앱

Difference:
런처와 같이 숨는 평문 창. 바탕에 붙여 두는 메모 제품의 색·모양·이름을 쓰지 않음. 자리는 모니터 작업 영역 밖으로 저장하지 않음

특허 검토:
보조 창의 자리 기억, 작업 영역 안으로 맞추기, 패널과 같이 숨기기, 조합 중인 글자를 덮지 않는 전달. 청구항 대조는 이 기록에 넣지 않음. 특허 비침해를 보장한다고 적지 않음

---

Feature: Resizable panel with remembered size

Purpose:
학교 사무 PC에서 패널 창 크기를 사용자에 맞게 바꾸고 다음 실행에도 같은 크기로 열기 위함

Design source:
내부 요구사항. Windows 창 테두리만 사용

Implementation:
`main` 창 `resizable: true`. 최소 400×550, 최대 720×900. 기본 440×650. `settings.json`에 `panelWidth`·`panelHeight` 저장. 시작·숨김·종료·리사이즈 후 저장. 전용 손잡이 UI·스냅·다른 런처 복제 없음

External code:
없음 (Tauri 공식 창 API)

Potential similar products:
일반 Windows 프로그램 창 크기 조절

Difference:
웹 반응형 그리드가 아니라 창 크기만 바꾸고, 안쪽은 기존 스크롤 레이아웃을 그대로 씀

PATENT_REVIEW:
OS 창 크기 조절은 일반 UI. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Open folders with explorer.exe

Purpose:
런처에서 폴더를 처음 열 때 Windows 탐색기 제목 줄이 검게 보이는 경우를 줄이기 위함

Design source:
내부 요구사항. Windows 탐색기를 직접 호출

Implementation:
`type`이 `folder`일 때만 `C:\Windows\explorer.exe`에 폴더 경로를 인자로 넘긴다. 디렉터리가 아니면 열지 않는다. 파일·프로그램·사이트는 기존 `open_path`·실행 방식을 유지한다. 셸 문자열 조합 없음

External code:
없음

Potential similar products:
바탕화면에서 폴더 열기, 시작 메뉴

Difference:
탐색기 테마를 바꾸지 않고, 폴더만 고정된 explorer.exe로 연다

PATENT_REVIEW:
고정 실행 파일로 폴더를 여는 일반 OS 호출. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Work shortcut guide

Purpose:
직장·교육기관에서 자주 쓰는 Windows·문서 단축키를 한곳에서 보고, 열 수 있는 화면은 바로 열기 위함

Design source:
내부 요구사항. 키 입력 시뮬레이션 없음

Implementation:
업무도구에 「단축키」 화면. 고정 20개. 실행은 `explorer`·`taskmgr`·`snip`·`settings`·`lock` id만. 탐색기·작업 관리자·캡처·설정은 고정 경로 또는 고정 URI. 잠금은 `LockWorkStation`. 키를 대신 누르지 않음

External code:
없음 (Windows API·고정 실행 파일)

Potential similar products:
단축키 치트시트 앱, 매크로 런처

Difference:
안내 목록이며 키 전송·매크로·다른 앱 복제가 아니다

PATENT_REVIEW:
고정 id로 OS 화면을 여는 일반 UI. 키 후킹·매크로와 다르다. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Notice and site share pack

Purpose:
기관이 공지와 사이트 바로가기만 한 파일로 직원 PC에 나눠 주기 위함

Design source:
내부 요구사항. 기존 공지 Pack·사이트 Pack·백업과 구분

Implementation:
`kind: "edulauncher-share"`. notices와 url 타입 tools만. 할 일·메모·설정 없음. 저장 시 공지·사이트를 고른 뒤 파일로 씀. 가져올 때 공지는 고르기, 사이트는 넣기와 함께 병합. 백업(`edulauncher-backup`) 다음·일반 notices 앞에서 판별. 설정에서 고르기 화면·가져오기

External code:
없음

Potential similar products:
인트라넷 배포 패키지, 런처 프리셋

Difference:
게시판 수집 없음. 이 PC 목록만 파일로 나눔. 전체 백업이 아님

PATENT_REVIEW:
로컬 JSON 병합·선택 UI. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Home search result order and related-work label

Purpose:
홈에서 검색할 때 바로 실행할 항목을 먼저 두고, 업무 안내는 「관련 업무」로 부르게 함

Design source:
내부 요구사항. 기존 HomePage 검색 구역만 순서·문구 변경

Implementation:
화면과 `flattenResults`를 관련 도구 → 최근 사용 → 이 PC 폴더 → 학교 → 관련 업무 순으로 맞춤. 「업무 주제」표시를 「관련 업무」로 바꿈. Topic id·JSON 구조는 그대로

External code:
없음

Potential similar products:
일반 런처 검색 목록

Difference:
교육행정 관련 업무 JSON을 마지막 구역에 두고, 실행·최근·폴더를 앞에 둔 자체 순서

PATENT_REVIEW:
목록 구역 순서·표시 이름만. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Default show window on launch and run after NSIS install

Purpose:
처음 설치 후 패널이 바로 보이게 하고, 설치가 끝나면 프로그램을 실행함

Design source:
내부 요구사항. 기존 settings 기본값·Tauri NSIS installerHooks

Implementation:
`showWindowOnLaunch` 기본 true. `autoStart` 기본 true는 유지. NSIS `windows/hooks.nsh`의 POSTINSTALL에서 설치 폴더 exe 실행. 이미 저장된 settings.json은 덮지 않음

External code:
없음. Tauri 공식 installerHooks 자리만 사용

Difference:
교육업무 런처 자체 설정 기본값과 설치 훅. 타 런처 UI 복제 없음

PATENT_REVIEW:
시작 옵션·설치 후 실행은 일반 데스크톱 관행. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Staff-only Network and CCTV list via Pack

Purpose:
일반 설치 화면에는 망 검색 도구를 두지 않고, 담당자가 Pack을 적용한 PC 목록에만 보이게 함

Design source:
내부 요구사항. 기존 바로가기 Pack(`type: internal`)과 seedIfEmpty

Implementation:
첫 설치 `COMMON_WORK_TOOLS`는 QR코드 넣기만. Network·CCTV 정의와 화면은 앱에 그대로 두고, Pack으로 id가 들어오면 목록에 붙음. 이미 있는 tools.json은 지우지 않음. 학교 검색 상세의 네트워크·CCTV 단추는 뺌. 설정 켜기/끄기는 두지 않음. 배포용 Pack 파일은 설치본·git에 넣지 않음

External code:
없음

Difference:
역할 로그인 없이, 이 PC 목록에 Pack으로만 항목을 더함. 계정 잠금이 아님

PATENT_REVIEW:
목록 항목을 Pack으로 넣는 일반 구성. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Topic review button only in development

Purpose:
일반 설치 설정에는 업무자료 검토 입구를 두지 않고, 소스 개발 실행에서만 열어 봄

Design source:
내부 요구사항. Vite `import.meta.env.DEV`

Implementation:
설정 업무자료 칸의 「검토가 필요한 업무자료」를 개발 실행에서만 그림. TopicReviewPage는 그대로. 설치본에는 단추 없음

External code:
없음

Difference:
역할 로그인 없이 실행 방식(dev/설치)으로 입구만 나눔

PATENT_REVIEW:
개발 전용 설정 단추. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Personal-PC-only install notice on the site

Purpose:
설치 안내에서 개인 사용 PC에만 두라고 분명히 알리기 위함

Design source:
내부 요구사항. 기존 website 소개·다운로드 문구

Implementation:
소개·설치 안내 상단에 굵은 「개인 사용 PC에만 설치하세요」와 공용 PC·실습실·다른 계정 안내. 아랫줄에 파일·폴더를 삭제하지 않는다고 적음. 설정 사용 방법에도 같은 뜻. 새 패키지 없음

External code:
없음

Difference:
계정 잠금이 아니라 설치 안내 문구

PATENT_REVIEW:
안내 문구만. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Main panel on the Windows taskbar

Purpose:
런처가 실행 중일 때 하단 작업 표시줄에서도 패널을 찾을 수 있게 함

Design source:
내부 요구사항. 기존 Tauri 창 `skipTaskbar`

Implementation:
메인 창만 `skipTaskbar: false`. 업무 그림·메모 창은 `skip_taskbar(true)` 유지. 트레이·닫으면 숨김은 그대로

External code:
없음

Difference:
표시줄 아이콘은 메인 패널만. 타 런처 UI 복제 없음

PATENT_REVIEW:
창을 작업 표시줄에 보이게 하는 일반 Windows 동작. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Keep main panel on the taskbar after close

Purpose:
창을 닫아도 작업 표시줄 아이콘을 남기고, 아이콘을 누르면 패널을 다시 연다. 컴퓨터가 켜져 있는 동안 아이콘이 보이게 함

Design source:
내부 요구사항. 기존 Tauri `hide` / `minimize` / `reveal_panel`

Implementation:
메인 창을 숨기지 않고 최소화. 시작 직후 `show` 뒤 `minimize`로 아이콘을 둠. 트레이 토글은 최소화된 창을 다시 연다. 업무 그림·메모는 계속 숨김. 작업 표시줄 고정(핀) 없음

External code:
없음

Difference:
표시줄 아이콘은 실행 중인 메인 패널만. 타 런처 UI 복제 없음

PATENT_REVIEW:
창 최소화와 작업 표시줄 복원은 일반 Windows 동작. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Pick sites when importing a share pack

Purpose:
공지·사이트 Pack을 가져올 때 사이트도 목록에 보이게 하고 고른 항목만 넣음

Design source:
내부 요구사항. 기존 `NoticePackPick` 공지 고르기와 `SharePackSavePage` 사이트 목록

Implementation:
가져오기 화면에 사이트 체크 목록. 이미 있는 id는 건너뜀. 사이트만 있는 Pack도 같은 고르기 화면. 넣기는 고른 사이트만 `applyLauncherPack`

External code:
없음

Difference:
저장·가져오기 모두 이 PC에서 항목을 고름. 타 런처 UI 복제 없음

PATENT_REVIEW:
목록에서 항목을 고르는 일반 가져오기 화면. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Keep Cloudflare deploy on website/ only

Purpose:
데스크톱 앱 Vite와 소개 사이트 배포를 섞지 않음

Design source:
내부 요구사항. 기존 `website/wrangler.jsonc`, `npm run site:build`

Implementation:
루트 `package.json`·`vite.config.ts`에서 wrangler·`@cloudflare/vite-plugin`을 뺌. 루트 `wrangler.jsonc` 삭제. 문서에 루트 배포 금지

External code:
없음

Difference:
사이트는 `website/`만. 앱 빌드는 패널만

PATENT_REVIEW:
빌드 경로 분리. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Type label on home search tool rows

Purpose:
검색된 관련 도구 줄에서 사이트·프로그램·파일·폴더·업무도구를 바로 구분

Design source:
내부 요구사항. 기존 `toolGroupLabel`

Implementation:
관련 도구 각 줄 오른쪽에 종류 이름. 구역을 나누지 않음. 검색 순서·키보드 이동 그대로

External code:
없음

Difference:
홈 자주 사용하는 도구처럼 구역을 나누지 않고 줄에만 표시

PATENT_REVIEW:
목록 줄에 종류 이름을 붙이는 일반 표시. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Place panel when restoring from the taskbar

Purpose:
작업 표시줄에서 패널을 열 때도 왼쪽이 아니라 설정한 자리(기본 오른쪽 아래)에 펼침

Design source:
내부 요구사항. 기존 `position_panel`

Implementation:
시작 시 최소화 전에 자리를 잡음. 포커스가 오고 최소화가 아니면 같은 배치를 다시 적용. 트레이·단축키와 같음

External code:
없음

Difference:
창 복원 시에도 기존 자리 규칙을 씀. 타 런처 UI 복제 없음

PATENT_REVIEW:
창을 화면 구석에 두는 일반 배치. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Tell the user when a newer setup file exists

Purpose:
설치된 버전보다 새 GitHub Release가 있으면 설정에서 안내하고 설치 안내만 연다

Design source:
내부 요구사항. 기존 GitHub Releases 태그와 `APP_CONFIG.version`. 공인 IP 조회와 같은 curl 호출

Implementation:
`releases/latest`의 `tag_name`만 읽음. 숫자·날짜를 비교. 새 버전이면 설정 프로그램 정보에 안내와 단추. 설치 파일은 받지 않고 브라우저만 연다. 확인 실패는 안내 생략

External code:
없음

Difference:
자동 업데이트 설치기가 아님. 안내 후 사용자가 설치본을 교체

PATENT_REVIEW:
버전 문자열 비교와 공개 릴리스 주소 열기는 일반 안내. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Guided PC troubleshooting cards

Purpose:
학교 행정실 PC에서 인터넷·프린터·Windows 증상을 질문으로 좁혀 안내한다

Design source:
내부 지식 JSON(`LauncherBox-PC-knowledgebase-30`). Microsoft 공개 지원 문서 URL만 출처

Implementation:
로컬 JSON을 읽어 목록·검색·질문 흐름을 표시. 단계는 글만. 시스템 명령을 대신 실행하지 않음. 공식 주소는 기존 브라우저 열기. 검색어는 파일에 넣지 않음

External code:
없음. JSON 본문은 제공된 지식 파일. UI·로더는 자체 구현

Difference:
타 런처 UI 복제 없음. 자동 복구·원격 진단 아님. 관련 업무와 구역을 나눔

PATENT_REVIEW:
질문-선택-안내 흐름은 일반 안내 화면. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Tell once at process start if a newer setup exists

Purpose:
설정을 열지 않아도 켤 때 한 번 새 설치 파일이 있으면 패널에 안내한다

Design source:
내부 요구사항. 기존 `findNewerRelease`와 GitHub Releases 태그

Implementation:
메인 창 시작 후 기존 태그 비교를 한 번 호출. 더 새면 패널 안내와 설치 안내 단추. 패널을 숨긴 채 켜면 억지로 열지 않음. 자동 설치·다운로드 없음

External code:
없음

Difference:
자동 업데이트 설치기가 아님. Windows 알림이 아님

PATENT_REVIEW:
버전 비교 후 안내 표시는 일반 알림. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Intro site custom domain

Purpose:
설정 소개 사이트 단추를 사용자 지정 주소로 연다

Design source:
내부 요구사항. 기존 `APP_CONFIG.siteUrl`과 `launchQuickUrl`

Implementation:
https 주소만 바꾸고 기존 브라우저 열기를 씀

External code:
없음

Difference:
주소 문자열만 변경. 새 연동 없음

PATENT_REVIEW:
고정 https 주소를 브라우저로 여는 일반 동작. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Show current and newer version on the setup notice

Purpose:
새 설치 안내에서 이 PC 버전과 새 버전을 같이 보여 주고 소개 사이트를 연다

Design source:
내부 요구사항. 기존 안내 문구와 `APP_CONFIG.siteUrl`

Implementation:
패널·설정 안내에 두 버전 문자열을 넣고 단추는 소개 사이트 https만 연다. 자동 설치 없음

External code:
없음

Difference:
GitHub Releases 페이지를 직접 열지 않음

PATENT_REVIEW:
버전 문자열 표시와 고정 주소 열기는 일반 안내. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Intro site version notes

Purpose:
소개 페이지에서 설치 버전과 짧은 수정·개선을 본다

Design source:
내부 요구사항. 기존 소개 페이지 구역과 `수정기록.txt` 요약

Implementation:
website에 고정 목록. GitHub API·쿠키·자동 수집 없음. 설치 파일은 Releases 링크만

External code:
없음

Difference:
릴리스 노트를 사이트에 짧게 적음. 타 제품 변경 로그 UI 복제 없음

PATENT_REVIEW:
버전과 한 줄 설명을 나열하는 일반 안내. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Hide console when writing file association

Purpose:
켤 때 `reg.exe` 검은 창이 여러 번 깜빡이지 않게 한다

Design source:
내부 요구사항. 기존 `netutil`의 창 없는 실행과 같은 Windows 생성 플래그

Implementation:
`reg add`에 창 없음 플래그. 표준 입출력은 열지 않음. 동작은 이전과 같음

External code:
없음

Difference:
콘솔을 작게 만들지 않고 창을 만들지 않음

PATENT_REVIEW:
자식 프로세스 창을 숨기는 일반 Windows 동작. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Optional hide of empty home search groups

Purpose:
홈 검색 구역 순서와 빈 안내는 그대로 두고, 원할 때만 일치가 없는 구역을 숨긴다

Design source:
내부 요구사항. 기존 HomePage 구역과 설정 보기 토글

Implementation:
`hideEmptySearchGroups` 기본 false. 켜면 일치가 없는 구역을 렌더하지 않음. 모두 없으면 한 줄. 이 PC 폴더는 한 글자일 때 안내를 남기고, 두 글자 이상에서만 빈 결과를 숨김. 키보드 순서는 기존 flattenResults

External code:
없음

Potential similar products:
일반 검색 화면의 빈 구역 숨김

Difference:
구역 순서를 점수·개수로 바꾸지 않음. 이 PC 설정에만 남김

PATENT_REVIEW:
설정 불리언과 조건부 표시. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Keep dropped PNG picture on site shortcut

Purpose:
즐겨찾기 표시줄에서 끌어 넣은 사이트에, 브라우저가 이미 넘긴 PNG만 바로가기 그림으로 남긴다

Design source:
내부 요구사항. 기존 `iconImage`와 `asLocalPngIcon`

Implementation:
드롭 HTML에서 `data:image/png;base64`만 읽음. http(s)·chrome 그림 주소는 쓰지 않음. 사이트에 다시 접속하지 않음. 이미 있는 주소는 그림이 비어 있을 때만 채움

External code:
없음

Potential similar products:
브라우저 즐겨찾기 드래그

Difference:
사이트 파비콘을 받지 않음. 끌어 온 PNG만 이 PC에 남김

PATENT_REVIEW:
드롭 문자열에서 그림 자료를 고르는 일반 처리. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Send To and Windows favorites file icon

Purpose:
탐색기 보내기와 인터넷 즐겨찾기의 Windows `.url`에서, 그 파일에 붙어 있는 아이콘을 바로가기에 남긴다

Design source:
내부 요구사항. 기존 `read_url_shortcut`·`local_file_icon`과 Pack 실행 인자

Implementation:
현재 사용자 SendTo에 `.lnk`만 둠. `.url` 기본 연결은 바꾸지 않음. 인자의 `.url`은 Pack과 다른 이벤트로 넘김. 목록의 Windows `.url`만 경로를 두고 같은 읽기를 씀. JSON 북마크는 경로 없음

External code:
없음

Potential similar products:
Windows 보내기, 인터넷 바로가기

Difference:
사이트를 다시 열지 않음. `.url`을 기본 프로그램으로 빼앗지 않음

PATENT_REVIEW:
보내기 폴더에 바로가기를 두는 일반 Windows 동작. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

Feature: Favorites shortcut own icon file and virtual .url drop

Purpose:
인터넷 즐겨찾기에서 끌어 넣은 `.url`이 가리키는 이 PC 안의 아이콘 파일을 바로가기 그림으로 남기고, 경로 없이 넘어오는 가상 파일 `.url`도 이름과 그림을 받는다

Design source:
내부 요구사항. Windows 공식 API(ExtractIconExW, IDataObject 가상 파일 형식). 기존 `read_url_shortcut`·`shell_icon`·`drop_target`

Implementation:
`.url` 본문의 IconFile·IconIndex를 읽어 드라이브 문자 절대 경로의 .ico/.exe/.dll만 받음(환경변수 확장은 이 PC 값만, URL·UNC·네트워크 드라이브·상대 경로·없는 환경변수는 거부). 실패하면 기존 셸 아이콘으로 돌아감. 경로가 없을 때는 드롭 데이터의 파일 이름과 본문(16KB 이하)만 읽고 저장하지 않음. 새 라이브러리 없음(기존 windows 크레이트 기능 플래그 Win32_System_DataExchange만 추가)

External code:
없음

Potential similar products:
탐색기 즐겨찾기 아이콘, 브라우저 북마크 가져오기

Difference:
사이트에 접속하거나 파비콘을 받지 않음. 원격 IconFile 주소는 받지 않음. 이 PC에 이미 있는 그림 파일만 씀

PATENT_REVIEW:
드롭 데이터에서 주소와 아이콘 위치를 읽어 표시 그림으로 쓰는 일반 처리. 청구항 대조는 별도. 특허 비침해를 보장하지 않음
Feature: Accept IE favorites drag and report unreadable drops

Purpose:
IE 즐겨찾기 표시줄·펼친 즐겨찾기에서 끌어 넣을 때 받지 못하던 문제를 고치고, 읽지 못하면 조용히 넘기지 않고 안내한다

Design source:
내부 요구사항. Windows 공식 OLE 끌기·놓기 API(IDropTarget 동작 값, IDataObject 형식, Shell IDList). 기존 `drop_target.rs`

Implementation:
끌어 온 쪽이 허용한 동작 안에서 복사를 먼저, 없으면 링크로 응답(이동은 원본을 지울 수 있어 받지 않음). 읽는 순서는 CF_HDROP, Shell IDList Array(파일 경로 복원. PIDL 범위 검사 후 사용), 가상 파일 .url, UniformResourceLocator(W), 텍스트. 모두 실패하면 받은 형식 이름만 화면 안내로 알림(내용은 보내지 않음). 새 라이브러리 없음(기존 windows 크레이트 기능 플래그 Win32_UI_Shell_Common만 추가)

External code:
없음

Potential similar products:
브라우저·탐색기의 끌어 넣기, 북마크 가져오기

Difference:
사이트에 접속하지 않음. 형식 이름만 알리고 끌어 온 내용은 저장·전송하지 않음

PATENT_REVIEW:
끌기 자료의 형식을 차례로 시도해 주소를 읽는 일반 처리. 청구항 대조는 별도. 특허 비침해를 보장하지 않음
Feature: Import exported favorites HTML with site pictures

Purpose:
Edge 등이 내보낸 즐겨찾기 HTML을 불러와 주소·이름·사이트 그림(PNG)을 바로가기에 남긴다

Design source:
내부 요구사항. 브라우저들이 서로 주고받는 공개 북마크 HTML 형식(Netscape 북마크 파일 형식)의 표시 방식. 사용자가 이 PC에서 직접 내보낸 파일. 기존 `asLocalPngIcon`·`addDroppedSite`

Implementation:
파일 선택창으로 .html/.htm(8MB 이하, UTF-8)만 읽음. `<A HREF ICON>`·`<H3>` 폴더를 자체 토큰 분석으로 목록화. http(s) 주소만, 그림은 PNG data 주소만(40KB 이하 검사) 이 PC tools.json에 저장. 항목 2000개·폴더 깊이 8 제한. 새 라이브러리 없음

External code:
없음

Potential similar products:
브라우저 즐겨찾기 가져오기, 북마크 관리자

Difference:
사이트에 접속하지 않음. 브라우저 프로필·Favicons 파일을 열지 않음. 사용자가 내보낸 파일만 읽음. 그림은 파일 안에 들어 있는 PNG만 사용

PATENT_REVIEW:
공개 파일 형식을 읽어 목록과 표시 그림으로 쓰는 일반 처리. 청구항 대조는 별도. 특허 비침해를 보장하지 않음
Feature: Browser favicon lookup by page address (read-only SQLite reader)

Purpose:
Edge·Chrome에서 끌어 넣거나 목록에서 넣은 사이트에, 그 브라우저가 이 PC에 이미 저장해 둔 사이트 그림(PNG)을 같이 남긴다

Design source:
내부 요구사항. SQLite 공개 파일 형식 문서(퍼블릭 도메인 프로젝트가 공개한 형식 설명)만 보고 새로 설계. 브라우저 데이터 파일은 이 PC 사용자 자신의 것. 기존 `asLocalPngIcon`·`addDroppedSiteNow`

Implementation:
`favicon_db.rs`: 읽기 전용으로 Favicons 파일을 열어 머리말·페이지 크기·UTF-8을 확인하고, 표 이름과 앞쪽 열 이름이 기대와 같을 때만 `icon_mapping`(주소→그림 번호)과 `favicon_bitmaps`(그림)를 훑는다(b-tree 잎·안쪽 페이지, 넘침 페이지, 가변 길이 정수). 같은 주소(끝 슬래시·조각 무시)를 우선하고 없으면 같은 호스트. PNG 서명·24KB 이하·16~128px 중 32px에 가까운 것 하나. 페이지 방문 15만·깊이 24·행 64KB·프로필 6개 제한. 맞지 않거나 잘못된 파일이면 그림만 포기(지구본). History·Cookies·Login Data는 열지 않음. 결과는 이 PC tools.json에만 저장하고 백업·Pack에는 넣지 않음(기존 규칙). 새 라이브러리 없음

External code:
없음

Potential similar products:
브라우저 즐겨찾기 가져오기, 북마크 관리자, SQLite 뷰어

Difference:
사이트에 접속하지 않음. 필요한 두 표만 읽는 전용 최소 코드이며 범용 SQLite 엔진이 아님. 쓰기·기록·쿠키 접근 없음

PATENT_REVIEW:
이 PC에 저장된 사이트 그림을 주소로 찾아 표시 그림으로 쓰는 일반 처리. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 저작권 관련: 사이트 로고는 각 소유자의 저작물·상표일 수 있어 이 PC 안 표시에만 쓰고 배포하지 않음. 상용 배포 전 전문가 검토 권장
Feature: Favicons in the internet favorites list

Purpose:
인터넷 즐겨찾기 목록의 각 줄 앞에 사이트 그림을 보여 주고, 「넣기」 때 같은 그림을 남긴다

Design source:
내부 요구사항. 기존 `favicon_db.rs`(읽기 전용 최소 SQLite 읽기)·`readUrlShortcut`·`ToolGlyph`

Implementation:
목록 그림 순서는 내보낸 파일의 PNG → `.url` 파일 자체 그림 → 브라우저가 이 PC에 저장해 둔 그림. 브라우저 그림은 주소 목록(1000개까지)을 한 번에 넘겨 icon_mapping·favicon_bitmaps를 각각 한 번만 훑어 찾음. 없으면 기존 지구본. 새 라이브러리 없음

External code:
없음

Potential similar products:
브라우저 즐겨찾기 목록, 북마크 관리자

Difference:
사이트에 접속하지 않음. 그림은 화면 표시와 이 PC의 tools.json에만 쓰고 백업·Pack에는 넣지 않음

PATENT_REVIEW:
저장된 사이트 그림을 주소로 찾아 목록 표시에 쓰는 일반 처리. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사이트 로고는 각 소유자의 저작물·상표일 수 있어 이 PC 안 표시에만 씀

---

Feature: Home panel arrangement

Purpose:
홈에서 인사, 검색, 공지, 자주 사용하는 도구, 메모, 상태 줄을 한 흐름으로 보여 주기

Design source:
내부 요구사항. 기존 검색·실행·즐겨찾기·공지·메모 저장소를 그대로 사용

Implementation:
홈 전용 컴포넌트로 헤더·검색·공지 카드·도구 카드를 그림. 색은 기존 스킨 변수. 도구 목록은 저장된 즐겨찾기. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
업무용 런처의 홈 카드 배치

Difference:
이 프로젝트의 검색 순서, 공지, 할 일, 메모 창을 유지한다. 외부 제품 이름이나 화면 문구를 가져오지 않음

PATENT_REVIEW:
카드 목록과 검색창 포커스는 일반 화면 구성. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Previous home arrangement option

Purpose:
설정에서 카드형 홈 이전 배치를 다시 고를 수 있게 한다

Design source:
이 저장소의 직전 홈 배치. 색 스킨(서류·밝은 화면·어두운 화면)은 그대로

Implementation:
설정 값 prior일 때만 이전 헤더·검색·공지 목록·줄 목록·메모를 그린다. 색은 서류 변수. 기본값은 카드형 홈. 새 라이브러리 없음

External code:
없음

Potential similar products:
화면 테마 전환

Difference:
색 스킨과 홈 배치 선택을 한 목록에 둔다. 이전 배치는 이 앱이 이미 쓰던 화면이다

PATENT_REVIEW:
설정 값에 따라 같은 데이터를 다른 배치로 그리는 일반 화면 전환. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Work material area label

Purpose:
업무자료가 강원 기준인지, 전국 공통인지, 다른 교육청 참고인지 화면에서 구분한다

Design source:
이 저장소의 업무자료 JSON과 기존 배지·탭 화면

Implementation:
JSON에 지역 값이 있으면 그 값을 쓴다. 없으면 발행기관·문서명·제목의 기관명만 보고 읽기 중에 나눈다. 기관명이 없거나 서로 다르면 지역 확인 필요로 둔다. 원본 JSON은 고치지 않는다. 타 교육청 금액·서식은 변환하지 않는다

External code:
없음

Potential similar products:
문서 목록의 출처 표시

Difference:
검색 결과의 중심은 문서가 아니라 업무주제다. 주제 자체에는 지역을 붙이지 않고 자료마다 표시한다

PATENT_REVIEW:
출처 라벨, 탭, 필터, 키워드 검색은 일반 화면 구성. 특허 청구항과 1:1 대조는 하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Handbook-backed topic detail

Purpose:
검색 카드에 쉬운 설명을 보여주고, 편람에서 확인한 절차·서류·인쇄 쪽수를 자세히 보기에 붙인다

Design source:
이 저장소의 Topic 카드·상세 화면. 문장은 프로젝트 안 2026 학교행정 업무편람 PDF에서 확인한 내용만 사용

Implementation:
Topic에 선택 필드 beginnerSummary와 detail을 두고, 없는 주제는 기존 설명과 처리 순서를 그대로 보여 준다. 원문 보기는 http 주소가 있을 때만 연다

External code:
없음

PATENT_REVIEW:
검색 카드와 단계 목록은 일반 화면 구성. 특허 청구항과 1:1 대조는 하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Plain-language work search phrases

Purpose:
공식 업무명 대신 짧은 말로 기존 업무주제를 찾게 한다

Design source:
이 저장소의 기존 Topic 제목과 키워드. 편람 원문은 복사하지 않음

Implementation:
topics.json의 beginner와 exampleQuestions에 짧은 검색 표현을 합침. 같은 업무는 기존 id에 붙임. 분류 비교는 검색어 전체만 본다

External code:
없음

PATENT_REVIEW:
문자열 포함 비교와 키워드 배열. 청구항 대조는 별도. 특허 비침해를 보장하지 않음

---

Feature: Work-guide panels on existing topics

Purpose:
기존 업무주제 자세히 보기에 흐름, 조건, 일정, 체크, 비교표를 눌러 보게 한다

Design source:
이 저장소의 Topic 상세 화면. 문장은 참고자료 18건을 기존 ID에만 붙였고, 없는 업무는 만들지 않음

Implementation:
세로 단계 버튼, 조건 버튼, 접히는 목록, 표. 그래프 라이브러리 없음. 체크 상태는 화면 안에서만 유지. 금액과 기한은 원문 확인 필요로 표시

External code:
없음

PATENT_REVIEW:
단계 버튼과 접히는 목록은 일반 화면 구성. 특허 청구항과 1:1 대조는 하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Boxed work-step flow

Purpose:
업무 순서를 아이콘이 있는 상자와 짧은 한눈에 보기로 눌러 보게 한다

Design source:
이 저장소의 Topic 상세 화면과 이미 있는 lucide 아이콘. 단계 문장은 기존 workflow와 참고 흐름만 사용

Implementation:
상자, 화살표, 단계 색은 기존 화면 색으로 그림. 좁은 창은 세로, 넓은 창은 가로. 통계 숫자가 없으면 차트를 그리지 않음. 새 라이브러리 없음

External code:
없음

PATENT_REVIEW:
상자 흐름과 아이콘 버튼은 일반 화면 구성. 특허 청구항과 1:1 대조는 하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Natural-question search order

Purpose:
같은 업무에 쉬운 질문과 초보자 검색어가 같이 있을 때, 점수가 더 높은 쉬운 질문을 쓰게 한다

Design source:
이 저장소의 기존 검색 점수. 검색 문장은 추가하지 않음

Implementation:
쉬운 질문 비교를 초보자 검색어보다 먼저 한다. 흐름 상자 제목도 처리 순서와 같이 찾는다

External code:
없음

PATENT_REVIEW:
문자열 포함 비교. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Pension topic detail from an attached pack

Purpose:
공무원연금 업무를 쪽수 안내 대신 첨부 자료의 단계와 조건으로 보여 준다

Design source:
이 저장소의 Topic 상세 화면. 문장은 launcherbox-topic-pension-v4.json만 사용

Implementation:
기존 ID gwe-2026-p142에 흐름, 조건, 일정, 체크, 비교표를 붙임. 금액과 기간은 고치지 않음. 그래프는 그리지 않음

External code:
없음

PATENT_REVIEW:
상자 흐름과 조건 버튼은 일반 화면 구성. 특허 청구항과 1:1 대조는 하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Handbook category pictures from the v6 pack

Purpose:
편람 분류 19개와 업무 91개를 기존 업무 목록과 따로 두고, 상자 그림으로 열게 한다

Design source:
이 저장소의 업무 그림 배치(workMapLayout)와 단계 목록. 문장은 src/data/handbookFlowPack.json만 사용

Implementation:
흐름 문장에서 상자와 화살표만 읽어 기존 왼쪽-오른쪽 상자 배치로 그린다. 외부 도식 라이브러리는 넣지 않음. 기존 업무 ID는 바꾸지 않음

External code:
없음

PATENT_REVIEW:
상자 클릭으로 단계를 여는 구성. 특허 청구항과 1:1 대조는 하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Korean installer pages and upgrade without a close step

Purpose:
학교 업무 담당자가 설치 창을 한글로 보고, 기존 버전을 지운 뒤 닫기 단추 없이 새 설치로 이어지게 한다

Design source:
Tauri NSIS 설정 languages. 설치 스크립트는 Tauri 템플릿(Apache-2.0 OR MIT, tauri-cli 2.11.4)이며 업그레이드 제거에 /UPDATE를 항상 붙인 한 줄만 이 저장소에서 바꿈

Implementation:
설치 언어는 Korean만. 영어 설치 파일은 만들지 않음. 제거 프로그램이 /UPDATE를 받으면 완료 페이지를 스스로 닫음

External code:
설치 스크립트 본문은 Tauri 템플릿. 앱 화면 코드는 복사하지 않음

PATENT_REVIEW:
설치 마법사 언어와 업데이트 시 자동 닫기. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Certificate search shows the EPKI site

Purpose:
인증서 검색 안내에 신청 사이트 주소를 보여 준다

Design source:
요청자가 지정한 https://www.epki.go.kr/ . 기존 업무 카드와 원문 보기

Implementation:
TASK-010 안내 문장과 자료 주소, EPKI 매뉴얼 첫 요약에만 그 주소를 넣음

External code:
없음

PATENT_REVIEW:
주소 표시와 브라우저 열기. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Korean uninstall pages and launch on finish

Purpose:
제거 창을 한글로 보여주고, 설치 완료 창의 마침을 눌렀을 때 런처를 실행한다

Design source:
이 저장소의 NSIS 마침 페이지(MUI_FINISHPAGE_RUN). 파일 복사 직후 실행은 제거

Implementation:
제거 시작 시 언어를 한글로 고정. POSTINSTALL의 즉시 실행을 뺌

External code:
없음. 기존 Tauri 템플릿의 호출 시점만 조정

PATENT_REVIEW:
설치 완료 후 실행과 제거 창 언어. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Small marks on home work-tool links

Purpose:
홈 업무도구 줄에서 단축키, 업무자료, 편람 분류, 컴퓨터도구를 그림으로 구분한다

Design source:
이 저장소에 이미 있는 lucide-react 선 아이콘. 첨부된 파스텔 타일 그림은 넣지 않음

Implementation:
기존 글자 단추 앞에 Keyboard, Compass, BookOpen, Wrench를 16px로 둔다. 누르는 화면은 그대로

External code:
없음. 아이콘 패키지는 기존 의존성

PATENT_REVIEW:
글자 단추 앞의 작은 그림. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Home search hint text

Purpose:
홈 검색창 안내를 지금 찾는 항목에 맞추고, 안내 글자가 잘리지 않게 한다

Design source:
이 저장소의 홈 검색 결과 구역. 요청자가 고른 문구

Implementation:
안내 문구를 사이트·업무·파일·폴더·컴퓨터도구·PC 문제로 바꿈. 검색창 오른쪽 Ctrl K 글자만 제거. Ctrl+K 키 동작은 유지

External code:
없음

PATENT_REVIEW:
검색창 안내 문구와 단축키 글자 표시. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Empty-state drop hint and weekday on the date

Purpose:
자주 쓰는 도구가 비어 있을 때만 끌어 놓기 방법을 알리고, 오른쪽 위 날짜에 요일을 붙인다

Design source:
이 저장소의 홈 헤더 날짜와 자주 사용하는 도구 구역

Implementation:
사이트·프로그램·파일·폴더 즐겨찾기가 모두 없을 때만 안내 문장을 표시. 날짜는 9월26일(토) 형식

External code:
없음

PATENT_REVIEW:
빈 목록 안내 문구와 요일 표시. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Lunch greeting

Purpose:
11시 30분부터 12시 59분까지 홈 인사를 점심 문구로 바꾼다

Design source:
이 저장소의 시간 인사. 요청자가 고른 시각과 문구

Implementation:
11시 30분 이상 13시 미만이면 즐거운 점심시간이에요. 13시부터는 좋은 오후예요

External code:
없음

PATENT_REVIEW:
시간대별 인사 문구. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Handbook picture uses an existing workflow when the chart is shared

Purpose:
여러 업무에 같은 문장으로 들어간 편람 그림 대신, 이미 있는 업무 순서 제목만 보여 준다

Design source:
이 저장소의 topics.json workflow 제목. 편람 JSON의 공통 문장은 화면에 그리지 않음

Implementation:
공통 안내인 편람 업무는 분류 이름과 같은 기존 업무 순서가 하나일 때만 그 제목으로 상자를 그린다. 순서가 없거나 서로 다르면 공통 그림과 공통 단계를 숨긴다

External code:
없음

PATENT_REVIEW:
기존 제목으로 순서 상자를 그리는 구성. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Anonymous opinion page on the intro site

Purpose:
소개 사이트에서 계정 없이 이름과 글을 남긴다

Design source:
이 저장소의 website 소개 페이지와 Cloudflare Worker 정적 자산

Implementation:
메뉴 의견, 주소 /opinion. 글은 Worker가 받고 D1 `edulanuncher-opinion`에 저장. 숨기기는 Worker 비밀 열쇠가 있을 때만 됨. 열쇠 값은 이 기록에 없음

External code:
없음. 새 npm 패키지 없음

PATENT_REVIEW:
이름과 글을 남기고 운영 열쇠로 숨기는 구성. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: Opinion desk for hidden posts

Purpose:
메뉴에 없는 주소에서 숨긴 글을 입력한 이름 그대로 보고 다시 보이게 한다. 공개 목록은 이름의 첫 글자만 보여 준다.

Design source:
이 저장소의 의견 저장과 같은 숨기기 열쇠

Implementation:
주소 /manage. 공개 이름은 첫 글자와 **. 한 글자는 그대로. 요청 수는 Cloudflare 대시보드 링크만 둠. 열쇠 값은 이 기록에 없음

External code:
없음. 새 npm 패키지 없음

PATENT_REVIEW:
열쇠로 숨긴 글을 다시 보는 구성. 청구항 대조는 별도. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 사진 정보 가리기

Purpose:
이 PC의 사진에서 사용자가 지정한 영역을 가리고, 원본은 그대로 둔 채 새 파일로 저장한다

Design source:
내부 요구사항. 업무도구 기본 목록

Implementation:
기존 파일 읽기·저장과 화면 캔버스만 사용. 영역은 0~1 비율로 두고 저장 때 원본 픽셀 크기에 곱한다. 완전 가림, 칸 나누기, 흐림. 새 파일은 화면이 다시 그린 JPEG/PNG라 위치·카메라 정보가 빠진다

External code:
없음. 새 npm·Rust 패키지 없음. 얼굴 탐지 모델·OCR 라이브러리 없음

Potential similar products:
사진에서 일부를 가리는 일반 편집 기능

Difference:
런처 업무도구 안에서 새 파일로만 저장하고, 원본 경로는 쓰지 않는다. 누구인지 판별하지 않는다. 사진을 밖으로 보내지 않는다

PATENT_REVIEW:
영역 덮기, 칸 나누기, 흐림, 비율 좌표로 원본 크기에 다시 그리는 구성. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 문서용 사진 줄이기

Purpose:
문서에 넣을 사진의 크기를 줄여 문서 용량을 낮춘다. 원본 파일은 그대로 둔다

Design source:
내부 요구사항. 컴퓨터도구 목록

Implementation:
화면에서 한 장씩 읽고 긴 변만 줄인다. 비율은 유지하고 원본보다 키우지 않는다. PNG는 PNG, JPEG는 JPEG로 새 파일에 저장한다. 결과 이름이 있으면 번호를 붙인다. 용량이 줄지 않으면 새 파일을 만들지 않는다. 새 파일에는 위치·카메라 정보가 들어가지 않는다

External code:
없음. 새 npm·Rust 패키지 없음

Potential similar products:
사진 크기를 줄이는 일반 도구

Difference:
컴퓨터도구 안에서 문서용 크기로만 줄이고, 원본 경로는 쓰지 않는다. 사진을 밖으로 보내지 않는다

PATENT_REVIEW:
비율을 유지한 축소와 표준 JPEG·PNG 다시 저장. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: PDF 도구

Purpose:
PDF를 합치고, 나누고, 페이지를 빼거나 순서를 바꾸거나 회전한다. 원본 파일은 그대로 둔다

Design source:
내부 요구사항. 업무도구 목록

Implementation:
lopdf 0.45.0으로 페이지 객체를 새 문서에 옮겨 저장한다. 페이지를 이미지로 바꾸지 않는다. 암호가 있으면 열지 않는다. 서명이 보이면 알리고, 서명을 지우지는 않는다. PDF 하나만 놓으면 합치기·나누기·페이지 정리·회전 메뉴를 연다. PDF만 두 개 이상 놓으면 합치기 화면을 연다. 제목이 비거나 경로 문자가 있으면 첫 파일 이름 뒤에 `_합친문서`를 붙인다. 저장은 첫 파일과 같은 폴더의 새 파일이고, 결과 이름이 있으면 번호를 붙인다

External code:
lopdf 0.45.0. MIT. https://github.com/J-F-Liu/lopdf
default-features를 끄고 글꼴 넣기는 쓰지 않음. 배포 패키지에 Montserrat 파일 없음. 라이브러리 예제 코드를 복사하지 않음

Potential similar products:
PDF 페이지를 합치고 나누는 일반 도구

Difference:
업무도구 안에서 새 파일로만 저장하고, 원본 경로는 쓰지 않는다. PDF를 밖으로 보내지 않는다. 암호 해제와 서명 제거는 없다

PATENT_REVIEW:
페이지 병합, 추출, 삭제, 재배열, 회전과 결과 파일 이름. 검증된 청구항 원문은 보지 않음. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 사진을 PDF로 저장

Purpose:
놓은 PNG·JPEG를 한 장에 한 페이지로 새 PDF에 저장한다. 제목은 파일 이름이다. 원본 사진은 그대로 둔다

Design source:
내부 요구사항. 끌어 놓기 확인 화면

Implementation:
이미 있는 lopdf 0.45.0으로 빈 문서를 만들고 사진마다 페이지를 붙인다. JPEG는 사진 파일의 압축 데이터를 페이지에 넣고, PNG는 이미 쓰는 png 0.17로 읽는다. 제목이 비거나 경로 문자가 있으면 첫 사진 이름 뒤에 `_사진문서`를 붙인다. 저장은 첫 사진과 같은 폴더의 새 파일이고, 결과 이름이 있으면 번호를 붙인다. 페이지 안에 글자를 그리지 않는다

External code:
없음. 새 npm·Rust 패키지 없음. lopdf와 png는 기존 의존

Potential similar products:
사진을 PDF로 모으는 일반 도구

Difference:
확인 화면에서 제목을 정해 이 PC에만 저장한다. 사진을 밖으로 보내지 않고, 원본 경로는 쓰지 않는다

PATENT_REVIEW:
사진 한 장을 한 페이지로 넣고 파일 이름을 정하는 구성. 검증된 청구항 원문은 보지 않음. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 이 PC 폴더 위치 열기

Purpose:
검색된 파일이 들어 있는 폴더를 보고 그 폴더를 연다

Design source:
내부 요구사항. 기존 폴더 실행

Implementation:
이미 받은 경로에서 위 폴더만 잘라 이름 옆에 보이고, 기존 폴더 열기로 연다

External code:
없음. 새 패키지 없음

Potential similar products:
파일 이름 검색에서 위치를 보여주는 일반 목록

Difference:
바탕화면·문서·다운로드 이름 검색 결과에서만 위 폴더를 연다. 파일 내용은 읽지 않는다

PATENT_REVIEW:
경로에서 상위 폴더를 여는 구성. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 내 문서 내용 검색

Purpose:
사용자가 고른 폴더 안의 문서에서 낱말을 찾아 파일을 연다

Design source:
내부 요구사항. 기존 홈 검색 구역과 폴더 열기

Implementation:
고른 폴더만 읽고, HWPX·XLSX·DOCX는 압축 안의 XML 글자만 모은다. PDF는 이미 있는 lopdf로 글자 층만 읽는다. TXT·MD·CSV는 파일 글자를 읽는다. 결과는 이 PC의 SQLite FTS5에 둔다. 화면에는 짧은 구절만 보여 주고 파일과 폴더를 연다. 크기와 수정 시각이 같으면 다시 읽지 않는다

External code:
rusqlite 0.40.2 MIT, zip 8.6.0 MIT, quick-xml 0.42.0 MIT, 묶인 SQLite 공개 도메인. 추출과 점수 계산은 이 저장소에서 새로 씀. 다른 제품의 검색 구현을 가져오지 않음

Potential similar products:
데스크톱 파일 내용 검색

Difference:
드라이브 전체를 돌지 않고, 고른 폴더만 색인한다. 문서 내용을 올리지 않는다. HWP와 글자 없는 PDF는 읽지 않는다

PATENT_REVIEW:
이 PC 전체 텍스트 색인, 짧은 구절 창, 바뀐 파일만 다시 색인하는 구성. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 단축키·컴퓨터도구 목록 순서

Purpose:
같은 목록에서 자주 쓰는 항목을 위로 둔다

Design source:
내부 요구사항. 기존 설정 저장

Implementation:
항목 id 배열만 이 PC 설정에 두고, 위·아래를 누르면 이웃과 자리를 바꾼다. 모르는 id는 버리고, 새로 생긴 항목은 목록 끝에 둔다

External code:
없음. 새 패키지 없음

Potential similar products:
목록 순서를 저장하는 일반 설정 화면

Difference:
단축키와 컴퓨터도구 목록만 바꾼다. 실행과 추가는 그대로다

PATENT_REVIEW:
목록 id 순서를 이 PC에 저장하는 구성. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 처음 창 크기와 편람 분류 표시, 업무도구 이름

Purpose:
처음 연 패널에서 업무도구 이름이 보이게 하고, 정리 중인 편람 분류는 설치본에서 숨긴다

Design source:
내부 요구사항. 기존 창 크기 저장과 개발 실행에서만 보이는 검토 단추

Implementation:
저장값이 없으면 520×720. 저장값이 있으면 그 크기. 홈의 편람 분류 단추를 빼고 개발 실행 설정에만 둔다. 표시 이름만 사진 모자이크, 사진 용량 줄이기로 바꾼다

External code:
없음. 새 패키지 없음

Potential similar products:
없음

Difference:
설치본 홈에는 편람 분류가 없다

PATENT_REVIEW:
새 기술 구성은 없다. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음

---

Feature: 홈 검색 아래 바로 가기

Purpose:
검색 아래에서 이미 있는 화면으로 바로 간다. 다섯 칸이라 처음 창은 520×720을 유지한다

Design source:
내부 요구사항. 기존 홈 이동(업무자료, 단축키, 컴퓨터도구, 공지, 종류별 모두)

Implementation:
단추 다섯 개(사이트, 프로그램, 폴더, 단축키, 컴퓨터도구). 아이콘은 이미 있는 lucide-react. 색은 기존 강조색. 카드형 홈 배치, 검색 중, 학교 결과에서는 숨긴다. 지금 홈 검색창 높이는 48px. 저장 너비가 없으면 520×720. 저장값이 있으면 그 크기

External code:
없음. 새 패키지 없음. 다른 화면의 칸 배치와 문구를 가져오지 않음

Potential similar products:
검색 아래 바로 가기 단추를 두는 일반 화면

Difference:
이 앱에 이미 있는 화면만 연다. 종류별 즐겨찾기 목록은 그대로 둔다

PATENT_REVIEW:
검색 아래 단추로 기존 화면을 여는 구성. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 청록 모던 스킨

Purpose:
같은 홈 배치에서 색만 골라 쓴다

Design source:
내부 요구사항. 기존 홈 칸과 기존 색 변수

Implementation:
설정에 청록 모던, 청록 모던 (어둡게)를 더한다. 기본 스킨은 변수 기본값이 지금 색이다. 새 스킨만 바탕, 강조, 바로가기 칸, 별, 구역 점을 덮는다. 칸 수와 순서는 바꾸지 않는다. 바로가기 다섯 칸은 사이트, 프로그램, 폴더, 단축키, 컴퓨터도구 순서다

External code:
없음. 새 패키지 없음. 다른 화면의 색 배치와 문구를 가져오지 않음

Potential similar products:
화면 색을 고르는 일반 설정

Difference:
홈 배치를 나누지 않고 색만 바꾼다. 다른 스킨은 지금 모습이다

PATENT_REVIEW:
색 변수로 같은 배치의 색을 바꾸는 구성. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 처음 설치 기본 스킨

Purpose:
스킨을 고르지 않은 PC는 청록 모던으로 연다

Design source:
내부 요구사항. 기존 청록 모던 스킨

Implementation:
처음 설정의 panelSkin만 teal로 둔다. 이미 저장된 스킨은 그대로다

External code:
없음. 새 패키지 없음

Potential similar products:
없음

Difference:
색 선택지만 바꾸고 배치는 그대로다

PATENT_REVIEW:
기본 색 저장값. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음

---

Feature: 목록 맨 위와 단축키 이름

Purpose:
자주 쓰는 항목을 한 번에 맨 앞에 두고, 단축키는 이름으로 연다

Design source:
내부 요구사항. 기존 목록 순서와 단축키 실행

Implementation:
같은 id 배열에서 고른 id만 맨 앞으로 옮긴다. 이미 맨 앞이면 저장하지 않는다. 단축키는 열 수 있는 다섯 개만 이름이 버튼이다. 나머지 이름은 글자다. 여는 일은 기존 고정 id와 같다

External code:
없음. 새 패키지 없음

Potential similar products:
목록 순서 버튼이 있는 일반 설정 화면

Difference:
컴퓨터도구와 단축키 목록만 해당한다. 키를 대신 누르지 않는다. PDF 도구 순서는 그대로다

PATENT_REVIEW:
목록 id를 맨 앞으로 옮기고 기존 열기를 이름에 붙인 구성. 특정 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 인터넷 연결 점검

Purpose:
사용자가 점검 시작을 눌렀을 때만 이 PC의 연결 단계를 쉬운 말로 보여 주기 위함

Design source:
내부 요구사항. Windows에 있는 어댑터 목록, 이름 확인, 웹 응답 API

Implementation:
수집과 문구 판단을 나누어 이 저장소에서 새로 작성. 기존 범위 검색과 공인 주소 조회는 호출하지 않음. 설정 값은 바꾸지 않음. 평문 HTTP 확인은 다른 페이지로 넘어가는지 보기 위한 것이며, 그 응답만으로 장애를 정하지 않음. 경로 힌트는 장치를 고르는 보조 값이다. 품질은 기본 경로에 짧은 메아리를 여러 번 보내고, 웹 연결이 확인된 뒤에만 같은 확인 주소의 80포트 연결 시간을 잰다. 새 외부 주소는 쓰지 않음. 속도 숫자는 재지 않고, 버튼을 눌렀을 때만 고정된 https 주소 하나를 기본 브라우저로 연다

External code:
없음. 새 패키지 없음. windows 크레이트에 이미 있는 기능 플래그 Win32_System_Threading, Win32_System_IO 를 켬

Potential similar products:
운영체제 연결 확인과 일반적인 네트워크 상태 화면

Difference:
자동 복구, 주변 장비 검색, 패킷 수집, 서버 전송이 없다. 결과는 다섯 줄과 짧은 문장이다

PATENT_REVIEW:
장치·주소·경로·이름 확인·웹 응답을 묶어 짧은 문장으로 바꾸는 구성. 주소와 기본 경로의 접두가 다른 경우를 담당자 확인 문장으로 바꾸는 구성을 덧붙임. 내부 메아리 중앙값·손실과 같은 확인 주소의 연결 시간 중앙값 중 더 나쁜 쪽으로 품질 문장을 고르는 구성을 덧붙임. 내부 불안정 기준은 중앙값 150ms 이상임. 특정 특허 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 프린터 출력 점검

Purpose:
사용자가 점검 시작을 눌렀을 때만 이 PC의 인쇄 상태를 쉬운 말로 보여 주기 위함

Design source:
내부 요구사항. Windows 인쇄 서비스와 프린터 목록 API

Implementation:
수집과 문구 판단을 나누어 이 저장소에서 새로 작성. 인터넷 점검 코드는 공통 엔진으로 옮기지 않음. 인쇄 설정, 대기열, 기본 프린터는 바꾸지 않음. 문서 이름과 사용자 이름은 읽지 않음. PDF 저장과 노트로 보내는 이름은 목록에서 빼 둠. 고르는 목록은 기본 프린터를 앞에 두고, 기본 프린터 값은 바꾸지 않음. Windows가 IP_ 로 적은 포트는 그 주소의 인쇄 포트로 한 번만 연결하고, 공유 프린터는 제공하는 PC로 한 번만 연결함. 주소 숫자는 화면과 복사 문장에 넣지 않음

External code:
없음. 새 패키지 없음. windows 크레이트에 이미 있는 기능 플래그만 켬

Potential similar products:
운영체제 프린터 목록과 일반적인 인쇄 대기열 화면

Difference:
자동 복구, 테스트 인쇄, 드라이버 설치, 서버 전송이 없다. 결과는 다섯 줄과 짧은 문장이다. 특정 프린터 대기열은 설정 주소가 없어 rundll32에 인자 배열로 연다

PATENT_REVIEW:
인쇄 서비스·목록·상태·대기열·연결을 묶어 짧은 문장으로 바꾸는 구성. 고른 프린터의 기존 포트로 한 번 연결해 대기열 문장과 나누는 구성을 덧붙임. 특정 특허 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 소개 사이트 업무 흐름

Purpose:
매뉴얼 사이트에서 업무 순서와 한눈에 보기를 읽게 하기 위함

Design source:
이 저장소의 업무자료 JSON과 런처에 이미 있는 업무 흐름·한눈에 보기 문구

Implementation:
website 빌드가 업무자료에서 단계 제목·설명·서류·주의를 뽑아 정적 JSON으로 둔다. 메뉴의 업무 페이지가 그 목록을 넓은 화면용 두 칸으로 그린다. 편람 분류는 같은 두 칸에 분류 그림의 칸을 순서대로 넣고, 업무로 이어지는 칸만 해당 페이지 링크를 둔다. 메뉴 화면은 왼쪽 구분과 오른쪽 내용으로 나눈다. 런처 화면 코드는 가져오지 않음. 입력값은 글자로만 표시함

External code:
없음. 새 패키지 없음

Potential similar products:
업무 절차를 단계 상자로 보여주는 안내 페이지

Difference:
사이트는 프로그램을 실행하지 않음. 패널용 화면을 웹에 끼워 넣지 않음

PATENT_REVIEW:
같은 단계 목록을 넓은 화면의 두 칸으로 보여주는 구성. 편람 분류 그림의 칸을 같은 두 칸 순서로 두는 구성을 덧붙임. 특정 특허 청구항과 대조하지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 생년월일 후보와 고정 HTTPS 읽기

Purpose:
개인정보 사전 검사에서 생년월일을 열 제목이나 바로 뒤 값으로만 보고, 최신 버전·공인 IP 확인을 외부 실행 파일 없이 이 PC에서 읽기 위함

Design source:
이 저장소의 개인정보 검사 프로필·문맥 판정, 그리고 이미 있는 WinHTTP 호출 방식. 외부 구현을 가져오지 않음

Implementation:
생년월일 점수는 프로필 표에만 둔다. 종류 점수는 0이고, 이름과 함께 있을 때만 조합 점수가 붙는다. 날짜는 칸 전체가 실제 달력일 때만 남긴다. 고정 https 주소는 포트 443과 기본 인증서 확인으로만 읽고, 응답 길이를 제한한다. 화면 보안 정책은 이 앱이 쓰는 주소만 적는다

External code:
없음. 새 패키지 없음

Potential similar products:
문서에서 개인정보를 찾고 막거나 밖으로 보내는 제품

Difference:
원본을 고치거나 전송하지 않음. 생년월일은 본문 속 날짜 전부를 잡지 않음. 버전 확인 실패는 조용히 넘김

PATENT_REVIEW:
열 제목 또는 바로 뒤 값만 생년월일로 보고 조합 점수로 나누는 구성. 숨은 위치 표시를 결과에 남기는 구성. 고정 주소 HTTPS 읽기. 공개 요약 기준으로 US12632645B2(열 제목 메타데이터와 학습 모델로 개인정보 여부를 예측), US10984316B2(학습 데이터와 신뢰도 임계로 민감정보 탐지)와 구성을 나누어 보았다. 이 저장소 구현은 학습 모델·임베딩·파일 재작성이 없다. 청구항 전문을 코드나 문구에 넣지 않음. 특허 비침해를 보장하지 않음. 사람 검토가 필요함

---

Feature: 개인정보 보호 파일 검사 화면

Purpose:
사용자가 고른 파일을 이 PC 안에서만 읽어 개인정보 후보와 위치를 보여 주기 위함

Design source:
이 저장소의 개인정보 검사 엔진과 컴퓨터도구 화면. 외부 화면을 가져오지 않음

Implementation:
파일 경로는 Rust 메모리에만 둔다. 화면에는 이름, 등급, 건수, 위치 번호, 가린 미리보기만 보낸다. 대화상자는 기존 dialog 플러그인의 콜백을 쓰고, 탐색기에서 끌어온 파일은 바로가기 이벤트를 만들기 전에 같은 저장소로 넣는다. 창을 숨기거나 웹뷰를 다시 읽거나 닫으면 그 저장소를 비운다. 위치 열기는 기존 opener의 reveal_item_in_dir만 호출한다

External code:
없음. 새 패키지 없음

Potential similar products:
문서에서 개인정보를 찾고 막거나 밖으로 보내는 제품

Difference:
원본을 고치거나 삭제하거나 업로드하지 않음. 검사 결과는 저장하지 않음. 이 단계의 화면은 고른 파일만 본다

PATENT_REVIEW:
특허 비침해를 보장하지 않으며 법적 검토가 아님

Follow-up (2026-12-09, 확인 범위 안내):
화면 문구만 바꿨다. TXT, CSV, XLSX, DOCX, HWPX와 글자가 있는 PDF만 확인한다고 적고, 구형 한글·예전 엑셀·그림·암호 PDF는 확인하지 못한다고 적는다. 결과는 100% 정확한 점검이 아니므로 보내기 전에 다시 확인하라고 적는다. 검사 엔진과 파일 읽기는 그대로다. 새 패키지 없음. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 글꼴이며 OFL이 아니다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않음. 특허 비침해를 보장하지 않음

---

Feature: 개인정보 보호 폴더 검사

Purpose:
사용자가 고른 폴더만 이 PC 안에서 읽고, 후보가 있는 파일의 위치와 등급을 보여 주기 위함

Design source:
이 저장소의 파일 검사 화면과 Windows 파일 찾기 API 문서. 외부 화면을 가져오지 않음

Implementation:
폴더 경로와 상대 위치는 Rust 메모리에만 둔다. 화면에는 등급과 폴더 표시 이름에 상대 경로를 붙인 위치만 보낸다. 찾기와 파일 열기 직전에만 `\\?\` 접두어를 붙이고, 비교와 화면 위치에는 붙이지 않는다. 초록 결과는 개수만 세고 경로를 남기지 않는다. 클라우드 전용·바로가기·시스템 폴더는 본문을 열지 않는다

External code:
없음. 새 패키지 없음. GPL 구성 요소 없음

Potential similar products:
폴더를 돌며 개인정보를 찾고 막거나 밖으로 보내는 제품

Difference:
원본을 고치거나 삭제하거나 업로드하지 않음. 검사 결과는 저장하지 않음. 드라이브 도착을 감시하지 않음

PATENT_REVIEW:
특허 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: Hashed document index

Purpose:
한글 부분 검색은 유지하고, 색인 파일만으로는 문서의 단어·이름·문장을 알 수 없게 한다

Design source:
내부 요구사항. SQLite FTS5 트라이그램의 겹치는 세 글자 규칙만 확인했고 그 C 코드는 복사하지 않음

Implementation:
32바이트 키를 현재 사용자 DPAPI로 밀봉해 앱 데이터에 둔다. 본문에서 주민등록번호 형식·휴대전화·계좌 후보·이메일 구간을 뺀 뒤 세 글자 조각을 HMAC-SHA256으로 바꾸고 앞 12바이트만 색인한다. 검색은 같은 키로 후보를 찾은 뒤 원본을 다시 읽어 확인한다. 기관 정책은 HKLM Policies를 읽기만 한다

External code:
없음. 새 패키지 없음. windows 크레이트의 이미 있는 Cryptography 기능과 추가한 Win32_System_Registry 기능만 사용. GPL 구성 요소 없음

Potential similar products:
문서 색인을 암호화하거나 검색 가능 암호로 두는 제품

Difference:
문서 문장을 색인에 두지 않는다. 파일 이름과 경로는 평문이다. 같은 사용자 권한의 프로그램은 키를 풀 수 있다

PATENT_REVIEW:
해시된 문서 색인은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 보안 상태 점검

Purpose:
사용자가 점검 시작을 눌렀을 때만 이 PC의 업데이트, 백신, 방화벽, 화면 잠금, 공유 폴더를 쉬운 말로 보여 주기 위함

Design source:
내부 요구사항. Windows 레지스트리, 보안 센터 제품 목록, 방화벽 프로필 조회, 업데이트 설치 기록, 공유 이름 목록

Implementation:
수집과 문구 판단을 나누어 이 저장소에서 새로 작성. 인터넷 점검과 프린터 점검 코드는 공통 엔진으로 옮기지 않음. 설정 값은 바꾸지 않음. 지원 종료일은 앱 안 표 한 곳에만 둠. 읽기 경로에서는 다른 프로그램을 실행하지 않음. 설정 화면을 여는 단추만 기존과 같이 탐색기로 허용한 주소를 염

External code:
없음. 새 패키지 없음. windows 크레이트에 Win32_System_SecurityCenter, Win32_NetworkManagement_WindowsFirewall, Win32_NetworkManagement_NetManagement, Win32_System_UpdateAgent 기능을 추가함. GPL 구성 요소 없음

Potential similar products:
운영체제의 Windows 보안 화면과 업데이트 기록

Difference:
자동 복구, 설정 변경, 결과 저장, 외부 전송이 없다. 읽지 못한 항목은 확인 불가로 두고 나머지는 계속한다

PATENT_REVIEW:
여러 보안 상태를 읽어 짧은 문장으로 바꾸는 구성. 특정 특허 청구항과 대조하지 않음. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음. 검증된 청구항 원문은 보지 않음

---

Feature: 업무 카드 규칙

Purpose:
고른 업무 폴더의 파일 이름·폴더 이름·본문·수정일에서 시기 단서를 모아 업무 카드를 만들고, 전임자가 월별 시기와 기한을 확인·수정·저장하기 위함. 이 PC의 127.0.0.1 모델은 이름·할 일·기관·날짜를 제안만 한다

Design source:
이 저장소의 시제품 규칙과 숫자. 함수 이름과 화면은 런처 방식으로 새로 둠

Implementation:
기존 문서 검색 추출을 업무 카드용 범위(본문만, 한글 section, 표 200행, PDF 20쪽)로 호출한다. 문서 검색의 기본 읽기는 그대로다. 카드 읽기에서만, 날짜·시간 서식인 엑셀 숫자를 1900·1904 체계에 맞춰 YYYY-MM-DD로 바꾼다. 일반 글은 개인정보 읽기와 같은 UTF-8·CP949 판정에 UTF-16 BOM을 더한다. 폴더는 번호로만 읽고, 연결 폴더와 클라우드 전용 파일은 열지 않는다. 파일 5,000개·깊이 12·50MB·3분을 넘기면 부분 결과만 남긴다. 화면은 홈에서 열고, 저장 전에는 앱 데이터에 넣지 않는다. 구형 HWP는 읽지 않는다

External code:
없음. 새 패키지 없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
폴더를 업무 일정으로 정리하는 인수인계 도구

Difference:
원본 폴더는 읽기만 하고 결과는 원본 밖에만 둔다. 모델이 없어도 규칙 카드가 나온다. 설치본에 파이썬과 모델 파일을 넣지 않는다. 모델 호출은 WinHTTP로 127.0.0.1 HTTP만 보내고, 주민번호 형식·휴대전화·계좌 후보·이메일은 기존 개인정보 찾기 결과로 [가림] 처리한 뒤 보낸다. 인계 박스는 고른 카드와 바로가기 정의만 담고, 내용 해시는 깨진 파일을 알아보는 용도이며 만든 사람을 증명하는 서명이 아니다. 사용자 폴더 경로는 %USERPROFILE% 자리표시로 바꾸고, 질의응답 조각은 메모리에만 둔다

PATENT_REVIEW:
업무 카드를 묶고 같은 달을 반복 주기로 보는 구성, 그 위에 이 PC 모델의 제안을 얹는 구성, 인계 박스와 메모리 안 질의응답을 잇는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않음. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 자동 찾기

Purpose:
이 PC의 사진에서 얼굴과 개인정보로 보이는 숫자 후보를 가릴 영역으로 보여 주고, 사용자가 확인한 뒤 새 파일로 저장하기 위함

Design source:
내부 요구사항. Windows에 들어 있는 얼굴 감지와 문자 인식 기능을 호출. 예제 코드는 복사하지 않음

Implementation:
읽기 번호로 사진을 다시 읽고, 조각으로 나눈 뒤 겹치는 후보를 합치고 얼굴 영역에만 여유를 둔다. 문자 인식 결과는 기존 개인정보 패턴 함수에 넘기고, 번호판 형식은 사진 모듈의 별도 규칙으로 둔다. 인식한 글자는 영역으로 바꾼 뒤 버린다. 화면에는 좌표와 종류만 보낸다. 저장은 기존 쓰기 번호이며 원본을 덮지 않는다. 저장 바이트에서 Exif 구간과 GPS 표식을 뺀다

External code:
없음. 새 패키지 없음. windows 0.61에 Foundation, Foundation_Collections, Globalization, Graphics_Imaging, Storage_Streams, Media_FaceAnalysis, Media_Ocr 기능을 추가함. GPL 구성 요소 없음

Potential similar products:
사진에서 얼굴이나 글자를 가리는 편집 프로그램

Difference:
외부로 사진을 보내지 않음. 자동 결과를 그대로 저장하지 않음. 모든 대상을 찾는다고 말하지 않음. 모델 파일을 앱에 넣지 않음

PATENT_REVIEW:
얼굴 영역과 글자 영역을 나눠 가리는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

Follow-up (2026-10-04, 영역 위치):
조각 좌표가 어긋나 원본 버퍼에서 직접 잘라 넘기도록 고쳤다. 시험 그림의 글자는 이 PC의 GDI와 맑은 고딕으로만 그렸다. OFL 글꼴 파일은 넣지 않았다. 새 패키지 없음. windows 기능은 추가하지 않았다. 아이콘은 요청자가 준 그림을 크기만 바꿔 넣었다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: First panel height from the monitor work area

Purpose:
처음 연 패널에서 자주 사용하는 도구가 메모에 가리지 않게 세로를 키우기 위함

Design source:
내부 요구사항. 이 저장소의 패널 크기 저장과 모니터 작업 영역 배치를 이어서 씀

Implementation:
저장 높이가 없거나 520×720이고 아직 한 번도 맞추지 않았으면, 현재 모니터 작업 영역에서 창 테두리와 여백 12를 뺀 높이를 쓰고 상한 900·하한 550으로 자른다. 가로는 520을 유지하고 작업 영역이 더 좁을 때만 줄인다. 맞춘 뒤에는 표시를 남겨 다음 실행은 저장된 크기만 쓴다. 520×720이 아닌 저장 크기는 바꾸지 않는다

External code:
없음. 새 패키지 없음. GPL 구성 요소 없음

Potential similar products:
창 크기를 화면 안에 두는 데스크톱 프로그램

Difference:
매 실행마다 해상도에 다시 맞추지 않는다. 사용자가 줄인 크기와 기본이 아닌 저장 크기는 유지한다

PATENT_REVIEW:
모니터 작업 영역에 창 높이를 맞추는 구성은 일반적인 창 배치이다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사이트 목록 파일

Purpose:
사이트명과 url 칸이 있는 엑셀 파일에서 사이트 바로가기를 한 번에 넣기 위함

Design source:
이 저장소의 사이트 추가와 기존 xlsx 읽기(zip, quick-xml). 화면 문구와 칸 이름은 요청한 두 칸만 씀

Implementation:
고른 xlsx 번호로 첫 시트만 읽고, 첫 번째 열을 사이트명으로, url 칸을 http(s) 주소로 화면에 돌려준다. 경로는 넘기지 않는다. 넣기를 누른 뒤에만 이 PC 목록에 한 번 저장한다. 이미 있는 주소는 바꾸지 않는다

External code:
없음. 새 패키지 없음. GPL 구성 요소를 추가하지 않음. zip 8.6.0(MIT), quick-xml 0.42.0(MIT)는 기존 의존

Potential similar products:
즐겨찾기를 파일로 들여오는 브라우저와 업무 포털

Difference:
브라우저 내보내기 형식이나 다른 제품의 목록 파일을 읽지 않는다. 첫 번째 열과 url 칸만 읽고, 사이트에 접속하지 않는다

PATENT_REVIEW:
표의 두 칸을 바로가기 목록으로 넣는 구성은 일반적인 파일 가져오기이다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 끌어 놓은 문서의 주소

Purpose:
창에 끌어 놓은 xlsx·pdf·hwpx 글 안에서 http·https 주소만 찾아, 사이트로 넣을지 그 파일을 파일로 둘지 고르기 위함

Design source:
이 저장소의 넣을 곳 확인 창과 문서 글자 읽기. 칸 이름은 보지 않음

Implementation:
고른 파일 번호로만 읽는다. xlsx는 첫 시트의 첫 번째 열을 사이트명으로 하고, 그 줄의 http·https를 주소로 한다. pdf·hwpx는 글에서 http·https만 모은다. 화면에는 이름과 주소만 간다. 넣기를 누르기 전에는 저장하지 않는다. 구형 hwp는 읽지 않는다

External code:
없음. 새 패키지 없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
문서에서 링크를 모아 북마크로 넣는 프로그램

Difference:
문서 형식별 칸 이름을 맞추지 않고, 사이트에 접속하지 않는다. PDF 도구와 파일 바로가기는 기존 선택을 유지한다

PATENT_REVIEW:
글에서 주소를 골라 바로가기로 두는 구성은 일반적인 가져오기이다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 편람과 업무자료의 단계 판

Purpose:
사이트 편람은 업무 흐름만, 업무자료는 한눈에 보기만 보여 같은 목록을 두 번 그리지 않기 위함

Design source:
이 저장소의 기존 단계 판. 편람은 분류 그림 순서, 업무자료는 JSON 단계 순서를 그대로 씀

Implementation:
같은 컴포넌트에 어떤 판을 그릴지 값으로 넘긴다. 런처 업무자료도 한눈에 보기만 남긴다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

PATENT_REVIEW:
단계 목록을 한 가지 판으로 보여주는 구성은 일반 화면이다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 병가·질병휴직 시범 매뉴얼

Purpose:
개발용 시범 본문을 런처 검색과 소개 사이트 매뉴얼에서 읽게 하기 위함

Design source:
이 저장소의 generated/knowledge-v1 family-0001 자료와 기존 시범 화면

Implementation:
설치본에서도 자료를 읽고, 홈 검색에서 병가·질병휴직 상세를 연다. 사이트는 /menu/pilot 에서 같은 자료를 보여 준다. 현행 법령 검증 중이라는 안내를 남긴다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

PATENT_REVIEW:
로컬 자료를 검색해 본문을 보여주는 구성은 일반 조회이다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 업무 그림 크게 보기와 사이트 매뉴얼 그림

Purpose:
크게 보기 창이 불러오는 중에서 멈추지 않게 하고, 소개 사이트 매뉴얼에서 같은 그림을 보기 위함

Design source:
이 저장소의 업무 그림 배치와 매뉴얼 페이지

Implementation:
그림 창은 저장된 화면 색만 읽고, 패널 위치와 단축키 명령은 부르지 않는다. 사이트는 같은 배치로 그림을 그리고, 이 사이트에 있는 업무만 주소로 연결한다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

PATENT_REVIEW:
상자 나무를 같은 페이지에서 넓게 보는 구성은 일반 화면이다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 매뉴얼 업무 그림의 좌우 영역과 연한 상자색

Purpose:
크게 보기에서 상자를 고르면 오른쪽 영역에 내용을 두고, 잘못된 주소로 첫 화면에 가지 않게 하기 위함

Design source:
이 저장소의 매뉴얼 페이지와 기존 종이색·청록

Implementation:
그림 안 링크의 주소는 태그에 적힌 문자열만 읽는다. 크게 보기는 왼쪽 그림과 오른쪽 본문으로 나눈다. 상자 색은 기존 색을 옅게 섞어 깊이에 따라 번갈아 칠한다. 본문은 이미 불러온 매뉴얼 자료에서만 고른다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

PATENT_REVIEW:
한 화면을 그림과 본문으로 나누는 구성은 일반 화면이다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 홈 검색의 영문 자판 한글 비교와 최근 검색어

Purpose:
한영이 영문인 채로 친 업무 이름을 찾고, 최근 검색어를 검색창 아래에서 다시 고르기 위함

Design source:
이 저장소의 홈 검색 점수와 이 PC 저장

Implementation:
영문 키를 이 파일 안에서 한글 음절로 읽고, 음절로만 이어진 경우에만 기존 포함 점수에 한 번 더 넣는다. 입력칸 글자는 유지한다. 최근 검색어는 7일, 최대 40개, 화면 5개이며 이 PC 저장 파일에만 둔다. 11자리 이상 숫자와 메일 주소는 저장하지 않는다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음. 외부 한글 입력 라이브러리를 가져오지 않음

Potential similar products:
포털 검색의 영문 자판 조회, 주소창의 이전 입력

Difference:
입력 글자를 바꾸지 않는다. 음절이 아닌 영문은 영문으로만 찾는다. 검색어는 7일 뒤 지우고 다른 PC로 보내지 않는다

PATENT_REVIEW:
홈 검색에서 입력 영문을 유지한 채, 두벌식 자모로 읽은 한글 문자열을 기존 포함 점수에 한 번 더 넣어 사이트·업무·최근 항목을 찾는 구성. 최근 7일 입력을 이 PC에만 두고 검색창 아래 최대 5개로 다시 고르는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 인수인계의 기본 업무 폴더

Purpose:
인수인계에서 폴더를 고를 때 런처에 이미 올려 둔 폴더를 기본으로 쓰기 위함

Design source:
이 저장소의 폴더 도구 목록과 업무 폴더 읽기

Implementation:
화면은 폴더 항목의 이름과 번호만 보여 준다. 읽기는 그 번호로 이 PC의 도구 목록을 찾아 폴더인지 확인한 뒤, 기존 업무 폴더 허가와 같은 위치 거부를 적용한다. 경로는 화면으로 넘기지 않는다. 다른 폴더를 고를 때만 탐색기를 연다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
파일 선택 창이 마지막 폴더를 여는 일반 동작

Difference:
탐색기 기본 위치가 아니라, 이 런처에 올려 둔 폴더 항목만 기본으로 고른다. 드라이브 전체와 Windows 폴더는 받지 않는다

PATENT_REVIEW:
런처에 저장된 폴더 항목 번호로 업무 폴더 읽기 허가를 만들고, 그 항목을 인수인계의 기본 선택으로 두는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 빈 추가 메모 정리와 패널을 열 때 없는 경로 알림

Purpose:
글이 없는 추가 메모가 4개 한도를 차지하지 않게 하고, 옮겨지거나 이름이 바뀐 바로가기를 패널을 열 때 알리기 위함

Design source:
이 저장소의 메모 저장과 실행 실패 알림

Implementation:
추가 메모는 공백만 있고 창이 닫혀 있으면 목록과 이 PC 저장에서 뺀다. 방금 연 빈 창과 아래쪽 첫 메모 칸은 남긴다. 경로 확인은 메인 창이 열릴 때 도구 번호로 이 PC 목록을 읽고, 고정 디스크의 파일·폴더·프로그램만 있는지 본다. 화면에는 이름만 새로 넘기고, 없는 항목은 기존 실행 알림을 하나씩 띄운다. 사이트와 네트워크 경로는 보지 않고, 새 위치는 찾지 않는다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
바로가기 대상이 없을 때 고치라는 일반 안내

Difference:
디스크를 상시 감시하지 않는다. 패널을 열 때만 고정 디스크를 보고, 바뀐 이름을 찾아 붙이지 않는다

PATENT_REVIEW:
추가 메모의 공백 여부를 창이 닫힌 뒤에만 보고 목록에서 빼는 구성. 패널을 열 때 저장된 도구 번호로 고정 디스크의 파일·폴더·프로그램이 있는지 보고, 없는 이름의 기존 실행 알림을 하나씩 띄우는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 컴퓨터도구 Windows 설정 화면을 저장 목록 없이 열기

Purpose:
컴퓨터도구에서 화면 설정·소리·제어판처럼 앱에 적힌 Windows 화면이, 이 PC 도구 목록에 없어도 열리게 하기 위함

Design source:
이 저장소의 컴퓨터도구 목록과 기존 실행 명령. 외부 제품 화면을 가져오지 않음

Implementation:
화면은 `pc-sys:` 뒤의 항목 번호만 보낸다. Rust는 그 번호가 고정 목록에 있을 때만 `C:\Windows\System32`의 대응하는 파일을 연결 프로그램으로 연다. 경로 문자열은 받지 않는다. `.cpl`과 `.msc`도 실행 파일로 직접 띄우지 않고 연결 프로그램으로 연다. 목록에 없는 번호는 거부한다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
시작 메뉴의 제어판 항목, 설정 바로가기

Difference:
시작 메뉴와 설정 앱 화면을 복제하지 않는다. 화면이 넘긴 경로를 실행하지 않고, 앱에 적힌 파일명만 연다

PATENT_REVIEW:
컴퓨터도구 항목 번호만 받아 고정된 System32 파일명으로 Windows 설정 화면을 여는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 홈 검색에서 컴퓨터도구 이름 찾기

Purpose:
홈 검색에 컴퓨터도구 이름을 치면 그 메뉴가 나오게 하고, 학교 목록은 검색 결과에서 빼기 위함

Design source:
이 저장소의 기존 홈 검색 점수와 컴퓨터도구 목록. 외부 검색 화면을 가져오지 않음

Implementation:
컴퓨터도구는 기존 점수 함수로 이름을 먼저 비교한다. 맞는 이름이 있으면 그 항목만 보여, 「컴퓨터」에는 컴퓨터 이름 바꾸기만 나오고 「화면」에는 화면 설정만 나온다. 맞는 이름이 없을 때만 설명을 본다. 공통 키워드 「컴퓨터도구」는 비교하지 않는다. 런처에 넣어 둔 같은 경로가 있어도 컴퓨터도구 줄을 빼지 않고, 저장 목록의 같은 줄만 숨긴다. 인터넷 연결 점검·프린터 출력 점검·보안 상태 점검·개인정보 보호는 기존 점검 줄을 유지한다. 학교 검색 목록은 그리지 않는다. 새 패키지 없음

단축키는 이름을 먼저 비교해 관련 도구에 붙인다. 맞는 이름이 없을 때만 키 글자를 본다. 탐색기·잠금·설정·작업 관리자·화면 캡처는 기존 고정 번호로 그 자리에서 연다. 키로만 되는 항목은 단축키 화면으로 간다. 키를 대신 누르지 않는다.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
시작 메뉴 검색, 설정 검색

Difference:
시작 메뉴와 설정 검색 화면을 복제하지 않는다. 이 앱에 적힌 컴퓨터도구 이름과 설명만 비교한다

PATENT_REVIEW:
고정 목록의 이름과 설명을 기존 글자 포함 점수로 거르는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 웹 매뉴얼 분야 색 목차와 본문 한눈에 보기

Purpose:
분야와 본문 소제목을 색 상자로 눌러 찾을 수 있게 하기 위함

Design source:
이용자가 가져온 학교행정 업무 목차 메모의 분야 이름과 쪽수. 메모의 반복 단계 문장과 도형 문법, HTML 장식은 가져오지 않음

Implementation:
기존 편람 분야·업무 제목을 색 상자로 그리고, 본문이 있는 업무는 그 소제목만 한눈에 보기로 둔다. 상자는 기존 주소로 이동한다. 그래프 라이브러리는 추가하지 않음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
업무 절차도, 목차 카드

Difference:
반복되는 네 단계 틀을 절차로 그리지 않는다. 색만으로 상태를 구분하지 않고 상태 문구를 같이 적는다

PATENT_REVIEW:
편람에 있는 분야명과 본문 소제목을 색 상자로 보여주는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 웹 매뉴얼 검토 중 참고 흐름

Purpose:
편람 업무 화면에서 숫자와 금액, 기한을 뺀 참고 순서를 따로 보여 주기 위함

Design source:
이용자가 가져온 학교행정 업무 메모의 업무별 상자 문구. 도형 문법, HTML, 반복 단계 문장, 비교표, 인증서 일반 그림은 가져오지 않음

Implementation:
업무 번호에 해당하는 상자 문구만 골라 숫자, 금액, 기한을 지운 뒤 색 상자로 순서대로 보여 준다. 문구는 검토 중이며 처리기준이 아니라고 적는다. 인쇄와 검색에는 넣지 않는다. 기존 본문과 연결 주소는 바꾸지 않는다. 그래프 라이브러리는 추가하지 않음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
업무 절차도

Difference:
확인되지 않은 순서를 처리기준으로 적지 않는다. 같은 네 단계 틀과 인증서 일반 그림은 그리지 않는다

PATENT_REVIEW:
숫자와 금액, 기한을 뺀 업무 문구를 참고 상자로 보여주는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 웹 매뉴얼 물품구매 시범 화면과 단계 선택

Purpose:
물품구매 시범 화면에서 단계를 고르고, 편람에 적힌 업무 단계를 눌러 볼 수 있게 하기 위함

Design source:
이용자가 가져온 물품구매 시범 HTML의 구역 배치. HTML 원문과 스크립트는 복사하지 않음. 통계 막대는 가져오지 않음

Implementation:
시범 화면은 기존 계약·물품 업무 주소로 연결한다. 다른 업무는 편람에 이미 있는 단계 문구가 있을 때만 눌러 보게 하고, 없으면 숫자와 금액을 뺀 검토 중 문구만 보여 준다. 그래프 라이브러리는 추가하지 않음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
업무 절차 안내 화면

Difference:
시범 순서를 공식 절차로 적지 않는다. 금액 기준과 통계 그래프를 만들지 않는다

PATENT_REVIEW:
편람 단계 또는 시범 단계 문구를 눌러 설명을 바꾸는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 웹 매뉴얼 정보 박스 배경색

Purpose:
업무 화면의 구역이 흰 카드만으로 붙지 않게 구분하기 위함

Design source:
이 저장소의 기존 업무 화면 구역. 이용자 시범 HTML의 색 배치를 참고했으나 스타일 문장과 스크립트는 복사하지 않음

Implementation:
웹 매뉴얼 공통 색 변수로 개요, 흐름, 조건, 체크, 서류, 관련 업무, 본문 접기 상자의 배경과 테두리를 칠한다. 문구와 주소는 바꾸지 않음. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
업무 안내 카드

Difference:
색만으로 처리 상태를 정하지 않는다. 본문 문구를 바꾸지 않는다

PATENT_REVIEW:
정보 구역에 배경색과 테두리를 주는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 웹 매뉴얼 좌우 업무 그림

Purpose:
편람 업무 보기와 런처 검색이 여는 웹 업무 화면에서 상위·하위 업무를 왼쪽에서 오른쪽으로 보기 위함

Design source:
이 저장소의 업무 그림 배치(workMapLayout)와 편람 JSON의 기존 picture. 외부 마인드맵 화면을 쓰지 않음

Implementation:
웹에서 같은 배치 함수로 SVG 상자와 꺾은 선을 그린다. 칸 배경은 기존 매뉴얼 색을 깊이 순서대로 칠한다. 문장과 업무 JSON은 바꾸지 않음. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
업무 계층도

Difference:
다른 제품의 그림 라이브러리를 붙이지 않는다. 편람에 없는 절차 문장을 만들지 않는다

PATENT_REVIEW:
계층을 상자와 꺾은 선으로 그리는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 새 매뉴얼의 검토 중 참고자료실

Purpose:
출처 통합 마스터의 칸을 보여 주되, 원문 대조 전인 절차와 출처 본문은 올리지 않기 위함

Design source:
이 저장소의 기존 매뉴얼 색 상자와 접기 칸. 첨부 마스터의 문장과 도표는 복사하지 않음

Implementation:
새 매뉴얼 업무 화면에만 일정, 비교, 주의, 참고자료실 6칸을 두고 검토 중 또는 0건으로 표시한다. 다른 화면과 업무 JSON은 바꾸지 않음. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
업무 안내의 자료 목록

Difference:
확인하지 않은 출처를 검증 완료로 보이지 않는다. 반복 절차 문장을 처리 기준으로 보이지 않는다

PATENT_REVIEW:
빈 안내 칸을 접어서 보여주는 구성. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 홈 검색창 안내에 매뉴얼

Purpose:
검색창이 비어 있을 때 매뉴얼도 찾을 수 있음을 안내하기 위함

Design source:
이 저장소의 기존 검색창 안내 문구

Implementation:
안내 글자 끝에 매뉴얼을 붙인다. 검색 조건과 결과 순서는 바꾸지 않음. 새 패키지 없음. 글꼴은 기존 Windows 시스템 글꼴

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
검색창 안내 글자

Difference:
안내 글자만 바꾼다. 검색 대상을 새로 만들지 않는다

PATENT_REVIEW:
입력칸 안내 문구 변경. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 인사 업무 세로 순서도

Purpose:
인사 4개 업무의 편람 순서를 세로 도형으로 보여주고, 도형을 누르면 그 단계 설명을 연다.

Design source:
2026 학교행정 업무편람 PDF 34~49쪽의 업무진행 순서. 화면 배치는 세로 색 상자와 아래 화살표.

Implementation:
웹 매뉴얼의 인사 메뉴와 그 4개 업무 화면 상단에만 둔다. 도형과 화살표는 이 저장소의 HTML과 SVG다. 새 패키지 없음. 글꼴은 기존 Windows 시스템 글꼴.

External code:
없음. GPL 구성 요소를 추가하지 않음. 첨부 공문서 그림의 단계 문구는 복사하지 않음.

Potential similar products:
업무 순서도

Difference:
편람에 번호로 적힌 순서만 넣는다. 판단 마름모와 반려 화살표는 편람 순서에 없어 그리지 않는다.

PATENT_REVIEW:
세로 상자와 클릭 설명. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 메모 띄어쓰기 자리

Purpose:
메모에 빈 줄이 있을 때 글자 뒤 띄어쓰기가 그 줄에 남게 하기 위함

Design source:
이 저장소의 메모 칸. 조합 중에는 부모 글로 칸을 덮지 않는 기존 흐름

Implementation:
조합이 끝나도 칸의 글이 그대로면 칸을 다시 쓰지 않는다. 방금 친 글과 커서 자리는 그 칸이 기억하고, 그려진 뒤에 그 자리로 되돌린다. 새 패키지 없음. 글꼴은 기존 Windows 시스템 글꼴

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
일반 글 입력 칸

Difference:
메모 칸만 해당한다. 다른 입력 칸은 바꾸지 않는다

PATENT_REVIEW:
입력 칸의 커서 자리 유지. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 인사 순서도의 화면과 인쇄를 나눔

Purpose:
이미 있는 인사 4개 순서를 화면에서는 눌러 보고, 인쇄에서는 같은 순서를 그림 글로 남긴다.

Design source:
이 저장소의 hrWorkflows.ts. 외부 순서도 사이트의 색과 소스는 가져오지 않음.

Implementation:
웹 매뉴얼만. 화면은 @xyflow/react(MIT)로 기존 노드를 그리고 클릭은 onNodeClick만 쓴다. 인쇄는 mermaid(MIT)가 같은 노드로 만든 flowchart TD SVG다. securityLevel은 strict. 노드 문장은 추가하지 않음. 런처 소스는 바꾸지 않음.

External code:
없음. 두 패키지는 의존성으로만 호출. GPL 구성 요소를 추가하지 않음.

Potential similar products:
순서도 편집기와 텍스트 순서도

Difference:
편람에서 확인한 인사 4개 순서만 그린다. 도형을 눌러도 업무 완료로 처리하지 않는다.

PATENT_REVIEW:
기존 노드를 두 표시로 나눈 것. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 모두 목록 열 유지

Purpose:
다시 실행하거나 업데이트한 뒤에도 설정에서 고른 모두 목록 1열·2열이 그대로이게 하기 위함

Design source:
이 저장소의 settings.json과 설정 저장 함수

Implementation:
설정을 아직 읽지 않았으면 창 크기만 저장하지 않고, 이 PC의 settings.json을 먼저 읽은 뒤 바뀐 항목을 넣는다. 새 패키지 없음. 글꼴은 기존 Windows 시스템 글꼴

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
일반 설정 저장

Difference:
모두 목록 열 값만 지워지지 않게 읽기 순서를 바꿈. 열 개수 규칙은 그대로

PATENT_REVIEW:
로컬 설정 파일을 저장 전에 읽는 순서. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진에 글자

Purpose:
이 PC의 PNG·JPEG에 글자색과 배경색을 정해 글을 올리고, 원본은 둔 채 새 PNG로 저장하기 위함

Design source:
내부 요구사항. 이 저장소의 사진 읽기·저장(read_privacy_picture, write_privacy_picture)과 화면 글꼴 줄을 이어서 씀

Implementation:
글 한 덩어리, 글자색, 배경색, 배경 표시, 가로 대비 크기, 0–1 위치를 화면 상태로 둔다. 미리보기는 화면에 맞는 캔버스에 그리고, 저장할 때만 원본 화소 캔버스에 다시 그린다. 글꼴은 이 PC의 Segoe UI Variable, Segoe UI, 맑은 고딕이다. 글꼴 파일은 넣지 않았고 이 글꼴은 OFL이 아니다. 저장은 기존 쓰기 번호이며 원본 경로와 같으면 거부한다. 저장 바이트에서 위치·카메라 정보를 뺀다. 글은 200자, 8줄까지다. 새 패키지 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
사진 위에 짧은 글을 올리는 편집 화면

Difference:
글꼴 파일을 배포하지 않음. 곡선 글자, 그림자, 입체, 글꼴 목록은 두지 않음. 사진을 외부로 보내지 않음. 원본 파일을 바꾸지 않음

PATENT_REVIEW:
단색 바탕 사각형과 단색 글자를 사진 위에 올리는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 비교 표에 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 소개 그림의 설치 단추

Purpose:
소개 사이트 첫 화면 제목 아래에 요청자가 준 안내 그림을 두고, 그 그림의 지금 설치하기만 눌러 설치 파일을 받게 하기 위함

Design source:
내부 요구사항. 그림 파일은 요청자가 이 저장소에 둔 main-img.png

Implementation:
그림을 공개 폴더에 두고 제목 바로 아래에 보여 준다. 그림 전체는 주소가 없고, 파란 단추 자리만 비율로 덮어 기존 설치 파일 주소로 연다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
안내 그림에 받기 단추가 있는 소개 페이지

Difference:
단추 그림은 다시 그리지 않고 요청자가 준 파일을 쓴다. 설치 프로그램은 바꾸지 않음

PATENT_REVIEW:
그림 위 한 자리를 링크로 두는 구성. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 미리보기 배율

Purpose:
사진에 글자와 QR코드 넣기에서 패널 미리보기만 키우거나 줄여 위치를 보기 위함

Design source:
이 저장소의 사진 모자이크 미리보기 단추(확대, 축소, 100%, 화면 맞춤)와 같은 화면 비율

Implementation:
배율은 0.25배에서 8배다. 단추는 한 번에 1.25배다. 미리보기 칸 위 마우스 휠은 위로 1.1배, 아래로 0.9배이고, 그 칸에서만 페이지 스크롤을 막는다. 화면 맞춤은 칸에 들어온 크기, 100%는 그 크기 대비 사진 화소다. 글자 화면은 캔버스 비트맵을 다시 그리지 않고 표시 크기만 바꾼다. QR 화면은 이미 만든 미리보기 그림의 표시 크기만 바꾼다. 저장 파일의 화소는 그대로다. 새 패키지 없음. 글꼴 파일은 넣지 않았고 쓰는 글꼴은 이 PC Windows 글꼴이라 OFL이 아니다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
사진 미리보기를 키우는 편집 화면

Difference:
옆 창을 열지 않음. 저장 크기를 바꾸지 않음. QR 위치와 색은 바꾸지 않음

PATENT_REVIEW:
패널 안에서 미리보기 표시 크기만 바꾸는 구성. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 웹 미리보기 패널

Purpose:
소개 사이트의 웹 미리보기에서 설치본과 같은 패널을 눌러 보게 한다. Windows 전용 기능은 실행하지 않는다.

Design source:
이 저장소의 패널 화면

Implementation:
미리보기 페이지가 고정 주소의 iframe으로 같은 패널을 보여 준다. 개발 중에는 로컬 개발 서버, 배포본은 사이트 안의 /panel/index.html. 새 라이브러리 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
제품 소개 페이지의 화면 미리보기

Difference:
다른 제품의 화면을 가져오지 않는다. 이 저장소의 패널만 보여 주고, 이 PC 파일과 프로그램은 열지 않는다.

PATENT_REVIEW:
고정 주소의 화면 끼워 넣기. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 다듬기 (돌리기·자르기·크기 맞추기)

Purpose:
사진 한 장을 돌리고, 필요한 부분만 자르고, 긴 변이나 목표 용량에 맞춰 새 파일로 저장한다. 공문과 업로드 규격에 맞추는 일을 돕는다.

Design source:
이 저장소의 사진 용량 줄이기·사진에 글자 화면과 웹 표준 canvas 그리기 방식. 외부 제품 화면은 참고하지 않았다.

Implementation:
화면(canvas)에서 90도 단위로 돌리고, 끌어서 고른 직사각형만 남기고, 긴 변 제한 또는 JPEG 품질을 이분 탐색(5회)한 뒤 필요하면 크기를 0.85배씩 줄여(최대 7회) 목표 용량에 맞춘다. 저장은 기존 파일 선택 저장(pick_save_file, write_privacy_picture)을 그대로 쓰며 원본은 덮어쓰지 않는다. canvas로 다시 그리므로 위치·카메라 정보는 들어가지 않고, 저장 단계에서도 기존 drop_camera_notes가 한 번 더 제거한다. 새 패키지 없음. Rust 변경 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
일반 사진 편집기의 자르기·크기 조절, 이미지 용량 줄이기 웹 도구

Difference:
다른 제품의 화면·문구를 가져오지 않음. 파일을 외부로 보내지 않고 이 PC 안에서만 처리하며 원본을 바꾸지 않음.

PATENT_REVIEW:
돌리기·자르기·크기 조절·JPEG 품질 탐색은 널리 알려진 일반 기법의 조합. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 웹 매뉴얼 원본(knowledge-source/master.json)을 저장소에 둔다

Purpose:
소개 사이트 빌드(website/tools/copyKnowledge.mjs)가 읽는 웹 매뉴얼 원본이 저장소에 없어 Cloudflare 자동 배포가 빌드 첫 단계에서 멈췄다. 이 파일을 저장소에 넣어 이 PC 밖에서도 사이트를 빌드할 수 있게 한다.

Design source:
이 저장소의 knowledge-source/LauncherBox_Master_Extraction-0927.md를 주제 74개로 구조화한 변환본이다. 원자료는 강원특별자치도교육청 2026 학교행정 업무편람(202602)이다.

Implementation:
파일 내용은 바꾸지 않고 그대로 커밋한다. 이 내용은 이미 공개 사이트의 업무자료(/menu)로 제공 중이며, 개인정보 패턴(주민번호·전화번호·이메일)이 없음을 확인했다. 같은 폴더의 mappings, reports는 빌드에 쓰지 않아 넣지 않는다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
공공기관 업무편람을 정리해 보여 주는 안내 사이트

Difference:
편람 원문을 대신하지 않는다. 강원 기준, 전국 공통, 타 교육청 참고 같은 표시를 두어 모든 지역에 통하는 기준처럼 보이지 않게 한다.

PATENT_REVIEW:
데이터 파일을 저장소에 두는 일이라 구조적으로 새로운 부분이 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스·저작권 준수를 보장하지 않음. 편람 원문의 이용 허락 범위는 이 기록으로 확인하지 않았다.

---

Feature: 끌어 온 파일 창 제목을 작업 고르기로 바꿈

Purpose:
파일을 올려 두면 나오는 창의 제목을 작업 고르기로 두고, 그 창의 저장 전 안내 문장을 뺀다. 넣기 전에는 저장하지 않는 동작은 그대로다.

Design source:
이 저장소의 기존 끌어놓기 창. 외부 화면은 보지 않음.

Implementation:
제목 글자만 바꾸고 안내 문장 한 줄을 지운다. 단추, 저장 시점, 파일 읽기는 그대로다. 새 패키지 없음. 글꼴 파일을 넣지 않음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
파일을 떨어뜨리면 동작을 고르는 데스크톱 도구

Difference:
다른 제품의 문구를 가져오지 않는다. 이 창의 기존 단추 이름을 유지한다.

PATENT_REVIEW:
화면 제목 글자 변경이라 구조적으로 새로운 부분이 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진이 두 장 이상이면 한 장용 메뉴를 안내한다

Purpose:
사진을 여러 장 올려 두면 한 장만 받는 메뉴가 이유 없이 사라지지 않게, 그 메뉴 이름과 한 장씩 할 수 있다는 안내를 보여 준다.

Design source:
이 저장소의 작업 고르기 창. 외부 화면은 보지 않음.

Implementation:
사진이 두 장 이상일 때만 안내 문장 하나를 더한다. 사진 다듬기, 글자 넣기, 사진 모자이크, QR코드 넣기 단추는 한 장일 때만 그대로 연다. 용량 줄이기와 PDF로 저장은 여러 장에도 그대로다. 새 패키지 없음. 글꼴 파일을 넣지 않음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
여러 파일을 놓으면 가능한 동작만 보여주는 도구

Difference:
다른 제품의 문구를 가져오지 않는다. 숨기던 메뉴 이름을 이 창의 기존 이름으로 안내한다.

PATENT_REVIEW:
안내 문장을 더하는 일이라 구조적으로 새로운 부분이 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 한 장용 메뉴 안내에 배경과 진한 글자를 둔다

Purpose:
사진을 두 장 이상 놓으면 나오는 안내가 흐린 글이라 잘 보이지 않는다. 같은 문구를 배경 위에 진하게 보여 준다.

Design source:
이 저장소의 작업 고르기 창과 사진 도구 단추 배경. 외부 화면은 보지 않음.

Implementation:
안내 칸에 기존 사진 도구 배경색을 칠하고 글자 두께만 진하게 한다. 문구, 나오는 조건, 단추는 그대로다. 새 패키지 없음. 글꼴 파일을 넣지 않음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
가능한 동작을 색 칸으로 알려 주는 도구

Difference:
다른 제품의 색과 문구를 가져오지 않는다. 이 창에 이미 있는 사진 도구 배경을 쓴다.

PATENT_REVIEW:
글자 칸에 기존 배경색을 칠하는 일이라 구조적으로 새로운 부분이 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 한 장용 메뉴 안내 배경을 아래 메뉴와 다른 색으로 둔다

Purpose:
사진을 두 장 이상 놓으면 나오는 안내가 바로 아래 사진 용량 줄이기와 같은 색이라 메뉴처럼 보인다. 문구는 그대로 두고 배경만 구분한다.

Design source:
이 저장소의 작업 고르기 창에 이미 있는 구역 색. 외부 화면은 보지 않음.

Implementation:
안내 칸만 할 일 구역 색으로 바꾼다. 문구, 글자 두께, 나오는 조건, 단추 색은 그대로다. 새 패키지 없음. 글꼴 파일을 넣지 않음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
안내와 선택 단추를 다른 색으로 구분하는 도구

Difference:
다른 제품의 색과 문구를 가져오지 않는다. 이 창에 이미 있는 할 일 구역 색만 안내 칸에 쓴다.

PATENT_REVIEW:
기존 색 토큰을 안내 칸에 다시 지정하는 일이라 구조적으로 새로운 부분이 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 작업 고르기 단추를 스킨마다 나누고 안내 칸은 그 단추와 다른 색으로 둔다

Purpose:
청록 화면에서는 작업 고르기 단추가 모두 같은 회색이다. 단추를 스킨마다 구분하고, 한 장 안내는 그 단추에 없는 색으로 보여 준다.

Design source:
이 저장소의 스킨 색과 작업 고르기 창. 외부 화면은 보지 않음.

Implementation:
서류·밝은 화면·어두운 화면·카드형은 기존 구역 색을 단추에 그대로 쓴다. 청록 두 스킨만 이 창의 단추에 이미 있는 구분 색을 다시 지정한다. 홈 구역 색은 바꾸지 않는다. 안내 칸은 어느 스킨에서도 선택 단추에 없는 색이다. 문구와 동작은 그대로다. 새 패키지 없음. 글꼴 파일을 넣지 않음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
고르는 단추를 색으로 구분하는 도구

Difference:
다른 제품의 색과 문구를 가져오지 않는다. 이 저장소에 있는 스킨 색만 이 창에 다시 배치한다.

PATENT_REVIEW:
기존 색을 단추와 안내 칸에 다시 지정하는 일이라 구조적으로 새로운 부분이 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 새 버전 안내에서 그 버전의 설치 파일 주소를 연다

Purpose:
새 버전이 있을 때 소개 사이트 대신 그 버전의 설치 파일을 브라우저로 받게 한다.

Design source:
이 저장소의 버전 태그 비교와 소개 사이트가 이미 쓰는 설치 파일 주소 형식. 외부 업데이터 화면은 보지 않음.

Implementation:
태그가 숫자.숫자.숫자-8자리일 때만 `https://github.com/golee75git/EduLanuncher/releases/download/<태그>/AILauncher_<태그>_x64-setup.exe`를 기존 브라우저 열기로 연다. 다른 태그는 주소를 만들지 않는다. 파일을 받아 실행하지 않는다. 새 패키지 없음. 글꼴 파일을 넣지 않음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
새 설치 파일 주소를 브라우저로 여는 프로그램

Difference:
설치 파일을 앱이 받아 실행하지 않는다. 다른 제품의 업데이트 화면을 가져오지 않는다.

PATENT_REVIEW:
고정 저장소의 설치 파일 주소를 브라우저로 여는 일반 안내. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 빈 추가 메모는 창이 닫히면 아래 목록에서 빠진다

Purpose:
+ 추가로 연 메모 창에 글이 없으면, 창을 닫았을 때 런처 아래 목록에 남지 않게 한다.

Design source:
이 저장소의 추가 메모 목록과 창 닫기. 외부 메모 화면은 보지 않음.

Implementation:
메모 창이 사라지면 패널에 닫힘을 알린다. 글이 한 줄도 없으면 기존 빈 메모 빼기를 쓴다. 글이 있으면 목록에 남긴다. 창이 열려 있는 동안은 빈 메모도 목록에 둔다. 아래쪽 첫 메모 칸은 그대로다. 새 패키지 없음. 글꼴 파일을 넣지 않음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
빈 쪽지를 닫으면 목록에서 빼는 메모

Difference:
다른 제품의 메모 화면을 가져오지 않는다. 이 저장소의 메모 목록과 창 닫기만 잇는다.

PATENT_REVIEW:
창을 닫을 때 빈 항목을 목록에서 빼는 일반 동작. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 새 버전 안내 옆에 설치 매뉴얼을 연다

Purpose:
최신 설치 파일을 받는 단추 옆에서 설치 매뉴얼 PDF를 브라우저로 받게 한다.

Design source:
이 저장소의 새 버전 안내와 소개 사이트가 이미 쓰는 `/install-manual.pdf`. 외부 안내 화면은 보지 않음.

Implementation:
패널과 설정에서 `https://edulanuncher.zeroorder.kr/install-manual.pdf`만 기존 브라우저 열기로 연다. 새 패키지 없음. 글꼴 파일을 넣지 않음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
설치 안내 문서를 브라우저로 여는 프로그램

Difference:
다른 제품의 매뉴얼 화면을 가져오지 않는다. 이 저장소의 설치 매뉴얼 주소만 연다.

PATENT_REVIEW:
고정 https 주소를 브라우저로 여는 일반 안내. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 이번 실행의 패널 앞두기와 진하기

Purpose:
공지나 메모를 베끼는 동안 이 패널만 다른 창보다 앞에 두거나, 뒤를 조금 비치게 한다.

Design source:
이 저장소의 메인 패널과 설정 화면. 외부 창 도구의 화면과 코드는 보지 않음.

Implementation:
메인 창에만 적용한다. 앞에 두는 값은 이번 실행 메모리에만 있고, 실패하면 이전 값으로 되돌린다. 진하기는 60에서 100까지로 제한하고, 100이면 창을 원래 그리기로 되돌린다. 숫자가 아니면 100으로 둔다. 클릭이 창을 통과하게 하지 않는다. 메모 창, 업무 그림 창, 다른 프로그램, 화면 밝기는 바꾸지 않는다. 설정 파일에 남기지 않는다. 새 패키지 없음. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 시스템 글꼴이며 OFL이 아니다.

External code:
없음. 이미 있는 Tauri 창 호출과 이미 있는 windows 크레이트의 창 스타일 호출만 사용. GPL 구성 요소를 추가하지 않음

Potential similar products:
창을 앞에 두거나 흐리게 하는 데스크톱 유틸리티

Difference:
다른 프로그램의 화면, 이름, 처리 순서를 가져오지 않는다. 이 패널 하나만, 이번 실행만, 화면 전체 밝기와 색온도는 다루지 않는다.

PATENT_REVIEW:
창의 앞뒤와 창 하나의 진하기는 운영체제가 제공하는 일반 창 속성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성(메인 패널만, 이번 실행만, 진하기 하한, 클릭 유지, 화면 밝기 불변)은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 홈 검색에서 이 PC에 있는 기본 프로그램만 연다

Purpose:
계산기처럼 컴퓨터가 달라도 같은 이름으로 찾고, 그 프로그램이 없으면 누르는 줄을 만들지 않는다.

Design source:
이 저장소의 홈 검색과 컴퓨터도구 열기. 외부 앱 검색 화면은 보지 않음.

Implementation:
이름 13개의 파일만 `C:\Windows` 아래 고정 위치에서 확인한다. 있으면 검색 줄에 번호를 두고, 없으면 줄을 만들지 않는다. 열 때도 같은 번호만 받고 파일이 없으면 거절한다. 화면에는 경로를 넘기지 않는다. 다른 번호와 `..`는 거절한다. 메인 창만 묻는다. 한 번만 확인하고 글자마다 디스크를 읽지 않는다. 새 패키지 없음. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 시스템 글꼴이며 OFL이 아니다.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
시작 메뉴와 설치 프로그램 검색

Difference:
시작 메뉴 전체와 설치 폴더를 뒤지지 않는다. 적어 둔 13개만, 그 파일이 이 PC에 있을 때만 연다.

PATENT_REVIEW:
고정된 프로그램 파일을 이름으로 찾아 여는 일반 실행이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 번호로만 열고 없는 파일은 숨기는 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 홈 검색에서 이름 앞의 첫소리로 찾는다

Purpose:
완성된 한글 대신 첫소리만 쳐도 같은 검색 줄이 나오게 한다. ㄱㅅㄱ은 계산기이다.

Design source:
이 저장소의 홈 검색 점수. 외부 검색 화면과 첫소리 분해 코드는 보지 않음.

Implementation:
검색어의 글자가 모두 한글 첫소리이고 40글자 이하일 때만, 이미 메모리에 있는 이름에서 첫소리만 뽑아 앞에서부터 맞춘다. 전체가 같으면 더 높은 점수, 앞부분만 같으면 그다음 점수다. 이름 한가운데만 맞는 경우는 제외한다. 파일 내용과 폴더 이름은 이 비교를 하지 않는다. 디스크를 읽지 않는다. 새 패키지 없음. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 시스템 글꼴이며 OFL이 아니다.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
한글 첫소리로 이름을 거르는 주소록과 시작 메뉴

Difference:
시작 메뉴와 설치 폴더를 뒤지지 않는다. 검색 목록에 이미 있는 이름의 앞 첫소리만 비교한다.

PATENT_REVIEW:
첫소리만 이어 이름과 비교하는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 스톱워치 구간 메모를 표 파일로 남긴다

Purpose:
구간 줄의 메모를 그 자리에서 고치고, 순서·누적·구간·메모를 이 PC의 CSV 또는 xlsx로 남긴다.

Design source:
이 저장소의 스톱워치 구간과 CSV 저장 대화상자. 다른 시계 앱의 화면과 표 저장 코드는 보지 않음.

Implementation:
구간은 최대 50개, 메모는 60자다. 저장 표는 오래된 구간이 1번째다. CSV는 기존 저장 명령을 쓰고, 식처럼 보이는 칸 앞에 따옴표를 붙인다. xlsx는 이미 있는 zip으로 글자 칸만 있는 시트 한 장을 만든다. 경로는 화면으로 넘기지 않고, 고른 파일 번호로만 쓴다. 메인 창만 받는다. 타이머 바탕은 살구색, 스톱워치 바탕은 민트색이고 어두운 스킨은 같은 색을 어둡게 둔다. 새 패키지 없음. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 시스템 글꼴이며 OFL이 아니다.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
구간 메모를 남기는 초시계와 표 계산 프로그램

Difference:
학교 업무 패널 안에서만 구간과 메모를 보고, 고른 파일 밖으로 보내지 않는다. 다른 시계의 화면 배치를 따르지 않는다.

PATENT_REVIEW:
경과 시각과 짧은 메모를 표로 저장하는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 검색 아래 바로가기와 화면 캡처 뒤 작업 고르기

Purpose:
검색창 아래 칸의 순서와 표시를 이 PC에서 고치고, 화면 캡처로 자른 그림이 있으면 이미 있는 작업 고르기를 연다.

Design source:
이 저장소의 홈 바로가기 줄, 설정 저장, 사진 작업 고르기, 파일 번호 등록. 다른 런처의 바로가기 편집 화면과 캡처 도구 코드는 보지 않음. 특허 청구항 원문은 보지 않음.

Implementation:
기본 칸은 사이트·프로그램·폴더·단축키·컴퓨터도구다. 업무도구를 넣을 수 있고, 빼서 비우면 기본 다섯으로 돌아간다. 순서는 settings.json에만 남고 검색 중에는 줄을 숨긴다. 화면 캡처는 메인 창에서만 자르기 도구를 연다. 그 다음 약 48초 동안 클립보드 순서가 바뀌고 PNG 또는 24·32비트 무압축 그림이 있을 때만 앱 데이터 PNG로 덮어 쓴다. 한 변 8000, 원본 24MB, PNG 8MB를 넘기면 버린다. 화면에는 읽기 번호와 이름만 가고 경로는 가지 않는다. 이전 클립보드 그림은 보지 않는다. 글자 추출은 하지 않는다. 스톱워치 메모 칸은 1번째와 같은 줄에 둔다. 새 패키지 없음. png와 zip은 이미 있는 꾸러미다. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 시스템 글꼴(Segoe UI Variable, Segoe UI, 맑은 고딕)이며 OFL이 아니다.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
바로가기 줄을 고치는 런처와 화면을 자른 뒤 그림 도구를 여는 프로그램

Difference:
학교 업무 패널의 기존 칸과 기존 작업 고르기만 잇는다. 다른 제품의 화면 배치와 캡처 형식을 따르지 않는다. 그림에서 글자를 읽지 않는다.

PATENT_REVIEW:
자른 그림을 이 PC에만 두고 기존 작업 고르기로 넘기는 구성과, 홈 바로가기 줄의 순서 저장이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 스톱워치 구간 이름과 바로가기 점 세 개

Purpose:
구간 줄의 1번째 글자를 그 자리에서 고치고, 검색 아래 바로가기 편집은 세로 점 세 개로 연다.

Design source:
이 저장소의 스톱워치 구간 줄과 홈 바로가기 편집 목록. 다른 시계와 런처의 화면은 보지 않음. 특허 청구항 원문은 보지 않음.

Implementation:
이름은 60자까지고 비우면 화면의 N번째를 쓴다. 메모 칸은 같은 줄에 둔다. 저장 표의 순서 칸은 그 이름이다. 식처럼 보이는 글자는 기존 CSV 가드를 쓴다. 점 세 개는 기존 순서·빼기·넣기 목록만 연다. 이 PC 저장만 하고 서버로 보내지 않는다. 새 패키지 없음. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 시스템 글꼴(Segoe UI Variable, Segoe UI, 맑은 고딕)이며 OFL이 아니다.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
구간 이름을 적는 초시계와 점 세 개로 메뉴를 여는 화면

Difference:
학교 업무 패널의 기존 구간 줄과 기존 바로가기 목록만 고친다. 다른 시계의 화면 배치를 따르지 않는다.

PATENT_REVIEW:
구간 이름과 메모를 같은 줄에서 표로 남기는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 검색 아래 바로가기를 가로 점으로 접는다

Purpose:
마지막 아이콘 위의 가로 점으로 바로가기 줄을 고치고, 전체 숨기면 점만 남긴다.

Design source:
이 저장소의 홈 바로가기 줄과 설정 저장. 다른 런처의 메뉴 화면은 보지 않음. 특허 청구항 원문은 보지 않음.

Implementation:
점은 보이는 칸의 마지막 아이콘 위에 둔다. 전체 숨기기는 칸 목록을 지우지 않고 표시만 끈다. 전체 보이기는 숨기기 전의 순서를 그대로 연다. 칸을 모두 빼면 기본 다섯으로 돌아간다. 값은 settings.json에만 남고 검색 중에는 점까지 숨긴다. 새 패키지 없음. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 시스템 글꼴(Segoe UI Variable, Segoe UI, 맑은 고딕)이며 OFL이 아니다.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
아이콘 줄을 접는 런처

Difference:
학교 업무 패널의 기존 바로가기 칸만 접는다. 다른 제품의 메뉴 배치를 따르지 않는다.

PATENT_REVIEW:
홈 바로가기 줄의 표시 여부를 이 PC에만 저장하는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 화면 글꼴을 이 PC의 Windows 글꼴로 고른다

Purpose:
설치본에 글꼴 파일을 넣지 않고, 이 PC의 Windows 기본 글꼴을 쓰며, 설정의 보기에서 설치된 글꼴 이름만 고르게 한다.

Design source:
이 저장소의 설정 저장과 패널 글꼴 변수. Windows 글꼴 목록 API의 공개 설명만 보았다. 다른 제품의 글꼴 화면은 보지 않음. 특허 청구항 원문은 보지 않음. OFL 글꼴 파일을 넣지 않음. 화면 기본 글꼴은 특정 OFL 글꼴이 아니다.

Implementation:
기본값은 비어 있고, 그때는 Windows가 창에 쓰는 글꼴을 쓴다. 목록은 메인 창만 묻고, 글꼴 이름만 160개까지 돌려준다. 파일과 경로는 화면에 넘기지 않는다. 고른 이름은 이 PC 설정에만 남고, 패널과 메모 창에 적용된다. 목록에 없는 이름은 다시 Windows 기본 글꼴로 돌린다. 사진에 올리는 글자는 이 목록과 따로이며 글꼴 파일을 넣지 않는다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
설치한 글꼴 이름을 고르는 설정 화면

Difference:
이 패널의 화면 글자만 바꾼다. 글꼴 파일을 배포하지 않고, 사진에 새기는 글자는 그대로 둔다.

PATENT_REVIEW:
이 PC에 설치된 글꼴 이름을 패널 글자에 적용하는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음. OFL은 저작권 라이선스이며 특허를 허용한다는 뜻이 아니다.

---

Feature: 추가 메모창마다 옅은 배경을 둔다

Purpose:
+ 추가로 연 메모 2·3·4·5가 서로 다른 옅은 배경으로 보이게 한다. 홈 메모와 크게 보기는 지금 색을 유지한다.

Design source:
이 저장소의 메모창과 타이머·스톱워치에 이미 있는 옅은 배경. 다른 메모 제품의 색과 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
창 제목이 메모 2·3·4·5일 때만 그 번호의 배경을 쓴다. 그 외 제목은 지금 색이다. 색은 이 저장소의 스타일에만 둔다. 메모 내용은 바꾸지 않는다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
메모마다 색이 다른 메모 창

Difference:
이 패널의 추가 메모 네 창만 번호를 정해 옅은 배경을 둔다. 다른 제품의 색 배치를 따르지 않는다.

PATENT_REVIEW:
추가 메모창의 번호에 옅은 배경을 붙이는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 홈 아래 추가 메모 목록을 한 줄로 접는다

Purpose:
메모 2~5 제목을 한 줄에 두고, 가로 점으로 미리보기와 빼기를 펼친다.

Design source:
이 저장소의 추가 메모 목록과 검색 아래 바로가기의 가로 점. 다른 메모 제품의 목록 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
메모가 있으면 제목만 한 줄로 왼쪽부터 붙는다. 각 제목은 글자 너비만큼만 차지하고 남은 칸으로 늘어나지 않는다. 오른쪽 가로 점을 누르면 미리보기와 빼기가 나오고, 다시 누르면 한 줄로 돌아간다. 접힘은 그 화면에만 남고 설정에 저장하지 않는다. 제목을 누르면 그 메모창을 연다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
메모 목록을 접는 화면

Difference:
이 패널 홈 아래의 추가 메모 네 칸만 접는다. 다른 제품의 목록 배치를 따르지 않는다.

PATENT_REVIEW:
추가 메모 목록의 접힘을 그 화면에만 두는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 추가 메모창 안내를 한 줄로 줄인다

Purpose:
추가 메모창에는 「글이 없으면 목록에서 빠집니다.」만 보여 준다.

Design source:
이 저장소의 추가 메모창 안내. 다른 제품의 안내 문장은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
창에 보이던 제목 줄 이동 문장과 닫으면 글이 남는다는 문장을 뺐다. 빈 메모가 목록에서 빠지는 동작은 그대로다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음

Difference:
안내 문장만 줄였다. 저장과 자리 맞춤은 바꾸지 않는다.

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 소개 페이지에 설치 파일 받은 횟수를 보여 준다

Purpose:
GitHub 릴리스에 이미 쌓인 설치 파일 받은 횟수를 소개 첫 화면에 보여 준다.

Design source:
이 저장소의 소개 사이트 Worker와 GitHub 공개 릴리스 목록의 파일별 횟수 칸. 다른 소개 사이트의 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
Worker가 `x64-setup.exe`로 끝나는 파일의 횟수만 더한다. 합계는 기존 D1에 6시간 동안 남긴다. 페이지는 그 숫자만 읽는다. 설치 단추는 GitHub 주소 그대로다. 토큰은 두지 않는다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
저장소 릴리스의 받은 횟수를 보여 주는 안내 페이지

Difference:
이 안내 페이지의 설치 파일 횟수만 보여 준다. 다른 제품의 통계 화면을 따르지 않는다.

PATENT_REVIEW:
공개 릴리스의 설치 파일 횟수를 안내 페이지에 보여 주는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 의견 이름을 순서대로 붙이고 관리 화면에서 글을 지운다

Purpose:
의견은 글만 남기고, 이름은 사용자1부터 이어 간다. 관리 화면에서 숨긴 글을 보고 지울 수 있다.

Design source:
이 저장소의 의견 Worker와 관리 화면. 다른 게시판의 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
브라우저가 보낸 이름은 저장하지 않는다. 서버가 기존 사용자 번호의 다음 번호를 고르고, 지운 번호는 다시 쓰지 않는다. 삭제는 관리 화면의 열쇠가 맞을 때만 그 글 한 건을 지운다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
글마다 이름을 붙여 지울 수 있는 의견 화면

Difference:
이 사이트의 의견 글만 번호를 붙이고, 관리 화면에서만 지운다. 다른 게시판의 화면을 따르지 않는다.

PATENT_REVIEW:
의견 글에 이어지는 번호를 붙이고 관리 화면에서 지우는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 사이트 하단에 방문 횟수를 보여 준다

Purpose:
소개 사이트 하단에 전체, 오늘, 해외에서 화면을 연 횟수를 보여 준다.

Design source:
이 저장소의 사이트 하단과 Worker. 다른 사이트의 방문 통계 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
글자 없는 화면을 브라우저로 열 때만 기존 D1의 숫자 세 칸을 늘린다. 오늘 방문은 한국 시간 자정 이후의 국내와 해외를 합친다. 해외방문은 한국이 아닌 곳의 누적이다. 접속 주소는 저장하지 않는다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
안내 페이지 하단에 방문 횟수를 보여 주는 사이트

Difference:
이 사이트의 화면을 연 횟수만 보여 준다. 다른 통계 화면을 따르지 않는다.

PATENT_REVIEW:
화면을 연 횟수를 하단 세 칸으로 보여 주는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 의견 안내 문장을 고치고 방문 횟수를 맨 아래로 옮긴다

Purpose:
의견에 보이는 안내를 고치고, 방문 횟수를 라이선스 링크 아래에 둔다.

Design source:
이 저장소의 의견 화면과 바닥글. 다른 사이트의 문구는 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
안내 문장만 바꾸고, 방문 횟수 줄의 자리만 라이선스 링크 아래로 옮긴다. 세는 방식은 그대로다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음

Difference:
이 사이트의 문장과 줄 자리만 바꾼다.

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 런처 맨 아래에서 의견 입력칸을 연다

Purpose:
런처 홈 맨 아래 개선의견을 누르면 소개 사이트의 의견 입력칸이 열린다.

Design source:
이 저장소의 홈 하단과 소개 사이트 의견 폼. 다른 런처의 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
홈 맨 아래 단추가 브라우저로 `#opinion` 주소를 연다. 사이트는 그 입력칸까지 내려간다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
프로그램 하단에서 의견 페이지를 여는 안내

Difference:
이 런처의 홈 하단만 이 사이트의 의견 입력칸을 연다.

PATENT_REVIEW:
홈 하단에서 의견 입력칸을 여는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 방문 수를 브라우저 날짜로 하루 1회 센다

Purpose:
같은 컴퓨터의 같은 브라우저에서는 서울 날짜 기준 하루 1회만 방문 수를 올린다. 사무실 게이트웨이로 묶지 않는다.

Design source:
이 저장소의 사이트 하단과 Worker. 다른 사이트의 방문 통계는 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
화면이 열릴 때 이 사이트만 날짜 쿠키를 본다. 오늘 날짜가 아니면 기존 숫자 세 칸을 한 번 올리고, 쿠키에는 서울 날짜만 남긴다. 접속 주소는 저장하지 않는다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
안내 페이지 하단에 방문 수를 보여 주는 사이트

Difference:
이 사이트는 브라우저에 남은 날짜만 보고, 공용 주소로는 세지 않는다.

PATENT_REVIEW:
브라우저 날짜로 하루 1회 방문 수를 세는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 준비됨 뒤에 개선의견을 둔다

Purpose:
홈 맨 아래 준비됨과 개선의견을 같은 줄에 둔다.

Design source:
이 저장소의 홈 하단. 다른 런처의 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
준비됨 문장 뒤에 같은 단추를 둔다. 여는 주소는 그대로다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음

Difference:
이 런처의 상태 줄 자리만 바꾼다.

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 업그레이드 파일을 설치 폴더에 받아 설치 창을 연다

Purpose:
이미 설치된 런처에서 업그레이드 파일을 다운로드 폴더가 아니라 현재 설치 폴더에 저장하고 설치 창을 연다.

Design source:
이 저장소의 새 버전 안내와 기존 HTTPS 읽기. 다른 업데이트 프로그램은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
버전 태그와 파일 이름을 이 저장소 규칙으로만 만든다. 첫 주소는 github.com의 그 파일이고, 다음 주소는 release-assets.githubusercontent.com 한 번만 허용한다. 저장 위치는 실행 중인 프로그램의 폴더다. 설치 창을 연 뒤 런처를 닫는다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
설치 폴더에 새 설치 파일을 받아 교체하는 프로그램

Difference:
이 런처의 설치 폴더와 정해진 릴리스 파일만 사용한다. 다른 주소는 받지 않는다.

PATENT_REVIEW:
설치 폴더에 정해진 업그레이드 파일을 받아 설치 창을 여는 구성이다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 이 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 처음 화면 단추와 바로가기 점의 자리를 바꾼다

Purpose:
안쪽 화면의 처음 화면을 스킨 색으로 보이게 하고, 검색 아래 바로가기 점을 업무도구 오른쪽에 세로로 둔다.

Design source:
이 저장소의 홈 바로가기 줄과 스킨 색. 다른 런처의 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
처음 화면만 스킨의 강조색과 굵은 글자를 쓴다. 점은 업무도구가 있으면 그 아이콘 오른쪽, 없으면 마지막 아이콘 오른쪽에 세로로 둔다. 여는 목록은 그대로다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음

Difference:
이 런처의 단추 색과 점 자리만 바꾼다.

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: 날짜와 버전 기록을 색인으로 가리킨다

Purpose:
이미 있는 PRD, PLAN, 버전 한 줄을 한 문서에서 찾게 한다.

Design source:
이 저장소의 PRD, PLAN, releases 목록. 다른 제품의 변경 기록 화면은 보지 않음. 특허 청구항 원문은 보지 않음. 글꼴 파일을 넣지 않음.

Implementation:
색인만 추가하고 버전별 문장을 다시 적지 않는다. 소스와 패키지는 바꾸지 않는다. 새 패키지 없음.

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음

Difference:
이 저장소의 기존 문서만 가리킨다.

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음.

---

Feature: Excel merge (vertical join of same-form xlsx files)

Purpose:
같은 양식으로 받은 여러 엑셀 파일을 새 파일 한 개로 이어 붙이기 위함

Design source:
내부 요구사항. 공개 표준 ECMA-376 / ISO 29500 (Office Open XML) 문서. 설계는 docs/excel-merge-design-2026-11-23.md

Implementation:
`zip`과 `quick-xml`로 xlsx를 직접 읽고 최소 OOXML로 직접 쓴다. 첫 시트의 헤더 이름으로 열을 맞춰 세로로 잇는다. 수식은 저장된 캐시값만 읽고 계산하지 않는다. 쓸 때 `= + - @`로 시작하는 글자는 문자열 셀로 둔다. 원본은 읽기 전용이며 결과는 첫 파일 옆에 새 이름으로 만든다(기존 PDF 합치기와 같은 방식). 이미 있는 파일은 덮어쓰지 않고 번호를 붙이며, 시스템 폴더에는 저장하지 않는다. zip 엔트리 수·해제 크기·파일 수·행·열에 상한을 둔다. 매크로·외부 링크·`.xls`는 다루지 않는다. 경로는 path_grant의 id로만 주고받는다. 새 라이브러리 없음

External code:
없음. 외부 코드·예제·테스트 파일을 복사하지 않음. 테스트 xlsx는 코드로 직접 만든다

Potential similar products:
엑셀 파일 합치기 도구, 스프레드시트 취합 애드인

Difference:
다른 제품의 화면·용어·구성을 따르지 않는다. 업무 용어(통합, 취합)를 직접 정했다. 원본 변경·매크로 실행·외부 전송이 없다

PATENT_REVIEW:
여러 표를 헤더 이름으로 맞춰 잇는 일반 데이터 처리와 공개 파일 형식 구현. OOXML은 공개 표준이며 구현 약속은 제공되나 이 기록은 그에 기대어 비침해를 주장하지 않는다. 청구항 대조 없음. 특허 비침해를 보장하지 않음

---

Feature: 엑셀만 여러 개일 때 통합 화면, 검색 안내 교대, 빈 공지 문장, 웹 미리보기 설치 안내 숨김

Purpose:
같은 양식 파일을 바로 합치게 하고, 빈 검색창과 빈 공지가 할 일을 알려 주게 하며, 설치본이 아닌 웹 미리보기에는 설치 파일 안내를 띄우지 않기 위함

Design source:
이 저장소의 PDF 두 개 이상 열기, 기존 검색창 안내, 기존 공지 빈 칸, 기존 버전 확인

Implementation:
xlsx·csv만 두 개 이상이면 이미 있는 엑셀 통합 화면에 그 파일 번호를 넘긴다. 다른 파일과 섞이거나 한 개면 기존 작업 고르기를 유지한다. 검색창이 비어 있으면 5초마다 안내 두 문장을 바꾼다. 글자를 치면 안내 타이머를 멈춘다. 공지가 없으면 등록과 팩 저장을 두 줄로 보여 준다. 설치한 프로그램이 아닐 때는 버전 확인을 호출하지 않고 설치 안내를 그리지 않는다. 새 패키지 없음. 글꼴 파일 없음. 화면 글꼴은 기존 Windows 시스템 글꼴

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
검색창 안내가 바뀌는 입력칸, 파일 놓기 뒤 도구 열기

Difference:
이 저장소의 기존 화면과 파일 번호만 쓴다. 외부 화면·문구·순서를 가져오지 않음

PATENT_REVIEW:
파일 개수로 이미 있는 화면을 여는 분기, 안내 문장 교대, 설치본 여부 확인. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 엑셀 병합 (키 열로 빈 칸에 다른 파일 값 넣기)

Purpose:
같은 키를 가진 줄의 빈 칸에, 다른 엑셀에서 고른 열 값을 넣어 새 파일로 남기기 위함

Design source:
내부 요구. 공개 표준 ECMA-376. 이 저장소의 엑셀 통합 읽기·저장

Implementation:
이미 있는 `excel_merge.rs` 읽기와 새 xlsx 저장을 다시 쓴다. 기준 파일의 키 열과 같은 글자(공백을 하나로 줄이고 영문 대소문자는 무시)를 다른 파일에서 찾고, 고른 열의 빈 칸에만 값을 넣는다. 이미 있는 값은 그대로 둔다. 미리보기는 40줄까지만 화면에 주고, 셀 내용과 경로는 오류 문구에 넣지 않는다. 원본은 읽기만 하고, 결과는 첫 파일 옆에 새 이름으로 만들며 덮어쓰지 않는다. 경로는 path_grant 번호만 주고받는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음. 외부 코드·예제·테스트 파일을 복사하지 않음. 테스트 표는 코드로 직접 만든다

Potential similar products:
표에서 키로 칸을 채우는 사무용 시트 기능

Difference:
이 저장소의 화면 문구와 열 고르기만 쓴다. 다른 제품의 화면·이름·처리 순서를 가져오지 않음. 매크로를 실행하지 않고, 원본을 바꾸지 않으며, 값을 밖으로 보내지 않음

PATENT_REVIEW:
키 열로 줄을 맞추고 고른 열의 빈 칸에 값을 넣는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: PDF 글자를 엑셀 표로 저장

Purpose:
글자가 있는 PDF를 줄과 칸으로 읽어 새 엑셀로 남기고, 값 채우기에서는 그 표를 추가 파일로만 쓰기 위함

Design source:
내부 요구. 이 저장소의 lopdf 글자 읽기와 엑셀 저장

Implementation:
이미 있는 lopdf로 글자 위치와 글자를 읽는다. 같은 높이의 글자는 한 줄로 두고, 가로로 떨어진 글자는 다른 칸으로 둔다. 한 조각 안의 탭이나 띄어쓰기가 두 칸 이상인 곳도 칸으로 나눈다. 암호 PDF와 글자가 없는 PDF는 거절한다. 읽은 글자 중 깨진 글자가 한글·영문·숫자와 자주 쓰는 문장부호보다 많으면 엑셀로 저장하지 않는다. PDF 하나만 놓아도 엑셀로 저장 화면에 그 파일을 넘긴다. 저장은 이미 있는 새 xlsx 쓰기이고, 글자 셀이라 식처럼 보여도 수식이 되지 않는다. 원본은 읽기만 하고, 결과는 PDF 옆에 새 파일이며 덮어쓰지 않는다. 값 채우기의 기준 파일은 xlsx 또는 csv만 허용한다. 경로는 path_grant 번호만 주고받는다. 오류에는 경로와 본문을 넣지 않는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음. lopdf 0.45.0은 기존 의존이며 예제 코드를 복사하지 않음

Potential similar products:
PDF 글자를 표로 옮기는 일반 도구

Difference:
이 저장소의 화면과 파일 번호만 쓴다. 선으로만 그린 표는 복원하지 않고, 스캔 문서는 읽지 않으며, 원본을 바꾸지 않는다

PATENT_REVIEW:
PDF 글자의 가로·세로 위치로 칸을 맞춰 새 엑셀로 쓰고, 그 표를 키 열의 빈 칸 채우기에 더하는 구성은 특허 검토가 필요할 수 있다. 깨진 글자 개수로 저장을 막는 구성도 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음


---

Feature: 엑셀 취합의 제목 줄 찾기와 파일별 결과

Purpose:
다른 파일의 제목 줄이 맨 위가 아니어도 취합하고, 합친 뒤에 파일마다 어떻게 됐는지 보여 주기 위함

Design source:
사용자가 보여 준 개인 제작 엑셀 취합 매크로(.xlsm, 제작자는 교육지원청 직원이라고 적혀 있고 이용 조건 표기는 없음)의 동작 방식 중 두 가지 아이디어. 하나는 첫 표의 제목들이 모두 있는 줄을 찾아 그 아래를 데이터로 보는 것이고, 다른 하나는 파일마다 성공·실패와 붙은 줄 범위를 남기는 것이다. 둘 다 취합 도구에서 흔한 기능 개념이다

Implementation:
이 저장소의 excel_merge.rs에 새로 썼다. 첫 파일의 첫 내용 줄을 기준 제목으로 두고, 다른 파일은 앞쪽 60줄에서 기준 제목을 모두 가진 줄을 찾아 그 아래를 읽는다. 찾지 못하면 이전처럼 첫 내용 줄을 제목으로 쓴다. 파일마다 제목 줄 번호, 합친 줄 수, 결과 파일의 줄 범위, 담지 못한 열 수, 사유를 돌려주고 합치기 결과 화면에 보여 준다. 합치기 전 목록 미리보기도 같은 규칙으로 계산한다. 새 라이브러리 없음

External code:
없음. 매크로의 VBA 소스는 읽었으나 옮기지 않았고, 변수 이름·시트 이름·열 이름·설명서 문구·화면 구성을 쓰지 않았다. 매크로 파일은 저장소와 설치 파일에 넣지 않았다. 구현은 위 동작 설명만으로 Rust로 따로 썼다

Potential similar products:
엑셀 파일 취합 매크로와 도구 일반

Difference:
이 저장소의 용어와 화면만 쓴다. 매크로를 실행하지 않고, 원본 파일을 바꾸지 않으며, 결과는 새 xlsx로만 저장한다. 안 맞는 열이 있어도 파일 전체를 버리지 않고 맞는 열만 담는다. 결과 표는 화면에만 보여 주고 엑셀 시트로 쓰지 않는다

PATENT_REVIEW:
제목 줄을 찾아 열을 맞추고 파일별 결과를 남기는 구성은 흔한 방식이라 특허 검토 대상으로 보지는 않았다. 검증된 청구항 원문은 보지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 값 채우기에서 고른 줄과 칸만 읽기

Purpose:
제목 줄이 여러 개인 xlsx·csv·PDF에서도, 사용자가 고른 칸과 줄의 값만 빈 칸 채우기에 쓰기 위함

Design source:
내부 요구. 이 저장소의 값 채우기와 표 읽기

Implementation:
이미 있는 `read_slot`으로 읽은 표에서, 화면에는 앞 12줄·12칸만 준다. 사용자가 칸 번호와 줄 번호를 비워 두면 지금처럼 첫 줄을 제목으로 보고 제목 글자로 열을 찾는다. 번호를 주면 그 칸과 그 줄 구간만 키와 값으로 쓴다. 번호는 0부터 저장하고 화면에는 1을 더해 보여 준다. 구간 밖 칸은 거절하고, 오류와 노트에는 칸 내용과 경로를 넣지 않는다. PDF 칸 나누기와 학교명 비교는 기존 함수를 그대로 쓴다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음. 외부 코드·예제·테스트 파일을 복사하지 않음. 테스트 표는 코드로 직접 만든다

Potential similar products:
표에서 범위를 지정해 칸을 채우는 사무용 시트 기능

Difference:
이 저장소의 화면 문구와 번호만 쓴다. 다른 제품의 정렬 창, 선택 문구, 열 문자를 가져오지 않음. 원본을 바꾸지 않고, 값을 밖으로 보내지 않음

PATENT_REVIEW:
이미 있던 키 열 빈 칸 채우기와 PDF 글자 위치 칸 나누기는 이전 항목과 같이 특허 검토가 필요할 수 있다. 이번에 더한 것은 사용자가 고른 줄 번호와 칸 번호로 그 표의 구간을 읽는 것이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 청구항 문장을 옮기지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 업데이트 받기 단추 글자

Purpose:
런처 하단에서 최신 설치 파일을 받는 동안 같은 단추를 다시 누르지 않게 하기 위함

Design source:
내부 요구. 이 저장소의 기존 업데이트 안내 단추

Implementation:
받기가 시작되면 단추 글자를 다운로드 중입니다로 바꾸고 그 단추를 끈다. 받기에 실패하면 원래 글자로 되돌린다. 성공하면 글자를 유지한다. 설치 파일 주소와 저장 위치는 기존 명령을 그대로 쓴다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
받기가 진행 중임을 단추 글자로 보여 주는 일반 화면

Difference:
이 저장소의 기존 안내 문구와 단추만 쓴다. 다른 제품의 진행 창을 가져오지 않음

PATENT_REVIEW:
단추 글자를 바꾸고 다시 누르지 못하게 하는 표시이다. 새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 창 앞에 고정

Purpose:
강의 창이나 파일 탐색기처럼 이 PC에 열려 있는 창을 골라 다른 창보다 앞에 두기 위함

Design source:
내부 요구. docs/superpowers/specs/2026-11-25-window-pin-design.md

Implementation:
독립 구현. Windows 공개 API(EnumWindows, SetWindowPos의 HWND_TOPMOST, DwmGetWindowAttribute 등)로 창 목록을 읽고 항상 위 값만 바꾼다. 화면에는 임의 id, 창 제목, 프로그램 이름, 아이콘만 넘기고 저장하지 않는다. 런처가 고정한 창은 종료할 때 해제한다. 새 라이브러리 없음. 기존 windows crate의 Win32_Graphics_Dwm 기능만 켬

External code:
없음

Potential similar products:
창을 항상 위로 두는 유틸리티 일반 (예: PowerToys의 Always On Top). 그 제품의 코드와 화면은 보지 않았다

Difference:
별도 프로그램이나 상주 단축키가 아니라 업무 런처의 컴퓨터도구 안에서 목록으로 고르고 해제한다

PATENT_REVIEW:
운영체제가 제공하는 항상 위 설정을 목록에서 켜고 끄는 일반 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 떠 있는 창의 고정 글자

Purpose:
창 앞에 고정 화면에서, 지금 떠 있는 창을 목록 밖에서도 고를 수 있게 하기 위함

Design source:
내부 요구. 이 저장소의 기존 창 앞에 고정 목록

Implementation:
독립 구현. 최소화되지 않은 창의 화면 위치만 읽고, 그 안쪽에 이 프로그램의 작은 단추 창을 둔다. 글자는 고정 또는 해제뿐이다. 누르면 기존 항상 위 변경을 그대로 부른다. 다른 프로그램으로 입력하지 않고, 그 창의 내용을 읽거나 그리지 않는다. 이 화면을 떠나거나 패널을 닫거나 프로세스가 끝날 때 단추 창을 없앤다. 메인 창만 명령을 받는다. 새 라이브러리 없음. 글꼴 파일 없음. 단추 글자는 Windows 기본 글꼴이다

External code:
없음

Potential similar products:
창을 항상 위로 두는 유틸리티 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
다른 프로그램 창에 표시를 그리지 않고, 이 런처가 연 화면 동안만 자기 단추 창으로 고른다

PATENT_REVIEW:
다른 창의 화면 위치 위에 자기 단추 창을 두고, 그 누름으로 항상 위 값을 바꾸는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 고정 글자의 주황색과 따라가기

Purpose:
떠 있는 창의 고정 글자를 알아보기 쉽게 하고, 창을 옮겨도 그 글자가 창 안쪽에 있게 하기 위함

Design source:
내부 요구. 이 저장소의 기존 고정 글자 창

Implementation:
독립 구현. 단추 창을 직접 주황색으로 칠하고 글자는 Windows 기본 글꼴로 둔다. 이 화면이 열려 있는 동안만 대상 창의 화면 위치를 다시 읽어, 자리가 바뀐 글자 창만 옮긴다. 화면을 떠나면 따라가기를 멈춘다. 다른 프로그램으로 입력하지 않고 창 내용을 읽지 않는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
창을 항상 위로 두는 유틸리티 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
다른 프로그램 창에 색을 칠하지 않고, 이 런처의 단추 창만 주황색으로 두고 그 화면이 열려 있는 동안만 위치를 맞춘다

PATENT_REVIEW:
자기 단추 창의 색과, 다른 창의 화면 위치에 그 단추를 다시 두는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 해제 글자의 파랑 배경

Purpose:
고정과 해제를 색으로 구분하기 위함

Design source:
내부 요구. 이 저장소의 기존 고정 글자 창

Implementation:
글자가 해제일 때만 배경을 RGB(80, 160, 255)로 칠한다. 고정은 기존 RGB(255, 140, 0)이다. 글자는 검은색이고 Windows 기본 글꼴이다. 다른 프로그램 창 안에 그리지 않는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
창을 항상 위로 두는 유틸리티 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 런처의 단추 창만 글자에 따라 주황 또는 파랑으로 칠한다

PATENT_REVIEW:
자기 단추 창의 색을 글자에 따라 나누는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 고정 글자가 더 자주 따라가기

Purpose:
창을 옮길 때 고정·해제 글자가 끊겨 보이지 않게 하기 위함

Design source:
내부 요구. 이 저장소의 기존 따라가기 타이머

Implementation:
이 화면이 열려 있는 동안 대상 창 위치를 16밀리초마다 읽는다. 좌표가 바뀐 글자만 옮기고, 옮길 때는 맨 앞에 둔다. 화면을 떠나면 멈춘다. 시스템 시계는 바꾸지 않는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
창을 항상 위로 두는 유틸리티 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 런처의 단추 창만 더 자주 맞춘다. 다른 프로그램으로 알림을 받지 않는다

PATENT_REVIEW:
자기 단추 창을 다른 창 위치에 더 자주 두는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 설치 창을 앞에 두기

Purpose:
이미 설치된 런처에서 최신 설치 파일을 받은 뒤, 그 설치 창이 다른 창에 가리지 않게 하기 위함

Design source:
내부 요구. 이 저장소의 기존 설치 파일 실행

Implementation:
설치 파일을 실행한 그 프로세스 번호의 보이는 창만 찾고, 실행 파일 경로가 방금 저장한 설치 파일과 같으면 그 창을 다른 창보다 앞에 둔다. 경로는 화면으로 넘기지 않는다. 최대 3초만 기다리고, 평소 실행 경로에는 반복 확인을 넣지 않는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
설치 마법사를 화면 앞에 두는 일반 설치 프로그램

Difference:
사용자가 고른 다른 프로그램 창이 아니라, 이 런처가 방금 저장하고 실행한 설치 파일만 앞에 둔다

PATENT_REVIEW:
직접 실행한 프로세스의 창을 앞에 두는 일반 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 관리자 도구 사용 잠금

Purpose:
정보화기기검색과 IP사용 검색을 설정 화면에서 켜지 못하게 하기 위함

Design source:
내부 요구. 이 저장소의 기존 관리자 도구 스위치

Implementation:
체크는 꺼 둔 채로 누를 수 없다. 바로 아래에 기능 이름과 개발자 문의 문장을 둔다. 이미 켜 둔 값은 패널을 열 때 끈다. 다시 켜는 명령은 저장하지 않고 거절한다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
설정 항목을 잠그는 일반 화면

Difference:
이 저장소의 기존 고급 설정 칸만 잠그고, 다른 설정은 그대로 둔다

PATENT_REVIEW:
체크를 끄고 안내 문장을 두는 표시이다. 새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 검색창 안내 문장

Purpose:
홈 검색창이 비어 있을 때 강의 창을 앞에 고정할 수 있다는 안내를 보여 주기 위함

Design source:
내부 요구. 이 저장소의 기존 검색창 안내 순환

Implementation:
비어 있는 검색창의 안내 네 문장을 5초마다 바꾼다. 셋째는 컴퓨터도구 메뉴를 이용하여 강의 창을 맨 앞에 고정해보세요.이고, 넷째는 단축키 메뉴를 이용하여 화면을 캡쳐하고 편집해보세요.이다. 글자색은 기존 안내와 같은 회색이다. 글자를 치면 안내는 숨는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
입력칸이 비어 있을 때 짧은 안내를 바꾸는 일반 화면

Difference:
이 저장소의 기존 검색창 안내 목록에 문장 하나만 더한다

PATENT_REVIEW:
안내 문장을 바꾸는 표시이다. 새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 소개 사이트 주요 기능 문구

Purpose:
안내 첫 화면의 기능 목록 제목과 앞쪽 항목을 지금 앱에 맞게 보여 주기 위함

Design source:
내부 요구. 이 저장소의 기존 소개 페이지 목록

Implementation:
제목을 주요 기능으로 바꾼다. 강의 창 고정, 엑셀 취합·값 채우기, PDF, 사진, 타이머를 목록 맨 앞에 둔다. 나머지 항목은 그대로다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
제품 소개 페이지의 기능 목록 일반

Difference:
이 저장소의 기존 목록 문장만 앞에 더한다

PATENT_REVIEW:
소개 문장을 나열하는 표시이다. 새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 검색 줄의 시스템 아이콘

Purpose:
홈 검색과 이 PC 폴더 찾기, 내 문서 검색에서 파일·폴더·실행 파일 이름 앞에 이 PC가 보여 주는 아이콘을 두기 위함

Design source:
내부 요구. 이 저장소의 기존 `shell_icon::png_data_url`과 검색 결과 카드

Implementation:
검색으로 이미 찾은 로컬 경로에서만 그림을 만든다. 폴더와 일반 파일은 확장자 그림을 한 번만 만들고, 실행 파일·바로가기·ico·dll은 그 파일의 셸 그림이다. 네트워크 경로와 1024자를 넘는 경로는 만들지 않는다. 화면에는 PNG 데이터만 가고 경로는 가지 않는다. 그림은 디스크에 쓰지 않는다. 실패하면 기존 청록·옅은 아이콘을 둔다. 새 라이브러리 없음. 글꼴 파일 없음. Windows `SHGetFileInfoW`만 사용한다.

External code:
없음

Potential similar products:
탐색기 목록의 파일 아이콘

Difference:
이 저장소의 검색 줄에만 붙인다. 아이콘 파일을 저장소에 넣지 않고, 사이트에서 로고를 받지 않는다.

PATENT_REVIEW:
검색 줄 앞에 셸 아이콘을 두는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 고정 창 옆의 새 창

Purpose:
런처가 앞에 고정한 창이 있을 때, 새로 뜨는 일반 창이 그 뒤에 가리지 않게 하기 위함

Design source:
내부 요구. 이 저장소의 기존 창 앞에 고정

Implementation:
독립 구현. 고정이 남아 있는 동안만 최상위 창 목록을 약 0.4초마다 읽는다. 고정 뒤에 이미 있던 창은 옮기지 않는다. 새로 보이고 제목이 있는 일반 창이 고정 창과 겹치면, 같은 모니터 작업 영역에서 왼쪽·오른쪽·위·아래 빈 칸 중 창 크기를 유지할 수 있는 옆 칸을 고르고, 없으면 더 넓은 칸에 맞춰 줄여 한 번만 옮긴다. 빈 칸이 320×240보다 좁거나 새 창이 최대화면이거나 응답이 없으면 그대로 둔다. 런처 자신의 창, 도구 창, 소유 창, 고정 창 자신은 건너뛴다. 창 제목과 경로는 저장하거나 밖으로 보내지 않는다. 초점과 앞뒤 순서는 바꾸지 않는다. 고정을 모두 풀거나 런처가 끝나면 살펴보기를 멈춘다. 다른 프로세스에 코드를 넣지 않는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
창을 항상 위로 두는 유틸리티 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
고정한 창은 그대로 두고, 그 뒤에 겹쳐 뜨는 새 일반 창만 빈 칸으로 한 번 옮긴다

PATENT_REVIEW:
항상 위인 창과 겹친 새 창을 같은 화면의 빈 칸으로 옮기는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 타이머 초과 시간 표시

Purpose:
맞춘 시간이 지난 뒤에도 지난 시간을 이어서 보여 주기 위함

Design source:
내부 요구. 이 저장소의 기존 카운트다운(종료 시각과 지금 시각의 차이)

Implementation:
선택은 기본으로 꺼져 있고 이 PC의 timers.json에만 남는다. 켜면 종료 시각을 지우지 않고, 차이가 음수이면 화면에는 더하기와 지난 시간을 올린다. 0이 되는 순간 소리와 패널 열기는 한 번이다. 그때 시계 칸과 숫자만 장미색이고, 화면 전체와 스톱워치 색은 그대로다. 끄면 0에서 멈춘다. 새 라이브러리 없음. 글꼴 파일 없음. 화면 글꼴은 기존 Windows 시스템 글꼴

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
회의 타이머의 초과 표시 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 저장소의 종료 시각 계산만 다시 쓴다. 외부 화면·문구·순서를 가져오지 않음

PATENT_REVIEW:
종료 시각과 현재 시각의 차이를 부호와 함께 보여 주는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 타이머 구간 기록

Purpose:
타이머가 가는 동안 중간 시각과 메모를 남기고, 고른 파일로 저장하기 위함

Design source:
내부 요구. 이 저장소의 기존 스톱워치 구간과 타이머의 종료 시각 계산

Implementation:
가는 동안에만 구간을 남긴다. 값은 시작한 뒤 흐른 시간이고, 초과 시간은 맞춘 시간에 더한다. 이름과 메모, CSV·엑셀 저장은 기존 구간 표와 같은 파일 저장 명령을 쓴다. 기본 파일 이름은 타이머.csv, 타이머.xlsx이다. 구간이 없으면 저장 단추는 꺼진다. 초기화는 맞춘 시간과 초과 시간 표시를 남기고 진행과 구간을 지운다. 이 PC의 timers.json에만 남고 서버로 보내지 않는다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
타이머의 랩 타임 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 저장소의 구간 목록과 종료 시각 계산만 다시 쓴다. 외부 화면·문구·순서를 가져오지 않음

PATENT_REVIEW:
중간 시각과 메모를 표로 남기는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 타이머 0 이후 계속

Purpose:
맞춘 시간이 지나도 확인 상자와 패널 열기 없이 지난 시간을 이어서 보여 주기 위함

Design source:
내부 요구. 이 저장소의 기존 타이머 종료 시각 계산

Implementation:
0이 되면 소리를 한 번 내고 상태는 실행으로 둔다. 패널을 열지 않고 확인 상자를 띄우지 않는다. 화면은 지난 시간을 더하기로 올리고, 그때 시계 칸과 숫자만 장미색이다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
타이머가 0 이후에도 가는 시계 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 저장소의 종료 시각 계산만 다시 쓴다

PATENT_REVIEW:
종료 시각과 현재 시각의 차이를 부호와 색으로 보여 주는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 안내와 사용 방법의 메뉴 이름

Purpose:
소개 페이지 주요 기능과 설정 사용 방법에서 메뉴 이름을 굵게 보이게 하고, 소개 목록에 빠진 기능을 적기 위함

Design source:
내부 요구. 이 저장소의 기존 소개 목록과 설정 사용 방법 문장

Implementation:
소개 목록은 기존 문장에 메뉴 이름을 굵게 두고, 내 문서·PC 점검·할 일·사진 다듬기·검색·다른 PC로 옮기기를 더한 뒤 업무 인수인계와 개인정보 보호를 맨 아래에 둔다. 하지 않는 것은 디스크 전체 검색으로 둔다. 사용 방법은 문장을 유지하고 각 줄에서 메뉴 이름이 처음 나올 때만 굵게 한다. 표시는 strong과 기존 글자색이다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
제품 안내의 굵은 메뉴 이름 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 저장소의 기존 문장만 표시한다

PATENT_REVIEW:
문장 안의 이름을 굵게 하는 표시이다. 새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 타이머 구간 목록의 시계와 지난 시간

Purpose:
타이머 구간 기록에서 누른 순간의 시계와 시작부터 흐른 시간을 나누어 보여 주기 위함

Design source:
내부 요구. 이 저장소의 기존 타이머 종료 시각 계산과 구간 목록

Implementation:
구간을 남길 때 남은 시간을 그 기록에 둔다. 0을 지나면 음수다. 화면과 CSV·엑셀의 첫 시간은 그 값을 큰 시계와 같은 꼴로 보이고, 둘째는 시작한 뒤 흐른 시간을 초 단위로 내린다. 맞춘 시간을 나중에 바꿔도 이미 남긴 시계는 유지된다. 스톱워치 목록은 누적·구간과 백분의 초를 유지한다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
타이머의 구간 시각 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 저장소의 종료 시각과 경과 계산만 구간 기록에 남긴다

PATENT_REVIEW:
남은 시간과 경과를 두 칸으로 보여 주는 표시이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사용 방법 문장 줄이기

Purpose:
설정 사용 방법을 메뉴 이름 중심으로 짧게 보여 주기 위함

Design source:
내부 요구. 이 저장소의 기존 사용 방법 문장

Implementation:
사용 방법 목록만 짧은 문장으로 바꿨다. 메뉴 이름은 굵게 둔다. 그 목록 안의 특허·비침해·라이선스 보장 문장은 뺐다. 마지막에 원본 저작권과 출력 데이터 확인 문장을 두었다. 네트워크·CCTV 검색은 기관 네트워크 관리자용이라고 적었다. 동작은 바꾸지 않았다. 새 라이브러리 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
제품 도움말의 짧은 목록 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 저장소의 기존 메뉴 이름만 짧은 문장으로 적는다

PATENT_REVIEW:
도움말 문장을 줄인 표시이다. 새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 작업 크게 보기와 바로 앞 편집 되돌리기

Purpose:
사진 미리보기를 패널 안에서 더 크게 보고, 방금 한 편집만 되돌리기 위함

Design source:
내부 요구. 이 저장소의 사진 모자이크 영역 기록, PDF 페이지 기록, 미리보기 높이 제한. 외부 화면과 코드는 보지 않음

Implementation:
크게 보기는 별도 창을 열지 않는다. 패널 너비는 유지하고 미리보기 최대 높이만 늘린다. 안내 문단은 한 줄로 접고, 기존 상표·특허 문장은 남긴다. 실행 취소와 다시 실행은 이미 있는 lucide-react 선 아이콘 Undo2, Redo2를 글자와 함께 둔다. 새 그림 파일은 없다. 사진 모자이크는 기존 영역 기록을 사진 아래로 옮긴다. 사진 다듬기는 자르기와 회전만, 글자 넣기는 위치·색·바탕·크기만 메모리에 최대 40칸 둔다. 글 입력과 확대·축소는 기록하지 않는다. PDF 페이지 정리·회전은 순서·회전·빼기를 최대 20칸 둔다. 기록은 좌표와 선택값만 가지고 사진 바이트와 경로는 넣지 않는다. 새 패키지 없음. 글꼴 파일 없음. 화면 글꼴은 기존 Windows 글꼴이며 OFL이 아니다

External code:
없음. GPL 구성 요소를 추가하지 않음. lucide-react는 기존 ISC 의존

Potential similar products:
사진 편집 화면의 크기 전환과 한 단계 되돌리기 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 저장소의 기존 미리보기와 영역 목록만 이어 쓴다. 다른 제품의 단추 그림과 문구를 가져오지 않는다

PATENT_REVIEW:
미리보기 높이를 바꾸고 편집 값 목록에서 마지막 칸을 빼는 화면 조작이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 옆 창을 빼고 런처 안 크게 보기로 되돌림

Purpose:
0.1.266의 사진 별도 창을 취소하고, 바로 앞 동작인 런처 안 미리보기 확대만 남기기 위함

Design source:
이 저장소의 0.1.265 사진 화면. 외부 화면과 코드는 보지 않음

Implementation:
picture-desk 창과 그 명령, 파일 고르기 예외를 제거했다. 사진 다듬기, 글자 넣기, 사진 모자이크, QR코드 넣기는 다시 런처 안에서 크게 보기·작게 보기를 쓴다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 화면을 되돌린 것이다

Difference:
0.1.266에서 연 옆 창은 더 이상 열지 않는다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 크게 보기를 런처와 같은 크기의 창으로 열기

Purpose:
편집 화면 안에서 미리보기 높이를 키우는 작게 보기·크게 보기를 없애고, 지금 미리보기를 메모 크게 보기처럼 별도 창에 보여 주기 위함

Design source:
이 저장소의 메모 창. 창 크기는 런처 창과 같게 하고 빈 쪽에 둔다. 외부 화면과 코드는 보지 않음

Implementation:
사진 다듬기, 글자 넣기, 사진 모자이크, QR코드 넣기의 크게 보기는 지금 캔버스의 PNG만 런처와 같은 크기의 창에 보여 준다. 다시 누르면 그 그림으로 바꾼다. 창을 닫으면 메모리의 그림을 지운다. 편집, 확대, 실행 취소는 런처에 둔다. 작게 보기는 없다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
미리보기를 다른 창에 두는 데스크톱 도구 일반. 그 제품의 코드와 화면은 보지 않았다

Difference:
이 저장소의 메모 창 열기와 사진 캔버스만 이어 쓴다

PATENT_REVIEW:
미리보기 그림을 같은 프로그램의 두 번째 창에 보여주는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 크게 보기 창을 제거

Purpose:
사진 미리보기를 런처 안에만 두기 위함

Design source:
이 저장소의 0.1.268 이전 사진 화면. 외부 화면과 코드는 보지 않음

Implementation:
picture-look 창과 크게 보기 단추를 제거했다. 사진 다듬기, 글자 넣기, 사진 모자이크, QR코드 넣기의 확대·축소와 실행 취소는 런처에 둔다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 창을 뺀 것이다

Difference:
미리보기는 런처 창 안에만 있다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 미리보기 세로

Purpose:
처음 보이는 사진이 런처 가로와 사진 비율에 맞는 세로로 보이게 하기 위함

Design source:
이 저장소의 사진 모자이크 미리보기. 외부 화면과 코드는 보지 않음

Implementation:
미리보기 상자의 320px 높이 제한을 뺐다. 가로를 상자 너비로 두고 세로는 사진 높이 나누기 너비를 곱한다. 저장 화소는 그대로다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 미리보기 크기만 바꿨다

Difference:
미리보기는 런처 창 안에만 있고, 처음 높이는 사진 비율을 따른다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 미리보기를 다시 표시

Purpose:
0.1.270에서 사진이 화면에 안 나오던 것을 고치고, 위 안내를 짧게 하기 위함

Design source:
이 저장소의 사진 모자이크 화면. 외부 화면과 코드는 보지 않음

Implementation:
사진은 열리면 미리보기 칸에 바로 둔다. 가로는 칸의 백분율이고, 세로는 사진 비율이다. 너비를 재기 전에는 캔버스를 만들지 않던 조건을 뺐다. 위 안내는 한 문단이고, 그 화면의 특허 문장은 뺐다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 미리보기만 고쳤다

Difference:
미리보기는 런처 안에 있고, 사진이 열리면 그 칸에 보인다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 영역 가로·세로

Purpose:
고른 가림 영역의 가로와 세로를 따로 바꾸기 위함

Design source:
이 저장소의 사진 모자이크 영역 끌기. 외부 화면과 코드는 보지 않음

Implementation:
고른 영역 테두리 가운데를 끌면 왼쪽·오른쪽은 가로만, 위·아래는 세로만 바뀐다. 모서리는 둘을 함께 바꾼다. 손을 떼면 기존 실행 취소에 한 번 남는다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 영역 기록만 이어 씀

Difference:
영역 좌표만 바꾸고 사진 파일은 손을 떼기 전까지 쓰지 않는다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 미리보기 높이

Purpose:
미리보기 칸을 끌어 더 큰 사진을 보기 위함

Design source:
이 저장소의 사진 모자이크 확대. 외부 화면과 코드는 보지 않음

Implementation:
미리보기 높이를 끌면 그 높이에 맞춰 사진이 커진다. 가로는 사진 비율을 따른다. 저장 화소는 그대로다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 확대 배율만 이어 씀

Difference:
미리보기 표시 크기만 바꾸고 저장 파일 크기는 원본 그대로다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 아래 경계

Purpose:
높이 단추 없이 사진 칸 아래 경계를 끌어 미리보기를 키우기 위함

Design source:
이 저장소의 사진 모자이크 확대. 외부 화면과 코드는 보지 않음

Implementation:
사진 칸 아래 경계를 끌면 그 높이에 맞춰 사진이 커지고, 같은 줄의 아래 메뉴가 내려간다. 가로는 사진 비율을 따른다. 저장 화소는 그대로다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 확대 배율만 이어 씀

Difference:
미리보기 표시 크기만 바꾸고 저장 파일 크기는 원본 그대로다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 미리보기 모서리와 창 크기

Purpose:
사진 다듬기, 글자 넣기, 사진 모자이크에서 미리보기 전체를 모서리로 키우고, 사진이 런처보다 넓어지면 창도 함께 키우기 위함

Design source:
이 저장소의 사진 모자이크 확대와 기존 런처 창 크기. 외부 화면과 코드는 보지 않음

Implementation:
아래 경계는 높이만 맞추고 창은 그대로다. 모서리는 가로와 세로를 같은 비율로 키운다. 사진이 칸보다 넓어지면 그 동안만 창 상한을 화면 작업 영역까지 올리고 창을 키운다. 화면을 나가거나 모서리를 원래 크기 안으로 되돌리면 창은 이전 크기로 돌아가고, 그 임시 크기는 저장하지 않는다. 저장 화소는 그대로다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 확대 배율과 창 크기 저장만 이어 씀

Difference:
미리보기 표시와 그 순간의 창 크기만 바꾸고, 저장 파일 크기와 다음 실행의 창 크기는 그대로다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 글자 넣기 화면 문구

Purpose:
메뉴 이름을 글자 넣기로 맞추고 위 안내를 짧게 하기 위함

Design source:
이 저장소의 글자 넣기 화면. 외부 화면과 코드는 보지 않음

Implementation:
화면 제목과 저장된 업무도구 이름을 글자 넣기로 맞춘다. 위 안내는 두 줄이다. 그 화면의 특허 문장은 뺐다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 화면 문구만 고침

Difference:
표시 문구만 바꾼다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 글자 넣기 여러 글

Purpose:
사진 위를 눌러 글을 여러 곳에 넣고, 아래 입력칸 없이 그 자리에서 고치기 위함

Design source:
이 저장소의 글자 넣기 화면과 미리보기 그리기. 외부 화면과 코드는 보지 않음

Implementation:
글은 최대 12개다. 빈 곳을 누르면 그 자리에 글이 생기고, 있는 글을 누르면 그 글을 고른다. 입력칸은 고른 글 위에만 있다. 끌면 위치만 바뀐다. 글자색·바탕·크기는 고른 글에만 적용된다. 비어 있지 않은 글만 새 PNG에 그린다. 실행 취소는 글을 두거나 옮기거나 색·바탕·크기를 바꿀 때 한 번이고, 글자 한 자는 돌리지 않는다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 글 하나 그리기를 여러 글로 늘림

Difference:
아래 입력칸을 빼고 사진 위 글만 고친다. 저장 파일은 새 PNG이고 원본은 그대로다

PATENT_REVIEW:
글 여러 개를 사진 위에 두는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 글자 넣기 옮기기 표시

Purpose:
고른 글 칸에서 옮길 수 있는 자리를 보여 주기 위함

Design source:
이 저장소의 글자 넣기 화면. 외부 화면과 코드는 보지 않음

Implementation:
고른 글 칸 모서리에 작은 사각형을 둔다. 그 사각형을 끌면 글 위치만 바뀐다. 글자 위는 입력만 한다. 저장 PNG에는 사각형을 그리지 않는다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 글 위치 이동만 표시로 나눔

Difference:
화면 표시만 더하고 저장 그림은 그대로다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 원형

Purpose:
직접 그린 가림 영역을 사각형 말고 둥근 모양으로도 고르기 위함

Design source:
이 저장소의 사진 모자이크 가림. 외부 화면과 코드는 보지 않음

Implementation:
직접 그린 영역만 사각형과 원형을 고른다. 원형은 끌어 둔 영역 안쪽만 둥글게 가린다. 가로와 세로가 다르면 그 비율을 따른다. 테두리 조절은 그대로다. 자동으로 찾은 얼굴·숫자·번호판·글자는 사각형이다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 사각형 가림에 둥근 자르기만 더함

Difference:
가림 범위만 바꾸고 원본 파일은 그대로다

PATENT_REVIEW:
둥근 가림은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 작은 얼굴

Purpose:
작은 얼굴이 감지 크기보다 작아 빠지지 않게 하기 위함

Design source:
이 저장소의 Windows 얼굴 감지와 조각 나누기. 외부 코드와 모델은 보지 않음

Implementation:
얼굴은 4×4 조각을 먼저 보고, 조각의 긴 변을 2000픽셀까지 키운다. 같은 자리를 다시 보는 넓은 조각은 얼굴 찾기에서 건너뛴다. 조각이 너무 작으면 사진 전체를 한 번 키워 본다. 글자 찾기의 조각은 그대로다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 얼굴 감지의 조각 크기만 바꿈

Difference:
옆모습과 가려진 얼굴은 그대로 빠질 수 있다. 원본 파일은 바꾸지 않는다

PATENT_REVIEW:
조각을 키워 얼굴을 보는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 글자 조각

Purpose:
작은 숫자·번호판·글자를 더 잘 찾고, 찾기 항목을 하나로 합치기 위함

Design source:
이 저장소의 Windows 글자 인식과 얼굴용 조각 나누기. 외부 코드와 모델은 보지 않음

Implementation:
숫자·번호판·글자는 화면에서 한 항목이다. 글자는 4×4 조각을 먼저 보고 긴 변을 2000픽셀까지 키운다. 같은 자리를 다시 보는 2×2와 3×3은 건너뛴다. 칸 경계의 긴 글자를 위해 시간이 남으면 사진 전체를 한 번 더 본다. 얼굴과 글자를 같이 고르면 30초를 나눈다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 글자 인식의 조각 크기와 화면 항목만 바꿈

Difference:
흐린 글자, 세로 글자, 손글씨, 두 줄 번호판은 빠질 수 있다. 원본 파일은 바꾸지 않는다

PATENT_REVIEW:
조각을 키워 글자를 보는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 세로 글과 실행 취소

Purpose:
세로 글이 가로 칸에 묻히지 않게 하고, 실행 취소가 이전 영역으로 돌아가게 하기 위함

Design source:
이 저장소의 영역 합치기와 실행 취소. 외부 코드는 보지 않음

Implementation:
가로로 긴 칸과 세로로 긴 칸이 겹치면 더 넓은 칸으로 합치지 않고 더 작은 칸을 남긴다. 실행 취소와 다시 실행은 영역 목록을 버튼 처리에서 바로 되돌린다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 칸 합치기와 실행 취소만 고침

Difference:
인식 결과가 가로 칸 하나뿐이면 그 칸은 그대로다. 원본 파일은 바꾸지 않는다

PATENT_REVIEW:
겹친 칸 중 작은 칸을 남기는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 칸 목록 제거

Purpose:
자동으로 찾은 칸 이름이 아래를 가리지 않게 하기 위함

Design source:
이 저장소의 사진 모자이크 화면. 외부 화면은 보지 않음

Implementation:
찾은 칸의 이름과 지우기 목록을 빼었다. 칸은 사진 위에 남고, 고른 칸은 영역 삭제와 Delete 키로 지운다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 목록만 뺌

Difference:
칸마다 켜고 끄는 확인란도 함께 없다. 원본 파일은 바꾸지 않는다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 맨 앞에 두기 문구

Purpose:
창을 그 자리에 붙잡는다는 뜻으로 읽히지 않게, 다른 창보다 앞에 둔다는 말로 맞추기 위함

Design source:
이 저장소의 기존 문구. 설정의 「다른 창보다 앞에」. 외부 화면은 보지 않음

Implementation:
컴퓨터도구 이름, 목록 단추, 떠 있는 글자, 상태, 안내, 오류 문장만 바꿨다. 앞에 둔 창의 자리와 크기는 그대로다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 화면의 글자만 바꿈

Difference:
떠 있는 글자는 앞에와 해제다. 목록 단추는 앞에 두기와 해제다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 자동 찾기 원형

Purpose:
원형을 고른 뒤 자동으로 찾은 칸도 둥글게 보이게 하기 위함

Design source:
이 저장소의 사진 모자이크 원형 가림. 외부 화면과 코드는 보지 않음

Implementation:
원형을 고르면 직접 그린 칸과 자동으로 찾은 칸을 같은 방식으로 그 칸 안쪽만 타원으로 가리고, 테두리도 타원이다. 가리기 방식은 그대로다. 숫자·번호판·글자는 단색이고 칸 모서리는 타원 밖에 남을 수 있다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 원형 가림을 찾은 칸에도 적용

Difference:
칸을 찾는 방법은 그대로고, 고른 모양만 찾은 칸의 가림과 테두리에 쓴다

PATENT_REVIEW:
둥근 가림은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 업데이트 받기 안내 두 줄

Purpose:
런처 창 아래에서 설치 파일을 받을 때 받기와 설치가 이어짐을 바로 보여 주기 위함

Design source:
이 저장소의 기존 업데이트 안내 단추. 외부 화면은 보지 않음

Implementation:
받기가 시작되면 단추에 다운로드합니다.를 보이고 바로 다음 줄에 곧 설치합니다.를 보인다. 그 단추는 꺼 둔다. 받기에 실패하면 원래 글자로 되돌린다. 설정의 받기 단추는 그대로다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 단추 글자만 바꿈

Difference:
받는 동안의 글자만 두 줄이다. 저장 위치와 설치 창은 그대로다

PATENT_REVIEW:
새 기술 구성은 없다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사진 모자이크 정원

Purpose:
원형을 고르면 길쭉한 타원이 아니라 가로와 세로가 같은 원으로 보이게 하기 위함

Design source:
이 저장소의 사진 모자이크 원형 가림. 외부 화면과 코드는 보지 않음

Implementation:
원형의 지름은 그 칸의 긴 변이다. 그림 픽셀에서 가로와 세로가 같다. 직접 그릴 때도 그 원을 유지한다. 칸 모서리는 원 밖에 남을 수 있다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 기존 원형 가림의 반지름만 같게 함

Difference:
가림 순서는 그대로다. 원본 파일은 바꾸지 않는다

PATENT_REVIEW:
둥근 가림은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 값 채우기 날짜 서식과 수식 유지, 파일 순서

Purpose:
값 채우기 결과에서 날짜 서식과 넣지 않은 칸의 수식을 남기고, 끌어 놓은 파일 순서를 바꿀 수 있게 하기 위함

Design source:
이 저장소의 값 채우기 저장과 엑셀 취합의 파일 순서 단추. 외부 화면과 코드는 보지 않음

Implementation:
날짜 서식 칸에는 읽은 날짜 글자를 이 저장소의 날짜 계산으로 일련번호에 넣어 쓴다. 수식 글자는 맞추기에 쓰지 않고, 값을 넣지 않은 칸에만 다시 붙인다. 값을 넣은 칸과 그 묶음 수식은 빼며, 그 칸의 계산 사슬 항목도 뺀다. 파일 순서가 바뀌면 첫 xlsx·csv를 기준으로 맞출 열과 가져올 열을 다시 맞춘다. 고른 시트는 파일에 남겨 둔다. 수식 글자와 칸 값은 로그와 오류 문구에 넣지 않는다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 값 채우기와 취합 화면만 사용

Difference:
빈 칸에만 값을 넣고 원본 파일은 바꾸지 않는다. 수식은 계산하지 않는다

PATENT_REVIEW:
날짜 일련번호를 서식 칸에 넣고 수식을 결과 파일에 다시 붙이는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 값 채우기 시트 글자 유지

Purpose:
병합 파일이 엑셀에서 시트 XML 태그 오류로 복구되지 않게 하기 위함

Design source:
이 저장소의 값 채우기 저장. 외부 화면과 코드는 보지 않음

Implementation:
원본 시트 XML에서 값을 넣는 칸과 뺄 수식 구간만 바꾼다. 닫는 이름은 그 칸을 연 이름과 같다. 계산 사슬도 뺄 항목만 지운다. 저장 전에 연 태그와 닫는 태그 이름이 맞는지 확인하고, 어긋나면 파일을 만들지 않는다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 값 채우기 저장만 사용

Difference:
시트 전체를 다시 쓰지 않고 고친 칸만 바꾼다

PATENT_REVIEW:
원본 시트 글자를 유지한 채 칸만 바꾸는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 값 채우기 칸 태그 이름

Purpose:
접두어가 있는 시트에 넣은 날짜가 엑셀 칸에 보이게 하기 위함

Design source:
이 저장소의 값 채우기 저장. 외부 화면과 코드는 보지 않음

Implementation:
값을 넣을 때 안쪽 태그 이름은 그 칸을 연 이름에서 콜론까지를 앞에 붙인다. `x:c`이면 `x:v`이고, 접두어가 없으면 `v`이다. 새로 끼우는 칸도 그 줄과 같은 접두어를 쓴다. 접두어를 `x`로 고정하지 않는다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 값 채우기 저장만 사용

Difference:
칸의 접두어와 다른 값 태그를 쓰지 않는다

PATENT_REVIEW:
칸과 같은 접두어로 값 태그를 쓰는 구성은 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 가려진 창의 앞에 글자

Purpose:
맨 앞에 두기 화면에서, 다른 창에 가려진 창에는 앞에 글자를 두지 않고, 목록에서 고른 창만 앞으로 가져오기 위함

Design source:
이 저장소의 맨 앞에 두기 목록과 떠 있는 글자. 외부 화면과 코드는 보지 않음

Implementation:
목록은 그대로 둔다. 앞에서 뒤로 읽은 창 칸 가운데 이 글자 창, 최소화된 창, 다른 바탕 화면의 창, 바탕화면, 작업 표시줄, 클릭이 통과하는 창은 뒤를 가리지 않는 것으로 본다. 글자 여섯 자리가 모두 앞에 있는 창과 겹치면 글자를 만들지 않고, 빈 자리가 있으면 그 자리에 둔다. 창을 따라갈 때도 같은 기준으로 숨긴다. 앞에 있는 창 칸은 약 48밀리초마다 다시 읽고, 글자 위치는 약 16밀리초마다 맞춘다. 목록의 이름을 누르면 항상 위 표시는 바꾸지 않고 그 창만 같은 층의 앞으로 둔다. 최소화되어 있으면 되돌린다. 메인 창만 명령을 받는다. 번호만 받고 창 핸들, 경로, 제목은 명령 인자로 받지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 떠 있는 글자만 사용

Difference:
가려진 창에는 글자를 두지 않는다. 목록의 이름은 항상 위를 바꾸지 않고 앞으로 가져온다

PATENT_REVIEW:
앞에 있는 창 칸과 겹치면 자기 글자 창을 숨기는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 작업 영역 칸

Purpose:
앞에 둔 창을 고른 칸과 같은 자리와 크기로 두기 위함

Design source:
이 저장소의 맨 앞에 두기. 작업 사각형은 이미 쓰던 모니터 작업 영역. 외부 화면과 코드는 보지 않음

Implementation:
모든 모니터의 작업 영역을 감싸는 한 사각형을 12로 나누는 비율표 여덟 개만 둔다. 네 칸, 여덟 칸, 여섯 칸, 세로 세 칸, 왼쪽 길게, 오른쪽 위아래, 위 길게, 왼쪽 좁게. 마지막 변은 남는 픽셀을 받는다. 목록에서 고른 줄은 색으로 남고, 그 창이 앞에 둔 창일 때만 칸을 채운다. 이름을 누르면 크기는 유지하고, 화면 밖에 걸친 만큼만 그 사각형 안으로 민다. 메인 창만 명령을 받는다. 번호와 칸 번호만 받는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 창 자리 계산만 사용

Difference:
비율표는 이 화면의 여덟 배치뿐이다. 이름을 누를 때는 크기를 바꾸지 않는다

PATENT_REVIEW:
작업 사각형을 비율로 나누어 앞에 둔 창 하나의 자리와 크기를 그 칸에 맞추는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 고른 창을 앞에 보이기

Purpose:
목록에서 고른 창 전체가 앞에 보이게 하고, 칸 그림은 목록을 내려도 남기며, 목록을 칸에 끌어 그 창을 채우기 위함

Design source:
이 저장소의 맨 앞에 두기 목록과 작업 영역 칸. 외부 화면과 코드는 보지 않음

Implementation:
이름을 누르면 항상 위 표시와 크기는 바꾸지 않고 그 창을 같은 층의 앞으로 둔 뒤 사용 중인 창으로 둔다. 그 직후 런처 창은 항상 위를 풀고 그 창 바로 뒤에 둔다. 화면 밖에 걸친 만큼만 작업 영역 안으로 민다. 칸을 누르면 앞에 둔 창만 채운다. 크기를 바꾼 뒤 항상 위였던 창은 항상 위를 다시 둔다. 목록 줄을 칸에 놓으면 그 번호의 창이 칸을 채운다. 번호만 받고 경로와 제목은 받지 않는다. 칸 그림은 가로의 절반이고 목록만 스크롤한다. 메인 창만 명령을 받는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 창 자리 계산만 사용

Difference:
이름을 누를 때는 크기를 바꾸지 않는다. 끌어 놓을 때만 앞에 두지 않은 창도 칸을 채운다

PATENT_REVIEW:
고른 창을 앞으로 두고 런처 창을 그 뒤에 두며, 끌어 놓은 창의 자리와 크기를 작업 칸에 맞추는 구성이다. 칸에 맞춘 뒤 항상 위를 다시 두는 구성도 특허 검토가 필요할 수 있다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 칸에 남기는 이름

Purpose:
앞에 둔 창만 칸을 채우고, 그 이름의 앞부분을 칸에 남기며, 해제 전에는 다른 창이 그 칸에 들어가지 못하게 하기 위함

Design source:
이 저장소의 맨 앞에 두기 목록과 작업 영역 칸. 외부 화면과 코드는 보지 않음

Implementation:
이름은 크기와 항상 위를 바꾸지 않고 앞으로 둔다. 해제는 줄 끝의 해제만 한다. 칸 그림은 가로 전체를 쓰고 목록만 스크롤한다. 앞에 둔 창을 칸에 넣으면 그 창 번호와 칸 번호를 메모리에만 남긴다. 같은 칸에 다른 앞에 둔 창이 있으면 넣지 않는다. 해제하면 그 칸을 비운다. 번호만 받고 경로와 제목은 명령 인자로 받지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 창 자리 계산만 사용

Difference:
끌어 놓기는 두지 않는다. 이름은 고정을 풀지 않는다. 찬 칸은 해제 전까지 비우지 않는다

PATENT_REVIEW:
앞에 둔 창 하나를 작업 칸에 두고 그 칸을 해제 전까지 막는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 메모 아래 결재 건수

Purpose:
홈 메모 아래에 K-에듀파인과 나이스의 결재 건수만 보이기 위함. 공지 목록과 섞지 않음

Design source:
이 저장소의 설정 저장, 홈 메모 아래 줄, 127.0.0.1 연결. 화면에서 찾을 글자는 그 사이트의 결재(긴급)와 미결/협조함뿐임. 외부 확장 코드는 복사·번역·각색하지 않음

Implementation:
설정 showDeskCounts 는 기본 false. 켜져 있을 때만 127.0.0.1:49221 의 POST /desk-line 을 받음. 본문은 side, ready, n 만 허용하고 160바이트를 넘기면 버림. 루프백이 아니면 버림. ready 가 아니면 그 쪽은 로그인 안됨. 확장은 설치 리소스의 manifest.json, page.js, relay.js 만 앱 데이터 폴더로 복사함. 다른 경로를 찾지 않음. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
로그인한 업무 화면의 건수를 다른 창에 보여주는 프로그램이 있을 수 있음. 이 저장소의 수신과 표시만 사용

Difference:
공지 항목으로 넣지 않음. 쪽마다 로그인 안됨을 독립으로 둠. 페이지 글과 쿠키는 런처가 받지 않음

PATENT_REVIEW:
브라우저에 열린 업무 화면의 건수를 이 PC의 다른 창에 보여주는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 결재 건수 유지와 작업표시줄 깜빡임

Purpose:
안쪽 화면에서 찾은 결재 건수를 바깥 화면이 지우지 않게 하고, 패널이 내려가 있으며 1건 이상일 때 작업표시줄 단추를 깜빡이기 위함

Design source:
이 저장소의 결재 건수 수신과 패널 최소화. 외부 확장 코드는 복사·번역·각색하지 않음

Implementation:
글자를 찾은 프레임만 그 쪽 건수를 바꿀 수 있다. 글자 뒤 공백 다음의 숫자만 읽는다. 페이지 글과 쿠키는 받지 않는다. 패널이 최소화되어 있고 어느 쪽이 1건 이상이면 기존 Windows 창 알림으로 작업표시줄 단추만 깜빡인다. 패널이 열려 있거나 남은 건수가 없으면 멈춘다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
최소화한 창의 작업표시줄 단추를 깜빡이는 프로그램이 있을 수 있음. 이 저장소의 건수 상태와 패널 열림만 사용

Difference:
0건과 로그인 안됨은 깜빡이지 않는다. 패널이 열려 있으면 깜빡이지 않는다

PATENT_REVIEW:
받은 건수가 1건 이상이고 패널이 최소화되어 있을 때 작업표시줄 단추를 깜빡이는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 나이스 두 주소

Purpose:
eduptl.kr 과 neis.go.kr 에 로그인된 화면의 나이스 결재 건수를 같은 줄에 보이기 위함

Design source:
이 저장소의 결재 건수 확장. 외부 코드는 복사·번역·각색하지 않음

Implementation:
나이스 주소에 neis.go.kr 을 더한다. 찾을 글자는 미결/협조함이다. 결재 건수 표시를 켤 때 Edge 프로그램을 실행하지 않는다. 주소창에 edge://extensions 를 입력하게 안내한다. 페이지 글과 쿠키는 받지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 주소 판별만 넓힘

Difference:
Edge 내부 주소를 다른 프로그램으로 열지 않는다

PATENT_REVIEW:
두 업무 주소의 건수를 한 줄에 모으는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 교육행정데이터통합관리 건수와 증가 깜빡임

Purpose:
교육행정데이터통합관리의 내부승인 건수를 같은 줄에 보이고, 이미 본 건수로는 작업표시줄을 다시 깜빡이지 않기 위함

Design source:
이 저장소의 결재 건수 줄과 패널 최소화. 외부 코드는 복사·번역·각색하지 않음

Implementation:
eduptl.kr 화면에서 내부승인(요청) 뒤 숫자를 data 로 받는다. 쪽 이름은 fine, neis, data 만 허용한다. 패널이 열려 있는 동안의 건수를 기준으로 기억한다. 내려진 동안 그 기준보다 큰 칸이 있으면 작업표시줄 단추를 깜빡인다. 같거나 줄면 깜빡이지 않는다. 페이지 글과 쿠키는 받지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
최소화한 창의 작업표시줄 단추를 깜빡이는 프로그램이 있을 수 있음. 이 저장소의 건수 비교만 사용

Difference:
열어 본 건수는 내려도 깜빡이지 않는다. 늘어난 칸만 깜빡인다

PATENT_REVIEW:
열어 본 건수를 기준으로, 패널이 내려진 동안 건수가 늘면 작업표시줄 단추를 깜빡이는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: K-에듀파인 결재와 진행

Purpose:
K-에듀파인 칸을 결재 건수와 문서진행 건수로 나누기 위함

Design source:
이 저장소의 결재 건수 줄. 외부 코드는 복사·번역·각색하지 않음

Implementation:
K-에듀파인 주소에서 결재(긴급) 뒤 숫자와 문서진행 뒤 숫자를 따로 받는다. 화면은 결재 N건, 진행 N건이다. 글자가 없으면 그 항목만 로그인 안됨이다. 페이지 글과 쿠키는 받지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 건수 줄만 나눔

Difference:
결재와 문서진행을 한 칸의 두 숫자로 둔다

PATENT_REVIEW:
한 업무 화면의 두 건수를 한 줄에 나누는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

Follow-up (2026-12-10, 업무포털 화면):
eduptl.kr 에 로그인된 화면에서도 결재(긴급)과 문서진행 뒤 숫자를 받는다. 찾는 글자와 받는 값(항목, 있음, 숫자)은 그대로다. 페이지 글과 쿠키는 받지 않는다. 새 패키지 없음. 글꼴 파일을 넣지 않음. 화면 글꼴은 기존 Windows 글꼴이며 OFL이 아니다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않음. 같은 두 숫자를 포털 화면에서도 읽는 구성은 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않음

---

Feature: 가져오기 확인과 건수 확인 값

Purpose:
바로가기 Pack과 백업을 고른 뒤에만 넣고, 같은 PC의 다른 웹 페이지가 건수를 넣지 못하게 하기 위함

Design source:
이 저장소의 공지 고르기 화면과 결재 건수 수신. 외부 코드는 복사·번역·각색하지 않음

Implementation:
바로가기 Pack은 새 항목과 빈 주소만 고른다. 백업은 고른 바로가기와 함께 할 일, 메모, 공지, 표시 설정을 바꾼다. 프로그램·파일·폴더는 한 번 더 확인한다. 건수 본문에 이 PC에서 만든 확인 값을 넣고, Host가 127.0.0.1 또는 127.0.0.1:49221 이 아니면 버린다. 확인 값은 확장 스크립트 세 파일과 다른 파일에 둔다. 그 세 파일이 설치본과 다르면 설치본으로 다시 두고 홈에 다시 로드 안내를 낸다. 페이지 글과 쿠키는 받지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 가져오기와 건수 수신만 바꿈

Difference:
고르기 전에는 저장하지 않는다. 확인 값이 없는 건수 요청은 받지 않는다

PATENT_REVIEW:
가져오기 전에 목록을 고르는 구성과, 이 PC의 확인 값으로 건수 수신을 가리는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 내려간 업무 창의 건수 다시 읽기

Purpose:
업무 창이 내려가 있거나 가려져 있어도 열려 있는 탭의 결재 건수를 계속 받기 위함

Design source:
이 저장소의 결재 건수 확장. 외부 코드는 복사·번역·각색하지 않음

Implementation:
페이지가 앞에 있을 때는 그대로 30초마다 읽는다. 확장은 약 1분마다 열려 있는 업무 탭의 각 프레임에 다시 읽기를 시킨다. 새 탭을 열거나 로그인하지 않는다. 탭을 닫거나 브라우저가 꺼지면 읽지 않는다. 페이지 글과 쿠키는 받지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 건수 확장만 다시 읽게 함

Difference:
창을 앞으로 가져오지 않고, 이미 열린 탭의 글자만 다시 읽는다

PATENT_REVIEW:
최소화되거나 가려진 브라우저 탭의 건수를 주기적으로 다시 읽는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 시작 창과 홈 영역 순서

Purpose:
컴퓨터가 시작될 때 보인 런처 창이 다른 프로그램의 글자 입력을 가져가지 않게 하고, 홈의 다섯 영역 순서를 이 PC에 남기기 위함

Design source:
이 저장소의 패널 열기와 설정 저장. 외부 코드는 복사·번역·각색하지 않음

Implementation:
시작 때 창을 보일 때는 키보드 활성화와 검색창 커서 이동을 하지 않는다. 트레이와 단축키로 열 때는 검색창을 바로 쓴다. 홈의 공지·사이트·프로그램·파일·폴더 순서는 다섯 이름 배열로 저장하고, 감춘 이름은 따로 저장한다. 모르는 이름은 버린다. 위·아래 삼각형과 감추기는 각 영역 오른쪽 끝의 추가 단추 바로 왼쪽에 둔다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 홈과 시작 창만 바꿈

Difference:
영역 순서는 이 PC 설정에만 남고, 계정·클라우드·학교 시스템과 연결하지 않는다

PATENT_REVIEW:
시작 시 창을 키보드 활성화 없이 보이는 구성, 홈의 다섯 영역 순서를 이 PC에 저장하는 구성, 영역마다 감추고 다시 보이는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 가려진 창의 건수 글자와 건수 배경

Purpose:
가려진 업무 창에서도 이미 열린 문서의 건수 글자를 읽고, 건수가 읽힌 항목과 로그인 안됨을 배경으로 구분하기 위함

Design source:
이 저장소의 결재 건수 확장과 홈 건수 줄. 외부 코드는 복사·번역·각색하지 않음

Implementation:
문서가 가려져 있으면 본문의 글자 노드를 읽고, 앞에 있으면 화면에 그려진 글자만 읽는다. 페이지 글과 쿠키는 보내지 않고 찾은 숫자만 이 PC로 보낸다. 건수가 읽힌 항목은 기존 선택 배경, 로그인 안됨은 기존 알림 배경이다. 0건도 읽힌 항목이다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이며 OFL이 아니다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 건수 읽기와 건수 줄만 바꿈

Difference:
창을 앞으로 가져오지 않는다. 가려진 동안에는 그려진 글자 대신 문서에 있는 글자를 읽는다

PATENT_REVIEW:
가려진 문서의 글자 노드에서 건수를 읽는 구성과, 건수 유무를 배경색으로 나누는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 가려진 창의 마지막 건수 유지

Purpose:
가려진 업무 창을 다시 열지 않고, 건수 글자를 못 읽는 동안 마지막 건수를 유지하기 위함

Design source:
이 저장소의 결재 건수 확장. 외부 코드는 복사·번역·각색하지 않음

Implementation:
문서가 가려져 있고 건수 글자가 없으면 런처로 지우기 신호를 보내지 않는다. 건수 글자가 있으면 숫자만 보낸다. 앞에 있는 문서에서 건수 글자가 없으면 그 항목을 로그인 안됨으로 둔다. 탭을 새로고침하지 않는다. 페이지 글과 쿠키는 받지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이며 OFL이 아니다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 건수 읽기만 바꿈

Difference:
가려진 창을 다시 불러오지 않고, 못 읽은 결과를 로그아웃으로 바꾸지 않는다

PATENT_REVIEW:
가려진 문서에서 건수를 지우지 않고 마지막 값을 유지하는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 설치 직후 상태와 프로그램 제거

Purpose:
이 PC의 런처 목록을 설치 직후로 되돌리거나, 설치본의 제거 프로그램으로 런처만 제거하기 위함

Design source:
이 저장소의 설정 저장과 NSIS 설치본. 외부 코드는 복사·번역·각색하지 않음

Implementation:
처음 설치 상태는 확인 한 번 뒤에 바로가기·할 일·메모·공지·설정·문서 검색 색인만 설치 직후로 되돌린다. 컴퓨터의 문서·사진·폴더는 고르거나 지우지 않는다. 프로그램 제거는 실행 파일과 같은 폴더의 uninstall.exe만 연 뒤 런처를 종료한다. 그 파일이 없으면 설치본에서만 제거할 수 있다고 안내한다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이며 OFL이 아니다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 설정과 설치본만 씀

Difference:
사용자 파일을 고르지 않고, 제거 프로그램 경로도 사용자가 넣지 않는다

PATENT_REVIEW:
설치 직후 상태로 되돌리는 구성과, 같은 폴더의 제거 프로그램만 여는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 백업 및 관리와 검색의 제거 단추

Purpose:
백업과 설치 직후 상태, 프로그램 제거를 한 카드에 두고, 홈 검색의 제거에서 프로그램 제거 단추를 보여 주기 위함

Design source:
이 저장소의 설정 카드와 홈 검색 점수. 외부 코드는 복사·번역·각색하지 않음

Implementation:
백업 저장, 백업 가져오기, 처음 설치 상태로, 프로그램 제거는 설정의 백업 및 관리에 둔다. 홈 검색은 설정 줄을 만들지 않고, 검색어가 프로그램 제거와 맞으면 관련 도구 안에 그 단추를 둔다. 확인 한 번 뒤에 실행 파일과 같은 폴더의 uninstall.exe만 연다. 컴퓨터의 문서와 사진은 지우지 않는다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이며 OFL이 아니다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 검색 점수와 설치본만 씀

Difference:
검색 결과에 설정 목록을 만들지 않고, 제거라는 글자에만 프로그램 제거 단추를 둔다

PATENT_REVIEW:
검색어에 맞춰 제거 단추를 관련 도구에 두는 구성이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 특허 검토가 필요할 수 있다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 사용자매뉴얼 열기와 결재 건수 안내 문장

Purpose:
소개 사이트와 설정의 사용 방법 아래에서 같은 사용자매뉴얼 PDF를 열고, 결재 건수 표시를 켤 때 안내 맨앞에 브라우저 주소 문장을 두기 위함

Design source:
이 저장소의 소개 단추와 설정 안내 문장. 외부 코드는 복사·번역·각색하지 않음

Implementation:
사용자매뉴얼은 소개 사이트의 고정 PDF 주소만 연다. 설정의 사용 방법 아래 단추도 그 주소만 연다. 결재 건수 표시를 켤 때의 안내 맨앞 문장만 바꾼다. 브라우저를 실행하지 않고, 확장 폴더를 찾는 방식은 그대로다. 새 패키지 없음. 글꼴 파일 없음. 글자는 이 PC의 Windows 글꼴이며 OFL이 아니다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 단추와 안내 문장만 바꿈

Difference:
PDF는 이 사이트의 정적 파일이고, 주소는 설정에 고정되어 있다. 사용자가 주소를 넣지 않는다

PATENT_REVIEW:
고정 주소의 PDF를 여는 단추와 안내 문장 변경이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 새 기술 구성은 없다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 제거 창의 데이터 삭제 안내

Purpose:
제거 창에서 애플리케이션 데이터 삭제를 켰을 때 지워지는 것과 남지 않는 것을 그 칸 아래에 보여 주기 위함

Design source:
이 저장소의 제거 확인 창. 외부 화면과 문구를 복사·번역·변형하지 않음

Implementation:
기존 확인 칸 아래에 정적 글자 두 줄을 둔다. 글자는 그 창이 이미 쓰는 글꼴이다. 삭제 동작은 바꾸지 않는다. 설정의 사용 방법과 설치 안내에 같은 문장을 둔다. 새 패키지 없음. 글꼴 파일 없음. 화면 글꼴은 이 PC의 Windows 글꼴이며 OFL이 아니다

External code:
없음. GPL 구성 요소를 추가하지 않음

Potential similar products:
없음. 이 저장소의 제거 창 안내만 더함

Difference:
삭제 범위를 그 칸 아래에 적고, 가져온 폴더와 파일은 지우지 않는다고 적는다

PATENT_REVIEW:
확인 칸 아래의 안내 문장이다. 검증된 청구항 원문은 보지 않았고 청구항과 구성을 대조하지 않았다. 새 기술 구성은 없다. 특허 비침해를 보장하지 않으며 법적 검토가 아님. 라이선스 준수를 보장하지 않음

---

Feature: 32비트 저장 창의 런처 폴더

Purpose:
32비트 프로그램(한글)의 저장 창에서도 런처 폴더를 고르기 위함

Design source:
이 저장소의 pane_host, pane_tree. Windows의 32비트 레지스트리 보기(Wow6432Node) 공개 동작

Implementation:
같은 pane_host를 i686으로도 빌드해 ailauncher_pane32.dll로 설치하고 Wow6432Node 아래 CLSID에 등록한다. 새 패키지 없음

External code:
없음

Potential similar products:
탐색기 왼쪽에 항목을 두는 클라우드 저장소 프로그램

Difference:
파일을 옮기거나 동기화하지 않고 사용자가 런처에 넣어 둔 폴더만 보여 준다

PATENT_REVIEW:
기존 항목을 32비트에도 등록한 것이며 새 기술 구성은 없다. 청구항을 대조하지 않았고 특허 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 런처 트리의 하위 폴더 열기 수정

Purpose:
런처 아래 폴더의 하위 폴더를 저장 창에서 열면 상위 폴더 내용이 나오던 문제를 고치기 위함

Design source:
Windows IShellFolder의 공개 문서상 동작(여러 단계 항목 목록). 이 저장소의 pane_host

Implementation:
첫 단계의 넣어 둔 폴더를 연 뒤 남은 단계는 실제 폴더의 BindToObject, BindToStorage, CompareIDs, GetDisplayNameOf에 맡긴다. 새 패키지 없음

External code:
없음

Potential similar products:
탐색기 왼쪽에 항목을 두는 클라우드 저장소 프로그램

Difference:
파일을 옮기거나 동기화하지 않고 사용자가 런처에 넣어 둔 폴더만 보여 준다

PATENT_REVIEW:
공개 인터페이스의 결함 수정이며 새 기술 구성은 없다. 청구항을 대조하지 않았고 특허 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 저장 창의 런처 폴더 표시와 아이콘

Purpose:
저장·열기 창에서 런처 아래 폴더가 걸러져 보이지 않던 문제를 고치고, 런처와 폴더를 아이콘으로 구분하기 위함

Design source:
Windows의 공개 항목 속성(SFGAO_FILESYSTEM), 아이콘 인터페이스(IExtractIcon), CLSID의 DefaultIcon. 이 저장소의 pane_host, pane_tree

Implementation:
폴더 항목에 파일 시스템 속성을 준다. 아이콘 요청만 실제 폴더에 맡기고 메뉴와 끌어놓기는 넘기지 않는다. 런처 항목의 DefaultIcon은 설치된 AILauncher.exe의 아이콘이다. 새 패키지 없음

External code:
없음

Potential similar products:
탐색기 왼쪽에 항목을 두는 클라우드 저장소 프로그램

Difference:
파일을 옮기거나 동기화하지 않고 사용자가 런처에 넣어 둔 폴더만 보여 준다

PATENT_REVIEW:
공개 인터페이스의 결함 수정과 자체 아이콘 지정이며 새 기술 구성은 없다. 청구항을 대조하지 않았고 특허 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 받은 파일 열기

Purpose:
방금 받은 파일과 최근 받은 파일을 런처에서 바로 열기 위함

Design source:
이 저장소의 path_grant, user_folder의 방식. Windows의 알려진 폴더 위치 공개 API(SHGetKnownFolderPath)

Implementation:
received.rs가 정해진 폴더를 두 단계까지 읽어 만든 시각순으로 정렬한다. 화면에는 임시 번호와 이름만 넘긴다. 문서·그림·영상·압축이 아닌 형식은 여는 번호를 주지 않는다. 새 패키지 없음

External code:
없음

Potential similar products:
파일 탐색기의 최근 파일, 런처와 파일 관리 프로그램의 최근 항목

Difference:
Windows의 최근 기록을 쓰지 않고, 받은 파일이 쌓이는 폴더만 사용자가 화면을 열 때 읽는다

PATENT_REVIEW:
폴더를 시각순으로 보여 주는 일반적인 구성이며 새 기술 구성은 없다. 청구항을 대조하지 않았고 특허 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 폴더 화면의 수정한 파일과 작업한 폴더

Purpose:
최근에 고친 문서와 그 문서가 있는 폴더를 바로 열기 위함

Design source:
이 저장소의 received.rs와 path_grant

Implementation:
바탕화면, 문서, 런처에 넣어 둔 폴더의 문서 형식 파일을 고친 시각순으로 정렬한다. 작업한 폴더는 그 파일의 상위 폴더를 겹치지 않게 모은 것이다. Windows 최근 항목 기록은 읽지 않는다. 새 패키지 없음

External code:
없음

Potential similar products:
파일 탐색기의 최근 파일, 런처와 파일 관리 프로그램의 최근 항목

Difference:
기록을 남기거나 감시하지 않고 탭을 열 때만 정해진 폴더를 읽는다

PATENT_REVIEW:
파일을 고친 시각순으로 보여 주는 일반적인 구성이며 새 기술 구성은 없다. 청구항을 대조하지 않았고 특허 비침해를 보장하지 않으며 법적 검토가 아님

## 화면 스킨 5종 (2026-12-13, 0.1.325)

Purpose:
홈과 하위 화면의 묶음을 한눈에 구분할 수 있는 화면 스킨을 더하기 위함

Design source:
서류철의 색 인덱스 탭, 모눈종이와 형광펜, 학교 시간표, 창으로 드는 빛, 칠판. 특정 제품의 화면을 보고 만들지 않았다

Implementation:
색 토큰과 src/skins.css의 선택자만 사용한다. 이미지, 글꼴 파일, 외부 자원, 새 패키지 없음

External code:
없음

Potential similar products:
색 탭, 격자 배경, 시간표 배치, 반투명 카드, 칠판 테마를 쓰는 메모와 런처 앱

Difference:
런처의 도구 묶음(사이트, 프로그램, 파일, 폴더, 업무)을 구분하는 데에만 적용한다

PATENT_REVIEW:
널리 쓰는 화면 표현이며 새 기술 구성은 없다. 디자인 등록과 특허 청구항은 조사하지 않았고 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 처리한 건수를 옛 화면 숫자가 덮지 않게 함 (2026-12-14, 0.1.326)

Purpose:
에듀파인·나이스에서 처리한 뒤 업무포털에 남은 옛 숫자 때문에 건수가 되돌아가지 않게 하기 위함

Design source:
이 저장소의 결재 건수 확장과 사용자의 증상 설명

Implementation:
화면마다 마지막 숫자를 기억해 바뀌었거나 새로 연 경우만 새 값으로 본다. 마지막 값은 chrome.storage.session 에 둔다(storage 권한 추가). 탭을 새로고침하지 않고 서버 요청을 늘리지 않는다. 새 패키지 없음

External code:
없음

Potential similar products:
여러 화면의 알림 숫자를 모으는 확장

Difference:
시각이 아니라 값의 변화로 새 값을 가린다

PATENT_REVIEW:
바뀐 값만 반영하는 일반적인 구성이다. 청구항을 대조하지 않았고 특허 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 앞에·해제 단추의 스킨 모양 (2026-12-14, 0.1.327)

Purpose:
창 위의 단추를 고른 런처 스킨에 맞추고 앞에 둔 상태를 모양으로도 알게 하기 위함

Design source:
이 저장소의 화면 스킨 색과 형태. 표지는 화면 맨 위를 뜻하는 선과 창 네모로 직접 그렸다. 앞에 두기 전에는 떨어진 테두리, 둔 뒤에는 선에 붙은 채운 네모다

Implementation:
거리 계산으로 그린 32비트 그림을 UpdateLayeredWindow 로 올린다. 글자는 Windows 의 맑은 고딕을 GDI로 그린 덮임 값을 쓴다. 글꼴 파일을 넣지 않고 새 패키지 없음

External code:
없음

Potential similar products:
창을 항상 위에 두는 도구의 창 위 단추

Difference:
압정 그림 대신 위 선에 창이 붙는 그림을 쓰고 런처 스킨을 따른다

PATENT_REVIEW:
창 위 단추와 상태 아이콘의 일반적인 구성이다. 디자인 등록과 청구항은 조사하지 않았고 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 홈의 스킨 단추와 작은 화면 그림 (2026-12-15)

Purpose:
설정 화면에 들어가지 않고 홈에서 화면 스킨을 보고 고르기 위함

Design source:
요청자의 지시와 이 저장소의 설정 단추 모양, 화면 스킨 색. 다른 제품의 화면은 열어 보거나 옮기지 않았다

Implementation:
SkinPicker.tsx. 단추 아래에 펼침 칸을 두고, 작은 화면 그림은 CSS 네모와 글자로 직접 그렸다. 그림 파일과 글꼴 파일을 넣지 않았다. 단추 아이콘은 색 견본 세 장을 펼친 SVG 를 직접 그렸다(둥근 네모 셋과 점, 외부 그림을 옮기지 않음, AI 작성). 고른 표시는 lucide-react 1.46.0 의 Check. lucide 의 swatch-book 과는 좌표와 구조가 다르다. 부채꼴 색 견본은 흔한 소재이며 디자인권·상표권은 검색·확인하지 않았다. 새 패키지 없음. 고지는 THIRD_PARTY_NOTICES 에 이미 있다

External code:
없음

Potential similar products:
편집기와 메신저의 테마 고르기 화면

Difference:
이 런처의 스킨 색으로 그린 작은 화면을 보이고, 누르면 확인 단추 없이 바로 바꾼다

PATENT_REVIEW:
펼침 칸에서 테마를 고르는 흔한 구성이다. 청구항과 디자인 등록은 조사하지 않았고 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 홈 머리 단추 한 벌 (2026-12-15, 0.1.333)

Purpose:
설정·스킨·추가 단추를 고른 화면 스킨의 색과 생김새에 맞추기 위함

Design source:
요청자의 지시와 이 저장소의 화면 스킨 색·형태(색 인덱스 탭, 모눈과 형광펜, 시간표 칸, 창가 알약, 칠판 분필). 다른 제품의 화면은 옮기지 않았다

Implementation:
header-buttons.css, HeaderIcons.tsx. 그림은 SVG 도형을 직접 적었다(손잡이 두 줄, 십자와 점). AI 작성. 새 패키지·글꼴·그림 파일 없음

External code:
없음

Potential similar products:
이어 붙인 단추 묶음과 손잡이 모양 설정 그림은 흔하다

Difference:
한 코드의 같은 단추가 스킨에 따라 탭, 칸, 알약, 점선으로 달라진다

PATENT_REVIEW:
2026-12-15에 영어 검색어로 한 번 찾은 미국 특허만 요약본으로 대조했다. 독립항 원문은 읽지 않았다.
US5905492 (운영체제 셸 테마 갱신, 1996 출원, 만료 표시): 원격 서버에서 자료를 주기적으로 받아 셸 테마를 갱신하는 구성. 이 기능에는 원격 서버와 갱신이 없다.
US8984412 (광고 기반 테마 미리보기·선택, 만료 표시, 날짜 미확인): 광고에서 테마를 고르고 사회망 구성원에게 알리는 구성. 이 기능에는 광고와 알림이 없다.
한국 특허와 디자인·상표는 조사하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 결재 건수 칸에서 사이트 열기 (2026-12-16, 0.1.335)

Purpose:
홈 메모 아래 결재 건수 칸을 누르면 그 업무 사이트가 브라우저에서 열리게 하기 위함

Design source:
이 저장소의 건수 줄과 이미 있는 주소 열기. 요청자가 연 주소를 지정함. 다른 제품의 화면이나 코드를 옮기지 않음

Implementation:
건수 칸을 단추로 두고, 미리 적어 둔 https 주소 세 개만 기존 주소 열기로 브라우저에 넘긴다. K-에듀파인 결재·진행은 klef.gwe.go.kr 의 메인 화면, 나이스는 gwe.neis.go.kr, 교육행정데이터통합관리는 gwe.edmgr.kr 이다. 앱은 그 페이지를 요청하거나 글·쿠키를 받지 않는다. 한 번 누르는 동안 다시 열지 않는다. 새 패키지 없음. 글꼴 파일 없음. 화면 글꼴은 기존 system-ui 이며 OFL 글꼴이 아니다

External code:
없음

Potential similar products:
숫자 칸이나 알림을 눌러 브라우저를 여는 런처와 포털

Difference:
원격 알림 본문에서 주소를 받지 않고, 이 화면의 고정 주소만 연다. 페이지를 앱 안에 불러오지 않는다

PATENT_REVIEW:
2026-12-16에 영어 검색으로 찾은 미국 문헌의 요약과 일부 청구항 문구만 보았다. 독립항 전문과 한국 특허는 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아님.
US11102318: 푸시 알림 페이로드의 주소를 모바일에서 연다. 이 기능에는 푸시 서버, 토큰, 페이로드의 주소가 없다.
US7818674: 서버 알림의 하이퍼링크로 상품 주문을 넣는다. 이 기능에는 서버 알림과 주문이 없다.
US20180239498: 배지가 다른 사이트와 양방향으로 내용을 받아 팝업으로 보인다. 이 기능은 사이트를 읽지 않고 팝업을 만들지 않는다.

---

Feature: 소개 첫 문장과 결재 칸 손 모양 (2026-12-16, 0.1.336)

Purpose:
소개 사이트 맨 위 문장을 크게 보이게 하고, 결재 건수 칸이 눌리는 자리임을 마우스 모양으로 알게 하기 위함

Design source:
요청자가 적은 문장과 이 저장소의 종이색·청록. 다른 사이트 화면을 옮기지 않음

Implementation:
첫 문장은 제목으로 두고, 나머지 네 문장은 왼쪽 청록 띠가 있는 흰 상자에 둔다. 결재 칸 단추에 손 모양만 더한다. 여는 주소와 건수 읽기는 그대로다. 새 패키지 없음. 글꼴 파일 없음. 소개 글꼴은 기존 Segoe UI, 맑은 고딕이며 OFL이 아니다. 앱 글꼴은 기존 system-ui 이며 OFL이 아니다

External code:
없음

Potential similar products:
첫 화면에 한 줄 문구와 설명 상자를 두는 소개 페이지. 단추 위에 손 모양을 두는 화면

Difference:
요청 문장을 이 사이트의 기존 색만으로 나누어 둔다. 손 모양은 건수 칸에만 더한다

PATENT_REVIEW:
새 기술 구성은 없다. 글자 크기, 상자, 마우스 손 모양은 흔한 화면 표현이다. 이번 변경에 대해 청구항을 다시 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 홈 PC잠금 (2026-12-16, 0.1.337)

Purpose:
단축키의 화면 잠금을 홈 설정 바로 왼쪽에서 누르게 하기 위함

Design source:
이 저장소의 머리 단추 한 벌과 이미 있는 화면 잠금. 열쇠 도형은 직접 그렸다. 다른 제품의 그림을 옮기지 않음

Implementation:
PC잠금 단추를 설정 앞에 두고, 기존 lock 동작만 호출한다. 단추 묶음의 왼쪽 끝이 되고 스킨별 모양을 따른다. 열쇠 머리는 제목색, 이는 단추 글자색이다. 새 패키지 없음. 글꼴 파일 없음. 화면 글꼴은 기존 system-ui 이며 OFL이 아니다

External code:
없음

Potential similar products:
화면을 잠그는 단추를 둔 런처와 작업 표시줄

Difference:
이미 있는 Windows 화면 잠금만 머리 단추에서 호출한다. 잠금 정책을 바꾸지 않는다

PATENT_REVIEW:
화면 잠금 단추는 흔한 구성이다. 이번 변경에 대해 청구항을 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아님



Feature: 스킨 5종의 홈 영역 구분 (2026-12-17)

Purpose:
공지·자주 사용하는 도구·최근 사용·일정·메모·결재와 검색 아래 바로가기를 스킨에 맞는 색과 모양으로 구분하기 위함

Design source:
이 저장소의 스킨 5종 소재(서류철·모눈종이·시간표·창가·칠판)와 요청자가 확인한 시안. 다른 제품의 화면·템플릿을 열어 보거나 옮기지 않음

Implementation:
컴포넌트에 표시용 클래스와 아이콘을 더하고 모양은 skin-zones.css 의 CSS 로만 그린다. 아이콘은 이미 쓰는 lucide-react(ISC). 이미지·웹폰트·텍스처 파일 없음. 새 패키지 없음

External code:
없음

Potential similar products:
인덱스 탭, 마스킹테이프, 반투명 유리, 칠판 테마를 쓰는 메모·대시보드 화면

Difference:
이미 있는 홈 영역에 스킨별 색과 테두리·제목 모양만 더한다. 새 동작 방식은 없다

PATENT_REVIEW:
색·테두리·제목 표현 변경이며 동작 변경이 없다. 특허·등록 디자인 검색과 청구항 대조는 하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 일정 옆 캘린더 글자 (2026-12-17)

Purpose:
고른 오늘·내일·모레 옆에서 구글 하루 화면과 네이버 첫 화면을 열기 위함

Design source:
이 저장소의 기존 일정 칸과 이미 쓰던 공식 https 주소. 다른 제품 화면을 옮기지 않음

Implementation:
모레 오른쪽에 구글캘린더·네이버캘린더 글자만 둔다. 구글 주소는 이 PC의 고른 날짜를 기존 하루 주소 뒤에 붙인다. 네이버는 기존 첫 화면 주소만 연다. 일정 본문은 읽지 않는다. 새 패키지 없음. 글꼴 파일 없음

External code:
없음

Potential similar products:
날짜 옆에서 캘린더 사이트를 여는 할 일 화면

Difference:
이 PC에 적은 할 일과 사이트 열기만 한다. 계정 연동과 일정 수집은 없다

PATENT_REVIEW:
날짜를 주소에 넣어 공식 화면을 여는 구성은 특허 검토가 필요할 수 있다. 청구항 원문은 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 홈 영역 끌어 옮기기와 바탕화면 쪽지 (2026-12-19)

Purpose:
작은 위·아래 단추 대신 제목 줄을 끌어 순서를 바꾸고 감추며, 자주 보는 영역은 바탕화면에 띄워 두기 위함

Design source:
사용자 요청과 이 저장소의 홈 영역 설정, 메모 별도 창 방식. 다른 제품의 코드·그림·화면 배치를 옮기지 않음

Implementation:
포인터 이벤트로 순서를 바꾸고, 감추기 칸에 놓으면 감춘다. 패널 밖에 놓으면 영역별 창을 만든다. 창에는 영역 색 책등에 이름을 세워 적고, 패널에는 돌아올 자리를 남긴다. 내용은 패널이 보내고 쪽지는 누른 항목만 알린다. 새 패키지 없음

External code:
없음

Potential similar products:
탭이나 패널을 끌어내 별도 창으로 띄우는 브라우저·편집 도구, 바탕화면 메모 쪽지

Difference:
홈의 정해진 영역 5개만 띄운다. 색 책등으로 접고, 패널에 빈 자리를 남겨 같은 순서로 돌아온다. 끌어내기 자체는 널리 쓰이는 방식이다

PATENT_REVIEW:
끌어내어 별도 창으로 띄우는 구성은 선행 사례가 많고 특허 검토가 필요할 수 있다. 특허를 검색하거나 청구항을 대조하지 않았다. 특허 비침해를 보장하지 않으며 법적 검토가 아님

---

Feature: 홈 칸 띄우기 확대와 홈 모양 쪽지 (2026-12-19)

Purpose:
바로가기 아이콘·일정·결재·메모도 감추고 띄우며, 띄운 창을 홈에서 보던 모양 그대로 쓰기 위함

Design source:
사용자 요청과 이 저장소의 홈 화면 부품. 외부 제품을 참고하지 않음

Implementation:
색 책등 쪽지를 없애고 홈의 화면 부품을 별도 창에 그대로 그린다. 저장은 패널만 하고 창은 누른 것을 패널에 알린다. 돌려놓기는 집에가기로 바꿨다. 새 패키지 없음

External code:
없음

Potential similar products:
바탕화면 위젯, 패널을 떼어 별도 창으로 띄우는 도구

Difference:
정해진 홈 칸만 띄우고 패널에 빈 자리를 남겨 되돌린다

PATENT_REVIEW:
화면 일부를 별도 창으로 띄우는 구성은 선행 사례가 많고 특허 검토가 필요할 수 있다. 청구항은 대조하지 않았고 특허 비침해를 보장하지 않는다

---

Feature: 잡은 높이 옆에 나오는 감추기 단추 (2026-12-19)

Purpose:
맨 아래 감추기 칸까지 끌어야 하는 거리를 줄이기 위함

Design source:
사용자 요청. 다른 제품의 코드·그림·아이콘 파일을 가져오거나 보고 옮기지 않음. 눈 감은 그림은 선을 직접 그림

Implementation:
끌기를 시작하면 잡은 높이의 오른쪽(오른쪽 끝에서 잡으면 왼쪽)에 캡슐 단추를 둔다. 색은 잡은 칸의 스킨 색을 따른다. 새 패키지 없음

External code:
없음

Potential similar products:
끌어서 정해진 곳에 놓아 없애는 휴대전화 홈 화면 등. 눈 감은 아이콘과 캡슐 단추는 널리 쓰이는 표현

Difference:
고정된 칸이 아니라 잡은 높이에 나타나고 칸 색을 따른다. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다

---

Feature: 스킨별 모양의 인터넷 즐겨찾기 단추 (2026-12-19)

Purpose:
사이트 묶음의 추가 단추 옆에서 바로 누르게 하고, 추가와 다른 일을 하는 단추임을 모양으로 구분하기 위함

Design source:
사용자 요청과 이 저장소 스킨의 소재(창, 분필, 종이테이프, 색인 탭, 시간표 칸). 다른 제품의 코드·그림을 가져오지 않고 CSS로 직접 그림

Implementation:
아래 별도 줄에 있던 단추를 추가 오른쪽으로 옮기고 스킨마다 CSS 모양을 둔다. 새 패키지·그림·글꼴 없음

External code:
없음

Potential similar products:
색인 탭, 종이테이프, 손그림 테두리는 널리 쓰이는 표현

Difference:
이 앱의 스킨 주제에 맞춘 조합. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다

---

Feature: 결재함 이동 시험용 확장 (2026-12-21)

Purpose:
결재함·미결함 화면은 주소가 바뀌지 않아, 화면 메뉴를 눌러 들어가는 것이 가능한지 다른 PC에서 시험하기 위함. 런처 앱에는 넣지 않는 시험용 도구

Design source:
사용자 요청과 이 저장소의 결재 건수 확장(desk-count)의 권한 범위. 업무 시스템의 코드나 문서를 가져오지 않았고, 로그인한 화면의 보이는 글자만 읽는다

Implementation:
tools/desk-nav-test 에 확장 3개 파일(manifest, popup)과 설명서를 직접 작성. 구조 읽기, 글자로 찾기, 단추를 눌렀을 때 한 번 누르기만 한다. 로그인·전송·저장 없음. 새 패키지·그림·글꼴 없음

External code:
없음

Potential similar products:
브라우저 확장으로 화면 메뉴를 읽거나 누르는 도구는 흔함

Difference:
이 저장소의 시험 목적에 맞춘 작은 도구. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다. 학교 업무 시스템 화면을 자동 조작하는 일이라 정책 판단이 필요하며, 앱에 넣는 것은 별도 결정이다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다

---

Feature: 나이스 건수 칸에서 미결/협조함 메뉴까지 열기 (2026-12-21)

Purpose:
나이스 건수 칸을 누르면 첫 화면만 열리고, 목록 화면은 주소가 따로 없어 메뉴를 눌러야 들어가는 불편을 줄이기 위함

Design source:
사용자 요청과 다른 PC에서 로그인한 나이스 화면으로 한 시험 결과(tools/desk-nav-test). 업무 시스템의 코드나 문서를 가져오지 않았고, 화면에 보이는 메뉴 글자 하나만 눌러 본다

Implementation:
런처(desk_count.rs)가 127.0.0.1:49221/desk-go 로 눌러도 되는 메뉴 글자(go_text)와 요청을 확인 값(gate)과 함께 주고, 확장(page.js, relay.js)이 팝업 등에 가려지지 않은 그 메뉴를 한 번 누른다. 요청은 25초만 유효하고 한 번 쓰면 지운다. 설정에서 켜야 하며 기본은 꺼짐. 새 패키지·그림·글꼴 없음

External code:
없음

Potential similar products:
브라우저 확장으로 화면의 메뉴를 대신 누르는 도구는 흔함

Difference:
눌러도 되는 글자를 런처 한 곳에 고정하고, 사용자가 칸을 눌렀을 때만, 팝업에 가려지면 누르지 않으며, 한 번만 누르는 좁은 범위. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다. 학교 업무 시스템 화면을 대신 조작하는 일이라 기관의 보안 기준 확인이 필요하다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다

---

Feature: 개인정보 확인에 기관명, 일련번호, 이름 열, 사진 속 얼굴 추가 (2026-12-22)

Purpose:
학교·기관·회사 이름, 일련번호처럼 이어 쓴 숫자, 엑셀의 이름 열, 사진 속 얼굴이 있는 파일을 열 때도 개인정보 확인 알림에 포함하기 위함

Design source:
사용자 요청과 이 저장소의 기존 개인정보 확인 엔진(privacy_scan). 외부 제품이나 오픈소스의 규칙표, 사전, 모델을 가져오지 않았다. 성씨 목록은 흔히 알려진 우리나라 성씨를 직접 적은 짧은 일반 상식 목록이며 특정 데이터 집합을 복사하지 않았다

Implementation:
privacy_scan 안에 직접 작성. 기관명은 학교·기관 끝말(초등학교, 교육청 등)과 (주)·㈜·주식회사 표기를 글자 단위로 맞추고, 다른 개인정보나 조합이 함께 있을 때만 결과에 넣는다. 일련번호는 번호 이름표(일련번호, 관리번호 등) 뒤의 번호와 하이픈 없이 10자리 이상 이어 쓴 숫자를 찾고 날짜·시각을 붙여 쓴 14자리와 계좌번호로 남은 번호는 뺀다. 이름 열은 엑셀 한 열에서 성씨로 시작하는 한글 2~4자가 7할 이상이고 서로 다른 값이 둘 이상일 때만 이름 열로 본다. 사진 속 얼굴은 이미 쓰고 있는 Windows 기본 얼굴 찾기(privacy_find.rs, Windows.Media.FaceAnalysis)를 사진 한 장에 한 번 훑는 방식으로 불러 얼굴 수만 센다. 새 Rust 패키지, 모델 파일, 학습 데이터 없음. 결과에는 원문과 경로를 넣지 않고 종류·건수·위치와 알림창에 보일 파일 이름만 쓴다

External code:
없음. 의존성은 늘리지 않았다

Potential similar products:
개인정보 검출 도구는 주민등록번호, 전화번호, 이름, 기관명 등을 찾는 기능을 흔히 갖추고 있고, 사진 속 얼굴 찾기도 흔함

Difference:
목록과 규칙을 모두 이 저장소에서 처음부터 적었고, 기관명은 단독으로 알리지 않으며, 이름 열은 한 열의 비율과 서로 다른 값 수로만 판단한다. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다. 얼굴 찾기 정확도는 Windows 기능에 달려 있으며 보증하지 않는다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다

---

Feature: 개인정보 확인 알림창에서 찾은 칸을 열려 있는 엑셀에서 선택 (2026-12-22)

Purpose:
알림창의 종류 칩을 눌러 나온 목록에서 항목을 누르면, 엑셀에 열려 있는 그 파일의 해당 칸을 바로 선택해 보여 주기 위함

Design source:
사용자 요청과 윈도우가 공개한 표준 연결 방식(COM 자동화, IDispatch)의 공식 문서. 다른 제품이나 오픈소스의 코드, 구현을 가져오지 않았다. 열린 파일은 윈도우의 실행 중인 객체 목록에 파일 이름으로 올라 있다는 공개된 동작을 쓴다

Implementation:
excel_select.rs를 직접 작성. 파일 이름으로 열린 통합 문서를 찾고(못 찾으면 실행 중인 엑셀의 통합 문서 목록을 훑음), 시트를 보이게 한 뒤 Range.Select만 부른다. 내용을 고치거나 저장하거나 엑셀을 새로 띄우지 않는다. 사용자가 항목을 눌렀을 때만 동작한다. 검사 결과의 시트 번호는 통합 문서 연결 정보로 시트 이름으로 바꾼다. 새 Rust 패키지 없음. 이미 쓰는 windows 패키지(MIT 또는 Apache-2.0)의 Win32_System_Variant 기능 표시만 켰다

External code:
없음

Potential similar products:
엑셀 자동화로 셀을 고르는 프로그램은 흔하다

Difference:
검사 결과의 위치 목록과 이어서 사용자가 누른 칸만 고르고, 숨겨진 시트·행·열이나 제한된 보기에서는 사유를 알리며 아무것도 바꾸지 않는 좁은 범위. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다. 다른 프로그램을 조작하는 일이라 기관의 보안 기준 확인이 필요할 수 있다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다

---

Feature: 개인정보를 검은 칸으로 가린 사본 만들기 (2026-12-22)

Purpose:
개인정보가 있는 글 파일·워드·한글 문서를 보내거나 올리기 전에, 원본은 그대로 두고 개인정보 자리를 검은 칸(█)으로 바꾼 새 파일을 원본 옆에 만들어 주기 위함

Design source:
사용자 요청과 이 저장소의 기존 개인정보 확인 엔진(privacy_scan), 사진 가리기(privacy_mask.rs)가 원본을 덮어쓰지 않고 새 파일로 쓰는 방식. 외부 제품이나 오픈소스의 코드, 규칙을 가져오지 않았다

Implementation:
redact_copy.rs를 직접 작성. 엔진이 찾은 값(참고로만 둔 반복 번호, 기관명·이름 제외)을 긴 것부터 같은 글자 수의 블록으로 바꾼다. txt·csv·md는 글자 전체에서, docx와 hwpx는 압축 안 xml의 태그 밖 글자 조각에서만 바꾸고 태그·속성·나머지 항목은 그대로 옮긴다(hwpx의 첫 항목 mimetype은 압축하지 않은 채 유지). 같은 이름이 있으면 번호를 붙여 새로 만들고 덮어쓰지 않는다. 만든 뒤 사본을 다시 검사해 남은 개인정보 수를 알린다. 이미 쓰는 zip 패키지(MIT)만 사용하고 새 Rust 패키지는 없다

External code:
없음

Potential similar products:
문서의 개인정보를 가린 사본을 만드는 도구는 흔함

Difference:
알림창에서 한 번 눌러 원본 옆에 새 파일을 만들고, 만든 뒤 다시 검사해 남은 수를 숨김없이 알리는 좁은 범위. 글자가 여러 조각으로 나뉜 곳은 못 가릴 수 있다. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다

## 텍스트도구 (2026-12-23)

Purpose:
별도 창에서 붙여 넣은 글을 편집하고(삽입·삭제, 찾아바꾸기, 정리, 중복 제거, 정렬, 순번, 합치기·분리, 대소문자) 번호 서식, 금액 한글, 가리기, 특수문자 복사를 한다

Design source:
사용자 요청. 외부 제품 화면은 참고하지 않았다

Implementation:
textEditService.ts와 textFixService.ts를 직접 작성. 창은 text-tool 라벨의 Tauri 창이며 닫으면 없앤다. 한 줄에 값 하나씩 바꾸고 바꾸지 못한 줄은 그대로 두며 번호를 알린다. 금액의 한글 표기는 일을 빼지 않고 적는다. 넣은 값은 저장하지 않는다. 새 패키지는 없다

External code:
없음

Potential similar products:
온라인 글 정리 도구, 서식 변환 도구는 흔함

Difference:
런처 안에서 붙여 넣고 복사하는 좁은 범위. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다

특허 검토가 필요할 수 있는 구성(대조하지 않음): 한 창에서 여러 글 편집을 이어 적용하는 흐름, 붙여 넣은 번호의 모양을 판별해 일부를 가리는 규칙, 금액 숫자를 한글 표기와 함께 만드는 규칙

## 하위 화면 스킨과 메뉴 이름 검색 (2026-12-23)

Purpose:
홈에서 들어간 화면을 스킨에 맞추고, 홈 검색에서 메뉴 이름으로 바로 연다

Design source:
사용자 요청. 기존 홈 스킨의 모양(색 탭, 모눈, 시간표 칸, 창, 분필)을 이어 썼다. 외부 제품 화면은 참고하지 않았다

Implementation:
subpage-skins.css를 직접 작성. 화면 이름으로 색을 고르는 pageSection.ts, 이름·별칭 목록 menuSearch.ts. 그림 파일, 글꼴, 새 패키지는 없다

External code:
없음

Potential similar products:
테마별 화면 모양과 메뉴 검색은 런처와 업무 프로그램에 흔함

Difference:
이 런처의 스킨과 메뉴에 한정. 비슷한 사례를 검색하지 않았으므로 독창성을 주장하지 않는다

PATENT_REVIEW:
특허와 디자인권을 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다. 누른 메뉴의 색을 다음 화면에 이어 주는 구성은 특허 검토가 필요할 수 있다(대조하지 않음)

## 길잡이와 캐릭터 AI콩 (2026-12-23, 시범)

Purpose:
런처 안의 기능을 움직이는 캐릭터가 차례로 가리키며 설명한다

Design source:
사용자 요청과 사용자가 저장소에 둔 ai_kong.png의 모습(둥근 머리, 안테나, 어두운 화면, 하늘색 눈, AI 가슴표). 그 그림의 출처와 권리는 확인하지 않았다

Implementation:
SVG 도형과 그라데이션, CSS 동작을 직접 작성. 런처 화면 요소의 위치를 직접 읽어 옮긴다. 안내 문구와 순서는 guideSteps.ts에 둔다. 화면 캡처, 이미지 인식, 다른 프로그램 분석은 하지 않는다

External code:
없음

Potential similar products:
안내 캐릭터와 화면 둘러보기 말풍선은 여러 프로그램과 웹에 흔함

Difference:
이 런처의 화면에 한정. 비슷한 캐릭터·상표를 검색하지 않았으므로 독창성을 주장하지 않는다

PATENT_REVIEW:
특허·디자인권·상표를 검색하거나 대조하지 않았다. 비침해를 보장하지 않으며 법적 검토가 아니다. 캐릭터가 화면 요소를 따라 이동하며 안내하는 구성은 배포 전 특허 검토가 필요할 수 있다(대조하지 않음)

## 길잡이 자세히 보기와 10분 자동 안내 (2026-12-23)

Purpose:
오래 쓰지 않을 때 안내를 열고, 하위 화면의 기능도 설명한다

Design source:
사용자 요청

Implementation:
마지막 입력 시각을 직접 재고, 길잡이 상태에 따라 런처 안의 화면을 바꿔 그 화면의 요소를 가리킨다. 기능을 실행하지 않는다

External code:
없음

Potential similar products:
여러 앱의 첫 사용 안내(제품 둘러보기). 특정 제품의 코드, 화면, 문구를 참고하지 않았다

Differences:
런처 안 화면만 옮겨 다니며 설명한다

PATENT_REVIEW:
해당 구조에 대한 특허 조사는 하지 않았다. 비침해를 주장하지 않는다

## 첫 설치 안내 (2026-12-23)

Purpose:
처음 설치한 사람에게 홈을 알려 준다

Design source:
사용자 요청

Implementation:
환영 화면의 시작하기 뒤에 기존 길잡이를 인사말과 함께 한 번 연다

External code:
없음

Potential similar products:
여러 앱의 첫 사용 안내. 특정 제품의 코드, 화면, 문구를 참고하지 않았다

Differences:
기존 길잡이를 그대로 쓴다

PATENT_REVIEW:
새로운 구조가 없다. 특허 조사는 하지 않았다

## 길잡이 열고 닫는 회전 동작 (2026-12-23)

Purpose:
길잡이가 어디에서 나오고 어디로 들어가는지 보여 준다

Design source:
사용자 요청

Implementation:
브라우저의 Web Animations API로 위치, 회전, 크기, 투명도를 직접 지정

External code:
없음

Potential similar products:
창이 단추로 줄어드는 일반적인 화면 동작. 특정 제품의 코드나 자산을 참고하지 않았다

Differences:
런처 안의 길잡이 글자를 출발점과 도착점으로 쓴다

PATENT_REVIEW:
새로운 구조가 없다. 특허 조사는 하지 않았다

## 쉬는 AI콩과 끌어 옮기기 (2026-12-24)

Purpose:
안내하지 않을 때 홈에서 쉬고, 가리는 곳이 있으면 사용자가 옮긴다

Design source:
사용자 요청

Implementation:
브라우저의 포인터 이벤트로 위치를 옮기고 설정에 저장한다. 표정과 입 모양은 SVG와 CSS를 직접 작성

External code:
없음

Potential similar products:
화면에 떠 있는 끌 수 있는 도우미 캐릭터는 여러 프로그램에 있음. 특정 제품의 코드나 자산을 참고하지 않았다

Differences:
런처 창 안에서만 움직이고, 안내 중에 옮기면 30초 쉬었다가 다음 안내를 잇는다

PATENT_REVIEW:
특허 조사는 하지 않았다. 비침해를 주장하지 않는다

## 업그레이드 안내 창 (2026-12-28)

Purpose:
새 버전이 있으면 버전별 바뀐 내용을 보여 주고 업그레이드할지 묻는다

Design source:
사용자 요청, GitHub Releases 공개 API 문서

Implementation:
이 저장소의 릴리스 글을 읽어 별도 창에 표시하고, 스킨별 모양은 CSS를 직접 작성

External code:
없음

Potential similar products:
업데이트 전에 변경 내역을 보여 주는 창은 여러 프로그램에 있음. 특정 제품의 코드나 자산을 참고하지 않았다

Differences:
런처의 스킨이 본뜬 사물(서류철, 시간표, 칠판 등) 모양으로 버전 목록을 그린다

PATENT_REVIEW:
특허 조사는 하지 않았다. 비침해를 주장하지 않는다

## 참고 사이트 우선 검색 (2026-12-29)

Purpose:
사용자가 등록한 참고 사이트를 홈 검색에서 먼저 찾는다

Design source:
사용자 요청, 공개 Model Context Protocol 규격(initialize, tools/list, tools/call), 교행노트가 공개한 MCP 안내(https://ghnote.net/ai/gyohaeng-mcp.html)

Implementation:
기존 WinHTTP 처리에 POST를 더하고, 응답의 results 목록에서 같은 사이트의 제목·요약·주소만 읽는다. 창구가 없으면 사이트 검색 주소나 구글 site: 주소를 브라우저로 연다

External code:
없음. 새 라이브러리 없음

Potential similar products:
등록한 검색 엔진으로 검색어를 넘기는 기능은 웹 브라우저와 런처에 흔하다. 특정 제품의 코드나 화면을 참고하지 않았다

Differences:
사이트를 등록할 때 표시 방식을 시험해 정하고, 누를 때만 보내며, 이메일·긴 번호가 든 검색어는 보내지 않는다

PATENT_REVIEW:
특허 조사는 하지 않았다. 비침해를 주장하지 않는다. 교행노트 MCP의 다른 앱 이용 조건은 안내에 없어 배포 전 운영자 확인이 필요하다

## 참고 사이트 결과 창과 MCP 확장 (2026-12-29)

Purpose:
검색란이 있는 사이트의 결과를 바로 보여 주고, MCP 창구 주소와 세션 방식을 넓힌다

Design source:
사용자 요청, HTML form 의 GET 전송 규칙, 공개 Model Context Protocol 의 Streamable HTTP 세션 헤더, Tauri 창 API

Implementation:
사이트의 GET 검색 form 으로 결과 주소를 만들어 권한 없는 별도 창에서 연다. 사이트 화면을 읽어 옮기지 않는다

External code:
없음. 새 라이브러리 없음

Potential similar products:
검색어를 사이트 검색 주소에 넣어 여는 기능은 브라우저와 런처에 흔하다. 특정 제품의 코드나 화면을 참고하지 않았다

Differences:
등록할 때 MCP 창구와 검색 form 을 차례로 시험해 표시 방식을 정한다

PATENT_REVIEW:
특허 조사는 하지 않았다. 비침해를 주장하지 않는다

### 참고 사이트 결과 바로 펼치기 (2026-12-29)

- 목적: 단추를 누르지 않고 검색 결과에서 참고 사이트 내용을 본다.
- 설계 근거: 사용자 요청. 기존 검색 결과 묶음(관련 업무) 아래에 같은 모양으로 둔다.
- 구현: 1초 입력 대기 후 MCP 사이트만 자동 전송. 외부 코드 복사 없음.

### 참고 사이트 결과 창 자동 열기 (2026-12-29)

- 목적: 검색만으로 참고 사이트의 실제 검색 화면을 본다.
- 설계 근거: 사용자 요청. 사이트의 /api/ 는 robots.txt 로 막혀 있어 읽지 않고 공개 검색 화면을 그대로 연다.
- 구현: 런처 옆 외부 웹뷰 창, 앱 권한 없음. 외부 코드 복사 없음.

### 참고 사이트 결과 창 자동 열기 제거 (2026-12-29)

- 사용자 요청으로 자동 열기를 없앴다. 「결과 보기」를 누를 때 런처 옆에 연다. 외부 코드 복사 없음.

### 단축키: Edge 즐겨찾기 모음 표시·숨기기 (2026-12-31)

- 목적: 단축키 목록에서 눌러 열려 있는 Edge의 즐겨찾기 모음을 켜거나 끈다.
- 설계 근거: 사용자 요청. Edge의 공개된 단축키 Ctrl+Shift+B 와 Windows 공개 API(EnumWindows, SetForegroundWindow, SendInput).
- 구현: 가장 위의 msedge.exe 창을 앞으로 가져온 것을 확인한 뒤 키를 보낸다. Edge 설정 파일·정책은 건드리지 않는다.
- 외부 코드 복사: 없음. 새 crate 없음(기존 `windows` 0.61, MIT OR Apache-2.0, 에 feature `Win32_UI_Input_KeyboardAndMouse` 추가). 로고·아이콘 사용 없음.
- 유사 제품: 런처나 매크로 도구가 단축키를 대신 보내는 것은 흔하다. 특정 제품의 코드나 화면을 참고하지 않았다.
- PATENT_REVIEW: 특허 조사는 하지 않았다. 비침해를 주장하지 않는다. 새로운 구조는 없다.

### 개인정보 보호: 표·칸 이름표 확인 (2026-12-31)

- 목적: 성명·명단·번호·계좌 같은 이름표의 아래 칸과 옆 칸을 살피고, 애매한 것은 「확인 필요」로 알린다.
- 설계 근거: 사용자 요청. 이 저장소의 기존 검사 구조. 낱말 목록은 학교 문서의 일반 용어로 직접 작성했다.
- 구현: `privacy_scan/cells.rs`. 확인 필요는 점수를 더하지 않는다.
- 외부 코드·규칙 목록 복사: 없음. 새 라이브러리 없음.
- PATENT_REVIEW: 특허 조사는 하지 않았다. 비침해를 주장하지 않는다.

### 컴퓨터 이름/도메인 변경 창 열기 (2026-12-31)

- 목적: 시스템 속성의 [변경]을 따로 누르지 않고 변경 창까지 연다.
- 설계 근거: 사용자 요청. Windows 공개 API(ShellExecuteW runas, EnumChildWindows, BM_CLICK).
- 구현: `rename_dialog.rs`. 런처를 도우미로 권한 상승해 SystemPropertiesComputerName.exe를 열고 [변경] 단추를 누른다. 이름 입력·저장은 하지 않는다. 변경 창이 뜨면 시스템 속성은 숨기고, 변경 창을 닫으면 함께 닫는다.
- 외부 코드 복사: 없음. 새 라이브러리 없음.
- PATENT_REVIEW: 특허 조사는 하지 않았다. 비침해를 주장하지 않는다.

### 개인정보 보호: PDF 글자 인식 (2026-12-31)

- 목적: 글자를 뽑지 못하는 PDF에서도 개인정보 후보를 찾는다.
- 설계 근거: 사용자 요청. Windows 공개 API(Windows.Data.Pdf, Windows.Media.Ocr).
- 구현: `privacy_scan/read/pdf_ocr.rs`. 쪽을 두 크기로 그려 이름표를 더 알아본 쪽을 쓰고, 낱말 위치로 줄과 칸을 다시 만든다. 그림과 글은 메모리에만 둔다.
- 외부 코드 복사: 없음. 새 crate 없음(기존 `windows` 0.61, MIT OR Apache-2.0, 에 feature `Data_Pdf` 추가).
- PATENT_REVIEW: 특허 조사는 하지 않았다. 비침해를 주장하지 않는다.

### 내 문서 문장 검색 화면과 띄어쓰기 무시 (2026-12-31)

- 목적: 런처 검색창에서 문서 속 문장을 띄어쓰기·줄바꿈이 달라도 찾고, 찾을 곳을 쉽게 정한다.
- 설계 근거: 사용자 요청과 저장소의 시안 `docs/sentence-search-preview.html`. 기존 「내 문서 검색」 색인 구조.
- 구현: 공백을 뺀 글자 3개 단위의 HMAC 조각(색인 판 2), 파일당 문장 2개와 찾은 곳 수, 문서·다운로드·바탕 화면 켜기. 모양은 스킨 색 토큰(`--color-hit` 추가)을 쓴다. 색인 삭제 구문을 `DELETE FROM docs_fts`로 고쳤다.
- 외부 코드 복사: 없음. 새 라이브러리 없음.
- 비슷한 기존 제품: Windows 검색, Everything 등 문서·파일 검색 도구. 화면과 코드는 가져오지 않았다. 차이: 사용자가 켠 폴더만 읽고, 문장을 색인에 저장하지 않고, 개인정보 형식을 색인 전에 뺀다.
- PATENT_REVIEW: 특허 조사는 하지 않았다. 비침해를 주장하지 않는다.
