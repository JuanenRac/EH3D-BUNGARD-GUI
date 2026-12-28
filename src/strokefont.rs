// =============================================================================
// EH3D-BUNGARD-GUI - src/strokefont.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A font of single strokes, drawn for this program, for the texts that are milled: capitals, digits, the usual signs and the accents of the
//! European languages of the program. A letter is drawn on a grid 4 wide and 6 high; a stroke is a run of points, two digits each (x, y).

/// The longest text that is turned into strokes.
pub const MAX_CHARS: usize = 64;
/// The height of a capital and how far the next letter starts, in units of the grid.
const CAP: f64 = 6.0;
const ADVANCE: f64 = 6.0;

/// Why a text cannot be milled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Empty,
    TooLong,
    /// A character the font does not have.
    Missing(char),
}

#[derive(Debug, Clone, Copy)]
enum Accent {
    Acute,
    Grave,
    Circumflex,
    Diaeresis,
    Tilde,
    Cedilla,
}

fn glyph(c: char) -> Option<&'static str> {
    Some(match c {
        ' ' => "",
        'A' => "0004264440 0242",
        'B' => "00063645443303 3342413000",
        'C' => "4536160501103041",
        'D' => "00062644422000",
        'E' => "40000646 0333",
        'F' => "000646 0333",
        'G' => "45361605011030414323",
        'H' => "0006 4046 0343",
        'I' => "1030 1636 2026",
        'J' => "0110203136 1646",
        'K' => "0006 4602 1340",
        'L' => "060040",
        'M' => "0006234640",
        'N' => "00064046",
        'O' => "103041453616050110",
        'P' => "00063645443303",
        'Q' => "103041453616050110 2240",
        'R' => "00063645443303 2340",
        'S' => "453616050413334241301001",
        'T' => "0646 2620",
        'U' => "060110304146",
        'V' => "062046",
        'W' => "0610233046",
        'X' => "0046 0640",
        'Y' => "062346 2320",
        'Z' => "06460040",
        '0' => "103041453616050110 1135",
        '1' => "152620 1030",
        '2' => "05163645440040",
        '3' => "05163645443313 3342413010 01",
        '4' => "30360242",
        '5' => "460603334241301001",
        '6' => "453616050110304142331302",
        '7' => "064610",
        '8' => "13040516364544331302011030414233",
        '9' => "011030414536160504133344",
        '.' => "2021",
        ',' => "2110",
        '-' => "1333",
        '+' => "1333 2224",
        '_' => "0040",
        '/' => "0046",
        '\\' => "0640",
        ':' => "2122 2425",
        '=' => "1232 1434",
        '(' => "36242230",
        ')' => "16242210",
        '!' => "2622 2021",
        '?' => "05163645442322 2021",
        '\'' => "2624",
        '"' => "1614 3634",
        '#' => "1016 3036 0242 0444",
        '*' => "1135 1531 0343",
        '%' => "0046 0506161505 3031414030",
        '<' => "461340",
        '>' => "063300",
        '°' => "1516262515",
        _ => return None,
    })
}

fn accented(c: char) -> Option<(char, Accent)> {
    use Accent::*;
    Some(match c {
        'À' => ('A', Grave),
        'Á' => ('A', Acute),
        'Â' => ('A', Circumflex),
        'Ã' => ('A', Tilde),
        'Ä' => ('A', Diaeresis),
        'Ç' => ('C', Cedilla),
        'È' => ('E', Grave),
        'É' => ('E', Acute),
        'Ê' => ('E', Circumflex),
        'Ë' => ('E', Diaeresis),
        'Ì' => ('I', Grave),
        'Í' => ('I', Acute),
        'Î' => ('I', Circumflex),
        'Ï' => ('I', Diaeresis),
        'Ñ' => ('N', Tilde),
        'Ò' => ('O', Grave),
        'Ó' => ('O', Acute),
        'Ô' => ('O', Circumflex),
        'Õ' => ('O', Tilde),
        'Ö' => ('O', Diaeresis),
        'Ù' => ('U', Grave),
        'Ú' => ('U', Acute),
        'Û' => ('U', Circumflex),
        'Ü' => ('U', Diaeresis),
        _ => return None,
    })
}

fn accent_strokes(a: Accent) -> &'static [&'static [(f64, f64)]] {
    match a {
        Accent::Acute => &[&[(1.5, 6.8), (2.8, 8.0)]],
        Accent::Grave => &[&[(2.5, 6.8), (1.2, 8.0)]],
        Accent::Circumflex => &[&[(1.0, 7.0), (2.0, 8.0), (3.0, 7.0)]],
        Accent::Diaeresis => &[&[(1.0, 7.0), (1.0, 7.8)], &[(3.0, 7.0), (3.0, 7.8)]],
        Accent::Tilde => &[&[(0.6, 7.0), (1.4, 7.8), (2.6, 7.0), (3.4, 7.8)]],
        Accent::Cedilla => &[&[(2.0, 0.0), (2.0, -0.8), (1.2, -1.6)]],
    }
}

/// The strokes of a text whose capitals are `height` mm high, the lower left corner of its first letter at (`x`, `y`). Small letters are drawn
/// as capitals.
pub fn strokes(text: &str, x: f64, y: f64, height: f64) -> Result<Vec<Vec<(f64, f64)>>, Refusal> {
    let text = text.trim();
    if text.is_empty() {
        return Err(Refusal::Empty);
    }
    if text.chars().count() > MAX_CHARS {
        return Err(Refusal::TooLong);
    }
    let s = height / CAP;
    let mut out = Vec::new();
    for (i, typed) in text.chars().flat_map(char::to_uppercase).enumerate() {
        let left = x + i as f64 * ADVANCE * s;
        let place = |p: (f64, f64)| (left + p.0 * s, y + p.1 * s);
        let (base, accent) = match accented(typed) {
            Some((b, a)) => (b, Some(a)),
            None => (typed, None),
        };
        let shape = glyph(base).ok_or(Refusal::Missing(typed))?;
        for stroke in shape.split_whitespace() {
            let digits: Vec<f64> = stroke
                .chars()
                .filter_map(|c| c.to_digit(10))
                .map(f64::from)
                .collect();
            out.push(digits.chunks(2).map(|p| place((p[0], p[1]))).collect());
        }
        for stroke in accent.map_or(&[][..], accent_strokes) {
            out.push(stroke.iter().map(|&p| place(p)).collect());
        }
    }
    if out.is_empty() {
        return Err(Refusal::Empty);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_glyph_is_made_of_whole_points_on_the_grid() {
        for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.,-+_/\\:=()!?'\"#*%<>°".chars() {
            let g = glyph(c).unwrap_or_else(|| panic!("no glyph for {c}"));
            assert!(!g.is_empty(), "{c}");
            for stroke in g.split_whitespace() {
                assert_eq!(stroke.len() % 2, 0, "{c}: {stroke}");
                assert!(stroke.len() >= 4, "{c}: {stroke}");
                for p in stroke.as_bytes().chunks(2) {
                    assert!((b'0'..=b'4').contains(&p[0]), "{c}: x in {stroke}");
                    assert!((b'0'..=b'6').contains(&p[1]), "{c}: y in {stroke}");
                }
            }
        }
    }

    #[test]
    fn a_text_stands_where_it_is_asked_and_is_as_high_as_asked() {
        let s = strokes("ea", 10.0, 20.0, 6.0).unwrap();
        let points: Vec<(f64, f64)> = s.into_iter().flatten().collect();
        let x0 = points.iter().map(|p| p.0).fold(f64::MAX, f64::min);
        let x1 = points.iter().map(|p| p.0).fold(f64::MIN, f64::max);
        let y0 = points.iter().map(|p| p.1).fold(f64::MAX, f64::min);
        let y1 = points.iter().map(|p| p.1).fold(f64::MIN, f64::max);
        assert_eq!((x0, x1, y0, y1), (10.0, 20.0, 20.0, 26.0));
    }

    #[test]
    fn accents_are_drawn_and_what_the_font_has_not_is_refused() {
        let plain = strokes("N", 0.0, 0.0, 6.0).unwrap().len();
        assert_eq!(strokes("ñ", 0.0, 0.0, 6.0).unwrap().len(), plain + 1);
        assert!(strokes("áàâãäéèêëíìîïóòôõöúùûüç", 0.0, 0.0, 3.0).is_ok());
        assert_eq!(strokes("  ", 0.0, 0.0, 3.0), Err(Refusal::Empty));
        assert_eq!(strokes("A漢", 0.0, 0.0, 3.0), Err(Refusal::Missing('漢')));
        assert_eq!(
            strokes(&"A".repeat(MAX_CHARS + 1), 0.0, 0.0, 3.0),
            Err(Refusal::TooLong)
        );
    }
}
