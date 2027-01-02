use ndekoui_gpui::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::button::Button;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SaveStatus {
    Idle,
    Saving,
    Saved,
}

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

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

pub fn swap_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SWAP_VARIANTS
}

fn label_of(status: SaveStatus, idle_label: &'static str) -> &'static str {
    if status == SaveStatus::Saving {
        return "Saving";
    }
    if status == SaveStatus::Saved {
        return "Saved";
    }
    idle_label
}

fn busy_look_of(is_busy: bool) -> Look {
    if is_busy {
        return Look::new()
            .disabled(|look| look.opacity(1.0))
            .when_data("disabled", |look| look.opacity(1.0));
    }
    Look::new()
}

fn glyphs_of(status: SaveStatus) -> Vec<SaveStatus> {
    if status == SaveStatus::Idle {
        return Vec::new();
    }
    vec![status]
}

fn glyph_view_of(status: SaveStatus) -> AnyElement {
    if status == SaveStatus::Saving {
        return LoaderCircleIcon::new()
            .look(Look::new().animate(Animation::Spin))
            .into_any_element();
    }
    CheckIcon::new().into_any_element()
}

struct GlyphRow {
    key: Key,
    status: SaveStatus,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(GlyphRow);

impl GlyphRow {
    #[track_caller]
    pub fn new(status: SaveStatus, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            status,
            presence,
            motion,
        }
    }
}

impl RenderOnce for GlyphRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let glyph = glyph_view_of(status);
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(glyph)
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    label: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: "",
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for LabelRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            label,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        div().look(presence.look()).child(label).carried(presence)
    }
}

pub struct SaveButton {
    key: Key,
    status: SaveStatus,
    idle_label: &'static str,
    disabled: bool,
    on_save: EventHandler<()>,
}

component!(SaveButton);

#[allow(dead_code)]
impl SaveButton {
    #[track_caller]
    pub fn new(status: SaveStatus) -> Self {
        Self {
            key: Key::here(),
            status,
            idle_label: "",
            disabled: false,
            on_save: Callback::new(|_| {}),
        }
    }

    pub fn idle_label(mut self, idle_label: &'static str) -> Self {
        self.idle_label = idle_label;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_save(mut self, on_save: impl Fn(()) + 'static) -> Self {
        self.on_save = Callback::new(on_save);
        self
    }
}

impl RenderOnce for SaveButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            status,
            idle_label,
            disabled,
            on_save,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = swap_variants_of(should_reduce_motion());
        let is_busy = status != SaveStatus::Idle;
        let is_disabled = disabled || is_busy;
        let busy_look = busy_look_of(is_busy);
        let glyph_rows = glyphs_of(status);
        let glyphs = use_presence_list(
            window,
            cx,
            &glyph_rows,
            |glyph: &SaveStatus| *glyph,
            PresenceMode::PopLayout,
        );
        let glyph_list = glyphs.rows();
        let label = label_of(status, idle_label);
        let labels = use_swap(window, cx, &label, |label: &&'static str| *label);
        let label_list = labels.rows();
        Button::new()
            .look(busy_look)
            .disabled(is_disabled)
            .focusable_when_disabled(true)
            .on_click(move |_| on_save.call(()))
            .child(
                AnimatedSize::new()
                    .r#as(AnimatedSizeAs::Span)
                    .axis(SizeAxis::Width)
                    .content_look(Look::new().relative().flex().items_center().gap_1p5())
                    .children(glyph_list.into_iter().map(|row| {
                        GlyphRow::new(row.item, row.presence, variants)
                            .key(format!("{:?}", row.key))
                    }))
                    .children(label_list.into_iter().map(|row| {
                        LabelRow::new(row.presence, variants)
                            .key(row.key)
                            .label(row.item)
                    })),
            )
    }
}
