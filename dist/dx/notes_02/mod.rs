use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{GripVerticalIcon, PlusIcon, StickyNoteIcon, XIcon};
use ndekoui_dioxus::motion::use_measured_size;
use ndekoui_dioxus::toast::{self, ToastAction, ToastOptions};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::library::CARD;

const NOTE_WIDTH: f64 = 152.0;

const NOTE_HEIGHT: f64 = 152.0;

const KEY_STEP: f64 = 16.0;

const MOST_NOTES: usize = 12;

const BOARD: &str = "bg-foreground/[0.03] relative h-[27rem] w-full overflow-hidden rounded-lg";

const NOTE: &str = "absolute top-0 left-0 flex size-38 flex-col rounded-lg hairline-ring ring-[color-mix(in_oklab,var(--tone)_35%,var(--border))] bg-[color-mix(in_oklab,var(--tone)_14%,var(--card))] shadow-[0_1px_2px_rgb(0_0_0/0.06)] transition-[scale,box-shadow,opacity,background-color] duration-150 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0 data-held:scale-[1.03] data-held:shadow-lg data-held:shadow-black/10 motion-reduce:transition-opacity motion-reduce:data-held:scale-100";

const GRIP: &str = "text-foreground/50 flex h-7 flex-1 cursor-grab touch-none items-center rounded-md px-1 outline-none select-none active:cursor-grabbing focus-visible:ring-[3px] focus-visible:ring-ring/30 [&_svg]:pointer-events-none [&_svg]:size-3.5";

const TEXT: &str = "text-foreground min-h-0 flex-1 resize-none bg-transparent px-3 text-[13px] leading-5 outline-none placeholder:text-foreground/45";

const TONE: &str = "size-4 cursor-pointer rounded-full bg-(--tone) outline-none hairline-ring ring-foreground/15 transition-[scale] duration-150 active:scale-90 focus-visible:ring-2 focus-visible:ring-ring aria-pressed:ring-2 aria-pressed:ring-foreground/60";

const REMOVE: &str = "text-foreground/50 hover:text-foreground size-6";

struct Tone {
    name: &'static str,
    color: &'static str,
}

static TONES: [Tone; 5] = [
    Tone {
        name: "Indigo",
        color: "--tone:var(--series-1)",
    },
    Tone {
        name: "Orange",
        color: "--tone:var(--series-2)",
    },
    Tone {
        name: "Purple",
        color: "--tone:var(--series-3)",
    },
    Tone {
        name: "Green",
        color: "--tone:var(--series-4)",
    },
    Tone {
        name: "Pink",
        color: "--tone:var(--series-5)",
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

fn note_style_of(place: Place, tone: usize, layer: u32) -> String {
    let color = TONES[tone % TONES.len()].color;
    let x = place.x;
    let y = place.y;
    format!("{color};translate:{x:.1}px {y:.1}px;z-index:{layer}")
}

fn new_place_of(number: u32) -> Place {
    let step = f64::from(number % 6) * 28.0;
    Place {
        x: 40.0 + step,
        y: 40.0 + step,
    }
}

const CAPTURE: &str = r#"
const point = document.elementFromPoint(__X__, __Y__);
try {
  point?.closest("[data-note-grip]")?.setPointerCapture(__POINTER__);
} catch (error) {}
"#;

fn capture_pointer(event: &PointerEvent) {
    let point = event.client_coordinates();
    let with_x = CAPTURE.replace("__X__", &point.x.to_string());
    let with_y = with_x.replace("__Y__", &point.y.to_string());
    let script = with_y.replace("__POINTER__", &event.pointer_id().to_string());
    let _ = document::eval(&script);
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

#[component]
fn NoteCard(
    note: StickyNote,
    place: Place,
    is_held: bool,
    on_grab: EventHandler<PointerEvent>,
    on_follow: EventHandler<PointerEvent>,
    on_release: EventHandler<()>,
    on_nudge: EventHandler<(f64, f64)>,
    on_change: EventHandler<StickyNote>,
    on_remove: EventHandler<()>,
) -> Element {
    let typed = note.clone();
    let press_key = move |event: KeyboardEvent| {
        let Some(step) = key_move_of(&event.key().to_string()) else {
            return;
        };
        event.prevent_default();
        on_nudge.call(step);
    };
    rsx! {
        article {
            class: NOTE,
            style: note_style_of(place, note.tone, note.layer),
            "data-held": is_held.then_some("true"),
            div { class: "flex items-center gap-1 p-1",
                div {
                    "data-note-grip": "true",
                    role: "button",
                    tabindex: "0",
                    aria_label: "Move the note, arrow keys work too",
                    class: GRIP,
                    onpointerdown: move |event| on_grab.call(event),
                    onpointermove: move |event| on_follow.call(event),
                    onpointerup: move |_| on_release.call(()),
                    onpointercancel: move |_| on_release.call(()),
                    onkeydown: press_key,
                    GripVerticalIcon {}
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: REMOVE,
                    aria_label: "Remove the note",
                    onclick: move |_| on_remove.call(()),
                    XIcon {}
                }
            }
            textarea {
                class: TEXT,
                aria_label: "Note text",
                placeholder: "Write a note",
                value: note.text.clone(),
                oninput: move |event| {
                    let next = StickyNote {
                        text: event.value(),
                        ..typed.clone()
                    };
                    on_change.call(next);
                },
            }
            div { role: "group", aria_label: "Note color", class: "flex gap-1.5 px-3 py-2",
                for (index, tone) in TONES.iter().enumerate() {
                    button {
                        key: "{tone.name}",
                        r#type: "button",
                        aria_pressed: "{index == note.tone}",
                        aria_label: tone.name,
                        class: TONE,
                        style: tone.color,
                        onclick: {
                            let note = note.clone();
                            move |_| {
                                let next = StickyNote {
                                    tone: index,
                                    ..note.clone()
                                };
                                on_change.call(next);
                            }
                        },
                    }
                }
            }
        }
    }
}

#[component]
pub fn Notes02() -> Element {
    let board = use_measured_size();
    let mut notes = use_signal(first_notes);
    let mut hold = use_signal(|| None::<Hold>);
    let mut next_number = use_signal(|| FIRST_NOTES.len() as u32 + 1);
    let count = notes.read().len();
    let held_id = hold().map(|hold| hold.id);
    let inside = move |place: Place| {
        let Some(size) = board.size() else {
            return place;
        };
        place.inside(size.width, size.height)
    };
    let mut take_number = move || {
        let number = next_number();
        next_number.set(number + 1);
        number
    };
    let mut change = move |id: u32, next: StickyNote| {
        let mut notes = notes.write();
        let found = notes.iter_mut().find(|note| note.id == id);
        if let Some(note) = found {
            *note = next;
        }
    };
    let mut raise = move |id: u32| {
        let layer = take_number();
        let mut notes = notes.write();
        let found = notes.iter_mut().find(|note| note.id == id);
        if let Some(note) = found {
            note.layer = layer;
        }
    };
    let mut place_at = move |id: u32, place: Place| {
        let placed = inside(place);
        let mut notes = notes.write();
        let found = notes.iter_mut().find(|note| note.id == id);
        if let Some(note) = found {
            note.place = placed;
        }
    };
    let mut grab = move |event: PointerEvent, id: u32, place: Place| {
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        capture_pointer(&event);
        let point = event.client_coordinates();
        let pointer = Place {
            x: point.x,
            y: point.y,
        };
        hold.set(Some(Hold { id, pointer, place }));
        raise(id);
    };
    let follow = move |event: PointerEvent| {
        let Some(held) = hold() else {
            return;
        };
        let point = event.client_coordinates();
        let across = point.x - held.pointer.x;
        let down = point.y - held.pointer.y;
        place_at(held.id, held.place.moved(across, down));
    };
    let mut remove = move |note: StickyNote| {
        notes.write().retain(|kept| kept.id != note.id);
        let restore = move |_: &MouseEvent| {
            let mut notes = notes;
            notes.write().push(note.clone());
        };
        let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
        toast::message("Note removed", options);
    };
    let add = move |_| {
        let number = take_number();
        let note = StickyNote {
            id: number,
            text: String::new(),
            tone: number as usize % TONES.len(),
            place: new_place_of(number),
            layer: number,
        };
        notes.write().push(note);
    };
    rsx! {
        section { aria_label: "Sticky notes", class: cn(&[CARD, "w-full max-w-3xl p-2"]),
            header { class: "flex items-center gap-2 px-2 pt-1 pb-3",
                h3 { class: "text-sm font-medium", "Open day" }
                span { class: "text-muted-foreground text-xs tabular-nums", {count_of(count, "note", None)} }
                Button {
                    size: ButtonSize::Sm,
                    class: "ml-auto",
                    disabled: count >= MOST_NOTES,
                    onclick: add,
                    PlusIcon {}
                    "Add a note"
                }
            }
            div { class: BOARD, onresize: move |event| board.measure(event),
                if count == 0 {
                    div { class: "text-muted-foreground absolute inset-0 flex flex-col items-center justify-center gap-2 text-[13px]",
                        StickyNoteIcon { class: "size-5" }
                        "The board is empty. Add the first note."
                    }
                }
                for note in notes().into_iter() {
                    NoteCard {
                        key: "{note.id}",
                        place: inside(note.place),
                        is_held: held_id == Some(note.id),
                        on_grab: {
                            let id = note.id;
                            let place = inside(note.place);
                            move |event| grab(event, id, place)
                        },
                        on_follow: follow,
                        on_release: move |_| hold.set(None),
                        on_nudge: {
                            let id = note.id;
                            let place = inside(note.place);
                            move |(across, down): (f64, f64)| place_at(id, place.moved(across, down))
                        },
                        on_change: move |next: StickyNote| change(next.id, next),
                        on_remove: {
                            let note = note.clone();
                            move |_| remove(note.clone())
                        },
                        note: note.clone(),
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
