import { useState, type ReactNode } from "react";
import { editText, type EditOptions, type NumberStyle } from "../services/textEditService";
import { fixLines, MAX_FIX_LINES, type FixMode } from "../services/textFixService";

type Tab = "insert" | "replace" | "space" | "unique" | "sort" | "number" | "join" | "case" | "fix" | "symbol";

const TABS: { id: Tab; label: string }[] = [
  { id: "insert", label: "삽입·삭제" },
  { id: "replace", label: "찾아바꾸기" },
  { id: "space", label: "공백·줄바꿈" },
  { id: "unique", label: "중복 제거" },
  { id: "sort", label: "정렬" },
  { id: "number", label: "순번 추가" },
  { id: "join", label: "합치기·분리" },
  { id: "case", label: "대소문자" },
  { id: "fix", label: "번호·금액·가리기" },
  { id: "symbol", label: "특수문자(단위)" },
];

const FIX_MODES: { id: FixMode; label: string; hint: string }[] = [
  { id: "phone", label: "전화번호", hint: "01012345678 → 010-1234-5678" },
  { id: "biz", label: "사업자번호", hint: "1234567890 → 123-45-67890" },
  { id: "custom", label: "자리 지정", hint: "# 자리에 글자를 차례로 넣습니다." },
  { id: "date", label: "날짜", hint: "20261223 → 2026. 12. 23." },
  { id: "comma", label: "천 단위 쉼표", hint: "1234567 → 1,234,567" },
  { id: "pad", label: "앞 0 채우기", hint: "7 → 007" },
  { id: "strip", label: "기호 빼기", hint: "010-1234-5678 → 01012345678" },
  { id: "money", label: "금액 한글", hint: "113560 → 금113,560원(금일십일만삼천오백육십원)" },
  { id: "mask", label: "가리기", hint: "홍길동 → 홍○동, 010-1234-5678 → 010-****-5678" },
];

const SYMBOLS: { title: string; list: string }[] = [
  { title: "단위", list: "㎜ ㎝ ㎞ ㎡ ㎢ ㎥ ㎖ ℓ ㎘ ㏄ ㎎ ㎏ ℃ ％ ㏊ ₩" },
  { title: "공문 머리 기호", list: "※ ○ ● □ ■ △ ▷ ▶ ◇ ☞ ✓ ㈜" },
  { title: "괄호·점", list: "「 」 『 』 【 】 〈 〉 《 》 · ∼ …" },
  { title: "화살표·셈", list: "→ ← ↑ ↓ × ÷ ± ≤ ≥ ≠" },
  { title: "원 번호", list: "① ② ③ ④ ⑤ ⑥ ⑦ ⑧ ⑨ ⑩" },
];

function Choices<T extends string>({ value, items, onPick }: { value: T; items: [T, string][]; onPick: (next: T) => void }) {
  return (
    <div className="flex flex-wrap gap-1.5">
      {items.map(([id, label]) => (
        <button
          key={id}
          type="button"
          className={`${id === value ? "btn-primary" : "btn-secondary"} h-8 w-auto px-3 text-xs`}
          aria-pressed={id === value}
          onClick={() => onPick(id)}
        >
          {label}
        </button>
      ))}
    </div>
  );
}

function Field({ label, value, onChange, type = "text" }: { label: string; value: string; onChange: (next: string) => void; type?: string }) {
  return (
    <label className="block min-w-0 flex-1 text-xs text-desk">
      {label}
      <input type={type} min={type === "number" ? 0 : undefined} className="field-input" value={value} onChange={(event) => onChange(event.target.value)} />
    </label>
  );
}

function Check({ label, checked, onChange }: { label: string; checked: boolean; onChange: (next: boolean) => void }) {
  return (
    <label className="flex items-center gap-1.5 text-xs text-desk">
      <input type="checkbox" checked={checked} onChange={(event) => onChange(event.target.checked)} />
      {label}
    </label>
  );
}

/** 별도 창의 텍스트도구. 넣은 글은 이 창의 상태에만 두고 저장하지 않는다. */
export function TextToolWindowPage() {
  const [tab, setTab] = useState<Tab>("insert");
  const [input, setInput] = useState("");
  const [message, setMessage] = useState("");

  const [act, setAct] = useState<"head" | "tail" | "at" | "delText" | "delHead" | "delTail">("head");
  const [word, setWord] = useState("");
  const [count, setCount] = useState("1");
  const [find, setFind] = useState("");
  const [to, setTo] = useState("");
  const [anyCase, setAnyCase] = useState(false);
  const [trim, setTrim] = useState(true);
  const [squeeze, setSqueeze] = useState(true);
  const [strip, setStrip] = useState(false);
  const [blank, setBlank] = useState(false);
  const [joinLines, setJoinLines] = useState<"none" | "space" | "tight">("none");
  const [loose, setLoose] = useState(false);
  const [order, setOrder] = useState<"up" | "down">("up");
  const [style, setStyle] = useState<NumberStyle>("dot");
  const [start, setStart] = useState("1");
  const [glue, setGlue] = useState<"join" | "split">("join");
  const [separator, setSeparator] = useState(", ");
  const [letter, setLetter] = useState<"upper" | "lower" | "title">("upper");
  const [fix, setFix] = useState<FixMode>("phone");
  const [pattern, setPattern] = useState("###-##-####");
  const [width, setWidth] = useState("3");

  const editOptions = (): EditOptions | null => {
    switch (tab) {
      case "insert":
        if (act === "head" || act === "tail" || act === "at") {
          return { op: "insert", where: act, value: word, at: Number(count) };
        }
        return { op: "delete", what: act === "delText" ? "text" : act === "delHead" ? "head" : "tail", value: word, count: Number(count) };
      case "replace":
        return { op: "replace", find, to, anyCase };
      case "space":
        return { op: "space", trim, squeeze, strip, blank, join: joinLines };
      case "unique":
        return { op: "unique", loose };
      case "sort":
        return { op: "sort", down: order === "down" };
      case "number":
        return { op: "number", style, start: Number(start) };
      case "join":
        return { op: glue, separator };
      case "case":
        return { op: "case", to: letter };
      default:
        return null;
    }
  };

  let output = "";
  let note = "";
  let unmasked = false;
  const options = editOptions();
  if (options) {
    ({ text: output, note } = editText(input, options));
  } else if (tab === "fix") {
    const result = fixLines(input, { mode: fix, pattern, width: Number(width) });
    output = result.text;
    if (result.done + result.failed.length > 0) {
      note = `${result.done}줄을 바꿨습니다.`;
      if (result.failed.length > 0) {
        note += ` 바꾸지 못한 ${result.failed.length}줄은 그대로입니다: ${result.failed.slice(0, 10).join(", ")}번째${result.failed.length > 10 ? " 등" : ""}`;
      }
    }
    unmasked = fix === "mask" && result.failed.length > 0;
  }
  const tooLong = tab === "fix" && input.split("\n").length > MAX_FIX_LINES;

  const copy = async (text: string, done: string) => {
    try {
      await navigator.clipboard.writeText(text);
      setMessage(done);
    } catch {
      setMessage("복사하지 못했습니다. 글을 선택해 직접 복사해 주세요.");
    }
  };

  let controls: ReactNode = null;
  if (tab === "insert") {
    const needsWord = act === "head" || act === "tail" || act === "at" || act === "delText";
    const needsCount = act === "at" || act === "delHead" || act === "delTail";
    controls = (
      <>
        <Choices
          value={act}
          onPick={setAct}
          items={[["head", "앞에 넣기"], ["tail", "뒤에 넣기"], ["at", "중간에 넣기"], ["delText", "글자 지우기"], ["delHead", "앞에서 지우기"], ["delTail", "뒤에서 지우기"]]}
        />
        <div className="flex gap-2">
          {needsWord ? <Field label={act === "delText" ? "지울 글자" : "넣을 글자"} value={word} onChange={setWord} /> : null}
          {needsCount ? <Field label={act === "at" ? "몇 번째 글자 뒤" : "지울 글자 수"} value={count} onChange={setCount} type="number" /> : null}
        </div>
      </>
    );
  } else if (tab === "replace") {
    controls = (
      <>
        <div className="flex gap-2">
          <Field label="찾을 글자" value={find} onChange={setFind} />
          <Field label="바꿀 글자" value={to} onChange={setTo} />
        </div>
        <Check label="영문 대소문자 구분하지 않기" checked={anyCase} onChange={setAnyCase} />
      </>
    );
  } else if (tab === "space") {
    controls = (
      <>
        <div className="flex flex-wrap gap-x-4 gap-y-1">
          <Check label="줄 앞뒤 공백 지우기" checked={trim} onChange={setTrim} />
          <Check label="겹친 공백 하나로" checked={squeeze} onChange={setSqueeze} />
          <Check label="공백 모두 지우기" checked={strip} onChange={setStrip} />
          <Check label="빈 줄 지우기" checked={blank} onChange={setBlank} />
        </div>
        <Choices value={joinLines} onPick={setJoinLines} items={[["none", "줄바꿈 그대로"], ["space", "끊긴 줄 잇기(띄어서)"], ["tight", "끊긴 줄 잇기(붙여서)"]]} />
      </>
    );
  } else if (tab === "unique") {
    controls = <Check label="띄어쓰기와 대소문자가 달라도 같은 줄로 보기" checked={loose} onChange={setLoose} />;
  } else if (tab === "sort") {
    controls = <Choices value={order} onPick={setOrder} items={[["up", "가나다·작은 수부터"], ["down", "거꾸로"]]} />;
  } else if (tab === "number") {
    controls = (
      <>
        <Choices value={style} onPick={setStyle} items={[["dot", "1."], ["paren", "1)"], ["round", "(1)"], ["circle", "①"], ["korean", "가."]]} />
        <div className="flex w-32">
          <Field label="시작 번호" value={start} onChange={setStart} type="number" />
        </div>
      </>
    );
  } else if (tab === "join") {
    controls = (
      <>
        <Choices value={glue} onPick={setGlue} items={[["join", "여러 줄 → 한 줄"], ["split", "한 줄 → 여러 줄"]]} />
        <div className="flex items-end gap-2">
          <Field label="구분 기호" value={separator} onChange={setSeparator} />
          <Choices value={separator} onPick={setSeparator} items={[[", ", "쉼표"], [" ", "공백"], ["\t", "탭"], ["·", "가운뎃점"]]} />
        </div>
      </>
    );
  } else if (tab === "case") {
    controls = <Choices value={letter} onPick={setLetter} items={[["upper", "모두 대문자"], ["lower", "모두 소문자"], ["title", "단어 첫 글자만 대문자"]]} />;
  } else if (tab === "fix") {
    controls = (
      <>
        <Choices value={fix} onPick={setFix} items={FIX_MODES.map((item) => [item.id, item.label])} />
        <p className="text-xs leading-5 text-quiet">{FIX_MODES.find((item) => item.id === fix)?.hint} · 한 줄에 값 하나씩 넣으세요.</p>
        {fix === "custom" ? <Field label="모양" value={pattern} onChange={setPattern} /> : null}
        {fix === "pad" ? <Field label="자리 수" value={width} onChange={setWidth} type="number" /> : null}
      </>
    );
  }

  return (
    <div className="flex h-full min-h-0 flex-col bg-paper">
      <nav className="flex flex-wrap gap-1.5 border-b border-line p-3" aria-label="텍스트도구 기능">
        {TABS.map((item) => (
          <button
            key={item.id}
            type="button"
            className={`${item.id === tab ? "btn-primary" : "btn-secondary"} h-8 w-auto px-3 text-xs`}
            aria-pressed={item.id === tab}
            onClick={() => {
              setTab(item.id);
              setMessage("");
            }}
          >
            {item.label}
          </button>
        ))}
      </nav>
      <div className="flex min-h-0 flex-1 flex-col gap-3 overflow-y-auto p-3" onChange={() => setMessage("")}>
        <p className="text-xs leading-5 text-quiet">
          넣은 글은 런처가 저장하지 않고 창을 닫으면 없어집니다. 복사한 내용은 Windows 클립보드 기록(Win+V)에 남을 수 있습니다.
        </p>
        {message ? (
          <p className="text-xs text-desk" role="status">
            {message}
          </p>
        ) : null}
        {tab === "symbol" ? (
          <>
            <p className="text-xs text-quiet">누르면 복사됩니다. 한글·엑셀에서 Ctrl+V로 붙여 넣으세요.</p>
            {SYMBOLS.map((group) => (
              <div key={group.title}>
                <p className="mb-1 text-sm text-desk">{group.title}</p>
                <div className="grid grid-cols-8 gap-1.5">
                  {group.list.split(" ").map((symbol) => (
                    <button key={symbol} type="button" className="btn-secondary text-base" onClick={() => void copy(symbol, `${symbol} 를 복사했습니다.`)}>
                      {symbol}
                    </button>
                  ))}
                </div>
              </div>
            ))}
          </>
        ) : (
          <>
            {controls}
            <label className="flex min-h-32 flex-1 flex-col text-sm text-desk">
              원문
              <textarea
                className="field-input min-h-24 flex-1 resize-none py-2 font-mono"
                value={input}
                placeholder="여기에 붙여 넣으세요. 넣은 글은 저장하지 않습니다."
                spellCheck={false}
                onChange={(event) => setInput(event.target.value)}
              />
            </label>
            <label className="flex min-h-32 flex-1 flex-col text-sm text-desk">
              결과
              <textarea className="field-input min-h-24 flex-1 resize-none py-2 font-mono" value={output} readOnly spellCheck={false} />
            </label>
            {note ? <p className="text-xs leading-5 text-desk">{note}</p> : null}
            {tooLong ? <p className="text-xs font-semibold text-red-600">{MAX_FIX_LINES.toLocaleString()}줄까지만 바꿉니다. 나머지는 결과에 없습니다.</p> : null}
            {unmasked ? (
              <p className="text-xs font-semibold leading-5 text-red-600" role="alert">
                가리지 못한 줄은 원문 그대로입니다. 결과를 보내기 전에 꼭 확인하세요.
              </p>
            ) : null}
            <div className="grid grid-cols-3 gap-2">
              <button type="button" className="btn-primary" disabled={!output} onClick={() => void copy(output, "결과를 복사했습니다.")}>
                결과 복사
              </button>
              <button
                type="button"
                className="btn-secondary"
                disabled={!output || output === input}
                onClick={() => {
                  setInput(output);
                  setMessage("결과를 원문으로 옮겼습니다. 다른 기능을 이어서 쓸 수 있습니다.");
                }}
              >
                결과를 원문으로
              </button>
              <button
                type="button"
                className="btn-secondary"
                disabled={!input}
                onClick={() => {
                  setInput("");
                  setMessage("");
                }}
              >
                지우기
              </button>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
