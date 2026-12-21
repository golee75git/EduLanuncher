import { Download } from "lucide-react";
import { SITE_CONFIG } from "../config";

const REQUIREMENTS = [
  "개인 사용 PC에만 설치하세요. 공용 PC·실습실·다른 사람 계정에는 설치하지 않습니다.",
  "런처는 컴퓨터에 있는 파일이나 폴더를 삭제하지는 않습니다.",
  "Windows 10 또는 11, 64비트(x64)",
  "현재 사용자 폴더에 설치 (관리자 권한 불필요)",
  "Microsoft Edge WebView2 Runtime",
] as const;

const STEPS = [
  "아래 버튼으로 최신 설치 파일을 받습니다.",
  `${SITE_CONFIG.setupFile} 또는 ${SITE_CONFIG.setupFileDated} 를 실행합니다. 현재 사용자 폴더에 설치됩니다.`,
  "설치가 끝나면 프로그램이 바로 실행되고 패널이 열립니다. 시작 시 자동 실행·창 표시는 기본으로 켜져 있으며, 시작 때 보인 창은 다른 프로그램의 글자 입력을 가져가지 않습니다. 설정에서 바꿀 수 있습니다. 백업 저장, 백업 가져오기, 처음 설치 상태로, 프로그램 제거는 설정의 백업 및 관리에 있습니다. 홈 검색에 제거를 치면 관련 도구에 프로그램 제거 단추가 나옵니다. 컴퓨터의 문서와 사진은 지우지 않습니다. 업그레이드 안내로 연 제거 창에서 애플리케이션 데이터 삭제를 켜면, 그 칸 아래 안내대로 런처에 추가한 프로그램·폴더, 메모, 설정이 지워지고 처음 상태로 설치됩니다. 가져온 폴더와 파일은 지워지지 않습니다. 탐색기에 런처 폴더 표시는 기본으로 켜져 있습니다. 탐색기 왼쪽에 런처가 생기고 그 아래에 넣어 둔 폴더가 나옵니다. 끄면 그 항목만 빠지고, PC의 폴더는 지워지지 않습니다. 이전에 빠른 액세스에 고정했던 폴더는 한 번 해제합니다. 홈의 공지·사이트·프로그램·파일·폴더는 추가 단추 왼쪽의 삼각형으로 순서를 바꾸고 감출 수 있습니다. 홈 메모의 감추기를 누르면 그 칸이 빠지고 메모 보이기가 남습니다. 메모 글은 지우지 않습니다.",
  "결재 건수는 설정에서 결재 건수 표시를 켠 뒤에 나옵니다. 익스플로어 Edge 주소창에 edge://extensions 를 입력하세요. 크롬브라우저는 chrome://extensions/를 입력하세요. 설정에 나온 폴더를 한 번 불러 주세요. K-에듀파인은 결재(긴급)과 문서진행을 나누고, eduptl.kr 에 로그인된 화면에서도 그 두 숫자를 봅니다. 나이스는 eduptl.kr 과 neis.go.kr 을 함께 보고, 교육행정데이터통합관리는 내부승인(요청)입니다. 이미 불러 둔 확장은 그 카드의 다시 로드를 누르고 업무 화면을 새로고침합니다. 업무 창이 내려가 있거나 가려져 있어도 Edge와 그 탭이 열려 있으면 약 1분마다 다시 읽습니다. 가려진 창은 다시 열지 않고, 건수 글자를 못 읽으면 마지막 건수를 유지합니다. 앞에 있는 창에서 건수 글자가 없으면 로그인 안됨입니다. 건수가 읽힌 항목과 로그인 안됨은 배경색이 다릅니다. 확장 파일 세 개가 설치본과 다르면 다시 두고 홈 건수 줄에 안내합니다. 바로가기 Pack과 백업은 고른 뒤에 넣습니다. 패널을 열어 본 건수는 내려도 깜빡이지 않고, 내려진 동안 건수가 늘면 작업표시줄 단추가 깜빡입니다. 깜빡임이 싫으면 설정의 결재 건수가 늘면 작업표시줄 깜빡이기를 끄세요. 기본은 켜짐이며, 꺼도 건수는 그대로 보입니다. 나이스 칸은 설정에서 미결/협조함까지 열기를 켜면(기본 꺼짐) 열린 나이스 화면에서 미결/협조함 메뉴를 한 번 눌러 줍니다. 업무 화면의 메뉴를 대신 누르는 기능이라 기관의 보안 기준을 확인한 뒤 켜세요. 건수 칸을 누르면 브라우저에서 그 사이트가 열립니다. K-에듀파인 결재는 로그인돼 있으면 결재대기 목록 https://klef.gwe.go.kr/bms/cz/cb/viw/retrieveSanctnWaitDocList.do 로 바로 열리고(로그인 안됨이면 첫 화면), 진행은 https://klef.gwe.go.kr/keris_ui/main.do , 나이스는 https://gwe.neis.go.kr , 교육행정데이터통합관리는 https://gwe.edmgr.kr 입니다. 앱은 그 페이지의 글과 쿠키를 받지 않습니다.",
  "이미 설치되어 있으면 이전 버전을 교체한 뒤 다시 실행합니다.",
] as const;

export function DownloadPage() {
  return (
    <div className="space-y-8">
      <section className="max-w-2xl space-y-3">
        <h1 className="text-2xl font-semibold text-desk">데스크톱 다운로드</h1>
        <p className="rounded-lg border border-line bg-card px-4 py-3 text-sm leading-relaxed text-desk">
          <strong className="font-semibold">개인 사용 PC에만 설치하세요.</strong> 공용 PC·실습실·다른 사람
          계정에는 설치하지 않습니다. 목록은 설치한 컴퓨터에만 남습니다.
          <br />
          개발중인 버전으로 오류가 있을 수 있습니다.
          <br />
          런처는 컴퓨터에 있는 파일이나 폴더를 삭제하지는 않습니다.
        </p>
        <p className="text-sm leading-relaxed text-quiet">
          {SITE_CONFIG.displayName}는 이 PC에 설치하는 Windows 프로그램입니다. 설치 파일은 아래 버튼으로 받습니다.
        </p>
      </section>

      <section className="card-surface flex flex-col gap-4 p-6 sm:flex-row sm:items-center sm:justify-between">
        <div>
          <p className="text-sm font-semibold">{SITE_CONFIG.displayName} · Windows</p>
          <p className="mt-1 text-sm text-quiet">
            {SITE_CONFIG.setupFile}
            <br />
            {SITE_CONFIG.setupFileDated}
          </p>
          <p className="mt-1 text-sm text-quiet">x64 · 현재 사용자 설치 · WebView2 필요</p>
        </div>
        <div className="flex w-full flex-col gap-2 sm:w-auto">
          <a className="btn-primary w-full sm:w-auto" href={SITE_CONFIG.setupDownloadUrl} rel="noreferrer" target="_blank">
            <Download className="h-4 w-4" />
            최신 설치 파일
          </a>
          <a className="btn-secondary w-full sm:w-auto" href="/install-manual.pdf" download="설치매뉴얼.pdf">
            <Download className="h-4 w-4" />
            설치 매뉴얼
          </a>
        </div>
      </section>

      <section className="grid gap-4 sm:grid-cols-2">
        <article>
          <h2 className="text-sm font-semibold">설치 조건</h2>
          <ul className="mt-3 list-disc space-y-1.5 pl-5 text-sm leading-relaxed text-quiet">
            {REQUIREMENTS.map((line) => (
              <li key={line}>{line}</li>
            ))}
          </ul>
        </article>
        <article>
          <h2 className="text-sm font-semibold">설치 순서</h2>
          <ol className="mt-3 list-decimal space-y-1.5 pl-5 text-sm leading-relaxed text-quiet">
            {STEPS.map((step) => (
              <li key={step}>{step}</li>
            ))}
          </ol>
        </article>
      </section>

      <section className="max-w-2xl space-y-3">
        <h2 className="text-sm font-semibold">여는 방법</h2>
        <p className="text-sm leading-relaxed text-quiet">
          설치 후 트레이 아이콘을 클릭하거나, 어디서든 <kbd className="rounded border border-line bg-card px-1.5 py-0.5 text-desk">Ctrl</kbd>
          {" + "}
          <kbd className="rounded border border-line bg-card px-1.5 py-0.5 text-desk">Alt</kbd>
          {" + "}
          <kbd className="rounded border border-line bg-card px-1.5 py-0.5 text-desk">E</kbd>
          로 패널을 엽니다. 창을 닫으면 종료되지 않고 트레이로 돌아갑니다.
        </p>
      </section>
    </div>
  );
}
