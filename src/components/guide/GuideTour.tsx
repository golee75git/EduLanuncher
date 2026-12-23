import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { GUIDE_STEPS, type GuideStep } from "../../data/guideSteps";
import { AiKong, type KongMood } from "./AiKong";
import "./guide.css";

const BOT_W = 80;
const BOT_H = 99;
const GAP = 6;
const EDGE = 10;
const MOVE_MS = 850;

/** 자동 모드에서 한 곳에 머무는 시간. 글이 길수록 오래 둔다. */
const stayMs = (text: string) => MOVE_MS + 2600 + text.length * 55;

type Mode = "manual" | "auto";

interface Box {
  left: number;
  top: number;
  width: number;
  height: number;
}

interface Spot {
  ring: Box | null;
  bot: { x: number; y: number };
  bubble: { x: number; y: number; width: number };
}

function findTarget(step: GuideStep | undefined): HTMLElement | null {
  if (!step) {
    return null;
  }
  // 시간표 스킨처럼 제목 줄을 따로 그리지 않는 모양이 있어 뒤의 후보를 둔다.
  for (const selector of step.selector.split("||")) {
    const found = Array.from(document.querySelectorAll<HTMLElement>(selector.trim()));
    const seen = found.find((element) => element.getClientRects().length > 0);
    if (seen) {
      return seen;
    }
  }
  return null;
}

/** 홈 목록 칸만 내린다. scrollIntoView는 바깥 화면까지 밀 수 있어 쓰지 않는다. */
function showInList(target: HTMLElement | null) {
  const area = target?.closest<HTMLElement>("[data-band-scroll]");
  if (!target || !area) {
    return;
  }
  const view = area.getBoundingClientRect();
  const rect = target.getBoundingClientRect();
  if (rect.top < view.top) {
    area.scrollTop -= view.top - rect.top + EDGE;
  } else if (rect.bottom > view.bottom) {
    area.scrollTop += Math.min(rect.bottom - view.bottom + EDGE, rect.top - view.top);
  }
}

const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), Math.max(min, max));

/** 대상 아래에 캐릭터, 그 아래에 말풍선. 아래가 좁으면 위로 뒤집는다. 대상은 가리지 않는다. */
function placeGuide(stage: DOMRect, target: HTMLElement | null, bubbleHeight: number): Spot {
  const width = Math.min(290, stage.width - EDGE * 2);
  if (!target) {
    const x = (stage.width - BOT_W) / 2;
    const y = clamp(stage.height * 0.3, EDGE, stage.height - BOT_H - bubbleHeight - EDGE);
    return { ring: null, bot: { x, y }, bubble: { x: (stage.width - width) / 2, y: y + BOT_H + GAP, width } };
  }
  const rect = target.getBoundingClientRect();
  const ring = { left: rect.left - stage.left, top: rect.top - stage.top, width: rect.width, height: rect.height };
  const middle = ring.left + ring.width / 2;
  const below = ring.top + ring.height + GAP + BOT_H + GAP + bubbleHeight <= stage.height - EDGE;
  // 위아래 어디에도 자리가 없으면 남는 곳이 넓은 쪽 끝에 선다.
  const fitsAbove = ring.top - GAP - BOT_H - GAP - bubbleHeight >= EDGE;
  const roomBelow = stage.height - (ring.top + ring.height);
  const under = below || (!fitsAbove && roomBelow >= ring.top);
  const botY = below
    ? ring.top + ring.height + GAP
    : fitsAbove
      ? ring.top - GAP - BOT_H
      : under
        ? stage.height - EDGE - bubbleHeight - GAP - BOT_H
        : EDGE + bubbleHeight + GAP;
  return {
    ring,
    bot: { x: clamp(middle - BOT_W / 2, EDGE, stage.width - BOT_W - EDGE), y: botY },
    bubble: {
      x: clamp(middle - width / 2, EDGE, stage.width - width - EDGE),
      y: under ? botY + BOT_H + GAP : botY - GAP - bubbleHeight,
      width,
    },
  };
}

interface GuideTourProps {
  onClose: () => void;
}

export function GuideTour({ onClose }: GuideTourProps) {
  // 시작할 때 화면에 있는 곳만 안내한다. 마지막 하나는 마침 인사다.
  const [steps] = useState(() => GUIDE_STEPS.filter((step) => findTarget(step)));
  const [index, setIndex] = useState(0);
  const [mode, setMode] = useState<Mode>("manual");
  // 부를 때만 나오는 캐릭터라 기본은 움직인다. Windows 애니메이션이 꺼진 PC에서도 같고, 여기서 끌 수 있다.
  const [motion, setMotion] = useState(true);
  const [mood, setMood] = useState<KongMood>("wave");
  const [moving, setMoving] = useState(false);
  const [spot, setSpot] = useState<Spot | null>(null);
  const stageRef = useRef<HTMLDivElement>(null);
  const bubbleRef = useRef<HTMLDivElement>(null);
  const lastBot = useRef<{ x: number; y: number } | null>(null);
  // 걷는 쪽을 보고, 도착하면 가리키는 곳을 본다.
  const [heading, setHeading] = useState(0);
  const step = steps[index];
  const done = index >= steps.length;
  const auto = mode === "auto";

  // 안내하며 내린 스크롤은 끝날 때 되돌린다.
  useEffect(() => {
    const area = document.querySelector<HTMLElement>("[data-band-scroll]");
    const top = area?.scrollTop ?? 0;
    return () => {
      if (area) {
        area.scrollTop = top;
      }
    };
  }, []);

  const measure = useCallback(() => {
    const stage = stageRef.current;
    const bubble = bubbleRef.current;
    if (stage && bubble) {
      setSpot(placeGuide(stage.getBoundingClientRect(), findTarget(step), bubble.offsetHeight));
    }
  }, [step]);

  useLayoutEffect(() => {
    // 홈 아래쪽에 있는 곳은 보이도록 올린 뒤 잰다.
    showInList(findTarget(step));
    measure();
  }, [measure, step]);

  // 창 크기, 화면 배율, 스크롤이 바뀌면 다시 잰다.
  useEffect(() => {
    const observer = new ResizeObserver(measure);
    if (stageRef.current) {
      observer.observe(stageRef.current);
    }
    window.addEventListener("resize", measure);
    window.addEventListener("scroll", measure, true);
    return () => {
      observer.disconnect();
      window.removeEventListener("resize", measure);
      window.removeEventListener("scroll", measure, true);
    };
  }, [measure]);

  // 이동하는 동안에는 걷거나 뛰고, 도착하면 가리킨다.
  useEffect(() => {
    if (!spot) {
      return;
    }
    const from = lastBot.current;
    lastBot.current = spot.bot;
    const arrive: KongMood = done || !from ? "wave" : "point";
    if (!from || (Math.abs(from.x - spot.bot.x) < 2 && Math.abs(from.y - spot.bot.y) < 2)) {
      setMood(arrive);
      return;
    }
    setMoving(true);
    setHeading(Math.sign(Math.round(spot.bot.x - from.x)));
    setMood(Math.abs(spot.bot.y - from.y) > 40 ? "jump" : "walk");
    const timer = window.setTimeout(() => {
      setMoving(false);
      setMood(arrive);
    }, MOVE_MS);
    return () => window.clearTimeout(timer);
  }, [spot?.bot.x, spot?.bot.y, done]);

  useEffect(() => {
    if (!auto || done) {
      return;
    }
    const timer = window.setTimeout(() => setIndex((value) => value + 1), stayMs(step.text));
    return () => window.clearTimeout(timer);
  }, [auto, done, step]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const typing = auto || event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
      if (event.key === "Escape") {
        onClose();
      } else if (!typing && event.key === "ArrowRight") {
        setIndex((value) => Math.min(value + 1, steps.length));
      } else if (!typing && event.key === "ArrowLeft") {
        setIndex((value) => Math.max(value - 1, 0));
      } else {
        return;
      }
      event.preventDefault();
      event.stopPropagation();
    };
    // 패널이 숨으면 끝내서 애니메이션을 남기지 않는다.
    const onHide = () => {
      if (document.hidden) {
        onClose();
      }
    };
    window.addEventListener("keydown", onKey, true);
    document.addEventListener("visibilitychange", onHide);
    return () => {
      window.removeEventListener("keydown", onKey, true);
      document.removeEventListener("visibilitychange", onHide);
    };
  }, [auto, onClose, steps.length]);

  const gaze = spot?.ring ? (spot.ring.left + spot.ring.width / 2 - (spot.bot.x + BOT_W / 2)) / 90 : 0;
  const eyes = moving ? heading : clamp(gaze, -1, 1);
  const above = spot?.ring ? spot.bot.y < spot.ring.top : false;

  return (
    <div ref={stageRef} className={motion ? "guide-stage" : "guide-stage guide-still"}>
      {spot?.ring && !done ? <div className="guide-ring" style={spot.ring} /> : null}
      <div
        className="guide-bot"
        style={{
          width: BOT_W,
          height: BOT_H,
          transform: `translate(${spot?.bot.x ?? 0}px, ${spot?.bot.y ?? 0}px)`,
          visibility: spot ? "visible" : "hidden",
        }}
      >
        <AiKong mood={mood} look={eyes} />
        {moving || done || !step ? null : (
          <span key={step.id} className="kong-sparks" aria-hidden="true">
            <i />
            <i />
            <i />
          </span>
        )}
      </div>
      <div
        ref={bubbleRef}
        className={`guide-bubble${above ? " guide-bubble-above" : ""}${moving && motion ? " guide-bubble-away" : ""}`}
        role="dialog"
        aria-label="길잡이"
        style={{
          width: spot?.bubble.width ?? 290,
          left: spot?.bubble.x ?? 0,
          top: spot?.bubble.y ?? 0,
          visibility: spot ? "visible" : "hidden",
        }}
      >
        <div className="guide-modes" role="group" aria-label="안내 방식">
          {(["manual", "auto"] as const).map((value) => (
            <button key={value} type="button" aria-pressed={mode === value} onClick={() => setMode(value)}>
              {value === "manual" ? "수동" : "자동"}
            </button>
          ))}
          <label className="guide-motion">
            <input type="checkbox" checked={motion} onChange={(event) => setMotion(event.target.checked)} />
            움직임
          </label>
          <span className="guide-count">{done ? "" : `${index + 1} / ${steps.length}`}</span>
        </div>
        <div aria-live="polite">
          <p className="guide-title">{done ? "다 둘러봤어요" : step.title}</p>
          <p className="guide-text">
            {done ? "저는 AI콩입니다. 다시 보고 싶으면 아래의 길잡이를 눌러 주세요." : step.text}
          </p>
        </div>
        {auto && !done ? (
          <div key={step.id} className="guide-time" style={{ animationDuration: `${stayMs(step.text)}ms` }} />
        ) : null}
        <div className="guide-row guide-actions">
          <button type="button" onClick={onClose}>
            그만보기
          </button>
          {auto ? null : (
            <>
              <button type="button" disabled={index === 0} onClick={() => setIndex(index - 1)}>
                이전
              </button>
              <button type="button" className="guide-main" disabled={done} onClick={() => setIndex(index + 1)}>
                다음
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
