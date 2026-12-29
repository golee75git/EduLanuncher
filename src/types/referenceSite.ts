/** app: 런처 안에 표시, site: 사이트 검색 주소로 열기, google: 구글 site: 검색으로 열기 */
export type ReferenceSiteKind = "app" | "site" | "google";

export interface ReferenceSite {
  id: string;
  name: string;
  host: string;
  kind: ReferenceSiteKind;
  /** kind가 app일 때 검색 도구 이름 */
  tool?: string;
  /** kind가 site일 때 검색어 자리를 {q}로 둔 주소 */
  template?: string;
}
