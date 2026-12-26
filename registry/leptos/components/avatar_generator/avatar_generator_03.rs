use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{RefreshCwIcon, UsersIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar_art::{ArtOptions, ArtShape, ArtStyle, AvatarArt};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

use super::parts::art_option::{CARD, ENTER};

const FIRST_NAMES: &str = "Mira Solberg
Ilan Brandt
Noor Haddad
Oskar Lindqvist
Tomasa Reyes
Wen Zhao
Aurelio Conti
Saoirse Byrne";

const MOST_FACES: usize = 24;

const STACKED: usize = 5;

fn names_of(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let name = line.trim().to_string();
        let is_new = !name.is_empty() && !names.contains(&name);
        if is_new {
            names.push(name);
        }
    }
    names.truncate(MOST_FACES);
    names
}

fn skipped_count_of(text: &str) -> usize {
    let written = text.lines().filter(|line| !line.trim().is_empty()).count();
    written - names_of(text).len()
}

fn style_named(label: &str) -> ArtStyle {
    let mut styles = ArtStyle::ALL.into_iter();
    let found = styles.find(|style| style.label() == label);
    found.unwrap_or_default()
}

fn art_of(name: &str, style: ArtStyle, round: u32) -> ArtOptions {
    let is_first = round == 0;
    let is_named = style == ArtStyle::Initials;
    let seed = match is_first || is_named {
        true => name.to_string(),
        false => format!("{name} {round}"),
    };
    let options = ArtOptions::new(seed, style);
    if is_named {
        let base = options.palette_index();
        return options.with_palette((base + round as usize) % 6);
    }
    options.with_shape(ArtShape::Circle)
}

fn style_segments() -> Vec<Segment> {
    let styles = [
        ArtStyle::Face,
        ArtStyle::Critter,
        ArtStyle::Initials,
        ArtStyle::Rings,
    ];
    let segments = styles.into_iter();
    segments
        .map(|style| Segment::new(style.label(), style.label()))
        .collect()
}

fn summary_of(text: &str) -> String {
    let people = count_of(names_of(text).len(), "person", Some("people"));
    let skipped = skipped_count_of(text);
    if skipped == 0 {
        return people;
    }
    let lines = count_of(skipped, "line", None);
    format!("{people}, {lines} left out")
}

#[component]
pub fn AvatarGenerator03() -> impl IntoView {
    let text = RwSignal::new(FIRST_NAMES.to_string());
    let style = RwSignal::new(ArtStyle::Face);
    let rounds = RwSignal::new(Vec::<String>::new());
    let names = Memo::new(move |_| text.with(|text| names_of(text)));
    let has_names = move || names.with(|names| !names.is_empty());
    let style_label = Signal::derive(move || style.get().label().to_string());
    let art_for = move |name: String| {
        Signal::derive(move || {
            let round = rounds.with(|rounds| rounds.iter().filter(|kept| **kept == name).count());
            art_of(&name, style.get(), round as u32)
        })
    };
    let person_view = move |name: String| {
        let options = art_for(name.clone());
        let title = name.clone();
        let shown = name.clone();
        let label = format!("Draw another one for {name}");
        let redraw = move |_: ev::MouseEvent| {
            let name = name.clone();
            rounds.update(|rounds| rounds.push(name));
        };
        view! {
            <li class=cn(
                &["group relative flex min-w-0 flex-col items-center gap-1.5", ENTER],
            )>
                <AvatarArt options=options class="size-14" />
                <span class="max-w-full truncate text-xs" title=title>
                    {shown}
                </span>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::IconSm
                    class="absolute top-9 left-1/2 ml-2 size-6 rounded-full opacity-0 transition-opacity group-hover:opacity-100 focus-visible:opacity-100 pointer-coarse:opacity-100"
                    attr:aria-label=label
                    on_click=redraw
                >
                    <RefreshCwIcon class="size-3" />
                </Button>
            </li>
        }
    };
    let stacked = move || {
        let shown = names.get().into_iter().take(STACKED);
        shown
            .map(|name| {
                view! { <AvatarArt options=art_for(name) class="ring-card size-8 ring-2" /> }
            })
            .collect_view()
    };
    let rest_text = move || {
        let hidden = names.with(Vec::len).saturating_sub(STACKED);
        if hidden == 0 {
            return "The whole team".to_string();
        }
        format!("and {hidden} more")
    };
    view! {
        <section
            aria-label="Team avatars"
            class=cn(
                &[CARD, "grid w-full max-w-3xl gap-1.5 p-1.5 md:grid-cols-[15rem_1fr]"],
            )
        >
            <div class="bg-foreground/[0.03] flex flex-col gap-2 rounded-lg p-3">
                <h3 class="text-sm font-medium">"Team"</h3>
                <Textarea
                    class="min-h-44 flex-1 text-[13px]"
                    attr:aria-label="Names, one per line"
                    attr:placeholder="One name per line"
                    value=text
                    on_value_change=move |next: String| text.set(next)
                />
                <p role="status" class="text-muted-foreground text-xs tabular-nums">
                    {move || text.with(|text| summary_of(text))}
                </p>
            </div>
            <div class="flex min-w-0 flex-col gap-4 p-2.5">
                <Segments
                    class="max-w-full overflow-x-auto"
                    label="Style of the set"
                    value=style_label
                    segments=style_segments()
                    on_value_change=move |label: String| style.set(style_named(&label))
                />
                <Show when=move || !has_names()>
                    <div class="text-muted-foreground flex flex-1 flex-col items-center justify-center gap-2 py-12 text-[13px]">
                        <UsersIcon class="size-5" />
                        "Write a name to draw the first avatar."
                    </div>
                </Show>
                <ul class="grid grid-cols-3 gap-x-2 gap-y-4 sm:grid-cols-4">
                    <For each=move || names.get() key=|name| name.clone() children=person_view />
                </ul>
                <Show when=has_names>
                    <div class="border-foreground/10 mt-auto flex items-center gap-3 border-t pt-3">
                        <div class="flex -space-x-2">{stacked}</div>
                        <span class="text-muted-foreground text-xs tabular-nums">{rest_text}</span>
                    </div>
                </Show>
            </div>
        </section>
    }
}
