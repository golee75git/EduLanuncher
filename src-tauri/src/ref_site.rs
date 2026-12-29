//! 참고 사이트 검색. 사용자가 등록한 https 호스트의 `/mcp` 에만 묻고, 검색어와 본문은 남기지 않는다.

use crate::fixed_https::post_json;
use serde::Serialize;
use serde_json::{json, Value};

const BODY_CAP: usize = 256 * 1024;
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

/// 읽을 수 있는 모양이 아니면 `None`, 모양은 맞고 결과가 없으면 빈 목록.
fn rows_from(body: &str, host: &str) -> Option<Vec<SiteRow>> {
    let result = rpc_result(body)?;
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    let text = result.pointer("/content/0/text")?.as_str()?;
    let inner: Value = serde_json::from_str(text).ok()?;
    let found = inner.get("results")?.as_array()?;
    let rows: Vec<SiteRow> = found
        .iter()
        .filter_map(|item| {
            let title = clip(item.get("title"), 120);
            let url = item.get("url")?.as_str()?;
            let fine = !title.is_empty()
                && url.len() <= 2048
                && !url.chars().any(|c| c.is_control() || c == ' ' || c == '\\')
                && host_of(url).as_deref() == Some(host);
            fine.then(|| SiteRow {
                title,
                summary: plain_summary(item.get("summary")),
                url: url.to_string(),
            })
        })
        .take(ROW_LIMIT)
        .collect();
    // 결과가 있는데 하나도 못 읽으면 다른 모양이다.
    (found.is_empty() || !rows.is_empty()).then_some(rows)
}

fn ask(host: &str, method: &str, params: Value) -> Option<String> {
    let body = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
    let bytes = post_json(host, "/mcp", body.as_bytes(), BODY_CAP, WAIT_MS).ok()?;
    String::from_utf8(bytes).ok()
}

fn call(host: &str, tool: &str, query: &str) -> Option<Vec<SiteRow>> {
    let body = ask(
        host,
        "tools/call",
        json!({ "name": tool, "arguments": { "query": query } }),
    )?;
    rows_from(&body, host)
}

fn find_tool(host: &str) -> Option<String> {
    ask(
        host,
        "initialize",
        json!({
            "protocolVersion": "2025-03-26",
            "capabilities": {},
            "clientInfo": { "name": "AILauncher", "version": env!("CARGO_PKG_VERSION") }
        }),
    )
    .and_then(|body| rpc_result(&body))?;
    let list = ask(host, "tools/list", json!({}))?;
    search_tools(&list)
        .into_iter()
        .find(|tool| call(host, tool, PROBE_WORD).is_some_and(|rows| !rows.is_empty()))
}

pub fn probe(address: &str) -> Result<SiteProbe, String> {
    if crate::org_policy::reference_sites_blocked() {
        return Err(BLOCKED.to_string());
    }
    let host = host_of(address).ok_or_else(|| BAD_ADDRESS.to_string())?;
    let tool = find_tool(&host);
    Ok(SiteProbe { host, tool })
}

pub fn search(host: &str, tool: &str, query: &str) -> Result<Vec<SiteRow>, String> {
    if crate::org_policy::reference_sites_blocked() {
        return Err(BLOCKED.to_string());
    }
    let query = query.trim();
    let length = query.chars().count();
    if host_of(&format!("https://{host}")).as_deref() != Some(host)
        || !tool_name_ok(tool)
        || !(2..=80).contains(&length)
    {
        return Err(FAIL.to_string());
    }
    call(host, tool, query).ok_or_else(|| FAIL.to_string())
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
    #[ignore = "ghnote.net 에 실제로 접속한다"]
    fn ref_site_live() {
        let probed = probe("https://ghnote.net").expect("probe");
        let tool = probed.tool.expect("search tool");
        let rows = search(&probed.host, &tool, "여비 정산").expect("search");
        assert!(!rows.is_empty(), "{tool}");
        println!("{tool}: {rows:?}");
    }
}
