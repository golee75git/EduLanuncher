//! 창 맨 앞에 두기의 `앞에`·`해제` 단추를 런처 스킨 모양으로 그린다.
//! 창과 글꼴을 모르는 순수 계산이다. 결과는 미리 곱한 알파의 0xAARRGGBB.

pub const BADGE_W: usize = 72;
pub const BADGE_H: usize = 28;

/// 화면 설정의 스킨 이름. 첫 항목은 모르는 이름의 기본값이다.
const SKINS: [&str; 10] = [
    "teal", "teal-dark", "paper", "bright", "dusk", "folder-tab", "grid-note", "timetable", "window", "chalk",
];

pub fn skin_index(skin: &str) -> u8 {
    let name = if skin == "prior" { "paper" } else { skin };
    SKINS.iter().position(|item| *item == name).unwrap_or(0) as u8
}

pub fn skin_name(index: u8) -> &'static str {
    SKINS.get(usize::from(index)).copied().unwrap_or(SKINS[0])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Round,
    Tab,
    Marker,
    Cells,
    Capsule,
    Board,
}

/// 색은 0xRRGGBB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub shape: Shape,
    pub fill: u32,
    pub text: u32,
    pub edge: u32,
    /// 표지 그림의 색.
    pub mark: u32,
    /// 받침선, 형광펜, 표지 칸, 표지 동그라미의 색.
    pub accent: u32,
}

pub fn look(skin: &str, pinned: bool) -> Look {
    use Shape::{Board, Capsule, Cells, Marker, Round, Tab};
    // (모양, 바탕, 글자, 테두리, 표지, 강조)
    let pick = |shape, fill, text, edge, mark, accent| Look { shape, fill, text, edge, mark, accent };
    let outline = |shape, fill, text, edge| pick(shape, fill, text, edge, text, edge);
    match (skin_name(skin_index(skin)), pinned) {
        ("teal-dark", false) => outline(Round, 0x1b1f22, 0x7ab7ae, 0x0e7c6b),
        ("paper", false) => outline(Round, 0xffffff, 0x0f5147, 0x146b5e),
        ("paper", true) => outline(Round, 0x146b5e, 0xffffff, 0x146b5e),
        ("bright", false) => outline(Round, 0xfffcf7, 0x5c321c, 0x7a4528),
        ("bright", true) => outline(Round, 0x7a4528, 0xffffff, 0x7a4528),
        ("dusk", false) => outline(Round, 0x262f2c, 0xe4ece9, 0x5aa390),
        ("dusk", true) => outline(Round, 0x6bb59f, 0x10201b, 0x6bb59f),
        ("folder-tab", false) => pick(Tab, 0xdde4f2, 0x1b2e5c, 0xdde4f2, 0x1b2e5c, 0x27407a),
        ("folder-tab", true) => pick(Tab, 0x27407a, 0xffffff, 0x27407a, 0xffffff, 0xd99a1c),
        ("grid-note", false) => pick(Marker, 0xffffff, 0x17232b, 0x17232b, 0x17232b, 0xffe36e),
        ("grid-note", true) => pick(Marker, 0x1e56d6, 0xffffff, 0x16439f, 0xffffff, 0x1e56d6),
        ("timetable", false) => pick(Cells, 0xffffff, 0x1d1f24, 0x2b2f38, 0x2f5fc8, 0xeef0f4),
        ("timetable", true) => pick(Cells, 0x2b2f38, 0xffffff, 0x2b2f38, 0xffffff, 0x2f5fc8),
        ("window", false) => pick(Capsule, 0xffffff, 0x1a4a64, 0xbcd3df, 0x1a4a64, 0xdcebf3),
        ("window", true) => pick(Capsule, 0x256080, 0xffffff, 0x256080, 0x256080, 0xffffff),
        ("chalk", false) => pick(Board, 0x2a4641, 0xeef3ec, 0x2a4641, 0xeef3ec, 0x9a7750),
        ("chalk", true) => pick(Board, 0xf2d675, 0x23332d, 0xf2d675, 0x23332d, 0x9a7750),
        // 청록 모던. 어두운 청록도 앞에 둔 상태는 같다.
        (_, false) => outline(Round, 0xffffff, 0x0a5e51, 0x0e7c6b),
        (_, true) => outline(Round, 0x0e7c6b, 0xffffff, 0x0e7c6b),
    }
}

/// 글자를 둘 가로 범위.
pub fn text_span(shape: Shape) -> (i32, i32) {
    match shape {
        Shape::Tab => (22, 60),
        Shape::Cells => (25, 71),
        Shape::Capsule => (27, 66),
        Shape::Round | Shape::Marker | Shape::Board => (26, 66),
    }
}

/// 몸통 높이. 아래 한 줄은 그림자다.
const BODY_H: f32 = (BADGE_H - 1) as f32;
const WIDE: f32 = BADGE_W as f32;

/// 둥근 네모의 바깥쪽이 양수인 거리. 모서리는 왼쪽 위부터 시계 방향이다.
fn round_box(x: f32, y: f32, edges: [f32; 4], radius: [f32; 4]) -> f32 {
    let [left, top, right, bottom] = edges;
    let (cx, cy) = ((left + right) / 2.0, (top + bottom) / 2.0);
    let corner = match (x < cx, y < cy) {
        (true, true) => radius[0],
        (false, true) => radius[1],
        (false, false) => radius[2],
        (true, false) => radius[3],
    };
    let dx = (x - cx).abs() - ((right - left) / 2.0 - corner);
    let dy = (y - cy).abs() - ((bottom - top) / 2.0 - corner);
    dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - corner
}

fn body(shape: Shape, x: f32, y: f32) -> f32 {
    let whole = [0.0, 0.0, WIDE, BODY_H];
    match shape {
        Shape::Round => round_box(x, y, whole, [9.0; 4]),
        Shape::Marker | Shape::Board => round_box(x, y, whole, [5.0; 4]),
        Shape::Cells => round_box(x, y, whole, [6.0; 4]),
        Shape::Capsule => round_box(x, y, whole, [BODY_H / 2.0; 4]),
        // 오른쪽 변이 아래로 갈수록 넓어지는 인덱스 탭.
        Shape::Tab => {
            let slant = ((x - (WIDE - 10.0)) * BODY_H - y * 10.0) / BODY_H.hypot(10.0);
            round_box(x, y, whole, [8.0, 0.0, 2.0, 2.0]).max(slant)
        }
    }
}

fn cover(distance: f32) -> f32 {
    (0.5 - distance).clamp(0.0, 1.0)
}

/// 미리 곱한 [알파, 빨강, 초록, 파랑] 위에 색을 얹는다.
fn blend(under: &mut [f32; 4], color: u32, alpha: f32) {
    let part = |shift: u32| ((color >> shift) & 0xff) as f32 / 255.0;
    let top = [1.0, part(16), part(8), part(0)];
    for (channel, value) in under.iter_mut().zip(top) {
        *channel = value * alpha + *channel * (1.0 - alpha);
    }
}

/// 두 점을 잇는 둥근 끝의 선까지 거리.
fn stroke(x: f32, y: f32, from: (f32, f32), to: (f32, f32), width: f32) -> f32 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let along = (((x - from.0) * dx + (y - from.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (x - from.0 - along * dx).hypot(y - from.1 - along * dy) - width / 2.0
}

/// 위 선(화면 맨 위)과 그리로 향한 화살표. `top`은 선의 높이다.
fn arrow(x: f32, y: f32, top: f32, tip: f32, foot: f32, half: f32, width: f32) -> f32 {
    [
        ((7.0 - half - 0.5, top), (7.0 + half + 0.5, top)),
        ((7.0, tip), (7.0, foot)),
        ((7.0 - half, tip + half), (7.0, tip)),
        ((7.0, tip), (7.0 + half, tip + half)),
    ]
    .into_iter()
    .map(|(from, to)| cover(stroke(x, y, from, to, width)))
    .fold(0.0, f32::max)
}

/// 표지 그림. 앞에 두기 전에는 선으로만 그린 화살표,
/// 둔 뒤에는 채운 칸에서 같은 화살표를 파낸 모양이다.
fn mark_cover(x: f32, y: f32, pinned: bool) -> f32 {
    if pinned {
        let tile = cover(round_box(x, y, [0.0, 0.0, 14.0, 14.0], [4.0; 4]));
        tile * (1.0 - arrow(x, y, 3.2, 6.2, 11.2, 2.8, 1.7))
    } else {
        arrow(x, y, 1.5, 5.0, 13.0, 3.8, 1.8)
    }
}

fn mark_left(shape: Shape) -> f32 {
    match shape {
        Shape::Tab => 7.0,
        Shape::Cells => 5.0,
        Shape::Capsule => 7.0,
        Shape::Round | Shape::Marker | Shape::Board => 11.0,
    }
}

/// `text`는 글자 자리의 덮임(0~255)이고 `BADGE_W * BADGE_H`칸이다.
pub fn pixels(look: &Look, pinned: bool, text: &[u8]) -> Vec<u32> {
    let mut image = Vec::with_capacity(BADGE_W * BADGE_H);
    for row in 0..BADGE_H {
        for column in 0..BADGE_W {
            let (x, y) = (column as f32 + 0.5, row as f32 + 0.5);
            let mut out = [0.0_f32; 4];
            blend(&mut out, 0x000000, cover(body(look.shape, x, y - 1.0)) * 0.28);
            let distance = body(look.shape, x, y);
            let inside = cover(distance);
            blend(&mut out, look.fill, inside);
            match look.shape {
                Shape::Marker if (17..22).contains(&row) && (5..BADGE_W - 5).contains(&column) => {
                    blend(&mut out, look.accent, inside);
                }
                Shape::Tab | Shape::Board if y > BODY_H - 3.0 => blend(&mut out, look.accent, inside),
                Shape::Cells if column < 24 => blend(&mut out, look.accent, inside),
                Shape::Cells if column < 26 => blend(&mut out, 0x2f5fc8, inside),
                Shape::Capsule => {
                    let dot = (x - 14.0).hypot(y - BODY_H / 2.0) - 10.5;
                    blend(&mut out, look.accent, cover(dot));
                }
                _ => {}
            }
            let width = match look.shape {
                Shape::Marker => Some(2.0),
                Shape::Round => Some(1.5),
                Shape::Cells | Shape::Capsule => Some(1.0),
                Shape::Tab | Shape::Board => None,
            };
            if let Some(width) = width {
                blend(&mut out, look.edge, inside * (1.0 - cover(distance + width)));
            }
            let top = (BODY_H - 14.0) / 2.0;
            blend(&mut out, look.mark, mark_cover(x - mark_left(look.shape), y - top, pinned));
            let letter = f32::from(text.get(row * BADGE_W + column).copied().unwrap_or(0)) / 255.0;
            blend(&mut out, look.text, letter);
            let byte = |value: f32| (value * 255.0).round().clamp(0.0, 255.0) as u32;
            image.push((byte(out[0]) << 24) | (byte(out[1]) << 16) | (byte(out[2]) << 8) | byte(out[3]));
        }
    }
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(color: u32) -> f64 {
        let part = |shift: u32| {
            let v = f64::from((color >> shift) & 0xff) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
    }

    fn contrast(a: u32, b: u32) -> f64 {
        let (x, y) = (light(a), light(b));
        (x.max(y) + 0.05) / (x.min(y) + 0.05)
    }

    fn at(image: &[u32], x: usize, y: usize) -> u32 {
        image[y * BADGE_W + x]
    }

    #[test]
    fn skin_names_round_trip_and_unknown_is_teal() {
        for name in SKINS {
            assert_eq!(skin_name(skin_index(name)), name);
        }
        assert_eq!(skin_name(skin_index("prior")), "paper");
        assert_eq!(skin_name(skin_index("없는값")), "teal");
    }

    #[test]
    fn every_skin_reads_well_and_shows_the_state() {
        for name in SKINS {
            let (free, pinned) = (look(name, false), look(name, true));
            assert_ne!(free.fill, pinned.fill, "{name}: 상태가 바탕색으로 갈려야 한다");
            for one in [free, pinned] {
                assert!(contrast(one.text, one.fill) >= 4.5, "{name}: 글자가 흐리다");
            }
        }
    }

    #[test]
    fn five_new_skins_have_their_own_shapes() {
        let shapes: Vec<Shape> = ["folder-tab", "grid-note", "timetable", "window", "chalk"]
            .iter()
            .map(|name| look(name, false).shape)
            .collect();
        assert_eq!(shapes, [Shape::Tab, Shape::Marker, Shape::Cells, Shape::Capsule, Shape::Board]);
        assert_eq!(look("teal", false).shape, Shape::Round);
    }

    #[test]
    fn corners_are_clear_and_body_is_solid() {
        let blank = vec![0_u8; BADGE_W * BADGE_H];
        for name in SKINS {
            let image = pixels(&look(name, true), true, &blank);
            assert_eq!(at(&image, 0, 0) >> 24, 0, "{name}: 모서리가 비어야 한다");
            assert_eq!(at(&image, 40, 8) >> 24, 0xff, "{name}: 몸통은 불투명하다");
            for value in &image {
                let a = value >> 24;
                assert!([16, 8, 0].iter().all(|shift| (value >> shift) & 0xff <= a), "{name}: 알파를 곱한 값");
            }
        }
        let tab = pixels(&look("folder-tab", true), true, &blank);
        assert_eq!(at(&tab, BADGE_W - 2, 3) >> 24, 0, "서류철 탭은 오른쪽이 비스듬하다");
    }

    #[test]
    fn text_takes_the_text_color_and_mark_changes_with_state() {
        let mut text = vec![0_u8; BADGE_W * BADGE_H];
        text[8 * BADGE_W + 50] = 255;
        let look_on = look("teal", true);
        let image = pixels(&look_on, true, &text);
        assert_eq!(at(&image, 50, 8), 0xff00_0000 | look_on.text);
        let same = look("teal", false);
        let blank = vec![0_u8; BADGE_W * BADGE_H];
        assert_ne!(pixels(&same, false, &blank), pixels(&same, true, &blank), "표지 그림이 상태를 보여 준다");
    }
}
