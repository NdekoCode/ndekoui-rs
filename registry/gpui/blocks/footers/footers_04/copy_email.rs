use gpui::Role;
use ndekoui_gpui::clipboard::write_text;
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckIcon, CopyIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};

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
        _ => CopyIcon::new().into_any_element(),
    }
}

fn tooltip_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy address"
}

fn text_when(is_shown: bool, text: &'static str) -> &'static str {
    if is_shown {
        return text;
    }
    ""
}

pub struct CopyEmail {
    key: Key,
    email: &'static str,
}

component!(CopyEmail);
ndekoui_gpui::default_new!(CopyEmail);

#[allow(dead_code)]
impl CopyEmail {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            email: "",
        }
    }

    pub fn email(mut self, email: &'static str) -> Self {
        self.email = email;
        self
    }
}

impl RenderOnce for CopyEmail {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { email, .. } = self;

        let is_copied = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let icon_variants = icon_variants_of(should_reduce_motion());
        let glyph = copy_glyph_of(is_copied());
        let swap = use_swap(window, cx, &glyph, |glyph: &&'static str| *glyph);
        let swap_rows = swap.rows();
        let number_value = 0u32;
        let look = cn([
            button_variants(ButtonVariant::Ghost, ButtonSize::IconSm),
            Look::new().text_color(theme().muted_foreground),
        ]);
        let text = tooltip_label_of(is_copied());
        let text_2 = text_when(is_copied(), "Email address copied");
        let copy_email = {
            let email = email;
            let is_copied = is_copied.clone();
            move |_| {
                spawn({
                    let email = email;
                    let is_copied = is_copied.clone();
                    async move {
                        let has_written = write_text(email.to_string()).await;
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
            .look(Look::new().flex().items_center().gap_1())
            .child(
                html::anchor()
                    .look(
                        Look::new()
                            .text_color(theme().primary_ink)
                            .rounded(theme().radius_sm)
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .hover(|look| look.underline())
                            .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25))),
                    )
                    .href(format!("mailto:{email}"))
                    .child(email),
            )
            .child(
                Tooltip::new()
                    .child(
                        TooltipTrigger::new()
                            .look(look)
                            .delay(number_value)
                            .aria_label(format!("Copy {email}"))
                            .on_click(copy_email)
                            .children(swap_rows.into_iter().map(|row| {
                                SwapRow::new(row.presence, icon_variants)
                                    .key(row.key)
                                    .glyph(row.item)
                            })),
                    )
                    .child(TooltipContent::new().child(text)),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .role(Role::Status)
                    .child(text_2),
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
