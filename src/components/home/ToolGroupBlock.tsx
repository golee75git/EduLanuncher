import { CalendarRange, Compass, Keyboard, Plus, Type, Wrench, type LucideIcon } from "lucide-react";
import { favoriteEmptyText } from "../../data/toolGroups";
import type { HomeAction } from "../../pages/HomePage";
import { openTextToolWindow } from "../../services/windowService";
import { useSettingsStore } from "../../stores/settingsStore";
import { allListColumns, homeListColumns, isPriorSkin, isZoneSkin } from "../../types/settings";
import type { ToolItem, ToolType } from "../../types/tool";
import { FavoriteGrid } from "../FavoriteGrid";

interface ToolGroupBlockProps {
  group: { type: ToolType; label: string; shown: ToolItem[] };
  selectedId?: string;
  /** 제목 줄을 끌어 옮기는 속성. 띄울 수 없는 묶음과 쪽지에서는 없다. */
  grab?: object;
  moving?: boolean;
  onAction: (action: HomeAction) => void;
  onFavorite: (tool: ToolItem) => void;
}

function groupDotColor(type: ToolType): string | null {
  if (type === "app") {
    return "var(--hue-5-fg)";
  }
  if (type === "file" || type === "folder") {
    return "var(--hue-4-fg)";
  }
  return null;
}

export function HomeDot({ color }: { color: string | null }) {
  if (!color) {
    return null;
  }
  return <span className="home-dot" style={{ background: color }} aria-hidden="true" />;
}

function WorkToolMark({ icon: Icon }: { icon: LucideIcon }) {
  return <Icon className="h-4 w-4 shrink-0" aria-hidden="true" />;
}

/** 홈의 도구 묶음 한 칸(사이트·프로그램·파일·폴더·업무도구). 바탕화면 쪽지도 이 모양을 그대로 쓴다. */
export function ToolGroupBlock({ group, selectedId, grab, moving, onAction, onFavorite }: ToolGroupBlockProps) {
  const settings = useSettingsStore((state) => state.settings);
  const prior = isPriorSkin(settings.panelSkin);
  const zone = isZoneSkin(settings.panelSkin);
  const band = group.type === "internal" ? undefined : group.type;
  const className = `skin-group${moving ? " band-moving" : ""}`;
  const linkClass = prior
    ? "inline-flex items-center gap-1 rounded-full px-2 py-0.5 text-[11px] font-medium text-ink transition-colors duration-150 hover:bg-ink-soft"
    : "inline-flex h-8 items-center gap-1 rounded-lg px-2 text-[11px] font-medium home-link transition-colors duration-150 hover:bg-ink-soft focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink";
  const internalLinks = (
    <>
      <button type="button" data-guide="shortcuts" className={linkClass} onClick={() => onAction({ type: "shortcuts" })}>
        <WorkToolMark icon={Keyboard} />
        단축키
      </button>
      <button type="button" data-guide="topics" className={linkClass} onClick={() => onAction({ type: "topics" })}>
        <WorkToolMark icon={Compass} />
        업무자료
      </button>
      <button type="button" data-guide="computer" className={linkClass} onClick={() => onAction({ type: "computer-tools" })}>
        <WorkToolMark icon={Wrench} />
        컴퓨터도구
      </button>
      <button type="button" data-guide="handover" className={linkClass} onClick={() => onAction({ type: "work-handover" })}>
        <WorkToolMark icon={CalendarRange} />
        업무 인수인계
      </button>
      <button type="button" data-guide="text-tool" className={linkClass} onClick={() => void openTextToolWindow()}>
        <WorkToolMark icon={Type} />
        텍스트도구
      </button>
    </>
  );
  // 사이트 묶음의 인터넷 즐겨찾기. 추가 오른쪽에 두고 모양은 스킨마다 다르게 그린다.
  const favLink =
    group.type === "url" ? (
      <button type="button" className={`fav-link${zone ? " zoned" : ""}`} onClick={() => onAction({ type: "pc-urls" })}>
        인터넷 즐겨찾기
      </button>
    ) : null;
  const grid = (
    <FavoriteGrid
      tools={group.shown}
      layout="list"
      columns={prior ? homeListColumns(settings.panelWidth) : allListColumns(settings.panelWidth, settings.listColumns)}
      emptyText={favoriteEmptyText(group.type)}
      selectedId={selectedId}
      onLaunch={(tool) => onAction({ type: "launch", tool })}
      onFavorite={onFavorite}
      onEdit={(tool) => onAction({ type: "edit", tool })}
      onDelete={(tool) => onAction({ type: "remove", tool })}
    />
  );

  if (zone) {
    return (
      <div className={className} data-group={group.type} data-band={band}>
        <div className="skin-ghead mb-1.5 flex items-start gap-1" {...grab}>
          <h3 className="skin-gname flex shrink-0 items-center gap-1 pt-2 text-[12px] font-medium text-quiet">
            <HomeDot color={groupDotColor(group.type)} />
            {group.label}
          </h3>
          <div className="skin-gacts flex min-w-0 flex-1 flex-wrap items-center justify-end gap-1">
            <span className="sz-do">
              <button type="button" className={linkClass} onClick={() => onAction({ type: "group", groupType: group.type })}>
                모두
              </button>
              <button
                type="button"
                className="home-plus inline-flex h-8 items-center justify-center gap-0.5 rounded-lg px-2 text-[11px] font-medium text-ink transition-colors duration-150 hover:bg-ink-soft focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"
                onClick={() => onAction({ type: "edit", createType: group.type })}
                aria-label={`${group.label} 추가`}
                title={`${group.label} 추가`}
              >
                <Plus className="h-3.5 w-3.5" />
                추가
              </button>
            </span>
            {favLink}
          </div>
        </div>
        {group.type === "internal" ? <div className="sz-sub">{internalLinks}</div> : null}
        {grid}
      </div>
    );
  }
  return (
    <div className={className} data-group={group.type} data-band={band}>
      <div className="skin-ghead mb-1.5 flex items-start gap-1" {...grab}>
        <h3 className={prior ? "shrink-0 pt-0.5 text-[13px] font-medium text-desk" : "skin-gname flex shrink-0 items-center gap-1 pt-2 text-[12px] font-medium text-quiet"}>
          {prior ? null : <HomeDot color={groupDotColor(group.type)} />}
          {group.label}
        </h3>
        <div className="skin-gacts flex min-w-0 flex-1 flex-wrap items-center justify-end gap-1">
          {group.type === "internal" ? internalLinks : null}
          <button type="button" className={linkClass} onClick={() => onAction({ type: "group", groupType: group.type })}>
            모두
          </button>
          <button
            type="button"
            className={prior ? "icon-btn p-1" : "home-plus inline-flex h-8 w-8 items-center justify-center rounded-lg text-ink transition-colors duration-150 hover:bg-ink-soft focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ink"}
            onClick={() => onAction({ type: "edit", createType: group.type })}
            aria-label={`${group.label} 추가`}
            title={`${group.label} 추가`}
          >
            <Plus className="h-3.5 w-3.5" />
          </button>
          {favLink}
        </div>
      </div>
      {grid}
    </div>
  );
}
