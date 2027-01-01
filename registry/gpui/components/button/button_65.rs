use gpui::{Bounds, ClickEvent, Pixels, Point, point};
use ndekoui_gpui::effect::{on_cleanup, start_timeout, use_reactive_cleanup_effect};
use ndekoui_gpui::frames::{BoxProbe, use_box, use_running_time};
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{CubicBezier, Transition, use_moving_value};
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::in_dark;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, pressed_quiet_of, use_press};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

#[derive(Clone, Copy, Debug, PartialEq)]
enum RevealMode {
    Circle,
    Wipe,
    Fade,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Reveal {
    id: u32,
    next_is_dark: bool,
    origin: Point<Pixels>,
    mode: RevealMode,
}

const RAYS_PATH: &str = "M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M18.7 5.3l-1.4 1.4M6.7 17.3l-1.4 1.4";

fn stage_surface_look() -> Look {
    Look::new()
        .bg(theme().background)
        .text_color(theme().foreground)
}

const BAR_HEIGHTS: [fn() -> Look; 7] = [
    || Look::new().h_6(),
    || Look::new().h_9(),
    || Look::new().h_5(),
    || Look::new().h_11(),
    || Look::new().h_8(),
    || Look::new().h_12(),
    || Look::new().h_10(),
];

const SWITCH_LABEL: &str = "Dark theme";

const SWITCH: &str = "switch";

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn value_of(mode: RevealMode) -> &'static str {
    match mode {
        RevealMode::Circle => "circle",
        RevealMode::Wipe => "wipe",
        RevealMode::Fade => "fade",
    }
}

fn mode_of(value: &str) -> RevealMode {
    match value {
        "wipe" => RevealMode::Wipe,
        "fade" => RevealMode::Fade,
        _ => RevealMode::Circle,
    }
}

fn modes() -> Vec<Segment> {
    vec![
        Segment::new("circle", "Circle"),
        Segment::new("wipe", "Wipe"),
        Segment::new("fade", "Fade"),
    ]
}

const REVEAL_MS: u64 = 520;

/// GPUI clips to a box: the disc that uncovers the page is cut in strips of this height.
const STRIP_HEIGHT: f32 = 4.0;

const TURN_TO_MOON: Transition = Transition::tween(0.3, CubicBezier::new(0.23, 1.0, 0.32, 1.0));

/// The sun at 0, the moon at 1: the disc grows, a second one bites it, the rays turn away.
fn sun_moon_svg(share: f64, ink: Hsla) -> String {
    let color = paint::hex(ink);
    let opacity = ink.a;
    let bite_x = 24.0 - 6.0 * share;
    let bite_y = -2.0 + 8.0 * share;
    let radius = 5.0 * (1.0 + 0.8 * share);
    let ray_scale = 1.0 - 0.5 * share;
    let ray_turn = 90.0 * share;
    let ray_opacity = 1.0 - share;
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" opacity="{opacity}"><mask id="bite" maskUnits="userSpaceOnUse" x="0" y="0" width="24" height="24"><rect width="24" height="24" fill="white"/><circle cx="{bite_x}" cy="{bite_y}" r="8.5" fill="black"/></mask><g mask="url(#bite)"><circle cx="12" cy="12" r="{radius}" fill="{color}"/></g><path d="{RAYS_PATH}" fill="none" stroke="{color}" stroke-width="1.75" stroke-linecap="round" opacity="{ray_opacity}" transform="translate(12 12) rotate({ray_turn}) scale({ray_scale}) translate(-12 -12)"/></svg>"##
    )
}

struct SunMoonIcon {
    key: Key,
    is_dark: bool,
}

component!(SunMoonIcon);

impl SunMoonIcon {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_dark: false,
        }
    }

    pub fn is_dark(mut self, is_dark: bool) -> Self {
        self.is_dark = is_dark;
        self
    }
}

impl RenderOnce for SunMoonIcon {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let target = f64::from(u8::from(self.is_dark));
        let share = use_moving_value(window, cx, target, &TURN_TO_MOON, 0.0);
        div()
            .look(Look::new().size(px(18.0)))
            .child(paint::picture(move |_, ink| sun_moon_svg(share, ink)))
    }
}

fn center_of(place: BoxProbe) -> Point<Pixels> {
    let bounds = place.get().unwrap_or_default();
    bounds.center()
}

/// Where a pointer pressed the button. A key presses its middle.
fn press_place_of(event: &ClickEvent, place: BoxProbe) -> Point<Pixels> {
    match event {
        ClickEvent::Keyboard(_) => center_of(place),
        _ => event.position(),
    }
}

struct ThemeSwitch {
    key: Key,
    is_dark: bool,
    on_dark_change: Callback<(bool, Point<Pixels>)>,
    place: BoxProbe,
    look: Option<Look>,
}

component!(ThemeSwitch);

impl ThemeSwitch {
    #[track_caller]
    pub fn new(place: BoxProbe) -> Self {
        Self {
            key: Key::here(),
            is_dark: false,
            on_dark_change: Callback::new(|_| {}),
            place,
            look: None,
        }
    }

    pub fn is_dark(mut self, is_dark: bool) -> Self {
        self.is_dark = is_dark;
        self
    }

    pub fn on_dark_change(
        mut self,
        on_dark_change: impl Fn((bool, Point<Pixels>)) + 'static,
    ) -> Self {
        self.on_dark_change = Callback::new(on_dark_change);
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for ThemeSwitch {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_dark,
            on_dark_change,
            place,
            look,
            ..
        } = self;

        let next_is_dark = !is_dark;
        let toggle = move |event: ClickEvent| {
            let origin = press_place_of(&event, place);
            on_dark_change.call((next_is_dark, origin));
        };
        let caller_look = look.unwrap_or_default();
        let looks = cn([Look::new().text_color(theme().foreground), caller_look]);
        Button::new()
            .look(looks)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Icon)
            .aria_label(SWITCH_LABEL)
            .aria_pressed(is_dark)
            .on_click(toggle)
            .child(SunMoonIcon::new().is_dark(is_dark))
            .child(place.probe())
    }
}

fn page_in(is_dark: bool) -> AnyElement {
    if is_dark {
        return in_dark(MiniPage::new()).into_any_element();
    }
    MiniPage::new().into_any_element()
}

/// The part of the page between `left` and `right`, `top` and `bottom`.
fn page_piece(piece: Bounds<Pixels>, whole: Bounds<Pixels>, is_dark: bool) -> impl IntoElement {
    div()
        .absolute()
        .left(piece.left())
        .top(piece.top())
        .w(piece.size.width)
        .h(piece.size.height)
        .overflow_hidden()
        .child(
            div()
                .absolute()
                .left(-piece.left())
                .top(-piece.top())
                .w(whole.size.width)
                .h(whole.size.height)
                .child(page_in(is_dark)),
        )
}

/// The strips that make the disc grown to `share` of what covers the page.
fn strips_of(whole: Bounds<Pixels>, origin: Point<Pixels>, share: f32) -> Vec<Bounds<Pixels>> {
    let width = f32::from(whole.size.width);
    let height = f32::from(whole.size.height);
    let place = origin - whole.origin;
    let x = f32::from(place.x);
    let y = f32::from(place.y);
    let reach_x = x.max(width - x);
    let reach_y = y.max(height - y);
    let radius = reach_x.hypot(reach_y) * share;
    let count = (height / STRIP_HEIGHT).ceil() as usize;
    let mut strips = Vec::new();
    for index in 0..count {
        let top = index as f32 * STRIP_HEIGHT;
        let down = top + STRIP_HEIGHT / 2.0 - y;
        let half_squared = radius * radius - down * down;
        let is_outside = half_squared <= 0.0;
        if is_outside {
            continue;
        }
        let half = half_squared.sqrt();
        let left = (x - half).clamp(0.0, width).round();
        let right = (x + half).clamp(0.0, width).round();
        strips.push(Bounds::from_corners(
            point(px(left), px(top)),
            point(px(right), px(top + STRIP_HEIGHT)),
        ));
    }
    strips
}

struct RevealLayer {
    key: Key,
    reveal: Reveal,
    on_finish: Callback<bool>,
}

component!(RevealLayer);

impl RevealLayer {
    #[track_caller]
    pub fn new(reveal: Reveal) -> Self {
        Self {
            key: Key::here(),
            reveal,
            on_finish: Callback::new(|_| {}),
        }
    }

    pub fn on_finish(mut self, on_finish: impl Fn(bool) + 'static) -> Self {
        self.on_finish = Callback::new(on_finish);
        self
    }
}

impl RenderOnce for RevealLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            reveal, on_finish, ..
        } = self;

        let elapsed_ms = use_running_time(window, cx, true);
        let place = use_box(window, cx);
        let next_is_dark = reveal.next_is_dark;
        use_reactive_cleanup_effect(window, cx, (reveal.id,), move |_| {
            let on_finish = on_finish.clone();
            let timer = start_timeout(move || on_finish.call(next_is_dark), REVEAL_MS);
            on_cleanup(move || timer.clear());
        });
        let done = elapsed_ms / REVEAL_MS as f64;
        let share = Curve::OutStrong.ease(done.min(1.0) as f32);
        let layer = div()
            .look(Look::new().absolute().inset_0())
            .child(place.probe());
        match reveal.mode {
            RevealMode::Fade => layer.child(
                div()
                    .look(Look::new().size_full().opacity(share))
                    .child(page_in(next_is_dark)),
            ),
            RevealMode::Wipe => layer.child(
                div()
                    .look(Look::new().size_full().clip(0.0, 1.0 - share, 0.0, 0.0))
                    .child(page_in(next_is_dark)),
            ),
            RevealMode::Circle => {
                let whole = place.get().unwrap_or_default();
                let strips = strips_of(whole, reveal.origin, share);
                layer.children(
                    strips
                        .into_iter()
                        .map(|strip| page_piece(strip, whole, next_is_dark)),
                )
            }
        }
    }
}

struct LocalThemeStage {
    key: Key,
    is_dark: bool,
    reveal: Option<Reveal>,
    on_reveal_end: Callback<bool>,
}

component!(LocalThemeStage);

impl LocalThemeStage {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_dark: false,
            reveal: None,
            on_reveal_end: Callback::new(|_| {}),
        }
    }

    pub fn is_dark(mut self, is_dark: bool) -> Self {
        self.is_dark = is_dark;
        self
    }

    pub fn reveal(mut self, reveal: Reveal) -> Self {
        self.reveal = Some(reveal);
        self
    }

    pub fn on_reveal_end(mut self, on_reveal_end: impl Fn(bool) + 'static) -> Self {
        self.on_reveal_end = Callback::new(on_reveal_end);
        self
    }
}

impl RenderOnce for LocalThemeStage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            is_dark,
            reveal,
            on_reveal_end,
            ..
        } = self;

        let look = Look::new()
            .ring(theme().hairline, theme().foreground.opacity(0.1))
            .relative()
            .overflow_hidden()
            .rounded(theme().radius_xl);
        html::tag()
            .look(look)
            .inert(true)
            .child(page_in(is_dark))
            .when_some(reveal, |parent, current| {
                parent.child(
                    RevealLayer::new(current)
                        .key(current.id.to_string())
                        .on_finish(move |next_is_dark| on_reveal_end.call(next_is_dark)),
                )
            })
    }
}

struct MiniPage {
    key: Key,
}

component!(MiniPage);

impl MiniPage {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for MiniPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(cn([
                stage_surface_look(),
                Look::new().flex().h(rems(11.0)).flex_col().gap_3().p_4(),
            ]))
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("This week"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Illustrative figures"),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().primary)
                                    .text_color(theme().primary_foreground)
                                    .flex()
                                    .h_7()
                                    .items_center()
                                    .rounded_full()
                                    .px_3()
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Export"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().items_end().justify_between().gap_4())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(2.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child("2,480"),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().h_12().items_end().gap_1p5())
                            .children(BAR_HEIGHTS.into_iter().enumerate().map(
                                |(index, height)| {
                                    div().id(index).look(cn([
                                        Look::new()
                                            .bg(theme().primary.opacity(0.7))
                                            .w_2()
                                            .rounded(theme().radius_sm),
                                        height(),
                                    ]))
                                },
                            )),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_2())
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.06))
                                .h_3()
                                .w_1_3()
                                .rounded_full(),
                        ),
                    )
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.06))
                                .h_3()
                                .w_1_4()
                                .rounded_full(),
                        ),
                    ),
            )
    }
}

fn shown_dark_of(reveal: Option<Reveal>, is_dark: bool) -> bool {
    let Some(reveal) = reveal else {
        return is_dark;
    };
    reveal.next_is_dark
}

fn announcement_of(next_is_dark: bool) -> &'static str {
    if next_is_dark {
        return "Dark theme on";
    }
    "Dark theme off"
}

pub struct Button65 {
    key: Key,
}

component!(Button65);
ndekoui_gpui::default_new!(Button65);

#[allow(dead_code)]
impl Button65 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Button65 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mode = use_signal(window, cx, || RevealMode::Circle);
        let is_dark = use_signal(window, cx, || false);
        let reveal = use_signal(window, cx, || None::<Reveal>);
        let announcement = use_signal(window, cx, String::new);
        let reveal_count = use_hook(window, cx, || CopyValue::new(0_u32));
        let switch = use_box(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let (pressed, press) = use_press::<&'static str>(window, cx);
        let shown_is_dark = shown_dark_of(reveal(), is_dark());

        let finish_reveal = use_callback(window, cx, {
            let is_dark = is_dark.clone();
            let reveal = reveal.clone();
            move |next_is_dark: bool| {
                is_dark.set(next_is_dark);
                reveal.set(None);
            }
        });

        let change_theme = use_callback(window, cx, {
            let is_dark = is_dark.clone();
            let mode = mode.clone();
            let reveal = reveal.clone();
            move |(next_is_dark, origin): (bool, Point<Pixels>)| {
                let reduce = *should_reduce_motion.peek();
                if reduce {
                    is_dark.set(next_is_dark);
                    return;
                }
                let id = *reveal_count.peek() + 1;
                reveal_count.set(id);
                let current_mode = *mode.peek();
                let started = Reveal {
                    id,
                    next_is_dark,
                    origin,
                    mode: current_mode,
                };
                reveal.set(Some(started));
            }
        });

        let change_from_person = use_callback(window, cx, {
            let announcement = announcement.clone();
            let change_theme = change_theme.clone();
            move |(next_is_dark, origin): (bool, Point<Pixels>)| {
                change_theme.call((next_is_dark, origin));
                let message = announcement_of(next_is_dark);
                announcement.set(message.to_string());
            }
        });

        let toggle_from_demo = {
            let is_dark = is_dark.clone();
            let reveal = reveal.clone();
            move || {
                let shown = shown_dark_of(*reveal.peek(), *is_dark.peek());
                let next_is_dark = !shown;
                let origin = center_of(switch);
                change_theme.call((next_is_dark, origin));
            }
        };

        let start_over = {
            let is_dark = is_dark.clone();
            let mode = mode.clone();
            let reveal = reveal.clone();
            move || {
                mode.set(RevealMode::Circle);
                is_dark.set(false);
                reveal.set(None);
            }
        };

        let press_switch = move || press.call(SWITCH);
        let steps = vec![
            AutoplayStep::new(2200.0, press_switch.clone()),
            AutoplayStep::new(PRESS_LEAD, toggle_from_demo.clone()),
            AutoplayStep::new(3000.0, press_switch.clone()),
            AutoplayStep::new(PRESS_LEAD, toggle_from_demo.clone()),
            AutoplayStep::new(1600.0, {
                let mode = mode.clone();
                move || mode.set(RevealMode::Wipe)
            }),
            AutoplayStep::new(900.0, press_switch.clone()),
            AutoplayStep::new(PRESS_LEAD, toggle_from_demo.clone()),
            AutoplayStep::new(2800.0, press_switch.clone()),
            AutoplayStep::new(PRESS_LEAD, toggle_from_demo.clone()),
            AutoplayStep::new(1600.0, {
                let mode = mode.clone();
                move || mode.set(RevealMode::Fade)
            }),
            AutoplayStep::new(900.0, press_switch.clone()),
            AutoplayStep::new(PRESS_LEAD, toggle_from_demo.clone()),
            AutoplayStep::new(2600.0, press_switch),
            AutoplayStep::new(PRESS_LEAD, toggle_from_demo),
        ];
        let options = AutoplayOptions::new()
            .loop_after(2200.0)
            .on_reset(start_over);
        let demo = use_autoplay(window, cx, steps, options);

        let mode_value = value_of(mode());
        let is_switch_pressed = pressed() == Some(SWITCH);
        let own_switch_look = pressed_quiet_of(is_switch_pressed);
        div()
            .look(Look::new().flex().w_full().max_w_96().flex_col().gap_3())
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .child(
                        Segments::new()
                            .label("Reveal")
                            .value(mode_value)
                            .segments(modes())
                            .on_value_change(move |value: String| mode.set(mode_of(&value))),
                    )
                    .child(
                        ThemeSwitch::new(switch)
                            .look(own_switch_look)
                            .is_dark(shown_is_dark)
                            .on_dark_change(move |event| change_from_person.call(event)),
                    ),
            )
            .child(
                LocalThemeStage::new()
                    .is_dark(is_dark())
                    .when_some(reveal(), |parent, reveal| parent.reveal(reveal))
                    .on_reveal_end(move |event| finish_reveal.call(event)),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(demo.probe())
    }
}
