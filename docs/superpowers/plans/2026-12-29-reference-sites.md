# 참고 사이트 우선 검색 구현 계획

**Goal:** 등록한 참고 사이트를 홈 검색 맨 위에서 찾는다.
**Architecture:** Rust 가 https 통신과 응답 검사를 맡고, 프론트는 등록 목록과 화면만 맡는다.
**Tech Stack:** Tauri 2, React 19, WinHTTP, serde_json. 새 라이브러리 없음.
**Spec:** `docs/superpowers/specs/2026-12-29-reference-sites-design.md`

## Global Constraints

- https 443 만. IP·localhost·점 없는 호스트·`@` 거절. 리다이렉트 안 따라감.
- 응답 256KB, 5초. 검색어·본문 로그 없음. 사이트 10개, 사이트당 3건.
- 누르거나 Ctrl+Enter 일 때만 전송. 이메일·숫자 11자리 이상은 전송 안 함.
- 정책 `DisableReferenceSites`=1 이면 숨기고 명령도 거절.
- 커밋은 사용자가 요청할 때만.

## Review Focus

1. 결과의 다른 호스트·`javascript:` 주소 → 버림
2. MCP 아닌 사이트의 HTML·404 응답 → 브라우저 유형으로 등록
3. 검색어를 바꾼 뒤 늦게 온 응답 → 버림
4. 저장 파일의 깨진 항목 → 조용히 버림
5. 결과 0건 → "결과 없음" (실패와 구분)

### Task 1: 통신과 판정 (Rust)

Files: `src-tauri/src/ref_site.rs`(새), `fixed_https.rs`, `org_policy.rs`, `lib.rs`

Interfaces:
- `fixed_https::post_json(host, path, body: &[u8], cap, wait_ms) -> Result<Vec<u8>, ReadStop>`
- 명령 `probe_reference_site(address: String) -> Result<{host, tool: Option<String>}, String>`
- 명령 `search_reference_site(host, tool, query) -> Result<Vec<{title, summary, url}>, String>`
- `OrgFlags.disable_reference_sites`

- [ ] 시험 작성: `host_of` 거절 목록, `search_tools` 선택, `rows_from` 호스트 거르기·0건·HTML
- [ ] 구현 후 `cargo test ref_site fixed_https org_policy` 통과
- [ ] 실제 교행노트 시험 `cargo test ref_site_live -- --ignored`

### Task 2: 규칙과 저장 (TS)

Files: `src/types/referenceSite.ts`, `src/services/referenceSiteRules.ts`, `referenceSiteService.ts`, `types/settings.ts`, `settingsStore.ts`, `orgPolicy.ts`, `tools/check-reference-sites.ts`

Interfaces: `asReferenceSites(value)`, `templateFromResult(url, host): string | null`, `outboundUrl(site, query)`, `queryHeld(query)`, `AppSettings.referenceSites`

- [ ] `tools/check-reference-sites.ts` 작성 → `node --experimental-strip-types` 실패 확인 → 구현 → 통과
- [ ] 백업에 목록이 담기지 않는지 확인

### Task 3: 화면

Files: `src/components/ReferenceSiteSettings.tsx`, `ReferenceSiteResults.tsx`, `SettingsPage.tsx`, `HomePage.tsx`

- [ ] 설정 구역, 홈 결과 묶음, Ctrl+Enter
- [ ] `npm run build` 통과, 개발 서버에서 화면 확인

### Task 4: 기록

Files: `docs/IP_DESIGN_LOG.md`, `docs/PRD.md`, 설계서 상태

- [ ] 원칙 예외, 검색어 전송, 참조한 공개 규격 기록
