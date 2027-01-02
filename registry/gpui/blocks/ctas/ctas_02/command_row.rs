use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{CheckIcon, CopyIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

#[derive(Clone, Copy, PartialEq, Eq)]
enum CopyState {
    Idle,
    Copied,
    Failed,
}

const COPIED_RESET_MS: u64 = 1500;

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

const TEXT_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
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

fn text_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    TEXT_VARIANTS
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
        _ => CopyIcon::new().into_any_element(),
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy the command"
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

pub struct CommandRow {
    key: Key,
    command: &'static str,
}

component!(CommandRow);
ndekoui_gpui::default_new!(CommandRow);

#[allow(dead_code)]
impl CommandRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            command: "",
        }
    }

    pub fn command(mut self, command: &'static str) -> Self {
        self.command = command;
        self
    }
}

impl RenderOnce for CommandRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { command, .. } = self;

        let copy_state: Signal<CopyState> = use_signal(window, cx, || CopyState::Idle);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let text_variants = text_variants_of(should_reduce_motion());
        let is_copied = copy_state() == CopyState::Copied;
        let has_failed = copy_state() == CopyState::Failed;
        let glyph = copy_glyph_of(is_copied);
        let copy_label = copy_label_of(is_copied);
        let swap = use_swap(window, cx, &command, |command: &&'static str| *command);
        let swap_rows = swap.rows();
        let swap_2 = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_2_rows = swap_2.rows();
        let number_value = 0u32;
        let look = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
        let text = text_when(
            has_failed,
            "Copying is blocked in this window, select the command and copy it by hand",
        );
        let copy_command = {
            let copy_state = copy_state.clone();
            move |_| {
                spawn({
                    let command = command;
                    let copy_state = copy_state.clone();
                    async move {
                        let has_written = write_text(command.to_string()).await;
                        if !has_written {
                            copy_state.set(CopyState::Failed);
                            return;
                        }
                        copy_state.set(CopyState::Copied);
                    }
                });
            }
        };
        use_cleanup_effect(window, cx, move || {
            let is_copied = copy_state() == CopyState::Copied;
            if !is_copied {
                return;
            }
            let timeout = start_timeout(
                {
                    let copy_state = copy_state.clone();
                    move || copy_state.set(CopyState::Idle)
                },
                COPIED_RESET_MS,
            );
            on_cleanup(move || timeout.clear());
        });
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.04))
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .h_11()
                            .items_center()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .pl_3p5()
                            .pr_1p5(),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new()
                                    .relative()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .overflow_hidden()
                                    .font_family(MONO)
                                    .text_size(px(13.0)),
                            ]))
                            .children(swap_rows.into_iter().map(|row| {
                                SwapRow::new(row.presence, text_variants)
                                    .key(row.key)
                                    .command(row.item)
                            })),
                    )
                    .child(
                        Tooltip::new()
                            .child(
                                TooltipTrigger::new()
                                    .look(look)
                                    .delay(number_value)
                                    .on_click(copy_command)
                                    .aria_label(copy_label)
                                    .children(swap_2_rows.into_iter().map(|row| {
                                        SwapRow2::new(row.presence, icon_variants)
                                            .key(row.key)
                                            .glyph(row.item)
                                    })),
                            )
                            .child(TooltipContent::new().child(copy_label)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().destructive_ink)
                            .min_h_4()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child(text),
            )
    }
}

struct SwapRow {
    key: Key,
    command: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow);

impl SwapRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            command: "",
            presence,
            motion,
        }
    }

    pub fn command(mut self, command: &'static str) -> Self {
        self.command = command;
        self
    }
}

impl RenderOnce for SwapRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            command,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().truncate(), presence.look()]))
            .child(command)
            .carried(presence)
    }
}

struct SwapRow2 {
    key: Key,
    glyph: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SwapRow2);

impl SwapRow2 {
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

impl RenderOnce for SwapRow2 {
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
