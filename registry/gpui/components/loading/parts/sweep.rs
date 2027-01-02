use gpui::px;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::time::now_ms;

fn block_base_look() -> Look {
    Look::new()
        .relative()
        .block()
        .overflow_hidden()
        .rounded(theme().radius_md)
        .var("sweep-light", theme().card.opacity(0.85))
        .dark(|look| look.var("sweep-light", theme().foreground.opacity(0.1)))
}

fn band_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w(px(280.0))
        .using(|look, vars| {
            look.gradient(
                90.0,
                &[
                    (vars.color("sweep-light").opacity(0.0), 0.0),
                    (vars.color("sweep-light"), 0.5),
                    (vars.color("sweep-light").opacity(0.0), 1.0),
                ],
            )
        })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SweepLight {
    Sweeping,
    #[default]
    Still,
}

#[derive(Clone, Copy)]
struct SweepContext(Signal<SweepLight>);

fn tint_of(light: SweepLight) -> Look {
    match light {
        SweepLight::Sweeping => Look::new().bg(theme().foreground.opacity(0.06)),
        SweepLight::Still => Look::new().bg(theme().foreground.opacity(0.08)),
    }
}

fn light_of(is_sweeping: bool) -> SweepLight {
    if is_sweeping {
        return SweepLight::Sweeping;
    }
    SweepLight::Still
}

struct SweepBand {
    key: Key,
}

component!(SweepBand);

impl SweepBand {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

/// Every band of the window is at the same place at the same time: one light passes over all.
impl RenderOnce for SweepBand {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let block = use_box(window, cx);
        window.request_animation_frame();
        let width = f64::from(window.viewport_size().width);
        let travel = width + BAND_WIDTH_PX;
        let turn_ms = travel / SPEED_PX_PER_MS / PASS_SHARE;
        let turn = (now_ms() / turn_ms).fract();
        let share = (turn / PASS_SHARE).min(1.0);
        let block_left = block.get().map_or(0.0, |place| f64::from(place.left()));
        let left = share * travel - BAND_WIDTH_PX - block_left;
        div()
            .absolute()
            .inset(px(0.0))
            .child(block.probe())
            .child(div().look(band_look()).left(px(left as f32)))
    }
}

pub struct SweepScope {
    key: Key,
    is_active: bool,
    children: Vec<AnyElement>,
}

component!(SweepScope);
ndekoui_gpui::default_new!(SweepScope);

#[allow(dead_code)]
impl SweepScope {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: false,
            children: Vec::new(),
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }
}

impl ParentElement for SweepScope {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SweepScope {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(window, cx)();
        let is_sweeping = self.is_active && !is_still;
        let next = light_of(is_sweeping);
        let light = use_signal(window, cx, || next);
        let has_changed = *light.peek() != next;
        if has_changed {
            light.set(next);
        }
        provide(SweepContext(light), Roots::from(self.children))
    }
}

pub struct SweepBlock {
    key: Key,
    look: Option<Look>,
}

component!(SweepBlock);
ndekoui_gpui::default_new!(SweepBlock);

#[allow(dead_code)]
impl SweepBlock {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: None,
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for SweepBlock {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, .. } = self;

        let given = try_use_context::<SweepContext>(window, cx);
        let light = given.map(|context| (context.0)());
        let light = light.unwrap_or_default();
        let is_sweeping = light == SweepLight::Sweeping;
        let caller_looks = look.unwrap_or_default();
        let looks = cn([block_base_look(), tint_of(light), caller_looks]);
        html::tag()
            .look(looks)
            .data("slot=sweep-block", true)
            .data("aria-hidden", true)
            .when(is_sweeping, |parent| parent.child(SweepBand::new()))
    }
}

const BAND_WIDTH_PX: f64 = 280.0;

const SPEED_PX_PER_MS: f64 = 0.7;

/// The part of a turn the band takes to cross the window. It waits for the rest.
const PASS_SHARE: f64 = 0.72;
