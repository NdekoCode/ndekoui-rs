use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::Element;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{GripVerticalIcon, PlusIcon, StickyNoteIcon, XIcon};
use ndekoui_leptos::motion::use_measured_size;
use ndekoui_leptos::toast::{self, ToastAction, ToastOptions};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::library::CARD;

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

#[derive(Clone, Copy)]
struct StickyNote {
    id: u32,
    text: RwSignal<String>,
    tone: RwSignal<usize>,
    place: RwSignal<Place>,
    layer: RwSignal<u32>,
}

fn sticky_note_of(id: u32, text: &str, tone: usize, place: Place) -> StickyNote {
    StickyNote {
        id,
        text: RwSignal::new(text.to_string()),
        tone: RwSignal::new(tone),
        place: RwSignal::new(place),
        layer: RwSignal::new(id),
    }
}

fn first_notes() -> Vec<StickyNote> {
    let notes = FIRST_NOTES.iter().zip(1..);
    notes
        .map(|((text, tone, x, y), id)| sticky_note_of(id, text, *tone, Place { x: *x, y: *y }))
        .collect()
}

fn tone_view(index: usize, tone: &'static Tone, chosen: RwSignal<usize>) -> impl IntoView {
    view! {
        <button
            type="button"
            aria-pressed=move || (chosen.get() == index).to_string()
            aria-label=tone.name
            class=TONE
            style=tone.color
            on:click=move |_| chosen.set(index)
        ></button>
    }
}

#[component]
fn NoteCard(
    note: StickyNote,
    hold: RwSignal<Option<Hold>>,
    inside: Callback<Place, Place>,
    on_raise: Callback<StickyNote>,
    on_remove: Callback<StickyNote>,
) -> impl IntoView {
    let place = Signal::derive(move || inside.run(note.place.get()));
    let is_held = move || hold.get().is_some_and(|hold| hold.id == note.id);
    let grab = move |event: ev::PointerEvent| {
        let is_primary = event.button() == 0;
        if !is_primary {
            return;
        }
        let target = event.current_target();
        let grip = target.and_then(|target| target.dyn_into::<Element>().ok());
        if let Some(grip) = grip {
            let _ = grip.set_pointer_capture(event.pointer_id());
        }
        let pointer = Place {
            x: f64::from(event.client_x()),
            y: f64::from(event.client_y()),
        };
        let held = Hold {
            id: note.id,
            pointer,
            place: place.get_untracked(),
        };
        hold.set(Some(held));
        on_raise.run(note);
    };
    let follow = move |event: ev::PointerEvent| {
        let Some(held) = hold.get_untracked() else {
            return;
        };
        let across = f64::from(event.client_x()) - held.pointer.x;
        let down = f64::from(event.client_y()) - held.pointer.y;
        let moved = held.place.moved(across, down);
        note.place.set(inside.run(moved));
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let Some((across, down)) = key_move_of(&event.key()) else {
            return;
        };
        event.prevent_default();
        let moved = place.get_untracked().moved(across, down);
        note.place.set(inside.run(moved));
    };
    let tones = TONES.iter().enumerate();
    let tones = tones
        .map(move |(index, tone)| tone_view(index, tone, note.tone))
        .collect_view();
    view! {
        <article
            class=NOTE
            style=move || note_style_of(place.get(), note.tone.get(), note.layer.get())
            data-held=move || is_held().then_some("true")
        >
            <div class="flex items-center gap-1 p-1">
                <div
                    role="button"
                    tabindex="0"
                    aria-label="Move the note, arrow keys work too"
                    class=GRIP
                    on:pointerdown=grab
                    on:pointermove=follow
                    on:pointerup=move |_| hold.set(None)
                    on:pointercancel=move |_| hold.set(None)
                    on:keydown=press_key
                >
                    <GripVerticalIcon />
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class=REMOVE
                    attr:aria-label="Remove the note"
                    on_click=move |_: ev::MouseEvent| on_remove.run(note)
                >
                    <XIcon />
                </Button>
            </div>
            <textarea
                class=TEXT
                aria-label="Note text"
                placeholder="Write a note"
                prop:value=note.text
                on:input=move |event| note.text.set(event_target_value(&event))
            ></textarea>
            <div role="group" aria-label="Note color" class="flex gap-1.5 px-3 py-2">
                {tones}
            </div>
        </article>
    }
}

#[component]
pub fn Notes02() -> impl IntoView {
    let board = use_measured_size();
    let notes = RwSignal::new(first_notes());
    let hold = RwSignal::new(None::<Hold>);
    let next_number = RwSignal::new(FIRST_NOTES.len() as u32 + 1);
    let count = Signal::derive(move || notes.with(Vec::len));
    let is_full = Signal::derive(move || count.get() >= MOST_NOTES);
    let inside = Callback::new(move |place: Place| {
        let Some(size) = board.size() else {
            return place;
        };
        place.inside(size.width, size.height)
    });
    let take_number = move || {
        let number = next_number.get_untracked();
        next_number.set(number + 1);
        number
    };
    let raise = Callback::new(move |note: StickyNote| note.layer.set(take_number()));
    let remove = Callback::new(move |note: StickyNote| {
        let text = note.text.get_untracked();
        let tone = note.tone.get_untracked();
        let place = note.place.get_untracked();
        notes.update(|notes| notes.retain(|kept| kept.id != note.id));
        let restore = move |_: &ev::MouseEvent| {
            let restored = sticky_note_of(take_number(), &text, tone, place);
            notes.update(|notes| notes.push(restored));
        };
        let options = ToastOptions::new().action(ToastAction::new("Undo", restore));
        toast::message("Note removed", options);
    });
    let add = move |_: ev::MouseEvent| {
        let number = take_number();
        let tone = number as usize % TONES.len();
        let note = sticky_note_of(number, "", tone, new_place_of(number));
        notes.update(|notes| notes.push(note));
    };
    view! {
        <section aria-label="Sticky notes" class=cn(&[CARD, "w-full max-w-3xl p-2"])>
            <header class="flex items-center gap-2 px-2 pt-1 pb-3">
                <h3 class="text-sm font-medium">"Open day"</h3>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || count_of(count.get(), "note", None)}
                </span>
                <Button size=ButtonSize::Sm class="ml-auto" disabled=is_full on_click=add>
                    <PlusIcon />
                    "Add a note"
                </Button>
            </header>
            <div class=BOARD node_ref=board.node()>
                <Show when=move || count.get() == 0>
                    <div class="text-muted-foreground absolute inset-0 flex flex-col items-center justify-center gap-2 text-[13px]">
                        <StickyNoteIcon class="size-5" />
                        "The board is empty. Add the first note."
                    </div>
                </Show>
                <For each=move || notes.get() key=|note| note.id let:note>
                    <NoteCard
                        note=note
                        hold=hold
                        inside=inside
                        on_raise=raise
                        on_remove=remove
                    />
                </For>
            </div>
        </section>
    }
}
