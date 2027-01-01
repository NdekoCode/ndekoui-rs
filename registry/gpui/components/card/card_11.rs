use gpui::{Bounds, Pixels};
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::motion::{SpringOptions, use_spring_value};
use ndekoui_gpui::paint::Picture;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page, paint};

use crate::components::core::tilt::Lean;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::lib::seeded::hash_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::people::MEI;
use super::parts::pressed_shape::pressed_shape_of;
use super::parts::sample_note::SampleNote;
use super::parts::ticket::{Paper, PaperEdge, TearDirection, TearLine};
use super::parts::use_card_demo::use_card_demo;
use super::parts::use_peek::use_hover;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PassDetails {
    pub event: &'static str,
    pub venue: &'static str,
    pub date: &'static str,
    pub doors: &'static str,
    pub seat: &'static str,
    pub holder: &'static str,
    pub reference: &'static str,
}

const PERSPECTIVE_PX: f64 = 900.0;

const TILT_SPAN_DEG: f64 = 14.0;

const TILT_SPRING: SpringOptions = SpringOptions::physical(220.0, 28.0, 0.6);

/// Under this width the stub goes below the pass.
const NARROW: Pixels = px(336.0);

const SHEEN_LEAN_DEG: f32 = 12.0;

/// Room on both sides of the light for its lean.
const SHEEN_ROOM: f32 = 32.0;

const PATTERN_CELL_COUNT: u32 = 81;

const INKED_OUT_OF_FIVE: u32 = 2;

fn upright_look() -> Look {
    Look::new().below_container(NARROW, |look| look.flex_basis(relative(1.0)))
}

fn main_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .min_w_0()
        .flex_1()
        .flex_col()
        .gap_3()
        .p_4()
        .below_container(NARROW, |look| look.flex_basis(relative(1.0)))
}

fn fields_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(3)
        .gap_2()
        .below_container(NARROW, |look| {
            look.grid_columns(&[Track::Fr(1.3), Track::Fr(1.0), Track::Fr(1.0)])
        })
}

fn paper_color() -> Hsla {
    mix(theme().primary, theme().card, 0.09)
}

fn quiet_ink_look() -> Look {
    Look::new().text_color(theme().foreground.opacity(0.7))
}

fn pass_look() -> Look {
    Look::new()
        .group("pass")
        .container()
        .relative()
        .flex()
        .w_full()
        .cursor_pointer()
        .flex_wrap()
        .text_left()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .rounded(theme().radius_xl)
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(4.0), theme().background)
        })
        .active(|look| look.scale(0.98))
}

fn stub_look() -> Look {
    Look::new()
        .relative()
        .flex()
        .w_24()
        .flex_shrink_0()
        .origin(0.0, 0.0)
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .px_3()
        .py_4()
        .transition(Moves::MOVE | Moves::OPACITY, 300, Curve::OutStrong)
        .below_container(NARROW, |look| look.w_full().flex_row().gap_3().py_3())
}

fn torn_look() -> Look {
    Look::new()
        .translate(rems(0.5), rems(0.375))
        .rotate(5.0)
        .opacity(0.8)
        .below_container(NARROW, |look| {
            look.translate(px(0.0), rems(0.5)).rotate(3.0)
        })
}

fn sheen_look() -> Look {
    Look::new()
        .pointer_events_none()
        .absolute()
        .top_0()
        .bottom_0()
        .left_0()
        .w_1_3()
        .text_color(white().opacity(0.75))
        .translate_x(relative(3.3))
        .transition(Moves::MOVE, 700, Curve::InOutStrong)
        .dark(|look| look.text_color(white().opacity(0.12)))
        .starting(|look| look.translate_x(relative(-1.2)))
        .motion_reduce(|look| look.hidden())
}

/// A leaning band of light, clear on both sides.
fn sheen_light() -> Picture {
    paint::picture(|size, ink| {
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let band = width - SHEEN_ROOM * 2.0;
        let middle_x = width / 2.0;
        let middle_y = height / 2.0;
        let color = paint::hex(ink);
        let opacity = ink.a;
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}"><defs><linearGradient id="light"><stop offset="0" stop-color="{color}" stop-opacity="0"/><stop offset=".5" stop-color="{color}" stop-opacity="{opacity}"/><stop offset="1" stop-color="{color}" stop-opacity="0"/></linearGradient></defs><rect x="{SHEEN_ROOM}" width="{band}" height="{height}" fill="url(#light)" transform="translate({middle_x} {middle_y}) skewX(-{SHEEN_LEAN_DEG}) translate(-{middle_x} -{middle_y})"/></svg>"##
        )
    })
    .absolute()
    .top_0()
    .left(px(-SHEEN_ROOM))
    .right(px(-SHEEN_ROOM))
    .w_auto()
}

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

fn clamp_to_face(position: f64) -> f64 {
    position.clamp(-0.5, 0.5)
}

fn is_inked(reference: &str, cell: u32) -> bool {
    let key = format!("{reference}-{cell}");
    let seed = hash_of(&key);
    let draw = seed % 5;
    draw < INKED_OUT_OF_FIVE
}

fn ink_of(is_on: bool) -> Look {
    if is_on {
        return Look::new().bg(theme().foreground.opacity(0.85));
    }
    Look::new()
}

fn cell_look_of(reference: &str, cell: u32) -> Look {
    let is_on = is_inked(reference, cell);
    let ink = ink_of(is_on);
    cn([Look::new().rounded(px(1.0)), ink])
}

/// The pass and its stub, side by side or one above the other.
fn papers_of(is_narrow: bool, is_apart: bool) -> (Paper, Paper) {
    let paper = Paper {
        is_apart,
        ..Paper::new(paper_color())
    };
    if is_narrow {
        let main = Paper {
            bottom: PaperEdge::Torn,
            ..paper
        };
        let stub = Paper {
            top: PaperEdge::Torn,
            ..paper
        };
        return (main, stub);
    }
    let main = Paper {
        right: PaperEdge::Torn,
        ..paper
    };
    let stub = Paper {
        left: PaperEdge::Torn,
        ..paper
    };
    (main, stub)
}

fn sheen_place_look(is_narrow: bool) -> Look {
    let radius = theme().radius_xl;
    let place = Look::new()
        .pointer_events_none()
        .absolute()
        .inset_0()
        .overflow_hidden();
    if is_narrow {
        return place.rounded_t(radius);
    }
    place.rounded_l(radius)
}

fn torn_of(is_used: bool) -> Look {
    if is_used {
        return torn_look();
    }
    Look::new()
}

fn sheen_key_of(shine_count: u32) -> Option<u32> {
    let has_shone = shine_count > 0;
    has_shone.then_some(shine_count)
}

/// Moves a pass from outside: the demonstration leans it and lights it.
#[derive(Clone, Copy, PartialEq)]
pub struct PassCardHandle {
    across: Signal<f64>,
    down: Signal<f64>,
    shine_count: Signal<u32>,
}

impl PassCardHandle {
    pub fn tilt_to(&self, across: f64, down: f64) {
        let bounded_across = clamp_to_face(across);
        let bounded_down = clamp_to_face(down);
        self.across.set(bounded_across);
        self.down.set(bounded_down);
    }

    pub fn rest(&self) {
        self.tilt_to(0.0, 0.0);
    }

    pub fn shine(&self) {
        let shine_count = self.shine_count;
        *shine_count.write() += 1;
    }

    fn follow(&self, event: &PointerEvent, face: Bounds<Pixels>) {
        let place = event.client_coordinates();
        let centre = face.center();
        let from_centre_x = place.x - f64::from(centre.x);
        let from_centre_y = place.y - f64::from(centre.y);
        let across = from_centre_x / f64::from(face.size.width);
        let down = from_centre_y / f64::from(face.size.height);
        self.tilt_to(across, down);
    }
}

#[track_caller]
fn use_pass_card_handle(window: &mut Window, cx: &mut App) -> PassCardHandle {
    PassCardHandle {
        across: use_signal(window, cx, || 0.0),
        down: use_signal(window, cx, || 0.0),
        shine_count: use_signal(window, cx, || 0),
    }
}

/// How the pass leans now, on its way to where the handle asks.
#[track_caller]
fn use_lean(window: &mut Window, cx: &mut App, handle: PassCardHandle) -> Lean {
    let should_reduce_motion = prefers_reduced_motion(cx);
    let across = if should_reduce_motion {
        0.0
    } else {
        (handle.across)()
    };
    let down = if should_reduce_motion {
        0.0
    } else {
        (handle.down)()
    };
    let across = use_spring_value(window, cx, across, TILT_SPRING, should_reduce_motion);
    let down = use_spring_value(window, cx, down, TILT_SPRING, should_reduce_motion);
    Lean {
        rotate_x: -down() * TILT_SPAN_DEG,
        rotate_y: across() * TILT_SPAN_DEG,
        depth: PERSPECTIVE_PX,
    }
}

struct CodePattern {
    key: Key,
    reference: &'static str,
}

component!(CodePattern);

impl CodePattern {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            reference: "",
        }
    }

    pub fn reference(mut self, reference: &'static str) -> Self {
        self.reference = reference;
        self
    }
}

impl RenderOnce for CodePattern {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { reference, .. } = self;

        div()
            .look(Look::new().grid().size(rems(3.25)).grid_cols(9).gap_px())
            .children(
                (0..PATTERN_CELL_COUNT)
                    .map(|cell| div().id(("cell", cell)).look(cell_look_of(reference, cell))),
            )
    }
}

struct PassField {
    key: Key,
    label: &'static str,
    value: &'static str,
}

component!(PassField);

impl PassField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: "",
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }
}

impl RenderOnce for PassField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { label, value, .. } = self;

        let label_look = cn([
            Look::new().text_xs().line_height(rems(1.0)),
            quiet_ink_look(),
        ]);
        div()
            .look(Look::new().flex().min_w_0().flex_col())
            .child(div().look(label_look).child(label))
            .child(
                div()
                    .look(
                        Look::new()
                            .truncate()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::MEDIUM)
                            .tabular(),
                    )
                    .child(value),
            )
    }
}

struct StatusChip {
    key: Key,
    is_used: bool,
}

component!(StatusChip);

impl StatusChip {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_used: false,
        }
    }

    pub fn is_used(mut self, is_used: bool) -> Self {
        self.is_used = is_used;
        self
    }
}

impl RenderOnce for StatusChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { is_used, .. } = self;

        let swap_key = is_used.to_string();
        Swap::new().swap_key(swap_key).content(move || {
            Roots::new()
                .when(is_used, |parent| {
                    parent.child(
                        Badge::new()
                            .variant(BadgeVariant::Success)
                            .child(CheckIcon::new())
                            .child("Checked in"),
                    )
                })
                .when(!is_used, |parent| {
                    parent.child(Badge::new().variant(BadgeVariant::Outline).child("Valid"))
                })
        })
    }
}

struct PassCard {
    key: Key,
    pass: PassDetails,
    is_used: bool,
    on_used_change: EventHandler<bool>,
    note: Option<String>,
    handle: Option<PassCardHandle>,
    is_pressed: bool,
    look: Option<Look>,
}

component!(PassCard);

#[allow(dead_code)]
impl PassCard {
    #[track_caller]
    pub fn new(pass: PassDetails) -> Self {
        Self {
            key: Key::here(),
            pass,
            is_used: false,
            on_used_change: Callback::new(|_| {}),
            note: None,
            handle: None,
            is_pressed: false,
            look: None,
        }
    }

    pub fn is_used(mut self, is_used: bool) -> Self {
        self.is_used = is_used;
        self
    }

    pub fn on_used_change(mut self, on_used_change: impl Fn(bool) + 'static) -> Self {
        self.on_used_change = Callback::new(on_used_change);
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn handle(mut self, handle: PassCardHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn is_pressed(mut self, is_pressed: bool) -> Self {
        self.is_pressed = is_pressed;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = Some(look);
        self
    }
}

impl RenderOnce for PassCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            pass,
            is_used,
            on_used_change,
            note,
            handle,
            is_pressed,
            look,
            ..
        } = self;

        let own_handle = use_pass_card_handle(window, cx);
        let handle = handle.unwrap_or(own_handle);
        let face = use_box(window, cx);
        let bounds = face.get().unwrap_or_default();
        let is_narrow = bounds.size.width > px(0.0) && bounds.size.width < NARROW;
        let lean = use_lean(window, cx, handle);
        let shift = lean.shift(bounds);
        let lean_look = lean.look().translate(shift.x, shift.y);
        let label = format!(
            "Pass for {}, {}. Mark as checked in",
            pass.event, pass.holder
        );
        let shine_count = handle.shine_count;
        let sheen_key = sheen_key_of(shine_count());
        let pressed_shape = pressed_shape_of(is_pressed);
        let caller_looks = look.unwrap_or_default();
        let looks = cn([pass_look(), pressed_shape]);
        let holder_look = cn([Look::new().relative().w_full(), caller_looks, lean_look]);
        let (main_paper, stub_paper) = papers_of(is_narrow, is_used);
        let own_stub_look = cn([stub_look(), torn_of(is_used)]);
        let venue_look = cn([
            Look::new().min_w_0().text_xs().line_height(rems(1.0)),
            quiet_ink_look(),
        ]);
        let note_look = cn([Look::new().ml_auto().flex_shrink_0(), quiet_ink_look()]);
        let tear_holder_look = cn([Look::new().relative(), upright_look()]);
        let pass_button = html::button()
            .look(looks)
            .aria_pressed(is_used)
            .aria_label(label)
            .on_click(move |_| on_used_change.call(!is_used))
            .on_pointer_enter(move |_| handle.shine())
            .on_pointer_move(move |event| handle.follow(&event, bounds))
            .on_pointer_leave(move |_| handle.rest())
            .on_focus(move |_| {
                if page::is_focus_visible() {
                    handle.shine();
                }
            })
            .child(
                div()
                    .look(main_look())
                    .child(main_paper.picture())
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .child(div().look(venue_look).child(pass.venue))
                            .child(StatusChip::new().is_used(is_used)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_lg()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child(pass.event),
                    )
                    .child(
                        div()
                            .look(fields_look())
                            .child(PassField::new().label("Date").value(pass.date))
                            .child(PassField::new().label("Doors").value(pass.doors))
                            .child(PassField::new().label("Seat").value(pass.seat)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().gap_2())
                            .child(Avatar::new().look(Look::new().size_6()).seed(pass.holder))
                            .child(
                                div()
                                    .look(Look::new().min_w_0().truncate().text_size(px(13.0)))
                                    .child(pass.holder),
                            )
                            .when_some(note, |parent, text| {
                                parent.child(SampleNote::new().look(note_look).text(text))
                            }),
                    )
                    .children(sheen_key.map(|count| {
                        div()
                            .id(("sheen", count))
                            .look(sheen_place_look(is_narrow))
                            .child(div().look(sheen_look()).child(sheen_light()))
                    })),
            )
            .child(
                div()
                    .look(tear_holder_look)
                    .child(
                        TearLine::new(TearDirection::Column).look(
                            Look::new()
                                .absolute()
                                .top_3()
                                .bottom_3()
                                .left_0()
                                .below_container(NARROW, |look| look.hidden()),
                        ),
                    )
                    .child(
                        TearLine::new(TearDirection::Row).look(
                            Look::new()
                                .absolute()
                                .left_3()
                                .right_3()
                                .top_0()
                                .hidden()
                                .below_container(NARROW, |look| look.block()),
                        ),
                    ),
            )
            .child(
                div()
                    .look(own_stub_look)
                    .child(stub_paper.picture())
                    .child(CodePattern::new().reference(pass.reference))
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(pass.reference),
                    ),
            );
        div()
            .look(holder_look)
            .child(pass_button)
            .child(face.probe())
    }
}

const PASS_DETAILS: PassDetails = PassDetails {
    event: "Design Systems Day",
    venue: "Pavilion Hall, Lisbon",
    date: "Thu 3 Dec",
    doors: "09:30",
    seat: "C 14",
    holder: MEI.name,
    reference: "A7K2 0091",
};

fn announcement_of(is_used: bool) -> String {
    if is_used {
        let holder = PASS_DETAILS.holder;
        return format!("{holder} is checked in, the stub is torn");
    }
    "The pass is valid again".to_string()
}

pub struct Card11 {
    key: Key,
}

component!(Card11);
ndekoui_gpui::default_new!(Card11);

#[allow(dead_code)]
impl Card11 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card11 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_used = use_signal(window, cx, || false);
        let announcement = use_signal(window, cx, String::new);
        let pass = use_pass_card_handle(window, cx);
        let (pressed, press) = use_press::<()>(window, cx);
        let hover = use_hover(window, cx);
        let is_hovered = hover.is_hovered();
        let demo = use_card_demo(
            window,
            cx,
            vec![
                AutoplayStep::new(1300.0, move || {
                    pass.shine();
                    pass.tilt_to(-0.36, -0.3);
                }),
                AutoplayStep::new(1000.0, move || pass.tilt_to(0.38, 0.26)),
                AutoplayStep::new(1000.0, move || pass.rest()),
                AutoplayStep::new(900.0, {
                    let press = press.clone();
                    move || press.call(())
                }),
                AutoplayStep::new(PRESS_LEAD, {
                    let is_used = is_used.clone();
                    move || is_used.set(true)
                }),
                AutoplayStep::new(2200.0, move || press.call(())),
                AutoplayStep::new(PRESS_LEAD, {
                    let is_used = is_used.clone();
                    move || is_used.set(false)
                }),
            ],
            AutoplayOptions::new()
                .loop_after(1400.0)
                .on_reset({
                    let is_used = is_used.clone();
                    move || {
                        is_used.set(false);
                        pass.rest();
                    }
                })
                .enabled(!is_hovered),
        );
        use_effect(window, cx, {
            let demo = demo.clone();
            move || {
                let is_autoplaying = demo.is_autoplaying();
                let is_pointer_on = hover.is_hovered();
                let is_demo_stopped = !is_autoplaying && !is_pointer_on;
                if is_demo_stopped {
                    pass.rest();
                }
            }
        });
        let check_in_from_pass = {
            let announcement = announcement.clone();
            let is_used = is_used.clone();
            move |next_is_used: bool| {
                is_used.set(next_is_used);
                let message = announcement_of(next_is_used);
                announcement.set(message);
            }
        };
        let is_pressed = pressed().is_some();
        html::tag()
            .look(cn([
                Look::new().min_h(rems(10.75)).w_full().max_w(rems(26.0)),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .on_pointer_enter(move |event| hover.starts(&event))
            .on_pointer_leave(move |_| hover.ends())
            .child(
                PassCard::new(PASS_DETAILS)
                    .is_used(is_used())
                    .on_used_change(check_in_from_pass)
                    .note("Sample pass")
                    .handle(pass)
                    .is_pressed(is_pressed),
            )
            .child(LiveRegion::new().message(announcement()))
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}
