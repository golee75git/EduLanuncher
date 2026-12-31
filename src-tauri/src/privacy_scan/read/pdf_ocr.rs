//! 글자를 뽑지 못하는 PDF를 이 PC의 Windows PDF 그리기와 글자 인식으로 읽는다.
//! 쪽 그림과 읽은 글은 메모리에만 두고 파일로 쓰거나 보내지 않는다.

use crate::privacy_scan::cells::label_of;
use crate::privacy_scan::model::{Field, Location, Record, Role};

/// 인식할 쪽 수와 시간의 한도. 넘으면 읽은 데까지만 돌려준다.
const MAX_PAGES: u32 = 20;
const MAX_SECONDS: u64 = 25;
/// 쪽을 그려 보는 크기(PDF 점 단위의 배수).
const SCALES: [f32; 2] = [1.3, 2.3];

/// 인식한 낱말 하나. 좌표는 쪽 그림의 점이다.
#[derive(Clone, Debug)]
pub struct Word {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

struct Cell {
    text: String,
    left: f32,
    right: f32,
}

/// 낱말을 높이가 같은 줄로 묶고, 사이가 넓은 곳에서 칸을 나눈다.
fn rows_of(mut words: Vec<Word>) -> Vec<Vec<Cell>> {
    words.sort_by(|a, b| (a.y + a.h / 2.0).total_cmp(&(b.y + b.h / 2.0)));
    let mut lines: Vec<(f32, Vec<Word>)> = Vec::new();
    for word in words {
        let middle = word.y + word.h / 2.0;
        match lines.last_mut() {
            Some((at, line)) if (middle - *at).abs() < word.h * 0.7 => line.push(word),
            _ => lines.push((middle, vec![word])),
        }
    }
    lines
        .into_iter()
        .map(|(_, mut line)| {
            line.sort_by(|a, b| a.x.total_cmp(&b.x));
            let mut cells: Vec<Cell> = Vec::new();
            for word in line {
                match cells.last_mut() {
                    Some(cell) if word.x - cell.right < word.h * 1.2 => {
                        // 한글 인식은 글자마다 나눠 주기도 해서, 붙어 있으면 띄우지 않는다.
                        if word.x - cell.right > word.h * 0.35 {
                            cell.text.push(' ');
                        }
                        cell.text.push_str(&word.text);
                        cell.right = word.x + word.w;
                    }
                    _ => cells.push(Cell { left: word.x, right: word.x + word.w, text: word.text }),
                }
            }
            cells
        })
        .collect()
}

/// 읽은 결과의 좋은 정도: 알아본 이름표 칸 수, 그다음 숫자와 한글 글자 수.
fn score_of(words: &[Word]) -> (usize, usize) {
    let labels = rows_of(words.to_vec()).iter().flatten().filter(|cell| label_of(&cell.text).is_some()).count();
    let known = words.iter().flat_map(|word| word.text.chars()).filter(|ch| ch.is_ascii_digit() || ('가'..='힣').contains(ch)).count();
    (labels, known)
}

/// 한 쪽의 줄들을 기록으로 바꾼다. 머리글 줄 아래 칸에는 가로 위치가 가장 가까운 머리글을 붙이고,
/// 머리글 줄이 없는 곳은 왼쪽 이름표를 붙인다.
pub fn page_records(page: u32, words: Vec<Word>, line_no: &mut u32) -> Vec<Record> {
    let mut head: Vec<(f32, String)> = Vec::new();
    let mut records = Vec::new();
    for row in rows_of(words) {
        *line_no = line_no.saturating_add(1);
        let location = Location::Page { page, line: *line_no };
        let labels = row.iter().filter(|cell| label_of(&cell.text).is_some()).count();
        let plain = !row.iter().any(|cell| cell.text.chars().any(|ch| ch.is_ascii_digit()));
        let is_head = plain && row.len() >= 2 && labels >= 1;
        if is_head {
            head = row.iter().map(|cell| ((cell.left + cell.right) / 2.0, cell.text.clone())).collect();
        }
        let mut left: Option<String> = None;
        // 칸 수가 머리글과 같으면 순서로 맞춘다. 왼쪽에 붙여 쓴 긴 값은 가운데 위치가 어긋난다.
        let in_order = row.len() == head.len();
        let cells = row
            .into_iter()
            .enumerate()
            .map(|(at, cell)| {
                let middle = (cell.left + cell.right) / 2.0;
                let header = if is_head {
                    None
                } else if let Some(label) = left.take().filter(|_| label_of(&cell.text).is_none()) {
                    Some(label)
                } else if in_order {
                    head.get(at).map(|(_, name)| name.clone())
                } else {
                    head.iter().min_by(|a, b| (a.0 - middle).abs().total_cmp(&(b.0 - middle).abs())).map(|(_, name)| name.clone())
                };
                if label_of(&cell.text).is_some() {
                    left = Some(cell.text.clone());
                }
                Field { header, text: cell.text, location: location.clone(), hidden: false }
            })
            .collect();
        records.push(Record { location, role: Role::Body, hidden: false, cells });
    }
    records
}

/// 뽑은 글이 깨져 보이는지. 한글·영문·숫자·흔한 기호가 아닌 글자가 많으면 깨진 것으로 본다.
pub fn looks_garbled(records: &[Record]) -> bool {
    const MARKS: &str = "·ㆍ「」『』【】（）～∼○●□■◇◆△▲※→←↑↓“”‘’…—–₩℃㎡㎏①②③④⑤⑥⑦⑧⑨⑩";
    let mut total = 0usize;
    let mut odd = 0usize;
    for ch in records.iter().flat_map(|record| record.cells.iter()).flat_map(|field| field.text.chars()) {
        if ch.is_whitespace() {
            continue;
        }
        total += 1;
        let known = ch.is_ascii_graphic() || ('가'..='힣').contains(&ch) || ('ㄱ'..='ㅣ').contains(&ch) || MARKS.contains(ch);
        if !known {
            odd += 1;
        }
    }
    total > 0 && odd * 5 > total
}

/// 인식으로 읽은 기록과, 끝까지 읽지 못했는지를 돌려준다. 인식할 수 없으면 None.
#[cfg(windows)]
pub fn read(bytes: &[u8]) -> Option<(Vec<Record>, bool)> {
    let halt = super::halt_flag();
    // 화면 스레드에서 기다리면 멈출 수 있어 따로 둔 스레드에서 읽는다.
    std::thread::scope(|scope| scope.spawn(|| windows_ocr(bytes, halt).ok().flatten()).join().ok().flatten())
}

#[cfg(not(windows))]
pub fn read(_bytes: &[u8]) -> Option<(Vec<Record>, bool)> {
    None
}

#[cfg(windows)]
fn windows_ocr(bytes: &[u8], halt: Option<&std::sync::atomic::AtomicBool>) -> windows::core::Result<Option<(Vec<Record>, bool)>> {
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};
    use windows::core::HSTRING;
    use windows::Data::Pdf::{PdfDocument, PdfPageRenderOptions};
    use windows::Globalization::Language;
    use windows::Graphics::Imaging::BitmapDecoder;
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};

    let language = Language::CreateLanguage(&HSTRING::from("ko"))?;
    if !OcrEngine::IsLanguageSupported(&language)? {
        return Ok(None);
    }
    let engine = OcrEngine::TryCreateFromLanguage(&language)?;
    let limit = OcrEngine::MaxImageDimension()?.min(2600) as f32;

    let source = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&source)?;
    writer.WriteBytes(bytes)?;
    writer.StoreAsync()?.get()?;
    writer.DetachStream()?;
    source.Seek(0)?;
    let document = PdfDocument::LoadFromStreamAsync(&source)?.get()?;

    let count = document.PageCount()?;
    let started = Instant::now();
    let mut records = Vec::new();
    let mut line_no = 0u32;
    let mut cut = count > MAX_PAGES;
    for index in 0..count.min(MAX_PAGES) {
        if halt.is_some_and(|flag| flag.load(Ordering::Relaxed)) || started.elapsed() > Duration::from_secs(MAX_SECONDS) {
            cut = true;
            break;
        }
        let page = document.GetPage(index)?;
        let size = page.Size()?;
        // 큰 그림은 작은 글씨에, 작은 그림은 굵은 제목 글에 강해 두 번 읽고 나은 쪽을 쓴다.
        let mut best: Option<((usize, usize), Vec<Word>)> = None;
        for scale in SCALES {
            let scale = scale.min(limit / size.Width.max(size.Height).max(1.0));
            let options = PdfPageRenderOptions::new()?;
            options.SetDestinationWidth((size.Width * scale).max(1.0) as u32)?;
            options.SetDestinationHeight((size.Height * scale).max(1.0) as u32)?;
            let picture = InMemoryRandomAccessStream::new()?;
            page.RenderWithOptionsToStreamAsync(&picture, &options)?.get()?;
            picture.Seek(0)?;
            let bitmap = BitmapDecoder::CreateAsync(&picture)?.get()?.GetSoftwareBitmapAsync()?.get()?;
            let result = engine.RecognizeAsync(&bitmap)?.get()?;
            let mut words = Vec::new();
            for line in result.Lines()? {
                for word in line.Words()? {
                    let area = word.BoundingRect()?;
                    words.push(Word { text: word.Text()?.to_string(), x: area.X, y: area.Y, w: area.Width, h: area.Height });
                }
            }
            let _ = bitmap.Close();
            let score = score_of(&words);
            if best.as_ref().map_or(true, |(top, _)| score > *top) {
                best = Some((score, words));
            }
        }
        let words = best.map(|(_, words)| words).unwrap_or_default();
        records.extend(page_records(index + 1, words, &mut line_no));
    }
    Ok(Some((records, cut)))
}

#[cfg(test)]
mod tests {
    use super::{looks_garbled, page_records, Word};
    use crate::privacy_scan::inspect;
    use crate::privacy_scan::model::{ExtractedDocument, FindingKind};

    fn word(text: &str, x: f32, y: f32) -> Word {
        Word { text: text.to_string(), x, y, w: text.chars().count() as f32 * 20.0, h: 20.0 }
    }

    #[test]
    fn rebuilds_a_table_from_word_places() {
        let words = vec![
            word("성", 100.0, 100.0),
            word("명", 121.0, 101.0),
            word("은행", 300.0, 100.0),
            word("계좌번호", 500.0, 100.0),
            word("박구름", 90.0, 160.0),
            word("국민", 300.0, 161.0),
            word("000000-00-000000", 450.0, 160.0),
            word("최나래", 90.0, 220.0),
            word("110-000-000000", 460.0, 220.0),
        ];
        let records = page_records(1, words, &mut 0);
        assert_eq!(records.len(), 3);
        let result = inspect(&ExtractedDocument::complete(records));
        let count = |kind| result.types.iter().find(|item| item.kind == kind).map_or(0, |item| item.count);
        assert_eq!(count(FindingKind::Name), 2);
        assert_eq!(count(FindingKind::Account), 2);
    }

    #[test]
    fn full_rows_follow_header_order() {
        let words = vec![word("성명", 100.0, 100.0), word("은행", 300.0, 100.0), word("계좌번호", 800.0, 100.0), word("박구름", 90.0, 160.0), word("국민", 270.0, 160.0), word("000000-00-000000", 420.0, 160.0)];
        let records = page_records(1, words, &mut 0);
        assert_eq!(records[1].cells[2].header.as_deref(), Some("계좌번호"));
    }

    #[test]
    fn tells_broken_text_from_korean() {
        let page = |text: &str| page_records(1, vec![word(text, 0.0, 0.0)], &mut 0);
        assert!(looks_garbled(&page("”ˇ’Æækø”ˇ’Ææ")));
        assert!(!looks_garbled(&page("성명 홍길동 010-0000-0000 ○「참고」")));
    }
}
