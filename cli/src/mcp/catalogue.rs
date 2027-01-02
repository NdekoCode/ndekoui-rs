use rmcp::schemars::{self, JsonSchema};
use serde::{Deserialize, Serialize};

use crate::flavour::Flavour;
use crate::registry::{Index, IndexEntry, OWN_INDEX_NAME};

const FALLBACK_CATEGORY: &str = "other";

// NOTE: a doc comment here would become the description of every `kind` argument.
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
#[schemars(inline)]
pub enum ItemKind {
    Primitive,
    Component,
    Block,
    Template,
    Motion,
    Lib,
}

pub struct Family {
    pub name: &'static str,
    pub slugs: &'static [&'static str],
}

pub const FAMILIES: &[Family] = &[
    Family {
        name: "AI",
        slugs: &[
            "prompt",
            "answer",
            "agent",
            "run",
            "review",
            "voice",
            "ai-studio",
            "assistant",
        ],
    },
    Family {
        name: "Accounts",
        slugs: &["auth-kit", "user-menu", "workspace-switcher"],
    },
    Family {
        name: "Finance",
        slugs: &["trading", "crypto", "payment"],
    },
    Family {
        name: "Media",
        slugs: &["audio-player", "video-player", "carousel"],
    },
    Family {
        name: "Create",
        slugs: &[
            "emoji-picker",
            "notes",
            "editor",
            "color-picker",
            "avatar-generator",
            "signature",
        ],
    },
    Family {
        name: "Planning and layout",
        slugs: &[
            "data-grid",
            "query-builder",
            "kanban",
            "gantt",
            "sortable",
            "resizable",
        ],
    },
    Family {
        name: "Actions",
        slugs: &["button", "dropdown"],
    },
    Family {
        name: "Forms",
        slugs: &[
            "input",
            "textarea",
            "select",
            "checkbox",
            "radio",
            "switch",
            "slider",
            "calendar-date-picker",
            "file-upload",
            "image-cropper",
            "number-field",
            "phone-input",
            "time-picker",
            "cascader",
            "questionnaire",
            "tags-input",
            "rating",
        ],
    },
    Family {
        name: "Overlays",
        slugs: &[
            "dialog",
            "modal",
            "aside",
            "popover",
            "tooltip",
            "drawer",
            "context-menu",
        ],
    },
    Family {
        name: "Navigation",
        slugs: &[
            "command-palette",
            "dock",
            "scrollspy",
            "navbar",
            "breadcrumb",
            "pagination",
            "tabs",
            "stepper",
            "sidebar",
            "menubar",
        ],
    },
    Family {
        name: "Data display",
        slugs: &[
            "table",
            "tree",
            "timeline",
            "card",
            "accordion",
            "avatar",
            "badge",
            "event-calendar",
        ],
    },
    Family {
        name: "Charts",
        slugs: &["chart"],
    },
    Family {
        name: "Collaboration",
        slugs: &[
            "trace",
            "diff-viewer",
            "subtask",
            "comment",
            "activity",
            "teams",
        ],
    },
    Family {
        name: "Feedback",
        slugs: &["alert", "banner", "notification", "loading", "tour"],
    },
    Family {
        name: "Motion and effects",
        slugs: &["illustration", "background", "text-effect", "effect"],
    },
];

const MOTION_PREFIX: &str = "motion-";
/// The registry gives motion items one category, and the site shows them by group.
const MOTION_GROUPS: [(&str, &[&str]); 21] = [
    ("accordion", &["accordion", "disclosure"]),
    (
        "border",
        &["border-beam", "border-trail", "glow-effect", "shine-border"],
    ),
    (
        "card",
        &[
            "hover-cards",
            "magic-card",
            "post-card",
            "spotlight-cards",
            "swap-grid",
        ],
    ),
    ("carousel", &["carousel"]),
    ("cursor", &["cursor", "magnetic", "spotlight", "tilt"]),
    ("device", &["android", "iphone", "safari", "terminal"]),
    ("dialog", &["dialog", "morphing-dialog"]),
    ("dock", &["dock", "magnified-doc"]),
    ("drawer", &["directional-drawer"]),
    ("effect", &["confetti", "progressive-blur"]),
    (
        "illustration",
        &["animated-beam", "dotted-map", "globe", "orbiting-circles"],
    ),
    (
        "image",
        &[
            "image-accordion",
            "image-comparison",
            "image-reveal",
            "image-tabs",
            "image-trail",
            "lens",
            "masonry-grid",
        ],
    ),
    (
        "marquee",
        &[
            "infinite-slider",
            "marquee",
            "scroll-text-marquee",
            "scroll-velocity",
        ],
    ),
    ("modal", &["linear-modal"]),
    ("number", &["animated-number", "number", "sliding-number"]),
    ("popover", &["morphing-popover"]),
    (
        "scroll",
        &[
            "horizontal-scroll",
            "in-view",
            "scroll-animation",
            "scroll-progress",
            "smooth-scroll",
            "stacking-cards",
            "sticky-scroll",
        ],
    ),
    ("sortable", &["reorder-list"]),
    (
        "text-effect",
        &[
            "highlighter",
            "scroll-text",
            "spinning-text",
            "text-3d-flip",
            "text-effect",
            "text-loop",
            "text-morph",
            "text-roll",
            "text-scramble",
            "text-shimmer",
            "text-shimmer-wave",
            "word-roll",
            "word-rotate",
        ],
    ),
    (
        "transition",
        &[
            "animated-background",
            "animated-group",
            "timeline-animation",
            "toolbar-dynamic",
            "toolbar-expandable",
            "transition-panel",
        ],
    ),
    ("tree", &["code-tree-viewer"]),
];

pub struct Catalogue {
    pub flavour: Flavour,
    pub entries: Vec<Entry>,
}

pub struct Entry {
    pub name: String,
    pub title: String,
    pub kind: ItemKind,
    pub category: String,
    pub description: String,
    pub preview_url: Option<String>,
    pub full_page_url: Option<String>,
}

#[derive(Serialize)]
pub struct Summary<'a> {
    name: &'a str,
    title: &'a str,
    kind: ItemKind,
    category: &'a str,
    description: &'a str,
}

impl Catalogue {
    pub fn of(flavour: Flavour, index: Index) -> Self {
        let site = index.homepage.trim_end_matches('/');
        let is_own = index.name == OWN_INDEX_NAME;
        let mut entries = Vec::new();
        for item in index.items {
            let mut entry = Entry::of(item, site);
            // NOTE: the pages of another registry have their own addresses.
            if !is_own {
                entry.preview_url = None;
                entry.full_page_url = None;
            }
            entries.push(entry);
        }
        Self { flavour, entries }
    }

    pub fn find(&self, name: &str) -> Option<&Entry> {
        let trimmed = name.trim();
        let wanted = trimmed.to_lowercase();
        self.entries.iter().find(|entry| entry.name == wanted)
    }
}

impl ItemKind {
    fn of(categories: &[String]) -> Self {
        let first = categories.first();
        let root = first.map(String::as_str);
        match root {
            Some("primitives") => Self::Primitive,
            Some("components") => Self::Component,
            Some("blocks") => Self::Block,
            Some("templates") => Self::Template,
            Some("motion") => Self::Motion,
            _ => Self::Lib,
        }
    }
}

impl Entry {
    fn of(item: IndexEntry, site: &str) -> Self {
        let kind = ItemKind::of(&item.categories);
        let category = category_of(&item.categories, kind);
        let preview_url = preview_url_of(site, &item.name, kind, &category);
        let full_page_url = full_page_url_of(site, &item.name, kind, &category);
        Self {
            name: item.name,
            title: item.title,
            kind,
            category,
            description: item.description,
            preview_url,
            full_page_url,
        }
    }

    pub fn summary(&self) -> Summary<'_> {
        Summary {
            name: &self.name,
            title: &self.title,
            kind: self.kind,
            category: &self.category,
            description: &self.description,
        }
    }

    pub fn is_in(&self, category: &str) -> bool {
        let lowered = category.to_lowercase();
        let wanted = words_joined(&lowered, '-');
        if self.category == wanted {
            return true;
        }
        let is_component = self.kind == ItemKind::Component;
        is_component && self.is_in_family(&wanted)
    }

    fn is_in_family(&self, wanted: &str) -> bool {
        let mut families = FAMILIES.iter();
        let family = families.find(|family| family.slugs.contains(&self.category.as_str()));
        let Some(family) = family else {
            return false;
        };
        let lowered = family.name.to_lowercase();
        words_joined(&lowered, '-') == wanted
    }
}

fn category_of(categories: &[String], kind: ItemKind) -> String {
    let first = categories.first();
    let second = categories.get(1);
    let mut chosen = second.or(first);
    let is_lib = kind == ItemKind::Lib;
    if is_lib {
        chosen = first;
    }
    let Some(category) = chosen else {
        return FALLBACK_CATEGORY.to_string();
    };
    category.clone()
}

fn preview_url_of(site: &str, name: &str, kind: ItemKind, category: &str) -> Option<String> {
    match kind {
        ItemKind::Primitive => Some(format!("{site}/kit#{name}")),
        ItemKind::Component => Some(format!("{site}/components/{category}#{name}")),
        ItemKind::Block => Some(format!("{site}/blocks/{category}#{name}")),
        ItemKind::Template => Some(format!("{site}/templates/{category}#{name}")),
        ItemKind::Motion => {
            let group = motion_group_of(name)?;
            Some(format!("{site}/components/{group}/{name}"))
        }
        ItemKind::Lib => None,
    }
}

/// The group of the site that shows a motion item.
fn motion_group_of(name: &str) -> Option<&'static str> {
    let short = name.strip_prefix(MOTION_PREFIX)?;
    let mut groups = MOTION_GROUPS.iter();
    let (group, _) = groups.find(|(_, names)| names.contains(&short))?;
    Some(group)
}

fn full_page_url_of(site: &str, name: &str, kind: ItemKind, category: &str) -> Option<String> {
    match kind {
        ItemKind::Block => Some(format!("{site}/view/blocks/{category}/{name}")),
        ItemKind::Template => Some(format!("{site}/view/templates/{category}/{name}")),
        _ => None,
    }
}

pub fn words_joined(lowered: &str, separator: char) -> String {
    let mut joined = String::new();
    let mut is_pending = false;
    for character in lowered.chars() {
        let is_letter = character.is_ascii_lowercase();
        let is_digit = character.is_ascii_digit();
        let is_kept = is_letter || is_digit;
        if !is_kept {
            is_pending = !joined.is_empty();
            continue;
        }
        if is_pending {
            joined.push(separator);
            is_pending = false;
        }
        joined.push(character);
    }
    joined
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use serde_json::Value;

    use super::*;
    use crate::registry::{PUBLIC_SITE, Registry};

    /// The addresses given to people and to editors are pages that the site has.
    #[test]
    fn names_pages_of_the_site() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let text = fs::read_to_string(root.join("gallery/pages.json")).unwrap();
        let pages: Value = serde_json::from_str(&text).unwrap();
        let list = pages.as_array().unwrap();
        let known: BTreeSet<&str> = list
            .iter()
            .map(|page| page["path"].as_str().unwrap())
            .collect();
        let registry = Registry::open(root.join("dist/r/rs").to_str().unwrap()).unwrap();
        for flavour in Flavour::ALL {
            let index = registry.index(flavour).unwrap();
            for entry in Catalogue::of(flavour, index).entries {
                let has_page = entry.kind != ItemKind::Lib;
                assert_eq!(entry.preview_url.is_some(), has_page, "{}", entry.name);
                for url in [entry.preview_url, entry.full_page_url]
                    .into_iter()
                    .flatten()
                {
                    let path = url.strip_prefix(PUBLIC_SITE).unwrap();
                    let page = path.split('#').next().unwrap();
                    assert!(
                        known.contains(page),
                        "{flavour:?}: {url}",
                        flavour = flavour.name()
                    );
                }
            }
        }
    }
}
