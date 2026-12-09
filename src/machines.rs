// =============================================================================
// EH3D-BUNGARD-GUI - src/machines.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The machines the interface knows: the size of the work area, the size of the whole machine and the places of the tool changer, as the
//! maker publishes them. The view of the machine is built from them, so a bigger table in the configuration shows a bigger machine.
//!
//! The machine is told by the table of the configuration: the smallest machine whose work area holds it. The sizes of the whole machine
//! are the published ones (length x width x height); which of the two flat sizes runs along the rails is taken from the photographs and
//! is not confirmed.

use eh3d_bungard_formats::config::RackEnds;
use eh3d_view::scene::Table;

/// The family a machine belongs to; the XL and the Premium have their own control unit, which this program does not drive yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    Ccd,
    Ccd2,
    /// The CCD/2 with the economy spindle and the semi-automatic change of 99 tools.
    Ccd2Eco,
    /// The CCD/2 ATC with the finer step and the faster feed.
    Ccd2Precision,
    CcdXl,
    CcdPremium,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Profile {
    pub family: Family,
    pub name: &'static str,
    /// The work area in mm: X along the rails, Y along the gantry, Z the travel of the spindle.
    pub work_mm: (f64, f64, f64),
    /// The whole machine in mm: along the rails, across them, and the height.
    pub overall_mm: (f64, f64, f64),
    pub weight_kg: f64,
    /// The places of the tool changer of the model that has one (the standard one has 15 and the test pin).
    pub tool_places: u8,
    /// The ways the model changes the tools: the CCD and CCD/2 are sold with both, the ECO by hand (semi-automatic) and the Precision only with the changer.
    pub changes: &'static [ToolChange],
    /// What the maker publishes of the spindle, the feed and the step; `None` when it does not say.
    pub spindle_rpm: Option<(u32, u32)>,
    pub max_feed_mm_min: Option<u32>,
    pub step_um: Option<f64>,
}

const BOTH: &[ToolChange] = &[ToolChange::Manual, ToolChange::Automatic];

pub const PROFILES: [Profile; 6] = [
    Profile {
        family: Family::Ccd2,
        name: "CCD/2",
        work_mm: (325.0, 270.0, 38.0),
        overall_mm: (700.0, 550.0, 300.0),
        weight_kg: 30.0,
        tool_places: 15,
        changes: BOTH,
        spindle_rpm: Some((5_000, 63_000)),
        max_feed_mm_min: Some(9_000),
        step_um: Some(3.175),
    },
    Profile {
        family: Family::Ccd,
        name: "CCD",
        work_mm: (495.0, 325.0, 38.0),
        overall_mm: (800.0, 700.0, 300.0),
        weight_kg: 35.0,
        tool_places: 15,
        changes: BOTH,
        spindle_rpm: Some((5_000, 63_000)),
        max_feed_mm_min: Some(9_000),
        step_um: Some(3.175),
    },
    Profile {
        family: Family::CcdPremium,
        name: "CCD Premium",
        work_mm: (500.0, 400.0, 64.0),
        overall_mm: (950.0, 800.0, 600.0),
        weight_kg: 80.0,
        tool_places: 30,
        changes: BOTH,
        spindle_rpm: None,
        max_feed_mm_min: None,
        step_um: None,
    },
    Profile {
        family: Family::CcdXl,
        name: "CCD XL",
        work_mm: (600.0, 500.0, 38.0),
        overall_mm: (950.0, 950.0, 300.0),
        weight_kg: 49.0,
        tool_places: 25,
        changes: BOTH,
        spindle_rpm: None,
        max_feed_mm_min: None,
        step_um: None,
    },
    Profile {
        family: Family::Ccd2Eco,
        name: "CCD/2 ECO",
        work_mm: (325.0, 270.0, 38.0),
        overall_mm: (700.0, 550.0, 300.0),
        weight_kg: 30.0,
        tool_places: 0,
        changes: &[ToolChange::Manual],
        spindle_rpm: Some((5_000, 35_000)),
        max_feed_mm_min: None,
        step_um: None,
    },
    Profile {
        family: Family::Ccd2Precision,
        name: "CCD/2 Precision",
        work_mm: (325.0, 270.0, 38.0),
        overall_mm: (700.0, 550.0, 300.0),
        weight_kg: 30.0,
        tool_places: 15,
        changes: &[ToolChange::Automatic],
        spindle_rpm: Some((5_000, 63_000)),
        max_feed_mm_min: Some(7_000),
        step_um: Some(0.79),
    },
];

/// How the tools are changed: by the operator (the MTC models) or by the machine from its rack (the ATC models).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolChange {
    Manual,
    Automatic,
}

/// A model of the machine as it is sold: a machine of the family with the tool change by hand or by the changer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Model {
    pub profile: usize,
    pub change: ToolChange,
}

/// Every model: each machine as the MTC (manual change) and as the ATC (changer with its rack) when it is sold so; the ECO has the manual change only and the Precision the changer only.
pub fn models() -> Vec<Model> {
    PROFILES
        .iter()
        .enumerate()
        .flat_map(|(profile, p)| {
            p.changes
                .iter()
                .map(move |&change| Model { profile, change })
        })
        .collect()
}

impl Model {
    pub fn profile(&self) -> &'static Profile {
        &PROFILES[self.profile.min(PROFILES.len() - 1)]
    }

    /// The name of the model: the machine and how it changes the tools (`CCD MTC`, `CCD/2 ATC`).
    pub fn name(&self) -> String {
        format!(
            "{} {}",
            self.profile().name,
            match self.change {
                ToolChange::Manual => "MTC",
                ToolChange::Automatic => "ATC",
            }
        )
    }

    /// The places of the rack: none on the models with the manual change.
    pub fn rack_places(&self) -> u8 {
        match self.change {
            ToolChange::Manual => 0,
            ToolChange::Automatic => self.profile().tool_places,
        }
    }

    /// The model of a name (`CCD MTC`); `None` when there is none.
    pub fn from_name(name: &str) -> Option<usize> {
        models().iter().position(|m| m.name() == name.trim())
    }

    /// The model that a table is most like, with the manual change.
    pub fn for_table(table: &Table) -> usize {
        let p = for_table(table);
        models()
            .iter()
            .position(|m| m.profile().name == p.name && m.change == ToolChange::Manual)
            .unwrap_or(0)
    }
}

/// The machine for a table: the one whose published work area is the most like it. The published sizes are where the machines start;
/// the usable area is whatever the configuration says, and a machine often has a couple of centimetres more in X and Y, so a table a
/// little bigger (or smaller) than the published one stays on the same machine.
pub fn for_table(table: &Table) -> &'static Profile {
    let distance = |p: &Profile| {
        (table.width_mm / p.work_mm.0).ln().abs() + (table.depth_mm / p.work_mm.1).ln().abs()
    };
    PROFILES
        .iter()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .unwrap_or(&PROFILES[0])
}

impl Profile {
    pub fn work_mm_xy(&self) -> (f64, f64) {
        (self.work_mm.0, self.work_mm.1)
    }

    /// The plate of the table is bigger than the work area: what is left on each side along and across the rails for a usable area of
    /// `usable` mm (the published one, or the bigger one the configuration says), so that the machine is as big as published (80 mm of
    /// rails and 200 mm of gantry and motor are taken from the whole size). The frame grows with a usable area bigger than the published.
    pub fn plate_margins(&self, usable: (f64, f64)) -> (f64, f64) {
        let wx = usable.0.max(self.work_mm.0);
        let wy = usable.1.max(self.work_mm.1);
        (
            ((self.overall_mm.0 - 80.0 - wx) / 2.0).max(20.0),
            ((self.overall_mm.1 - 200.0 - wy) / 2.0).max(20.0),
        )
    }
}

impl Profile {
    /// Where the bar of the tool changer is when the machine file does not say: the first and the last tool of the bar along the short
    /// edge of the table at the loader's side, 40 mm past the work area, the places 20 mm apart as far as the edge allows, and the depth
    /// of the grip a little above the bottom of the travel of Z. They are where the drawing starts, not what the maker publishes: the
    /// real places are set in the window of the bar.
    pub fn default_bar(&self) -> RackEnds {
        let n = self.tool_places.max(1) as usize;
        let pitch = (20.0f64).min((self.work_mm.1 - 40.0) / (n as f64 + 1.0));
        let x = self.work_mm.0 + 40.0;
        let z = (self.work_mm.2 - 0.6).max(0.0);
        ((x, 20.0 + pitch, z), (x, 20.0 + pitch * n as f64, z), n)
    }
}

/// The plan view fitted so that a rectangle past the edge of the table (the bar of the changer) is in view as well as the table: the
/// bounds in mm of what has to be seen and the room in pixels to leave at each side.
pub fn fit_plan(
    table: &Table,
    bounds: (f64, f64, f64, f64),
    size: (f64, f64),
    room: (f64, f64, f64, f64),
) -> eh3d_view::scene::View2D {
    let x0 = bounds.0.min(0.0);
    let y0 = bounds.1.min(0.0);
    let x1 = bounds.2.max(table.width_mm);
    let y1 = bounds.3.max(table.depth_mm);
    let sx = (size.0 - room.0 - room.1) / (x1 - x0).max(1.0);
    let sy = (size.1 - room.2 - room.3) / (y1 - y0).max(1.0);
    let scale = sx.min(sy).max(f64::MIN_POSITIVE);
    // the top of what is seen is y1 (the screen goes down as Y goes down), and the table's top edge is at table.depth_mm
    let free_x = size.0 - room.0 - room.1 - (x1 - x0) * scale;
    let free_y = size.1 - room.2 - room.3 - (y1 - y0) * scale;
    eh3d_view::scene::View2D {
        scale,
        origin: (
            room.0 + free_x / 2.0 - x0 * scale,
            room.2 + free_y / 2.0 + (y1 - table.depth_mm) * scale,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_bar_of_each_model_is_inside_what_the_machine_reaches_and_in_a_line() {
        for p in PROFILES.iter().filter(|p| p.tool_places > 0) {
            let (first, last, n) = p.default_bar();
            assert_eq!(n, p.tool_places as usize);
            assert!(
                first.0 > p.work_mm.0,
                "the bar is past the work area: {}",
                p.name
            );
            assert_eq!(first.0, last.0);
            assert!(last.1 > first.1 && last.1 <= p.work_mm.1, "{}", p.name);
            assert!(first.2 <= p.work_mm.2);
            // the places on each side of the bar (the test tool and the break detector) stay on the table too
            let pitch = (last.1 - first.1) / (n as f64 - 1.0);
            assert!(
                first.1 - pitch >= 0.0 && last.1 + pitch <= p.work_mm.1 + 1e-9,
                "{}",
                p.name
            );
        }
    }

    #[test]
    fn the_fitted_plan_shows_the_table_and_the_bar_past_its_edge() {
        let table = Table::new(325.0, 270.0);
        let v = fit_plan(
            &table,
            (0.0, 0.0, 400.0, 270.0),
            (800.0, 600.0),
            (10.0, 90.0, 10.0, 10.0),
        );
        let (x0, y0) = v.to_screen(&table, 0.0, 270.0);
        let (x1, y1) = v.to_screen(&table, 400.0, 0.0);
        assert!(x0 >= 10.0 - 1e-6 && x1 <= 800.0 - 90.0 + 1e-6, "{x0} {x1}");
        assert!(y0 >= 10.0 - 1e-6 && y1 <= 590.0 + 1e-6, "{y0} {y1}");
        // without anything past the table it is the table that is fitted
        let plain = fit_plan(
            &table,
            (0.0, 0.0, 0.0, 0.0),
            (800.0, 600.0),
            (10.0, 10.0, 10.0, 10.0),
        );
        let a = plain.to_screen(&table, 325.0, 0.0);
        assert!(a.0 <= 790.0 + 1e-6 && a.1 <= 590.0 + 1e-6);
        // a bar above the table also fits
        let v = fit_plan(
            &table,
            (0.0, 0.0, 400.0, 330.0),
            (800.0, 600.0),
            (10.0, 10.0, 10.0, 10.0),
        );
        let top = v.to_screen(&table, 0.0, 330.0);
        assert!(top.1 >= 10.0 - 1e-6);
    }

    #[test]
    fn every_machine_is_a_model_with_the_manual_and_with_the_automatic_change() {
        let all = models();
        assert_eq!(
            all.len(),
            PROFILES.iter().map(|p| p.changes.len()).sum::<usize>()
        );
        for m in &all {
            assert_eq!(
                Model::from_name(&m.name()),
                models().iter().position(|x| x == m)
            );
            assert_eq!(m.rack_places() > 0, m.change == ToolChange::Automatic);
        }
        assert_eq!(
            all[Model::for_table(&Table::new(495.0, 325.0))].name(),
            "CCD MTC"
        );
        assert_eq!(
            Model::from_name("CCD/2 ATC").map(|i| all[i].rack_places()),
            Some(15)
        );
        assert_eq!(Model::from_name("nothing"), None);
    }

    #[test]
    fn the_eco_and_the_precision_are_the_models_the_maker_sells_with_their_numbers() {
        let all = models();
        let eco = all[Model::from_name("CCD/2 ECO MTC").expect("the ECO as a manual model")];
        assert_eq!(eco.profile().spindle_rpm, Some((5_000, 35_000)));
        assert_eq!(eco.rack_places(), 0);
        assert!(Model::from_name("CCD/2 ECO ATC").is_none());
        let precision = all[Model::from_name("CCD/2 Precision ATC").expect("the Precision")];
        assert_eq!(precision.profile().max_feed_mm_min, Some(7_000));
        assert_eq!(precision.profile().step_um, Some(0.79));
        assert_eq!(precision.rack_places(), 15);
        assert!(Model::from_name("CCD/2 Precision MTC").is_none());
        // they share the table of the CCD/2, which stays the machine a table of that size is told as
        assert_eq!(for_table(&Table::new(325.0, 270.0)).name, "CCD/2");
    }

    #[test]
    fn the_machine_is_the_one_the_table_is_most_like() {
        assert_eq!(for_table(&Table::new(495.0, 325.0)).name, "CCD");
        assert_eq!(for_table(&Table::new(325.0, 270.0)).name, "CCD/2");
        assert_eq!(for_table(&Table::new(500.0, 400.0)).name, "CCD Premium");
        assert_eq!(for_table(&Table::new(600.0, 500.0)).name, "CCD XL");
        // a couple of centimetres more or less, as a real machine often has, stays on the same machine
        assert_eq!(for_table(&Table::new(520.0, 345.0)).name, "CCD");
        assert_eq!(for_table(&Table::new(470.0, 305.0)).name, "CCD");
        assert_eq!(for_table(&Table::new(345.0, 290.0)).name, "CCD/2");
        assert_eq!(for_table(&Table::new(300.0, 250.0)).name, "CCD/2");
        // nothing like any: the nearest
        assert_eq!(for_table(&Table::new(900.0, 900.0)).name, "CCD XL");
    }

    #[test]
    fn the_published_sizes_are_there() {
        let ccd = for_table(&Table::new(495.0, 325.0));
        assert_eq!(ccd.work_mm, (495.0, 325.0, 38.0));
        assert_eq!(ccd.overall_mm, (800.0, 700.0, 300.0));
        assert_eq!(ccd.weight_kg, 35.0);
        let two = for_table(&Table::new(325.0, 270.0));
        assert_eq!(two.overall_mm, (700.0, 550.0, 300.0));
        assert_eq!(two.weight_kg, 30.0);
    }

    #[test]
    fn the_plate_leaves_room_and_grows_with_the_usable_area() {
        for p in PROFILES {
            let (mx, my) = p.plate_margins(p.work_mm_xy());
            assert!(mx >= 20.0 && my >= 20.0, "{}", p.name);
            assert!(
                p.work_mm.0 + 2.0 * mx + 80.0 <= p.overall_mm.0 + 40.0,
                "{}",
                p.name
            );
        }
        let ccd = for_table(&Table::new(495.0, 325.0));
        let (m0, _) = ccd.plate_margins((495.0, 325.0));
        let (m1, _) = ccd.plate_margins((535.0, 325.0));
        // 4 cm more usable leave 2 cm less on each side
        assert!((m0 - m1 - 20.0).abs() < 1e-9);
        // a smaller usable area does not change the plate
        assert_eq!(
            ccd.plate_margins((400.0, 300.0)),
            ccd.plate_margins((495.0, 325.0))
        );
    }
}
