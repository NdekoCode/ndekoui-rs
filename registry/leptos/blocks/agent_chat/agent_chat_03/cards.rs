use leptos::prelude::*;
use ndekoui_leptos::icons::ZapIcon;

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
        parts.push(TypedPart { text, is_current });
        start = end;
    }
    parts
}

fn field_label(label: &'static str) -> impl IntoView {
    view! { <span class="text-muted-foreground w-16 shrink-0 text-xs leading-7">{label}</span> }
}

/// Only this list re-renders while a card writes itself.
#[component]
fn TypingFields(card: CardId, #[prop(into)] is_active: Signal<bool>) -> impl IntoView {
    let total = Signal::stored(typed_length_of(card));
    let tick = Signal::stored(TYPE_TICK_MS);
    let count = use_revealed_count(total, is_active, tick, CHARS_PER_TICK);
    let parts = Memo::new(move |_| typed_parts_of(card, count.get()));
    let rows = card_fields_of(card).iter().enumerate().map(move |(position, field)| {
        let text = move || parts.with(|parts| parts[position].text);
        let is_current = move || parts.with(|parts| parts[position].is_current);
        view! {
            <div class="flex min-h-7 gap-3">
                {field_label(field.label)}
                <span class=FIELD_TEXT>
                    {text}
                    <Show when=is_current>
                        <span
                            aria-hidden="true"
                            class="bg-primary ms-px inline-block h-[1em] w-[2px] animate-pulse rounded-full align-[-0.15em]"
                        ></span>
                    </Show>
                </span>
            </div>
        }
    });

    view! { <div class="flex flex-col">{rows.collect_view()}</div> }
}

fn settled_field(
    field: &'static CardField,
    fields: Signal<Fields>,
    is_locked: Signal<bool>,
    on_edit: Callback<(FieldId, String)>,
) -> impl IntoView {
    let id = field.id;
    let text = Signal::derive(move || fields.with(|fields| field_of(fields, id)));
    let edit = move |event: leptos::ev::Event| {
        let text = event_target_value(&event);
        on_edit.run((id, text));
    };
    let input = move || {
        view! { <input prop:value=move || text.get() on:input=edit class=FIELD_INPUT /> }
    };

    view! {
        <label class="flex min-h-7 gap-3">
            {field_label(field.label)}
            <Show when=move || is_locked.get() fallback=input>
                <span class=FIELD_TEXT>{text}</span>
            </Show>
        </label>
    }
}

/// The fields once written: editable until the rule is live.
#[component]
fn SettledFields(
    card: CardId,
    fields: Signal<Fields>,
    is_locked: Signal<bool>,
    on_edit: Callback<(FieldId, String)>,
) -> impl IntoView {
    let rows = card_fields_of(card)
        .iter()
        .map(move |field| settled_field(field, fields, is_locked, on_edit));

    view! { <div class="flex flex-col">{rows.collect_view()}</div> }
}

fn card_mark_of(card: CardId) -> AnyView {
    if card == CardId::Issue {
        return view! { <BrandTile brand=BrandSlug::Linear size=BrandTileSize::Lg /> }.into_any();
    }
    if card == CardId::Post {
        return view! { <CompanyMark seed=WORKSPACE_NAME size=CompanyMarkSize::Lg /> }.into_any();
    }
    view! {
        <span
            aria-hidden="true"
            class="keycap-3d text-muted-foreground inline-flex size-7 shrink-0 items-center justify-center rounded-md"
        >
            <ZapIcon class="size-3.5" />
        </span>
    }
    .into_any()
}

/// A card on the canvas: it writes itself, then rests as a draft its fields
/// can change, then goes live with the rule.
#[component]
pub fn CanvasCard(
    card: CardId,
    #[prop(into)] status: Signal<CardStatus>,
    /// False while the block is off screen: the typing holds.
    #[prop(into)]
    is_active: Signal<bool>,
    #[prop(into)] fields: Signal<Fields>,
    #[prop(into)] is_locked: Signal<bool>,
    on_edit: Callback<(FieldId, String)>,
) -> impl IntoView {
    let is_writing = Memo::new(move |_| status.get() == CardStatus::Writing);
    let is_issue = card == CardId::Issue;
    let shows_labels = move || is_issue && !is_writing.get();
    let word = Signal::derive(move || status_word_of(status.get()).to_string());
    let variant = Signal::derive(move || badge_variant_of(status.get()));

    view! {
        <article class="bg-card hairline-ring ring-border dark:bg-foreground/[0.03] flex flex-col gap-3 rounded-xl p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
            <header class="flex items-center gap-2.5">
                {card_mark_of(card)}
                <div class="flex min-w-0 flex-1 flex-col leading-tight">
                    <h3 class="truncate text-sm font-medium">{card_title_of(card)}</h3>
                    <span class="text-muted-foreground truncate text-xs">{card_kind_of(card)}</span>
                </div>
                <Badge variant=variant>
                    <Swap swap_key=word>{word.get_untracked()}</Swap>
                </Badge>
            </header>
            <Show when=move || is_writing.get()>
                <TypingFields card=card is_active=is_active />
            </Show>
            <Show when=move || !is_writing.get()>
                <SettledFields card=card fields=fields is_locked=is_locked on_edit=on_edit />
            </Show>
            <Show when=shows_labels>
                <ul aria-label="Labels" class="flex flex-wrap gap-1.5 ps-[4.75rem]">
                    {ISSUE_LABELS
                        .iter()
                        .map(|label| {
                            view! {
                                <li class=LABEL_ITEM>
                                    <Chip color=label.color>{label.name}</Chip>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </Show>
        </article>
    }
}
