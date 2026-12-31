use lopdf::Document;

use crate::privacy_scan::budget::ReadBudget;
use crate::privacy_scan::read::pdf_ocr;
use crate::privacy_scan::model::{ExtractedDocument, Field, Location, ReasonCode, Record, Role};

/// 글자를 먼저 뽑아 보고, 없거나 깨졌으면 쪽을 그려 글자 인식으로 읽는다.
pub fn read(bytes: &[u8], budget: &ReadBudget) -> ExtractedDocument {
    let plain = read_text(bytes, budget);
    let unread = matches!(plain.reason, Some(ReasonCode::ScannedPdf | ReasonCode::Damaged | ReasonCode::WeakPdf));
    if !unread && !pdf_ocr::looks_garbled(&plain.records) {
        return plain;
    }
    match pdf_ocr::read(bytes) {
        Some((records, _)) if records.iter().flat_map(|record| &record.cells).map(|cell| cell.text.chars().count()).sum::<usize>() >= budget.min_pdf_chars => {
            // 인식은 틀릴 수 있어, 걸린 것이 없어도 '낮음'으로 두지 않는다.
            ExtractedDocument::partial(ReasonCode::OcrRead, records)
        }
        _ => plain,
    }
}

fn read_text(bytes: &[u8], budget: &ReadBudget) -> ExtractedDocument {
    let document = match Document::load_mem(bytes) {
        Ok(document) => document,
        Err(_) => return ExtractedDocument::failed(ReasonCode::Damaged),
    };
    if document.is_encrypted() || document.was_encrypted() {
        return ExtractedDocument::failed(ReasonCode::Encrypted);
    }
    let mut pages: Vec<u32> = document.get_pages().keys().copied().collect();
    pages.sort_unstable();
    if pages.is_empty() {
        return ExtractedDocument::failed(ReasonCode::ScannedPdf);
    }
    let truncated = pages.len() > budget.max_pages;
    if truncated {
        pages.truncate(budget.max_pages);
    }
    let mut records = Vec::new();
    let mut errors = 0usize;
    let mut chars = 0usize;
    let mut line_no = 0u32;
    for &page in &pages {
        if super::halted() {
            return ExtractedDocument::failed(ReasonCode::TimedOut);
        }
        let chunks = document.extract_text_chunks_with_limit(&[page], budget.max_pdf_page_bytes);
        let chunk = chunks.into_iter().next();
        match chunk {
            Some(Ok(text)) => {
                chars += text.trim().chars().count();
                for line in text.split('\n') {
                    let line = line.trim_end_matches('\r').trim();
                    if line.is_empty() {
                        continue;
                    }
                    line_no = line_no.saturating_add(1);
                    records.push(Record {
                        location: Location::Page { page, line: line_no },
                        role: Role::Body,
                        hidden: false,
                        cells: vec![Field {
                            header: None,
                            text: line.to_string(),
                            location: Location::Page { page, line: line_no },
                            hidden: false,
                        }],
                    });
                }
            }
            Some(Err(_)) => errors += 1,
            None => {}
        }
    }
    if errors > 0 && chars == 0 {
        return ExtractedDocument::failed(ReasonCode::Damaged);
    }
    if chars < budget.min_pdf_chars && errors == 0 {
        return ExtractedDocument::failed(ReasonCode::ScannedPdf);
    }
    let thin = pages.len() >= 2 && chars < pages.len().saturating_mul(12);
    if errors > 0 || truncated || thin {
        ExtractedDocument::partial(ReasonCode::WeakPdf, records)
    } else {
        ExtractedDocument::complete(records)
    }
}
