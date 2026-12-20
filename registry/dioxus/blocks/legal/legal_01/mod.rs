pub mod data;
pub mod legal_model;
pub mod section_index;

use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_dioxus::tabs::{
    Tabs as TabsPrimitive, TabsIndicator as TabsIndicatorPrimitive, TabsList as TabsListPrimitive,
    TabsTab as TabsTabPrimitive,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use self::data::{ContentBlock, DOCUMENTS, PAGE};
use self::legal_model::{document_id_of, document_of, reading_time_of, section_dom_id_of};
use self::section_index::{SectionIndex, use_current_section};

const ARTICLE_ID: &str = "legal-01-document";

const TAB: &str = "text-muted-foreground hover:text-foreground data-active:text-foreground focus-visible:ring-ring/25 relative z-10 flex h-8 w-full cursor-pointer items-center rounded-md px-2.5 text-start text-[13px] font-medium transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const INDICATOR: &str = "bg-foreground/[0.05] dark:bg-foreground/[0.07] pointer-events-none absolute top-0 left-0 h-(--active-tab-height) w-full translate-y-(--active-tab-top) rounded-md transition-[translate,height] duration-300 ease-(--ease-out-strong)";

const CONTACT_LINK: &str = "text-primary-ink focus-visible:ring-ring/25 rounded-sm underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]";

const CROSSFADE_TRANSITION: Transition =
    Transition::tween(0.22, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

const CROSSFADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(4.0),
        ..Target::NONE
    },
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: CROSSFADE_TRANSITION,
    delay: 0.0,
    exit_transition: CROSSFADE_TRANSITION,
    exit_delay: 0.0,
};

fn crossfade_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    CROSSFADE_VARIANTS
}

fn tab_id_of(document_id: &str) -> String {
    format!("legal-01-tab-{document_id}")
}

/// The labels the trigger shows for the documents.
fn document_labels() -> Vec<ItemLabel> {
    let labels = DOCUMENTS
        .iter()
        .map(|legal_document| ItemLabel::new(legal_document.id.to_string(), legal_document.title));
    labels.collect()
}

/// A new document starts at its title, so a reader deep in the last one does not land mid-text.
/// It takes the id of the article; the title stops 32px under the top of the window.
const BRING_INTO_VIEW: &str = r#"
const articleId = await dioxus.recv();
const top = document.getElementById(articleId)?.getBoundingClientRect().top ?? 0;
if (top < 0) {
  window.scrollTo({ top: window.scrollY + top - 32 });
}
"#;

fn bring_article_into_view() {
    let script = document::eval(BRING_INTO_VIEW);
    let _ = script.send(ARTICLE_ID);
}

fn block_of(block: &'static ContentBlock) -> Element {
    match block {
        ContentBlock::Paragraph(text) => rsx! {
            p { class: "text-pretty", "{text}" }
        },
        ContentBlock::List(items) => rsx! {
            ul { class: "marker:text-muted-foreground flex list-disc flex-col gap-2 ps-5",
                for item in items.iter() {
                    li { key: "{item.term}", class: "text-pretty",
                        span { class: "text-foreground font-medium", "{item.term}:" }
                        " "
                        "{item.text}"
                    }
                }
            }
        },
    }
}

#[component]
fn DocumentBody(document_id: &'static str) -> Element {
    let legal_document = document_of(document_id);
    let reading_time = reading_time_of(legal_document);
    let contact_href = format!("mailto:{}", PAGE.contact);
    rsx! {
        div { class: "flex flex-col gap-8",
            div { class: "flex flex-col gap-1",
                h2 { class: "text-xl font-semibold text-balance", "{legal_document.title}" }
                p { class: "text-muted-foreground text-xs",
                    "Effective {legal_document.effective} · {reading_time}"
                }
            }
            section {
                aria_label: "In short",
                class: "bg-foreground/[0.025] flex flex-col gap-2 rounded-xl p-4",
                h3 { class: "text-primary-ink text-xs font-medium", "In short" }
                ul { class: "marker:text-muted-foreground flex list-disc flex-col gap-1.5 ps-5 text-[13px] leading-relaxed",
                    for line in legal_document.summary.iter() {
                        li { key: "{line}", class: "text-pretty", "{line}" }
                    }
                }
            }
            for legal_section in legal_document.sections.iter() {
                section {
                    key: "{legal_section.id}",
                    aria_labelledby: section_dom_id_of(document_id, legal_section.id),
                    h3 {
                        id: section_dom_id_of(document_id, legal_section.id),
                        tabindex: "-1",
                        class: "scroll-mt-8 text-base font-semibold text-balance outline-none",
                        "{legal_section.title}"
                    }
                    div { class: "text-muted-foreground mt-3 flex flex-col gap-3 text-sm leading-relaxed",
                        for block in legal_section.blocks.iter() {
                            {block_of(block)}
                        }
                    }
                }
            }
            p { class: "text-muted-foreground text-[13px]",
                "Questions about this document go to "
                a { href: contact_href, class: CONTACT_LINK, "{PAGE.contact}" }
            }
        }
    }
}

/// One document of the swap, entering and leaving its place.
#[component]
fn SwapRow(document_id: &'static str, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        div {
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            DocumentBody { document_id }
        }
    }
}

/// Terms, privacy and cookie policies in one page: a vertical list of documents whose indicator
/// travels to the open one, each document with a short summary, and an index whose marker follows
/// the section being read.
#[component]
pub fn Legal01() -> Element {
    let mut document_id = use_signal(|| DOCUMENTS[0].id);
    let should_reduce_motion = use_prefers_reduced_motion();
    let crossfade_variants = crossfade_variants_of(should_reduce_motion());
    let current_id = document_id();
    let current_section_id = use_current_section(current_id);
    let swap = use_swap(&current_id, |id: &&'static str| *id);
    let swap_rows = swap.rows();
    let mut open_document = move |value: String| {
        let Some(id) = document_id_of(&value) else {
            return;
        };
        document_id.set(id);
        bring_article_into_view();
    };
    let pick_option = move |value: Option<String>| {
        let Some(value) = value else {
            return;
        };
        open_document(value);
    };
    let items = document_labels();
    let option_value = Some(current_id.to_string());
    rsx! {
        div { class: "bg-background text-foreground min-h-dvh w-full",
            div { class: "mx-auto w-full max-w-6xl px-4 py-12 sm:px-6 lg:px-8 lg:py-16",
                header { class: "flex max-w-2xl flex-col gap-3",
                    p { class: "text-primary-ink text-xs font-medium", "{PAGE.eyebrow}" }
                    h1 { class: "text-2xl font-semibold text-balance sm:text-3xl",
                        "{PAGE.title}"
                    }
                    p { class: "text-muted-foreground text-base text-pretty", "{PAGE.description}" }
                    p { class: "text-muted-foreground text-xs", "{PAGE.notice}" }
                }
                div { class: "mt-10 grid gap-8 lg:grid-cols-[11rem_minmax(0,1fr)] lg:gap-12 xl:grid-cols-[11rem_minmax(0,1fr)_11rem]",
                    div { class: "lg:sticky lg:top-8 lg:self-start",
                        div { class: "lg:hidden",
                            Select {
                                items,
                                value: option_value,
                                on_value_change: pick_option,
                                SelectTrigger { aria_label: "Document", class: "w-full", SelectValue {} }
                                SelectContent {
                                    for legal_document in DOCUMENTS.iter() {
                                        SelectItem {
                                            key: "{legal_document.id}",
                                            value: legal_document.id,
                                            "{legal_document.title}"
                                        }
                                    }
                                }
                            }
                        }
                        TabsPrimitive {
                            value: current_id,
                            on_value_change: open_document,
                            orientation: Orientation::Vertical,
                            class: "hidden lg:block",
                            TabsListPrimitive {
                                aria_label: "Documents",
                                class: "relative flex flex-col gap-0.5",
                                for legal_document in DOCUMENTS.iter() {
                                    TabsTabPrimitive {
                                        key: "{legal_document.id}",
                                        value: legal_document.id,
                                        id: tab_id_of(legal_document.id),
                                        aria_controls: ARTICLE_ID,
                                        class: TAB,
                                        "{legal_document.title}"
                                    }
                                }
                                TabsIndicatorPrimitive { class: INDICATOR }
                            }
                        }
                    }
                    article {
                        id: ARTICLE_ID,
                        role: "tabpanel",
                        aria_labelledby: tab_id_of(current_id),
                        class: "max-w-2xl min-w-0",
                        AnimatedSize { content_class: "relative",
                            for row in swap_rows {
                                SwapRow {
                                    key: "{row.key}",
                                    document_id: row.item,
                                    presence: row.presence,
                                    motion: crossfade_variants,
                                }
                            }
                        }
                    }
                    aside { class: "hidden xl:sticky xl:top-8 xl:block xl:self-start",
                        SectionIndex {
                            key: "{current_id}",
                            document_id: current_id,
                            current_id: current_section_id,
                        }
                    }
                }
            }
        }
    }
}
