import { getCurrentWindow } from "@tauri-apps/api/window";
import { previewFrameHeld } from "./services/previewFrame";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { useCallback, useEffect, useRef, useState } from "react";
import { DropActionPick } from "./components/DropActionPick";
import { DropZone } from "./components/DropZone";
import { DeskCountBar } from "./components/home/DeskCountBar";
import { StatusBar, OpinionLink, GuideLink } from "./components/home/StatusBar";
import { GuideTour } from "./components/guide/GuideTour";
import { RestKong } from "./components/guide/RestKong";
import { useIdleGuide } from "./components/guide/useIdleGuide";
import { useGuideStore } from "./stores/guideStore";
import type { GuideCourseId } from "./data/guideSteps";
import { MemoPad } from "./components/MemoPad";
import { BlockDragOverlay, HomeBlock } from "./components/home/HomeBlock";
import { useDeskLines } from "./stores/deskStore";
import { MissingPathDialog } from "./components/MissingPathDialog";
import { IncomingListPick } from "./components/IncomingListPick";
import { NoticePackPick } from "./components/NoticePackPick";
import { RemoveNoticeDialog } from "./components/RemoveNoticeDialog";
import { RemoveToolDialog } from "./components/RemoveToolDialog";
import { HomeJumpButton } from "./components/HomeJumpButton";
import { WelcomeOverlay } from "./components/WelcomeOverlay";
import { HomePage, type HomeAction } from "./pages/HomePage";
import { CctvToolPage } from "./pages/CctvToolPage";
import { InternalPlaceholderPage } from "./pages/InternalPlaceholderPage";
import { NetworkToolPage } from "./pages/NetworkToolPage";
import { NoticeAllPage } from "./pages/NoticeAllPage";
import { NoticeItemPage } from "./pages/NoticeItemPage";
import { NoticePackPage } from "./pages/NoticePackPage";
import { SettingsPage } from "./pages/SettingsPage";
import { SharePackSavePage } from "./pages/SharePackSavePage";
import { ComputerToolPage } from "./pages/ComputerToolPage";
import { TroubleshootDetailPage } from "./pages/TroubleshootDetailPage";
import { TroubleshootListPage } from "./pages/TroubleshootListPage";
import { ShortcutPage } from "./pages/ShortcutPage";
import { DocSearchPage } from "./pages/DocSearchPage";
import { PcFolderFindPage } from "./pages/PcFolderFindPage";
import { InternetCheckPage } from "./pages/InternetCheckPage";
import { PrinterCheckPage } from "./pages/PrinterCheckPage";
import { SecurityCheckPage } from "./pages/SecurityCheckPage";
import { PrivacyScanPage } from "./pages/PrivacyScanPage";
import { WorkHandoverPage } from "./pages/WorkHandoverPage";
import { ThisPcAddressPage } from "./pages/ThisPcAddressPage";
import { UrlMarkPage } from "./pages/UrlMarkPage";
import { PrivacyMaskPage } from "./pages/PrivacyMaskPage";
import { PhotoCaptionPage } from "./pages/PhotoCaptionPage";
import { PhotoEditPage } from "./pages/PhotoEditPage";
import { DocShrinkPage } from "./pages/DocShrinkPage";
import { ExcelMergePage } from "./pages/ExcelMergePage";
import { ExcelJoinPage } from "./pages/ExcelJoinPage";
import { PdfSheetPage } from "./pages/PdfSheetPage";
import { PdfToolPage } from "./pages/PdfToolPage";
import { PhotoPdfPage } from "./pages/PhotoPdfPage";
import { PcUrlListPage } from "./pages/PcUrlListPage";
import { SiteListImportPage } from "./pages/SiteListImportPage";
import { ToolEditPage } from "./pages/ToolEditPage";
import { ToolGroupPage } from "./pages/ToolGroupPage";
import { ReceivedPage } from "./pages/ReceivedPage";
import { HandbookCategoryListPage, HandbookCategoryPage, HandbookTopicPage } from "./pages/HandbookFlowPages";
import { PilotManualPage } from "./pages/PilotManualPage";
import { TopicDetailPage } from "./pages/TopicDetailPage";
import { isPilotTopicId, pilotManualEnabled, usePilotManualStore } from "./services/pilotManual";
import { TopicListPage } from "./pages/TopicListPage";
import { TopicReviewPage } from "./pages/TopicReviewPage";
import { WorkMapWindowPage } from "./pages/WorkMapWindowPage";
import { MemoWindowPage } from "./pages/MemoWindowPage";
import { TextToolWindowPage } from "./pages/TextToolWindowPage";
import { UpdateNotesWindowPage } from "./pages/UpdateNotesWindowPage";
import { pageSection } from "./data/pageSection";
import { BandNotePage } from "./pages/BandNotePage";
import { DragTipPage } from "./pages/DragTipPage";
import { ScanAlertPage } from "./pages/ScanAlertPage";
import { useBandNotes, type BandHandlers } from "./services/bandNoteService";
import { isDocShrinkTarget, isFolderFindTarget, isLinkCheckTarget, isPrintCheckTarget, isPrivacyTarget, isRenameGuideTarget, isSecurityCheckTarget, isWindowPinTarget } from "./data/computerTools";
import { WindowPinPage } from "./pages/WindowPinPage";
import { isExcelJoinTarget, isExcelMergeTarget, isPdfPagesTarget, isPdfSheetTarget, isTimerTarget } from "./data/sampleTools";
import { TimerPage } from "./pages/TimerPage";
import { hydrateTimers } from "./stores/timerStore";
import { logEducationValidation } from "./services/mindMapService";
import { logTroubleshootingValidation } from "./services/troubleshootingService";
import { LaunchError, launchQuickUrl, launchTool } from "./services/launcherService";
import { findNewerRelease, installNewerRelease, releaseSetupAddress } from "./services/releaseCheckService";
import { APP_CONFIG } from "./config/app";
import { applyNoticePackFromPath, applyPackFromText } from "./services/applyNoticePack";
import type { LauncherBackup } from "./services/backupService";
import { splitDropActions } from "./services/dropActionPick";
import { isExcelPath } from "./services/excelDropGate";
import { addReferenceSite } from "./services/addReferenceSite";
import { addDroppedPaths, addDroppedSite, previewDroppedPaths, readUrlShortcut, sameHttpUrl, type GrantedFile } from "./services/dropSiteService";
import { readFileUrls, type SiteNameUrl } from "./services/siteListService";
import { focusSearchInput, holdSearchUntilClick, releaseSearchHold, searchWaitsForClick } from "./services/focusBus";
import { desktopShell, dismissMemoNote, hidePanel, openMemoNote, showPanel, showPanelQuiet, openPcPanel } from "./services/windowService";
import { initStorage, loadSettings } from "./services/storageService";
import { startupKnowledge } from "./services/knowledgeSync";
import { wantsLaunchUpdates } from "./services/startupNetwork";
import { loadOrgPolicy } from "./services/orgPolicy";
import { hydrateSettings, useSettingsStore } from "./stores/settingsStore";
import { isPriorSkin } from "./types/settings";
import { asPanelHeight, asPanelWidth } from "./types/settings";
import { hydrateMemo, useMemoStore } from "./stores/memoStore";
import { readMemoNoteId } from "./types/memo";
import { hydrateNotices, useNoticeStore } from "./stores/noticeStore";
import { hydrateRecentTopics, useRecentTopicStore } from "./stores/recentTopicStore";
import { hydrateTodos, useTodoStore } from "./stores/todoStore";
import { hydrateTools, useToolStore } from "./stores/toolStore";
import { useAdminToolStore } from "./stores/adminToolStore";
import { haltRangeCheck } from "./services/networkService";
import type { NoticeItem, NoticePack } from "./types/notice";
import type { LauncherPack } from "./data/educationPack";
import type { ToolItem, ToolType } from "./types/tool";

type View =
  | { name: "home"; search?: string }
  | { name: "settings" }
  | { name: "notice-edit" }
  | { name: "share-edit" }
  | { name: "notices" }
  | { name: "notice-item"; item?: NoticeItem; backTo?: View }
  | { name: "tool-group"; groupType: ToolType }
  | { name: "pc-urls" }
  | { name: "received"; kind?: "received" | "edited"; backTo?: View }
  | { name: "computer-tools" }
  | { name: "troubleshoot"; search?: string; backTo?: View }
  | { name: "troubleshoot-card"; cardId: string; backTo: View }
  | { name: "shortcuts" }
  | { name: "topics"; search?: string }
  | { name: "handbook" }
  | { name: "handbook-category"; categoryId: string }
  | { name: "handbook-topic"; topicId: string; stepId?: string; backTo: View }
  | { name: "topic-review" }
  | { name: "topic"; topicId: string; backTo: View }
  | { name: "pc-address" }
  | { name: "pc-link"; backTo?: View }
  | { name: "pc-print"; backTo?: View }
  | { name: "pc-security"; backTo?: View }
  | { name: "privacy-scan"; backTo?: View }
  | { name: "window-pin"; backTo?: View }
  | { name: "work-handover"; backTo?: View; box?: import("./services/workHandoverService").HandoverBox | null }
  | { name: "pc-folder-find"; query?: string; backTo?: View }
  | { name: "doc-search"; query?: string; setup?: boolean; backTo?: View }
  | { name: "doc-shrink"; backTo?: View; startFiles?: GrantedFile[] }
  | { name: "tool-edit"; tool?: ToolItem; createType?: ToolType; backTo?: View }
  | { name: "site-sheet"; backTo?: View; rows?: SiteNameUrl[] }
  | { name: "internal"; id: string; title: string; startFiles?: GrantedFile[] };

function currentWindowLabel(): string {
  try {
    return getCurrentWindow().label;
  } catch {
    // 브라우저 미리보기의 텍스트도구 창
    const asked = new URLSearchParams(window.location.search).get("window");
    return asked === "text-tool" || asked === "update-notes" ? asked : "main";
  }
}

function clipSearch(value: string | undefined): string | undefined {
  if (!value) {
    return undefined;
  }
  const text = value.replace(/[\u0000-\u001f\u007f]/g, "").slice(0, 120).trim();
  return text || undefined;
}

/** '자세히 보기'가 여는 화면. 텍스트도구는 따로 뜨는 창이라 홈에서 설명한다. */
function guideView(course: GuideCourseId | null): View {
  switch (course) {
    case "shortcuts":
      return { name: "shortcuts" };
    case "work":
      return { name: "tool-group", groupType: "internal" };
    case "computer":
      return { name: "computer-tools" };
    case "topics":
      return { name: "topics" };
    case "handover":
      return { name: "work-handover", backTo: { name: "home" } };
    default:
      return { name: "home" };
  }
}

/** 길잡이가 서 있어야 할 화면인지 본다. */
function onGuideView(view: View, course: GuideCourseId | null): boolean {
  const want = guideView(course);
  return view.name === want.name && (want.name !== "tool-group" || (view.name === "tool-group" && view.groupType === want.groupType));
}

interface MissingState {
  message: string;
  tool?: ToolItem;
}

interface DropHold {
  pictures: GrantedFile[];
  pdfs: GrantedFile[];
  excels: GrantedFile[];
  places: { id: string; name: string; place: string }[];
  site: { url: string; name?: string; iconImage?: string } | null;
  urlFile: GrantedFile | null;
  packFile: GrantedFile | null;
  packText: string | null;
  fileUrls: SiteNameUrl[];
}

function blankDropHold(): DropHold {
  return {
    pictures: [],
    pdfs: [],
    excels: [],
    places: [],
    site: null,
    urlFile: null,
    packFile: null,
    packText: null,
    fileUrls: [],
  };
}

function dropHoldOpen(hold: DropHold): boolean {
  return (
    hold.pictures.length > 0 ||
    hold.pdfs.length > 0 ||
    hold.excels.length > 0 ||
    hold.places.length > 0 ||
    hold.site !== null ||
    hold.urlFile !== null ||
    hold.packFile !== null ||
    hold.packText !== null ||
    hold.fileUrls.length > 0
  );
}

export default function App() {
  const [ready, setReady] = useState(false);
  const [view, setView] = useState<View>({ name: "home" });
  const [missing, setMissing] = useState<MissingState | null>(null);
  const goneLeft = useRef<string[]>([]);
  const goneHold = useRef(false);
  const pdfOpenHold = useRef(false);
  const resumeGone = useRef(false);
  const missingNow = useRef<MissingState | null>(null);
  missingNow.current = missing;
  const [removeTarget, setRemoveTarget] = useState<ToolItem | null>(null);
  const [removeNotice, setRemoveNotice] = useState<NoticeItem | null>(null);
  const [packPick, setPackPick] = useState<{ pack: NoticePack; sitePack?: LauncherPack } | null>(null);
  const [toolPick, setToolPick] = useState<LauncherPack | null>(null);
  const [backupPick, setBackupPick] = useState<LauncherBackup | null>(null);
  const [notice, setNotice] = useState("");
  const [renameGuide, setRenameGuide] = useState<{ tool: ToolItem; step: "asked" | "declined" | "props" | "failed" } | null>(null);
  const [dropPick, setDropPick] = useState<DropHold | null>(null);
  const [releaseNotice, setReleaseNotice] = useState<string | null>(null);
  const [releasePress, setReleasePress] = useState<"" | "setup" | "manual">("");
  const releaseDownloadLock = useRef(false);
  const onboarded = useSettingsStore((state) => state.settings.onboarded);
  const pilotOn = usePilotManualStore((state) => state.enabled);
  const priorSkin = useSettingsStore((state) => isPriorSkin(state.settings.panelSkin));
  const windowLabel = currentWindowLabel();
  const mapWindow = windowLabel === "work-map";
  const memoNoteId = readMemoNoteId(windowLabel);
  const memoWindow = windowLabel === "memo-pad" || memoNoteId !== null;
  const bandWindow = windowLabel.startsWith("band-");
  const tipWindow = windowLabel === "drag-tip";
  const scanWindow = windowLabel === "scan-alert";
  const textWindow = windowLabel === "text-tool";
  const updateWindow = windowLabel === "update-notes";

  const toast = useCallback((message: string) => {
    setNotice(message);
    window.setTimeout(() => setNotice(""), 2800);
  }, []);
  const bandActions = useRef<BandHandlers>({ launch: () => {}, show: () => {} });
  const panelReady = ready && !mapWindow && !memoWindow && !bandWindow && !tipWindow && !scanWindow && !textWindow && !updateWindow;
  useDeskLines(panelReady);
  useBandNotes(panelReady, {
    launch: (tool) => bandActions.current.launch(tool),
    show: (action) => bandActions.current.show(action),
  });
  const guideOpen = useGuideStore((state) => state.open);
  const stopGuide = useGuideStore((state) => state.stop);
  const guideCourse = useGuideStore((state) => state.course);
  const lastCourse = useRef(guideCourse);
  const idleGuide = useSettingsStore((state) => state.settings.idleGuide);
  // 홈이 보이고 다른 알림이나 확인 창이 없을 때만 AI콩이 나온다.
  const kongAllowed = Boolean(
    onboarded &&
      panelReady &&
      view.name === "home" &&
      !missing &&
      !removeTarget &&
      !removeNotice &&
      !packPick &&
      !toolPick &&
      !backupPick &&
      !dropPick,
  );
  useIdleGuide(idleGuide && kongAllowed);
  // 길잡이가 '자세히 보기'로 들어가거나 나올 때 화면을 바꾼다.
  useEffect(() => {
    if (lastCourse.current === guideCourse) {
      return;
    }
    lastCourse.current = guideCourse;
    if (!useGuideStore.getState().open) {
      return;
    }
    setView(guideView(guideCourse));
  }, [guideCourse]);
  // 사용자가 다른 화면으로 가면 길잡이를 끝낸다.
  useEffect(() => {
    if (!onGuideView(view, useGuideStore.getState().course)) {
      stopGuide();
    }
  }, [view, stopGuide]);
  const adminOn = useAdminToolStore((state) => state.enabled);
  const adminLoaded = useAdminToolStore((state) => state.loaded);

  useEffect(() => {
    if (!adminLoaded || adminOn || view.name !== "internal") {
      return;
    }
    const id = view.id;
    if (id === "network" || id === "tool-network" || id === "cctv" || id === "tool-cctv") {
      void haltRangeCheck();
      setView({ name: "home" });
    }
  }, [adminLoaded, adminOn, view]);

  const applyPackPath = useCallback(
    async (path: string) => {
      try {
        const result = await applyNoticePackFromPath(path);
        if (result.mode === "work-handover") {
          setView({ name: "work-handover", box: result.box, backTo: { name: "home" } });
          await showPanel();
          return;
        }
        if (result.mode === "notice-pick") {
          setPackPick({ pack: result.pack, sitePack: result.sitePack });
        } else if (result.mode === "tool-pick") {
          setToolPick(result.pack);
          setBackupPick(null);
        } else if (result.mode === "backup-pick") {
          setBackupPick(result.backup);
          setToolPick(null);
        } else {
          toast(result.message);
        }
        setView({ name: "home" });
        await showPanel();
      } catch (error) {
        toast(error instanceof Error ? error.message : "Pack을 적용하지 못했습니다.");
        await showPanel();
      }
    },
    [toast],
  );

  const applyPackText = useCallback(
    async (contents: string) => {
      try {
        const result = await applyPackFromText(contents);
        if (result.mode === "work-handover") {
          setView({ name: "work-handover", box: result.box, backTo: { name: "home" } });
          await showPanel();
          return;
        }
        if (result.mode === "notice-pick") {
          setPackPick({ pack: result.pack, sitePack: result.sitePack });
        } else if (result.mode === "tool-pick") {
          setToolPick(result.pack);
          setBackupPick(null);
        } else if (result.mode === "backup-pick") {
          setBackupPick(result.backup);
          setToolPick(null);
        } else {
          toast(result.message);
        }
        setView({ name: "home" });
        await showPanel();
      } catch (error) {
        toast(error instanceof Error ? error.message : "Pack을 적용하지 못했습니다.");
        await showPanel();
      }
    },
    [toast],
  );

  const addSiteUrl = useCallback(
    async (url: string, name?: string, iconImage?: string) => {
      try {
        const result = await addDroppedSite(url, name, iconImage);
        if (result === "updated") {
          toast("바로가기 이름을 페이지 제목으로 바꿨습니다.");
        } else {
          toast(result === "added" ? "사이트 바로가기를 넣었습니다." : "이미 있는 주소입니다.");
        }
        setView({ name: "home" });
        await showPanel();
      } catch (error) {
        toast(error instanceof Error ? error.message : "주소를 넣지 못했습니다.");
        await showPanel();
      }
    },
    [toast],
  );

  const addReference = useCallback(
    async (url: string, name?: string) => {
      toast("참고 사이트를 확인하는 중입니다.");
      try {
        toast(await addReferenceSite(url, name));
      } catch (error) {
        toast(typeof error === "string" ? error : "참고 사이트를 확인하지 못했습니다.");
      }
    },
    [toast],
  );

  const addUrlShortcut = useCallback(
    async (id: string) => {
      try {
        const shortcut = await readUrlShortcut(id);
        await addSiteUrl(shortcut.url, shortcut.name, shortcut.iconImage);
      } catch (error) {
        toast(error instanceof Error ? error.message : "바로가기를 읽지 못했습니다.");
        await showPanel();
      }
    },
    [addSiteUrl, toast],
  );

  const saveDroppedShortcuts = useCallback(
    async (files: GrantedFile[]) => {
      try {
        const result = await addDroppedPaths(files);
        const parts: string[] = [];
        if (result.added === 1) {
          parts.push("바로가기를 넣었습니다.");
        } else if (result.added > 1) {
          parts.push(`바로가기 ${result.added}개를 넣었습니다.`);
        }
        if (result.exists) {
          parts.push(
            result.added ? `${result.exists}개는 이미 있습니다.` : "이미 있는 경로입니다.",
          );
        }
        if (result.missing && !result.added) {
          parts.push("파일을 찾을 수 없습니다.");
        }
        if (result.skipped) {
          parts.push("한 번에 10개까지 넣습니다.");
        }
        toast(parts.join(" ") || "바로가기를 넣지 못했습니다.");
        setView({ name: "home" });
        await showPanel();
      } catch (error) {
        toast(error instanceof Error ? error.message : "바로가기를 넣지 못했습니다.");
        await showPanel();
      }
    },
    [toast],
  );

  const revealDropHold = useCallback(async () => {
    setView({ name: "home" });
    await showPanel();
  }, []);

  const addLocalPaths = useCallback(
    async (files: GrantedFile[]) => {
      const excelOnly = files.filter((file) => file.id && isExcelPath(file.name));
      const otherDrop = files.some((file) => file.id && !isExcelPath(file.name));
      if (!otherDrop && excelOnly.length >= 2) {
        setDropPick({ ...blankDropHold(), excels: excelOnly });
        await showPanel();
        return;
      }
      const split = splitDropActions(files);
      if (split.pdfs.length >= 1 && split.pictures.length === 0 && split.rest.length === 0) {
        const next: View = {
          name: "internal",
          id: "pdf-pages",
          title: "PDF 도구",
          startFiles: split.pdfs,
        };
        pdfOpenHold.current = true;
        setDropPick(null);
        setView(next);
        try {
          await showPanel();
        } finally {
          setView(next);
          window.setTimeout(() => {
            pdfOpenHold.current = false;
          }, 400);
        }
        return;
      }
      let places: DropHold["places"] = [];
      if (split.rest.length > 0) {
        try {
          places = await previewDroppedPaths(split.rest);
        } catch (error) {
          toast(error instanceof Error ? error.message : "넣을 곳을 확인하지 못했습니다.");
          await showPanel();
          return;
        }
      }
      const linkDocs = [...split.pdfs, ...split.rest].filter((file) => /\.(xlsx|pdf|hwpx)$/i.test(file.name));
      const fileUrls: SiteNameUrl[] = [];
      for (const file of linkDocs.slice(0, 8)) {
        try {
          const found = await readFileUrls(file.id);
          for (const row of found.rows) {
            if (fileUrls.some((item) => sameHttpUrl(item.url, row.url))) {
              continue;
            }
            fileUrls.push(row);
            if (fileUrls.length >= 300) {
              break;
            }
          }
        } catch {
          // 주소를 못 읽어도 파일로 넣는 선택은 남긴다.
        }
        if (fileUrls.length >= 300) {
          break;
        }
      }
      setDropPick((current) => {
        const next: DropHold = {
          ...(current ?? blankDropHold()),
          pictures: split.pictures,
          pdfs: split.pdfs,
          places,
          fileUrls,
          excels: split.rest.filter((file) => file.id && isExcelPath(file.name)),
        };
        return dropHoldOpen(next) ? next : null;
      });
      await revealDropHold();
    },
    [revealDropHold, toast],
  );

  const queuePackPath = useCallback(
    (file: GrantedFile) => {
      setDropPick((current) => ({ ...(current ?? blankDropHold()), packFile: file }));
      void revealDropHold();
    },
    [revealDropHold],
  );

  const queuePackText = useCallback(
    (contents: string) => {
      setDropPick((current) => ({ ...(current ?? blankDropHold()), packText: contents }));
      void revealDropHold();
    },
    [revealDropHold],
  );

  const queueSite = useCallback(
    (url: string, name?: string, iconImage?: string) => {
      setDropPick((current) => ({ ...(current ?? blankDropHold()), site: { url, name, iconImage } }));
      void revealDropHold();
    },
    [revealDropHold],
  );

  const queueUrlFile = useCallback(
    (file: GrantedFile) => {
      setDropPick((current) => ({ ...(current ?? blankDropHold()), urlFile: file }));
      void revealDropHold();
    },
    [revealDropHold],
  );

  const clearGone = useCallback(() => {
    goneLeft.current = [];
    goneHold.current = false;
    resumeGone.current = false;
  }, []);

  const forgetBlankNotes = useCallback((ids: string[]) => {
    if (ids.length === 0) {
      return;
    }
    void useMemoStore.getState().persist();
    for (const id of ids) {
      void dismissMemoNote(id);
    }
  }, []);

  const showGoneId = useCallback((start: string) => {
    let id: string | undefined = start;
    while (id) {
      const tool = useToolStore.getState().getById(id);
      const kept =
        tool &&
        tool.enabled !== false &&
        (tool.type === "file" || tool.type === "folder" || tool.type === "app");
      if (tool && kept) {
        const name = Array.from(tool.name.trim() || "항목").slice(0, 40).join("");
        goneHold.current = true;
        setMissing({ message: `${name} 항목을 찾을 수 없습니다.`, tool });
        return;
      }
      id = goneLeft.current.shift();
    }
    goneHold.current = false;
    setMissing(null);
  }, []);

  const advanceGone = useCallback(() => {
    const next = goneLeft.current.shift();
    if (!next) {
      goneHold.current = false;
      setMissing(null);
      return;
    }
    showGoneId(next);
  }, [showGoneId]);

  const lookForGone = useCallback(async () => {
    if (goneHold.current || missingNow.current || goneLeft.current.length > 0) {
      return;
    }
    try {
      const rows = await invoke<Array<{ id?: string }>>("gone_saved_names");
      if (goneHold.current || missingNow.current) {
        return;
      }
      const ids = rows.flatMap((row) => (typeof row?.id === "string" && row.id ? [row.id] : []));
      if (ids.length === 0) {
        return;
      }
      const [first, ...rest] = ids;
      goneLeft.current = rest;
      showGoneId(first);
    } catch {
      // 브라우저 미리보기에는 이 명령이 없다.
    }
  }, [showGoneId]);

  useEffect(() => {
    let cancelled = false;
    const unlisteners: Array<() => void> = [];

    const bootstrap = async () => {
      if (mapWindow || memoWindow || bandWindow || tipWindow || scanWindow || textWindow || updateWindow) {
        try {
          if (mapWindow || textWindow || updateWindow) {
            const settings = await loadSettings();
            useSettingsStore.getState().hydrate(settings);
          }
        } catch {
          // 그림 창은 패널 위치와 단축키를 바꾸지 않는다.
        }
        if (!cancelled) {
          setReady(true);
        }
        return;
      }
      let panelOpened = false;
      try {
        await initStorage();
        const settings = await hydrateSettings();
        try {
          await invoke("set_desk_flash", { on: settings.deskCountFlash });
        } catch {
          // 깜빡임 설정을 못 보내면 기본(켜짐)으로 둔다.
        }
        try {
          await invoke("set_desk_go", { on: settings.deskMenuGo });
        } catch {
          // 메뉴 열기 설정을 못 보내면 기본(꺼짐)으로 둔다.
        }
        if (settings.showDeskCounts) {
          try {
            await invoke("set_desk_watch", { on: true });
            await invoke("desk_watch_sync");
          } catch {
            // 결재 건수 받기는 설정이 켜져 있을 때만 다시 시도한다.
          }
        }
        const policy = await loadOrgPolicy();
        await startupKnowledge(
          policy.disableStartupKnowledge ? false : settings.fetchKnowledgeOnLaunch,
        );
        await hydrateTools();
        await useAdminToolStore.getState().refresh();
        await hydrateTodos();
        const droppedMemos = await hydrateMemo();
        for (const id of droppedMemos) {
          void dismissMemoNote(id);
        }
        await hydrateNotices();
        await hydrateRecentTopics();
        await hydrateTimers();
        try {
          await invoke("set_memo_draft", { text: useMemoStore.getState().text, source: "main" });
        } catch {
          // Command is unavailable in browser preview.
        }
        logEducationValidation();
        logTroubleshootingValidation();
        if (cancelled) {
          return;
        }
        if (
          desktopShell() &&
          wantsLaunchUpdates(settings.checkUpdatesOnLaunch) &&
          !policy.disableStartupUpdate
        ) {
          void findNewerRelease().then((tag) => {
            if (!cancelled && tag) {
              // 안내 창을 못 열면 패널의 작은 알림으로 대신한다.
              void invoke("open_update_window").catch(() => setReleaseNotice(tag));
            }
          });
        }
        try {
          if (settings.showWindowOnLaunch || !settings.onboarded) {
            holdSearchUntilClick();
            await showPanelQuiet();
            panelOpened = true;
          } else {
            await hidePanel();
          }
        } catch {
          // 브라우저 미리보기에는 이 명령이 없다.
        }
      } finally {
        if (!cancelled) {
          setReady(true);
        }
      }

      let listeners: Array<() => void> = [];
      try {
        listeners = [
        await listen<{ id?: string; name?: string }>("snip-picture", (event) => {
          const id = event.payload.id?.trim() ?? "";
          const name = event.payload.name?.trim() || "화면캡처.png";
          if (!/^[0-9a-f]{8,32}$/i.test(id) || !/\.png$/i.test(name)) {
            return;
          }
          setView({ name: "home" });
          setDropPick({ ...blankDropHold(), pictures: [{ id, name }] });
          void showPanel();
        }),
        await listen("focus-search", () => {
          releaseSearchHold();
          if (pdfOpenHold.current) {
            return;
          }
          setView({ name: "home" });
          window.setTimeout(() => focusSearchInput(), 30);
        }),
        await listen("open-settings", () => {
          setView({ name: "settings" });
          void showPanel();
        }),
        await listen<string>("launch-tool-id", (event) => {
          const tool = useToolStore.getState().getById(event.payload);
          if (tool) {
            void handleLaunch(tool);
          }
        }),
        await listen<string>("open-topic", (event) => {
          const topicId = event.payload;
          if (!topicId) {
            return;
          }
          void useRecentTopicStore.getState().markUsed(topicId);
          setView({ name: "topic", topicId, backTo: { name: "home" } });
        }),
        await listen<string>("apply-notice-pack", (event) => {
          void applyPackPath(event.payload);
        }),
        await listen<string>("apply-url-shortcut", (event) => {
          void addUrlShortcut(event.payload);
        }),
        await listen<string>("memo-draft", (event) => {
          if (typeof event.payload !== "string") {
            return;
          }
          const next = event.payload;
          const store = useMemoStore.getState();
          if (store.text === next) {
            return;
          }
          store.setText(next);
          void store.persist();
        }),
        await listen<{ id?: string; text?: string }>("memo-note-changed", (event) => {
          const id = event.payload?.id;
          const text = event.payload?.text;
          if (typeof id !== "string" || typeof text !== "string") {
            return;
          }
          if (useMemoStore.getState().updateNote(id, { text })) {
            void useMemoStore.getState().persist();
          }
          if (!useMemoStore.getState().openIds.includes(id)) {
            forgetBlankNotes(useMemoStore.getState().releaseBlankNotes());
          }
        }),
        await listen<{ id?: string; x?: number; y?: number; width?: number; height?: number }>(
          "memo-note-placed",
          (event) => {
            const payload = event.payload;
            if (!payload || typeof payload.id !== "string") {
              return;
            }
            if (
              typeof payload.x !== "number" ||
              typeof payload.y !== "number" ||
              typeof payload.width !== "number" ||
              typeof payload.height !== "number"
            ) {
              return;
            }
            if (
              useMemoStore.getState().updateNote(payload.id, {
                x: payload.x,
                y: payload.y,
                width: payload.width,
                height: payload.height,
              })
            ) {
              void useMemoStore.getState().persist();
            }
          },
        ),
        await listen<{ id?: string; open?: boolean }>("memo-note-open", (event) => {
          const { id, open } = event.payload ?? {};
          if (typeof id === "string" && typeof open === "boolean") {
            useMemoStore.getState().setNoteOpen(id, open);
            if (!open) {
              forgetBlankNotes(useMemoStore.getState().releaseBlankNotes());
            }
          }
        }),
        await listen("panel-shown", () => {
          forgetBlankNotes(useMemoStore.getState().releaseBlankNotes());
          void lookForGone();
        }),
        await listen("memo-add-request", () => {
          const note = useMemoStore.getState().addNote();
          if (!note) {
            return;
          }
          const index = useMemoStore.getState().notes.findIndex((item) => item.id === note.id);
          void (async () => {
            await useMemoStore.getState().persist();
            await openMemoNote(note, Math.max(0, index)).catch(() => {
              // 브라우저 미리보기에는 이 명령이 없다.
            });
          })();
        }),
        await listen<string>("memo-remove-request", (event) => {
          if (typeof event.payload !== "string" || !event.payload) {
            return;
          }
          useMemoStore.getState().removeNote(event.payload);
          void (async () => {
            await useMemoStore.getState().persist();
            await dismissMemoNote(event.payload);
          })();
        }),
      ];
      } catch {
        // 브라우저 미리보기에는 이 명령이 없다.
      }
      if (cancelled) {
        listeners.forEach((unlisten) => unlisten());
        return;
      }
      const onQuietClick = (event: PointerEvent) => {
        if (!searchWaitsForClick()) {
          return;
        }
        const target = event.target;
        if (target instanceof HTMLInputElement || target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement) {
          releaseSearchHold();
          return;
        }
        releaseSearchHold();
        window.setTimeout(() => focusSearchInput(), 0);
      };
      window.addEventListener("pointerdown", onQuietClick, true);
      unlisteners.push(() => window.removeEventListener("pointerdown", onQuietClick, true));
      unlisteners.push(...listeners);
      try {
        if (windowLabel === "main") {
          const pending = await invoke<string[]>("take_startup_pack_paths");
          for (const path of pending) {
            void applyPackPath(path);
          }
          const pendingUrls = await invoke<string[]>("take_startup_url_paths");
          for (const path of pendingUrls) {
            void addUrlShortcut(path);
          }
        }
      } catch {
        // Command is unavailable in browser preview.
      }
      if (panelOpened) {
        void lookForGone();
      }
    };

    void bootstrap();
    return () => {
      cancelled = true;
      unlisteners.forEach((unlisten) => unlisten());
    };
  }, []);

  useEffect(() => {
    if (mapWindow || memoWindow || bandWindow || tipWindow || scanWindow || textWindow || updateWindow) {
      return;
    }
    let cancelled = false;
    let timer = 0;
    let unlisten: (() => void) | undefined;
    const wire = async () => {
      try {
        const panel = getCurrentWindow();
        if (panel.label !== "main") {
          return;
        }
        unlisten = await panel.onResized(() => {
          window.clearTimeout(timer);
          timer = window.setTimeout(() => {
            void (async () => {
              if (cancelled || previewFrameHeld()) {
                return;
              }
              try {
                const size = await panel.innerSize();
                const scale = await panel.scaleFactor();
                const width = asPanelWidth(Math.round(size.width / scale));
                const height = asPanelHeight(Math.round(size.height / scale));
                const current = useSettingsStore.getState().settings;
                if (current.panelWidth === width && current.panelHeight === height) {
                  return;
                }
                await useSettingsStore.getState().update({ panelWidth: width, panelHeight: height });
              } catch {
                // Window API unavailable in browser preview.
              }
            })();
          }, 400);
        });
      } catch {
        // Window API unavailable in browser preview.
      }
    };
    void wire();
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
      unlisten?.();
    };
  }, [mapWindow, memoWindow]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== "Escape") {
        return;
      }
      if (missing) {
        setMissing(null);
        return;
      }
      if (view.name === "topic") {
        setView(view.backTo);
        return;
      }
      if (view.name === "privacy-scan") {
        const next = view.backTo ?? { name: "home" };
        void invoke("privacy_leave").finally(() => setView(next));
        return;
      }
      if (view.name !== "home") {
        setView({ name: "home" });
        return;
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [missing, view]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    let cancelled = false;
    void listen("privacy-disarmed", () => {
      setView((current) => (current.name === "privacy-scan" ? { name: "home" } : current));
    }).then((stop) => {
      if (cancelled) {
        stop();
      } else {
        unlisten = stop;
      }
    }).catch(() => {
      // 브라우저 미리보기에는 이 명령이 없다.
    });
    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, []);

  /** 권한 확인을 거절한 뒤 고르는 길: 시스템 속성만 열고 [변경]은 직접 누른다. */
  const openRenameProperties = async (tool: ToolItem) => {
    const opened = await openPcPanel("system-props").catch(() => ({ ok: false }));
    setRenameGuide({ tool, step: opened.ok ? "props" : "failed" });
  };

  const handleLaunch = async (tool: ToolItem, fromNote = false) => {
    try {
      if (tool.type === "internal" && isFolderFindTarget(tool.target || tool.id)) {
        setView({ name: "pc-folder-find", backTo: { name: "home" } });
        return;
      }
      if (tool.type === "internal" && isLinkCheckTarget(tool.target || tool.id)) {
        setView({ name: "pc-link", backTo: { name: "home" } });
        return;
      }
      if (tool.type === "internal" && isPrintCheckTarget(tool.target || tool.id)) {
        setView({ name: "pc-print", backTo: { name: "home" } });
        return;
      }
      if (tool.type === "internal" && isSecurityCheckTarget(tool.target || tool.id)) {
        setView({ name: "pc-security", backTo: { name: "home" } });
        return;
      }
      if (tool.type === "internal" && isWindowPinTarget(tool.target || tool.id)) {
        setView({ name: "window-pin", backTo: { name: "home" } });
        return;
      }
      if (tool.type === "internal" && isPrivacyTarget(tool.target || tool.id)) {
        await invoke("privacy_enter");
        setView({ name: "privacy-scan", backTo: { name: "home" } });
        return;
      }
      if (tool.type === "internal") {
        const result = await launchTool(tool);
        if (result === "internal") {
          setView({ name: "internal", id: tool.target || tool.id, title: tool.name });
        } else if (isRenameGuideTarget(tool.target || tool.id)) {
          if (fromNote) {
            void showPanelQuiet();
          }
          setRenameGuide({ tool, step: "asked" });
        }
        return;
      }
      const result = await launchTool(tool);
      if (result === "internal") {
        setView({ name: "internal", id: tool.target || tool.id, title: tool.name });
      }
    } catch (error) {
      // 쪽지에서 눌러 실패하면 패널이 숨어 있을 수 있다. 조용히 띄워야 보던 화면이 바뀌지 않는다.
      if (fromNote) {
        void showPanelQuiet();
      }
      if (error instanceof LaunchError && error.code === "cancelled" && isRenameGuideTarget(tool.target || tool.id)) {
        setRenameGuide({ tool, step: "declined" });
        return;
      }
      if (error instanceof LaunchError) {
        setMissing({ message: error.message, tool: error.tool });
        return;
      }
      setMissing({
        message: error instanceof Error ? error.message : "실행 중 오류가 발생했습니다.",
        tool,
      });
    }
  };

  const openTopic = (topicId: string, backTo: View) => {
    void useRecentTopicStore.getState().markUsed(topicId);
    setView({ name: "topic", topicId, backTo });
  };

  const handleAction = (action: HomeAction) => {
    if (action.type === "launch") {
      void handleLaunch(action.tool);
      return;
    }
    if (action.type === "edit") {
      setView({ name: "tool-edit", tool: action.tool, createType: action.createType });
      return;
    }
    if (action.type === "group") {
      setView({ name: "tool-group", groupType: action.groupType });
      return;
    }
    if (action.type === "pc-urls") {
      setView({ name: "pc-urls" });
      return;
    }
    if (action.type === "computer-tools") {
      setView({ name: "computer-tools" });
      return;
    }
    if (action.type === "pc-link") {
      setView({ name: "pc-link", backTo: { name: "home", search: clipSearch(action.search) } });
      return;
    }
    if (action.type === "pc-print") {
      setView({ name: "pc-print", backTo: { name: "home", search: clipSearch(action.search) } });
      return;
    }
    if (action.type === "pc-security") {
      setView({ name: "pc-security", backTo: { name: "home", search: clipSearch(action.search) } });
      return;
    }
    if (action.type === "work-handover") {
      setView({ name: "work-handover", backTo: { name: "home", search: clipSearch(action.search) } });
      return;
    }
    if (action.type === "privacy-scan") {
      void invoke("privacy_enter").then(() => {
        setView({ name: "privacy-scan", backTo: { name: "home", search: clipSearch(action.search) } });
      });
      return;
    }
    if (action.type === "troubleshoot") {
      setView({
        name: "troubleshoot",
        search: clipSearch(action.search),
        backTo: { name: "home", search: clipSearch(action.search) },
      });
      return;
    }
    if (action.type === "troubleshoot-card") {
      setView({
        name: "troubleshoot-card",
        cardId: action.cardId,
        backTo: { name: "home", search: clipSearch(action.search) },
      });
      return;
    }
    if (action.type === "shortcuts") {
      setView({ name: "shortcuts" });
      return;
    }
    if (action.type === "received") {
      setView({ name: "received", backTo: { name: "home", search: clipSearch(action.search) } });
      return;
    }
    if (action.type === "pc-folders") {
      setView({ name: "pc-folder-find", query: action.query, backTo: { name: "home" } });
      return;
    }
    if (action.type === "docs") {
      setView({
        name: "doc-search",
        query: action.query,
        setup: action.setup,
        backTo: { name: "home", search: clipSearch(action.query) },
      });
      return;
    }
    if (action.type === "topics") {
      setView({ name: "topics" });
      return;
    }
    if (action.type === "handbook") {
      setView({ name: "handbook" });
      return;
    }
    if (action.type === "topic") {
      openTopic(action.topicId, { name: "home", search: clipSearch(action.search) });
      return;
    }
    if (action.type === "notices") {
      setView({ name: "notices" });
      return;
    }
    if (action.type === "notice-item") {
      setView({ name: "notice-item", item: action.item, backTo: { name: "home" } });
      return;
    }
    if (action.type === "remove") {
      setRemoveTarget(action.tool);
      return;
    }
    if (action.type === "internal") {
      setView({ name: "internal", id: action.id, title: action.title });
      return;
    }
    setView({ name: "settings" });
  };

  const start = async () => {
    await useToolStore.getState().seedIfEmpty();
    await useTodoStore.getState().seedIfEmpty();
    await useSettingsStore.getState().completeOnboarding();
    window.setTimeout(() => focusSearchInput(), 30);
    // 처음 설치한 사람에게만 AI콩이 인사한다. 홈이 다 그려진 뒤에 연다.
    window.setTimeout(() => useGuideStore.getState().greet(), 400);
  };

  // 쪽지에서 누른 것도 홈에서 누른 것과 같이 처리한다.
  bandActions.current = { launch: (tool) => void handleLaunch(tool, true), show: handleAction };

  if (!ready) {
    return (
      <div className="flex h-full items-center justify-center bg-paper text-sm text-quiet">
        불러오는 중...
      </div>
    );
  }

  if (mapWindow) {
    return <WorkMapWindowPage />;
  }

  if (memoWindow) {
    return <MemoWindowPage noteId={memoNoteId} />;
  }

  if (bandWindow) {
    return <BandNotePage />;
  }

  if (tipWindow) {
    return <DragTipPage />;
  }

  if (textWindow) {
    return <TextToolWindowPage />;
  }

  if (updateWindow) {
    return <UpdateNotesWindowPage />;
  }

  if (scanWindow) {
    return <ScanAlertPage />;
  }

  return (
    <DropZone
      onPackFile={queuePackPath}
      onPackText={queuePackText}
      onSiteUrl={queueSite}
      onUrlShortcut={queueUrlFile}
      holdDrops={view.name === "privacy-scan"}
      onLocalPaths={addLocalPaths}
      onDropUnreadable={(formats) =>
        toast(
          formats.length
            ? `끌어온 항목에서 주소를 읽지 못했습니다. (${formats.slice(0, 6).join(", ")})`
            : "끌어온 항목에서 주소를 읽지 못했습니다.",
        )
      }
    >
      <div className="relative flex h-full min-h-0 flex-col overflow-hidden">
        <div className="min-h-0 flex-1 overflow-hidden" data-section={pageSection(view)}>
          {view.name === "home" ? <HomePage onAction={handleAction} search={view.search} /> : null}
          {view.name === "settings" ? (
            <SettingsPage
              onBack={() => setView({ name: "home" })}
              onWriteNotices={() => setView({ name: "notice-edit" })}
              onWriteSharePack={() => setView({ name: "share-edit" })}
              onTopicReview={() => setView({ name: "topic-review" })}
              onHandbook={() => setView({ name: "handbook" })}
              onNoticePack={(pack, sitePack) => {
                setPackPick({ pack, sitePack });
                setView({ name: "home" });
              }}
              onToolPack={(pack) => {
                setToolPick(pack);
                setBackupPick(null);
                setView({ name: "home" });
              }}
              onBackup={(backup) => {
                setBackupPick(backup);
                setToolPick(null);
                setView({ name: "home" });
              }}
              onHandoverBox={(box) => setView({ name: "work-handover", box, backTo: { name: "settings" } })}
            />
          ) : null}
          {view.name === "notice-edit" ? (
            <NoticePackPage onBack={() => setView({ name: "settings" })} />
          ) : null}
          {view.name === "share-edit" ? (
            <SharePackSavePage onBack={() => setView({ name: "settings" })} />
          ) : null}
          {view.name === "notices" ? (
            <NoticeAllPage
              onBack={() => setView({ name: "home" })}
              onAdd={() => setView({ name: "notice-item", backTo: { name: "notices" } })}
              onEdit={(item) => setView({ name: "notice-item", item, backTo: { name: "notices" } })}
              onRemove={setRemoveNotice}
            />
          ) : null}
          {view.name === "notice-item" ? (
            <NoticeItemPage item={view.item} onBack={() => setView(view.backTo ?? { name: "home" })} />
          ) : null}
          {view.name === "tool-group" ? (
            <ToolGroupPage
              groupType={view.groupType}
              onBack={() => setView({ name: "home" })}
              onReceived={(kind) => setView({ name: "received", kind, backTo: { name: "tool-group", groupType: "folder" } })}
              onLaunch={(tool) => void handleLaunch(tool)}
              onPcUrls={() => setView({ name: "pc-urls" })}
              onComputerTools={() => setView({ name: "computer-tools" })}
              onShortcuts={() => setView({ name: "shortcuts" })}
              onTopics={() => setView({ name: "topics" })}
              onRemove={(tool) => setRemoveTarget(tool)}
              onEdit={(tool, createType) =>
                setView({
                  name: "tool-edit",
                  tool,
                  createType,
                  backTo: { name: "tool-group", groupType: view.groupType },
                })
              }
              onSheet={
                view.groupType === "url"
                  ? () => setView({ name: "site-sheet", backTo: { name: "tool-group", groupType: "url" } })
                  : undefined
              }
            />
          ) : null}
          {view.name === "pc-urls" ? <PcUrlListPage onBack={() => setView({ name: "home" })} /> : null}
          {view.name === "computer-tools" ? (
            <ComputerToolPage
              onBack={() => setView({ name: "home" })}
              onLaunch={(tool) => void handleLaunch(tool)}
              onShowAddress={() => setView({ name: "pc-address" })}
              onShowFolderFind={() =>
                setView({ name: "pc-folder-find", backTo: { name: "computer-tools" } })
              }
              onShowDocShrink={() => setView({ name: "doc-shrink", backTo: { name: "computer-tools" } })}
              onShowLinkCheck={() => setView({ name: "pc-link", backTo: { name: "computer-tools" } })}
              onShowPrintCheck={() => setView({ name: "pc-print", backTo: { name: "computer-tools" } })}
              onShowSecurityCheck={() => setView({ name: "pc-security", backTo: { name: "computer-tools" } })}
              onShowPrivacy={() => {
                void invoke("privacy_enter").then(() => {
                  setView({ name: "privacy-scan", backTo: { name: "computer-tools" } });
                });
              }}
              onShowWindowPin={() => setView({ name: "window-pin", backTo: { name: "computer-tools" } })}
              onShowTroubleshoot={() =>
                setView({ name: "troubleshoot", backTo: { name: "computer-tools" } })
              }
            />
          ) : null}
          {view.name === "window-pin" ? (
            <WindowPinPage onBack={() => setView(view.backTo ?? { name: "computer-tools" })} />
          ) : null}
          {view.name === "troubleshoot" ? (
            <TroubleshootListPage
              search={view.search}
              onBack={() => setView(view.backTo ?? { name: "home" })}
              onOpen={(cardId, search) =>
                setView({
                  name: "troubleshoot-card",
                  cardId,
                  backTo: { name: "troubleshoot", search: clipSearch(search), backTo: view.backTo },
                })
              }
            />
          ) : null}
          {view.name === "troubleshoot-card" ? (
            <TroubleshootDetailPage
              key={view.cardId}
              cardId={view.cardId}
              onBack={() => setView(view.backTo)}
              onList={() =>
                setView(
                  view.backTo.name === "troubleshoot"
                    ? view.backTo
                    : { name: "troubleshoot", backTo: view.backTo },
                )
              }
              onOpenCard={(cardId) => setView({ ...view, cardId })}
            />
          ) : null}
          {view.name === "shortcuts" ? <ShortcutPage onBack={() => setView({ name: "home" })} /> : null}
          {view.name === "handbook" ? (
            <HandbookCategoryListPage
              onBack={() => setView({ name: "home" })}
              onOpenCategory={(categoryId) => setView({ name: "handbook-category", categoryId })}
              onOpenTopic={(topicId) =>
                setView({ name: "handbook-topic", topicId, backTo: { name: "handbook" } })
              }
            />
          ) : null}
          {view.name === "handbook-category" ? (
            <HandbookCategoryPage
              categoryId={view.categoryId}
              onBack={() => setView({ name: "handbook" })}
              onOpenTopic={(topicId, stepId) =>
                setView({
                  name: "handbook-topic",
                  topicId,
                  stepId,
                  backTo: { name: "handbook-category", categoryId: view.categoryId },
                })
              }
            />
          ) : null}
          {view.name === "handbook-topic" ? (
            <HandbookTopicPage
              topicId={view.topicId}
              stepId={view.stepId}
              onBack={() => setView(view.backTo)}
              onOpenTopic={(topicId, stepId) =>
                setView({ name: "handbook-topic", topicId, stepId, backTo: view.backTo })
              }
            />
          ) : null}
          {view.name === "topics" ? (
            <TopicListPage
              search={view.search}
              onBack={() => setView({ name: "home" })}
              onOpen={(topicId, search) =>
                openTopic(topicId, { name: "topics", search: clipSearch(search) })
              }
            />
          ) : null}
          {view.name === "topic-review" ? (
            <TopicReviewPage
              onBack={() => setView({ name: "settings" })}
              onOpen={(topicId) => openTopic(topicId, { name: "topic-review" })}
            />
          ) : null}
          {view.name === "topic" && isPilotTopicId(view.topicId) && pilotOn && pilotManualEnabled() ? (
            <PilotManualPage
              topicId={view.topicId}
              onBack={() => setView(view.backTo)}
              onOpenRelated={(topicId) => openTopic(topicId, view.backTo)}
            />
          ) : null}
          {view.name === "topic" && !(isPilotTopicId(view.topicId) && pilotOn && pilotManualEnabled()) ? (
            <TopicDetailPage
              topicId={view.topicId}
              onBack={() => setView(view.backTo)}
              onOpenRelated={(topicId) => openTopic(topicId, view.backTo)}
            />
          ) : null}
          {view.name === "pc-address" ? (
            <ThisPcAddressPage onBack={() => setView({ name: "computer-tools" })} />
          ) : null}
          {view.name === "work-handover" ? (
            <WorkHandoverPage onBack={() => setView(view.backTo ?? { name: "home" })} incoming={view.box} />
          ) : null}
          {view.name === "privacy-scan" ? (
            <PrivacyScanPage
              onBack={() => {
                const next = view.backTo ?? { name: "computer-tools" };
                void invoke("privacy_leave").finally(() => setView(next));
              }}
            />
          ) : null}
          {view.name === "pc-print" ? (
            <PrinterCheckPage
              onBack={() => setView(view.backTo ?? { name: "computer-tools" })}
              onOpenHelp={(cardId) =>
                setView({
                  name: "troubleshoot-card",
                  cardId,
                  backTo: { name: "pc-print", backTo: view.backTo },
                })
              }
            />
          ) : null}
          {view.name === "pc-security" ? (
            <SecurityCheckPage
              onBack={() => setView(view.backTo ?? { name: "computer-tools" })}
              onOpenHelp={(cardId) =>
                setView({
                  name: "troubleshoot-card",
                  cardId,
                  backTo: { name: "pc-security", backTo: view.backTo },
                })
              }
            />
          ) : null}
          {view.name === "pc-link" ? (
            <InternetCheckPage
              onBack={() => setView(view.backTo ?? { name: "computer-tools" })}
              onOpenHelp={(cardId) =>
                setView({
                  name: "troubleshoot-card",
                  cardId,
                  backTo: { name: "pc-link", backTo: view.backTo },
                })
              }
            />
          ) : null}
          {view.name === "received" ? <ReceivedPage kind={view.kind} onBack={() => setView(view.backTo ?? { name: "home" })} /> : null}
          {view.name === "pc-folder-find" ? (
            <PcFolderFindPage
              initialQuery={view.query ?? ""}
              onBack={() => setView(view.backTo ?? { name: "home" })}
            />
          ) : null}
          {view.name === "doc-search" ? (
            <DocSearchPage
              initialQuery={view.query ?? ""}
              initialSetup={view.setup}
              onBack={() => setView(view.backTo ?? { name: "home" })}
            />
          ) : null}
          {view.name === "doc-shrink" ? (
            <DocShrinkPage
              startFiles={view.startFiles}
              onBack={() => setView(view.backTo ?? { name: "computer-tools" })}
            />
          ) : null}
          {view.name === "tool-edit" ? (
            <ToolEditPage
              tool={view.tool}
              createType={view.createType}
              onBack={() => setView(view.backTo ?? { name: "home" })}
              onSheet={
                view.tool
                  ? undefined
                  : () =>
                      setView({
                        name: "site-sheet",
                        backTo: { name: "tool-edit", createType: "url", backTo: view.backTo },
                      })
              }
            />
          ) : null}
          {view.name === "site-sheet" ? (
            <SiteListImportPage
              initialRows={view.rows}
              onBack={() => setView(view.backTo ?? { name: "home" })}
            />
          ) : null}
          {view.name === "internal" && (view.id === "pc-address" || view.id === "pc-sys:pc-address") ? (
            <ThisPcAddressPage title={view.title} onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && (view.id === "network" || view.id === "tool-network") ? (
            <NetworkToolPage title={view.title} onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && (view.id === "cctv" || view.id === "tool-cctv") ? (
            <CctvToolPage title={view.title} onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && (view.id === "url-mark" || view.id === "tool-url-mark") ? (
            <UrlMarkPage
              title={view.title}
              startFile={view.startFiles?.[0]}
              onBack={() => setView({ name: "home" })}
            />
          ) : null}
          {view.name === "internal" && (view.id === "privacy-mask" || view.id === "tool-privacy-mask") ? (
            <PrivacyMaskPage
              title={view.title}
              startFile={view.startFiles?.[0]}
              onBack={() => setView({ name: "home" })}
            />
          ) : null}
          {view.name === "internal" && (view.id === "photo-caption" || view.id === "tool-photo-caption") ? (
            <PhotoCaptionPage
              title={view.title}
              startFile={view.startFiles?.[0]}
              onBack={() => setView({ name: "home" })}
            />
          ) : null}
          {view.name === "internal" && view.id === "photo-edit" ? (
            <PhotoEditPage
              title={view.title}
              startFile={view.startFiles?.[0]}
              onBack={() => setView({ name: "home" })}
            />
          ) : null}
          {view.name === "internal" && isDocShrinkTarget(view.id) ? (
            <DocShrinkPage startFiles={view.startFiles} onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && isPdfPagesTarget(view.id) ? (
            <PdfToolPage
              startFiles={view.startFiles}
              onBack={() => setView({ name: "home" })}
              onSheet={(files) =>
                setView({
                  name: "internal",
                  id: "pdf-sheet",
                  title: "엑셀로 저장",
                  startFiles: files.filter((file) => file.id).slice(0, 1),
                })
              }
            />
          ) : null}
          {view.name === "internal" && isPdfSheetTarget(view.id) ? (
            <PdfSheetPage startFiles={view.startFiles} onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && isExcelMergeTarget(view.id) ? (
            <ExcelMergePage startFiles={view.startFiles} onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && isExcelJoinTarget(view.id) ? (
            <ExcelJoinPage startFiles={view.startFiles} onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && isTimerTarget(view.id) ? (
            <TimerPage onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && view.id === "photo-pdf" ? (
            <PhotoPdfPage startFiles={view.startFiles} onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && isFolderFindTarget(view.id) ? (
            <PcFolderFindPage onBack={() => setView({ name: "home" })} />
          ) : null}
          {view.name === "internal" && isPrintCheckTarget(view.id) ? (
            <PrinterCheckPage
              onBack={() => setView({ name: "home" })}
              onOpenHelp={(cardId) =>
                setView({
                  name: "troubleshoot-card",
                  cardId,
                  backTo: { name: "pc-print", backTo: { name: "home" } },
                })
              }
            />
          ) : null}
          {view.name === "internal" && isSecurityCheckTarget(view.id) ? (
            <SecurityCheckPage
              onBack={() => setView({ name: "home" })}
              onOpenHelp={(cardId) =>
                setView({
                  name: "troubleshoot-card",
                  cardId,
                  backTo: { name: "pc-security", backTo: { name: "home" } },
                })
              }
            />
          ) : null}
          {view.name === "internal" && isLinkCheckTarget(view.id) ? (
            <InternetCheckPage
              onBack={() => setView({ name: "home" })}
              onOpenHelp={(cardId) =>
                setView({
                  name: "troubleshoot-card",
                  cardId,
                  backTo: { name: "pc-link", backTo: { name: "home" } },
                })
              }
            />
          ) : null}
          {view.name === "internal" &&
          view.id !== "network" &&
          view.id !== "tool-network" &&
          view.id !== "cctv" &&
          view.id !== "tool-cctv" &&
          view.id !== "pc-address" &&
          view.id !== "pc-sys:pc-address" &&
          view.id !== "ie-reset" &&
          view.id !== "pc-sys:ie-reset" &&
          view.id !== "url-mark" &&
          view.id !== "tool-url-mark" &&
          view.id !== "privacy-mask" &&
          view.id !== "tool-privacy-mask" &&
          view.id !== "photo-caption" &&
          view.id !== "tool-photo-caption" &&
          view.id !== "photo-edit" &&
          !isDocShrinkTarget(view.id) &&
          !isPdfPagesTarget(view.id) &&
          !isPdfSheetTarget(view.id) &&
          !isExcelMergeTarget(view.id) &&
          !isExcelJoinTarget(view.id) &&
          !isTimerTarget(view.id) &&
          !isFolderFindTarget(view.id) &&
          !isLinkCheckTarget(view.id) &&
          !isPrintCheckTarget(view.id) &&
          !isSecurityCheckTarget(view.id) ? (
            <InternalPlaceholderPage
              title={view.title}
              onBack={() => setView({ name: "home" })}
            />
          ) : null}
        </div>
        {view.name === "home" ? (
          <>
            <HomeBlock id="memo">
              <MemoPad />
            </HomeBlock>
            <HomeBlock id="sign">
              <DeskCountBar />
            </HomeBlock>
            <BlockDragOverlay />
            {priorSkin ? (
              <div className="mx-auto w-full max-w-[600px] shrink-0 bg-paper px-7 pb-2 text-[10px] text-quiet">
                <p className="text-right">
                  <GuideLink /> <OpinionLink />
                </p>
              </div>
            ) : (
              <StatusBar />
            )}
          </>
        ) : null}
        {view.name !== "home" ? (
          <div className="absolute bottom-3 right-3 z-40 flex items-center gap-1">
            {view.name === "topic" ? (
              <HomeJumpButton label="이전화면" onClick={() => setView(view.backTo)} />
            ) : null}
            <HomeJumpButton
              solid
              onClick={() => {
                clearGone();
                setMissing(null);
                setRemoveTarget(null);
                setRemoveNotice(null);
                setPackPick(null);
                setView({ name: "home" });
              }}
            />
          </div>
        ) : null}
        {!guideOpen && kongAllowed ? <RestKong /> : null}
        {guideOpen && onGuideView(view, guideCourse) ? <GuideTour
            key={guideCourse ?? "home"}
            onClose={() => {
              if (guideCourse) {
                setView({ name: "home" });
              }
              stopGuide();
            }}
          /> : null}
        {!onboarded ? <WelcomeOverlay onStart={() => void start()} /> : null}
        {missing ? (
          <MissingPathDialog
            message={missing.message}
            tool={missing.tool}
            onRetarget={() => {
              const tool = missing.tool;
              clearGone();
              setMissing(null);
              setView({ name: "tool-edit", tool });
            }}
            onDelete={() => {
              if (missing.tool) {
                setRemoveTarget(missing.tool);
              }
              resumeGone.current = goneLeft.current.length > 0;
              goneHold.current = resumeGone.current;
              setMissing(null);
            }}
            onClose={() => advanceGone()}
          />
        ) : null}
        {removeTarget ? (
          <RemoveToolDialog
            tool={removeTarget}
            onConfirm={() => {
              void useToolStore.getState().removeTool(removeTarget.id);
              setRemoveTarget(null);
              if (resumeGone.current) {
                resumeGone.current = false;
                advanceGone();
              }
            }}
            onClose={() => {
              setRemoveTarget(null);
              if (resumeGone.current) {
                resumeGone.current = false;
                advanceGone();
              }
            }}
          />
        ) : null}
        {removeNotice ? (
          <RemoveNoticeDialog
            item={removeNotice}
            onConfirm={() => {
              void useNoticeStore.getState().removeNotice(removeNotice.id);
              setRemoveNotice(null);
            }}
            onClose={() => setRemoveNotice(null)}
          />
        ) : null}
        {packPick ? (
          <NoticePackPick
            pack={packPick.pack}
            sitePack={packPick.sitePack}
            onClose={() => setPackPick(null)}
            onAdded={(message) => {
              setPackPick(null);
              toast(message);
            }}
          />
        ) : null}
        {toolPick || backupPick ? (
          <IncomingListPick
            pack={toolPick ?? undefined}
            backup={backupPick ?? undefined}
            onClose={() => {
              setToolPick(null);
              setBackupPick(null);
            }}
            onDone={(message) => {
              setToolPick(null);
              setBackupPick(null);
              toast(message);
            }}
          />
        ) : null}
        {releaseNotice && desktopShell() ? (
          <div className="absolute bottom-12 left-1/2 z-50 w-[min(100%-1.5rem,22rem)] -translate-x-1/2 rounded-lg bg-desk px-3 py-2 text-xs leading-5 text-white">
            <p>
              이 PC 버전 {APP_CONFIG.version} · 새 버전 {releaseNotice}가 있습니다. 최신 설치 파일 받기는 이
              설치 폴더에 저장하고 설치 창을 엽니다. 설치 창은 다른 창보다 앞에 둡니다.
            </p>
            <div className="mt-1.5 flex flex-wrap gap-1">
              {releaseSetupAddress(releaseNotice) ? (
                <button
                  type="button"
                  className={`rounded-full px-2 py-0.5 font-medium transition-colors active:bg-white/40 disabled:opacity-100 ${releasePress === "setup" ? "bg-white/40" : "bg-white/15"}`}
                  disabled={releasePress === "setup"}
                  onClick={() => {
                    if (releaseDownloadLock.current) {
                      return;
                    }
                    releaseDownloadLock.current = true;
                    setReleasePress("setup");
                    void installNewerRelease(releaseNotice).catch((error: unknown) => {
                      releaseDownloadLock.current = false;
                      setReleasePress("");
                      toast(error instanceof Error ? error.message : "설치 파일을 받지 못했습니다.");
                    });
                  }}
                >
                  {releasePress === "setup" ? (
                    <span className="block text-left leading-4">
                      다운로드합니다.
                      <br />
                      곧 설치합니다.
                    </span>
                  ) : (
                    "최신 설치 파일 받기"
                  )}
                </button>
              ) : null}
              <button
                type="button"
                className={`rounded-full px-2 py-0.5 font-medium transition-colors active:bg-white/40 ${releasePress === "manual" ? "bg-white/40" : "bg-white/15"}`}
                onClick={() => {
                  setReleasePress("manual");
                  void launchQuickUrl(APP_CONFIG.manualUrl).finally(() => setReleasePress(""));
                }}
              >
                설치 매뉴얼 받기
              </button>
              <button
                type="button"
                className="rounded-full px-2 py-0.5 transition-colors active:bg-white/30"
                onClick={() => setReleaseNotice(null)}
              >
                닫기
              </button>
            </div>
          </div>
        ) : null}
        {dropPick ? (
          <DropActionPick
            pictures={dropPick.pictures}
            pdfs={dropPick.pdfs}
            excels={dropPick.excels}
            places={dropPick.places}
            siteLabel={[
              dropPick.site ? dropPick.site.name || dropPick.site.url : "",
              dropPick.urlFile ? dropPick.urlFile.name || "사이트" : "",
            ]
              .filter(Boolean)
              .join(", ")}
            fileUrlCount={dropPick.fileUrls.length}
            packLabel={
              dropPick.packFile
                ? dropPick.packFile.name || "Pack"
                : dropPick.packText
                  ? "Pack"
                  : ""
            }
            onCaption={() => {
              const file = dropPick.pictures[0];
              if (!file) {
                return;
              }
              setDropPick(null);
              setView({ name: "internal", id: "photo-caption", title: "글자 넣기", startFiles: [file] });
            }}
            onEdit={() => {
              const file = dropPick.pictures[0];
              if (!file) {
                return;
              }
              setDropPick(null);
              setView({ name: "internal", id: "photo-edit", title: "사진 다듬기", startFiles: [file] });
            }}
            onMosaic={() => {
              const file = dropPick.pictures[0];
              if (!file) {
                return;
              }
              setDropPick(null);
              setView({ name: "internal", id: "privacy-mask", title: "사진 모자이크", startFiles: [file] });
            }}
            onShrink={() => {
              const files = dropPick.pictures;
              setDropPick(null);
              setView({ name: "doc-shrink", backTo: { name: "home" }, startFiles: files });
            }}
            onQr={() => {
              const file = dropPick.pictures[0];
              if (!file) {
                return;
              }
              setDropPick(null);
              setView({ name: "internal", id: "url-mark", title: "QR코드 넣기", startFiles: [file] });
            }}
            onPhotoPdf={() => {
              const files = dropPick.pictures;
              if (files.length === 0) {
                return;
              }
              setDropPick(null);
              setView({ name: "internal", id: "photo-pdf", title: "사진 PDF", startFiles: files });
            }}
            onPdf={() => {
              const files = dropPick.pdfs;
              setDropPick(null);
              setView({ name: "internal", id: "pdf-pages", title: "PDF 도구", startFiles: files });
            }}
            onPdfSheet={() => {
              const file = dropPick.pdfs[0];
              if (!file) {
                return;
              }
              setDropPick(null);
              setView({ name: "internal", id: "pdf-sheet", title: "엑셀로 저장", startFiles: [file] });
            }}
            onExcelMerge={() => {
              const files = dropPick.excels;
              setDropPick(null);
              setView({ name: "internal", id: "excel-merge", title: "엑셀 취합", startFiles: files });
            }}
            onExcelJoin={() => {
              const files = [...dropPick.excels, ...dropPick.pdfs];
              setDropPick(null);
              setView({ name: "internal", id: "excel-join", title: "값 채우기", startFiles: files });
            }}
            onShortcut={() => {
              const files = [...dropPick.pictures, ...dropPick.pdfs];
              setDropPick((current) => {
                if (!current) {
                  return null;
                }
                const next = { ...current, pictures: [], pdfs: [] };
                return dropHoldOpen(next) ? next : null;
              });
              void saveDroppedShortcuts(files);
            }}
            onPlaces={() => {
              const files = dropPick.places.map((line) => ({ id: line.id, name: line.name }));
              setDropPick((current) => {
                if (!current) {
                  return null;
                }
                const next = { ...current, places: [] };
                return dropHoldOpen(next) ? next : null;
              });
              void saveDroppedShortcuts(files);
            }}
            onFileUrls={() => {
              const rows = dropPick.fileUrls;
              setDropPick(null);
              setView({ name: "site-sheet", backTo: { name: "home" }, rows });
            }}
            onSite={(choice) => {
              const site = dropPick.site;
              const urlFile = dropPick.urlFile;
              setDropPick((current) => {
                if (!current) {
                  return null;
                }
                const next = { ...current, site: null, urlFile: null };
                return dropHoldOpen(next) ? next : null;
              });
              void (async () => {
                if (choice !== "reference") {
                  if (site) {
                    await addSiteUrl(site.url, site.name, site.iconImage);
                  }
                  if (urlFile) {
                    await addUrlShortcut(urlFile.id);
                  }
                }
                if (choice !== "favorite") {
                  if (site) {
                    await addReference(site.url, site.name);
                  }
                  if (urlFile) {
                    try {
                      const shortcut = await readUrlShortcut(urlFile.id);
                      await addReference(shortcut.url, shortcut.name);
                    } catch (error) {
                      toast(error instanceof Error ? error.message : "바로가기를 읽지 못했습니다.");
                    }
                  }
                }
              })();
            }}
            onPack={() => {
              const file = dropPick.packFile;
              const text = dropPick.packText;
              setDropPick((current) => {
                if (!current) {
                  return null;
                }
                const next = { ...current, packFile: null, packText: null };
                return dropHoldOpen(next) ? next : null;
              });
              void (async () => {
                if (file) {
                  await applyPackPath(file.id);
                }
                if (text) {
                  await applyPackText(text);
                }
              })();
            }}
            onClose={() => setDropPick(null)}
          />
        ) : null}
        {renameGuide ? (
          <div role="status" className="absolute inset-x-3 bottom-14 z-50 space-y-2 rounded-lg bg-desk px-3 py-2 text-white">
            <p className="text-xs leading-5">
              {renameGuide.step === "asked" ? (
                <>권한 확인 창에서 <b>[예]</b>를 누르면 <b>컴퓨터 이름/도메인 변경</b> 창이 열립니다.</>
              ) : renameGuide.step === "declined" ? (
                <>권한 확인에서 <b>[아니요]</b>를 눌러 변경 창을 열지 않았습니다. 다시 시도할까요?</>
              ) : renameGuide.step === "props" ? (
                <>시스템 속성의 <b>[컴퓨터 이름]</b> 탭에서 <b>[변경(C)…]</b> 단추를 누르거나 <b>Alt+C</b>를 누르세요.</>
              ) : (
                <>시스템 속성을 열지 못했습니다. 관리자에게 문의하세요.</>
              )}
            </p>
            <div className="flex justify-end gap-3 text-xs font-semibold">
              {renameGuide.step === "declined" ? (
                <>
                  <button type="button" className="underline" onClick={() => { const { tool } = renameGuide; setRenameGuide(null); void handleLaunch(tool); }}>
                    다시 시도
                  </button>
                  <button type="button" className="underline" onClick={() => void openRenameProperties(renameGuide.tool)}>
                    시스템 속성 열기
                  </button>
                </>
              ) : null}
              <button type="button" className="underline" onClick={() => setRenameGuide(null)}>
                닫기
              </button>
            </div>
          </div>
        ) : null}
        {notice ? (
          <div className="absolute bottom-4 left-1/2 z-50 -translate-x-1/2 rounded-full bg-desk px-3 py-2 text-xs text-white">
            {notice}
          </div>
        ) : null}
      </div>
    </DropZone>
  );
}
