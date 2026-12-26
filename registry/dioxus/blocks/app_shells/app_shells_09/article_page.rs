use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowLeftIcon, ArrowRightIcon, ThumbsDownIcon, ThumbsUpIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Article, Part};
use super::model::{Reader, Verdict, thanks_of};

const TURN: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex min-w-0 cursor-pointer flex-col gap-1 rounded-lg p-3 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

#[component]
fn PartSection(part: &'static Part) -> Element {
    rsx! {
        section { id: part.id, class: "flex scroll-mt-6 flex-col gap-2",
            h2 { class: "text-base font-semibold", "{part.title}" }
            p { class: "text-sm leading-relaxed text-pretty", "{part.text}" }
            if !part.steps.is_empty() {
                ol { class: "mt-1 flex flex-col gap-2",
                    for (index, step) in part.steps.iter().enumerate() {
                        li { key: "{step}", class: "flex items-start gap-2.5 text-sm",
                            span { "aria-hidden": "true", class: "bg-foreground/[0.06] text-muted-foreground flex size-5 shrink-0 items-center justify-center rounded-full text-xs font-medium tabular-nums",
                                "{index + 1}"
                            }
                            "{step}"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Verdicts(reader: Signal<Reader>) -> Element {
    let mut reader = reader;
    let verdict = reader.read().verdict();
    if let Some(verdict) = verdict {
        return rsx! {
            p { class: "text-muted-foreground flex h-8 items-center text-[13px]", "{thanks_of(verdict)}" }
        };
    }
    rsx! {
        div { class: "flex flex-wrap items-center gap-2",
            p { class: "text-muted-foreground text-[13px]", "Did this page help" }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| reader.write().judge(Verdict::Helpful),
                ThumbsUpIcon {}
                "It helped"
            }
            Button {
                variant: ButtonVariant::Outline,
                size: ButtonSize::Sm,
                onclick: move |_| reader.write().judge(Verdict::Unclear),
                ThumbsDownIcon {}
                "Still unclear"
            }
        }
    }
}

#[component]
fn Turns(reader: Signal<Reader>) -> Element {
    let mut reader = reader;
    let previous = reader.read().previous();
    let next = reader.read().next();
    rsx! {
        nav { "aria-label": "Neighbor pages", class: "grid grid-cols-2 gap-2",
            if let Some(article) = previous {
                button {
                    r#type: "button",
                    class: "{TURN} text-left",
                    onclick: move |_| reader.write().open(article.id),
                    span { class: "text-muted-foreground flex items-center gap-1 text-xs",
                        ArrowLeftIcon { class: "size-3.5" }
                        "Before"
                    }
                    span { class: "truncate text-[13px] font-medium", "{article.title}" }
                }
            }
            if let Some(article) = next {
                button {
                    r#type: "button",
                    class: "{TURN} col-start-2 items-end text-right",
                    onclick: move |_| reader.write().open(article.id),
                    span { class: "text-muted-foreground flex items-center gap-1 text-xs",
                        "After"
                        ArrowRightIcon { class: "size-3.5" }
                    }
                    span { class: "max-w-full truncate text-[13px] font-medium", "{article.title}" }
                }
            }
        }
    }
}

#[component]
pub fn ArticlePage(article: &'static Article, reader: Signal<Reader>) -> Element {
    rsx! {
        article { class: "mx-auto flex w-full max-w-2xl min-w-0 flex-1 flex-col gap-8 px-5 py-8 transition-opacity duration-200 starting:opacity-0",
            div { class: "flex flex-col gap-2",
                p { class: "text-muted-foreground text-xs font-medium", "{article.section}" }
                h1 { class: "text-2xl font-semibold text-balance", "{article.title}" }
                p { class: "text-muted-foreground text-[15px] leading-relaxed text-pretty", "{article.lead}" }
            }
            for part in article.parts.iter() {
                PartSection { key: "{part.id}", part }
            }
            Verdicts { reader }
            Turns { reader }
        }
    }
}
