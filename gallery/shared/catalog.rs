use crate::component_pages::{COMPONENT_PAGES, ComponentPage};

#[derive(Clone, Copy)]
pub struct Category {
    pub slug: &'static str,
    pub name: &'static str,
    pub pages: &'static [ComponentPage],
}

impl PartialEq for Category {
    fn eq(&self, other: &Self) -> bool {
        self.slug == other.slug
    }
}

struct CatalogFamily {
    name: &'static str,
    description: &'static str,
    slugs: &'static [&'static str],
}

#[derive(Clone, PartialEq)]
pub struct PublishedFamily {
    pub name: &'static str,
    pub description: &'static str,
    pub categories: Vec<Category>,
}

const FAMILIES: &[CatalogFamily] = &[
    CatalogFamily {
        name: "AI",
        description: "Prompts, answers, agents at work and what they ask a person to decide.",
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
    CatalogFamily {
        name: "Accounts",
        description: "Signing in, the person signed in, their organisation and who may do what.",
        slugs: &["auth-kit", "user-menu", "workspace-switcher"],
    },
    CatalogFamily {
        name: "Finance",
        description: "Markets, wallets and payments, with the checks that come before money moves.",
        slugs: &["trading", "crypto", "payment"],
    },
    CatalogFamily {
        name: "Media",
        description: "Players for sound and video, and slides to move through.",
        slugs: &["audio-player", "video-player", "carousel"],
    },
    CatalogFamily {
        name: "Create",
        description: "Writing, drawing, signing, choosing colours and making avatars.",
        slugs: &[
            "emoji-picker",
            "notes",
            "editor",
            "color-picker",
            "avatar-generator",
            "signature",
        ],
    },
    CatalogFamily {
        name: "Planning and layout",
        description: "Boards, schedules, and things a person moves and resizes.",
        slugs: &[
            "data-grid",
            "query-builder",
            "kanban",
            "gantt",
            "sortable",
            "resizable",
        ],
    },
    CatalogFamily {
        name: "Actions",
        description: "Buttons and the menus they open.",
        slugs: &["button", "dropdown"],
    },
    CatalogFamily {
        name: "Forms",
        description: "Every way to type, pick, toggle and upload.",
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
    CatalogFamily {
        name: "Overlays",
        description: "Layers that open above the page.",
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
    CatalogFamily {
        name: "Navigation",
        description: "Moving between pages, sections and steps.",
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
    CatalogFamily {
        name: "Data display",
        description: "Lists, tables, trees, cards and the people in them.",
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
    CatalogFamily {
        name: "Charts",
        description: "Charts that say what they show and answer a pointer.",
        slugs: &["chart"],
    },
    CatalogFamily {
        name: "Collaboration",
        description: "The work around a task: its sub-tasks, comments, activity and team.",
        slugs: &[
            "trace",
            "diff-viewer",
            "subtask",
            "comment",
            "activity",
            "teams",
        ],
    },
    CatalogFamily {
        name: "Feedback",
        description: "Messages about what just happened.",
        slugs: &["alert", "banner", "notification", "loading", "tour"],
    },
    CatalogFamily {
        name: "Motion and effects",
        description: "Living scenes, quiet backgrounds and text that moves, for the site around the product.",
        slugs: &["illustration", "background", "text-effect", "effect"],
    },
];

const GENERIC_INTRO: &str = "Every variant is built on ndekoui primitives and its design language. Open the code of any of them to copy it or the command that installs it.";

fn is_same_category(page: &ComponentPage, next: &ComponentPage) -> bool {
    page.category == next.category
}

fn category_of(pages: &'static [ComponentPage]) -> Category {
    let first = &pages[0];
    Category {
        slug: first.category,
        name: first.category_name,
        pages,
    }
}

pub fn categories() -> Vec<Category> {
    let groups = COMPONENT_PAGES.chunk_by(is_same_category);
    groups.map(category_of).collect()
}

pub fn category_named(slug: &str) -> Option<Category> {
    let mut categories = categories().into_iter();
    categories.find(|category| category.slug == slug)
}

pub fn published_families() -> Vec<PublishedFamily> {
    let mut families = Vec::new();
    for family in FAMILIES {
        let slugs = family.slugs.iter();
        let categories: Vec<Category> = slugs.filter_map(|slug| category_named(slug)).collect();
        if categories.is_empty() {
            continue;
        }
        families.push(PublishedFamily {
            name: family.name,
            description: family.description,
            categories,
        });
    }
    families
}

pub fn family_anchor_of(name: &str) -> String {
    let lowered = name.to_lowercase();
    lowered.replace(' ', "-")
}

pub fn component_count() -> usize {
    COMPONENT_PAGES.len()
}

pub fn category_intro_of(slug: &str) -> &'static str {
    match slug {
        "prompt" => {
            "Where people ask: composers that grow, a model and how hard it thinks, completions you take with Tab, rewrites shown as tracked changes, templates with their blanks and filters written in plain words."
        }
        "answer" => {
            "Where the model answers: citations that light their sentence and source, thinking that folds once the answer starts, versions to switch between, models compared blind, and the artifact beside the chat."
        }
        "agent" => {
            "Agents at work: the plan they follow and the person who approves it, lanes and graphs of who does what right now, hand-offs, trees of sub-agents, fleets, memory and the sources they search."
        }
        "run" => {
            "One run in detail: each tool call with its live timer and result, waterfalls of where the time went, the terminal it types in, how full the context is and what it all costs."
        }
        "review" => {
            "What an agent asks a person to decide: approvals, permissions with their scope, how much it may do alone, diffs reviewed hunk by hunk, branches, extracted fields and the screen it drives."
        }
        "voice" => {
            "Voice agents: an orb that listens, thinks and speaks, a voice note whose transcript follows the voice, and dictation into any field."
        }
        "card" => {
            "Cards that show what they hold: stacks and decks that turn, a ticket that adds up, figures that roll, a folder that fans out and a globe that draws its routes. Each one plays itself while it is on screen."
        }
        "chart" => {
            "Charts that read themselves: a sentence that says what the chart shows, a hover that answers, a table behind every chart for screen readers, and data changes drawn as motion rather than a redraw."
        }
        "illustration" => {
            "Living scenes for heroes, features and empty states. They play only while on screen and hold a still frame that still reads under reduced motion."
        }
        "background" => {
            "Quiet fields to set behind a hero or a band, in one hue. They draw only while visible and stand still under reduced motion."
        }
        "text-effect" => {
            "Text that types, slices, lights up or forms out of characters, for marketing pages. The words stay readable to screen readers whatever the effect does."
        }
        "effect" => {
            "Cards that fan out or lean with the pointer, cursors with a name, a light that runs once around a pill."
        }
        "loading" => {
            "Skeletons that share one light and hand over to the content without moving the layout."
        }
        _ => GENERIC_INTRO,
    }
}
