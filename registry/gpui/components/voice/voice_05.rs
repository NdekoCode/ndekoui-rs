use gpui::canvas;
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::lib::demonstration::{
    PRESS_LEAD_MS, hold, pressed_quiet_of, spoken_unless, use_press,
};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::canvas::paint_spokes;
use super::parts::ring_geometry::{
    RingBar, RingSpec, SoundRingSize, lap_lift_of, ring_bar_of, ring_spec_of, ring_style_of,
    still_lift_of,
};
use super::parts::use_play_while_seen::use_play_while_seen;
use super::parts::use_ring_motion::{RingMotion, use_ring_motion};

fn ring_look() -> Look {
    Look::new()
        .text_color(theme().primary)
        .relative()
        .flex_shrink_0()
}

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

const LISTEN: &str = "listen";

fn hidden_of(is_named: bool) -> Option<&'static str> {
    if is_named {
        return None;
    }
    Some("true")
}

fn state_word_of(is_active: bool) -> &'static str {
    if is_active {
        return "Listening";
    }
    "Idle"
}

fn state_words() -> Vec<String> {
    vec!["Idle".to_string(), "Listening".to_string()]
}

fn lift_of(index: usize, spec: RingSpec, motion: RingMotion, shows_still: bool) -> f64 {
    if shows_still {
        return still_lift_of(index, spec.bars);
    }
    motion.strength * lap_lift_of(index, spec.bars, motion.lap)
}

fn bars_of(spec: RingSpec, motion: RingMotion, shows_still: bool) -> Vec<RingBar> {
    let indexes = 0..spec.bars;
    let bars = indexes.map(|index| {
        let lift = lift_of(index, spec, motion, shows_still);
        ring_bar_of(index, spec, lift)
    });
    bars.collect()
}

fn ring_drawing(bars: Vec<RingBar>, width: f64) -> impl IntoElement {
    let drawing = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| {
            let color = window.text_style().color;
            for bar in &bars {
                let shade = color.opacity(bar.opacity as f32);
                paint_spokes(window, bounds.center(), &[bar.spoke], width, shade);
            }
        },
    );
    drawing.size_full()
}

struct SoundRing {
    key: Key,
    is_active: bool,
    size: SoundRingSize,
    label: Option<String>,
}

component!(SoundRing);

impl SoundRing {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_active: false,
            size: Default::default(),
            label: None,
        }
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn size(mut self, size: SoundRingSize) -> Self {
        self.size = size;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for SoundRing {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_active,
            size,
            label,
            ..
        } = self;

        let spec = ring_spec_of(size);
        let seen = use_play_while_seen(window, cx);
        let motion = use_ring_motion(window, cx, seen, is_active);
        let shows_still = is_active && seen.is_still;
        let bars = bars_of(spec, motion, shows_still);
        let role = label.as_ref().map(|_| "img");
        let hidden = hidden_of(label.is_some());
        div()
            .look(cn([ring_style_of(spec), ring_look()]))
            .data("aria-hidden", hidden.is_some())
            .when_some(role.and_then(html::role_named), |parent, role| {
                parent.role(role)
            })
            .when_some(label, |parent, text| parent.aria_label(text))
            .child(ring_drawing(bars, spec.width))
            .child(seen.probe())
    }
}

pub struct Voice05 {
    key: Key,
}

component!(Voice05);
ndekoui_gpui::default_new!(Voice05);

#[allow(dead_code)]
impl Voice05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Voice05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_active = use_signal(window, cx, || true);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let autoplay = use_autoplay(
            window,
            cx,
            vec![
                AutoplayStep::new(5200.0, {
                    let press = press.clone();
                    move || press.call(LISTEN)
                }),
                AutoplayStep::new(PRESS_LEAD, move || is_active.set(false)),
                AutoplayStep::new(2200.0, move || press.call(LISTEN)),
                AutoplayStep::new(PRESS_LEAD, move || is_active.set(true)),
                AutoplayStep::new(2600.0, hold),
            ],
            AutoplayOptions::new()
                .loop_after(600.0)
                .on_reset(move || is_active.set(true)),
        );
        let kept = use_kept_height(window, cx);
        let active = is_active();
        let state_word = state_word_of(active);
        let message = spoken_unless(autoplay.is_autoplaying(), state_word).to_string();
        let is_pressed = pressed() == Some(LISTEN);
        let button_look = cn([
            Look::new().size(rems(3.5)).p_0(),
            pressed_quiet_of(is_pressed),
        ]);
        let toggle = move |_| is_active.set(!active);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .w_full()
                    .max_w(rems(22.0))
                    .flex_col()
                    .items_center()
                    .gap_4(),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().card)
                            .ring(theme().hairline, theme().border)
                            .flex()
                            .w_full()
                            .flex_col()
                            .items_center()
                            .gap_6()
                            .rounded(theme().radius_xl)
                            .px_4()
                            .py_6()
                            .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                                .blur_radius(px(2.0))]),
                    )
                    .child(
                        SoundRing::new()
                            .size(SoundRingSize::Lg)
                            .is_active(active)
                            .label(state_word),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_full()
                                    .items_center()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .min_w_0()
                                            .items_center()
                                            .gap_2()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(
                                        SoundRing::new().size(SoundRingSize::Sm).is_active(active),
                                    )
                                    .child(WordRoll::new().text(state_word).labels(state_words())),
                            )
                            .child(
                                Button::new()
                                    .look(button_look)
                                    .r#type("button")
                                    .variant(ButtonVariant::Outline)
                                    .aria_label("Listen")
                                    .aria_pressed(active)
                                    .on_click(toggle)
                                    .child(
                                        SoundRing::new().size(SoundRingSize::Md).is_active(active),
                                    ),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message))
            .child(autoplay.probe())
            .child(kept.probe())
    }
}
