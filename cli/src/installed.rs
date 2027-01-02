//! Which items a project has, and whether each file is still the registry's.

use std::collections::{BTreeMap, BTreeSet};

use crate::install;
use crate::project::Project;
use crate::registries::Registries;
use crate::registry::{Item, ItemFile};
use crate::tailwind;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    Missing,
    Current,
    /// A version that ndekoui published before.
    Old,
    /// Changed by a person, and the registry has nothing newer.
    Edited,
    /// Differs from each version that is known.
    Changed,
}

/// An item of the project.
pub struct Copy {
    /// The name that finds the item, such as `button` or `@acme/card`.
    pub written: String,
    /// Without the content of its files when it comes from the index.
    pub item: Item,
    states: BTreeMap<String, State>,
}

impl Copy {
    pub fn has(&self, wanted: State, accepts: impl Fn(&str) -> bool) -> bool {
        self.targets(wanted).any(accepts)
    }

    pub fn targets(&self, wanted: State) -> impl Iterator<Item = &str> {
        let states = self.states.iter();
        let found = states.filter(move |(_, state)| **state == wanted);
        found.map(|(target, _)| target.as_str())
    }
}

/// The items named, or each item of the chosen registry that the project has.
pub fn find(
    project: &Project,
    registries: &mut Registries,
    given: Option<&str>,
    names: &[String],
) -> Result<Vec<Copy>, String> {
    let is_named = !names.is_empty();
    let mut copies = Vec::new();
    if is_named {
        for name in names {
            let item = registries.item(name)?;
            let copy = copy_of(project, registries, given, name.clone(), item)?;
            let is_there = copy.states.values().any(|state| *state != State::Missing);
            if !is_there {
                return Err(format!(
                    "`{name}` has no file in the project. `ndekoui add {name}` adds it."
                ));
            }
            copies.push(copy);
        }
        return Ok(copies);
    }
    for item in registries.index_items()? {
        let name = item.name.clone();
        copies.push(copy_of(project, registries, given, name, item)?);
    }
    Ok(only_installed(copies))
}

/// Where each file goes in the project, and its state. The files of the items take that place.
pub fn states(
    project: &Project,
    registries: &mut Registries,
    given: Option<&str>,
    items: &mut [Item],
) -> Result<BTreeMap<String, State>, String> {
    let mut states = BTreeMap::new();
    for item in items {
        let is_own = item.origin.is_none();
        let targets: Vec<String> = item.files.iter().map(|file| file.target.clone()).collect();
        let has_theme = item.files.iter().any(tailwind::is_theme_file);
        // Without a Tailwind input the project has no theme yet. `style` says so when one is needed.
        if has_theme && let Ok(input) = tailwind::find(project, given) {
            tailwind::place_beside(&input, item);
        }
        for (target, file) in targets.iter().zip(&item.files) {
            let mut older = None;
            if is_own {
                older = registries.own_history()?;
            }
            let hashes = older.map(|history| history.get(target));
            let state = state_of(project, file, hashes)?;
            states.insert(file.target.clone(), state);
        }
    }
    Ok(states)
}

fn copy_of(
    project: &Project,
    registries: &mut Registries,
    given: Option<&str>,
    written: String,
    item: Item,
) -> Result<Copy, String> {
    let mut items = [item];
    let states = states(project, registries, given, &mut items)?;
    let [item] = items;
    Ok(Copy {
        written,
        item,
        states,
    })
}

/// `older` is None when the registry does not say what it published before.
fn state_of(
    project: &Project,
    file: &ItemFile,
    older: Option<Option<&BTreeSet<String>>>,
) -> Result<State, String> {
    install::check_target(&file.path, &file.target)?;
    let path = project.root.join(&file.target);
    let Some(text) = install::read_text(&path, &file.target)? else {
        return Ok(State::Missing);
    };
    let hash = install::sha256_hex(text.as_bytes());
    if hash == file.sha256 {
        return Ok(State::Current);
    }
    Ok(match older {
        None => State::Changed,
        Some(None) => State::Edited,
        Some(Some(hashes)) if hashes.contains(&hash) => State::Old,
        Some(Some(_)) => State::Changed,
    })
}

/// Several items share a file, so a shared file alone does not say which of them the project has.
fn only_installed(copies: Vec<Copy>) -> Vec<Copy> {
    let mut owners: BTreeMap<String, usize> = BTreeMap::new();
    for target in copies.iter().flat_map(|copy| copy.states.keys()) {
        *owners.entry(target.clone()).or_default() += 1;
    }
    let mut installed = BTreeSet::new();
    let mut covered = BTreeSet::new();
    for copy in &copies {
        let has_own_file = copy
            .states
            .iter()
            .any(|(target, state)| *state != State::Missing && owners[target] == 1);
        if has_own_file {
            installed.insert(copy.written.clone());
            covered.extend(copy.states.keys().cloned());
        }
    }
    for copy in &copies {
        let has_files = !copy.states.is_empty();
        let is_complete = !copy.has(State::Missing, |_| true);
        let is_covered = copy.states.keys().all(|target| covered.contains(target));
        if has_files && is_complete && !is_covered {
            installed.insert(copy.written.clone());
        }
    }
    copies
        .into_iter()
        .filter(|copy| installed.contains(&copy.written))
        .collect()
}
