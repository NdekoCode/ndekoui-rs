use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, CopyIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const INVITE_LINK: &str = "https://acme.app/join/7f3k2m";

const COPIED_DURATION_MS: u64 = 1500;

fn field_button_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .absolute()
        .top_0()
        .bottom_0()
        .right_1()
        .my_auto()
        .flex()
        .size_6()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        scale: Some(0.6),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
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
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn copy_glyph_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "copied";
    }
    "copy"
}

fn copy_glyph_icon(key: &str) -> AnyElement {
    match key {
        "copied" => CheckIcon::new()
            .look(Look::new().text_color(theme().success_foreground).size_4())
            .into_any_element(),
        _ => CopyIcon::new()
            .look(Look::new().size_4())
            .into_any_element(),
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy invite link"
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

pub struct Input54 {
    key: Key,
}

component!(Input54);
ndekoui_gpui::default_new!(Input54);

#[allow(dead_code)]
impl Input54 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Input54 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_copied = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let swap_variants = swap_variants_of(should_reduce_motion());
        let glyph = copy_glyph_of(is_copied());
        let copy_label = copy_label_of(is_copied());
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let text = text_when(is_copied(), "Invite link copied");
        let copy_invite_link = {
            let is_copied = is_copied.clone();
            move |_| {
                spawn({
                    let is_copied = is_copied.clone();
                    async move {
                        let has_written = write_text(INVITE_LINK.to_string()).await;
                        if !has_written {
                            return;
                        }
                        is_copied.set(true);
                    }
                });
            }
        };
        use_cleanup_effect(window, cx, move || {
            if !is_copied() {
                return;
            }
            let timeout = start_timeout(
                {
                    let is_copied = is_copied.clone();
                    move || is_copied.set(false)
                },
                COPIED_DURATION_MS,
            );
            on_cleanup(move || timeout.clear());
        });
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Invite link"))
            .child(
                div()
                    .look(Look::new().relative())
                    .child(
                        Input::new()
                            .look(Look::new().pr_8())
                            .default_value(INVITE_LINK)
                            .readonly(true),
                    )
                    .child(
                        Tooltip::new()
                            .child(
                                TooltipTrigger::new()
                                    .look(field_button_look())
                                    .plain(true)
                                    .on_click(copy_invite_link)
                                    .aria_label(copy_label)
                                    .children(swap_rows.into_iter().map(|row| {
                                        SwapRow::new(row.presence, swap_variants)
                                            .key(row.key)
                                            .glyph(row.item)
                                    })),
                            )
                            .child(TooltipContent::new().child(copy_label)),
                    )
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .role(Role::Status)
                            .child(text),
                    ),
            )
    }
}

struct SwapRow {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            glyph: "",
            presence,
            motion,
        }
    }

    pub fn glyph(mut self, glyph: &'static str) -> Self {
        self.glyph = glyph;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            glyph,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(copy_glyph_icon(glyph))
            .carried(presence)
    }
}
