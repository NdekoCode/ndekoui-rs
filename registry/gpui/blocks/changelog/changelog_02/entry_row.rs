use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, ChevronDownIcon, LinkIcon};
use ndekoui_gpui::motion::{PresenceRow, use_row_presence};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::row_presence_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::chip::Chip;

use super::data::{Entry, kind_style_of};
use super::groups::day_label_of;
use super::hash::anchor_of;
use super::session::{entry_key_of, is_pressed_on};

const DETAIL_LABELS: [&str; 2] = ["Show details", "Hide details"];

fn bullet_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.25))
        .size_1()
        .flex_shrink_0()
        .using(|look, vars| look.translate_y(-vars.em(0.2)))
        .rounded_full()
}

fn chevron_look() -> Look {
    Look::new().transition(Moves::MOVE, 200, Curve::OutStrong)
}

fn detail_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Hide details";
    }
    "Show details"
}

fn chevron_look_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(180.0);
    }
    Look::new()
}

fn detail_labels() -> Vec<String> {
    let labels = DETAIL_LABELS.iter().map(|label| label.to_string());
    labels.collect()
}

pub struct EntryRow {
    key: Key,
    entry: Entry,
    presence: PresenceRow,
    is_open: bool,
    is_copied: bool,
    pressed: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
    on_copy: EventHandler<&'static str>,
}

component!(EntryRow);

#[allow(dead_code)]
impl EntryRow {
    #[track_caller]
    pub fn new(entry: Entry, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            entry,
            presence,
            is_open: false,
            is_copied: false,
            pressed: None,
            on_toggle: Callback::new(|_| {}),
            on_copy: Callback::new(|_| {}),
        }
    }

    pub fn is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    pub fn is_copied(mut self, is_copied: bool) -> Self {
        self.is_copied = is_copied;
        self
    }

    pub fn pressed(mut self, pressed: &'static str) -> Self {
        self.pressed = Some(pressed);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }

    pub fn on_copy(mut self, on_copy: impl Fn(&'static str) + 'static) -> Self {
        self.on_copy = Callback::new(on_copy);
        self
    }
}

impl RenderOnce for EntryRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            entry,
            presence,
            is_open,
            is_copied,
            pressed,
            on_toggle,
            on_copy,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let details_id = use_id(window, cx);
        let motion = row_presence_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let kind = kind_style_of(entry.kind);
        let anchor = anchor_of(entry.id);
        let entry_key = entry_key_of(entry.id);
        let day_label = day_label_of(entry.date);
        let glyph_key = is_copied.to_string();
        let is_copy_pressed = is_pressed_on(pressed, "copy-", entry.id);
        let copy_look = pressed_quiet_of(is_copy_pressed);
        let copy_look = cn([
            Look::new()
                .text_color(theme().muted_foreground)
                .flex_shrink_0(),
            copy_look,
        ]);
        let is_toggle_pressed = is_pressed_on(pressed, "toggle-", entry.id);
        let toggle_look = pressed_quiet_of(is_toggle_pressed);
        let toggle_look = cn([
            Look::new().text_color(theme().primary_ink).self_start(),
            toggle_look,
        ]);
        let detail_label = detail_label_of(is_open);
        let turn = chevron_look_of(is_open);
        let own_chevron_look = cn([chevron_look(), turn]);
        html::tag()
            .look(cn([presence.look(), Look::new().overflow_hidden()]))
            .id(anchor)
            .data(format!("anchor={entry_key}"), true)
            .child(
                div()
                    .look(Look::new().grid().gap_2().px_1p5().py_4().at_container(
                        px(672.0),
                        |look| {
                            look.grid_columns(&[Track::Rem(6.0), Track::Fr(1.0)])
                                .gap_6()
                        },
                    ))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0))
                                    .tabular()
                                    .at_container(px(672.0), |look| look.pt_1()),
                            )
                            .child(day_label),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_2())
                            .child(
                                div()
                                    .look(Look::new().flex().items_start().gap_2())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .min_w_0()
                                                    .flex_1()
                                                    .text_base()
                                                    .line_height(rems(1.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .balance(),
                                            )
                                            .child(entry.title),
                                    )
                                    .child(
                                        Button::new()
                                            .look(copy_look)
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(format!("Copy the link to {}", entry.title))
                                            .on_click({
                                                let entry = entry.clone();
                                                move |_| on_copy.call(entry.id)
                                            })
                                            .child(Swap::new().swap_key(glyph_key).content(
                                                move || {
                                                    Roots::new()
                                                        .when(is_copied, |parent| {
                                                            parent.child(CheckIcon::new())
                                                        })
                                                        .when(!is_copied, |parent| {
                                                            parent.child(LinkIcon::new())
                                                        })
                                                },
                                            )),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_h_6().items_center())
                                    .child(
                                        Chip::new().color(css_color(kind.color)).child(kind.label),
                                    ),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_sm()
                                            .line_height(rems(1.25)),
                                    )
                                    .child(entry.summary),
                            )
                            .child(
                                Fold::new().open(is_open).id(details_id.clone()).child(
                                    div()
                                        .look(
                                            Look::new()
                                                .flex()
                                                .flex_col()
                                                .gap_1p5()
                                                .pt_1()
                                                .text_size(px(13.0)),
                                        )
                                        .role(Role::List)
                                        .children(entry.changes.iter().map(|change| {
                                            div()
                                                .id(*change)
                                                .look(Look::new().flex().items_baseline().gap_2p5())
                                                .child(
                                                    div()
                                                        .look(bullet_look())
                                                        .data("aria-hidden", true),
                                                )
                                                .child(*change)
                                        })),
                                ),
                            )
                            .child(
                                Button::new()
                                    .look(toggle_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .aria_expanded(is_open)
                                    .on_click(move |_| on_toggle.call(entry.id))
                                    .child(
                                        WordRoll::new().text(detail_label).labels(detail_labels()),
                                    )
                                    .child(ChevronDownIcon::new().look(own_chevron_look)),
                            ),
                    ),
            )
            .carried(presence)
    }
}
