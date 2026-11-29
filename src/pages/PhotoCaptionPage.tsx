import { ArrowLeft, Redo2, Undo2 } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import { PreviewFrameRim } from "../components/PreviewFrameRim";
import { holdPrivacyDrop } from "../services/privacyDropGate";
import {
  armPreviewFrame,
  cornerZoom,
  edgeZoom,
  endPreviewFrame,
  growLauncherForPhoto,
  type PreviewCorner,
} from "../services/previewFrame";
import { loadPrivacyShot, writePrivacyFile, type PrivacyShot } from "../services/privacyMaskService";
import {
  CAPTION_FONT,
  NOTE_CAP,
  addCaptionNote,
  captionFileName,
  captionFontPx,
  captionPng,
  copyCaptionSheet,
  emptySheet,
  hasCaptionText,
  hitCaption,
  paintNotes,
  patchPicked,
  pickCaption,
  sameCaptionNotes,
  shiftCaption,
  clipLetters,
  hexColor,
  type CaptionBox,
  type CaptionSheet,
} from "../services/photoCaptionService";
import type { GrantedFile } from "../services/dropSiteService";
import { pickOpenFiles, pickSaveFile } from "../services/savePick";

interface PhotoCaptionPageProps {
  title: string;
  onBack: () => void;
  startFile?: GrantedFile;
}

type NoteDrag = {
  index: number;
  dx: number;
  dy: number;
  originX: number;
  originY: number;
  moved: boolean;
};

export function PhotoCaptionPage({ title, onBack, startFile }: PhotoCaptionPageProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const frameRef = useRef<HTMLDivElement>(null);
  const inkRef = useRef<HTMLTextAreaElement>(null);
  const edgeDrag = useRef<{ y: number; zoom: number; height: number } | null>(null);
  const cornerDrag = useRef<{
    x: number;
    y: number;
    zoom: number;
    width: number;
    height: number;
    corner: PreviewCorner;
    lane: number;
  } | null>(null);
  const shotRef = useRef<PrivacyShot | null>(null);
  const sheetRef = useRef<CaptionSheet>(emptySheet());
  const boxesRef = useRef<CaptionBox[]>([]);
  const dragRef = useRef<NoteDrag | null>(null);
  const pendingRef = useRef<CaptionSheet | null>(null);
  const focusWanted = useRef(0);
  const focusDone = useRef(0);
  const openRef = useRef<(file: GrantedFile) => void>(() => {});
  const [shot, setShot] = useState<PrivacyShot | null>(null);
  const [sheet, setSheet] = useState<CaptionSheet>(emptySheet());
  const [boxes, setBoxes] = useState<CaptionBox[]>([]);
  const [sourceName, setSourceName] = useState("");
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  const [zoom, setZoom] = useState(1);
  const [pastCount, setPastCount] = useState(0);
  const [futureCount, setFutureCount] = useState(0);
  const pastRef = useRef<CaptionSheet[]>([]);
  const futureRef = useRef<CaptionSheet[]>([]);
  const undoRef = useRef<() => void>(() => {});
  const redoRef = useRef<() => void>(() => {});

  sheetRef.current = sheet;
  shotRef.current = shot;

  useEffect(() => holdPrivacyDrop((file) => openRef.current(file)), []);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const target = event.target as HTMLElement | null;
      if (target && (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable)) {
        return;
      }
      const key = event.key.toLowerCase();
      if (!(event.ctrlKey || event.metaKey)) {
        return;
      }
      if (key === "z" && !event.shiftKey) {
        event.preventDefault();
        undoRef.current();
      } else if (key === "y" || (key === "z" && event.shiftKey)) {
        event.preventDefault();
        redoRef.current();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

  useEffect(() => {
    const node = frameRef.current;
    if (!node) {
      return;
    }
    const onWheel = (event: WheelEvent) => {
      if (!shotRef.current) {
        return;
      }
      event.preventDefault();
      setZoom((current) => clampZoom(current * (event.deltaY > 0 ? 0.9 : 1.1)));
    };
    node.addEventListener("wheel", onWheel, { passive: false });
    return () => node.removeEventListener("wheel", onWheel);
  }, [shot]);

  useEffect(() => {
    if (startFile) {
      openRef.current(startFile);
    }
  }, [startFile]);

  useEffect(() => {
    return () => endPreviewFrame();
  }, []);

  useEffect(() => {
    return () => {
      const current = shotRef.current;
      if (current) {
        URL.revokeObjectURL(current.url);
      }
    };
  }, []);

  useEffect(() => {
    const canvas = canvasRef.current;
    const current = shotRef.current;
    if (!canvas || !current) {
      boxesRef.current = [];
      setBoxes([]);
      return;
    }
    const fitted = fitBox(current.width, current.height, 480, 280);
    const ratio = Math.min(2, window.devicePixelRatio || 1);
    canvas.width = Math.max(1, Math.round(fitted.width * ratio));
    canvas.height = Math.max(1, Math.round(fitted.height * ratio));
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      return;
    }
    const drawn = paintNotes(ctx, current.image, canvas.width, canvas.height, sheetRef.current, true);
    boxesRef.current = drawn;
    setBoxes(drawn);
  }, [shot, sheet]);

  useLayoutEffect(() => {
    if (focusWanted.current === focusDone.current) {
      return;
    }
    const node = inkRef.current;
    if (!node) {
      return;
    }
    node.focus();
    focusDone.current = focusWanted.current;
  }, [boxes, sheet.pick, shot]);

  const putSheet = (next: CaptionSheet) => {
    sheetRef.current = next;
    setSheet(next);
  };

  const beginGesture = () => {
    if (!pendingRef.current) {
      pendingRef.current = copyCaptionSheet(sheetRef.current);
    }
  };

  const endGesture = () => {
    const started = pendingRef.current;
    pendingRef.current = null;
    dragRef.current = null;
    if (!started || sameCaptionNotes(started, sheetRef.current)) {
      return;
    }
    pastRef.current = [...pastRef.current, started].slice(-40);
    futureRef.current = [];
    setPastCount(pastRef.current.length);
    setFutureCount(0);
  };

  const openPicture = async (file: GrantedFile) => {
    setBusy(true);
    setMessage("");
    try {
      const next = await loadPrivacyShot(file.id);
      const previous = shotRef.current;
      if (previous && previous.url !== next.url) {
        URL.revokeObjectURL(previous.url);
      }
      shotRef.current = next;
      setShot(next);
      setZoom(1);
      setSourceName(file.name);
      const fresh = emptySheet();
      sheetRef.current = fresh;
      setSheet(fresh);
      pastRef.current = [];
      futureRef.current = [];
      setPastCount(0);
      setFutureCount(0);
      endPreviewFrame();
    } catch (error) {
      setMessage(asMessage(error, "사진을 열지 못했습니다."));
    } finally {
      setBusy(false);
    }
  };
  openRef.current = (file) => {
    void openPicture(file);
  };

  const pickPicture = async () => {
    const files = await pickOpenFiles("picture");
    const file = files[0];
    if (!file) {
      return;
    }
    await openPicture(file);
  };

  const applySheet = (next: CaptionSheet) => {
    const copy = copyCaptionSheet(next);
    sheetRef.current = copy;
    setSheet(copy);
  };

  const undoMark = () => {
    const previous = pastRef.current[pastRef.current.length - 1];
    if (!previous) {
      return;
    }
    pastRef.current = pastRef.current.slice(0, -1);
    futureRef.current = [...futureRef.current, copyCaptionSheet(sheetRef.current)];
    setPastCount(pastRef.current.length);
    setFutureCount(futureRef.current.length);
    applySheet(previous);
  };

  const redoMark = () => {
    const next = futureRef.current[futureRef.current.length - 1];
    if (!next) {
      return;
    }
    futureRef.current = futureRef.current.slice(0, -1);
    pastRef.current = [...pastRef.current, copyCaptionSheet(sheetRef.current)].slice(-40);
    setPastCount(pastRef.current.length);
    setFutureCount(futureRef.current.length);
    applySheet(next);
  };
  undoRef.current = undoMark;
  redoRef.current = redoMark;

  const moveNote = (point: { x: number; y: number }, canvas: HTMLCanvasElement) => {
    const drag = dragRef.current;
    if (!drag) {
      return;
    }
    drag.moved = true;
    const next = shiftCaption(sheetRef.current, drag.index, (point.x - drag.dx) / canvas.width, (point.y - drag.dy) / canvas.height);
    putSheet(next);
  };

  const onPointerDown = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    const current = shotRef.current;
    if (!canvas || !current) {
      return;
    }
    const point = canvasPoint(event.clientX, event.clientY, canvas);
    const hit = hitCaption(boxesRef.current, point.x, point.y);
    beginGesture();
    if (hit >= 0) {
      const box = boxesRef.current[hit];
      const next = pickCaption(sheetRef.current, hit);
      putSheet(next);
      focusWanted.current += 1;
      dragRef.current = {
        index: next.pick,
        dx: point.x - box.left,
        dy: point.y - box.top,
        originX: event.clientX,
        originY: event.clientY,
        moved: false,
      };
    } else {
      const next = addCaptionNote(sheetRef.current, point.x / canvas.width, point.y / canvas.height);
      if (!next) {
        pendingRef.current = null;
        setMessage(`글은 ${NOTE_CAP}개까지 넣을 수 있습니다.`);
        return;
      }
      setMessage("");
      putSheet(next);
      focusWanted.current += 1;
      dragRef.current = { index: next.pick, dx: 0, dy: 0, originX: event.clientX, originY: event.clientY, moved: false };
    }
    canvas.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    const drag = dragRef.current;
    if (!canvas || !drag) {
      return;
    }
    if (!drag.moved && Math.hypot(event.clientX - drag.originX, event.clientY - drag.originY) < 4) {
      return;
    }
    moveNote(canvasPoint(event.clientX, event.clientY, canvas), canvas);
  };

  const onMoveDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    const canvas = canvasRef.current;
    const box = boxesRef.current[sheetRef.current.pick];
    if (!canvas || !box) {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    const point = canvasPoint(event.clientX, event.clientY, canvas);
    beginGesture();
    dragRef.current = {
      index: sheetRef.current.pick,
      dx: point.x - box.left,
      dy: point.y - box.top,
      originX: event.clientX,
      originY: event.clientY,
      moved: false,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onMoveDrag = (event: ReactPointerEvent<HTMLDivElement>) => {
    const canvas = canvasRef.current;
    const drag = dragRef.current;
    if (!canvas || !drag) {
      return;
    }
    if (!drag.moved && Math.hypot(event.clientX - drag.originX, event.clientY - drag.originY) < 2) {
      return;
    }
    moveNote(canvasPoint(event.clientX, event.clientY, canvas), canvas);
  };

  const onEdgeDown = (event: ReactPointerEvent<HTMLDivElement>) => {
    const canvas = canvasRef.current;
    if (!canvas || !shotRef.current) {
      return;
    }
    const rect = canvas.getBoundingClientRect();
    edgeDrag.current = { y: event.clientY, zoom, height: rect.height };
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onEdgeMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = edgeDrag.current;
    if (!drag) {
      return;
    }
    setZoom(edgeZoom(drag.zoom, drag.height, drag.y, event.clientY));
  };

  const onEdgeUp = () => {
    edgeDrag.current = null;
  };

  const onCornerDown = (corner: PreviewCorner, event: ReactPointerEvent<HTMLDivElement>) => {
    const canvas = canvasRef.current;
    const frame = frameRef.current;
    if (!canvas || !frame || !shotRef.current) {
      return;
    }
    const rect = canvas.getBoundingClientRect();
    cornerDrag.current = {
      x: event.clientX,
      y: event.clientY,
      zoom,
      width: rect.width,
      height: rect.height,
      corner,
      lane: frame.clientWidth,
    };
    armPreviewFrame(frame);
    event.currentTarget.setPointerCapture(event.pointerId);
  };

  const onCornerMove = (event: ReactPointerEvent<HTMLDivElement>) => {
    const drag = cornerDrag.current;
    const frame = frameRef.current;
    if (!drag || !frame) {
      return;
    }
    const nextZoom = cornerZoom(drag.zoom, drag.width, drag.height, drag.corner, drag.x, drag.y, event.clientX, event.clientY);
    setZoom(nextZoom);
    const scale = nextZoom / Math.max(0.25, drag.zoom);
    growLauncherForPhoto(drag.width * scale, drag.height * scale, drag.lane);
  };

  const onCornerUp = () => {
    cornerDrag.current = null;
  };

  const fitted = shot ? fitBox(shot.width, shot.height, 480, 280) : null;
  const picked = sheet.notes[sheet.pick] ?? null;
  const pickedBox = boxes[sheet.pick] ?? null;
  const cssWidth = fitted ? fitted.width * zoom : 0;
  const cssHeight = fitted ? fitted.height * zoom : 0;
  const canvasNode = canvasRef.current;
  const editor =
    picked && pickedBox && canvasNode && canvasNode.width > 0 && cssWidth > 0
      ? editorBox(pickedBox, picked.scale, canvasNode.width, canvasNode.height, cssWidth, cssHeight)
      : null;

  const fitPreview = () => {
    setZoom(1);
  };

  const showPixels = () => {
    const current = shotRef.current;
    if (!current) {
      return;
    }
    const fittedSize = fitBox(current.width, current.height, 480, 280);
    setZoom(clampZoom(current.width / fittedSize.width));
  };

  const savePng = async () => {
    const current = shotRef.current;
    if (!current) {
      setMessage("사진을 먼저 넣으세요.");
      return;
    }
    if (!hasCaptionText(sheetRef.current)) {
      setMessage("글을 입력하세요.");
      return;
    }
    setBusy(true);
    setMessage("");
    try {
      const pickedFile = await pickSaveFile("png", captionFileName(sourceName));
      if (!pickedFile) {
        return;
      }
      const blob = await captionPng(current, sheetRef.current);
      await writePrivacyFile(current.readId, pickedFile.id, blob);
      setMessage("새 PNG로 저장했습니다. 원본 사진은 그대로입니다.");
    } catch (error) {
      setMessage(asMessage(error, "저장하지 못했습니다."));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex h-full min-h-0 flex-col bg-paper">
      <header className="flex items-center gap-2 px-3 pt-3">
        <button type="button" className="icon-btn" onClick={onBack} aria-label="뒤로">
          <ArrowLeft className="h-4 w-4" />
        </button>
        <h1 className="min-w-0 flex-1 text-[15px] font-semibold text-desk">{title || "글자 넣기"}</h1>
      </header>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
        <p className="text-xs leading-5 text-quiet">
          사진을 누르면 그 자리에 글을 넣습니다. 옮기기 표시를 끌면 위치가 바뀝니다.
          <br />
          새 PNG로 저장하고 원본은 그대로입니다. 글꼴은 이 PC의 Windows 글꼴이며, 위치·카메라 정보는 넣지 않습니다.
        </p>
        <button type="button" className="btn-primary" onClick={() => void pickPicture()} disabled={busy}>
          사진 선택
        </button>
        {shot && fitted ? (
          <PreviewFrameRim
            frameRef={frameRef}
            onEdgeDown={onEdgeDown}
            onEdgeMove={onEdgeMove}
            onEdgeUp={onEdgeUp}
            onCornerDown={onCornerDown}
            onCornerMove={onCornerMove}
            onCornerUp={onCornerUp}
          >
            <div className="relative" style={{ width: cssWidth, height: cssHeight }}>
              <canvas
                ref={canvasRef}
                className="block h-full w-full max-w-none cursor-text touch-none"
                aria-label="사진 미리보기. 누르면 글을 넣고, 글을 끌면 위치가 바뀝니다."
                onPointerDown={onPointerDown}
                onPointerMove={onPointerMove}
                onPointerUp={endGesture}
                onPointerCancel={endGesture}
              />
              {editor && picked ? (
                <>
                <textarea
                  ref={inkRef}
                  className="absolute z-[1] m-0 resize-none overflow-hidden border-0 bg-transparent outline outline-1 outline-line placeholder:text-quiet"
                  style={{
                    left: editor.left,
                    top: editor.top,
                    width: editor.width,
                    height: editor.height,
                    padding: `${editor.padY}px ${editor.padX}px`,
                    fontFamily: CAPTION_FONT,
                    fontSize: editor.font,
                    lineHeight: `${editor.lineHeight}px`,
                    color: picked.ink,
                    background: picked.plateOn ? picked.plate : "transparent",
                    boxSizing: "border-box",
                  }}
                  aria-label="글"
                  placeholder="글"
                  value={picked.letters}
                  maxLength={200}
                  onChange={(event) => putSheet(patchPicked(sheetRef.current, { letters: clipLetters(event.target.value) }))}
                />
                <div
                  role="button"
                  aria-label="글 이동"
                  className="absolute z-[2] h-2 w-2 cursor-move touch-none border border-desk bg-white"
                  style={{ left: editor.left + editor.width - 8, top: editor.top }}
                  onPointerDown={onMoveDown}
                  onPointerMove={onMoveDrag}
                  onPointerUp={endGesture}
                  onPointerCancel={endGesture}
                />
                </>
              ) : null}
            </div>
          </PreviewFrameRim>
        ) : (
          <div className="flex min-h-36 flex-col items-center justify-center gap-2 rounded-lg border border-dashed border-line bg-card px-4 py-6 text-center">
            <p className="text-sm text-desk">사진을 여기에 끌어 놓으세요</p>
            <p className="text-xs text-quiet">PNG, JPEG</p>
          </div>
        )}
        <div className="grid shrink-0 grid-cols-4 gap-2">
          <button type="button" className="btn-secondary h-9 px-1 text-xs" onClick={() => setZoom((value) => clampZoom(value * 1.25))} disabled={!shot}>
            확대
          </button>
          <button type="button" className="btn-secondary h-9 px-1 text-xs" onClick={() => setZoom((value) => clampZoom(value / 1.25))} disabled={!shot}>
            축소
          </button>
          <button type="button" className="btn-secondary h-9 px-1 text-xs" onClick={showPixels} disabled={!shot}>
            100%
          </button>
          <button type="button" className="btn-secondary h-9 px-1 text-xs" onClick={fitPreview} disabled={!shot}>
            화면 맞춤
          </button>
        </div>
        <div className="grid shrink-0 grid-cols-2 gap-2">
          <button type="button" className="btn-secondary flex h-9 items-center justify-center gap-1 px-1 text-xs" onClick={undoMark} disabled={pastCount === 0}>
            <Undo2 className="h-4 w-4" aria-hidden="true" />
            실행 취소
          </button>
          <button type="button" className="btn-secondary flex h-9 items-center justify-center gap-1 px-1 text-xs" onClick={redoMark} disabled={futureCount === 0}>
            <Redo2 className="h-4 w-4" aria-hidden="true" />
            다시 실행
          </button>
        </div>
        <div className="grid grid-cols-2 gap-2">
          <label className="flex items-center justify-between gap-2 text-sm text-desk">
            글자색
            <input
              type="color"
              aria-label="글자색"
              value={picked?.ink ?? "#1f2a2e"}
              disabled={!picked}
              onFocus={beginGesture}
              onPointerDown={beginGesture}
              onBlur={endGesture}
              onPointerUp={endGesture}
              onChange={(event) => putSheet(patchPicked(sheetRef.current, { ink: hexColor(event.target.value, sheetRef.current.notes[sheetRef.current.pick]?.ink ?? "#1f2a2e") }))}
            />
          </label>
          <label className="flex items-center justify-between gap-2 text-sm text-desk">
            배경색
            <input
              type="color"
              aria-label="배경색"
              value={picked?.plate ?? "#ffffff"}
              disabled={!picked || !picked.plateOn}
              onFocus={beginGesture}
              onPointerDown={beginGesture}
              onBlur={endGesture}
              onPointerUp={endGesture}
              onChange={(event) => putSheet(patchPicked(sheetRef.current, { plate: hexColor(event.target.value, sheetRef.current.notes[sheetRef.current.pick]?.plate ?? "#ffffff") }))}
            />
          </label>
        </div>
        <label className="flex items-center gap-2 text-sm text-desk">
          <input
            type="checkbox"
            checked={picked?.plateOn ?? true}
            disabled={!picked}
            onChange={(event) => {
              beginGesture();
              putSheet(patchPicked(sheetRef.current, { plateOn: event.target.checked }));
              endGesture();
            }}
          />
          글자 배경
        </label>
        <label className="block text-sm text-desk">
          글자 크기 {Math.round((picked?.scale ?? 0.05) * 100)}%
          <input
            className="mt-1 w-full"
            type="range"
            min={2}
            max={12}
            disabled={!picked}
            value={Math.round((picked?.scale ?? 0.05) * 100)}
            onFocus={beginGesture}
            onPointerDown={beginGesture}
            onBlur={endGesture}
            onPointerUp={endGesture}
            onChange={(event) => putSheet(patchPicked(sheetRef.current, { scale: Number(event.target.value) / 100 }))}
          />
        </label>
        <button type="button" className="btn-primary" onClick={() => void savePng()} disabled={busy || !shot}>
          PNG 저장
        </button>
        {message ? <p className="text-sm text-desk">{message}</p> : null}
      </div>
    </div>
  );
}

function editorBox(box: CaptionBox, scale: number, bitmapWidth: number, bitmapHeight: number, cssWidth: number, cssHeight: number) {
  const sx = cssWidth / bitmapWidth;
  const sy = cssHeight / bitmapHeight;
  const font = captionFontPx(bitmapWidth, scale);
  const pad = Math.round(font * 0.35);
  const lineHeight = Math.round(font * 1.35);
  return {
    left: box.left * sx,
    top: box.top * sy,
    width: Math.max(12, box.width * sx),
    height: Math.max(12, box.height * sy),
    padX: pad * sx,
    padY: pad * sy,
    font: font * sx,
    lineHeight: lineHeight * sy,
  };
}

function clampZoom(value: number): number {
  return Math.min(8, Math.max(0.25, value));
}

function fitBox(width: number, height: number, maxWidth: number, maxHeight: number): { width: number; height: number } {
  const ratio = Math.min(maxWidth / width, maxHeight / height, 1);
  return {
    width: Math.max(1, Math.round(width * ratio)),
    height: Math.max(1, Math.round(height * ratio)),
  };
}

function canvasPoint(clientX: number, clientY: number, canvas: HTMLCanvasElement): { x: number; y: number } {
  const rect = canvas.getBoundingClientRect();
  const width = rect.width || 1;
  const height = rect.height || 1;
  return {
    x: ((clientX - rect.left) / width) * canvas.width,
    y: ((clientY - rect.top) / height) * canvas.height,
  };
}

function asMessage(error: unknown, fallback: string): string {
  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }
  if (typeof error === "string" && error.trim()) {
    return error;
  }
  return fallback;
}
