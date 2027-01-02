use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::icons::{
    CheckIcon, CodeIcon, CopyIcon, FacebookBrandIcon, MailIcon, TwitterXIcon,
};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

const SHARE_LINK: &str = "https://example.com/s/Avx8HD";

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
        _ => CopyIcon::new().into_any_element(),
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy link"
}

pub struct Popover07 {
    key: Key,
}

component!(Popover07);
ndekoui_gpui::default_new!(Popover07);

#[allow(dead_code)]
impl Popover07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Popover07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_copied = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let glyph = copy_glyph_of(is_copied());
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let look = button_variants(ButtonVariant::Outline, ButtonSize::Default);
        let number_value = 0u32;
        let look_2 = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
            Look::new()
                .absolute()
                .right_0p5()
                .top_0p5()
                .when_data("disabled", |look| look.opacity(1.0)),
        ]);
        let button_disabled = is_copied();
        let aria_label = copy_label_of(is_copied());
        let copy_link = {
            let is_copied = is_copied.clone();
            move |_| {
                spawn({
                    let is_copied = is_copied.clone();
                    async move {
                        let has_written = write_text(SHARE_LINK.to_string()).await;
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
        Popover::new()
            .child(PopoverTrigger::new().look(look).child("Share"))
            .child(
                PopoverContent::new()
                    .look(Look::new().flex().flex_col().gap_3().text_center())
                    .child(PopoverTitle::new().child("Share code"))
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().justify_center().gap_2())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Copy embed code")
                                    .child(CodeIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Share on X")
                                    .child(TwitterXIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Share on Facebook")
                                    .child(FacebookBrandIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Icon)
                                    .aria_label("Share by email")
                                    .child(MailIcon::new()),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                Input::new()
                                    .look(Look::new().pr_9())
                                    .readonly(true)
                                    .default_value(SHARE_LINK)
                                    .aria_label("Share link"),
                            )
                            .child(
                                Tooltip::new()
                                    .child(
                                        TooltipTrigger::new()
                                            .look(look_2)
                                            .delay(number_value)
                                            .on_click(copy_link)
                                            .button_disabled(button_disabled)
                                            .focusable_when_disabled(true)
                                            .aria_label(aria_label)
                                            .children(swap_rows.into_iter().map(|row| {
                                                SwapRow::new(row.presence, icon_variants)
                                                    .key(row.key)
                                                    .glyph(row.item)
                                            })),
                                    )
                                    .child(TooltipContent::new().child("Copy link")),
                            ),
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
