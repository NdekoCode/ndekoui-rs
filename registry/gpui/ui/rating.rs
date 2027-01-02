#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{KeyDownEvent, Pixels, Role};
use ndekoui_gpui::icons::StarIcon;
use ndekoui_gpui::prelude::*;

const STAR_INSET: Pixels = px(2.0);

const STAR_RAISED: f32 = 1.1;

fn root_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_fit()
        .flex_shrink_0()
        .items_center()
        .rounded(theme().radius_md)
}

fn interactive_look() -> Look {
    let halo = theme().ring.opacity(0.25);
    Look::new()
        .cursor_pointer()
        .focus_visible(move |look| look.ring(px(3.0), halo))
}

fn disabled_look() -> Look {
    Look::new().pointer_events_none().opacity(0.5)
}

fn star_ink(color: Hsla) -> Look {
    Look::new().size_full().text_color(color).fill(color)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RatingStep {
    #[default]
    Full,
    Half,
}

impl RatingStep {
    fn amount(self) -> f64 {
        match self {
            Self::Full => 1.0,
            Self::Half => 0.5,
        }
    }

    /// The shares of a star that can be picked, from left to right.
    fn hits(self) -> &'static [f64] {
        match self {
            Self::Full => &[1.0],
            Self::Half => &[0.5, 1.0],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RatingSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl RatingSize {
    fn height(self) -> Pixels {
        match self {
            Self::Sm => px(16.0),
            Self::Default => px(20.0),
            Self::Lg => px(32.0),
        }
    }

    fn width(self) -> Pixels {
        self.height() + STAR_INSET * 2.0
    }
}

fn plain_number_of(value: f64) -> String {
    let tenths = (value * 10.0).round() / 10.0;
    format!("{tenths}")
}

pub fn rating_text_of(value: f64, max: u32) -> String {
    if value <= 0.0 {
        return "Not rated".to_string();
    }
    let shown = plain_number_of(value);
    format!("{shown} out of {max}")
}

fn filled_share_of(shown: f64, position: u32) -> f32 {
    let filled = shown - f64::from(position);
    let share = filled.clamp(0.0, 1.0);
    share as f32
}

fn next_rating_of(key: &str, value: f64, step: f64, max: u32) -> Option<f64> {
    let highest = f64::from(max);
    let next = match key {
        "right" | "up" => value + step,
        "left" | "down" => value - step,
        "home" => 0.0,
        "end" => highest,
        _ => key.parse::<u32>().ok().map(f64::from)?,
    };
    Some(next.clamp(0.0, highest))
}

fn chosen_of(current: f64, picked: f64) -> f64 {
    if current == picked {
        return 0.0;
    }
    picked
}

fn raised_look(preview: Option<f64>, position: u32) -> Look {
    let look = Look::new()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition().scale(1.0));
    let is_under_pointer = preview.is_some_and(|preview| preview.ceil() == f64::from(position + 1));
    if is_under_pointer {
        return look.scale(STAR_RAISED);
    }
    look.scale(1.0)
}

fn star(
    position: u32,
    shown: f64,
    size: RatingSize,
    raised: Look,
) -> impl ParentElement + IntoElement {
    let look = Look::new()
        .relative()
        .flex()
        .flex_shrink_0()
        .h(size.height())
        .w(size.width())
        .px(STAR_INSET);
    let base = StarIcon::new().look(star_ink(theme().foreground.opacity(0.15)));
    let share = filled_share_of(shown, position);
    let full = div()
        .h(size.height())
        .w(size.width())
        .px(STAR_INSET)
        .child(StarIcon::new().look(star_ink(theme().warning)));
    let fill = div()
        .absolute()
        .top_0()
        .left_0()
        .h_full()
        .w(relative(share))
        .overflow_hidden()
        .child(full);
    div().look(cn([look, raised])).child(base).child(fill)
}

pub struct Rating {
    key: Key,
    label: SharedString,
    value: Option<f64>,
    default_value: f64,
    max: u32,
    step: RatingStep,
    size: RatingSize,
    read_only: bool,
    disabled: bool,
    on_value_change: Option<Callback<f64>>,
    look: Look,
}

component!(Rating);
ndekoui_gpui::default_new!(Rating);

impl Rating {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: SharedString::default(),
            value: None,
            default_value: 0.0,
            max: 5,
            step: RatingStep::default(),
            size: RatingSize::default(),
            read_only: false,
            disabled: false,
            on_value_change: None,
            look: Look::new(),
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }

    pub fn value(mut self, value: impl Into<Option<f64>>) -> Self {
        self.value = value.into();
        self
    }

    pub fn default_value(mut self, default_value: f64) -> Self {
        self.default_value = default_value;
        self
    }

    pub fn max(mut self, max: u32) -> Self {
        self.max = max;
        self
    }

    pub fn step(mut self, step: RatingStep) -> Self {
        self.step = step;
        self
    }

    pub fn size(mut self, size: RatingSize) -> Self {
        self.size = size;
        self
    }

    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(f64) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(on_value_change));
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Rating {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_value = self.default_value;
        let own_value = use_signal(window, cx, || default_value);
        let preview = use_signal(window, cx, || None::<f64>);
        let max = self.max;
        let size = self.size;
        let current = self.value.unwrap_or(own_value.get());
        let text = rating_text_of(current, max);
        if self.read_only {
            let stars = (0..max).map(|position| star(position, current, size, Look::new()));
            return div()
                .id("rating")
                .role(Role::Image)
                .aria_label(format!("{}: {text}", self.label))
                .look(cn([root_look(), self.look]))
                .children(stars);
        }
        let on_value_change = self.on_value_change;
        let commit = Callback::new(move |next: f64| {
            own_value.set(next);
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(next);
            }
        });
        let commit_key = commit.clone();
        let step = self.step;
        let press_key = move |event: &KeyDownEvent, _: &mut Window, cx: &mut App| {
            let key = &event.keystroke.key;
            let Some(next) = next_rating_of(key, current, step.amount(), max) else {
                return;
            };
            cx.stop_propagation();
            commit_key.call(next);
        };
        let shown = preview.get().unwrap_or(current);
        let hits = step.hits();
        let hit_width = relative(1.0 / hits.len() as f32);
        let stars = (0..max).map(|position| {
            let areas = hits.iter().copied().enumerate().map(|(index, share)| {
                let picked = f64::from(position) + share;
                let commit = commit.clone();
                let left = index as f32 / hits.len() as f32;
                div()
                    .id(("hit", position as usize * hits.len() + index))
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(relative(left))
                    .w(hit_width)
                    .on_hover(move |is_over, _, _| {
                        if *is_over {
                            preview.set(Some(picked));
                        }
                    })
                    .on_click(move |_, _, _| {
                        preview.set(None);
                        commit.call(chosen_of(current, picked));
                    })
            });
            star(position, shown, size, raised_look(preview.get(), position)).children(areas)
        });
        let mut look = cn([root_look(), interactive_look()]);
        if self.disabled {
            look = cn([look, disabled_look()]);
        }
        let is_enabled = !self.disabled;
        div()
            .id("rating")
            .role(Role::Slider)
            .aria_label(self.label)
            .aria_min_numeric_value(0.0)
            .aria_max_numeric_value(f64::from(max))
            .aria_numeric_value(current)
            .aria_value(text)
            .when(is_enabled, |rating| {
                rating.tab_index(0).on_key_down(press_key)
            })
            .on_hover(move |is_over, _, _| {
                let has_left = !*is_over;
                if has_left {
                    preview.set(None);
                }
            })
            .look(cn([look, self.look]))
            .children(stars)
    }
}
