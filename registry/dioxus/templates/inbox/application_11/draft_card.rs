use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::BookOpenIcon;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::words::{count_of, leading_space_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::streamed_text::{
    StreamCaret, ink_class_of, shown_count_of, use_revealed_count,
};

use super::data::{ARTICLES, Article, DraftToken, WRITER, draft_tokens};
use super::session::DRAFT_WORD_MS;

const MARK: &str = "keycap-3d text-muted-foreground inline-flex h-4 min-w-4 items-center justify-center rounded-[4px] px-1 text-[10px] leading-none font-medium tabular-nums";

const SOURCE_CHIP: &str = "bg-card dark:bg-foreground/[0.06] flex h-7 max-w-full items-center gap-1.5 rounded-full ps-1.5 pe-2.5 text-xs transition-[opacity,scale] duration-300 ease-(--ease-out-strong)";

/// Each source lands a little after the one before it.
const LANDING_DELAY: [&str; 3] = ["delay-0", "delay-100", "delay-200"];

fn status_of(is_streaming: bool) -> String {
    if is_streaming {
        return "Writing".to_string();
    }
    count_of(ARTICLES.len(), "source", None)
}

/// A source waits out of sight while the draft streams, then settles from a
/// slightly larger size.
fn landing_of(has_landed: bool) -> &'static str {
    if has_landed {
        return "scale-100 opacity-100";
    }
    "invisible scale-[1.04] opacity-0"
}

fn mark_class_of(ink: Option<&str>) -> String {
    cn(&[MARK, "ms-1 align-[0.12em]", ink.unwrap_or_default()])
}

fn cite_view(article: u32, ink: Option<&'static str>) -> Element {
    rsx! {
        span { class: mark_class_of(ink),
            span { class: "sr-only", "Source " }
            "{article}"
        }
    }
}

fn word_view(index: usize, text: String, ink: Option<&'static str>, has_caret: bool) -> Element {
    rsx! {
        {leading_space_of(index)}
        span { class: ink,
            "{text}"
            if has_caret {
                StreamCaret {}
            }
        }
    }
}

fn token_view(index: usize, token: DraftToken, shown: usize, is_streaming: bool) -> Element {
    let is_shown = index < shown;
    let ink = ink_class_of(is_streaming, is_shown);
    let is_last_shown = index + 1 == shown;
    let has_caret = is_streaming && is_last_shown;
    match token {
        DraftToken::Cite(article) => cite_view(article, ink),
        DraftToken::Word(text) => word_view(index, text, ink, has_caret),
    }
}

#[component]
fn SourceChip(article: &'static Article, order: usize, has_landed: bool) -> Element {
    let chip_class = cn(&[SOURCE_CHIP, LANDING_DELAY[order], landing_of(has_landed)]);
    let number_class = cn(&[MARK, "rounded-full"]);

    rsx! {
        li { class: chip_class,
            span { class: number_class, "{article.number}" }
            BookOpenIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            span { class: "min-w-0 truncate", "{article.title}" }
        }
    }
}

/// Only the draft draws again while it streams.
#[component]
pub fn DraftCard(
    is_streaming: bool,
    is_active: bool,
    is_insert_pressed: bool,
    on_insert: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_discard: EventHandler<()>,
) -> Element {
    let tokens = use_hook(draft_tokens);
    let total = tokens.len();
    let is_running = is_streaming && is_active;
    let count = use_revealed_count(total, is_running, DRAFT_WORD_MS, 1);
    let shown = shown_count_of(is_streaming, count, total);
    let status = status_of(is_streaming);
    let has_landed = !is_streaming;
    let insert_class = pressed_solid_of(is_insert_pressed);

    rsx! {
        section {
            "aria-label": "Draft from the copilot",
            class: "bg-foreground/[0.04] flex flex-col gap-2.5 rounded-lg p-3",
            header { class: "flex items-center gap-2",
                MeshTile { seed: WRITER.name, color: series_color_of(WRITER.series) }
                h2 { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                    "Draft from the copilot"
                }
                Swap {
                    swap_key: status.clone(),
                    class: "text-muted-foreground text-xs",
                    "{status}"
                }
            }
            p { class: "text-[13px] leading-relaxed",
                for (index, token) in tokens.iter().enumerate() {
                    Fragment { key: "{index}", {token_view(index, token.clone(), shown, is_streaming)} }
                }
            }
            ul {
                "aria-label": "Sources of the draft",
                class: "flex flex-wrap gap-1.5",
                for (order, article) in ARTICLES.iter().enumerate() {
                    SourceChip {
                        key: "{article.number}",
                        article,
                        order,
                        has_landed,
                    }
                }
            }
            div { class: "flex flex-wrap items-center gap-2",
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    aria_label: "Insert the draft",
                    disabled: is_streaming,
                    onclick: move |_| on_insert.call(()),
                    class: insert_class,
                    "Insert"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Outline,
                    aria_label: "Edit the draft",
                    disabled: is_streaming,
                    onclick: move |_| on_edit.call(()),
                    "Edit"
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    variant: ButtonVariant::Ghost,
                    aria_label: "Discard the draft",
                    disabled: is_streaming,
                    onclick: move |_| on_discard.call(()),
                    class: "text-muted-foreground",
                    "Discard"
                }
            }
        }
    }
}
