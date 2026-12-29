// =============================================================================
// EH3D-BUNGARD-GUI - src/fixing.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The fixing holes of a job: the holes for the pins that hold the board, which the second side is turned over on. A drill file has no mark for
//! them, so they are told by where they are: from two to six holes of one size, at least 2 mm wide, all of them outside everything else that is
//! drilled or milled, that land on one another when turned over about a line that goes through the work. When that is not clear (no such holes,
//! or two sizes that ask for two different lines) there is no axis, and the caller mirrors on the middle of the job.

/// The smallest hole that is taken for the hole of a pin, in mm.
pub const MIN_PIN_MM: f64 = 2.0;
/// Two places closer than this, in mm, are the same place (a plotter step is 0.025 mm and a drill file is rounded to its unit).
const SAME_MM: f64 = 0.06;

/// A hole as (x, y, diameter), in mm.
type Drilled = (f64, f64, f64);

/// The line the fixing holes turn the board over on: the X of the line for a mirror left to right (`left_right`), its Y for a mirror top to
/// bottom, in mm. `holes` are (x, y, diameter) and `others` the points of the routing.
pub fn mirror_axis(holes: &[Drilled], others: &[(f64, f64)], left_right: bool) -> Option<f64> {
    let mut sizes: Vec<f64> = Vec::new();
    for h in holes {
        if !sizes.iter().any(|d| (d - h.2).abs() < 0.005) {
            sizes.push(h.2);
        }
    }
    let mut found: Option<f64> = None;
    for size in sizes {
        if size < MIN_PIN_MM {
            continue;
        }
        let (pins, rest): (Vec<&Drilled>, Vec<&Drilled>) =
            holes.iter().partition(|h| (h.2 - size).abs() < 0.005);
        if pins.len() < 2 || pins.len() > 6 {
            continue;
        }
        let work: Vec<(f64, f64)> = rest
            .iter()
            .map(|h| (h.0, h.1))
            .chain(others.iter().copied())
            .collect();
        let Some(axis) = axis_of(&pins, &work, left_right) else {
            continue;
        };
        if found.is_some_and(|f| (f - axis).abs() > SAME_MM) {
            return None;
        }
        found = Some(axis);
    }
    found
}

/// The box of some points: (x0, y0, x1, y1).
fn bounds(points: impl Iterator<Item = (f64, f64)>) -> Option<(f64, f64, f64, f64)> {
    points.fold(None, |b, p| {
        let (x0, y0, x1, y1) = b.unwrap_or((p.0, p.1, p.0, p.1));
        Some((x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1)))
    })
}

fn axis_of(pins: &[&Drilled], work: &[(f64, f64)], left_right: bool) -> Option<f64> {
    let board = bounds(work.iter().copied())?;
    let around = bounds(pins.iter().map(|h| (h.0, h.1)))?;
    let outside = pins.iter().all(|h| {
        h.0 < board.0 - SAME_MM
            || h.0 > board.2 + SAME_MM
            || h.1 < board.1 - SAME_MM
            || h.1 > board.3 + SAME_MM
    });
    if !outside {
        return None;
    }
    let (axis, low, high) = if left_right {
        ((around.0 + around.2) / 2.0, board.0, board.2)
    } else {
        ((around.1 + around.3) / 2.0, board.1, board.3)
    };
    if axis < low || axis > high {
        return None;
    }
    // turned over, every pin finds a hole where it was
    let lands = pins.iter().all(|a| {
        let (x, y) = if left_right {
            (2.0 * axis - a.0, a.1)
        } else {
            (a.0, 2.0 * axis - a.1)
        };
        pins.iter()
            .any(|b| (b.0 - x).abs() <= SAME_MM && (b.1 - y).abs() <= SAME_MM)
    });
    lands.then_some(axis)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A board from (10, 10) to (50, 40): two holes of 0.8 and its outline.
    fn board() -> (Vec<Drilled>, Vec<(f64, f64)>) {
        (
            vec![(15.0, 15.0, 0.8), (22.0, 30.0, 0.8)],
            vec![(10.0, 10.0), (50.0, 10.0), (50.0, 40.0), (10.0, 40.0)],
        )
    }

    #[test]
    fn two_pins_at_the_sides_give_the_line_between_them() {
        let (mut holes, others) = board();
        holes.extend([(5.0, 25.0, 3.0), (57.0, 25.0, 3.0)]);
        assert_eq!(mirror_axis(&holes, &others, true), Some(31.0));
        // turned over top to bottom each pin stays where it is, on the line through both
        assert_eq!(mirror_axis(&holes, &others, false), Some(25.0));
    }

    #[test]
    fn three_pins_only_turn_the_way_they_were_made_for() {
        let (mut holes, others) = board();
        holes.extend([(5.0, 25.0, 3.0), (55.0, 25.0, 3.0), (30.0, 5.0, 3.0)]);
        assert_eq!(mirror_axis(&holes, &others, true), Some(30.0));
        assert_eq!(mirror_axis(&holes, &others, false), None);
    }

    #[test]
    fn what_is_not_clearly_a_pin_gives_no_axis() {
        let (holes, others) = board();
        assert_eq!(mirror_axis(&holes, &others, true), None);
        // too small, inside the board, alone, or nothing else to hold
        let mut small = holes.clone();
        small.extend([(5.0, 25.0, 1.0), (55.0, 25.0, 1.0)]);
        assert_eq!(mirror_axis(&small, &others, true), None);
        let mut inside = holes.clone();
        inside.extend([(20.0, 25.0, 3.0), (40.0, 25.0, 3.0)]);
        assert_eq!(mirror_axis(&inside, &others, true), None);
        let mut alone = holes.clone();
        alone.push((5.0, 25.0, 3.0));
        assert_eq!(mirror_axis(&alone, &others, true), None);
        assert_eq!(
            mirror_axis(&[(5.0, 25.0, 3.0), (55.0, 25.0, 3.0)], &[], true),
            None
        );
        // two sizes that ask for two lines
        let mut two = holes;
        two.extend([(5.0, 25.0, 3.0), (55.0, 25.0, 3.0)]);
        two.extend([(32.0, 4.0, 4.0), (32.0, 46.0, 4.0)]);
        assert_eq!(mirror_axis(&two, &others, true), None);
    }
}
