/** 텍스트도구의 글 편집. 화면이나 저장소에 기대지 않는다. */

export type EditOptions =
  | { op: "insert"; where: "head" | "tail" | "at"; value: string; at?: number }
  | { op: "delete"; what: "text" | "head" | "tail"; value?: string; count?: number }
  | { op: "replace"; find: string; to: string; anyCase: boolean }
  | { op: "space"; trim: boolean; squeeze: boolean; strip: boolean; blank: boolean; join: "none" | "space" | "tight" }
  | { op: "unique"; loose: boolean }
  | { op: "sort"; down: boolean }
  | { op: "number"; style: NumberStyle; start: number }
  | { op: "join"; separator: string }
  | { op: "split"; separator: string }
  | { op: "case"; to: "upper" | "lower" | "title" };

export type NumberStyle = "dot" | "paren" | "round" | "circle" | "korean";

export interface EditResult {
  text: string;
  note: string;
}

const CIRCLED = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳";
const KOREAN = "가나다라마바사아자차카타파하";
const ORDER = new Intl.Collator("ko", { numeric: true });
/** 새 항목으로 시작하는 줄은 앞줄에 붙이지 않는다. */
const ITEM_HEAD = /^(?:[※○●□■△▷▶◇☞•·*-]|\d{1,3}[.)]|[가-하][.)]|\(\d{1,3}\)|[①-⑳])/;

function marker(style: NumberStyle, n: number): string {
  if (style === "paren") {
    return `${n})`;
  }
  if (style === "round") {
    return `(${n})`;
  }
  if (style === "circle" && CIRCLED[n - 1]) {
    return CIRCLED[n - 1];
  }
  if (style === "korean" && KOREAN[n - 1]) {
    return `${KOREAN[n - 1]}.`;
  }
  return `${n}.`;
}

/** 긴 글에서도 빠르도록 조각을 모아 두었다가 문단이 끝날 때 한 번만 잇는다. */
function joinBroken(lines: string[], glue: string): string[] {
  const out: string[] = [];
  let parts: string[] = [];
  const flush = () => {
    if (parts.length > 0) {
      out.push(parts.join(glue));
      parts = [];
    }
  };
  for (const line of lines) {
    const text = line.trim();
    if (!text) {
      flush();
      out.push(line);
      continue;
    }
    if (parts.length > 0 && ITEM_HEAD.test(text)) {
      flush();
    }
    parts.push(parts.length === 0 ? line.trimEnd() : text);
  }
  flush();
  return out;
}

export function editText(input: string, options: EditOptions): EditResult {
  const source = input.replace(/\r\n?/g, "\n");
  if (!source) {
    return { text: "", note: "" };
  }
  let lines = source.split("\n");
  const done = (text: string, note = ""): EditResult => ({ text, note });
  // 빈 줄은 손대지 않는 줄 단위 바꾸기
  const each = (change: (line: string) => string) => done(lines.map((line) => (line.trim() ? change(line) : line)).join("\n"));

  switch (options.op) {
    case "insert":
      return each((line) => {
        if (options.where === "head") {
          return options.value + line;
        }
        if (options.where === "tail") {
          return line + options.value;
        }
        const chars = Array.from(line);
        const at = Math.max(0, Math.trunc(options.at ?? 0));
        return at > chars.length ? line : chars.slice(0, at).join("") + options.value + chars.slice(at).join("");
      });
    case "delete": {
      if (options.what === "text") {
        return done(options.value ? source.split(options.value).join("") : source);
      }
      const count = Math.max(0, Math.trunc(options.count ?? 0));
      return each((line) => {
        const chars = Array.from(line);
        return (options.what === "head" ? chars.slice(count) : chars.slice(0, Math.max(0, chars.length - count))).join("");
      });
    }
    case "replace": {
      if (!options.find) {
        return done(source);
      }
      const safe = options.find.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
      let hits = 0;
      const text = source.replace(new RegExp(safe, options.anyCase ? "giu" : "gu"), () => {
        hits += 1;
        return options.to;
      });
      return done(text, `${hits}곳을 바꿨습니다.`);
    }
    case "space": {
      lines = lines.map((line) => {
        if (options.strip) {
          return line.replace(/\s+/g, "");
        }
        const squeezed = options.squeeze ? line.replace(/[^\S\n]{2,}|\t/g, " ") : line;
        return options.trim ? squeezed.trim() : squeezed;
      });
      if (options.join !== "none") {
        lines = joinBroken(lines, options.join === "space" ? " " : "");
      }
      if (options.blank) {
        lines = lines.filter((line) => line.trim());
      }
      return done(lines.join("\n"));
    }
    case "unique": {
      const seen = new Set<string>();
      let removed = 0;
      const kept = lines.filter((line) => {
        const key = options.loose ? line.replace(/\s+/g, "").toLowerCase() : line.trim();
        if (!key) {
          return true;
        }
        if (seen.has(key)) {
          removed += 1;
          return false;
        }
        seen.add(key);
        return true;
      });
      return done(kept.join("\n"), `겹친 ${removed}줄을 뺐습니다.`);
    }
    case "sort": {
      const sorted = lines.filter((line) => line.trim()).sort((a, b) => ORDER.compare(a.trim(), b.trim()));
      return done((options.down ? sorted.reverse() : sorted).join("\n"));
    }
    case "number": {
      let n = Math.max(1, Math.trunc(options.start) || 1);
      return each((line) => `${marker(options.style, n++)} ${line.trimStart()}`);
    }
    case "join": {
      const items = lines.map((line) => line.trim()).filter(Boolean);
      return done(items.join(options.separator), `${items.length}개를 합쳤습니다.`);
    }
    case "split": {
      if (!options.separator) {
        return done(source);
      }
      const items = lines.flatMap((line) => line.split(options.separator)).map((item) => item.trim()).filter(Boolean);
      return done(items.join("\n"), `${items.length}줄로 나눴습니다.`);
    }
    case "case":
      if (options.to === "upper") {
        return done(source.toUpperCase());
      }
      if (options.to === "lower") {
        return done(source.toLowerCase());
      }
      return done(source.toLowerCase().replace(/(^|[^a-z'])([a-z])/g, (_, before, letter) => before + letter.toUpperCase()));
  }
}
