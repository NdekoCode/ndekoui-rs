use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::PencilIcon;

use crate::components::ui::auth_card::ErrorPresence;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::slider::Slider;
use crate::components::ui::textarea::Textarea;

use super::glyphs::MoodGlyph;
use super::model::{ENERGIES, Energy, Journal, MOODS, Mood};

const MOOD: &str = "has-[:focus-visible]:ring-ring/25 relative flex min-w-0 cursor-pointer flex-col items-center gap-1 rounded-lg px-1 py-2 text-xs font-medium transition-colors duration-150 has-[:focus-visible]:ring-[3px] [&_svg]:size-5";

fn mood_look_of(is_picked: bool) -> &'static str {
    if is_picked {
        return "bg-primary/10 text-primary-ink";
    }
    "bg-foreground/[0.03] text-muted-foreground hover:bg-foreground/[0.06]"
}

fn energy_segments() -> Vec<Segment> {
    let labels = ENERGIES.into_iter().map(Energy::label);
    labels.map(|label| Segment::new(label, label)).collect()
}

#[component]
fn MoodChoice(mood: Mood, picked: Memo<Option<Mood>>) -> impl IntoView {
    let look = move || cn(&[MOOD, mood_look_of(picked.get() == Some(mood))]);
    view! {
        <label class=look>
            <MoodGlyph mood=mood />
            {mood.label()}
            <RadioGroupItem value=mood.label() attr:aria-label=mood.label() class="sr-only" />
        </label>
    }
}

#[component]
fn EntryForm(journal: RwSignal<Journal>) -> impl IntoView {
    let picked = Memo::new(move |_| journal.with(|journal| journal.draft.mood));
    let picked_label = Signal::derive(move || picked.get().map_or("", Mood::label).to_string());
    let error = Signal::derive(move || journal.with(|journal| journal.error.clone()));
    let has_saved = Memo::new(move |_| journal.with(|journal| journal.day().mood.is_some()));
    let sleep = Memo::new(move |_| journal.with(|journal| journal.draft.sleep));
    let hours = Signal::derive(move || vec![sleep.get()]);
    let energy = Signal::derive(move || {
        let energy = journal.with(|journal| journal.draft.energy);
        energy.label().to_string()
    });
    let note = Signal::derive(move || journal.with(|journal| journal.draft.note.clone()));
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        journal.update(Journal::save);
    };
    let change_sleep = move |values: Vec<f64>| {
        if let Some(hours) = values.first() {
            journal.update(|journal| journal.draft.sleep = *hours);
        }
    };
    let moods = move || {
        MOODS
            .into_iter()
            .map(|mood| view! { <MoodChoice mood=mood picked=picked /> })
            .collect_view()
    };
    view! {
        <form
            novalidate=true
            on:submit=save
            on:keydown=move |event: ev::KeyboardEvent| event.stop_propagation()
            class="mt-3 flex flex-col gap-5"
        >
            <div>
                <RadioGroup
                    value=picked_label
                    attr:aria-label="How the day felt"
                    on_value_change=move |label: String| {
                        journal.update(|journal| journal.pick_mood(&label));
                    }
                    class="grid-cols-5 gap-1.5"
                >
                    {moods()}
                </RadioGroup>
                <ErrorPresence error=error />
            </div>
            <div class="flex flex-col gap-3">
                <div class="flex justify-between text-[13px]">
                    <span class="font-medium">"Sleep"</span>
                    <span class="tabular-nums">{move || sleep.get()} " hours"</span>
                </div>
                <Slider
                    value=hours
                    max=12.0
                    step=0.5
                    thumb_labels=vec!["Hours of sleep".to_string()]
                    on_value_change=change_sleep
                />
            </div>
            <div class="flex items-center justify-between gap-3">
                <span class="text-[13px] font-medium">"Energy"</span>
                <Segments
                    label="Energy"
                    value=energy
                    segments=energy_segments()
                    on_value_change=move |label: String| {
                        journal.update(|journal| journal.draft.energy = Energy::named(&label));
                    }
                />
            </div>
            <Textarea
                attr:aria-label="A line about the day"
                attr:placeholder="A line about the day"
                attr:rows="3"
                value=note
                on_value_change=move |text: String| {
                    journal.update(|journal| journal.draft.note = text);
                }
            />
            <div class="flex justify-end gap-2">
                <Show when=move || has_saved.get()>
                    <Button
                        variant=ButtonVariant::Ghost
                        on_click=move |_| journal.update(Journal::cancel)
                    >
                        "Cancel"
                    </Button>
                </Show>
                <Button r#type="submit">"Save entry"</Button>
            </div>
        </form>
    }
}

#[component]
fn SavedEntry(journal: RwSignal<Journal>) -> impl IntoView {
    let day = Memo::new(move |_| journal.with(Journal::day));
    let mood = move || {
        let mood = day.with(|day| day.mood);
        mood.map(|mood| {
            view! {
                <div class="text-primary-ink flex items-center gap-2.5 [&_svg]:size-6">
                    <MoodGlyph mood=mood />
                    <p class="text-lg font-semibold">{mood.label()}</p>
                </div>
            }
        })
    };
    let note = move || day.with(|day| day.note.clone());
    let has_note = move || day.with(|day| !day.note.is_empty());
    view! {
        <div class="mt-3 flex flex-col gap-4 transition-opacity duration-200 starting:opacity-0 motion-reduce:transition-none">
            {mood}
            <dl class="flex flex-col gap-2 text-[13px]">
                <div class="flex justify-between">
                    <dt class="text-muted-foreground">"Sleep"</dt>
                    <dd class="tabular-nums">{move || day.with(|day| day.sleep)} " hours"</dd>
                </div>
                <div class="flex justify-between">
                    <dt class="text-muted-foreground">"Energy"</dt>
                    <dd>{move || day.with(|day| day.energy.label())}</dd>
                </div>
            </dl>
            <Show when=has_note>
                <p class="bg-foreground/[0.03] rounded-lg p-3 text-[13px] wrap-anywhere">{note}</p>
            </Show>
        </div>
    }
}

#[component]
pub fn EntryCard(journal: RwSignal<Journal>) -> impl IntoView {
    let is_editing = Memo::new(move |_| journal.with(|journal| journal.is_editing));
    let saved = move || view! { <SavedEntry journal=journal /> };
    view! {
        <section
            aria-label="Entry"
            class="bg-card hairline-ring ring-border min-w-0 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]"
        >
            <div class="flex h-7 items-center justify-between gap-3">
                <h2 class="text-sm font-medium">"How the day felt"</h2>
                <Show when=move || !is_editing.get()>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        on_click=move |_| journal.update(|journal| journal.is_editing = true)
                    >
                        <PencilIcon />
                        "Edit"
                    </Button>
                </Show>
            </div>
            <Show when=move || is_editing.get() fallback=saved>
                <EntryForm journal=journal />
            </Show>
        </section>
    }
}
