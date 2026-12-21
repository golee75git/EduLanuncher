/** 끌 때 커서 곁에 뜨는 작은 안내 창. 바탕은 비워 두고 글자 상자만 그린다. */
export function DragTipPage() {
  return (
    <>
      {/* 첫 그림부터 투명이어야 창 둘레에 네모가 비치지 않는다. */}
      <style>{"html,body,#root{background:transparent!important;overflow:hidden}"}</style>
      <div className="flex h-screen w-screen items-center justify-center">
        <div className="whitespace-nowrap rounded-full bg-ink px-3.5 py-1.5 text-xs font-bold text-paper">
          여기로 이동
        </div>
      </div>
    </>
  );
}
