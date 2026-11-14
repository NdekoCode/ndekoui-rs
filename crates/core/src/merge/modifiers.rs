//! Orders the variants of a class as tailwind-merge's `sortModifiers` does,
//! so `hover:focus:` and `focus:hover:` count as the same variants.

use std::cmp::Ordering;
use std::collections::HashSet;

/// Sorts each run of ordinary variants. An arbitrary variant such as
/// `[&>svg]` and an order-sensitive one such as `before` keep their place,
/// with each run on its side of them.
pub fn sort<'a>(modifiers: &[&'a str], order_sensitive: &HashSet<&'static str>) -> Vec<&'a str> {
    let mut sorted = Vec::with_capacity(modifiers.len());
    let mut run = Vec::new();
    for &modifier in modifiers {
        let is_arbitrary = modifier.starts_with('[');
        let is_order_sensitive = order_sensitive.contains(modifier);
        let keeps_place = is_arbitrary || is_order_sensitive;
        if keeps_place {
            flush(&mut run, &mut sorted);
            sorted.push(modifier);
        } else {
            run.push(modifier);
        }
    }
    flush(&mut run, &mut sorted);
    sorted
}

fn flush<'a>(run: &mut Vec<&'a str>, sorted: &mut Vec<&'a str>) {
    run.sort_by(|left, right| compare_utf16(left, right));
    sorted.append(run);
}

/// JavaScript sorts strings by their UTF-16 code units.
fn compare_utf16(left: &str, right: &str) -> Ordering {
    let left_units = left.encode_utf16();
    let right_units = right.encode_utf16();
    left_units.cmp(right_units)
}
