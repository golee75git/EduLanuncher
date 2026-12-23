/** 길잡이 캐릭터 'AI콩'. 저장소의 ai_kong.png 모습을 바탕으로 도형과 그라데이션만으로 그린다. */
import type { CSSProperties } from "react";

export type KongMood = "walk" | "jump" | "wave" | "point";

interface AiKongProps {
  mood: KongMood;
  /** 눈과 고개가 향하는 쪽. -1(왼쪽) ~ 1(오른쪽) */
  look: number;
}

function Arm({ side }: { side: "l" | "r" }) {
  const x = side === "l" ? 35 : 65;
  const end = side === "l" ? 22 : 78;
  return (
    <g className={`kong-arm kong-arm-${side}`}>
      <path d={`M${x} 82L${end} 96`} stroke="url(#kong-limb)" strokeWidth="9" strokeLinecap="round" />
      <circle cx={end} cy="96" r="6" fill="url(#kong-blue)" />
      <circle cx={end - 2} cy="94" r="1.8" fill="#fff" opacity="0.6" />
    </g>
  );
}

function Foot({ side }: { side: "l" | "r" }) {
  const x = side === "l" ? 30 : 54;
  return (
    <g className={`kong-leg kong-leg-${side}`}>
      <path d={`M${x + 8} 103v6`} stroke="#9db8e2" strokeWidth="7" strokeLinecap="round" />
      <rect x={x} y="107" width="17" height="10" rx="5" fill="url(#kong-blue)" />
      <rect x={x + 3} y="108.5" width="8" height="2.5" rx="1.25" fill="#fff" opacity="0.45" />
    </g>
  );
}

export function AiKong({ mood, look }: AiKongProps) {
  return (
    <svg className={`kong kong-${mood}`} viewBox="0 0 100 124" aria-hidden="true" style={{ "--look": look } as CSSProperties}>
      <defs>
        <radialGradient id="kong-shell" cx="0.36" cy="0.26" r="0.85">
          <stop offset="0" stopColor="#ffffff" />
          <stop offset="0.55" stopColor="#eaf1fd" />
          <stop offset="1" stopColor="#a8c0ea" />
        </radialGradient>
        <radialGradient id="kong-blue" cx="0.34" cy="0.28" r="0.85">
          <stop offset="0" stopColor="#a9d0ff" />
          <stop offset="0.45" stopColor="#4a89dc" />
          <stop offset="1" stopColor="#24529c" />
        </radialGradient>
        <linearGradient id="kong-limb" x1="0" y1="0" x2="0" y2="1" gradientUnits="objectBoundingBox">
          <stop offset="0" stopColor="#8dbbf5" />
          <stop offset="1" stopColor="#3b72c4" />
        </linearGradient>
        <linearGradient id="kong-screen" x1="0" y1="0" x2="0.3" y2="1">
          <stop offset="0" stopColor="#2c4472" />
          <stop offset="0.5" stopColor="#1b2d4a" />
          <stop offset="1" stopColor="#0d1830" />
        </linearGradient>
        <radialGradient id="kong-floor">
          <stop offset="0" stopColor="#1f3358" stopOpacity="0.4" />
          <stop offset="1" stopColor="#1f3358" stopOpacity="0" />
        </radialGradient>
      </defs>

      <ellipse className="kong-shade" cx="50" cy="119" rx="32" ry="5" fill="url(#kong-floor)" />

      <g className="kong-all">
        <Foot side="l" />
        <Foot side="r" />
        <Arm side="l" />

        <rect x="31" y="72" width="38" height="34" rx="15" fill="url(#kong-shell)" stroke="#97b1de" strokeWidth="1.2" />
        <rect x="37" y="85" width="26" height="13" rx="4.5" fill="url(#kong-blue)" />
        <rect x="39" y="86.3" width="22" height="3.4" rx="1.7" fill="#fff" opacity="0.28" />
        <text x="50" y="95" textAnchor="middle" fontSize="9.5" fontWeight="800" fill="#fff">
          AI
        </text>
        <ellipse cx="50" cy="75" rx="17" ry="4" fill="#5f7db5" opacity="0.28" />

        <g className="kong-head">
          <g className="kong-antenna">
            <path d="M50 22V11" stroke="#4a89dc" strokeWidth="3.6" strokeLinecap="round" />
            <circle className="kong-halo" cx="50" cy="9" r="9" fill="#6fe0ff" opacity="0" />
            <circle cx="50" cy="9" r="6" fill="url(#kong-blue)" />
            <circle cx="48" cy="6.8" r="1.8" fill="#fff" opacity="0.85" />
          </g>
          <ellipse cx="13" cy="48" rx="6" ry="11" fill="url(#kong-blue)" />
          <ellipse cx="87" cy="48" rx="6" ry="11" fill="url(#kong-blue)" />
          <rect x="14" y="20" width="72" height="54" rx="23" fill="url(#kong-shell)" stroke="#97b1de" strokeWidth="1.4" />
          <path d="M22 62Q50 76 78 62" fill="none" stroke="#7f9ccf" strokeWidth="3" strokeLinecap="round" opacity="0.28" />
          <ellipse cx="34" cy="25.5" rx="13" ry="3.2" fill="#fff" opacity="0.95" transform="rotate(-12 34 25.5)" />

          <g className="kong-screen">
            <rect x="21" y="29" width="58" height="37" rx="15" fill="url(#kong-screen)" stroke="#0a1224" strokeWidth="1.2" />
            <g className="kong-face">
              <g className="kong-eyes">
                <rect className="kong-eye" x="33" y="38" width="8" height="13" rx="4" fill="#63e0ff" />
                <rect className="kong-eye" x="59" y="38" width="8" height="13" rx="4" fill="#63e0ff" />
                <circle cx="38.5" cy="41" r="1.6" fill="#fff" />
                <circle cx="64.5" cy="41" r="1.6" fill="#fff" />
              </g>
              <g className="kong-happy" fill="none" stroke="#63e0ff" strokeWidth="3.6" strokeLinecap="round">
                <path d="M32 47q5-8 10 0" />
                <path d="M58 47q5-8 10 0" />
              </g>
              <path className="kong-smile" d="M43 55q7 6 14 0" fill="none" stroke="#63e0ff" strokeWidth="2.6" strokeLinecap="round" />
              <ellipse className="kong-mouth" cx="50" cy="57" rx="5" ry="3.6" fill="#63e0ff" />
              <ellipse cx="29" cy="55" rx="3.6" ry="2.2" fill="#ff8fb0" opacity="0.55" />
              <ellipse cx="71" cy="55" rx="3.6" ry="2.2" fill="#ff8fb0" opacity="0.55" />
            </g>
            <path d="M25 44C26 34 32 31 45 31.5L30 62C26 59 25 53 25 44Z" fill="#fff" opacity="0.09" />
          </g>
        </g>

        {/* 들어 올린 팔이 머리에 가리지 않도록 맨 위에 그린다. */}
        <Arm side="r" />
      </g>
    </svg>
  );
}
