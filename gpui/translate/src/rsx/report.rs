//! What came out, what stopped and why.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::write::LEFT_OUT_NOTE;

#[derive(Default)]
pub struct Report {
    /// Every item, with the reasons that stop it.
    pub items: BTreeMap<String, BTreeSet<String>>,
    pub misses: BTreeMap<String, usize>,
    pub files: usize,
}

const SHOWN: usize = 60;

/// `format not followed: ..` stops for one reason, whatever the format is.
fn family_of(reason: &str) -> String {
    let start = reason.split(": ").next().unwrap_or(reason);
    start.to_string()
}

const PLACE: &str = " @ ";

/// A reason with the item it was met in.
pub fn placed(reason: &str, id: &str) -> String {
    format!("{reason}{PLACE}{id}")
}

/// The reason, and the module it was met in.
fn split(reason: &str) -> (&str, &str) {
    let Some((reason, id)) = reason.rsplit_once(PLACE) else {
        return (reason, "");
    };
    let module = id.rsplit_once("::").map_or(id, |(module, _)| module);
    (reason, module)
}

fn count<'a>(
    met: &BTreeSet<&'a str>,
    blocked: &mut HashMap<&'a str, usize>,
    alone: &mut HashMap<&'a str, usize>,
) {
    for reason in met {
        *blocked.entry(reason).or_default() += 1;
        if met.len() == 1 {
            *alone.entry(reason).or_default() += 1;
        }
    }
}

fn print_ranked(title: &str, blocked: &HashMap<&str, usize>, alone: &HashMap<&str, usize>) {
    println!("| items blocked | by this alone | {title} |");
    println!("|---|---|---|");
    let mut ranked: Vec<_> = blocked.iter().collect();
    ranked.sort_by_key(|(reason, count)| (std::cmp::Reverse(**count), **reason));
    for (reason, count) in ranked.iter().take(SHOWN) {
        let alone = alone.get(*reason).copied().unwrap_or(0);
        println!("| {count} | {alone} | {reason} |");
    }
}

fn print_counted(title: &str, mut counted: Vec<(&String, &usize)>) {
    if counted.is_empty() {
        return;
    }
    println!();
    println!("| uses | {title} |");
    println!("|---|---|");
    counted.sort_by_key(|(name, count)| (std::cmp::Reverse(**count), *name));
    for (name, count) in counted.iter().take(SHOWN) {
        let name = name.trim_start_matches(LEFT_OUT_NOTE);
        println!("| {count} | {name} |");
    }
}

impl Report {
    pub fn print(&self, is_detailed: bool) {
        let total = self.items.len();
        let stopped: Vec<_> = self
            .items
            .iter()
            .filter(|(_, reasons)| !reasons.is_empty())
            .collect();
        let done = total - stopped.len();
        if is_detailed {
            for (item, reasons) in &stopped {
                println!("{item}");
                for reason in *reasons {
                    println!("    {reason}");
                }
            }
        }
        let mut blocked: HashMap<&str, usize> = HashMap::new();
        let mut alone: HashMap<&str, usize> = HashMap::new();
        let mut families: HashMap<String, HashSet<&str>> = HashMap::new();
        let mut places: HashMap<&str, usize> = HashMap::new();
        let mut alone_places: HashMap<&str, usize> = HashMap::new();
        for (item, reasons) in &stopped {
            let split = reasons.iter().map(|reason| split(reason));
            let (reasons, modules): (BTreeSet<&str>, BTreeSet<&str>) = split.unzip();
            count(&reasons, &mut blocked, &mut alone);
            count(&modules, &mut places, &mut alone_places);
            for reason in reasons {
                families.entry(family_of(reason)).or_default().insert(item);
            }
        }
        print_ranked("reason", &blocked, &alone);
        println!();
        print_ranked("file that stops", &places, &alone_places);
        println!();
        println!("| items blocked | kind of stop |");
        println!("|---|---|");
        let mut ranked: Vec<_> = families
            .into_iter()
            .map(|(family, items)| (items.len(), family))
            .collect();
        ranked.sort_by(|first, second| second.cmp(first));
        for (count, family) in ranked.iter().take(SHOWN) {
            println!("| {count} | {family} |");
        }
        let (left_out, misses): (Vec<_>, Vec<_>) = self
            .misses
            .iter()
            .partition(|(name, _)| name.starts_with(LEFT_OUT_NOTE));
        print_counted("builder the twin does not have", misses);
        print_counted("class left out of the look", left_out);
        let share = 100.0 * done as f64 / total.max(1) as f64;
        println!();
        println!(
            "{done} of {total} items done ({share:.1} %), {} files",
            self.files
        );
    }
}
