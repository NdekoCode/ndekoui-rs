use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ZapIcon;
use ndekoui_gpui::prelude::*;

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

fn field_text_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .text_size(px(13.0))
        .line_height(rems(1.75))
}

fn field_input_look() -> Look {
    Look::new()
        .mx_neg_1p5()
        .h_7()
        .min_w_0()
        .flex_1()
        .rounded(theme().radius_md)
        .bg(transparent_black())
        .px_1p5()
        .text_base()
        .line_height(rems(1.5))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| {
            look.bg(theme().card)
                .ring(px(3.0), theme().ring.opacity(0.25))
        })
        .md(|look| look.text_size(px(13.0)))
}

fn label_item_look() -> Look {
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .starting(|look| look.scale(0.9).opacity(0.0))
}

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

struct FieldLabel {
    key: Key,
    label: &'static str,
}

component!(FieldLabel);

impl FieldLabel {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for FieldLabel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .w_16()
                    .flex_shrink_0()
                    .text_xs()
                    .line_height(rems(1.75)),
            )
            .child(label)
    }
}

struct TypingFields {
    key: Key,
    card: CardId,
    is_active: bool,
}

component!(TypingFields);

impl TypingFields {
    #[track_caller]
    pub fn new(card: CardId) -> Self {
        Self {
            key: Key::here(),
            card,
            is_active: false,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl RenderOnce for TypingFields {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            card, is_active, ..
        } = self;

        let total = typed_length_of(card);
        let count = use_revealed_count(window, cx, total, is_active, TYPE_TICK_MS, CHARS_PER_TICK);
        let parts = typed_parts_of(card, count);

        div()
            .look(Look::new().flex().flex_col())
            .children(parts.into_iter().map(|part| {
                div()
                    .id(part.field.label)
                    .look(Look::new().flex().min_h_7().gap_3())
                    .child(FieldLabel::new().label(part.field.label))
                    .child(div().look(field_text_look()).child(part.text).when(
                        part.is_current,
                        |parent| {
                            parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().primary)
                                            .ml_px()
                                            .using(|look, vars| look.h(vars.em(1.0)).w(px(2.0)))
                                            .animate(Animation::Pulse)
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true),
                            )
                        },
                    ))
            }))
    }
}

struct SettledFields {
    key: Key,
    card: CardId,
    fields: Fields,
    is_locked: bool,
    on_edit: EventHandler<(FieldId, String)>,
}

component!(SettledFields);

impl SettledFields {
    #[track_caller]
    pub fn new(card: CardId, fields: Fields) -> Self {
        Self {
            key: Key::here(),
            card,
            fields,
            is_locked: false,
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((FieldId, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for SettledFields {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            card,
            fields,
            is_locked,
            on_edit,
            ..
        } = self;

        let rows = settled_rows_of(card, &fields);

        div()
            .look(Look::new().flex().flex_col())
            .children(rows.into_iter().map(|(field, text)| {
                html::label()
                    .key(field.label)
                    .look(Look::new().flex().min_h_7().gap_3())
                    .child(FieldLabel::new().label(field.label))
                    .map(|parent| {
                        if is_locked {
                            return parent.child(div().look(field_text_look()).child(text));
                        }
                        parent.child(
                            html::input()
                                .look(field_input_look())
                                .value(text)
                                .on_input({
                                    let on_edit = on_edit.clone();
                                    move |event| on_edit.call((field.id, event.value()))
                                }),
                        )
                    })
            }))
    }
}

struct CardMark {
    key: Key,
    card: CardId,
}

component!(CardMark);

impl CardMark {
    #[track_caller]
    pub fn new(card: CardId) -> Self {
        Self {
            key: Key::here(),
            card,
        }
    }
}

impl RenderOnce for CardMark {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { card, .. } = self;

        if card == CardId::Issue {
            return BrandTile::new()
                .brand(BrandSlug::Linear)
                .size(BrandTileSize::Lg)
                .into_any_element();
        }
        if card == CardId::Post {
            return CompanyMark::new()
                .seed(WORKSPACE_NAME)
                .size(CompanyMarkSize::Lg)
                .into_any_element();
        }
        div()
            .look(
                Look::new()
                    .keycap_3d()
                    .text_color(theme().muted_foreground)
                    .flex()
                    .size_7()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(theme().radius_md),
            )
            .data("aria-hidden", true)
            .child(ZapIcon::new().look(Look::new().size_3p5()))
            .into_any_element()
    }
}

pub struct CanvasCard {
    key: Key,
    card: CardId,
    status: CardStatus,
    is_active: bool,
    fields: Fields,
    is_locked: bool,
    on_edit: EventHandler<(FieldId, String)>,
}

component!(CanvasCard);

#[allow(dead_code)]
impl CanvasCard {
    #[track_caller]
    pub fn new(card: CardId, status: CardStatus, fields: Fields) -> Self {
        Self {
            key: Key::here(),
            card,
            status,
            is_active: false,
            fields,
            is_locked: false,
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((FieldId, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for CanvasCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            card,
            status,
            is_active,
            fields,
            is_locked,
            on_edit,
            ..
        } = self;

        let is_writing = status == CardStatus::Writing;
        let is_issue = card == CardId::Issue;
        let shows_labels = is_issue && !is_writing;
        let word = status_word_of(status);

        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .rounded(theme().radius_xl)
                    .p_3()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))])
                    .dark(|look| look.bg(theme().foreground.opacity(0.03))),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2p5())
                    .child(CardMark::new(card))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_col()
                                    .line_height(relative(1.25)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(card_title_of(card)),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(card_kind_of(card)),
                            ),
                    )
                    .child(
                        Badge::new()
                            .variant(badge_variant_of(status))
                            .child(Swap::new().swap_key(word).content(move || word)),
                    ),
            )
            .map(|parent| {
                if is_writing {
                    return parent.child(TypingFields::new(card).is_active(is_active));
                }
                parent.child(
                    SettledFields::new(card, fields)
                        .is_locked(is_locked)
                        .on_edit(move |event| on_edit.call(event)),
                )
            })
            .when(shows_labels, |parent| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_wrap().gap_1p5().pl(rems(4.75)))
                        .role(Role::List)
                        .aria_label("Labels")
                        .children(ISSUE_LABELS.into_iter().map(|label| {
                            div()
                                .id(label.name)
                                .look(label_item_look())
                                .child(Chip::new().color(css_color(label.color)).child(label.name))
                        })),
                )
            })
    }
}
