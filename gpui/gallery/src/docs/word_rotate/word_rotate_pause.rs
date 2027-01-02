use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::word_rotate::WordRotate;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

const CITIES: [&str; 5] = ["Kinshasa", "Lisbon", "Nairobi", "Osaka", "Toronto"];

const SWAP_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SHRUNK: Target = Target {
    opacity: Some(0.0),
    scale: Some(0.6),
    blur: Some(2.0),
    ..Target::NONE
};

const FULL_SIZE: Target = Target {
    opacity: Some(1.0),
    scale: Some(1.0),
    blur: Some(0.0),
    ..Target::NONE
};

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const OPAQUE: Target = Target {
    opacity: Some(1.0),
    ..Target::NONE
};

const ICON_SWAP: PresenceMotion = PresenceMotion {
    initial: SHRUNK,
    animate: FULL_SIZE,
    exit: SHRUNK,
    transition: SWAP_TRANSITION,
    delay: 0.0,
    exit_transition: SWAP_TRANSITION,
    exit_delay: 0.0,
};

const ICON_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: OPAQUE,
    exit: FADED,
    ..ICON_SWAP
};

fn icon_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ICON_FADE;
    }
    ICON_SWAP
}

fn key_of_paused(is_paused: &bool) -> bool {
    *is_paused
}

struct ControlIcon {
    key: Key,
    presence: PresenceRow,
    is_paused: bool,
    motion: PresenceMotion,
}

component!(ControlIcon);

impl ControlIcon {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            presence,
            is_paused: false,
            motion,
        }
    }

    pub fn is_paused(mut self, is_paused: bool) -> Self {
        self.is_paused = is_paused;
        self
    }
}

impl RenderOnce for ControlIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            presence,
            is_paused,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);

        div()
            .look(cn([Look::new().flex(), presence.look()]))
            .map(|parent| {
                if is_paused {
                    return parent.child(PlayIcon::new());
                }
                parent.child(PauseIcon::new())
            })
            .carried(presence)
    }
}

pub struct WordRotatePause {
    key: Key,
}

component!(WordRotatePause);
ndekoui_gpui::default_new!(WordRotatePause);

#[allow(dead_code)]
impl WordRotatePause {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WordRotatePause {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_paused = use_signal(window, cx, || false);
        let paused = is_paused();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = icon_motion_of(should_reduce_motion());
        let icons = use_swap(window, cx, &paused, key_of_paused);
        let rows = icons.rows();
        let cities = CITIES.map(str::to_string);

        div()
            .look(Look::new().flex().items_center().gap_3())
            .child(
                html::inline()
                    .look(
                        Look::new()
                            .text_color(theme().foreground)
                            .text_lg()
                            .line_height(rems(1.75))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Shipping from ")
                    .child(WordRotate::new().words(cities.to_vec()).paused(paused)),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::IconSm)
                    .aria_label("Pause the city names")
                    .aria_pressed(paused)
                    .on_click(move |_| is_paused.toggle())
                    .children(rows.into_iter().map(|row| {
                        ControlIcon::new(row.presence, motion)
                            .key(row.key.to_string())
                            .is_paused(row.item)
                    })),
            )
    }
}
