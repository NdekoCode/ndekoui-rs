use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_cleanup_effect};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{DownloadIcon, LoaderCircleIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const UPDATE_DURATION_MS: u64 = 2000;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHIFT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const SWAP_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const SWAP_VARIANTS: PresenceMotion = PresenceMotion {
    initial: SWAP_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: SWAP_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const LABEL_HIDDEN: Target = Target {
    opacity: Some(0.0),
    blur: Some(2.0),
    ..Target::NONE
};

const LABEL_VARIANTS: PresenceMotion = PresenceMotion {
    initial: LABEL_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: LABEL_HIDDEN,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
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

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn update_label_of(is_updating: bool) -> &'static str {
    if is_updating {
        return "Updating…";
    }
    "Update now"
}

fn glyph_of(is_updating: bool) -> AnyElement {
    if is_updating {
        return LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element();
    }
    DownloadIcon::new().into_any_element()
}

pub struct Banner12 {
    key: Key,
}

component!(Banner12);
ndekoui_gpui::default_new!(Banner12);

#[allow(dead_code)]
impl Banner12 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Banner12 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_updating = use_signal(window, cx, || false);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let swap_motion = swap_variants_of(reduce);
        let label_motion = label_variants_of(reduce);
        let current = is_updating();
        let slide = use_layout_slide(window, cx);
        slide.follow(update_label_of(current), &SHIFT_TRANSITION, reduce);
        use_cleanup_effect(window, cx, {
            let is_updating = is_updating.clone();
            move || {
                if !is_updating() {
                    return;
                }
                let timeout = start_timeout(
                    {
                        let is_updating = is_updating.clone();
                        move || is_updating.set(false)
                    },
                    UPDATE_DURATION_MS,
                );
                on_cleanup(move || timeout.clear());
            }
        });
        let icons = use_swap(window, cx, &current, |is_updating: &bool| *is_updating);
        let icon_rows = icons.rows();
        let labels = use_swap(window, cx, &current, |is_updating: &bool| *is_updating);
        let label_rows = labels.rows();
        let start_update = move |_| is_updating.set(true);
        div()
            .look(
                Look::new()
                    .bg(theme().info.opacity(0.1))
                    .text_color(theme().info_foreground)
                    .ring(theme().hairline, theme().info.opacity(0.2))
                    .w_full()
                    .rounded(theme().radius_xl)
                    .px_4()
                    .py_3(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .justify_center()
                            .gap_x_4()
                            .gap_y_2(),
                    )
                    .child(
                        html::inline()
                            .look(Look::new().text_size(px(13.0)))
                            .child(
                                div()
                                    .look(Look::new().font_weight(FontWeight::MEDIUM))
                                    .child("v2.1.0"),
                            )
                            .child(
                                div()
                                    .look(Look::new().mx_2().opacity(0.6))
                                    .data("aria-hidden", true)
                                    .child("•"),
                            )
                            .child("New features and improvements available"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().min_w(rems(7.0)))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .on_click(start_update)
                            .disabled(current)
                            .focusable_when_disabled(true)
                            .child(
                                div()
                                    .look(Look::new().relative().ml_neg_0p5().flex())
                                    .children(icon_rows.into_iter().map(|row| {
                                        IconRow::new(row.presence, swap_motion)
                                            .key(row.key.to_string())
                                            .is_updating(row.item)
                                    })),
                            )
                            .child(div().look(Look::new().relative().flex()).children(
                                label_rows.into_iter().map(|row| {
                                    LabelRow::new(row.presence, label_motion)
                                        .key(row.key.to_string())
                                        .is_updating(row.item)
                                }),
                            )),
                    ),
            )
    }
}

struct IconRow {
    key: Key,
    is_updating: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(IconRow);

impl IconRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_updating: false,
            presence,
            motion,
        }
    }

    pub fn is_updating(mut self, is_updating: bool) -> Self {
        self.is_updating = is_updating;
        self
    }
}

impl RenderOnce for IconRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_updating,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(glyph_of(is_updating))
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    is_updating: bool,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            is_updating: false,
            presence,
            motion,
        }
    }

    pub fn is_updating(mut self, is_updating: bool) -> Self {
        self.is_updating = is_updating;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_updating,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let label = update_label_of(is_updating);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(label)
            .carried(presence)
    }
}
