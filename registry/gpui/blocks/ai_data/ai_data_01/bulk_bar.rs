use gpui::{KeyDownEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::XIcon;
use ndekoui_gpui::motion::use_presence;
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::lib::motion_presets::rise_presence_of;
use crate::components::ui::animated_size::{AnimatedSize, SizeAxis};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::data::{OWNERS, OwnerId};
use super::session::BulkMode;

fn choices_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_1()
        .transition(Moves::OPACITY, 200, Curve::Default)
        .starting(|look| look.opacity(0.0))
}

fn bar_look() -> Look {
    Look::new()
        .surface_raised()
        .flex()
        .h_11()
        .max_w_full()
        .items_center()
        .gap_2()
        .rounded_full()
        .pl_4()
        .pr_1p5()
}

fn count_look() -> Look {
    Look::new()
        .flex_shrink_0()
        .items_baseline()
        .gap_1()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
}

fn export_word_of(is_exported: bool) -> &'static str {
    if is_exported {
        return "Exported";
    }
    "Export"
}

fn count_visibility_of(is_picking_owner: bool) -> Look {
    if is_picking_owner {
        return Look::new()
            .hidden()
            .at_container(px(512.0), |look| look.flex());
    }
    Look::new().flex()
}

fn shown_of(count: usize, mode: BulkMode, last: (usize, BulkMode)) -> (usize, BulkMode) {
    if count > 0 {
        return (count, mode);
    }
    last
}

fn owner_look_of(pressed: Option<&'static str>, owner_key: &str) -> Look {
    let press_key = format!("owner-{owner_key}");
    let is_pressed = pressed == Some(press_key.as_str());
    cn([
        Look::new()
            .gap_1()
            .px_1p5()
            .at_container(px(512.0), |look| look.gap_1p5()),
        pressed_quiet_of(is_pressed),
    ])
}

pub struct BulkBar {
    key: Key,
    count: usize,
    mode: BulkMode,
    is_exported: bool,
    pressed: Option<&'static str>,
    on_show_owners: EventHandler<()>,
    on_hide_owners: EventHandler<()>,
    on_assign: EventHandler<OwnerId>,
    on_export: EventHandler<()>,
    on_clear: EventHandler<()>,
}

component!(BulkBar);

#[allow(dead_code)]
impl BulkBar {
    #[track_caller]
    pub fn new(mode: BulkMode) -> Self {
        Self {
            key: Key::here(),
            count: 0,
            mode,
            is_exported: false,
            pressed: None,
            on_show_owners: Callback::new(|_| {}),
            on_hide_owners: Callback::new(|_| {}),
            on_assign: Callback::new(|_| {}),
            on_export: Callback::new(|_| {}),
            on_clear: Callback::new(|_| {}),
        }
    }

    pub fn count(mut self, count: usize) -> Self {
        self.count = count;
        self
    }

    pub fn is_exported(mut self, is_exported: bool) -> Self {
        self.is_exported = is_exported;
        self
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_show_owners(mut self, on_show_owners: impl Fn(()) + 'static) -> Self {
        self.on_show_owners = Callback::new(on_show_owners);
        self
    }

    pub fn on_hide_owners(mut self, on_hide_owners: impl Fn(()) + 'static) -> Self {
        self.on_hide_owners = Callback::new(on_hide_owners);
        self
    }

    pub fn on_assign(mut self, on_assign: impl Fn(OwnerId) + 'static) -> Self {
        self.on_assign = Callback::new(on_assign);
        self
    }

    pub fn on_export(mut self, on_export: impl Fn(()) + 'static) -> Self {
        self.on_export = Callback::new(on_export);
        self
    }

    pub fn on_clear(mut self, on_clear: impl Fn(()) + 'static) -> Self {
        self.on_clear = Callback::new(on_clear);
        self
    }
}

impl RenderOnce for BulkBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            count,
            mode,
            is_exported,
            pressed,
            on_show_owners,
            on_hide_owners,
            on_assign,
            on_export,
            on_clear,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = rise_presence_of(should_reduce_motion());
        let has_selection = count > 0;
        let presence = use_presence(window, cx, has_selection, motion);
        let kept = use_hook(window, cx, || CopyValue::new((count, mode)));
        let last = kept.cloned();
        let (shown_count, shown_mode) = shown_of(count, mode, last);
        kept.set((shown_count, shown_mode));
        let is_picking_owner = shown_mode == BulkMode::Owners;
        let own_count_look = cn([count_look(), count_visibility_of(is_picking_owner)]);
        let export_word = export_word_of(is_exported);
        let is_assign_pressed = pressed == Some("assign");
        let assign_look = pressed_quiet_of(is_assign_pressed);
        let leave_owners_on_escape = {
            let is_picking_owner = is_picking_owner.clone();
            let on_hide_owners = on_hide_owners.clone();
            move |event: KeyDownEvent| {
                let is_escape = html::key_of(&event) == WebKey::Escape;
                let leaves = is_escape && is_picking_owner;
                if leaves {
                    on_hide_owners.call(());
                }
            }
        };
        div()
            .look(
                Look::new()
                    .pointer_events_none()
                    .sticky()
                    .bottom_4()
                    .z(10)
                    .flex()
                    .h_11()
                    .justify_center(),
            )
            .when(presence.is_mounted(), |parent| {
                parent.child(
                    html::tag()
                        .look(cn([bar_look(), presence.look()]))
                        .role(Role::Region)
                        .aria_label("Selected accounts")
                        .on_key_down(leave_owners_on_escape)
                        .child(
                            div()
                                .look(own_count_look)
                                .child(MotionNumber::new().value(shown_count as f64))
                                .child("selected"),
                        )
                        .child(
                            AnimatedSize::new()
                                .axis(SizeAxis::Width)
                                .when(is_picking_owner, |parent| {
                                    parent.child(
                                        div()
                                            .look(choices_look())
                                            .role(Role::Group)
                                            .aria_label("Assign to")
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .hidden()
                                                            .pr_1()
                                                            .text_xs()
                                                            .line_height(rems(1.0))
                                                            .at_container(px(512.0), |look| {
                                                                look.block()
                                                            }),
                                                    )
                                                    .child("Assign to"),
                                            )
                                            .children(OWNERS.iter().map(|owner| {
                                                Button::new()
                                                    .key(owner.key)
                                                    .look(owner_look_of(pressed, owner.key))
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .data("bulk-owner", true)
                                                    .aria_label(format!("Assign to {}", owner.name))
                                                    .on_click({
                                                        let on_assign = on_assign.clone();
                                                        let owner = owner.clone();
                                                        move |_| on_assign.call(owner.id)
                                                    })
                                                    .child(
                                                        Avatar::new()
                                                            .look(
                                                                Look::new().size_4().at_container(
                                                                    px(512.0),
                                                                    |look| look.size_5(),
                                                                ),
                                                            )
                                                            .seed(owner.name),
                                                    )
                                                    .child(owner.first_name)
                                            }))
                                            .child(
                                                Button::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground),
                                                    )
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::IconSm)
                                                    .aria_label("Back to the actions")
                                                    .on_click(move |_| on_hide_owners.call(()))
                                                    .child(XIcon::new()),
                                            ),
                                    )
                                })
                                .when(!is_picking_owner, |parent| {
                                    parent.child(
                                        div()
                                            .look(choices_look())
                                            .child(
                                                Button::new()
                                                    .look(assign_look)
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .data("bulk-assign", true)
                                                    .on_click(move |_| on_show_owners.call(()))
                                                    .child("Assign owner"),
                                            )
                                            .child(
                                                Button::new()
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::Sm)
                                                    .on_click(move |_| on_export.call(()))
                                                    .child(
                                                        Swap::new()
                                                            .swap_key(export_word)
                                                            .content(move || export_word),
                                                    ),
                                            )
                                            .child(
                                                Button::new()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground),
                                                    )
                                                    .r#type("button")
                                                    .variant(ButtonVariant::Ghost)
                                                    .size(ButtonSize::IconSm)
                                                    .aria_label("Clear the selection")
                                                    .on_click(move |_| on_clear.call(()))
                                                    .child(XIcon::new()),
                                            ),
                                    )
                                }),
                        )
                        .carried(presence),
                )
            })
    }
}
