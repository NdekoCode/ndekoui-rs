use gpui::{Bounds, ContentMask, Point, Size, TextAlign, size};
use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::stage::{Glide, Pace, Pen, Scene, Stage};
use ndekoui_gpui::time::now_ms;

use super::parts::use_hover::use_hover;
use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep, use_autoplay};

const STRIPS: usize = 8;

/// How much a band covers the one beside it, so that no line shows between them.
const SEAM_PX: f64 = 0.4;

const CUT_EM: f64 = 0.12;

const CUT_REACH: f64 = 0.42;

const CUT_MS: f64 = 450.0;

/// Room around the line for the letters that leave it.
const OUTER_ROOM_EM: f64 = 0.35;

const SIDE_ROOM_EM: f64 = 0.15;

const SCENE_HEIGHT_EM: f64 = 1.0 + 2.0 * OUTER_ROOM_EM;

const ASSEMBLE_MS: f64 = 1050.0;

const ASSEMBLE_STAGGER_MS: f64 = 45.0;

const LEAVE_SHARE: f64 = 0.4;

const ENTER_SHARE: f64 = 0.64;

/// The part of the time in which a strip leaves. It comes back from the other side in the rest of it.
const TURN_OFFSET: f64 = 0.26;

#[derive(Clone, Copy)]
struct StripPlace {
    /// A share of the width of the text.
    across: f64,
    opacity: f64,
}

const IN_PLACE: StripPlace = StripPlace {
    across: 0.0,
    opacity: 1.0,
};

struct SlicedText {
    text: SharedString,
    room: Size<f64>,
    is_still: bool,
    /// How far each strip is pushed aside, in shares of the font size.
    shifts: [Glide; STRIPS],
    assembled_at: Option<f64>,
}

fn travel_of(index: usize) -> f64 {
    if index.is_multiple_of(2) {
        return 1.0;
    }
    -1.0
}

fn shift_of(index: usize, cut: Option<f64>) -> f64 {
    let Some(cut) = cut else {
        return 0.0;
    };
    let centre = (index as f64 + 0.5) / STRIPS as f64;
    let from_cut = centre - cut;
    if from_cut == 0.0 {
        return 0.0;
    }
    let reach = from_cut.abs() / CUT_REACH;
    let nearness = (1.0 - reach).max(0.0);
    let pull = nearness * nearness;
    from_cut.signum() * CUT_EM * pull
}

fn assembling_place_of(index: usize, elapsed: f64) -> StripPlace {
    let delay = index as f64 * ASSEMBLE_STAGGER_MS;
    let progress = (elapsed - delay) / ASSEMBLE_MS;
    let is_moving = progress > 0.0 && progress < 1.0;
    if !is_moving {
        return IN_PLACE;
    }
    let travel = travel_of(index);
    if progress < TURN_OFFSET {
        let leaving = progress / TURN_OFFSET;
        let share = f64::from(Curve::InOutStrong.ease(leaving as f32));
        return StripPlace {
            across: travel * LEAVE_SHARE * share,
            opacity: 1.0 - share,
        };
    }
    let entering = (progress - TURN_OFFSET) / (1.0 - TURN_OFFSET);
    let share = f64::from(Curve::OutStrong.ease(entering as f32));
    StripPlace {
        across: -travel * ENTER_SHARE * (1.0 - share),
        opacity: share,
    }
}

impl SlicedText {
    fn new(text: &'static str) -> Self {
        Self {
            text: SharedString::from(text),
            room: Size::default(),
            is_still: false,
            shifts: [Glide::resting_at(0.0); STRIPS],
            assembled_at: None,
        }
    }

    fn em(&self) -> f64 {
        self.room.height / SCENE_HEIGHT_EM
    }

    fn cut_at(&mut self, cut: Option<f64>) {
        if self.is_still {
            return;
        }
        let now = now_ms();
        for (index, shift) in self.shifts.iter_mut().enumerate() {
            let goal = shift_of(index, cut);
            if shift.goal() != goal {
                shift.aim(goal, CUT_MS, Curve::OutStrong, now);
            }
        }
    }

    fn assemble(&mut self) {
        if !self.is_still {
            self.assembled_at = Some(now_ms());
        }
    }

    fn place_of(&self, index: usize, now: f64) -> StripPlace {
        let Some(started_at) = self.assembled_at else {
            return IN_PLACE;
        };
        assembling_place_of(index, now - started_at)
    }
}

impl Scene for SlicedText {
    fn fit(&mut self, room: Size<f64>, is_still: bool) {
        self.room = room;
        self.is_still = is_still;
        if is_still {
            self.assembled_at = None;
            self.shifts = [Glide::resting_at(0.0); STRIPS];
        }
    }

    fn step(&mut self, _: f64, now: f64) -> Pace {
        let last_delay = (STRIPS - 1) as f64 * ASSEMBLE_STAGGER_MS;
        let whole_ms = ASSEMBLE_MS + last_delay;
        self.assembled_at = self
            .assembled_at
            .filter(|started_at| now - started_at < whole_ms);
        let is_assembling = self.assembled_at.is_some();
        let is_cut = self.shifts.iter().any(|shift| shift.is_moving(now));
        if is_assembling || is_cut {
            return Pace::Smooth;
        }
        Pace::Rest
    }

    fn paint(&mut self, pen: &mut Pen<'_>) {
        let em = self.em();
        let now = now_ms();
        let left = SIDE_ROOM_EM * em;
        let top = OUTER_ROOM_EM * em;
        let text_width = self.room.width - 2.0 * left;
        let band = em / STRIPS as f64;
        let style = pen.window.text_style();
        let line_height = px(em as f32);
        for index in 0..STRIPS {
            let place = self.place_of(index, now);
            if place.opacity <= 0.0 {
                continue;
            }
            let shift = self.shifts[index].at(now) * em;
            let x = left + shift + place.across * text_width;
            let mut from = top + index as f64 * band - SEAM_PX;
            let mut to = top + (index + 1) as f64 * band + SEAM_PX;
            if index == 0 {
                from = 0.0;
            }
            if index == STRIPS - 1 {
                to = self.room.height;
            }
            let mut run = style.to_run(self.text.len());
            run.color = pen.ink.opacity(place.opacity as f32);
            let text = self.text.clone();
            let line = pen
                .window
                .text_system()
                .shape_line(text, line_height, &[run], None);
            let origin = pen.at(x, top);
            let corner = pen.at(0.0, from);
            let extent = size(px(self.room.width as f32), px((to - from) as f32));
            let mask = ContentMask {
                bounds: Bounds::new(corner, extent),
            };
            let cx = &mut *pen.cx;
            pen.window.with_content_mask(Some(mask), |window| {
                let _ = line.paint(origin, line_height, TextAlign::Left, None, window, cx);
            });
        }
    }

    fn pointer_moved(&mut self, at: Point<f64>) {
        let em = self.em();
        let share = at.y / em - OUTER_ROOM_EM;
        let is_on_line = (0.0..=1.0).contains(&share);
        self.cut_at(is_on_line.then_some(share));
    }

    fn pointer_left(&mut self) {
        self.cut_at(None);
    }
}

/// Plays the text from outside: the demonstration does.
#[derive(Clone, Copy)]
struct SliceTextHandle {
    scene: CopyValue<SlicedText>,
    told: Signal<u32>,
}

impl SliceTextHandle {
    fn assemble(self) {
        self.tell(SlicedText::assemble);
    }

    fn cut_at(self, share: f64) {
        self.tell(|scene| scene.cut_at(Some(share)));
    }

    fn mend(self) {
        self.tell(|scene| scene.cut_at(None));
    }

    fn tell(self, change: impl FnOnce(&mut SlicedText)) {
        self.scene.with_mut(change);
        self.told.with_mut(|told| *told = told.wrapping_add(1));
    }
}

#[track_caller]
fn use_slice_text(window: &mut Window, cx: &mut App, text: &'static str) -> SliceTextHandle {
    let scene = use_hook(window, cx, || CopyValue::new(SlicedText::new(text)));
    let told = use_signal(window, cx, || 0);
    SliceTextHandle { scene, told }
}

struct SliceText {
    key: Key,
    handle: SliceTextHandle,
}

component!(SliceText);

impl SliceText {
    #[track_caller]
    fn new(handle: SliceTextHandle) -> Self {
        Self {
            key: Key::here(),
            handle,
        }
    }
}

impl RenderOnce for SliceText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let scene = self.handle.scene;
        let text = scene.with(|scene| scene.text.clone());
        let root = Look::new().relative().using(|look, vars| {
            let room = vars.em(SIDE_ROOM_EM as f32);
            look.px(room).mx(-room)
        });
        let around = Look::new().using(|look, vars| {
            let room = vars.em(OUTER_ROOM_EM as f32);
            look.top(-room).bottom(-room)
        });
        div()
            .look(root)
            .child(
                div()
                    .look(Look::new().text_color(transparent_black()))
                    .child(text),
            )
            .child(Stage::new(scene).is_interactive(true).look(around))
    }
}

const TEXT: &str = "Sharp";

const SWEEP: [f64; 6] = [0.18, 0.3, 0.42, 0.54, 0.66, 0.78];

const SWEEP_STEP_MS: f64 = 130.0;

const SMALLEST: Pixels = px(56.0);

const LARGEST: Pixels = px(112.0);

fn demo_steps(slice: SliceTextHandle) -> Vec<AutoplayStep> {
    let mut steps = vec![
        AutoplayStep::new(1400.0, move || slice.assemble()),
        AutoplayStep::new(2200.0, move || slice.cut_at(0.06)),
    ];
    for share in SWEEP {
        let step = AutoplayStep::new(SWEEP_STEP_MS, move || slice.cut_at(share));
        steps.push(step);
    }
    steps.push(AutoplayStep::new(520.0, move || slice.mend()));
    steps
}

pub struct TextEffect02 {
    key: Key,
}

component!(TextEffect02);
ndekoui_gpui::default_new!(TextEffect02);

impl TextEffect02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TextEffect02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let slice = use_slice_text(window, cx, TEXT);
        let hover = use_hover(window, cx);
        let was_stopped = use_hook(window, cx, || CopyValue::new(false));
        let is_hovered = hover.is_hovered();
        let autoplay = use_autoplay(
            window,
            cx,
            demo_steps(slice),
            AutoplayOptions::new()
                .loop_after(1800.0)
                .on_reset(move || slice.mend())
                .enabled(!is_hovered),
        );
        let is_idle = !autoplay.is_autoplaying();
        let is_demo_stopped = is_idle && !is_hovered;
        let has_changed = was_stopped.get() != is_demo_stopped;
        if has_changed {
            was_stopped.set(is_demo_stopped);
            if is_demo_stopped {
                slice.scene.with_mut(|scene| scene.cut_at(None));
            }
        }
        html::tag()
            .look(
                Look::new()
                    .container()
                    .relative()
                    .flex()
                    .w_full()
                    .max_w(rems(34.0))
                    .justify_center(),
            )
            .on_pointer_enter(move |event| hover.starts(event))
            .on_pointer_leave(move |_| hover.ends())
            .child(
                div()
                    .look(
                        Look::new()
                            .line_height(relative(1.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .using(|look, vars| {
                                let size = vars.cqw(20.0).clamp(SMALLEST, LARGEST);
                                look.text_size(size)
                            }),
                    )
                    .child(SliceText::new(slice)),
            )
            .child(autoplay.probe())
    }
}
