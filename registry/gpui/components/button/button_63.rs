use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, CopyIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};

const INSTALL_COMMAND: &str = "pnpm add @fernwick/sdk";

const COPY_LABEL: &str = "Copy pnpm add @fernwick/sdk";

const COPIED_RESET_MS: u64 = 1600;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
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

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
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
            .look(Look::new().text_color(theme().success_foreground))
            .into_any_element(),
        _ => CopyIcon::new()
            .look(Look::new().text_color(theme().muted_foreground))
            .into_any_element(),
    }
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

pub struct Button63 {
    key: Key,
}

component!(Button63);
ndekoui_gpui::default_new!(Button63);

#[allow(dead_code)]
impl Button63 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button63 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_copied = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let glyph = copy_glyph_of(is_copied());
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let text = text_when(is_copied(), "Install command copied");
        let copy_command = {
            let is_copied = is_copied.clone();
            move |_| {
                spawn({
                    let is_copied = is_copied.clone();
                    async move {
                        let has_written = write_text(INSTALL_COMMAND.to_string()).await;
                        if !has_written {
                            is_copied.set(false);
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
                COPIED_RESET_MS,
            );
            on_cleanup(move || timeout.clear());
        });
        div()
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .gap_3()
                            .pr_3()
                            .font_family(MONO)
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .variant(ButtonVariant::Outline)
                    .aria_label(COPY_LABEL)
                    .on_click(copy_command)
                    .child(INSTALL_COMMAND)
                    .child(div().look(Look::new().relative().flex()).children(
                        swap_rows.into_iter().map(|row| {
                            SwapRow::new(row.presence, icon_variants)
                                .key(row.key)
                                .glyph(row.item)
                        }),
                    )),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .role(Role::Status)
                    .child(text),
            )
            .into_any_element()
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
