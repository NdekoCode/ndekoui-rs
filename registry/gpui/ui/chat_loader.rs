use gpui::Role;
use ndekoui_gpui::motion::{
    Carry, EASE_IN_OUT, KeyframeLoop, LoopTiming, LoopValue, use_keyframe_loop,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::spinner::Spinner;

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoaderSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LoaderVariant {
    #[default]
    Spinner,
    Dots,
    Pulse,
    Bars,
    Text,
}

const DEFAULT_LABEL: &str = "Thinking";

const BREATH_SECONDS: f64 = 1.2;
const SLOW_BREATH_SECONDS: f64 = 2.0;
const STAGGER_SECONDS: f64 = 0.16;

const PARTS: usize = 3;
const BAR_PARTS: usize = 4;

fn breath(index: usize) -> LoopTiming {
    let position = index as f64;
    let delay = position * STAGGER_SECONDS;
    LoopTiming {
        duration: BREATH_SECONDS,
        ease: EASE_IN_OUT,
        delay,
    }
}

impl LoaderSize {
    /// The value of the size, small, medium then large.
    fn pick(self, values: [f32; 3]) -> gpui::Pixels {
        let [small, medium, large] = values;
        match self {
            Self::Sm => px(small),
            Self::Md => px(medium),
            Self::Lg => px(large),
        }
    }

    fn row(self) -> Look {
        Look::new()
            .flex()
            .w_fit()
            .items_center()
            .h(self.pick([16.0, 20.0, 24.0]))
    }

    fn text(self) -> Look {
        let look = Look::new().text_size(self.pick([12.0, 13.0, 14.0]));
        match self {
            Self::Sm => look.line_height(px(16.0)),
            Self::Md => look,
            Self::Lg => look.line_height(px(20.0)),
        }
    }
}

fn dot_plan(index: usize) -> KeyframeLoop {
    let values = [LoopValue::Opacity(vec![0.3, 1.0, 0.3])];
    KeyframeLoop::new(&values, breath(index))
}

fn pulse_plan(should_reduce_motion: bool) -> KeyframeLoop {
    let opacity = LoopValue::Opacity(vec![0.45, 1.0, 0.45]);
    if should_reduce_motion {
        return KeyframeLoop::new(&[opacity], breath(0));
    }
    let scale = LoopValue::Scale(vec![0.85, 1.0, 0.85]);
    KeyframeLoop::new(&[opacity, scale], breath(0))
}

fn bar_plan(index: usize, should_reduce_motion: bool) -> KeyframeLoop {
    if should_reduce_motion {
        let opacity = LoopValue::Opacity(vec![0.35, 1.0, 0.35]);
        return KeyframeLoop::new(&[opacity], breath(index));
    }
    let scale_y = LoopValue::ScaleY(vec![0.4, 1.0, 0.4]);
    let opacity = LoopValue::Opacity(vec![0.5, 1.0, 0.5]);
    KeyframeLoop::new(&[scale_y, opacity], breath(index))
}

fn text_plan(should_reduce_motion: bool) -> KeyframeLoop {
    if should_reduce_motion {
        return KeyframeLoop::still();
    }
    let values = [LoopValue::Opacity(vec![1.0, 0.45, 1.0])];
    let timing = LoopTiming {
        duration: SLOW_BREATH_SECONDS,
        ease: EASE_IN_OUT,
        delay: 0.0,
    };
    KeyframeLoop::new(&values, timing)
}

struct LoopedPart {
    key: Key,
    look: Look,
    plan: KeyframeLoop,
}

component!(LoopedPart);

impl LoopedPart {
    #[track_caller]
    fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            plan: KeyframeLoop::still(),
        }
    }

    fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    fn plan(mut self, plan: KeyframeLoop) -> Self {
        self.plan = plan;
        self
    }
}

impl RenderOnce for LoopedPart {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let looped = use_keyframe_loop(window, cx, &self.plan);
        div().look(cn([self.look, looped.look()])).carried(looped)
    }
}

pub struct SpinnerLoader {
    key: Key,
    size: LoaderSize,
    look: Look,
    label: SharedString,
}

component!(SpinnerLoader);
ndekoui_gpui::default_new!(SpinnerLoader);

impl SpinnerLoader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            size: LoaderSize::default(),
            look: Look::new(),
            label: SharedString::from(DEFAULT_LABEL),
        }
    }

    pub fn size(mut self, size: LoaderSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for SpinnerLoader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let side = self.size.pick([14.0, 16.0, 20.0]);
        let look = Look::new().svg_look(move |look| look.size(side));
        Spinner::new().label(self.label).look(cn([look, self.look]))
    }
}

pub struct DotsLoader {
    key: Key,
    size: LoaderSize,
    look: Look,
    label: SharedString,
}

component!(DotsLoader);
ndekoui_gpui::default_new!(DotsLoader);

impl DotsLoader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            size: LoaderSize::default(),
            look: Look::new(),
            label: SharedString::from(DEFAULT_LABEL),
        }
    }

    pub fn size(mut self, size: LoaderSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for DotsLoader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let dot = Look::new()
            .size(self.size.pick([4.0, 6.0, 8.0]))
            .rounded_full()
            .bg(theme().muted_foreground);
        let dots = (0..PARTS).map(|index| {
            LoopedPart::new()
                .key(index)
                .look(dot.clone())
                .plan(dot_plan(index))
        });
        div()
            .id("dots")
            .role(Role::Status)
            .aria_label(self.label)
            .look(cn([self.size.row().gap_1(), self.look]))
            .children(dots)
    }
}

pub struct PulseDotLoader {
    key: Key,
    size: LoaderSize,
    look: Look,
    label: SharedString,
}

component!(PulseDotLoader);
ndekoui_gpui::default_new!(PulseDotLoader);

impl PulseDotLoader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            size: LoaderSize::default(),
            look: Look::new(),
            label: SharedString::from(DEFAULT_LABEL),
        }
    }

    pub fn size(mut self, size: LoaderSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for PulseDotLoader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let plan = pulse_plan(use_prefers_reduced_motion(cx));
        let dot = Look::new()
            .size(self.size.pick([8.0, 10.0, 12.0]))
            .rounded_full()
            .bg(theme().primary);
        div()
            .id("pulse")
            .role(Role::Status)
            .aria_label(self.label)
            .look(cn([self.size.row(), self.look]))
            .child(LoopedPart::new().look(dot).plan(plan))
    }
}

pub struct BarsLoader {
    key: Key,
    size: LoaderSize,
    look: Look,
    label: SharedString,
}

component!(BarsLoader);
ndekoui_gpui::default_new!(BarsLoader);

impl BarsLoader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            size: LoaderSize::default(),
            look: Look::new(),
            label: SharedString::from(DEFAULT_LABEL),
        }
    }

    pub fn size(mut self, size: LoaderSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
}

impl RenderOnce for BarsLoader {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reduces = use_prefers_reduced_motion(cx);
        let bar = Look::new()
            .h_full()
            .w(self.size.pick([2.0, 3.0, 4.0]))
            .rounded_full()
            .bg(theme().muted_foreground);
        let bars = (0..BAR_PARTS).map(|index| {
            LoopedPart::new()
                .key(index)
                .look(bar.clone())
                .plan(bar_plan(index, reduces))
        });
        div()
            .id("bars")
            .role(Role::Status)
            .aria_label(self.label)
            .look(cn([self.size.row().gap(px(2.0)), self.look]))
            .children(bars)
    }
}

pub struct TextLoader {
    key: Key,
    size: LoaderSize,
    look: Look,
    text: SharedString,
}

component!(TextLoader);
ndekoui_gpui::default_new!(TextLoader);

impl TextLoader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            size: LoaderSize::default(),
            look: Look::new(),
            text: SharedString::from(DEFAULT_LABEL),
        }
    }

    pub fn size(mut self, size: LoaderSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }
}

impl RenderOnce for TextLoader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let plan = text_plan(use_prefers_reduced_motion(cx));
        let looped = use_keyframe_loop(window, cx, &plan);
        let look = Look::new()
            .w_fit()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme().muted_foreground);
        div()
            .id("text")
            .role(Role::Status)
            .aria_label(self.text.clone())
            .look(cn([look, self.size.text(), self.look, looped.look()]))
            .child(self.text)
    }
}

pub struct Loader {
    key: Key,
    variant: LoaderVariant,
    size: LoaderSize,
    text: SharedString,
    look: Look,
}

component!(Loader);
ndekoui_gpui::default_new!(Loader);

impl Loader {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            variant: LoaderVariant::default(),
            size: LoaderSize::default(),
            text: SharedString::from(DEFAULT_LABEL),
            look: Look::new(),
        }
    }

    pub fn variant(mut self, variant: LoaderVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: LoaderSize) -> Self {
        self.size = size;
        self
    }

    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Loader {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let size = self.size;
        let text = self.text;
        let look = self.look;
        match self.variant {
            LoaderVariant::Dots => {
                let dots = DotsLoader::new().size(size).label(text).look(look);
                dots.into_any_element()
            }
            LoaderVariant::Pulse => {
                let dot = PulseDotLoader::new().size(size).label(text).look(look);
                dot.into_any_element()
            }
            LoaderVariant::Bars => {
                let bars = BarsLoader::new().size(size).label(text).look(look);
                bars.into_any_element()
            }
            LoaderVariant::Text => {
                let text = TextLoader::new().size(size).text(text).look(look);
                text.into_any_element()
            }
            LoaderVariant::Spinner => {
                let spinner = SpinnerLoader::new().size(size).label(text).look(look);
                spinner.into_any_element()
            }
        }
    }
}
