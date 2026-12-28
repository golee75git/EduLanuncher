import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { GUIDE_COURSES, GUIDE_STEPS, GUIDE_WELCOME, type GuideStep } from "../../data/guideSteps";
import { useGuideStore } from "../../stores/guideStore";
import { useSettingsStore } from "../../stores/settingsStore";
import { AiKong, type KongMood } from "./AiKong";
import { BOT_H, BOT_W, REST_H, REST_W, restPoint, useKongDrag, type Point } from "./kongPlace";
import "./guide.css";

const GAP = 6;
const EDGE = 10;
const MOVE_MS = 850;
const LEAVE_MS = 1100;
/** 다 둘러본 뒤 마침 인사를 보여 주는 시간. */
const DONE_MS = 4000;
/** 끌어다 놓은 자리에서 쉬는 시간. */
const HOLD_MS = 30000;

/** 자동 모드에서 한 곳에 머무는 시간. 글이 길수록 오래 둔다. */
const stayMs = (step: GuideStep) => MOVE_MS + 2600 + step.text.length * 55;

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
  if (!step?.selector) {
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

/** 대상이 든 목록 칸만 내린다. scrollIntoView는 바깥 화면까지 밀 수 있어 쓰지 않는다. */
function showInList(target: HTMLElement | null) {
  let area = target?.parentElement ?? null;
  while (area && !/(auto|scroll)/.test(getComputedStyle(area).overflowY)) {
    area = area.parentElement;
  }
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

export function GuideTour({ onClose }: { onClose: () => void }) {
  const { welcome,auto, course, after, setAuto, enter, back } = useGuideStore();
  // 화면이 그려진 뒤, 있는 곳만 안내할 목록으로 정한다.
  const [steps, setSteps] = useState<GuideStep[]>([]);
  const [ready, setReady] = useState(false);
  const [index, setIndex] = useState(0);
  useLayoutEffect(() => {
    const all = course ? GUIDE_COURSES[course].steps : GUIDE_STEPS;
    const present = all.filter((item) => findTarget(item));
    const found = welcome && !course ? [GUIDE_WELCOME, ...present] : present;
    setSteps(found);
    // 자세히 보기에서 돌아오면 그다음 곳부터 잇는다.
    const from = course ? -1 : found.findIndex((item) => item.id === after);
    setIndex(from + 1);
    setReady(true);
  }, []);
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
  // 그만보면 캐릭터가 돌면서 쉬는 자리로 돌아간 뒤 닫는다.
  const [leaving, setLeaving] = useState(false);
  const botRef = useRef<HTMLDivElement>(null);
  // 길잡이를 눌러 열었으면 그 글자에서 돌면서 나온다. 자세히 보기를 오갈 때는 돌지 않는다.
  const fromLink = useRef(useGuideStore.getState().fromLink);
  const [arriving, setArriving] = useState(fromLink.current);
  // 끌어다 놓은 곳. 30초 동안 눈을 감고 쉰 뒤 다음 안내로 간다.
  const [held, setHeld] = useState<Point | null>(null);
  // 길잡이 글자로 연 것이 아니면 쉬던 자리에서 걸어 나온다.
  const fromRest = useRef(!fromLink.current && !course && !after);
  const quit = useCallback(() => {
    if (motion && botRef.current && lastBot.current) {
      setLeaving(true);
    } else {
      onClose();
    }
  }, [motion, onClose]);

  useEffect(() => {
    const bot = botRef.current;
    const stage = stageRef.current?.getBoundingClientRect();
    const from = lastBot.current;
    if (!leaving || !bot || !stage || !from) {
      return;
    }
    const rest = restPoint(stage, useSettingsStore.getState().settings.kongSpot);
    const x = rest.x + REST_W / 2;
    const y = rest.y + REST_H / 2;
    const spin = bot.animate(
      [
        { transform: `translate(${from.x}px, ${from.y}px) rotate(0deg) scale(1)`, opacity: 1 },
        { opacity: 1, offset: 0.8 },
        { transform: `translate(${x - BOT_W / 2}px, ${y - BOT_H / 2}px) rotate(1440deg) scale(${REST_W / BOT_W})`, opacity: 1 },
      ],
      { duration: LEAVE_MS, easing: "cubic-bezier(0.45, 0, 0.7, 1)", fill: "forwards" },
    );
    spin.onfinish = onClose;
    return () => spin.cancel();
  }, [leaving]);
  const { drag, bind } = useKongDrag({
    onStart: () => setHeld(null),
    onDrop: (point) => {
      lastBot.current = point;
      setHeld(point);
    },
    onTap: quit,
  });
  const done = ready && index >= steps.length;
  const lastInCourse = Boolean(course) && index === steps.length - 1;

  // 자세히 보기가 끝나면 마침 인사 없이 홈 안내로 돌아간다.
  useEffect(() => {
    if (course && done) {
      back();
    }
  }, [course, done, back]);

  // 다 둘러보면 마침 인사를 읽을 틈을 두고 제자리로 돌아간다. 끌어 둔 동안에는 기다린다.
  useEffect(() => {
    if (!done || course || leaving || held || drag) {
      return;
    }
    const timer = window.setTimeout(quit, DONE_MS);
    return () => window.clearTimeout(timer);
    // quit은 App이 다시 그려질 때마다 새로 생겨, 넣으면 시간이 처음부터 다시 간다.
  }, [done, course, leaving, held, drag !== null, motion]);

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
    if (ready && stage && bubble) {
      setSpot(placeGuide(stage.getBoundingClientRect(), findTarget(step), bubble.offsetHeight));
    }
  }, [step, ready]);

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

  const placed = spot !== null;
  useLayoutEffect(() => {
    if (!placed || !fromLink.current) {
      return;
    }
    const bot = botRef.current;
    const stage = stageRef.current?.getBoundingClientRect();
    const link = document.querySelector('[data-guide="guide-link"]')?.getBoundingClientRect();
    const to = lastBot.current ?? spot?.bot;
    useGuideStore.setState({ fromLink: false });
    if (!bot || !stage || !link || !to || !motion) {
      setArriving(false);
      return;
    }
    const x = link.left - stage.left + link.width / 2 - BOT_W / 2;
    const y = link.top - stage.top + link.height / 2 - BOT_H / 2;
    const spin = bot.animate(
      [
        { transform: `translate(${x}px, ${y}px) rotate(-1440deg) scale(0.08)`, opacity: 0 },
        { opacity: 1, offset: 0.2 },
        { transform: `translate(${to.x}px, ${to.y}px) rotate(0deg) scale(1)`, opacity: 1 },
      ],
      { duration: LEAVE_MS, easing: "cubic-bezier(0.3, 0, 0.55, 1)", fill: "backwards" },
    );
    spin.onfinish = () => setArriving(false);
    return () => spin.cancel();
  }, [placed]);

  useLayoutEffect(() => {
    const bot = botRef.current;
    const stage = stageRef.current?.getBoundingClientRect();
    if (!spot || !fromRest.current || !bot || !stage) {
      return;
    }
    fromRest.current = false;
    const rest = restPoint(stage, useSettingsStore.getState().settings.kongSpot);
    const from = { x: rest.x + (REST_W - BOT_W) / 2, y: rest.y + (REST_H - BOT_H) / 2 };
    lastBot.current = from;
    bot.animate(
      [
        { transform: `translate(${from.x}px, ${from.y}px) scale(${REST_W / BOT_W})` },
        { transform: `translate(${spot.bot.x}px, ${spot.bot.y}px) scale(1)` },
      ],
      { duration: MOVE_MS, easing: "cubic-bezier(0.45, 0.05, 0.35, 1)" },
    );
  }, [placed]);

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
    if (!auto || !step || leaving || held || drag) {
      return;
    }
    // 자동 안내는 자세한 설명이 있는 곳에서 그 화면으로 들어갔다가 돌아온다.
    const next = step.detail && !welcome ? () => enter(step.detail!, step.id) : () => setIndex((value) => value + 1);
    const timer = window.setTimeout(next, stayMs(step));
    return () => window.clearTimeout(timer);
  }, [auto, done, step, leaving, held, drag !== null]);

  // 30초를 쉬었으면 다음 곳으로 간다. 홈의 마지막 곳이었으면 쉬는 자리로 돌아간다.
  const resume = () => {
    lastBot.current = held;
    setHeld(null);
    const next = index + 1;
    if (!course && next >= steps.length) {
      quit();
    } else if (auto && step?.detail && !welcome) {
      enter(step.detail, step.id);
    } else {
      const stage = stageRef.current;
      const bubble = bubbleRef.current;
      showInList(findTarget(steps[next]));
      if (stage && bubble) {
        setSpot(placeGuide(stage.getBoundingClientRect(), findTarget(steps[next]), bubble.offsetHeight));
      }
      setIndex(next);
    }
  };
  useEffect(() => {
    if (!held || leaving) {
      return;
    }
    const timer = window.setTimeout(resume, HOLD_MS);
    return () => window.clearTimeout(timer);
  }, [held, leaving]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const typing = auto || event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement;
      if (event.key === "Escape") {
        quit();
      } else if (!typing && event.key === "ArrowRight") {
        setHeld(null);
        setIndex((value) => Math.min(value + 1, steps.length));
      } else if (!typing && event.key === "ArrowLeft") {
        setHeld(null);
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
  }, [auto, onClose, quit, steps.length]);

  const gaze = spot?.ring ? (spot.ring.left + spot.ring.width / 2 - (spot.bot.x + BOT_W / 2)) / 90 : 0;
  const eyes = moving ? heading : clamp(gaze, -1, 1);
  const above = spot?.ring ? spot.bot.y < spot.ring.top : false;

  const parked = drag ?? held;
  const at = parked ?? spot?.bot;

  return (
    <div ref={stageRef} className={motion ? "guide-stage" : "guide-stage guide-still"}>
      {spot?.ring && !done && !leaving && !parked ? <div className="guide-ring" style={spot.ring} /> : null}
      <div
        ref={botRef}
        className={drag ? "guide-bot guide-bot-dragging" : "guide-bot"}
        {...bind}
        style={{
          width: BOT_W,
          height: BOT_H,
          transform: `translate(${at?.x ?? 0}px, ${at?.y ?? 0}px)`,
          visibility: spot ? "visible" : "hidden",
        }}
      >
        <AiKong mood={leaving || arriving ? "jump" : drag ? "walk" : held ? "rest" : mood} look={parked ? 0 : eyes} />
        {moving || leaving || arriving || parked || done || !step ? null : (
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
          visibility: spot && !leaving && !arriving && !parked ? "visible" : "hidden",
        }}
      >
        <div className="guide-modes" role="group" aria-label="안내 방식">
          {(["manual", "auto"] as const).map((value) => (
            <button key={value} type="button" aria-pressed={auto === (value === "auto")} onClick={() => setAuto(value === "auto")}>
              {value === "manual" ? "수동" : "자동"}
            </button>
          ))}
          <label className="guide-motion">
            <input type="checkbox" checked={motion} onChange={(event) => setMotion(event.target.checked)} />
            움직임
          </label>
          <span className="guide-count">
            {step && step.id !== "welcome"
              ? course
                ? `${GUIDE_COURSES[course].name} ${index + 1} / ${steps.length}`
                : `${index + (welcome ? 0 : 1)} / ${steps.length - (welcome ? 1 : 0)}`
              : ""}
          </span>
        </div>
        <div aria-live="polite">
          <p className="guide-title">{step ? step.title : "다 둘러봤어요"}</p>
          <p className="guide-text">
            {step ? step.text : "저는 AI콩입니다. 다시 보고 싶으면 아래의 길잡이를 눌러 주세요."}
          </p>
        </div>
        {auto && step ? (
          <div key={step.id} className="guide-time" style={{ animationDuration: `${stayMs(step)}ms` }} />
        ) : null}
        {step?.detail ? (
          <button type="button" className="guide-detail" onClick={() => enter(step.detail!, step.id)}>
            {GUIDE_COURSES[step.detail].name} 자세히 보기
          </button>
        ) : null}
        {step && course ? (
          <button type="button" className="guide-detail" onClick={back}>
            자세히 건너뛰고 홈으로
          </button>
        ) : null}
        <div className="guide-row guide-actions">
          <button type="button" onClick={quit}>
            그만보기
          </button>
          {auto ? null : (
            <>
              <button type="button" disabled={index === 0} onClick={() => setIndex(index - 1)}>
                이전
              </button>
              <button type="button" className="guide-main" disabled={done} onClick={() => setIndex(index + 1)}>
                {lastInCourse ? "홈으로" : "다음"}
              </button>
            </>
          )}
        </div>
      </div>
    </div>
  );
}
