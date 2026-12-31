use std::collections::BTreeSet;

use crate::index_key::mac12;
use crate::privacy_scan::{find_patterns, FindingKind, Profile};

pub fn blank_secrets(text: &str) -> String {
    let profile = Profile::v1();
    let hits = find_patterns(text, &profile);
    let mut chars: Vec<char> = text.chars().collect();
    for hit in hits {
        if !matches!(
            hit.kind,
            FindingKind::Rrn | FindingKind::Mobile | FindingKind::Account | FindingKind::Email
        ) {
            continue;
        }
        let end = hit.end.min(chars.len());
        for slot in chars.iter_mut().take(end).skip(hit.start) {
            *slot = ' ';
        }
    }
    chars.into_iter().collect()
}

pub fn fold_char(ch: char) -> char {
    if ch.is_ascii_uppercase() {
        return ch.to_ascii_lowercase();
    }
    let mut lower = ch.to_lowercase();
    match (lower.next(), lower.next()) {
        (Some(one), None) => one,
        _ => ch,
    }
}

/// 띄어쓰기와 줄바꿈을 뺀 비교용 글자와, 각 글자가 원문에서 있던 자리.
fn squeezed(text: &str) -> (Vec<char>, Vec<usize>) {
    text.chars()
        .filter(|ch| *ch != '\0')
        .enumerate()
        .filter(|(_, ch)| !ch.is_whitespace())
        .map(|(at, ch)| (fold_char(ch), at))
        .unzip()
}

pub fn folded(text: &str) -> Vec<char> {
    squeezed(text).0
}

pub fn trigram_set(chars: &[char]) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    if chars.len() < 3 {
        return set;
    }
    for index in 0..=chars.len() - 3 {
        set.insert(chars[index..index + 3].iter().collect());
    }
    set
}

pub fn hashed_tokens(key: &[u8], text: &str) -> Vec<String> {
    let prepared = blank_secrets(text);
    let grams = trigram_set(&folded(&prepared));
    let mut tokens = Vec::with_capacity(grams.len());
    for gram in grams {
        if let Some(token) = mac12(key, &gram) {
            tokens.push(token);
        }
    }
    tokens
}

pub fn match_expr(key: &[u8], query: &str) -> Option<String> {
    let grams = trigram_set(&folded(query));
    if grams.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    for gram in grams {
        let token = mac12(key, &gram)?;
        parts.push(token);
    }
    Some(parts.join(" AND "))
}

pub fn contains_query(text: &str, query: &str) -> bool {
    let hay = folded(text);
    let needle = folded(query);
    if needle.is_empty() || hay.len() < needle.len() {
        return false;
    }
    hay.windows(needle.len()).any(|window| window == needle.as_slice())
}

/// 찾은 곳 주변 문장을 앞에서부터 `max`개 돌려주고, 문서 전체에서 찾은 곳의 수를 함께 센다.
pub fn snippets_around(text: &str, query: &str, max: usize) -> (Vec<String>, u32) {
    let (hay, places) = squeezed(text);
    let needle = folded(query);
    if needle.is_empty() || hay.len() < needle.len() {
        return (Vec::new(), 0);
    }
    let chars: Vec<char> = text.chars().filter(|ch| *ch != '\0').collect();
    let mut snippets = Vec::new();
    let mut count = 0u32;
    let mut index = 0;
    while index + needle.len() <= hay.len() {
        if hay[index..index + needle.len()] != needle[..] {
            index += 1;
            continue;
        }
        count = count.saturating_add(1);
        if snippets.len() < max {
            let from = places[index].saturating_sub(24);
            let mut window: String = chars.iter().skip(from).take(90).collect();
            if from > 0 {
                window.insert(0, '…');
            }
            if chars.len() > from + 90 {
                window.push('…');
            }
            snippets.push(window.split_whitespace().collect::<Vec<_>>().join(" "));
        }
        index += needle.len();
    }
    (snippets, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_fold_and_hangul_window() {
        let chars = folded("AbC홍길동");
        assert_eq!(chars, vec!['a', 'b', 'c', '홍', '길', '동']);
        let grams = trigram_set(&folded("홍길동"));
        assert!(grams.contains("홍길동"));
        assert_eq!(grams.len(), 1);
    }

    #[test]
    fn secrets_are_blanked_before_grams() {
        let text = blank_secrets("담당 010-1234-5678 품의");
        assert!(!text.contains("010-1234-5678"));
        let grams = trigram_set(&folded(&text));
        assert!(!grams.iter().any(|gram| gram.contains('5') && gram.contains('6')));
    }

    #[test]
    fn spaces_and_line_breaks_are_ignored() {
        let text = "학부모는 현장체험학습\r\n신청서를 냅니다. 뒤에 현장 체험 학습 신청 마감.";
        assert!(contains_query(text, "현장 체험학습 신청"));
        let (snippets, count) = snippets_around(text, "현장체험학습신청", 1);
        assert_eq!(count, 2);
        assert_eq!(snippets.len(), 1);
        assert!(snippets[0].contains("현장체험학습 신청서"));
        assert!(match_expr(b"key", "가 나").is_none());
    }
}
