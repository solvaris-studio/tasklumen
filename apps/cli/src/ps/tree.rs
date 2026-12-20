//! Each process below the one that started it.

use super::{Line, Use};
use std::collections::HashMap;

/// Every line once. What comes first uses the most of `what` together with everything below it; lines
/// that use the same stay in their order.
pub(super) fn of(lines: Vec<Line>, what: Use) -> Vec<Line> {
    let pids = lines.iter().enumerate();
    let places: HashMap<u32, usize> = pids
        .flat_map(|(place, line)| line.pids.iter().map(move |pid| (*pid, place)))
        .collect();
    let above: Vec<Option<usize>> = lines
        .iter()
        .map(|line| places.get(&line.parent?).copied())
        .collect();

    let mut used: Vec<f64> = vec![0.; lines.len()];
    let mut below: Vec<Vec<usize>> = vec![Vec::new(); lines.len()];
    for (place, line) in lines.iter().enumerate() {
        let own = line.of(what).value.unwrap_or(0.);
        let all = std::iter::successors(Some(place), |place| above[*place]);
        // Two processes that name each other would make this endless.
        for place in all.take(lines.len()) {
            used[place] += own;
        }
        if let Some(parent) = above[place] {
            below[parent].push(place);
        }
    }
    let by_use = |a: &usize, b: &usize| used[*b].total_cmp(&used[*a]);
    for places in &mut below {
        places.sort_by(by_use);
    }
    let mut first: Vec<usize> = (0..lines.len())
        .filter(|place| above[*place].is_none())
        .collect();
    first.sort_by(by_use);

    let mut lines: Vec<Option<Line>> = lines.into_iter().map(Some).collect();
    let mut tree = Vec::with_capacity(lines.len());
    // Whoever is not below a first one is one of those who name each other.
    for place in first.into_iter().chain(0..lines.len()) {
        let mut next = vec![(place, 0)];
        while let Some((place, depth)) = next.pop() {
            let Some(line) = lines[place].take() else {
                continue;
            };
            tree.push(Line { depth, ..line });
            next.extend(below[place].iter().rev().map(|place| (*place, depth + 1)));
        }
    }
    tree
}
