// =============================================================================
// EH3D-BUNGARD-GUI - src/reportcmd.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! `bungard-gui --report`: the report of a job written to the terminal, with no window. The job is the drilling file (`--drill`) and the routing file (`--route`),
//! or files given without an option (a drilling file by `.ncd` or `.drl`, a routing file by `.plt`, `.hpgl` or `.hpg`); `--panel COLUMNS,ROWS` repeats the work in
//! a panel, `--lang` chooses the language, and the figures of the estimate are those of `report_defaults.cfg` over which `bungard-gui.report.cfg` next to the
//! settings file takes its place.

use std::path::{Path, PathBuf};

use eh3d_view::texts::Lang;

use crate::cli::Options;
use crate::jobs;
use crate::report::{self, Config};

/// Which of the files given without an option is a drilling file and which a routing file.
fn sort_files(o: &Options) -> (Option<PathBuf>, Option<PathBuf>) {
    let (drill, route, _) = sort_all(o);
    (drill, route)
}

/// The same, with the first of the files that is left over: a second file of a kind, or one that is neither.
fn sort_all(o: &Options) -> (Option<PathBuf>, Option<PathBuf>, Option<PathBuf>) {
    let mut left = None;
    let mut drill = o.drill.clone();
    let mut route = o.route.clone();
    for f in &o.open {
        let ext = f
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        match ext.as_str() {
            "ncd" | "drl" if drill.is_none() => drill = Some(f.clone()),
            "plt" | "hpgl" | "hpg" if route.is_none() => route = Some(f.clone()),
            _ => left = left.or_else(|| Some(f.clone())),
        }
    }
    (drill, route, left)
}

fn read(path: &Path) -> Result<String, String> {
    jobs::read_latin1(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The report of the job the options name, with the code the program leaves with when it cannot give it: 2 for a call that names no file (a wrong use of
/// the command) and 1 for a file that could not be read or is not what it says (the check of the files did not pass).
pub fn run_coded(o: &Options, cfg: &Config) -> Result<String, crate::servercmd::Failure> {
    let (drill, route, left) = sort_all(o);
    let usage = drill.is_none() && route.is_none();
    // on the command line a file that would not be read is a wrong use, never ignored
    if let Some(extra) = left.filter(|_| !usage) {
        return Err(crate::servercmd::Failure {
            code: 2,
            text: format!(
                "{}: --report does not read this file (it takes one drilling file and one routing file)",
                extra.display()
            ),
        });
    }
    run(o, cfg).map_err(|text| crate::servercmd::Failure {
        code: if usage { 2 } else { 1 },
        text,
    })
}

/// The report of the job the options name, as text. An error says what could not be read.
pub fn run(o: &Options, cfg: &Config) -> Result<String, String> {
    let (drill, route) = sort_files(o);
    if drill.is_none() && route.is_none() {
        return Err(
            "--report needs a drilling file (--drill FILE) or a routing file (--route FILE)".into(),
        );
    }
    let mut scene = eh3d_view::scene::Scene::new(jobs::DEFAULT_TABLE);
    if let Some(p) = &drill {
        let data = o
            .data
            .clone()
            .unwrap_or_else(|| eh3d_drillpro::config::find_data_dir("DRILLPRO.DCF"));
        let chosen = match o.drill_format {
            Some(chosen) => chosen,
            None => eh3d_drillpro::drill_format::load(&data).unwrap_or(None),
        };
        let file = eh3d_drillpro::ncd::parse_as(&read(p)?, chosen).map_err(|e| {
            if e.code.id() == "EH3D-FORMATS-014" {
                let lang = o.lang.unwrap_or(Lang::En);
                format!(
                    "{}: {e}. {} (--drill-format)",
                    p.display(),
                    eh3d_drillpro::drill_format::how_to_choose(lang.code())
                )
            } else {
                format!("{}: not a drilling file", p.display())
            }
        })?;
        scene.overlay(&jobs::scene_from_drill(&file, jobs::DEFAULT_TABLE, 0.0254));
    }
    if let Some(p) = &route {
        let text = read(p)?;
        if let Some(why) = jobs::unread_plot(&text) {
            return Err(format!("{}: not read whole: {why}", p.display()));
        }
        let plot = eh3d_routepro::hpgl::parse(&text);
        // a file that draws nothing is not a routing file
        if plot.paths.is_empty() {
            return Err(format!("{}: not a routing file", p.display()));
        }
        scene.overlay(&jobs::scene_from_plot(&plot, jobs::DEFAULT_TABLE));
    }
    let (columns, rows) = o.panel.unwrap_or((1, 1));
    let (columns, rows) = (columns.max(1), rows.max(1));
    let items = scene.holes.len() + scene.paths.iter().map(|p| p.points.len()).sum::<usize>();
    if crate::recovery::capped_copies(columns, rows, items) != (columns, rows) {
        return Err("--panel: too many copies for this work".to_string());
    }
    let panel = report::panel(&scene, columns, rows, cfg.panel_gap_mm);
    let r = report::build(&panel, columns * rows, cfg);
    Ok(report::text(&r, o.lang.unwrap_or(Lang::En), &[]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(args: &str) -> Options {
        Options::parse(args.split_whitespace().map(String::from)).unwrap()
    }

    fn file(name: &str, text: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("eh3d-report-{}-{name}", std::process::id()));
        std::fs::write(&p, text).unwrap();
        p
    }

    #[test]
    fn the_files_are_told_apart_by_their_extension() {
        let o = options("a.NCD b.plt c.zip --route r.hpgl");
        assert_eq!(
            sort_files(&o),
            (Some(PathBuf::from("a.NCD")), Some(PathBuf::from("r.hpgl")))
        );
        assert_eq!(sort_files(&options("")), (None, None));
    }

    #[test]
    fn without_a_file_the_report_says_what_it_needs() {
        let e = run(&options("--report"), &Config::defaults()).unwrap_err();
        assert!(e.contains("--drill"), "{e}");
    }

    #[test]
    fn a_call_with_no_file_leaves_with_2_and_a_file_that_cannot_be_read_with_1() {
        let e = run_coded(&options("--report"), &Config::defaults()).unwrap_err();
        assert_eq!(e.code, 2, "{}", e.text);
        let o = options("--report --drill /no/such/folder/a.ncd");
        let e = run_coded(&o, &Config::defaults()).unwrap_err();
        assert_eq!(e.code, 1, "{}", e.text);
        assert!(e.text.contains("a.ncd"), "{}", e.text);
    }

    #[test]
    fn a_file_the_report_would_not_read_leaves_with_2() {
        for args in [
            "--report a.ncd b.ncd",
            "--report a.ncd c.zip",
            "--report --drill a.ncd x.drl",
        ] {
            let e = run_coded(&options(args), &Config::defaults()).unwrap_err();
            assert_eq!(e.code, 2, "{args}: {}", e.text);
            assert!(e.text.contains("does not read"), "{args}: {}", e.text);
        }
    }

    #[test]
    fn a_one_shot_mode_refuses_what_it_does_not_read() {
        let parse = |s: &str| Options::parse(s.split_whitespace().map(String::from));
        for args in [
            "--version a.ncd",
            "--version --report",
            "--server-status --lang es",
            "--server-status a.ncd",
            "--machines --drill a.ncd",
            "--machines --report",
            "--report --theme windows-classic --drill a.ncd",
            "--report --zip job.zip",
            "--report --connection m.cfg --drill a.ncd",
        ] {
            assert!(parse(args).is_err(), "{args}");
        }
        for args in [
            "-V",
            "--version --help",
            "--server-status --machines --connection m.cfg",
            "--report a.ncd b.plt --panel 2,3 --lang de --data d",
            "--help --theme windows-classic",
        ] {
            assert!(parse(args).is_ok(), "{args}");
        }
    }

    #[test]
    fn a_text_that_is_not_a_plot_is_not_reported_as_read() {
        let plt = file("words.plt", "these are words, not a plot\n");
        let o = Options {
            report: true,
            route: Some(plt.clone()),
            ..Default::default()
        };
        let e = run(&o, &Config::defaults()).unwrap_err();
        assert!(e.contains("words.plt"), "{e}");
        let _ = std::fs::remove_file(&plt);
    }

    #[test]
    fn a_missing_file_is_named() {
        let o = options("--report --drill /no/such/folder/a.ncd");
        let e = run(&o, &Config::defaults()).unwrap_err();
        assert!(e.contains("a.ncd"), "{e}");
    }

    #[test]
    fn a_drilling_and_a_routing_file_give_their_counts_and_a_panel_multiplies_them() {
        let ncd = file(
            "a.ncd",
            "M48\n;FILE_FORMAT=3:3\nINCH,TZ\n%\nT10\nX1000Y1000\nX2000Y1000\nT30\nX100Y100\nM30\n",
        );
        let plt = file("a.plt", "IN;SP1;PU0,0;PD400,0,400,800;");
        let one = Options {
            report: true,
            drill: Some(ncd.clone()),
            route: Some(plt.clone()),
            ..Default::default()
        };
        let text = run(&one, &Config::defaults()).unwrap();
        assert!(text.contains("Pieces: 1"), "{text}");
        assert!(text.contains("Holes: 3 (3 per piece)"), "{text}");
        assert!(text.contains("Paths: 1"), "{text}");
        assert!(text.contains("T10  1.00 mm  x2"), "{text}");
        assert!(text.contains("Routed length: 30.0 mm"), "{text}");
        let four = Options {
            panel: Some((2, 2)),
            lang: Some(Lang::Es),
            ..one
        };
        let text = run(&four, &Config::defaults()).unwrap();
        assert!(text.contains("Piezas: 4"), "{text}");
        assert!(text.contains("Agujeros: 12 (3 por pieza)"), "{text}");
        assert!(text.contains("Longitud fresada: 120.0 mm"), "{text}");
        let _ = std::fs::remove_file(ncd);
        let _ = std::fs::remove_file(plt);
    }
}
