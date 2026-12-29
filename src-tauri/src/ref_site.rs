//! 참고 사이트 검색. 사용자가 등록한 https 호스트만 읽고, 검색어와 본문은 남기지 않는다.

use crate::fixed_https::{post_json, read_https_bytes};
use serde::Serialize;
use serde_json::{json, Value};

const BODY_CAP: usize = 256 * 1024;
const PAGE_CAP: usize = 1024 * 1024;
const WAIT_MS: i32 = 5_000;
const ROW_LIMIT: usize = 3;
const TOOL_TRIES: usize = 3;
const PROBE_WORD: &str = "학교";

const BLOCKED: &str = "조직 정책으로 참고 사이트 검색을 쓸 수 없습니다.";
const BAD_ADDRESS: &str = "등록할 수 없는 주소입니다. https 로 시작하는 사이트 주소를 넣어 주세요.";
const FAIL: &str = "불러오지 못했습니다.";

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct SiteRow {
    pub title: String,
    pub summary: String,
    pub url: String,
}

#[derive(Debug, Serialize)]
pub struct SiteProbe {
    pub host: String,
    /// 런처 안에 보여줄 수 있을 때만 검색 도구 이름이 있다.
    pub tool: Option<String>,
    /// 도구를 찾은 창구 경로.
    pub path: Option<String>,
    /// 도구가 없을 때, 첫 화면의 검색란으로 만든 주소.
    pub template: Option<String>,
}

/// 주소에서 호스트만 꺼낸다. IP·localhost·점 없는 이름·계정정보·443 아닌 포트는 거절한다.
pub fn host_of(address: &str) -> Option<String> {
    let rest = address.trim().strip_prefix("https://")?;
    let hostport = rest.split(['/', '?', '#']).next()?;
    let host = hostport.strip_suffix(":443").unwrap_or(hostport).to_ascii_lowercase();
    let last = host.rsplit('.').next()?;
    let ok = host.len() <= 253
        && host.contains('.')
        && host.split('.').all(|label| {
            !label.is_empty() && label.chars().all(|c| c.is_alphanumeric() || c == '-')
        })
        // 마지막 마디가 숫자(10진·16진)면 IP 표기다.
        && !last.starts_with(|c: char| c.is_ascii_digit())
        && last != "localhost"
        && last != "local";
    ok.then_some(host)
}

/// 응답이 JSON 이거나 SSE 의 `data:` 줄일 수 있다.
fn rpc_result(body: &str) -> Option<Value> {
    let parsed = serde_json::from_str::<Value>(body).ok().or_else(|| {
        body.lines()
            .filter_map(|line| line.strip_prefix("data:"))
            .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
            .find(|value| value.get("result").is_some())
    })?;
    parsed.get("result").cloned()
}

/// 이름이 `search` 로 시작하고 필수 입력이 `query` 하나인 도구.
fn search_tools(body: &str) -> Vec<String> {
    let Some(result) = rpc_result(body) else {
        return Vec::new();
    };
    let Some(tools) = result.get("tools").and_then(Value::as_array) else {
        return Vec::new();
    };
    tools
        .iter()
        .filter(|tool| {
            tool.pointer("/inputSchema/required")
                .and_then(Value::as_array)
                .is_some_and(|required| required.len() == 1 && required[0] == "query")
        })
        .filter_map(|tool| tool.get("name").and_then(Value::as_str))
        .filter(|name| tool_name_ok(name))
        .take(TOOL_TRIES)
        .map(str::to_string)
        .collect()
}

fn tool_name_ok(name: &str) -> bool {
    name.starts_with("search")
        && name.len() <= 80
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn clip(value: Option<&Value>, max: usize) -> String {
    value
        .and_then(Value::as_str)
        .unwrap_or("")
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(max)
        .collect::<String>()
        .trim()
        .to_string()
}

/// 일부 사이트는 요약에 `{"number":"①","text":"…` 같은 원자료 표기를 섞어 보낸다.
fn plain_summary(value: Option<&Value>) -> String {
    let mut text = clip(value, 600);
    while let Some(start) = text.find("{\"number\":\"") {
        let mark = "\"text\":\"";
        let Some(end) = text[start..].find(mark) else {
            text.truncate(start);
            break;
        };
        text.replace_range(start..start + end + mark.len(), "");
    }
    text.replace("\\\"", "\"").chars().take(160).collect()
}

/// 목록 자체이거나 `results`·`items` 아래의 목록.
fn list_in(value: &Value) -> Option<&Vec<Value>> {
    value
        .as_array()
        .or_else(|| value.get("results").and_then(Value::as_array))
        .or_else(|| value.get("items").and_then(Value::as_array))
}

/// 읽을 수 있는 모양이 아니면 `None`, 모양은 맞고 결과가 없으면 빈 목록.
fn rows_from(body: &str, host: &str) -> Option<Vec<SiteRow>> {
    let result = rpc_result(body)?;
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let inner: Value = match result.get("structuredContent") {
        Some(value) if list_in(value).is_some() => value.clone(),
        _ => serde_json::from_str(result.pointer("/content/0/text")?.as_str()?).ok()?,
    };
    let found = list_in(&inner)?;
    let rows: Vec<SiteRow> = found
        .iter()
        .filter_map(|item| {
            let title = clip(item.get("title").or_else(|| item.get("name")), 120);
            let url = item.get("url").or_else(|| item.get("link"))?.as_str()?;
            let fine = !title.is_empty()
                && url.len() <= 2048
                && !url.chars().any(|c| c.is_control() || c == ' ' || c == '\\')
                && host_of(url).as_deref() == Some(host);
            fine.then(|| SiteRow {
                title,
                summary: plain_summary(item.get("summary").or_else(|| item.get("snippet")).or_else(|| item.get("description"))),
                url: url.to_string(),
            })
        })
        .take(ROW_LIMIT)
        .collect();
    // 결과가 있는데 하나도 못 읽으면 다른 모양이다.
    (found.is_empty() || !rows.is_empty()).then_some(rows)
}

/// MCP 창구 경로. 입력한 주소의 경로에 `mcp` 가 있으면 그것을 먼저 본다.
fn mcp_path_ok(path: &str) -> bool {
    path.starts_with('/')
        && path.len() <= 200
        && path.to_ascii_lowercase().contains("mcp")
        && !path.contains("..")
        && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"/-_.".contains(&b))
}

/// 주소의 경로 부분. 질의는 뺀다.
fn path_of(address: &str) -> String {
    let rest = address.trim().strip_prefix("https://").unwrap_or("");
    let path = rest.find('/').map_or("/", |i| &rest[i..]);
    path.split(['?', '#']).next().unwrap_or("/").to_string()
}

fn mcp_paths(address: &str) -> Vec<String> {
    let typed = path_of(address);
    let typed = typed.trim_end_matches('/');
    let mut paths = Vec::new();
    if typed != "/mcp" && mcp_path_ok(typed) {
        paths.push(typed.to_string());
    }
    paths.push("/mcp".to_string());
    paths
}

fn ask(host: &str, path: &str, session: &str, method: &str, params: Value) -> Option<(String, String)> {
    let mut message = json!({ "jsonrpc": "2.0", "method": method, "params": params });
    if !method.starts_with("notifications/") {
        message["id"] = json!(1);
    }
    let body = message.to_string();
    let (bytes, session) = post_json(host, path, body.as_bytes(), session, BODY_CAP, WAIT_MS).ok()?;
    Some((String::from_utf8(bytes).ok()?, session))
}

/// 접속을 열고 세션 번호를 돌려준다. 세션이 없는 서버는 빈 글이다.
fn open_session(host: &str, path: &str) -> Option<String> {
    let (body, session) = ask(
        host,
        path,
        "",
        "initialize",
        json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "AILauncher", "version": env!("CARGO_PKG_VERSION") }
        }),
    )?;
    rpc_result(&body)?;
    if !session.is_empty() {
        let _ = ask(host, path, &session, "notifications/initialized", json!({}));
    }
    Some(session)
}

fn call(host: &str, path: &str, session: &str, tool: &str, query: &str) -> Option<Vec<SiteRow>> {
    let (body, _) = ask(
        host,
        path,
        session,
        "tools/call",
        json!({ "name": tool, "arguments": { "query": query } }),
    )?;
    rows_from(&body, host)
}

fn find_tool(host: &str, path: &str) -> Option<String> {
    let session = open_session(host, path)?;
    let (list, _) = ask(host, path, &session, "tools/list", json!({}))?;
    search_tools(&list)
        .into_iter()
        .find(|tool| call(host, path, &session, tool, PROBE_WORD).is_some_and(|rows| !rows.is_empty()))
}

const SEARCH_NAMES: [&str; 8] = ["q", "query", "search", "keyword", "s", "stx", "searchword", "searchkeyword"];

/// 태그 안의 속성 값. 이름은 대소문자를 가리지 않는다.
fn attr(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag.trim_start_matches(|c: char| !c.is_ascii_whitespace());
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == '/');
        if rest.is_empty() {
            return None;
        }
        let end = rest
            .find(|c: char| c.is_ascii_whitespace() || c == '=' || c == '/')
            .unwrap_or(rest.len())
            .max(1);
        let end = (end..=rest.len()).find(|i| rest.is_char_boundary(*i))?;
        let (key, after) = rest.split_at(end);
        let after = after.trim_start();
        let (value, next) = match after.strip_prefix('=') {
            Some(after) => {
                let after = after.trim_start();
                match after.chars().next() {
                    Some(quote @ ('"' | '\'')) => after[1..].split_once(quote).unwrap_or((&after[1..], "")),
                    _ => after.split_at(after.find(|c: char| c.is_ascii_whitespace()).unwrap_or(after.len())),
                }
            }
            None => ("", after),
        };
        if key.eq_ignore_ascii_case(name) {
            return Some(value.replace("&amp;", "&"));
        }
        rest = next;
    }
}

/// 주석과 스크립트 속의 태그는 화면의 태그가 아니다.
fn without_blocks(html: &str, open: &str, close: &str) -> String {
    // ASCII 만 소문자로 바꾸면 글자 위치가 원문과 같다.
    let lower = html.to_ascii_lowercase();
    let mut out = String::new();
    let mut at = 0;
    while let Some(start) = lower[at..].find(open).map(|i| i + at) {
        out.push_str(&html[at..start]);
        match lower[start..].find(close) {
            Some(end) => at = start + end + close.len(),
            None => return out,
        }
    }
    out.push_str(&html[at..]);
    out
}

fn percent(text: &str) -> String {
    text.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// form 의 action 을 같은 사이트의 경로로 바꾼다. 다른 곳이면 `None`.
fn action_path(action: &str, host: &str) -> Option<String> {
    // GET form 은 action 의 질의 부분을 버린다.
    let action = action.split(['?', '#']).next().unwrap_or("").trim();
    if action.chars().any(|c| c.is_control() || c == ' ' || c == '\\' || c == '{' || c == '}') {
        return None;
    }
    if action.starts_with("https://") || action.starts_with("//") {
        let full = if action.starts_with("//") { format!("https:{action}") } else { action.to_string() };
        if host_of(&full).as_deref() != Some(host) {
            return None;
        }
        let rest = &full["https://".len()..];
        return Some(rest.find('/').map_or("/", |i| &rest[i..]).to_string());
    }
    if action.contains(':') {
        return None;
    }
    let trimmed = action.trim_start_matches("./");
    Some(if trimmed.starts_with('/') { trimmed.to_string() } else { format!("/{trimmed}") })
}

/// 첫 화면의 GET 검색 form 으로 검색어 자리(`{q}`)가 있는 주소를 만든다.
fn search_template(html: &str, host: &str) -> Option<String> {
    let html = without_blocks(&without_blocks(html, "<!--", "-->"), "<script", "</script>");
    let lower = html.to_ascii_lowercase();
    // 검색어를 UTF-8 로 보내므로 EUC-KR 사이트는 제외한다.
    if lower.contains("euc-kr") {
        return None;
    }
    let mut at = 0;
    while let Some(start) = lower[at..].find("<form").map(|i| i + at) {
        let end = lower[start..].find("</form").map_or(html.len(), |i| start + i);
        at = start + "<form".len();
        let block = &html[start..end];
        let Some((form, inner)) = block.split_once('>') else {
            continue;
        };
        if attr(form, "method").is_some_and(|method| !method.eq_ignore_ascii_case("get")) {
            continue;
        }
        let mut hidden = String::new();
        let mut word = None;
        let mut secret = false;
        for tag in inner.split('<').filter_map(|piece| piece.split('>').next()) {
            if !tag.get(..5).is_some_and(|head| head.eq_ignore_ascii_case("input")) {
                continue;
            }
            let kind = attr(tag, "type").unwrap_or_default().to_ascii_lowercase();
            let name = attr(tag, "name").unwrap_or_default();
            secret |= kind == "password";
            if name.is_empty() {
                continue;
            }
            if kind == "hidden" {
                let value = attr(tag, "value").unwrap_or_default();
                hidden.push_str(&format!("{}={}&", percent(&name), percent(&value)));
            } else if word.is_none()
                && (kind == "search"
                    || (matches!(kind.as_str(), "" | "text")
                        && SEARCH_NAMES.contains(&name.to_ascii_lowercase().as_str())))
            {
                word = Some(percent(&name));
            }
        }
        let (Some(word), false) = (word, secret) else {
            continue;
        };
        let Some(path) = action_path(&attr(form, "action").unwrap_or_default(), host) else {
            continue;
        };
        let template = format!("https://{host}{path}?{hidden}{word}={{q}}");
        if template.len() <= 1024 {
            return Some(template);
        }
    }
    None
}

/// 입력한 페이지를 먼저 보고, 없으면 첫 화면을 본다.
fn page_template(host: &str, address: &str) -> Option<String> {
    let typed = path_of(address);
    let mut pages = vec!["/".to_string()];
    if typed != "/" && !typed.contains("..") && typed.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') {
        pages.insert(0, typed);
    }
    pages.iter().find_map(|path| {
        let bytes = read_https_bytes(&format!("https://{host}{path}"), PAGE_CAP, WAIT_MS).ok()?;
        search_template(&String::from_utf8_lossy(&bytes), host)
    })
}

pub fn probe(address: &str) -> Result<SiteProbe, String> {
    if crate::org_policy::reference_sites_blocked() {
        return Err(BLOCKED.to_string());
    }
    let host = host_of(address).ok_or_else(|| BAD_ADDRESS.to_string())?;
    let found = mcp_paths(address)
        .into_iter()
        .find_map(|path| find_tool(&host, &path).map(|tool| (tool, path)));
    let (tool, path) = match found {
        Some((tool, path)) => (Some(tool), Some(path)),
        None => (None, None),
    };
    let template = if tool.is_some() {
        None
    } else {
        page_template(&host, address)
    };
    Ok(SiteProbe { host, tool, path, template })
}

pub fn search(host: &str, path: &str, tool: &str, query: &str) -> Result<Vec<SiteRow>, String> {
    if crate::org_policy::reference_sites_blocked() {
        return Err(BLOCKED.to_string());
    }
    let query = query.trim();
    let length = query.chars().count();
    if host_of(&format!("https://{host}")).as_deref() != Some(host)
        || !mcp_path_ok(path)
        || !tool_name_ok(tool)
        || !(2..=80).contains(&length)
    {
        return Err(FAIL.to_string());
    }
    // 세션 없이 먼저 묻고, 거절되면 접속을 열어 다시 묻는다.
    call(host, path, "", tool, query)
        .or_else(|| call(host, path, &open_session(host, path)?, tool, query))
        .ok_or_else(|| FAIL.to_string())
}

/// 결과 창에서 열 수 있는 주소인지 본다.
pub fn window_url_ok(url: &str) -> bool {
    url.len() <= 2048 && !url.chars().any(|c| c.is_control() || c == ' ' || c == '\\') && host_of(url).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_public_https_hosts() {
        assert_eq!(host_of("https://ghnote.net/a?q=1").as_deref(), Some("ghnote.net"));
        assert_eq!(host_of("https://WWW.Law.go.kr:443").as_deref(), Some("www.law.go.kr"));
        for bad in [
            "http://ghnote.net",
            "https://localhost/",
            "https://intranet/",
            "https://127.0.0.1/",
            "https://0x7f.0.0.0x1/",
            "https://[::1]/",
            "https://user@ghnote.net/",
            "https://ghnote.net:8443/",
            "https://a..net/",
            "https://printer.local/",
            "javascript:alert(1)",
        ] {
            assert_eq!(host_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn picks_search_tools_that_only_need_a_query() {
        let body = json!({"result": {"tools": [
            {"name": "list_all", "inputSchema": {"required": ["query"]}},
            {"name": "search_two", "inputSchema": {"required": ["query", "type"]}},
            {"name": "search_notes", "inputSchema": {"required": ["query"]}},
        ]}})
        .to_string();
        assert_eq!(search_tools(&body), vec!["search_notes"]);
        assert!(search_tools("<html></html>").is_empty());
    }

    fn reply(results: Value) -> String {
        let text = json!({ "results": results }).to_string();
        json!({"result": {"content": [{"type": "text", "text": text}]}}).to_string()
    }

    #[test]
    fn drops_rows_that_leave_the_site() {
        let body = reply(json!([
            {"title": "밖", "url": "https://other.example.com/a"},
            {"title": "스크립트", "url": "javascript:alert(1)"},
            {"title": "여비", "summary": "요약\n둘", "url": "https://ghnote.net/note#a"},
        ]));
        let rows = rows_from(&body, "ghnote.net").expect("rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].summary, "요약 둘");
    }

    #[test]
    fn tidies_raw_law_text_in_summaries() {
        let raw = Value::from("제8조 {\"number\":\"①\",\"text\":\"① 여비는 \\\"카드\\\"로");
        assert_eq!(plain_summary(Some(&raw)), "제8조 ① 여비는 \"카드\"로");
    }

    #[test]
    fn empty_result_differs_from_unreadable_reply() {
        assert_eq!(rows_from(&reply(json!([])), "ghnote.net"), Some(Vec::new()));
        assert_eq!(rows_from("<html>404</html>", "ghnote.net"), None);
        assert_eq!(rows_from(&reply(json!([{"name": "x"}])), "ghnote.net"), None);
        let sse = format!("event: message\ndata: {}\n\n", reply(json!([])));
        assert_eq!(rows_from(&sse, "ghnote.net"), Some(Vec::new()));
    }

    #[test]
    fn reads_a_get_search_form() {
        let page = r#"<!-- <form action="/old"><input type="search" name="x"></form> -->
            <form method="post" action="/login"><input type="text" name="q"><input type="password" name="p"></form>
            <form role="search" action="/programs" method="get"><input id="a" type="search" name="q"/></form>"#;
        assert_eq!(
            search_template(page, "gaihub.net").as_deref(),
            Some("https://gaihub.net/programs?q={q}")
        );
        let board = r#"<FORM ACTION="bbs/search.php?old=1"><input type=hidden name=sfl value="wr_subject||wr_content">
            <input type=hidden name="sop" value="and"><input type="text" name="stx"><input type="submit"></FORM>"#;
        assert_eq!(
            search_template(board, "a.kr").as_deref(),
            Some("https://a.kr/bbs/search.php?sfl=wr_subject%7C%7Cwr_content&sop=and&stx={q}")
        );
    }

    #[test]
    fn ignores_forms_that_are_not_a_same_site_search() {
        for page in [
            r#"<form action="https://evil.example.com/s"><input type="search" name="q"></form>"#,
            r#"<form action="//evil.example.com/s"><input type="search" name="q"></form>"#,
            r#"<form action="javascript:go()"><input type="search" name="q"></form>"#,
            r#"<form method="post" action="/s"><input type="search" name="q"></form>"#,
            r#"<form action="/s"><input type="text" name="email"></form>"#,
            r#"<form action="/s"><input type="search"></form>"#,
            r#"<meta charset="euc-kr"><form action="/s"><input type="search" name="q"></form>"#,
            r#"<script>var a = '<form action="/s"><input type="search" name="q"></form>';</script>"#,
            "<html>검색란 없음</html>",
        ] {
            assert_eq!(search_template(page, "a.kr"), None, "{page}");
        }
    }

    #[test]
    fn tries_a_typed_mcp_path_before_the_default() {
        assert_eq!(mcp_paths("https://a.kr"), ["/mcp"]);
        assert_eq!(mcp_paths("https://a.kr/api/MCP/?x=1"), ["/api/MCP", "/mcp"]);
        assert_eq!(mcp_paths("https://a.kr/board/list"), ["/mcp"]);
        assert_eq!(mcp_paths("https://a.kr/mcp/../x"), ["/mcp"]);
    }

    #[test]
    fn reads_other_result_shapes() {
        let structured = json!({"result": {"structuredContent": {"items": [
            {"name": "가", "link": "https://a.kr/1", "snippet": "설명"}
        ]}}})
        .to_string();
        let rows = rows_from(&structured, "a.kr").expect("rows");
        assert_eq!((rows[0].title.as_str(), rows[0].summary.as_str()), ("가", "설명"));
    }

    #[test]
    fn window_opens_only_public_https() {
        assert!(window_url_ok("https://gaihub.net/programs?q=%EC%97%AC"));
        assert!(!window_url_ok("http://gaihub.net/"));
        assert!(!window_url_ok("https://127.0.0.1/"));
        assert!(!window_url_ok("file:///c:/x"));
    }

    #[test]
    #[ignore = "gaihub.net 에 실제로 접속한다"]
    fn ref_site_live_form() {
        let probed = probe("https://gaihub.net").expect("probe");
        assert_eq!(probed.tool, None);
        assert_eq!(probed.template.as_deref(), Some("https://gaihub.net/programs?q={q}"));
    }

    #[test]
    #[ignore = "ghnote.net 에 실제로 접속한다"]
    fn ref_site_live() {
        let probed = probe("https://ghnote.net").expect("probe");
        let tool = probed.tool.expect("search tool");
        let rows = search(&probed.host, &probed.path.expect("path"), &tool, "여비 정산").expect("search");
        assert!(!rows.is_empty(), "{tool}");
        println!("{tool}: {rows:?}");
    }
}
