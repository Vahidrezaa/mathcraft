//! اوراکل Octave 9.4 برای حدود/تیک خودکار محور — تسک ۵۹.
//!
//! `data/octave_oracle_rng.txt` خروجی واقعی Octave (FLTK، Xvfb) برای
//! ۱۱۸۶ بازهٔ داده است: هر ردیف
//! `Y <min> <max> -> lim [a b] tick [t ...]`. پورت Rust باید هر ردیف را
//! (با نسبت ۱e-۹) بازتولید کند — الگوریتم دوگذرهٔ `ticks.rs`.

use mc_plot::ticks::auto_scale;

const ORACLE: &str = include_str!("data/octave_oracle_rng.txt");

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-12)
}

#[test]
fn rust_tickaligned_matches_octave_oracle() {
    let mut total = 0usize;
    let mut ok = 0usize;
    let mut failures: Vec<String> = Vec::new();
    for raw in ORACLE.lines() {
        let line = raw.trim();
        if !line.starts_with('Y') {
            continue;
        }
        total += 1;
        let (head, rest) = line.split_once("-> lim [").expect(line);
        let (lims_s, ticks_s) = rest.split_once("] tick [").expect(line);
        let mut parts = head.split_whitespace();
        let axis = parts.next().unwrap();
        let mut nums = parts.map(|p| p.parse::<f64>().unwrap());
        let (a, b) = (nums.next().unwrap(), nums.next().unwrap());
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        let exp_lims: Vec<f64> = lims_s
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        let exp_ticks: Vec<f64> = ticks_s
            .trim_end_matches(']')
            .split_whitespace()
            .map(|v| v.parse().unwrap())
            .collect();
        let got = auto_scale(a, b, false);
        let good = got.limits.len() == 2
            && close(got.limits[0], exp_lims[0])
            && close(got.limits[1], exp_lims[1])
            && got.major.len() == exp_ticks.len()
            && got
                .major
                .iter()
                .zip(&exp_ticks)
                .all(|(t, e)| close(t.position, *e));
        if good {
            ok += 1;
        } else if failures.len() < 10 {
            failures.push(format!(
                "{axis} [{a}, {b}]: expected {exp_lims:?} {exp_ticks:?}\n   got {:?} {:?}",
                got.limits,
                got.major.iter().map(|t| t.position).collect::<Vec<_>>()
            ));
        }
    }
    assert!(total >= 1186, "fixture rows: {total}");
    assert_eq!(ok, total, "matched {ok}/{total}\n{}", failures.join("\n"));
}
