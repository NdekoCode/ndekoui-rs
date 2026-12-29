use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{Icon, LockIcon, NetworkIcon};

use super::content::{EXAMPLE_PROMPTS, PROMPTS, Prompt, QUESTIONS, TOOLS, Tool};
use crate::home::section_heading::SectionHeading;
use crate::kit::page::count_label_of;
use crate::site::copy_button::CopyButton;
use crate::site::question_cards::QuestionCards;
use crate::site::tray::corner_tiles_of;
use crate::site::tray_style::{TRAY, TRAY_CELL};

const ASIDE_SECTION: &str = "grid gap-8 lg:grid-cols-[minmax(0,2fr)_minmax(0,3fr)] lg:gap-6";

const ASIDE_HEADING: &str = "content-start lg:pt-5";

const TILES: &str = "grid gap-1.5 sm:grid-cols-2";

// NOTE: an odd last tile takes the whole row, so the tray never ends on a hole.
const TILE: &str = "flex flex-col gap-4 p-5 sm:last:odd:col-span-full";

struct ValuePoint {
    title: &'static str,
    body: &'static str,
    icon: Icon,
}

const POINTS: [ValuePoint; 2] = [
    ValuePoint {
        title: "Works where you already build",
        body: "One command for every client on this page, from a terminal agent to a code editor. The same tools answer everywhere, so what your agent learns in Cursor holds in Claude Code.",
        icon: NetworkIcon,
    },
    ValuePoint {
        title: "Read-only: it never changes your project",
        body: "The server answers with names, source and commands, and holds no key to your accounts. Files change only when your agent runs the ndekoui command, the same way they would if you ran it.",
        icon: LockIcon,
    },
];

fn tool_tile_of(tool: &'static Tool) -> Element {
    let name = tool.name;
    let summary = tool.summary;
    let takes = tool.takes;
    let returns = tool.returns;
    let tile_class = cn(&[TRAY_CELL, TILE]);
    rsx! {
        li { class: tile_class,
            div { class: "flex flex-col gap-1",
                h3 { class: "font-mono text-sm font-medium", "{name}" }
                p { class: "text-muted-foreground text-[13px] text-pretty", "{summary}" }
            }
            dl { class: "mt-auto grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs",
                dt { class: "text-muted-foreground", "Takes" }
                dd { "{takes}" }
                dt { class: "text-muted-foreground", "Returns" }
                dd { "{returns}" }
            }
        }
    }
}

fn prompt_tile_of(prompt: &'static Prompt) -> Element {
    let name = prompt.name;
    let title = prompt.title;
    let description = prompt.description;
    let takes = prompt.takes;
    let tile_class = cn(&[TRAY_CELL, TILE]);
    rsx! {
        li { class: tile_class,
            div { class: "flex flex-col gap-1",
                h3 { class: "text-sm font-medium", "{title}" }
                p { class: "text-muted-foreground text-[13px] text-pretty", "{description}" }
            }
            dl { class: "mt-auto grid grid-cols-[auto_minmax(0,1fr)] gap-x-3 gap-y-1 text-xs",
                dt { class: "text-muted-foreground", "Name" }
                dd { class: "font-mono", "{name}" }
                dt { class: "text-muted-foreground", "Asks for" }
                dd { "{takes}" }
            }
        }
    }
}

#[component]
pub fn ToolsSection() -> Element {
    let tool_count = count_label_of(TOOLS.len(), "tool", "tools");
    let prompt_count = count_label_of(PROMPTS.len(), "prompt", "prompts");
    let counts = format!("{tool_count} and {prompt_count}.");
    let tiles_class = cn(&[TRAY, TILES]);
    rsx! {
        section { aria_labelledby: "tools-title", class: "flex flex-col gap-10",
            SectionHeading {
                id: "tools-title",
                title: "What your agent can ask for",
                lead: counts,
                description: "Every tool reads and none writes. Your agent gets data and commands back, and you decide what runs.",
            }
            div { class: "flex flex-col gap-10",
                ul { class: "{tiles_class}", {TOOLS.iter().map(tool_tile_of)} }
                div { class: "flex flex-col gap-3",
                    h3 { class: "px-5 text-base font-medium", "Prompts that come with it" }
                    ul { class: "{tiles_class}", {PROMPTS.iter().map(prompt_tile_of)} }
                }
            }
        }
    }
}

fn value_point_of(point: &'static ValuePoint) -> Element {
    let title = point.title;
    let body = point.body;
    let cell_class = cn(&[TRAY_CELL, "flex flex-col gap-1.5 p-5 pb-36"]);
    rsx! {
        li { class: cell_class,
            h2 { class: "text-base font-medium", "{title}" }
            p { class: "text-muted-foreground max-w-md text-sm text-pretty", "{body}" }
            {corner_tiles_of(point.icon, "")}
        }
    }
}

#[component]
pub fn ValuePoints() -> Element {
    let tray_class = cn(&[TRAY, "grid gap-1.5 md:grid-cols-2"]);
    rsx! {
        ul { aria_label: "Why connect it", class: tray_class,
            {POINTS.iter().map(value_point_of)}
        }
    }
}

fn prompt_row_of(prompt: &'static str) -> Element {
    let row_class = cn(&[TRAY_CELL, "flex items-start gap-3 py-3 ps-5 pe-3"]);
    rsx! {
        li { class: row_class,
            p { class: "min-w-0 flex-1 py-1 text-sm text-pretty", "{prompt}" }
            CopyButton { value: prompt, label: "Copy this prompt" }
        }
    }
}

#[component]
pub fn ExamplesSection() -> Element {
    let tray_class = cn(&[TRAY, "flex flex-col gap-1.5"]);
    rsx! {
        section { aria_labelledby: "prompts-title", class: ASIDE_SECTION,
            SectionHeading {
                id: "prompts-title",
                title: "Things to ask once it is connected",
                lead: "Name the library in the request,",
                description: "and the agent reaches for the server on its own.",
                class: ASIDE_HEADING,
            }
            ul { class: tray_class, {EXAMPLE_PROMPTS.into_iter().map(prompt_row_of)} }
        }
    }
}

#[component]
pub fn McpFaq() -> Element {
    rsx! {
        section { aria_labelledby: "mcp-faq-title", class: ASIDE_SECTION,
            SectionHeading {
                id: "mcp-faq-title",
                title: "Before you connect it",
                lead: "What people ask about the server,",
                description: "answered short.",
                class: ASIDE_HEADING,
            }
            div { class: TRAY,
                QuestionCards { questions: QUESTIONS }
            }
        }
    }
}
