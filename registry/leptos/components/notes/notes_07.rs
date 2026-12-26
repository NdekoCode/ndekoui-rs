use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{PinIcon, PinOffIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;

use super::parts::library::{CARD, ENTER, NOTES, Note, note_of};

const MOST_PINS: usize = 3;

const GRID: &str = "grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3";

const HEADING: &str = "text-muted-foreground flex items-center gap-2 text-xs";

const EMPTY: &str = "text-muted-foreground flex min-h-24 items-center justify-center rounded-xl border border-dashed border-foreground/15 px-6 text-center text-[13px] text-pretty";

const PIN: &str = "text-muted-foreground -mt-1 -mr-1.5 aria-pressed:text-primary-ink";

fn rest_of(pinned: &[&'static str]) -> Vec<&'static Note> {
    NOTES
        .iter()
        .filter(|note| !pinned.contains(&note.id))
        .collect()
}

fn pinned_notes(pinned: &[&'static str]) -> Vec<&'static Note> {
    pinned.iter().filter_map(|id| note_of(id)).collect()
}

fn toggle_pin(pinned: &mut Vec<&'static str>, note: &'static Note) -> String {
    let title = note.title;
    if pinned.contains(&note.id) {
        pinned.retain(|id| *id != note.id);
        return format!("{title} is no longer pinned");
    }
    if pinned.len() >= MOST_PINS {
        return format!("Only {MOST_PINS} notes can be pinned. Unpin one first.");
    }
    pinned.push(note.id);
    format!("{title} is pinned")
}

fn pin_label_of(is_pinned: bool, title: &str) -> String {
    if is_pinned {
        return format!("Unpin {title}");
    }
    format!("Pin {title}")
}

#[component]
fn NoteCard(
    note: &'static Note,
    is_pinned: bool,
    is_full: Signal<bool>,
    on_toggle: Callback<&'static Note>,
) -> impl IntoView {
    let is_blocked = Signal::derive(move || is_full.get() && !is_pinned);
    let icon = match is_pinned {
        true => view! { <PinOffIcon /> }.into_any(),
        false => view! { <PinIcon /> }.into_any(),
    };
    view! {
        <li class=cn(&[CARD, ENTER, "flex h-36 flex-col gap-2 p-4"])>
            <div class="flex items-start justify-between gap-2">
                <h4 class="min-w-0 truncate text-sm font-medium">{note.title}</h4>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    class=PIN
                    disabled=is_blocked
                    attr:aria-pressed=is_pinned.to_string()
                    attr:aria-label=pin_label_of(is_pinned, note.title)
                    on_click=move |_: ev::MouseEvent| on_toggle.run(note)
                >
                    {icon}
                </Button>
            </div>
            <p class="text-muted-foreground line-clamp-3 text-[13px]">{note.body}</p>
            <p class="text-muted-foreground mt-auto text-xs tabular-nums">{note.edited}</p>
        </li>
    }
}

#[component]
pub fn Notes07() -> impl IntoView {
    let pinned = RwSignal::new(vec!["harvest", "budget"]);
    let message = RwSignal::new(String::new());
    let count = Signal::derive(move || pinned.with(Vec::len));
    let is_full = Signal::derive(move || count.get() >= MOST_PINS);
    let toggle = Callback::new(move |note: &'static Note| {
        let mut next_pinned = pinned.get_untracked();
        let next = toggle_pin(&mut next_pinned, note);
        pinned.set(next_pinned);
        message.set(next);
    });
    view! {
        <section aria-label="Pinned notes" class="flex w-full max-w-4xl flex-col gap-6">
            <div class="flex flex-col gap-3">
                <h3 class=HEADING>
                    <PinIcon class="size-3.5" />
                    "Pinned"
                    <span class="tabular-nums">{move || count.get()} " of " {MOST_PINS}</span>
                </h3>
                <Show when=move || count.get() == 0>
                    <p class=EMPTY>"Pin a note to keep it at the top."</p>
                </Show>
                <ul class=GRID>
                    <For
                        each=move || pinned.with(|pinned| pinned_notes(pinned))
                        key=|note| note.id
                        let:note
                    >
                        <NoteCard note=note is_pinned=true is_full=is_full on_toggle=toggle />
                    </For>
                </ul>
            </div>
            <div class="flex flex-col gap-3">
                <h3 class=HEADING>"Other notes"</h3>
                <ul class=GRID>
                    <For
                        each=move || pinned.with(|pinned| rest_of(pinned))
                        key=|note| note.id
                        let:note
                    >
                        <NoteCard note=note is_pinned=false is_full=is_full on_toggle=toggle />
                    </For>
                </ul>
            </div>
            <Show when=move || is_full.get()>
                <p class="text-muted-foreground text-xs">
                    "Three notes are pinned. Unpin one to pin another."
                </p>
            </Show>
            <LiveRegion message=message />
        </section>
    }
}
