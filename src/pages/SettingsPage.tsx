import { invoke } from "@tauri-apps/api/core";
import { ArrowLeft } from "lucide-react";
import { useEffect, useState } from "react";
import { APP_CONFIG } from "../config/app";
import { COMMON_WORK_TOOLS } from "../data/sampleTools";
import { forgetDocIndex } from "../services/documentSearchService";
import {
  saveKeptSearches,
  saveMemo,
  saveNotices,
  saveRecentTopics,
  saveTimers,
  saveTodos,
  saveTools,
} from "../services/storageService";
import { EMPTY_COUNTDOWN, EMPTY_STOPWATCH } from "../services/timerService";
import { EMPTY_MEMO } from "../types/memo";
import { EMPTY_NOTICES } from "../types/notice";
import { useMemoStore } from "../stores/memoStore";
import { useNoticeStore } from "../stores/noticeStore";
import { useRecentTopicStore } from "../stores/recentTopicStore";
import { useTimerStore } from "../stores/timerStore";
import { useTodoStore } from "../stores/todoStore";
import type { LauncherPack } from "../data/educationPack";
import { applyPackFromPath, applyPackFromText, isWorkHandoverPack } from "../services/applyNoticePack";
import { launchQuickUrl } from "../services/launcherService";
import { refreshVerifiedKnowledge } from "../services/knowledgeSync";
import { findNewerRelease, installNewerRelease, releaseSetupAddress } from "../services/releaseCheckService";
import { buildLauncherBackup, parseLauncherBackup, type LauncherBackup } from "../services/backupService";
import { buildLauncherPack } from "../services/launcherPackService";
import { parseNoticePack, readJsonFile, writeJsonFile } from "../services/noticePackService";
import { pickOpenFiles, pickSaveFile } from "../services/savePick";
import type { HandoverBox } from "../services/workHandoverService";
import type { NoticePack } from "../types/notice";
import { usePilotManualStore } from "../services/pilotManual";
import { useSettingsStore } from "../stores/settingsStore";
import { useToolStore } from "../stores/toolStore";
import { DocumentSearchSettings } from "../components/DocumentSearchSettings";
import { loadOrgPolicy, type OrgPolicy } from "../services/orgPolicy";
import {
  desktopShell,
  placePanelAbove,
  placePanelShade,
  readPanelFace,
} from "../services/windowService";
import { DEFAULT_SETTINGS, PANEL_SKIN_OPTIONS, asUiFont, type LauncherPosition, type ListColumns, type PanelSkin, type ScanAlertPlace } from "../types/settings";

async function restoreFreshInstall(): Promise<void> {
  await forgetDocIndex();
  const tools = COMMON_WORK_TOOLS.map((tool) => ({ ...tool, origin: "local" as const }));
  useToolStore.getState().hydrate(tools);
  await saveTools(useToolStore.getState().tools);
  useTodoStore.getState().hydrate([]);
  await saveTodos([]);
  const openIds = [...useMemoStore.getState().openIds];
  useMemoStore.getState().hydrate(EMPTY_MEMO);
  for (const id of openIds) {
    useMemoStore.getState().setNoteOpen(id, false);
  }
  await saveMemo(EMPTY_MEMO);
  useNoticeStore.getState().hydrate(EMPTY_NOTICES);
  await saveNotices(EMPTY_NOTICES);
  useRecentTopicStore.getState().hydrate([]);
  await saveRecentTopics([]);
  await saveKeptSearches([]);
  useTimerStore.getState().resetCountdown();
  useTimerStore.getState().resetStopwatch();
  const timers = { countdown: { ...EMPTY_COUNTDOWN }, stopwatch: { ...EMPTY_STOPWATCH } };
  useTimerStore.setState({ ...timers, alarmActive: false });
  await new Promise((resolve) => window.setTimeout(resolve, 50));
  await saveTimers(timers);
  await useSettingsStore.getState().update(DEFAULT_SETTINGS);
}

function PilotManualToggle() {
  const enabled = usePilotManualStore((state) => state.enabled);
  return (
    <label className="flex items-center gap-2 text-sm text-desk">
      <input
        type="checkbox"
        checked={enabled}
        onChange={(event) => usePilotManualStore.getState().setEnabled(event.target.checked)}
      />
      개발용 병가·질병휴직 시범 매뉴얼
    </label>
  );
}

interface SettingsPageProps {
  onBack: () => void;
  onWriteNotices: () => void;
  onWriteSharePack: () => void;
  onTopicReview: () => void;
  onHandbook: () => void;
  onNoticePack: (pack: NoticePack, sitePack?: LauncherPack) => void;
  onToolPack: (pack: LauncherPack) => void;
  onBackup: (backup: LauncherBackup) => void;
  onHandoverBox: (box: HandoverBox) => void;
}

export function SettingsPage({
  onBack,
  onWriteNotices,
  onWriteSharePack,
  onTopicReview,
  onHandbook,
  onNoticePack,
  onToolPack,
  onBackup,
  onHandoverBox,
}: SettingsPageProps) {
  const settings = useSettingsStore((state) => state.settings);
  const shortcutNote = useSettingsStore((state) => state.shortcutNote);
  const update = useSettingsStore((state) => state.update);
  const tools = useToolStore((state) => state.tools);
  const [packMessage, setPackMessage] = useState("");
  const [noticeMessage, setNoticeMessage] = useState("");
  const [shareMessage, setShareMessage] = useState("");
  const [ossText, setOssText] = useState("");
  const [ossError, setOssError] = useState("");
  const [backupMessage, setBackupMessage] = useState("");
  const [newerRelease, setNewerRelease] = useState<string | null>(null);
  const [upgradeNote, setUpgradeNote] = useState("");
  const [policy, setPolicy] = useState<OrgPolicy | null>(null);
  const [panelAbove, setPanelAbove] = useState(false);
  const [panelShade, setPanelShade] = useState(100);
  const [panelFaceNote, setPanelFaceNote] = useState("");
  const [deskNote, setDeskNote] = useState("");
  const [installedFonts, setInstalledFonts] = useState<string[]>([]);
  const [pcStep, setPcStep] = useState<"" | "fresh" | "remove">("");
  const [pcNote, setPcNote] = useState("");
  const [searchKey, setSearchKey] = useState(0);
  const panelDesktop = desktopShell();

  useEffect(() => {
    if (!panelDesktop) {
      return;
    }
    let alive = true;
    void invoke<string[]>("installed_font_names")
      .then((names) => {
        if (!alive || !Array.isArray(names)) {
          return;
        }
        const clean = names.filter((name) => asUiFont(name) === name);
        setInstalledFonts(clean);
        const chosen = useSettingsStore.getState().settings.uiFont;
        if (chosen && !clean.includes(chosen)) {
          void useSettingsStore.getState().update({ uiFont: "" });
        }
      })
      .catch(() => setInstalledFonts([]));
    return () => {
      alive = false;
    };
  }, [panelDesktop]);

  useEffect(() => {
    void loadOrgPolicy().then(setPolicy);
    if (!panelDesktop) {
      return;
    }
    void readPanelFace()
      .then((face) => {
        setPanelAbove(face.above);
        setPanelShade(Math.round(face.shade * 100));
      })
      .catch(() => {
        setPanelFaceNote("이 창 상태를 읽지 못했습니다.");
      });
  }, [panelDesktop]);

  return (
    <div className="flex h-full flex-col bg-paper">
      <header className="flex items-center gap-2 px-3 pt-3">
        <button type="button" className="icon-btn" onClick={onBack} aria-label="뒤로">
          <ArrowLeft className="h-4 w-4" />
        </button>
        <h1 className="text-[15px] font-semibold text-desk">설정</h1>
      </header>
      <div className="flex-1 space-y-4 overflow-y-auto p-3">
        <SettingsCard title="시작">
          <Toggle
            label="시작 시 자동 실행"
            checked={settings.autoStart}
            onChange={(autoStart) => void update({ autoStart })}
          />
          <Toggle
            label="탐색기에 런처 폴더 표시"
            checked={settings.explorerTree}
            onChange={(explorerTree) => void update({ explorerTree })}
          />
          <Toggle
            label="시작 시 창 표시"
            checked={settings.showWindowOnLaunch}
            onChange={(showWindowOnLaunch) => void update({ showWindowOnLaunch })}
          />
          <Toggle
            label="시작할 때 새 버전 확인"
            checked={settings.checkUpdatesOnLaunch}
            locked={policy?.disableStartupUpdate}
            onChange={(checkUpdatesOnLaunch) => void update({ checkUpdatesOnLaunch })}
          />
          <button
            type="button"
            className="btn-secondary"
            aria-label="새 버전 지금 확인"
            disabled={!panelDesktop}
            onClick={() => {
              if (!panelDesktop) {
                return;
              }
              void findNewerRelease().then((tag) => setNewerRelease(tag));
            }}
          >
            지금 확인
          </button>
          <Toggle
            label="시작할 때 업무자료 받기"
            checked={settings.fetchKnowledgeOnLaunch}
            locked={policy?.disableStartupKnowledge}
            onChange={(fetchKnowledgeOnLaunch) => void update({ fetchKnowledgeOnLaunch })}
          />
          <button
            type="button"
            className="btn-secondary"
            aria-label="업무자료 지금 확인"
            onClick={() => void refreshVerifiedKnowledge()}
          >
            지금 확인
          </button>
        </SettingsCard>

        <SettingsCard title="런처">
          <label className="block text-sm text-desk">
            런처 위치
            <select
              className="field-input"
              value={settings.launcherPosition}
              onChange={(event) =>
                void update({ launcherPosition: event.target.value as LauncherPosition })
              }
            >
              <option value="bottom-right">오른쪽 아래</option>
              <option value="center">화면 중앙</option>
            </select>
          </label>
          <ShortcutField
            value={settings.globalShortcut}
            note={shortcutNote}
            onSave={(globalShortcut) => void update({ globalShortcut })}
          />
          <NumberField
            label="즐겨찾기 표시 개수"
            value={settings.favoriteCount}
            min={3}
            max={12}
            onChange={(favoriteCount) => void update({ favoriteCount })}
          />
          <NumberField
            label="최근 사용 표시 개수"
            value={settings.recentCount}
            min={3}
            max={10}
            onChange={(recentCount) => void update({ recentCount })}
          />
          <Toggle
            label="Todo 완료항목 표시"
            checked={settings.showCompletedTodos}
            onChange={(showCompletedTodos) => void update({ showCompletedTodos })}
          />
          <Toggle
            label="결재 건수 표시"
            checked={settings.showDeskCounts}
            onChange={(showDeskCounts) => {
              setDeskNote("");
              void update({ showDeskCounts }).then(async () => {
                try {
                  await invoke("set_desk_watch", { on: showDeskCounts });
                } catch {
                  setDeskNote("결재 건수 표시를 바꾸지 못했습니다.");
                  return;
                }
                if (!showDeskCounts) return;
                try {
                  const place = await invoke<{ folder: string; edge: boolean }>("desk_watch_place");
                  setDeskNote(
                    `익스플로어 Edge 주소창에 edge://extensions 를 입력하세요. 크롬브라우저는 chrome://extensions/를 입력하세요. 개발자 모드를 켜고, 압축 해제한 확장 프로그램 로드로 이 폴더를 한 번 불러 주세요. 이미 불러 두었으면 그 카드의 다시 로드를 누르고 업무 화면을 새로고침하세요. ${place.folder}`,
                  );
                } catch {
                  setDeskNote("결재 건수 확장 폴더를 준비하지 못했습니다.");
                }
              });
            }}
          />
          {deskNote ? <p className="text-xs leading-5 text-quiet">{deskNote}</p> : null}
          <Toggle
            label="파일 열 때 개인정보 확인"
            checked={settings.scanOnOpen}
            onChange={(scanOnOpen) => void update({ scanOnOpen })}
          />
          <label className="block text-sm text-desk">
            알림창 위치
            <select
              className="field-input"
              value={settings.scanAlertPlace}
              onChange={(event) => void update({ scanAlertPlace: event.target.value as ScanAlertPlace })}
            >
              <option value="near">파일 창 가까이</option>
              <option value="corner">화면 오른쪽 아래</option>
            </select>
          </label>
          <p className="text-xs leading-5 text-quiet">
            파일 창 가까이는 열린 창의 오른쪽 아래 구석에 띄우고, 창을 찾지 못하면 오른쪽 아래에 띄웁니다. 알림창 위쪽 제목 줄을 끌면 옮길 수 있고, 옮긴 만큼은 이번 실행 동안 기억합니다.
          </p>
          <p className="text-xs leading-5 text-quiet">
            런처에서 파일을 열거나, 런처에 등록한 폴더 안의 파일을 탐색기 등에서 열면 내용에 개인정보로 보이는 것이 있는지 이 PC 안에서만 살펴보고, 있을 때만 알립니다. 폴더 안의 파일은 새로 열린 창의 제목에 그 파일 이름이 있는지와 윈도우의 최근 항목 기록으로 알아내므로 열고 1~2초 뒤에 알리며, 제목에 파일 이름이 나오지 않는 프로그램은 알리지 못합니다. 창 제목은 등록한 폴더 안 파일 이름과 맞는지만 보고 저장하지 않습니다. 알림에는 파일 이름과 개인정보 종류·건수만 담고 내용은 담지 않습니다. 파일이 바뀌지 않았어도 열 때마다 점검해 알리며, 그 파일이 열려 있는 동안 알림을 두었다가 파일을 닫으면 같이 닫습니다. 엑셀은 모든 시트를 점검합니다. 한글(hwpx)·엑셀·워드·PDF·텍스트 파일이 대상이며, 주민등록번호·전화번호 같은 개인정보 외에 일련번호, 엑셀의 이름 열, 그리고 다른 개인정보와 함께 있는 학교·기관·회사 이름도 찾습니다. 사진(jpg·png·bmp)은 얼굴이 있으면 알리며, 윈도우의 얼굴 찾기를 쓸 수 있는 PC에서만 됩니다.
          </p>
          <Toggle
            label="나이스 건수 칸을 누르면 미결/협조함까지 열기"
            checked={settings.deskMenuGo}
            disabled={!settings.showDeskCounts}
            onChange={(deskMenuGo) => {
              void update({ deskMenuGo }).then(async () => {
                try {
                  await invoke("set_desk_go", { on: deskMenuGo });
                } catch {
                  setDeskNote("메뉴 열기 설정을 바꾸지 못했습니다.");
                }
              });
            }}
          />
          <Toggle
            label="결재 건수가 늘면 작업표시줄 깜빡이기"
            checked={settings.deskCountFlash}
            disabled={!settings.showDeskCounts}
            onChange={(deskCountFlash) => {
              void update({ deskCountFlash }).then(async () => {
                try {
                  await invoke("set_desk_flash", { on: deskCountFlash });
                } catch {
                  setDeskNote("깜빡임 설정을 바꾸지 못했습니다.");
                }
              });
            }}
          />
          <Toggle
            label="다른 창보다 앞에"
            checked={panelAbove}
            disabled={!panelDesktop}
            onChange={(above) => {
              const previous = panelAbove;
              setPanelAbove(above);
              setPanelFaceNote("");
              void placePanelAbove(above).catch(() => {
                setPanelAbove(previous);
                setPanelFaceNote("이 창을 앞에 두지 못했습니다. 이전 상태로 되돌렸습니다.");
              });
            }}
          />
          <label className="block text-sm text-desk">
            패널 진하기 {panelShade}
            <input
              className="field-input"
              type="range"
              min={60}
              max={100}
              step={5}
              value={panelShade}
              disabled={!panelDesktop}
              aria-label="패널 진하기"
              onChange={(event) => {
                const next = Number(event.target.value);
                const previous = panelShade;
                if (!Number.isFinite(next)) {
                  return;
                }
                setPanelShade(next);
                setPanelFaceNote("");
                void placePanelShade(next / 100).catch(() => {
                  setPanelShade(previous);
                  setPanelFaceNote("패널 진하기를 바꾸지 못했습니다. 이전 상태로 되돌렸습니다.");
                });
              }}
            />
          </label>
          <p className="text-xs leading-5 text-quiet">
            이번 실행 동안만 유지됩니다. 다시 실행하면 원래대로 돌아갑니다. 트레이로 닫으면 패널도 사라집니다.
            클릭은 이 창이 받습니다. 다른 프로그램과 화면 밝기는 바꾸지 않습니다.
            {panelDesktop ? "" : " 설치한 프로그램에서만 바뀝니다."}
          </p>
          {panelFaceNote ? <p className="text-xs leading-5 text-quiet">{panelFaceNote}</p> : null}
        </SettingsCard>

        <SettingsCard title="보기">
          <p className="text-xs leading-5 text-quiet">
            서류·밝은 화면·어두운 화면은 패널 안 색만 바꿉니다. 청록 모던과 청록 모던 (어둡게)도 같은 홈 배치에서 색만 바꿉니다. 카드형 홈 배치의 색은 서류입니다. 창 테두리는 Windows가 그립니다.
          </p>
          <label className="block text-sm text-desk">
            화면 글꼴
            <select
              className="field-input"
              value={installedFonts.includes(settings.uiFont) ? settings.uiFont : ""}
              onChange={(event) => void update({ uiFont: event.target.value })}
            >
              <option value="">Windows 기본</option>
              {installedFonts.map((name) => (
                <option key={name} value={name}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <p className="text-xs leading-5 text-quiet">
            설치본에는 글꼴 파일이 없습니다. 처음에는 이 PC의 Windows 기본 글꼴을 씁니다. 목록은 이 PC에 설치된
            글꼴 이름만 보여 주고, 고른 이름은 이 PC에만 남습니다. 그 글꼴이 없으면 다시 Windows 기본 글꼴로
            돌아갑니다. 사진에 올리는 글자는 이 목록과 따로이며, 글꼴 파일을 넣지 않습니다.
          </p>
          <label className="block text-sm text-desk">
            기본 스킨
            <select
              className="field-input"
              value={settings.panelSkin}
              onChange={(event) => void update({ panelSkin: event.target.value as PanelSkin })}
            >
              {PANEL_SKIN_OPTIONS.map((item) => (
                <option key={item.id} value={item.id}>
                  {item.hint ? `${item.label} · ${item.hint}` : item.label}
                </option>
              ))}
            </select>
          </label>
          <label className="block text-sm text-desk">
            모두 목록 열
            <select
              className="field-input"
              value={settings.listColumns}
              onChange={(event) =>
                void update({ listColumns: Number(event.target.value) as ListColumns })
              }
            >
              <option value={1}>1열</option>
              <option value={2}>2열</option>
            </select>
          </label>
          <p className="text-xs leading-5 text-quiet">
            모두 화면과 홈 자주 사용하는 도구의 열입니다. 1열은 그대로 두고, 2열을 고르고 패널을 가로로 넓히면(약 560px 이상) 3열로 보입니다. 다시 실행하거나 업데이트한 뒤에도 고른 1열·2열은 그대로입니다.
          </p>
          <Toggle
            label="홈 검색 빈 구역 숨김"
            checked={settings.hideEmptySearchGroups}
            onChange={(hideEmptySearchGroups) => void update({ hideEmptySearchGroups })}
          />
          <p className="text-xs leading-5 text-quiet">
            기본은 끕니다. 켜면 홈 검색에서 일치가 없는 구역을 숨깁니다. 구역 순서는 그대로입니다. 이 PC
            폴더는 한 글자일 때 두 글자 안내를 남기고, 두 글자 이상에서만 빈 결과를 숨깁니다.
          </p>
          <Toggle
            label="10분 동안 안 쓰면 AI콩 안내"
            checked={settings.idleGuide}
            onChange={(idleGuide) => void update({ idleGuide })}
          />
          <p className="text-xs leading-5 text-quiet">
            기본은 켭니다. 홈이 보이는 상태에서 런처에 마우스와 키보드를 10분 동안 쓰지 않으면 AI콩이 자동 안내를 한 번 하고 들어갑니다.
          </p>
        </SettingsCard>

        <SettingsCard title="고급">
          <label className="flex items-center justify-between gap-3 text-sm text-desk">
            관리자 도구 사용
            <input type="checkbox" checked={false} disabled className="h-4 w-4" />
          </label>
          <p className="text-xs leading-5 text-quiet">정보화기기검색, IP사용 검색</p>
          <p className="text-xs leading-5 text-quiet">사용하려면 개발자에게 문의</p>
          {policy?.disableAdminTools ? <p className="text-xs text-quiet">관리자가 설정함</p> : null}
        </SettingsCard>

        <DocumentSearchSettings key={searchKey} />

        <SettingsCard title="바로가기 Pack">
          <p className="text-xs leading-5 text-quiet">
            이 PC에서 넣은 바로가기를 Pack으로 나눠 줍니다. 사이트에서 그림을 받아오지 않습니다.
            가져올 때는 새 바로가기와 빈 주소를 고릅니다. 프로그램·파일·폴더는 한 번 더 확인합니다.
            브라우저 주소나 .url 바로가기를 패널에 놓아도 넣습니다.
            처음 설치에는 사이트·프로그램·파일·폴더가 비어 있습니다. 할 일도 비어 있습니다. 업무도구에는 글자 넣기, 사진 모자이크, 사진 용량 줄이기, QR코드 넣기, PDF 도구, PDF를 엑셀로, 엑셀 취합, 엑셀 값 채우기가 있고, 컴퓨터도구, 업무자료, 텍스트도구는 앱에 있습니다.
          </p>
          <button
            type="button"
            className="btn-primary"
            onClick={() => {
              void (async () => {
                try {
                  const selected = await pickOpenFiles("pack");
                  const file = selected[0];
                  if (!file) {
                    return;
                  }
                  const result = await applyPackFromPath(file.id);
                  if (result.mode === "work-handover") {
                    onHandoverBox(result.box);
                    return;
                  }
                  if (result.mode === "notice-pick") {
                    onNoticePack(result.pack, result.sitePack);
                    return;
                  }
                  if (result.mode === "tool-pick") {
                    onToolPack(result.pack);
                    return;
                  }
                  if (result.mode === "backup-pick") {
                    onBackup(result.backup);
                    return;
                  }
                  setPackMessage(result.message);
                } catch (error) {
                  setPackMessage(error instanceof Error ? error.message : "Pack을 가져오지 못했습니다.");
                }
              })();
            }}
          >
            바로가기 Pack 가져오기
          </button>
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              void (async () => {
                try {
                  const pack = buildLauncherPack("공통 사이트", tools);
                  const picked = await pickSaveFile("pack", "site-icon-pack.edupack");
                  if (!picked) {
                    return;
                  }
                  await writeJsonFile(picked.id, `${JSON.stringify(pack, null, 2)}\n`);
                  setPackMessage("사이트 아이콘 Pack 파일을 저장했습니다.");
                } catch (error) {
                  setPackMessage(error instanceof Error ? error.message : "저장하지 못했습니다.");
                }
              })();
            }}
          >
            사이트 아이콘 Pack 저장
          </button>
          {packMessage ? <p className="text-xs text-quiet">{packMessage}</p> : null}
        </SettingsCard>

        <SettingsCard title="공지·사이트 Pack">
          <p className="text-xs leading-5 text-quiet">
            공지와 사이트 바로가기만 한 파일로 나눠 줍니다. 저장할 때 항목을 고릅니다. 할 일·메모·설정은 넣지
            않습니다. 받는 쪽에서 공지와 사이트를 고릅니다. 백업 파일과는 다릅니다.
          </p>
          <button type="button" className="btn-primary" onClick={onWriteSharePack}>
            공지·사이트 Pack 저장
          </button>
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              void (async () => {
                try {
                  const selected = await pickOpenFiles("pack");
                  const file = selected[0];
                  if (!file) {
                    return;
                  }
                  const result = await applyPackFromPath(file.id);
                  if (result.mode === "work-handover") {
                    onHandoverBox(result.box);
                    return;
                  }
                  if (result.mode === "notice-pick") {
                    onNoticePack(result.pack, result.sitePack);
                    return;
                  }
                  if (result.mode === "tool-pick") {
                    onToolPack(result.pack);
                    return;
                  }
                  if (result.mode === "backup-pick") {
                    onBackup(result.backup);
                    return;
                  }
                  setShareMessage(result.message);
                } catch (error) {
                  setShareMessage(error instanceof Error ? error.message : "Pack을 가져오지 못했습니다.");
                }
              })();
            }}
          >
            공지·사이트 Pack 가져오기
          </button>
          {shareMessage ? <p className="text-xs text-quiet">{shareMessage}</p> : null}
        </SettingsCard>

        <SettingsCard title="공지">
          <p className="text-xs leading-5 text-quiet">
            홈 공지 한 칸에 기관(담당자)과 부서 안내가 함께 보입니다. Pack은 고른 항목만 더하고, 이미 있는 id는
            건너뜁니다. 이 PC에서 넣기·수정·빼기가 됩니다. 게시판을 읽어 오지 않습니다.
          </p>
          <button type="button" className="btn-primary" onClick={onWriteNotices}>
            공지 Pack 작성
          </button>
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              void (async () => {
                try {
                  const selected = await pickOpenFiles("pack");
                  const file = selected[0];
                  if (!file) {
                    return;
                  }
                  const text = await readJsonFile(file.id);
                  const parsed = JSON.parse(text) as unknown;
                  if (isWorkHandoverPack(parsed)) {
                    const result = await applyPackFromText(text);
                    if (result.mode === "work-handover") {
                      onHandoverBox(result.box);
                    }
                    return;
                  }
                  onNoticePack(parseNoticePack(parsed));
                } catch (error) {
                  setNoticeMessage(
                    error instanceof Error ? error.message : "Pack을 가져오지 못했습니다.",
                  );
                }
              })();
            }}
          >
            Pack 가져오기
          </button>
          {noticeMessage ? <p className="text-xs text-quiet">{noticeMessage}</p> : null}
        </SettingsCard>

        <SettingsCard title="업무자료">
          <p className="text-xs leading-5 text-quiet">
            홈 검색 또는 업무도구의 업무자료에서 관련 업무를 찾습니다. 소개 사이트 매뉴얼에도 같은 업무 그림이 있습니다. 병가와 질병휴직은 개발용 시범 매뉴얼로 검색에 나옵니다. 현행 법령 검증 중이라 실제 업무 기준으로 쓰지 않습니다. 편람 분류는 업무자료와 따로 둡니다. 검색 결과 위에 업무 그림이 나오고, 크게 보기에서 런처 옆을 조금 더 넓게 펼칩니다. 그림은 그 창을 채웁니다. 자세한 업무에서 뒤로 가면 방금 검색한 화면이 다시 나옵니다. 업무지도 탭은 목록입니다. 교육행정전자서명(EPKI) 인증서는 같은 JSON에서 검색·목록·상세가 이어집니다.
          </p>
          {import.meta.env.DEV ? (
            <>
              <PilotManualToggle />
              <button type="button" className="btn-secondary" onClick={onHandbook}>
                편람 분류
              </button>
              <button type="button" className="btn-secondary" onClick={onTopicReview}>
                검토가 필요한 업무자료
              </button>
            </>
          ) : null}
        </SettingsCard>

        <SettingsCard title="프로그램 정보">
          <p className="text-xs leading-5 text-quiet">
            설치 파일 {APP_CONFIG.setupFile}
            <br />
            날짜 복사본 {APP_CONFIG.setupFileDated}
          </p>
          <p className="mt-2 text-sm text-desk">
            이 PC 버전 {APP_CONFIG.version}
          </p>
          {panelDesktop && newerRelease ? (
            <div className="mt-2 space-y-2">
              <p className="text-sm leading-6 text-desk">
                이 PC 버전 {APP_CONFIG.version} · 새 버전 {newerRelease}가 있습니다. 최신 설치 파일 받기는 이
                설치 폴더에 저장하고 설치 창을 엽니다. 설치 창은 다른 창보다 앞에 둡니다.
              </p>
              <div className="flex flex-wrap gap-2">
                {releaseSetupAddress(newerRelease) ? (
                  <button
                    type="button"
                    className="btn-secondary"
                    onClick={() => {
                      setUpgradeNote("");
                      void installNewerRelease(newerRelease).catch((error: unknown) => {
                        setUpgradeNote(error instanceof Error ? error.message : "설치 파일을 받지 못했습니다.");
                      });
                    }}
                  >
                    최신 설치 파일 받기
                  </button>
                ) : null}
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => void launchQuickUrl(APP_CONFIG.manualUrl)}
                >
                  설치 매뉴얼 받기
                </button>
              </div>
              {upgradeNote ? <p className="text-xs text-quiet">{upgradeNote}</p> : null}
            </div>
          ) : null}
          <p className="mt-2 text-sm text-desk">{APP_CONFIG.displayName} © 2026 [저작권자]</p>
          <button
            type="button"
            className="btn-secondary mt-2"
            onClick={() => {
              setOssError("");
              void invoke<string>("read_open_source_notices")
                .then((text) => {
                  setOssText(text);
                  setOssError("");
                })
                .catch(() => {
                  setOssText("");
                  setOssError("고지 파일을 열지 못했습니다.");
                });
            }}
          >
            오픈소스 라이선스
          </button>
          {ossError ? <p className="mt-2 text-xs leading-5 text-quiet">{ossError}</p> : null}
          {ossText ? (
            <pre className="mt-2 max-h-64 overflow-auto whitespace-pre-wrap font-mono text-[11px] leading-5 text-desk">
              {ossText}
            </pre>
          ) : null}
          <p className="mt-2 text-xs leading-5 text-quiet">
            {APP_CONFIG.appName}의 개인 설정과 바로가기 정보는 이 PC에 저장됩니다. 글꼴 파일은 설치본에 없고, 기본은
            이 PC의 Windows 기본 글꼴입니다. 업무도구 「QR코드 넣기」에 쓰는 QR Code는 DENSO WAVE INCORPORATED의 등록상표이며, 이 프로그램은
            그 상표를 소유하지 않습니다. 오픈소스 라이선스는 위 단추에서 이 PC에 포함된 고지를 봅니다. 특허
            비침해를 보장하지 않습니다.
          </p>
        </SettingsCard>

        <SettingsCard title="백업 및 관리">
          <p className="text-xs leading-5 text-quiet">
            바로가기, 공지, 메모, 할 일, 표시 설정을 파일로 저장합니다. 프로그램·파일 자체는 복사하지 않습니다.
            가져올 때는 바로가기를 고릅니다. 할 일·메모·공지·표시 설정도 그 백업으로 바뀝니다. 컴퓨터의 문서, 사진, 폴더는 고르거나 지우지 않습니다.
          </p>
          <button
            type="button"
            className="btn-secondary mt-2"
            onClick={() => {
              void (async () => {
                try {
                  const picked = await pickSaveFile("json", "edulauncher-backup.json");
                  if (!picked) {
                    return;
                  }
                  const backup = buildLauncherBackup();
                  await writeJsonFile(picked.id, `${JSON.stringify(backup, null, 2)}\n`);
                  setBackupMessage("백업 파일을 저장했습니다.");
                } catch (error) {
                  setBackupMessage(error instanceof Error ? error.message : "저장하지 못했습니다.");
                }
              })();
            }}
          >
            백업 저장
          </button>
          <button
            type="button"
            className="btn-secondary mt-2 block"
            onClick={() => {
              void (async () => {
                try {
                  const selected = await pickOpenFiles("json");
                  const file = selected[0];
                  if (!file) {
                    return;
                  }
                  const text = await readJsonFile(file.id);
                  if (text.length > 512 * 1024) {
                    throw new Error("파일이 너무 큽니다.");
                  }
                  const parsed = JSON.parse(text) as unknown;
                  onBackup(parseLauncherBackup(parsed));
                } catch (error) {
                  setBackupMessage(
                    error instanceof Error ? error.message : "백업을 가져오지 못했습니다.",
                  );
                }
              })();
            }}
          >
            백업 가져오기
          </button>
          {backupMessage ? <p className="mt-2 text-xs text-quiet">{backupMessage}</p> : null}
          {pcStep === "fresh" ? (
            <div className="mt-2 space-y-2">
              <p className="text-xs leading-5 text-desk">
                추가한 바로가기, 할 일, 메모, 공지, 설정, 문서 검색 색인이 설치 직후로 돌아갑니다. 처음 안내가 다시 나옵니다.
              </p>
              <div className="flex gap-2">
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => {
                    setPcNote("");
                    void restoreFreshInstall()
                      .then(() => {
                        setSearchKey((key) => key + 1);
                        setPcStep("");
                        setPcNote("설치 직후로 되돌렸습니다.");
                      })
                      .catch((error: unknown) => {
                        const message = typeof error === "string" ? error : error instanceof Error ? error.message : "";
                        setPcNote(message || "되돌리지 못했습니다.");
                      });
                  }}
                >
                  처음 설치 상태로
                </button>
                <button type="button" className="btn-secondary" onClick={() => setPcStep("")}>
                  취소
                </button>
              </div>
            </div>
          ) : (
            <button type="button" className="btn-secondary mt-2" onClick={() => { setPcNote(""); setPcStep("fresh"); }}>
              처음 설치 상태로
            </button>
          )}
          {pcStep === "remove" ? (
            <div className="mt-3 space-y-2">
              <p className="text-xs leading-5 text-desk">
                설치본의 제거 프로그램을 열고 런처는 종료합니다. 컴퓨터의 문서와 사진은 지우지 않습니다.
              </p>
              <div className="flex gap-2">
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => {
                    setPcNote("");
                    void invoke("start_launcher_uninstall").catch((error: unknown) => {
                      const message = typeof error === "string" ? error : error instanceof Error ? error.message : "";
                      setPcNote(message || "설치본에서만 제거할 수 있습니다.");
                    });
                  }}
                >
                  프로그램 제거
                </button>
                <button type="button" className="btn-secondary" onClick={() => setPcStep("")}>
                  취소
                </button>
              </div>
            </div>
          ) : (
            <button type="button" className="btn-secondary mt-2 block" onClick={() => { setPcNote(""); setPcStep("remove"); }}>
              프로그램 제거
            </button>
          )}
          {pcNote ? <p className="mt-2 text-xs leading-5 text-quiet">{pcNote}</p> : null}
        </SettingsCard>

        <SettingsCard title="사용 방법">
          <p className="text-xs leading-5 text-quiet">
            설치 파일 {APP_CONFIG.setupFile} · 날짜 복사본 {APP_CONFIG.setupFileDated} · {APP_CONFIG.version}
          </p>
          <ul className="mt-2 list-disc space-y-1.5 pl-4 text-xs leading-5 text-quiet">
            <li><HelpWord>백업 저장</HelpWord>, <HelpWord>백업 가져오기</HelpWord>, <HelpWord>처음 설치 상태로</HelpWord>, <HelpWord>프로그램 제거</HelpWord>는 설정의 <HelpWord>백업 및 관리</HelpWord>에 있습니다. 처음 설치 상태는 이 PC의 런처 목록과 설정을 설치 직후로 되돌립니다. 컴퓨터의 문서와 사진은 지우지 않습니다. 프로그램 제거는 설치본의 제거 프로그램을 엽니다. 업그레이드 안내로 연 제거 창에서 애플리케이션 데이터 삭제를 켜면, 그 칸 아래 안내대로 런처에 추가한 프로그램·폴더, 메모, 설정이 지워지고 처음 상태로 설치됩니다. 가져온 폴더와 파일은 지워지지 않습니다. 홈 검색에 제거를 치면 관련 도구에 프로그램 제거 단추가 나옵니다.</li>
            <li><HelpWord>결재 건수 표시</HelpWord>는 기본으로 꺼져 있습니다. 켜면 홈 메모 아래에 K-에듀파인 결재·진행, 나이스, 교육행정데이터통합관리 건수가 나옵니다. K-에듀파인 결재는 결재(긴급), 진행은 문서진행입니다. eduptl.kr 에 로그인된 화면에서도 그 두 숫자를 봅니다. 로그인된 화면이 있으면 건수를 보이고, 없거나 나오면 그 쪽만 <HelpWord>로그인 안됨</HelpWord>입니다. 0건도 로그인한 숫자입니다. 교육행정데이터통합관리는 eduptl.kr 의 내부승인(요청)입니다. 안쪽 화면의 건수는 바깥 화면이 지우지 않습니다. 나이스는 eduptl.kr 과 neis.go.kr 화면의 미결/협조함을 봅니다. 익스플로어 Edge 주소창에 edge://extensions 를 입력하세요. 크롬브라우저는 chrome://extensions/를 입력하세요. 설정에 나온 폴더를 한 번 불러 주세요. 이미 불러 둔 확장은 그 카드의 다시 로드를 누르고 업무 화면을 새로고침합니다. 업무 창이 내려가 있거나 다른 창에 가려져 있어도, Edge가 켜져 있고 그 탭이 남아 있으면 약 1분마다 다시 읽습니다. 가려진 창은 다시 열지 않고, 건수 글자를 못 읽으면 마지막 건수를 유지합니다. 앞에 있는 창에서 건수 글자가 없으면 로그인 안됨입니다. 건수가 읽힌 항목과 로그인 안됨은 배경색이 다릅니다. 탭을 닫으면 읽지 않습니다. 확장 파일 세 개가 설치본과 다르면 설치본으로 다시 두고, 홈 건수 줄에 다시 로드하라고 나옵니다. 건수 요청은 이 PC만 아는 확인 값을 포함합니다. 바로가기 Pack과 백업은 목록에서 고른 뒤에 넣고, 프로그램·파일·폴더는 한 번 더 확인합니다. 패널을 열어 본 건수는 내려도 깜빡이지 않습니다. 내려진 동안 건수가 늘면 작업표시줄 단추가 깜빡이고, 패널을 열면 멈춥니다. 깜빡임이 싫으면 설정의 <HelpWord>결재 건수가 늘면 작업표시줄 깜빡이기</HelpWord>를 끄세요. 기본은 켜짐이며, 꺼도 건수는 그대로 보입니다. 공지 목록에는 넣지 않습니다. 건수 칸을 누르면 브라우저에서 그 사이트가 열립니다. <HelpWord>나이스 건수 칸을 누르면 미결/협조함까지 열기</HelpWord>를 켜면, 나이스 칸을 누른 뒤 열린 나이스 화면에서 미결/협조함 메뉴를 한 번 눌러 줍니다. 업무 화면의 메뉴를 대신 누르는 기능이라 기본은 꺼짐이며, 기관의 보안 기준에서 허용되는지 확인한 뒤 켜세요. 메뉴가 팝업에 가려져 있거나 15초 안에 찾지 못하면 누르지 않고 그냥 둡니다. 확장 파일이 바뀌어 한 번 다시 로드해야 합니다. K-에듀파인 결재는 로그인돼 있으면 결재대기 목록 https://klef.gwe.go.kr/bms/cz/cb/viw/retrieveSanctnWaitDocList.do 로 바로 열리고(로그인 안됨이면 첫 화면), 진행은 https://klef.gwe.go.kr/keris_ui/main.do , 나이스는 https://gwe.neis.go.kr , 교육행정데이터통합관리는 https://gwe.edmgr.kr 입니다. 앱은 그 페이지의 글과 쿠키를 받지 않습니다.</li>
            <li><HelpWord>창 맨앞에 두기</HelpWord>는 이름을 누르면 크기와 고정은 그대로 두고 앞에 표시합니다. 해제는 줄 끝의 해제 단추만 합니다. 칸은 가로 전체를 쓰고 앞에 둔 창만 채우며, 이름의 앞부분이 남습니다. 칸에 넣어도 고정은 유지됩니다. 그 칸은 해제 전까지 다른 창이 들어가지 못합니다. 가려진 창에는 글자를 두지 않습니다. 런처를 종료하면 앞에 둔 창은 해제됩니다.</li>
            <li>엑셀을 두 개 이상 놓으면 <HelpWord>엑셀 취합</HelpWord> 다음에 <HelpWord>값 채우기</HelpWord>가 나옵니다. 넣을 값을 먼저 보여 주고, 원본은 바꾸지 않습니다. 파일 순서는 위·아래로 바꿉니다. 바뀌면 첫 엑셀이 기준이 되고 맞출 열과 가져올 열을 다시 맞춥니다. 날짜 서식은 유지하고 넣은 값이 칸에 보입니다. 수식은 값을 넣지 않은 칸에 남습니다. 시트의 나머지 글자는 그대로 둡니다.</li>
            <li><HelpWord>개인정보 보호</HelpWord>는 고른 파일·폴더만 이 PC에서 확인합니다. 원본은 바꾸지 않습니다. TXT, CSV, XLSX, DOCX, HWPX, PDF를 확인합니다. 글자를 뽑지 못하는 PDF는 이 PC의 글자 인식으로 앞 20쪽까지 읽으며, 잘못 읽을 수 있습니다. 구형 한글(HWP), 예전 엑셀(XLS), 그림, 암호 PDF는 확인하지 못합니다. 결과는 100% 정확한 점검이 아니므로 보내기 전에 다시 확인하세요.</li>
            <li><HelpWord>타이머·스톱워치</HelpWord>는 이 PC에서만 셉니다. 타이머 구간은 누른 순간의 시계와 시작부터의 지난 시간이고, 스톱워치는 누적·구간입니다. <HelpWord>CSV 저장</HelpWord>·<HelpWord>엑셀 저장</HelpWord>은 고른 파일에만 씁니다. <HelpWord>초기화</HelpWord>는 맞춘 시간을 남기고 구간을 지웁니다.</li>
            <li><HelpWord>오픈소스 라이선스</HelpWord>는 이 PC에 포함된 고지를 봅니다.</li>
            <li>설치 창의 <HelpWord>마침</HelpWord>을 누르면 런처가 실행됩니다. <HelpWord>개인 사용 PC에만 설치하세요.</HelpWord> 공용 PC에는 설치하지 않습니다.</li>
            <li>처음에는 <HelpWord>시작 시 자동 실행</HelpWord>, <HelpWord>시작 시 창 표시</HelpWord>, <HelpWord>시작할 때 새 버전 확인</HelpWord>, <HelpWord>시작할 때 업무자료 받기</HelpWord>가 켜져 있습니다. 끄면 <HelpWord>지금 확인</HelpWord>으로만 받습니다. <HelpWord>시작 시 창 표시</HelpWord>가 켜져 있으면 컴퓨터가 시작될 때 창은 보이지만 다른 프로그램의 글자 입력을 가져가지 않습니다. <HelpWord>트레이</HelpWord>나 <HelpWord>Ctrl+Alt+E</HelpWord>로 열면 검색창을 바로 씁니다. 조용히 보인 창을 누르면 그때 검색창을 씁니다.</li>
            <li><HelpWord>탐색기에 런처 폴더 표시</HelpWord>는 기본으로 켜져 있습니다. 켜면 탐색기 왼쪽에 <HelpWord>런처</HelpWord>가 생기고 그 아래에 넣어 둔 폴더가 나옵니다. 빠른 액세스 목록 안이 아니라 왼쪽의 별도 항목입니다. 끄면 그 항목만 빠집니다. PC의 폴더와 파일은 지워지지 않습니다. 별을 끄면 홈에서만 빠집니다. 엑셀처럼 Windows 저장 창을 쓰는 프로그램은 왼쪽 항목이 같을 때 그 폴더를 고를 수 있습니다. 한글의 자체 저장 창에는 안 나올 수 있습니다. 이전에 빠른 액세스에 고정했던 폴더는 한 번 해제합니다.</li>
            <li>홈의 <HelpWord>공지</HelpWord>, <HelpWord>사이트</HelpWord>, <HelpWord>프로그램</HelpWord>, <HelpWord>파일</HelpWord>, <HelpWord>폴더</HelpWord>는 제목 줄을 끌어 순서를 바꿉니다. 이 칸들과 바로가기 아이콘, <HelpWord>일정</HelpWord>, <HelpWord>결재</HelpWord>, <HelpWord>메모</HelpWord>는 끄는 동안 잡은 높이 옆에 나오는 <HelpWord>감추기</HelpWord> 단추에 놓으면 화면에서 빠지고 <HelpWord>보이기</HelpWord>로 돌아옵니다. 패널 밖에 놓으면 홈 모양 그대로 바탕화면에 뜹니다. 띄운 창은 위 띠나 제목 줄을 끌어 옮기고, <HelpWord>집에가기</HelpWord>를 누르거나 패널 위에 놓으면 돌아옵니다. 패널의 빈 자리에서 <HelpWord>데려오기</HelpWord>를 눌러도 됩니다. 순서와 창 자리는 이 PC에 남습니다. <HelpWord>업무도구</HelpWord>는 그 아래에 둡니다.</li>
            <li>홈 위쪽의 <HelpWord>PC잠금</HelpWord>은 <HelpWord>설정</HelpWord> 바로 왼쪽입니다. 누르면 단축키의 Win+L과 같이 이 PC 화면이 잠깁니다. 다시 쓰려면 Windows에 로그인합니다. <HelpWord>스킨</HelpWord>을 누르면 화면 스킨이 작은 그림으로 펼쳐지고, 고르면 바로 바뀝니다. 바깥을 누르거나 Esc로 닫습니다. 창이 좁으면 PC잠금·설정·스킨·<HelpWord>추가</HelpWord>는 그림만 보입니다. 카드형 홈 배치는 설정에서 고릅니다.</li>
            <li><HelpWord>보기</HelpWord>에서 <HelpWord>화면 글꼴</HelpWord>, <HelpWord>서류</HelpWord>, <HelpWord>밝은 화면</HelpWord>, <HelpWord>어두운 화면</HelpWord>, <HelpWord>카드형 홈 배치</HelpWord>, <HelpWord>청록 모던</HelpWord>, <HelpWord>서류철</HelpWord>, <HelpWord>모눈종이</HelpWord>, <HelpWord>시간표</HelpWord>, <HelpWord>창가</HelpWord>, <HelpWord>칠판</HelpWord>, <HelpWord>1열</HelpWord>, <HelpWord>2열</HelpWord>, <HelpWord>빈 구역 숨김</HelpWord>을 고릅니다.</li>
            <li>홈 검색창이 비어 있으면 안내가 5초마다 바뀝니다. 컴퓨터도구 메뉴를 이용하여 강의 창을 맨 앞에 고정해보세요. 단축키 메뉴를 이용하여 화면을 캡쳐하고 편집해보세요.</li>
            <li>홈 검색에 <HelpWord>계산기</HelpWord>, <HelpWord>메모장</HelpWord>, <HelpWord>그림판</HelpWord>, <HelpWord>명령 프롬프트</HelpWord>, <HelpWord>PowerShell</HelpWord>, <HelpWord>파일 탐색기</HelpWord>, <HelpWord>원격 데스크톱</HelpWord>, <HelpWord>문자표</HelpWord>, <HelpWord>돋보기</HelpWord>, <HelpWord>화상 키보드</HelpWord>, <HelpWord>단계 기록</HelpWord>, <HelpWord>디스크 정리</HelpWord>, <HelpWord>리소스 모니터</HelpWord>를 치면, 이 PC에 있을 때만 나옵니다. <HelpWord>초성</HelpWord>도 됩니다. ㄱㅅㄱ은 <HelpWord>계산기</HelpWord>입니다.</li>
            <li><HelpWord>다른 창보다 앞</HelpWord>과 <HelpWord>패널 진하기</HelpWord>는 이번 실행 동안만 유지됩니다.</li>
            <li>홈 검색에 <HelpWord>텍스트도구</HelpWord>, <HelpWord>업무도구</HelpWord>, <HelpWord>업무자료</HelpWord>, <HelpWord>설정</HelpWord>처럼 메뉴 이름을 두 글자 이상 치면 <HelpWord>관련 도구</HelpWord> 맨 위에 <HelpWord>메뉴</HelpWord>로 나옵니다. 누르거나 Enter를 치면 열립니다. 검색 결과의 <HelpWord>내 문서</HelpWord>는 파일 이름이나 본문 줄을 누르면 파일이 열리고, 오른쪽 폴더 이름을 누르면 폴더가 열립니다.</li>
            <li>홈에서 메뉴를 눌러 들어간 화면도 고른 <HelpWord>스킨</HelpWord>에 맞춰 제목 줄과 목록 모양이 바뀝니다. 색은 누른 메뉴의 색을 따릅니다.</li>
            <li>홈 맨 아래의 <HelpWord>길잡이</HelpWord>를 누르거나 검색창에 <HelpWord>길잡이</HelpWord>를 치면 <HelpWord>AI콩</HelpWord>이 홈의 기능을 안내합니다. <HelpWord>수동</HelpWord>은 <HelpWord>그만보기</HelpWord>·<HelpWord>이전</HelpWord>·<HelpWord>다음</HelpWord>으로 넘기고, <HelpWord>자동</HelpWord>은 검색창, 상단 버튼, 바로가기 아이콘, 공지, 도구 묶음, 업무도구, 일정, 메모를 차례로 돌아다니며 설명합니다. 화면에 없는 곳은 건너뜁니다. Esc로도 끝나며 안내 중에도 메뉴는 그대로 누를 수 있습니다. 홈에서 10분 동안 런처를 쓰지 않으면 AI콩이 저절로 나와 자동 안내를 한 번 합니다. 패널이 숨어 있거나 다른 화면, 확인 창, 검색 중일 때는 나오지 않고, <HelpWord>설정</HelpWord>에서 끌 수 있습니다. 처음 설치하고 <HelpWord>시작하기</HelpWord>를 누르면 AI콩이 인사한 뒤 홈을 한 번 안내합니다. 이때는 자세한 설명에 자동으로 들어가지 않습니다. 길잡이는 <HelpWord>자동</HelpWord>으로 시작합니다. <HelpWord>단축키</HelpWord>, <HelpWord>컴퓨터도구</HelpWord>, <HelpWord>업무도구</HelpWord>, <HelpWord>업무자료</HelpWord>, <HelpWord>업무 인수인계</HelpWord>에서는 그 화면을 열어 더 설명하고 홈으로 돌아오며, <HelpWord>텍스트도구</HelpWord>는 홈에서 더 설명합니다. <HelpWord>수동</HelpWord>에서는 <HelpWord>자세히 보기</HelpWord>를 눌러야 들어갑니다. AI콩은 가리키기만 하고 아무것도 실행하지 않습니다. AI콩은 Windows 애니메이션 효과가 꺼진 PC에서도 움직이며, 말풍선의 <HelpWord>움직임</HelpWord>을 끄면 멈춘 채로 안내합니다.</li>
            <li><HelpWord>트레이</HelpWord> 또는 <HelpWord>Ctrl+Alt+E</HelpWord>로 패널을 엽니다. <HelpWord>Ctrl+K</HelpWord>는 검색창, <HelpWord>종료</HelpWord>는 트레이에 있습니다. <HelpWord>사이트</HelpWord>, <HelpWord>프로그램</HelpWord>, <HelpWord>폴더</HelpWord>, <HelpWord>단축키</HelpWord>, <HelpWord>컴퓨터도구</HelpWord>와 <HelpWord>전체 숨기기</HelpWord>·<HelpWord>전체 보이기</HelpWord>가 있습니다.</li>
            <li><HelpWord>참고 사이트</HelpWord>는 사이트를 런처에 끌어 놓고 <HelpWord>참고 사이트 추가</HelpWord>나 <HelpWord>둘 다 추가</HelpWord>를 골라 넣습니다. 삭제와 순서 변경은 홈 검색 결과의 <HelpWord>참고 사이트 관리</HelpWord>에서 합니다. 참고 사이트를 등록하지 않으면 참고 사이트로는 아무것도 보내지 않습니다. 등록할 때는 그 사이트에 접속해 「학교」로 시험 검색을 할 수 있습니다. 런처 안에 결과가 나오는 사이트(MCP)에는 검색창에 두 글자 이상 넣고 입력을 잠시 멈추면 <HelpWord>따로 누르지 않아도</HelpWord> 검색어를 보냅니다. 그 밖의 사이트에는 해당 줄을 누를 때 보냅니다. 결과 창의 쿠키와 로그인 상태는 이 PC의 런처에 남을 수 있습니다. 받은 쪽의 처리와 보관은 그 사이트의 방침을 따릅니다. 참고 사이트 목록은 이 PC에만 저장하고 백업 파일에는 담지 않습니다. 이메일 주소나 숫자가 11자리 이상 든 검색어는 보내지 않지만, 이름이나 그 밖의 개인정보는 걸러 내지 못하므로 넣지 마세요.</li>
            <li><HelpWord>공지·사이트 Pack</HelpWord>은 공지와 사이트만 나눕니다. <HelpWord>백업 및 관리</HelpWord>와는 다릅니다.</li>
            <li>파일·폴더·사이트를 놓으면 <HelpWord>작업 고르기</HelpWord>가 열립니다. <HelpWord>사진 다듬기</HelpWord>, <HelpWord>글자 넣기</HelpWord>, <HelpWord>사진 모자이크</HelpWord>, <HelpWord>QR코드 넣기</HelpWord>, <HelpWord>사진 용량 줄이기</HelpWord>, <HelpWord>PDF로 저장</HelpWord>, <HelpWord>합치기</HelpWord>·<HelpWord>나누기</HelpWord>·<HelpWord>페이지 정리</HelpWord>·<HelpWord>회전</HelpWord>, <HelpWord>엑셀 취합</HelpWord>, <HelpWord>값 채우기</HelpWord>를 고릅니다. <HelpWord>PDF 도구</HelpWord>, <HelpWord>PDF를 엑셀로</HelpWord>, <HelpWord>컴퓨터도구</HelpWord>, <HelpWord>업무자료</HelpWord>가 있습니다. <HelpWord>관리자 도구 사용</HelpWord>이 꺼져 있으면 정보화기기·IP 검색은 나오지 않습니다.</li>
            <li><HelpWord>점 세 개</HelpWord>로 바로가기 메뉴를 엽니다.</li>
            <li><HelpWord>인터넷 즐겨찾기</HelpWord>는 이 PC의 Edge·Chrome 북마크와 .url만 읽습니다. <HelpWord>사이트 추가</HelpWord>·<HelpWord>사이트 목록</HelpWord>은 엑셀 첫 열의 주소만 넣고, 사이트에 접속하지 않습니다.</li>
            <li><HelpWord>병가</HelpWord>·<HelpWord>질병휴직</HelpWord>은 개발용 시범 매뉴얼입니다. 실제 업무 기준으로 쓰지 않습니다.</li>
            <li><HelpWord>업무 그림</HelpWord>과 <HelpWord>크게 보기</HelpWord>, <HelpWord>처음 화면</HelpWord>, <HelpWord>메모</HelpWord>와 <HelpWord>메모 2</HelpWord>가 있습니다. 홈 메모의 <HelpWord>감추기</HelpWord>를 누르면 그 칸이 빠지고, 같은 자리에 <HelpWord>메모 보이기</HelpWord>가 남습니다. 메모 글은 지우지 않고 이 PC에 남습니다. 메모는 별도 창 4개까지 엽니다.</li>
            <li>경로가 없으면 <HelpWord>실행할 수 없습니다</HelpWord>가 나오고, <HelpWord>경로 다시 지정</HelpWord>, <HelpWord>삭제</HelpWord>, <HelpWord>취소</HelpWord>를 고릅니다.</li>
            <li>검색 결과는 <HelpWord>관련 도구</HelpWord>, <HelpWord>최근 사용</HelpWord>, <HelpWord>이 PC 폴더</HelpWord>, <HelpWord>PC 문제 해결</HelpWord>, <HelpWord>관련 업무</HelpWord> 순입니다. <HelpWord>더 보기</HelpWord>, <HelpWord>뒤로</HelpWord>, <HelpWord>이전화면</HelpWord>, <HelpWord>처음 화면</HelpWord>이 있습니다.</li>
            <li><HelpWord>단축키</HelpWord> 21개 중 <HelpWord>즐겨찾기 모음 표시·숨기기</HelpWord>는 열려 있는 Edge에 Ctrl+Shift+B를 보냅니다. <HelpWord>화면 잠금</HelpWord>은 이 PC 화면을 잠급니다. 홈의 <HelpWord>PC잠금</HelpWord>도 같습니다. <HelpWord>화면 캡처</HelpWord>는 자른 그림이 있으면 <HelpWord>작업 고르기</HelpWord>를 엽니다. <HelpWord>편람 분류</HelpWord>는 개발 실행에서만 열립니다.</li>
            <li><HelpWord>인증서</HelpWord> 안내는 <HelpWord>원문 보기</HelpWord>로 엽니다. <HelpWord>업무자료</HelpWord>에서 <HelpWord>검색결과</HelpWord>, <HelpWord>업무지도</HelpWord>, <HelpWord>인증서(EPKI)</HelpWord>를 고르고, <HelpWord>강원 기준</HelpWord>, <HelpWord>전국 공통</HelpWord>, <HelpWord>타 교육청 참고</HelpWord>, <HelpWord>지역 확인 필요</HelpWord>가 표시됩니다.</li>
            <li><HelpWord>인터넷 연결 점검</HelpWord>은 <HelpWord>점검 시작</HelpWord>으로 확인하고, <HelpWord>인터넷 속도 측정하기</HelpWord>와 <HelpWord>해결방법 자세히</HelpWord>가 있습니다. <HelpWord>프린터 출력 점검</HelpWord>과 <HelpWord>보안 상태 점검</HelpWord>도 점검 시작으로만 확인합니다.</li>
            <li><HelpWord>이 PC 폴더 찾기</HelpWord>는 이름만 찾습니다. <HelpWord>사진 용량 줄이기</HelpWord>는 새 파일로 저장하고 원본은 바꾸지 않습니다. <HelpWord>PC 문제 해결</HelpWord>은 안내만 하고, 시스템 명령을 대신 실행하지 않습니다.</li>
            <li><HelpWord>QR코드 넣기</HelpWord>는 http·https 주소를 그림에 넣어 PNG로 저장합니다. QR Code는 DENSO WAVE INCORPORATED의 등록상표입니다.</li>
            <li><HelpWord>글자 넣기</HelpWord>는 사진을 눌러 그 자리에 글을 넣고, 여러 곳에 둘 수 있습니다. 고른 글의 <HelpWord>옮기기 표시</HelpWord>를 끌면 위치가 바뀌고, 저장 그림에는 그 표시가 없습니다. <HelpWord>글자 넣기</HelpWord>, <HelpWord>사진 모자이크</HelpWord>, <HelpWord>PDF로 저장</HelpWord>, <HelpWord>PDF 도구</HelpWord>의 <HelpWord>엑셀로 저장</HelpWord>은 새 파일로 저장하고 원본은 바꾸지 않습니다. PDF를 놓으면 <HelpWord>엑셀로 저장</HelpWord> 화면에 그 파일이 바로 나옵니다. 미리보기 글자가 깨진 PDF와 스캔 PDF는 엑셀로 저장하지 않습니다. 암호 PDF는 열지 않습니다.</li>
            <li><HelpWord>사진 다듬기</HelpWord>, <HelpWord>글자 넣기</HelpWord>, <HelpWord>사진 모자이크</HelpWord>, <HelpWord>QR코드 넣기</HelpWord>의 미리보기는 런처 안에만 있습니다. <HelpWord>사진 모자이크</HelpWord>는 처음 미리보기를 런처 가로에 맞추고, 세로는 그 가로에 사진 비율을 곱해 보여 줍니다. <HelpWord>사진 다듬기</HelpWord>, <HelpWord>글자 넣기</HelpWord>, <HelpWord>사진 모자이크</HelpWord>는 사진 칸 아래 경계를 끌면 사진이 그 높이에 맞춰 커지고 아래 메뉴가 내려갑니다. 미리보기 모서리를 끌면 가로와 세로가 함께 커집니다. 그때 사진이 런처보다 넓어지면 런처 창도 화면 안에서 커지고, 사진 화면을 나가거나 모서리를 원래 크기 안으로 되돌리면 창은 이전 크기로 돌아갑니다. 고른 영역의 왼쪽·오른쪽은 가로만, 위·아래는 세로만 바꿉니다. <HelpWord>사각형</HelpWord>과 <HelpWord>원형</HelpWord>을 고릅니다. <HelpWord>원형</HelpWord>을 고르면 직접 그린 영역과 자동으로 찾은 칸을 가로와 세로가 같은 원으로 가립니다. 지름은 그 칸의 긴 변입니다. 숫자·번호판·글자는 한 항목으로 찾습니다. 세로 글과 가로 글은 한 칸으로 합치지 않습니다. 실행 취소는 바로 앞 영역으로 돌아갑니다. 찾은 칸 이름 목록은 두지 않습니다. 작은 얼굴과 작은 글자는 사진을 나눈 조각을 키워 찾습니다. 옆모습, 가려진 얼굴, 흐린 글자는 빠질 수 있습니다. <HelpWord>실행 취소</HelpWord>와 <HelpWord>다시 실행</HelpWord>은 바로 앞 편집만 돌리고, 확대·축소는 돌리지 않습니다. PDF <HelpWord>페이지 정리</HelpWord>·<HelpWord>회전</HelpWord>도 같은 단추입니다.</li>
            <li>홈 업무도구 줄의 <HelpWord>텍스트도구</HelpWord>는 별도 창을 엽니다. <HelpWord>삽입·삭제</HelpWord>, <HelpWord>찾아바꾸기</HelpWord>, <HelpWord>공백·줄바꿈</HelpWord>, <HelpWord>중복 제거</HelpWord>, <HelpWord>정렬</HelpWord>, <HelpWord>순번 추가</HelpWord>, <HelpWord>합치기·분리</HelpWord>, <HelpWord>대소문자</HelpWord>, <HelpWord>번호·금액·가리기</HelpWord>, <HelpWord>특수문자(단위)</HelpWord>가 있습니다. <HelpWord>원문</HelpWord>에 붙여 넣고 <HelpWord>결과 복사</HelpWord>를 누릅니다. <HelpWord>결과를 원문으로</HelpWord>를 누르면 이어서 다듬습니다. <HelpWord>번호·금액·가리기</HelpWord>는 한 줄에 값 하나씩 넣습니다. 한 줄에 여러 값이 섞이면 바꾸지 않습니다. <HelpWord>가리기</HelpWord>는 2~5자 한글을 모두 이름으로 보아 일반 낱말도 가립니다. 모양을 알 수 없는 줄은 원문 그대로 남으니 보내기 전에 확인하세요. <HelpWord>특수문자(단위)</HelpWord>의 기호는 누르면 바로 복사됩니다. 넣은 글은 저장하지 않고 창을 닫으면 없어지지만, 복사한 내용은 Windows 클립보드 기록에 남을 수 있습니다.</li>
            <li><HelpWord>업무 인수인계</HelpWord>는 고른 폴더만 읽습니다. <HelpWord>AI 보조</HelpWord>는 기본으로 꺼져 있고, 켜면 이 PC의 127.0.0.1에만 연결합니다. <HelpWord>인계 박스</HelpWord>는 고른 카드와 바로가기·메모만 담습니다.</li>
            <li><HelpWord>내 문서</HelpWord>는 고른 폴더의 단어 조각만 이 PC에 색인합니다. <HelpWord>색인 지우기</HelpWord>를 해도 원래 파일은 그대로입니다.</li>
            <li><HelpWord>네트워크·CCTV 검색</HelpWord>은 기관 네트워크 관리자용으로 일반 사용자는 사용하실 수 없습니다. <HelpWord>네트워크·CCTV 검색</HelpWord>은 <HelpWord>중지</HelpWord>로 멈출 수 있습니다.</li>
            <li>탐색기에서 <HelpWord>보내기</HelpWord> → <HelpWord>AILauncher</HelpWord>로 .url을 넣습니다. 사이트에 다시 접속하지 않습니다.</li>
            <li><HelpWord>공지</HelpWord>와 <HelpWord>Pack</HelpWord>, <HelpWord>할 일</HelpWord>의 <HelpWord>오늘</HelpWord>·<HelpWord>내일</HelpWord>·<HelpWord>모레</HelpWord> 옆에 <HelpWord>구글캘린더</HelpWord>·<HelpWord>네이버캘린더</HelpWord>가 있습니다. 구글캘린더는 고른 날의 하루 화면을 열고, 네이버캘린더는 첫 화면을 엽니다. 일정은 읽지 않습니다.</li>
            <li><HelpWord>최근 사용</HelpWord>과 <HelpWord>홈 검색</HelpWord>, <HelpWord>개선의견</HelpWord>, <HelpWord>소개 사이트</HelpWord>, <HelpWord>최신 설치 파일 받기</HelpWord>, <HelpWord>설치 매뉴얼</HelpWord>이 있습니다. 런처 창 아래에서 받으면 <HelpWord>다운로드합니다.</HelpWord> 다음에 <HelpWord>곧 설치합니다.</HelpWord>가 바로 보입니다.</li>
            <li>사용 방법 아래의 <HelpWord>사용자매뉴얼</HelpWord>은 소개 사이트의 같은 PDF를 엽니다.</li>
            <li>런처를 이용하는 원본 파일의 저작권, 출력물의 데이터 이상 여부 등을 다시한번 확인 후 이용하세요.</li>
          </ul>
          <button
            type="button"
            className="btn-secondary"
            onClick={() => void launchQuickUrl(APP_CONFIG.userManualUrl)}
          >
            사용자매뉴얼
          </button>
        </SettingsCard>

        <SettingsCard title="소개 사이트">
          <p className="text-xs leading-5 text-quiet">
            설치 안내와 프로그램 설명을 웹에서 볼 수 있습니다.
            <br />
            {APP_CONFIG.siteUrl}
          </p>
          <button
            type="button"
            className="btn-secondary"
            onClick={() => void launchQuickUrl(APP_CONFIG.siteUrl)}
          >
            소개 사이트 열기
          </button>
        </SettingsCard>
      </div>
    </div>
  );
}

function HelpWord({ children }: { children: React.ReactNode }) {
  return <strong className="font-semibold text-desk">{children}</strong>;
}

function SettingsCard({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="card-surface space-y-3 p-3.5">
      <h2 className="text-sm font-semibold text-desk">{title}</h2>
      {children}
    </section>
  );
}

function Toggle({
  label,
  checked,
  locked = false,
  disabled = false,
  onChange,
}: {
  label: string;
  checked: boolean;
  locked?: boolean;
  disabled?: boolean;
  onChange: (value: boolean) => void;
}) {
  return (
    <label className="flex items-center justify-between gap-3 text-sm text-desk">
      <span>
        {label}
        {locked ? <span className="ml-2 text-xs text-quiet">관리자가 설정함</span> : null}
      </span>
      <input
        type="checkbox"
        checked={checked}
        disabled={locked || disabled}
        onChange={(event) => onChange(event.target.checked)}
        className="h-4 w-4"
      />
    </label>
  );
}

function ShortcutField({
  value,
  note,
  onSave,
}: {
  value: string;
  note: string;
  onSave: (value: string) => void;
}) {
  const [draft, setDraft] = useState(value);

  useEffect(() => {
    setDraft(value);
  }, [value]);

  return (
    <label className="block text-sm text-desk">
      글로벌 단축키
      <input
        className="field-input"
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        onBlur={() => {
          if (draft.trim() && draft !== value) {
            onSave(draft.trim());
          }
        }}
      />
      {note ? <span className="mt-1 block text-xs leading-5 text-quiet">{note}</span> : null}
    </label>
  );
}

function NumberField({
  label,
  value,
  min,
  max,
  onChange,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  onChange: (value: number) => void;
}) {
  return (
    <label className="block text-sm text-desk">
      {label}
      <input
        type="number"
        min={min}
        max={max}
        value={value}
        onChange={(event) => onChange(Number(event.target.value))}
        className="field-input"
      />
    </label>
  );
}
