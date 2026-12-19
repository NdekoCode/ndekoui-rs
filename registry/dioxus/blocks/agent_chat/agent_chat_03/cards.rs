use dioxus::prelude::*;
use ndekoui_dioxus::icons::ZapIcon;

use crate::components::lib::brand_logos::BrandSlug;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::streamed_text::use_revealed_count;

use super::data::{
    CardField, CardId, FieldId, ISSUE_LABELS, WORKSPACE_NAME, card_fields_of, field_text_of,
    typed_length_of,
};
use super::session::{Fields, TYPE_TICK_MS, field_of};

const CHARS_PER_TICK: usize = 2;

const FIELD_TEXT: &str = "min-w-0 flex-1 text-[13px] leading-7";

const FIELD_INPUT: &str = "hover:bg-foreground/[0.04] focus-visible:bg-card focus-visible:ring-ring/25 -mx-1.5 h-7 min-w-0 flex-1 rounded-md bg-transparent px-1.5 text-base transition-[background-color,box-shadow] duration-150 outline-none focus-visible:ring-[3px] md:text-[13px]";

const LABEL_ITEM: &str = "transition-[opacity,scale] duration-300 ease-(--ease-out-strong) starting:scale-90 starting:opacity-0";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardStatus {
    Writing,
    Draft,
    Live,
}

fn status_word_of(status: CardStatus) -> &'static str {
    match status {
        CardStatus::Writing => "Writing",
        CardStatus::Draft => "Draft",
        CardStatus::Live => "Live",
    }
}

fn badge_variant_of(status: CardStatus) -> BadgeVariant {
    if status == CardStatus::Live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn card_title_of(card: CardId) -> &'static str {
    match card {
        CardId::Rule => "Automation rule",
        CardId::Issue => "Linear issue",
        CardId::Post => WORKSPACE_NAME,
    }
}

fn card_kind_of(card: CardId) -> &'static str {
    match card {
        CardId::Rule => "Runs on every new message",
        CardId::Issue => "Opened by the rule",
        CardId::Post => "Posted by the rule",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct TypedPart {
    field: CardField,
    text: &'static str,
    is_current: bool,
}

/// The fields of a card are typed one after the other: each takes its share
/// of the characters typed so far.
fn typed_parts_of(card: CardId, count: usize) -> Vec<TypedPart> {
    let mut parts = Vec::new();
    let mut start = 0;
    for field in card_fields_of(card) {
        let full = field_text_of(field.id);
        let end = start + full.len();
        let available = count.saturating_sub(start);
        let shown = available.min(full.len());
        let text = &full[..shown];
        let has_started = count >= start;
        let is_current = has_started && count < end;
        parts.push(TypedPart {
            field: *field,
            text,
            is_current,
        });
        start = end;
    }
    parts
}

fn settled_rows_of(card: CardId, fields: &Fields) -> Vec<(CardField, String)> {
    let card_fields = card_fields_of(card).iter();
    let rows = card_fields.map(|field| (*field, field_of(fields, field.id)));
    rows.collect()
}

/// The name of a field, beside its text.
#[component]
fn FieldLabel(label: &'static str) -> Element {
    rsx! {
        span { class: "text-muted-foreground w-16 shrink-0 text-xs leading-7", "{label}" }
    }
}

/// Only this list re-renders while a card writes itself.
#[component]
fn TypingFields(card: CardId, is_active: bool) -> Element {
    let total = typed_length_of(card);
    let count = use_revealed_count(total, is_active, TYPE_TICK_MS, CHARS_PER_TICK);
    let parts = typed_parts_of(card, count);

    rsx! {
        div { class: "flex flex-col",
            for part in parts {
                div { key: "{part.field.label}", class: "flex min-h-7 gap-3",
                    FieldLabel { label: part.field.label }
                    span { class: FIELD_TEXT,
                        "{part.text}"
                        if part.is_current {
                            span {
                                aria_hidden: "true",
                                class: "bg-primary ms-px inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]",
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The fields once written: editable until the rule is live.
#[component]
fn SettledFields(
    card: CardId,
    fields: Fields,
    is_locked: bool,
    on_edit: EventHandler<(FieldId, String)>,
) -> Element {
    let rows = settled_rows_of(card, &fields);

    rsx! {
        div { class: "flex flex-col",
            for (field, text) in rows {
                label { key: "{field.label}", class: "flex min-h-7 gap-3",
                    FieldLabel { label: field.label }
                    if is_locked {
                        span { class: FIELD_TEXT, "{text}" }
                    } else {
                        input {
                            value: "{text}",
                            oninput: move |event| on_edit.call((field.id, event.value())),
                            class: FIELD_INPUT,
                        }
                    }
                }
            }
        }
    }
}

/// The mark of a card: the issue tracker's tile, the workspace's drawn
/// initial or the rule's bolt.
#[component]
fn CardMark(card: CardId) -> Element {
    if card == CardId::Issue {
        return rsx! {
            BrandTile { brand: BrandSlug::Linear, size: BrandTileSize::Lg }
        };
    }
    if card == CardId::Post {
        return rsx! {
            CompanyMark { seed: WORKSPACE_NAME, size: CompanyMarkSize::Lg }
        };
    }
    rsx! {
        span {
            aria_hidden: "true",
            class: "keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md",
            ZapIcon { class: "size-3.5" }
        }
    }
}

/// A card on the canvas: it writes itself, then rests as a draft its fields
/// can change, then goes live with the rule.
#[component]
pub fn CanvasCard(
    card: CardId,
    status: CardStatus,
    /// False while the block is off screen: the typing holds.
    is_active: bool,
    fields: Fields,
    is_locked: bool,
    on_edit: EventHandler<(FieldId, String)>,
) -> Element {
    let is_writing = status == CardStatus::Writing;
    let is_issue = card == CardId::Issue;
    let shows_labels = is_issue && !is_writing;
    let word = status_word_of(status);

    rsx! {
        article { class: "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
            header { class: "flex items-center gap-2.5",
                CardMark { card }
                div { class: "flex min-w-0 flex-1 flex-col leading-tight",
                    h3 { class: "truncate text-sm font-medium", "{card_title_of(card)}" }
                    span { class: "text-muted-foreground truncate text-xs", "{card_kind_of(card)}" }
                }
                Badge { variant: badge_variant_of(status),
                    Swap { swap_key: word, "{word}" }
                }
            }
            if is_writing {
                TypingFields { card, is_active }
            } else {
                SettledFields {
                    card,
                    fields,
                    is_locked,
                    on_edit,
                }
            }
            if shows_labels {
                ul {
                    aria_label: "Labels",
                    class: "flex flex-wrap gap-1.5 ps-[4.75rem]",
                    for label in ISSUE_LABELS {
                        li { key: "{label.name}", class: LABEL_ITEM,
                            Chip { color: label.color, "{label.name}" }
                        }
                    }
                }
            }
        }
    }
}
