import { ArrowLeft, Redo2, Undo2 } from "lucide-react";
import { useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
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
  captionFileName,
  captionPng,
  clipLetters,
  emptyCaption,
  hexColor,
  paintCaption,
  type CaptionBox,
  type CaptionMark,
} from "../services/photoCaptionService";
import type { GrantedFile } from "../services/dropSiteService";
import { pickOpenFiles, pickSaveFile } from "../services/savePick";

interface PhotoCaptionPageProps {
  title: string;
  onBack: () => void;
  startFile?: GrantedFile;
}

export function PhotoCaptionPage({ title, onBack, startFile }: PhotoCaptionPageProps) {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const frameRef = useRef<HTMLDivElement>(null);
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
  const markRef = useRef<CaptionMark>(emptyCaption());
  const boxRef = useRef<CaptionBox | null>(null);
  const dragRef = useRef<{ dx: number; dy: number } | null>(null);
  const openRef = useRef<(file: GrantedFile) => void>(() => {});
  const [shot, setShot] = useState<PrivacyShot | null>(null);
  const [mark, setMark] = useState<CaptionMark>(emptyCaption());
  const [sourceName, setSourceName] = useState("");
  const [message, setMessage] = useState("");
  const [busy, setBusy] = useState(false);
  const [zoom, setZoom] = useState(1);
  const [pastCount, setPastCount] = useState(0);
  const [futureCount, setFutureCount] = useState(0);
  const pastRef = useRef<InkPlace[]>([]);
  const futureRef = useRef<InkPlace[]>([]);
  const dragPlace = useRef<InkPlace | null>(null);
  const toneHold = useRef<InkPlace | null>(null);
  const undoRef = useRef<() => void>(() => {});
  const redoRef = useRef<() => void>(() => {});

  markRef.current = mark;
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
      boxRef.current = null;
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
    boxRef.current = paintCaption(ctx, current.image, canvas.width, canvas.height, markRef.current);
  }, [shot, mark]);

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
      const fresh = emptyCaption();
      markRef.current = fresh;
      setMark(fresh);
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

  const rememberPlace = (before: InkPlace) => {
    pastRef.current = [...pastRef.current, before].slice(-40);
    futureRef.current = [];
    setPastCount(pastRef.current.length);
    setFutureCount(0);
  };

  const applyPlace = (place: InkPlace) => {
    const next = putInk(markRef.current, place);
    markRef.current = next;
    setMark(next);
  };

  const undoMark = () => {
    const previous = pastRef.current[pastRef.current.length - 1];
    if (!previous) {
      return;
    }
    pastRef.current = pastRef.current.slice(0, -1);
    futureRef.current = [...futureRef.current, inkPlace(markRef.current)];
    setPastCount(pastRef.current.length);
    setFutureCount(futureRef.current.length);
    applyPlace(previous);
  };

  const redoMark = () => {
    const nextPlace = futureRef.current[futureRef.current.length - 1];
    if (!nextPlace) {
      return;
    }
    futureRef.current = futureRef.current.slice(0, -1);
    pastRef.current = [...pastRef.current, inkPlace(markRef.current)].slice(-40);
    setPastCount(pastRef.current.length);
    setFutureCount(futureRef.current.length);
    applyPlace(nextPlace);
  };
  undoRef.current = undoMark;
  redoRef.current = redoMark;

  const holdTone = () => {
    if (!toneHold.current) {
      toneHold.current = inkPlace(markRef.current);
    }
  };

  const releaseTone = () => {
    const held = toneHold.current;
    toneHold.current = null;
    if (!held || sameInk(held, inkPlace(markRef.current))) {
      return;
    }
    rememberPlace(held);
  };

  const onPointerDown = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    const current = shotRef.current;
    if (!canvas || !current) {
      return;
    }
    dragPlace.current = inkPlace(markRef.current);
    const point = canvasPoint(event, canvas);
    const box = boxRef.current;
    if (box && point.x >= box.left && point.x <= box.left + box.width && point.y >= box.top && point.y <= box.top + box.height) {
      dragRef.current = { dx: point.x - box.left, dy: point.y - box.top };
    } else {
      dragRef.current = { dx: 0, dy: 0 };
      setMark((prev) => {
        const next = { ...prev, x: point.x / canvas.width, y: point.y / canvas.height };
        markRef.current = next;
        return next;
      });
    }
    canvas.setPointerCapture(event.pointerId);
  };

  const onPointerMove = (event: ReactPointerEvent<HTMLCanvasElement>) => {
    const canvas = canvasRef.current;
    const drag = dragRef.current;
    if (!canvas || !drag) {
      return;
    }
    const point = canvasPoint(event, canvas);
    const x = (point.x - drag.dx) / canvas.width;
    const y = (point.y - drag.dy) / canvas.height;
    setMark((prev) => {
      const next = { ...prev, x, y };
      markRef.current = next;
      return next;
    });
  };

  const onPointerUp = () => {
    const started = dragPlace.current;
    dragPlace.current = null;
    dragRef.current = null;
    if (!started || sameInk(started, inkPlace(markRef.current))) {
      return;
    }
    rememberPlace(started);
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
    if (!clipLetters(markRef.current.letters).trim()) {
      setMessage("글을 입력하세요.");
      return;
    }
    setBusy(true);
    setMessage("");
    try {
      const picked = await pickSaveFile("png", captionFileName(sourceName));
      if (!picked) {
        return;
      }
      const blob = await captionPng(current, markRef.current);
      await writePrivacyFile(current.readId, picked.id, blob);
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
        <h1 className="min-w-0 flex-1 text-[15px] font-semibold text-desk">{title || "사진에 글자"}</h1>
      </header>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3">
          <>
            <p className="text-xs leading-5 text-quiet">
              이 PC의 PNG·JPEG에 글을 올립니다. 글자색과 배경색을 고르고, 미리보기에서 위치를 끌어 정합니다. 확대·축소와
              미리보기 위 마우스 휠은 미리보기만 바꿉니다. 원본은 바꾸지 않습니다.
            </p>
            <p className="text-[11px] leading-5 text-quiet">
              글꼴은 이 PC의 Windows 글꼴(Segoe UI, 맑은 고딕)입니다. 글꼴 파일은 설치본에 없습니다. 새 파일에는
              위치·카메라 정보가 들어가지 않습니다.
            </p>
          </>
        <p className="text-[11px] leading-5 text-quiet">
          단색 바탕과 단색 글자를 사진에 올리는 구성은 특허 검토가 필요할 수 있습니다. 특허 비침해를 보장하지
          않으며 법적 검토가 아닙니다.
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
            <canvas
              ref={canvasRef}
              className="block max-w-none cursor-move touch-none"
              style={{ width: fitted.width * zoom, height: fitted.height * zoom }}
              aria-label="사진 미리보기. 끌어서 글자 위치를 정합니다."
              onPointerDown={onPointerDown}
              onPointerMove={onPointerMove}
              onPointerUp={onPointerUp}
              onPointerCancel={onPointerUp}
            />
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
        <div className="contents">
        <label className="block text-sm text-desk">
          글
          <textarea
            className="field-input mt-1 min-h-16"
            value={mark.letters}
            maxLength={200}
            onChange={(event) =>
              setMark((prev) => {
                const next = { ...prev, letters: clipLetters(event.target.value) };
                markRef.current = next;
                return next;
              })
            }
            placeholder="사진에 넣을 글"
          />
        </label>
        <div className="grid grid-cols-2 gap-2">
          <label className="flex items-center justify-between gap-2 text-sm text-desk">
            글자색
            <input
              type="color"
              aria-label="글자색"
              value={mark.ink}
              onFocus={holdTone}
              onPointerDown={holdTone}
              onBlur={releaseTone}
              onPointerUp={releaseTone}
              onChange={(event) =>
                setMark((prev) => {
                  const next = { ...prev, ink: hexColor(event.target.value, prev.ink) };
                  markRef.current = next;
                  return next;
                })
              }
            />
          </label>
          <label className="flex items-center justify-between gap-2 text-sm text-desk">
            배경색
            <input
              type="color"
              aria-label="배경색"
              value={mark.plate}
              disabled={!mark.plateOn}
              onFocus={holdTone}
              onPointerDown={holdTone}
              onBlur={releaseTone}
              onPointerUp={releaseTone}
              onChange={(event) =>
                setMark((prev) => {
                  const next = { ...prev, plate: hexColor(event.target.value, prev.plate) };
                  markRef.current = next;
                  return next;
                })
              }
            />
          </label>
        </div>
        <label className="flex items-center gap-2 text-sm text-desk">
          <input
            type="checkbox"
            checked={mark.plateOn}
            onChange={(event) => {
              const prev = markRef.current;
              const next = { ...prev, plateOn: event.target.checked };
              if (prev.plateOn !== next.plateOn) {
                rememberPlace(inkPlace(prev));
              }
              markRef.current = next;
              setMark(next);
            }}
          />
          글자 배경
        </label>
        <label className="block text-sm text-desk">
          글자 크기 {Math.round(mark.scale * 100)}%
          <input
            className="mt-1 w-full"
            type="range"
            min={2}
            max={12}
            value={Math.round(mark.scale * 100)}
            onFocus={holdTone}
            onPointerDown={holdTone}
            onBlur={releaseTone}
            onPointerUp={releaseTone}
            onChange={(event) =>
              setMark((prev) => {
                const next = { ...prev, scale: Number(event.target.value) / 100 };
                markRef.current = next;
                return next;
              })
            }
          />
        </label>
        <button type="button" className="btn-primary" onClick={() => void savePng()} disabled={busy || !shot}>
          PNG 저장
        </button>
        {message ? <p className="text-sm text-desk">{message}</p> : null}
        </div>
      </div>
    </div>
  );
}

type InkPlace = { x: number; y: number; ink: string; plate: string; plateOn: boolean; scale: number };

function inkPlace(mark: CaptionMark): InkPlace {
  return { x: mark.x, y: mark.y, ink: mark.ink, plate: mark.plate, plateOn: mark.plateOn, scale: mark.scale };
}

function putInk(mark: CaptionMark, place: InkPlace): CaptionMark {
  return { ...mark, x: place.x, y: place.y, ink: place.ink, plate: place.plate, plateOn: place.plateOn, scale: place.scale };
}

function sameInk(a: InkPlace, b: InkPlace): boolean {
  return a.x === b.x && a.y === b.y && a.ink === b.ink && a.plate === b.plate && a.plateOn === b.plateOn && a.scale === b.scale;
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

function canvasPoint(event: ReactPointerEvent<HTMLCanvasElement>, canvas: HTMLCanvasElement): { x: number; y: number } {
  const rect = canvas.getBoundingClientRect();
  const width = rect.width || 1;
  const height = rect.height || 1;
  return {
    x: ((event.clientX - rect.left) / width) * canvas.width,
    y: ((event.clientY - rect.top) / height) * canvas.height,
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
