use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::icons::{CheckIcon, LoaderCircleIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_layout_slide,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHIFT_TRANSITION: Transition = Transition::spring(0.3, 0.0);

const ICON_HIDDEN: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const ICON_VARIANTS: PresenceMotion = PresenceMotion {
    initial: ICON_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: ICON_HIDDEN,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubmitIcon {
    Loader,
    Check,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubmitView {
    pub key: &'static str,
    pub icon: Option<SubmitIcon>,
    pub label: String,
}

fn icon_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    ICON_VARIANTS
}

fn label_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    LABEL_VARIANTS
}

fn icon_rows_of(view: &SubmitView) -> Vec<(&'static str, SubmitIcon)> {
    let Some(icon) = view.icon else {
        return Vec::new();
    };
    vec![(view.key, icon)]
}

pub struct SubmitContent {
    key: Key,
    view: SubmitView,
}

roots!(SubmitContent);

#[allow(dead_code)]
impl SubmitContent {
    #[track_caller]
    pub fn new(view: SubmitView) -> Self {
        Self {
            key: Key::here(),
            view,
        }
    }
}

impl RenderRoots for SubmitContent {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self { view, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let icon_motion = icon_variants_of(reduce);
        let label_motion = label_variants_of(reduce);
        let slide = use_layout_slide(window, cx);
        slide.follow(view.key, &SHIFT_TRANSITION, reduce);
        let icon_rows = icon_rows_of(&view);
        let icons = use_presence_list(
            window,
            cx,
            &icon_rows,
            |row: &(&'static str, SubmitIcon)| row.0,
            PresenceMode::PopLayout,
        );
        let icon_list = icons.rows();
        let labels = use_swap(window, cx, &view, |view: &SubmitView| view.key);
        let label_list = labels.rows();
        Roots::new()
            .children(
                icon_list
                    .into_iter()
                    .map(|row| IconRow::new(row.item.1, row.presence, icon_motion).key(row.key)),
            )
            .child(
                div()
                    .look(Look::new().relative().flex())
                    .children(label_list.into_iter().map(|row| {
                        LabelRow::new(row.presence, label_motion)
                            .key(row.key)
                            .label(row.item.label.clone())
                    })),
            )
    }
}

struct IconRow {
    key: Key,
    icon: SubmitIcon,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(IconRow);

impl IconRow {
    #[track_caller]
    pub fn new(icon: SubmitIcon, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            icon,
            presence,
            motion,
        }
    }
}

impl RenderOnce for IconRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            icon,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let glyph = match icon {
            SubmitIcon::Loader => LoaderCircleIcon::new()
                .look(Look::new().animate(Animation::Spin))
                .into_any_element(),
            SubmitIcon::Check => CheckIcon::new().into_any_element(),
        };
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(glyph)
            .carried(presence)
    }
}

struct LabelRow {
    key: Key,
    label: String,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(LabelRow);

impl LabelRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            label: String::new(),
            presence,
            motion,
        }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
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
        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .child(label)
            .carried(presence)
    }
}
