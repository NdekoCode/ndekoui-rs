use gpui::{ClickEvent, KeyDownEvent, Pixels, Point, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{GripVerticalIcon, PlusIcon, StickyNoteIcon, XIcon};
use ndekoui_gpui::motion::use_measured_size;
use ndekoui_gpui::pointer_area::{PointerStep, use_pointer_area};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toast::{ToastAction, ToastOptions};
use ndekoui_gpui::{html, toast};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::library::card_look;

const NOTE_WIDTH: f64 = 152.0;

const NOTE_HEIGHT: f64 = 152.0;

const KEY_STEP: f64 = 16.0;

const MOST_NOTES: usize = 12;

fn board_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .relative()
        .h(rems(27.0))
        .w_full()
        .overflow_hidden()
        .rounded(theme().radius_lg)
}

fn note_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .left_0()
        .flex()
        .size(rems(9.5))
        .flex_col()
        .rounded(theme().radius_lg)
        .using(|look, vars| {
            look.ring(
                theme().hairline,
                mix(vars.color("tone"), theme().border, 0.35),
            )
            .bg(mix(vars.color("tone"), theme().card, 0.14))
        })
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.06)).blur_radius(px(2.0))])
        .transition(
            Moves::MOVE | Moves::SHADOW | Moves::OPACITY | Moves::COLORS,
            150,
            Curve::OutStrong,
        )
        .when_data("held", |look| {
            look.scale(1.03).shadow_css(&[
                BoxShadow::new(px(0.0), px(10.0), black().opacity(0.1))
                    .blur_radius(px(15.0))
                    .spread_radius(px(-3.0)),
                BoxShadow::new(px(0.0), px(4.0), black().opacity(0.1))
                    .blur_radius(px(6.0))
                    .spread_radius(px(-4.0)),
            ])
        })
        .motion_reduce(|look| {
            look.transition_moves(Moves::OPACITY)
                .when_data("held", |look| look.scale(1.0))
        })
        .starting(|look| look.scale(0.95).opacity(0.0))
}

fn grip_look() -> Look {
    Look::new()
        .text_color(theme().foreground.opacity(0.5))
        .flex()
        .h_7()
        .flex_1()
        .cursor_grab()
        .items_center()
        .rounded(theme().radius_md)
        .px_1()
        .select_none()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.3)))
        .active(|look| look.cursor_grabbing())
        .svg_look(|look| look.pointer_events_none().size_3p5())
}

fn text_look() -> Look {
    Look::new()
        .text_color(theme().foreground)
        .min_h_0()
        .flex_1()
        .bg(transparent_black())
        .px_3()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .placeholder(|look| look.text_color(theme().foreground.opacity(0.45)))
}

fn tone_look() -> Look {
    Look::new()
        .size_4()
        .cursor_pointer()
        .rounded_full()
        .using(|look, vars| look.bg(vars.color("tone")))
        .ring(theme().hairline, theme().foreground.opacity(0.15))
        .transition(Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(2.0), theme().ring))
        .active(|look| look.scale(0.9))
        .when_data("aria-pressed", |look| {
            look.ring(px(2.0), theme().foreground.opacity(0.6))
        })
}

fn remove_look() -> Look {
    Look::new()
        .text_color(theme().foreground.opacity(0.5))
        .size_6()
        .hover(|look| look.text_color(theme().foreground))
}

#[derive(Clone)]
struct Tone {
    name: &'static str,
    color: fn() -> Look,
}

static TONES: [Tone; 5] = [
    Tone {
        name: "Indigo",
        color: || Look::new().var("tone", theme().series_1),
    },
    Tone {
        name: "Orange",
        color: || Look::new().var("tone", theme().series_2),
    },
    Tone {
        name: "Purple",
        color: || Look::new().var("tone", theme().series_3),
    },
    Tone {
        name: "Green",
        color: || Look::new().var("tone", theme().series_4),
    },
    Tone {
        name: "Pink",
        color: || Look::new().var("tone", theme().series_5),
    },
];

const FIRST_NOTES: [(&str, usize, f64, f64); 4] = [
    ("Ask the venue about chairs", 1, 12.0, 28.0),
    ("Name badges: first names only, large type", 3, 208.0, 44.0),
    ("Two short talks, then the workshop", 0, 408.0, 232.0),
    ("Coffee at 10:40, not 11:00", 4, 16.0, 236.0),
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    x: f64,
    y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Hold {
    id: u32,
    pointer: Place,
    place: Place,
}

impl Place {
    fn moved(self, x: f64, y: f64) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
        }
    }

    fn inside(self, width: f64, height: f64) -> Self {
        let right = (width - NOTE_WIDTH).max(0.0);
        let bottom = (height - NOTE_HEIGHT).max(0.0);
        Self {
            x: self.x.clamp(0.0, right),
            y: self.y.clamp(0.0, bottom),
        }
    }
}

fn key_move_of(key: &str) -> Option<(f64, f64)> {
    match key {
        "ArrowLeft" => Some((-KEY_STEP, 0.0)),
        "ArrowRight" => Some((KEY_STEP, 0.0)),
        "ArrowUp" => Some((0.0, -KEY_STEP)),
        "ArrowDown" => Some((0.0, KEY_STEP)),
        _ => None,
    }
}

fn note_style_of(place: Place, tone: usize, layer: u32) -> Look {
    let color = (TONES[tone % TONES.len()].color)();
    let x = place.x;
    let y = place.y;
    cn([
        color,
        Look::new()
            .translate(px(x as f32), px(y as f32))
            .z(layer as i32),
    ])
}

fn new_place_of(number: u32) -> Place {
    let step = f64::from(number % 6) * 28.0;
    Place {
        x: 40.0 + step,
        y: 40.0 + step,
    }
}

#[derive(Clone, Debug, PartialEq)]
struct StickyNote {
    id: u32,
    text: String,
    tone: usize,
    place: Place,
    layer: u32,
}

fn first_notes() -> Vec<StickyNote> {
    let notes = FIRST_NOTES.iter().zip(1..);
    notes
        .map(|((text, tone, x, y), id)| StickyNote {
            id,
            text: text.to_string(),
            tone: *tone,
            place: Place { x: *x, y: *y },
            layer: id,
        })
        .collect()
}

struct NoteCard {
    key: Key,
    note: StickyNote,
    place: Place,
    is_held: bool,
    on_grab: EventHandler<Point<Pixels>>,
    on_follow: EventHandler<Point<Pixels>>,
    on_release: EventHandler<()>,
    on_nudge: EventHandler<(f64, f64)>,
    on_change: EventHandler<StickyNote>,
    on_remove: EventHandler<()>,
}

component!(NoteCard);

impl NoteCard {
    #[track_caller]
    pub fn new(note: StickyNote, place: Place) -> Self {
        Self {
            key: Key::here(),
            note,
            place,
            is_held: false,
            on_grab: Callback::new(|_| {}),
            on_follow: Callback::new(|_| {}),
            on_release: Callback::new(|_| {}),
            on_nudge: Callback::new(|_| {}),
            on_change: Callback::new(|_| {}),
            on_remove: Callback::new(|_| {}),
        }
    }

    pub fn is_held(mut self, is_held: bool) -> Self {
        self.is_held = is_held;
        self
    }

    pub fn on_grab(mut self, on_grab: impl Fn(Point<Pixels>) + 'static) -> Self {
        self.on_grab = Callback::new(on_grab);
        self
    }

    pub fn on_follow(mut self, on_follow: impl Fn(Point<Pixels>) + 'static) -> Self {
        self.on_follow = Callback::new(on_follow);
        self
    }

    pub fn on_release(mut self, on_release: impl Fn(()) + 'static) -> Self {
        self.on_release = Callback::new(on_release);
        self
    }

    pub fn on_nudge(mut self, on_nudge: impl Fn((f64, f64)) + 'static) -> Self {
        self.on_nudge = Callback::new(on_nudge);
        self
    }

    pub fn on_change(mut self, on_change: impl Fn(StickyNote) + 'static) -> Self {
        self.on_change = Callback::new(on_change);
        self
    }

    pub fn on_remove(mut self, on_remove: impl Fn(()) + 'static) -> Self {
        self.on_remove = Callback::new(on_remove);
        self
    }
}

impl RenderOnce for NoteCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            note,
            place,
            is_held,
            on_grab,
            on_follow,
            on_release,
            on_nudge,
            on_change,
            on_remove,
            ..
        } = self;

        let area = use_pointer_area(window, cx);
        let typed = note.clone();
        let press_key = move |event: KeyDownEvent| {
            let Some(step) = key_move_of(&html::key_of(&event).to_string()) else {
                return;
            };
            prevent_default();
            on_nudge.call(step);
        };
        div()
            .look(cn([
                note_look(),
                note_style_of(place, note.tone, note.layer),
            ]))
            .data("held", is_held)
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_1().p_1())
                    .child(
                        html::tag()
                            .look(grip_look())
                            .data("note-grip", true)
                            .role(Role::Button)
                            .tabindex(0)
                            .aria_label("Move the note, arrow keys work too")
                            .on_key_down(press_key)
                            .child(area.layer(move |step, spot| match step {
                                PointerStep::Press => on_grab.call(spot.position),
                                PointerStep::Drag => on_follow.call(spot.position),
                                PointerStep::Release => on_release.call(()),
                                PointerStep::Hover | PointerStep::Leave => {}
                            }))
                            .child(GripVerticalIcon::new()),
                    )
                    .child(
                        Button::new()
                            .look(remove_look())
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconSm)
                            .aria_label("Remove the note")
                            .on_click(move |_| on_remove.call(()))
                            .child(XIcon::new()),
                    ),
            )
            .child(
                html::textarea()
                    .look(text_look())
                    .aria_label("Note text")
                    .placeholder("Write a note")
                    .value(note.text.clone())
                    .on_input({
                        let on_change = on_change.clone();
                        move |event| {
                            let next = StickyNote {
                                text: event.value(),
                                ..typed.clone()
                            };
                            on_change.call(next);
                        }
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().gap_1p5().px_3().py_2())
                    .role(Role::Group)
                    .aria_label("Note color")
                    .children(TONES.iter().enumerate().map(|(index, tone)| {
                        html::button()
                            .key(tone.name)
                            .look(cn([tone_look(), (tone.color)()]))
                            .aria_pressed(index == note.tone)
                            .aria_label(tone.name)
                            .on_click({
                                let note = note.clone();
                                {
                                    let on_change = on_change.clone();
                                    move |_| {
                                        let next = StickyNote {
                                            tone: index,
                                            ..note.clone()
                                        };
                                        on_change.call(next);
                                    }
                                }
                            })
                    })),
            )
    }
}

pub struct Notes02 {
    key: Key,
}

component!(Notes02);
ndekoui_gpui::default_new!(Notes02);

#[allow(dead_code)]
impl Notes02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Notes02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let board = use_measured_size(window, cx);
        let notes = use_signal(window, cx, first_notes);
        let hold = use_signal(window, cx, || None::<Hold>);
        let next_number = use_signal(window, cx, || FIRST_NOTES.len() as u32 + 1);
        let count = notes.read().len();
        let held_id = hold().map(|hold| hold.id);
        let inside = {
            let board = board.clone();
            move |place: Place| {
                let Some(size) = board.size() else {
                    return place;
                };
                place.inside(size.width, size.height)
            }
        };
        let take_number = move || {
            let number = next_number();
            next_number.set(number + 1);
            number
        };
        let change = {
            let notes = notes.clone();
            move |id: u32, next: StickyNote| {
                let mut notes = notes.write();
                let found = notes.iter_mut().find(|note| note.id == id);
                if let Some(note) = found {
                    *note = next;
                }
            }
        };
        let raise = {
            let notes = notes.clone();
            let take_number = take_number.clone();
            move |id: u32| {
                let layer = take_number();
                let mut notes = notes.write();
                let found = notes.iter_mut().find(|note| note.id == id);
                if let Some(note) = found {
                    note.layer = layer;
                }
            }
        };
        let place_at = {
            let inside = inside.clone();
            let notes = notes.clone();
            move |id: u32, place: Place| {
                let placed = inside(place);
                let mut notes = notes.write();
                let found = notes.iter_mut().find(|note| note.id == id);
                if let Some(note) = found {
                    note.place = placed;
                }
            }
        };
        let grab = {
            let hold = hold.clone();
            move |point: Point<Pixels>, id: u32, place: Place| {
                let pointer = Place {
                    x: f64::from(point.x),
                    y: f64::from(point.y),
                };
                hold.set(Some(Hold { id, pointer, place }));
                raise(id);
            }
        };
        let follow = {
            let hold = hold.clone();
            let place_at = place_at.clone();
            move |point: Point<Pixels>| {
                let Some(held) = hold() else {
                    return;
                };
                let across = f64::from(point.x) - held.pointer.x;
                let down = f64::from(point.y) - held.pointer.y;
                place_at(held.id, held.place.moved(across, down));
            }
        };
        let remove = {
            let notes = notes.clone();
            move |note: StickyNote| {
                notes.write().retain(|kept| kept.id != note.id);
                let restore = {
                    let notes = notes.clone();
                    move |_: &ClickEvent| {
                        let notes = notes;
                        notes.write().push(note.clone());
                    }
                };
                let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
                toast::message("Note removed", options);
            }
        };
        let add = {
            let notes = notes.clone();
            move |_| {
                let number = take_number();
                let note = StickyNote {
                    id: number,
                    text: String::new(),
                    tone: number as usize % TONES.len(),
                    place: new_place_of(number),
                    layer: number,
                };
                notes.write().push(note);
            }
        };
        div()
            .look(cn([
                card_look(),
                Look::new().w_full().max_w(rems(48.0)).p_2(),
            ]))
            .role(Role::Region)
            .aria_label("Sticky notes")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_2()
                            .pt_1()
                            .pb_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Open day"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count_of(count, "note", None)),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().ml_auto())
                            .size(ButtonSize::Sm)
                            .disabled(count >= MOST_NOTES)
                            .on_click(add)
                            .child(PlusIcon::new())
                            .child("Add a note"),
                    ),
            )
            .child(
                div()
                    .look(board_look())
                    .when(count == 0, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .absolute()
                                        .inset_0()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_2()
                                        .text_size(px(13.0)),
                                )
                                .child(StickyNoteIcon::new().look(Look::new().size_5()))
                                .child("The board is empty. Add the first note."),
                        )
                    })
                    .children(notes().into_iter().map(|note| {
                        NoteCard::new(note.clone(), inside(note.place))
                            .key(note.id.to_string())
                            .is_held(held_id == Some(note.id))
                            .on_grab({
                                let id = note.id;
                                let place = inside(note.place);
                                {
                                    let grab = grab.clone();
                                    move |point| grab(point, id, place)
                                }
                            })
                            .on_follow(follow)
                            .on_release({
                                let hold = hold.clone();
                                move |_| hold.set(None)
                            })
                            .on_nudge({
                                let id = note.id;
                                let place = inside(note.place);
                                {
                                    let place_at = place_at.clone();
                                    move |(across, down): (f64, f64)| {
                                        place_at(id, place.moved(across, down))
                                    }
                                }
                            })
                            .on_change({
                                let change = change.clone();
                                move |next: StickyNote| change(next.id, next)
                            })
                            .on_remove({
                                let note = note.clone();
                                {
                                    let remove = remove.clone();
                                    move |_| remove(note.clone())
                                }
                            })
                    }))
                    .child(board.probe()),
            )
    }
}
