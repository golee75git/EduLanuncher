import { useLayoutEffect, useRef, useState } from "react";
import { useGuideStore } from "../../stores/guideStore";
import { useSettingsStore } from "../../stores/settingsStore";
import { AiKong } from "./AiKong";
import { REST_H, REST_W, restPoint, useKongDrag, type Point } from "./kongPlace";
import "./guide.css";

/** 길잡이를 하지 않을 때 홈에서 눈을 감고 쉰다. 누르면 길잡이를 열고, 끌면 그 자리에 둔다. */
export function RestKong() {
  const saved = useSettingsStore((state) => state.settings.kongSpot);
  const update = useSettingsStore((state) => state.update);
  const wake = useGuideStore((state) => state.wake);
  const stageRef = useRef<HTMLDivElement>(null);
  const [spot, setSpot] = useState<Point | null>(null);

  useLayoutEffect(() => {
    const stage = stageRef.current;
    if (!stage) {
      return;
    }
    const measure = () => setSpot(restPoint(stage.getBoundingClientRect(), saved));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(stage);
    return () => observer.disconnect();
  }, [saved]);

  const { drag, bind } = useKongDrag({
    onDrop: (at) => {
      const stage = stageRef.current?.getBoundingClientRect();
      if (!stage) {
        return;
      }
      setSpot(at);
      // 창 크기가 바뀌어도 같은 구석 가까이에 있도록 오른쪽과 아래에서 잰다.
      void update({ kongSpot: { right: Math.round(stage.width - at.x - REST_W), bottom: Math.round(stage.height - at.y - REST_H) } });
    },
    onTap: wake,
  });
  const place = drag ?? spot;

  return (
    <div ref={stageRef} className="guide-stage kong-home">
      <button
        type="button"
        className={drag ? "guide-bot guide-bot-dragging" : "guide-bot guide-bot-resting"}
        aria-label="AI콩. 누르면 길잡이를 시작합니다"
        title="누르면 길잡이, 끌면 자리를 옮깁니다"
        style={{
          width: REST_W,
          height: REST_H,
          transform: `translate(${place?.x ?? 0}px, ${place?.y ?? 0}px)`,
          visibility: place ? "visible" : "hidden",
        }}
        // 글쇠로 누른 경우만 받는다. 마우스는 끌기에서 처리한다.
        onClick={(event) => event.detail === 0 && wake()}
        {...bind}
      >
        <AiKong mood={drag ? "walk" : "rest"} look={0} />
      </button>
    </div>
  );
}
