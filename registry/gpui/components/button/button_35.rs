use ndekoui_gpui::motion::{CubicBezier, Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

#[derive(Clone)]
struct AlignOption {
    value: &'static str,
    label: &'static str,
}

const OPTIONS: [AlignOption; 3] = [
    AlignOption {
        value: "left",
        label: "Left",
    },
    AlignOption {
        value: "center",
        label: "Center",
    },
    AlignOption {
        value: "right",
        label: "Right",
    },
];

const INDICATOR_TRANSITION: Transition =
    Transition::tween(0.2, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

fn indicator_look() -> Look {
    Look::new()
        .absolute()
        .inset_0()
        .z(-10)
        .rounded(theme().radius_md)
        .bg(theme().card)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08)).blur_radius(px(2.0))])
        .ring(theme().hairline, theme().foreground.opacity(0.1))
        .dark(|look| {
            look.bg(theme().foreground.opacity(0.09))
                .ring_color(theme().foreground.opacity(0.15))
        })
}

fn item_look() -> Look {
    Look::new()
        .relative()
        .h_7()
        .flex_1()
        .px_3()
        .hover(|look| look.bg(transparent_black()))
        .when_data("pressed", |look| look.bg(transparent_black()))
}

fn indicator_transition_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return Transition::Instant;
    }
    INDICATOR_TRANSITION
}

fn is_selected_in(selection: &[String], value: &str) -> bool {
    selection.iter().any(|picked| picked == value)
}

struct Indicator {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Indicator);

impl Indicator {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Indicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let mark = use_travel(window, cx, travel, transition);
        div().look(indicator_look()).carried(mark)
    }
}

pub struct Button35 {
    key: Key,
}

component!(Button35);
ndekoui_gpui::default_new!(Button35);

#[allow(dead_code)]
impl Button35 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button35 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let indicator = use_travel_group(window, cx);
        let selection = use_signal(window, cx, || vec!["left".to_string()]);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let indicator_transition = indicator_transition_of(should_reduce_motion());
        let picked = selection();
        let value = picked.clone();
        let select_option = move |next_selection: Vec<String>| {
            let has_selection = !next_selection.is_empty();
            if has_selection {
                selection.set(next_selection);
            }
        };
        ToggleGroup::new()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .flex()
                    .w_full()
                    .rounded(theme().radius_lg)
                    .p_0p5(),
            )
            .value(value)
            .on_value_change(select_option)
            .aria_label("Text alignment")
            .children(OPTIONS.iter().map(|option| {
                ToggleGroupItem::new()
                    .key(option.value)
                    .look(item_look())
                    .value(option.value)
                    .when(is_selected_in(&picked, option.value), |parent| {
                        parent.child(Indicator::new(indicator, indicator_transition))
                    })
                    .child(option.label)
            }))
    }
}
