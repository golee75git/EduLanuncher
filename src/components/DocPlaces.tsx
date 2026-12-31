import {
  addDocFolder,
  addKnownDocFolder,
  clearDocIndex,
  haltDocIndex,
  removeDocFolder,
} from "../services/documentSearchService";
import { errorText, type DocIndex } from "./useDocIndex";

/** '찾을 곳' 화면. 켠 곳만 색인한다. */
export function DocPlaces({ index, onDone }: { index: DocIndex; onDone: () => void }) {
  const { overview, status, running, configured } = index;

  const change = (work: () => Promise<void>, done: string, failed: string) => {
    index.setMessage("");
    void work()
      .then(async () => {
        await index.refresh();
        index.setMessage(done);
      })
      .catch((error: unknown) => {
        const message = errorText(error, failed);
        if (message !== "cancelled") {
          index.setMessage(message);
        }
      });
  };

  if (!overview) {
    return <p className="text-sm text-quiet">{index.message || "불러오는 중..."}</p>;
  }

  return (
    <div className="space-y-2">
      <p className="text-xs leading-5 text-quiet">켠 곳만 읽습니다. 처음에는 모두 꺼져 있습니다.</p>
      {overview.known.map((place) => (
        <label key={place.key} className="card-surface flex items-center gap-2 px-2.5 py-2">
          <input
            type="checkbox"
            checked={Boolean(place.id)}
            disabled={running}
            onChange={() =>
              place.id
                ? change(
                    () => removeDocFolder(place.id),
                    "껐습니다. 그곳의 색인만 지웠습니다.",
                    "끄지 못했습니다.",
                  )
                : change(() => addKnownDocFolder(place.key), "", "켜지 못했습니다.")
            }
          />
          <span className="min-w-0 flex-1 text-[13px] font-semibold text-desk">{place.label}</span>
          <span className="text-[11px] text-quiet">
            {!place.id ? "꺼짐" : place.count > 0 ? `${place.count}개` : "색인 전"}
          </span>
        </label>
      ))}

      <h2 className="desk-label pt-2">내가 고른 폴더</h2>
      {overview.folders.length === 0 ? <p className="text-xs text-quiet">고른 폴더가 없습니다.</p> : null}
      {overview.folders.map((folder) => (
        <div key={folder.id} className="card-surface flex items-center gap-2 px-2.5 py-2">
          <span className="min-w-0 flex-1 truncate text-[13px] text-desk" title={folder.path}>
            {folder.path}
          </span>
          <span className="shrink-0 text-[11px] text-quiet">
            {folder.count > 0 ? `${folder.count}개` : "색인 전"}
          </span>
          <button
            type="button"
            className="shrink-0 text-[11px] text-quiet hover:text-ink"
            disabled={running}
            onClick={() =>
              change(
                () => removeDocFolder(folder.id),
                "폴더를 뺐습니다. 그 폴더의 색인만 지웠습니다.",
                "폴더를 빼지 못했습니다.",
              )
            }
          >
            빼기
          </button>
        </div>
      ))}

      <div className="flex flex-wrap gap-2">
        <button
          type="button"
          className="btn-secondary w-auto px-3"
          disabled={running}
          onClick={() => change(addDocFolder, "폴더를 넣었습니다.", "폴더를 넣지 못했습니다.")}
        >
          폴더 추가
        </button>
        <button
          type="button"
          className="btn-primary w-auto px-3"
          disabled={running || !configured || overview.locked}
          onClick={onDone}
        >
          색인하고 찾기
        </button>
        {running ? (
          <button type="button" className="btn-secondary w-auto px-3" onClick={() => void haltDocIndex()}>
            중지
          </button>
        ) : (
          <button
            type="button"
            className="btn-secondary w-auto px-3"
            disabled={overview.locked}
            onClick={() => change(clearDocIndex, "색인을 지웠습니다. 원래 문서는 그대로입니다.", "색인을 지우지 못했습니다.")}
          >
            색인 지우기
          </button>
        )}
      </div>
      {overview.locked ? <p className="text-xs text-quiet">관리자가 설정함</p> : null}
      {running && status ? (
        <p className="text-xs leading-5 text-quiet">
          {status.message} 넣음 {status.indexed} · 건너뜀 {status.skipped} · 실패 {status.failed}
        </p>
      ) : null}
      {index.message ? <p className="text-xs leading-5 text-desk">{index.message}</p> : null}
      <p className="pt-2 text-xs leading-5 text-quiet">
        색인에는 문서 문장을 저장하지 않습니다. 주민등록번호, 휴대전화, 계좌, 이메일은 색인에서 뺍니다. 문서 내용은 이
        PC 밖으로 보내지 않고, 원본은 바꾸지 않습니다.
        <br />
        읽는 파일: HWPX, XLSX, DOCX, PDF, TXT, MD, CSV (HWP 제외) · 파일당 50MB까지
      </p>
    </div>
  );
}
