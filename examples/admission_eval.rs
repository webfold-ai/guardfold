//! Measure the split-conformal admission guard on a labelled held-out set.
//!
//! The guard's promise: an input exchangeable with the calibration witnesses is admitted with
//! probability >= 1 - α. This example checks that promise on real data instead of assuming it,
//! and also reports how often out-of-distribution inputs are admitted (lower is better).
//!
//! ```sh
//! cargo run --release --example admission_eval -- witnesses.txt heldout.tsv
//! ```
//!
//! `witnesses.txt`: one calibration text per line. `heldout.tsv`: `label<TAB>text` per line, where
//! the label `small` marks in-distribution inputs (same source as the witnesses) and anything else
//! marks out-of-distribution inputs. A negative control is printed alongside: the same guard
//! calibrated on the witnesses with their order shuffled must give identical numbers (the guard is
//! order-invariant), and a guard calibrated on zero witnesses must admit nothing (fail closed).

use guardfold::guard::{Guard, Sketch};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [witness_path, heldout_path] = args.as_slice() else {
        eprintln!("usage: admission_eval <witnesses.txt> <heldout.tsv>");
        std::process::exit(2);
    };
    let witnesses: Vec<String> = std::fs::read_to_string(witness_path)
        .expect("read witnesses")
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect();
    let heldout: Vec<(String, String)> = std::fs::read_to_string(heldout_path)
        .expect("read held-out set")
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(label, text)| (label.to_string(), text.to_string()))
        .collect();
    let in_dist: Vec<Sketch> = heldout
        .iter()
        .filter(|(l, _)| l == "small")
        .map(|(_, t)| Sketch::of(t))
        .collect();
    let out_dist: Vec<Sketch> = heldout
        .iter()
        .filter(|(l, _)| l != "small")
        .map(|(_, t)| Sketch::of(t))
        .collect();
    println!(
        "witnesses={} held_out_in_distribution={} held_out_out_of_distribution={}",
        witnesses.len(),
        in_dist.len(),
        out_dist.len()
    );
    println!("alpha_milli target_coverage admitted_in_dist admitted_out_of_dist threshold");
    for alpha in [50u32, 100, 200] {
        let guard = Guard::calibrate(witnesses.iter().map(|t| Sketch::of(t)).collect(), alpha);
        let rate = |xs: &[Sketch]| {
            xs.iter().filter(|s| guard.admits(s)).count() as f64 / xs.len().max(1) as f64
        };
        println!(
            "{alpha} {:.3} {:.3} {:.3} {:.4}",
            1.0 - f64::from(alpha) / 1000.0,
            rate(&in_dist),
            rate(&out_dist),
            guard.threshold()
        );
    }
    // Negative controls.
    let mut reversed: Vec<Sketch> = witnesses.iter().map(|t| Sketch::of(t)).collect();
    reversed.reverse();
    let a = Guard::calibrate(witnesses.iter().map(|t| Sketch::of(t)).collect(), 100);
    let b = Guard::calibrate(reversed, 100);
    let same = in_dist
        .iter()
        .chain(out_dist.iter())
        .all(|s| a.admits(s) == b.admits(s));
    println!("control_order_invariant={same}");
    let empty = Guard::calibrate(Vec::new(), 100);
    let admits_any = in_dist
        .iter()
        .chain(out_dist.iter())
        .any(|s| empty.admits(s));
    println!("control_empty_guard_admits_nothing={}", !admits_any);
}
