use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::icons::{ChevronDownIcon, PencilIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
    DropdownMenuSeparator, DropdownMenuTrigger,
};
use crate::components::ui::input::Input;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::page_moves::focus_on;

use super::parts::panel::{HINT, PanelCard, use_focus_on_mount};

const TRIGGER: &str = "focus-visible:ring-ring/25 hover:bg-foreground/[0.05] data-popup-open:bg-foreground/[0.05] -mx-1.5 inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-start text-[13px] wrap-anywhere font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px] [&_svg]:size-3 [&_svg]:text-muted-foreground";

const LINE: &str = "grid grid-cols-[2rem_minmax(0,1fr)] gap-x-3 rounded-lg px-2 py-2.5";

struct Line {
    speaker: usize,
    at: &'static str,
    confidence: u32,
    text: &'static str,
}

static LINES: [Line; 6] = [
    Line {
        speaker: 0,
        at: "0:04",
        confidence: 97,
        text: "Thanks for coming. I want to leave with one date for the spring opening.",
    },
    Line {
        speaker: 1,
        at: "0:11",
        confidence: 94,
        text: "The floor is ready on the ninth, so any day after that works for me.",
    },
    Line {
        speaker: 0,
        at: "0:19",
        confidence: 58,
        text: "The lights arrive on the eleventh, I would not promise anything before.",
    },
    Line {
        speaker: 2,
        at: "0:27",
        confidence: 91,
        text: "Then I print the invitations for the fourteenth.",
    },
    Line {
        speaker: 1,
        at: "0:33",
        confidence: 61,
        text: "Can we keep one day in hand, in case the lights are late?",
    },
    Line {
        speaker: 0,
        at: "0:40",
        confidence: 96,
        text: "Good. The fifteenth it is, and we confirm on the twelfth.",
    },
];

const SURE_FROM: u32 = 80;

type Speakers = [usize; LINES.len()];

#[derive(Clone, PartialEq)]
struct Snapshot {
    names: Vec<String>,
    speakers: Speakers,
}

fn starting_snapshot() -> Snapshot {
    let mut speakers = [0; LINES.len()];
    for (index, line) in LINES.iter().enumerate() {
        speakers[index] = line.speaker;
    }
    let names = ["Speaker 1", "Speaker 2", "Speaker 3"];
    Snapshot {
        names: names.map(String::from).to_vec(),
        speakers,
    }
}

fn renamed(snapshot: &Snapshot, speaker: usize, name: &str) -> Snapshot {
    let mut next = snapshot.clone();
    next.names[speaker] = name.to_string();
    next
}

fn reassigned(snapshot: &Snapshot, line: usize, speaker: usize) -> Snapshot {
    let mut next = snapshot.clone();
    next.speakers[line] = speaker;
    next
}

fn is_unsure(line: usize, snapshot: &Snapshot, checked: &[usize]) -> bool {
    let is_low = LINES[line].confidence < SURE_FROM;
    let is_moved = snapshot.speakers[line] != LINES[line].speaker;
    let is_checked = checked.contains(&line);
    is_low && !is_moved && !is_checked
}

fn unsure_count(snapshot: &Snapshot, checked: &[usize]) -> usize {
    let lines = 0..LINES.len();
    lines
        .filter(|line| is_unsure(*line, snapshot, checked))
        .count()
}

fn status_of(unsure: usize) -> String {
    if unsure == 0 {
        return "Every line has its speaker.".to_string();
    }
    let lines = count_of(unsure, "line", None);
    format!("{lines} to check: the voices sound alike there.")
}

fn line_count_of(snapshot: &Snapshot, speaker: usize) -> String {
    let spoken = snapshot.speakers.iter();
    let count = spoken.filter(|current| **current == speaker).count();
    count_of(count, "line", None)
}

fn line_class_of(is_open: bool) -> &'static str {
    if is_open {
        return "bg-warning/10 transition-colors duration-200";
    }
    "transition-colors duration-200"
}

fn is_name_ready(name: &str) -> bool {
    !name.trim().is_empty()
}

fn avatar_seed_of(speaker: usize) -> String {
    format!("voice-{speaker}")
}

#[component]
fn SpeakerName(
    speaker: usize,
    snapshot: RwSignal<Snapshot>,
    editing: RwSignal<Option<usize>>,
    draft: RwSignal<String>,
) -> impl IntoView {
    let field = use_focus_on_mount();
    let rename_id = RwSignal::new(use_id());
    let name = move || snapshot.with(|current| current.names[speaker].clone());
    let is_editing = move || editing.get() == Some(speaker);
    let start_edit = move |_: ev::MouseEvent| {
        draft.set(untrack(name));
        editing.set(Some(speaker));
    };
    let stop_edit = move || {
        editing.set(None);
        focus_on(&rename_id.read_untracked());
    };
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let next_name = draft.with_untracked(|text| text.trim().to_string());
        if !is_name_ready(&next_name) {
            return;
        }
        let next = snapshot.with_untracked(|current| renamed(current, speaker, &next_name));
        snapshot.set(next);
        stop_edit();
    };
    let change_draft = move |next: String| draft.set(next);
    let leave = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            stop_edit();
        }
    };
    let cannot_save = Signal::derive(move || draft.with(|text| !is_name_ready(text)));
    let resting = move || {
        view! {
            <Button
                variant=ButtonVariant::Outline
                class="max-w-full"
                attr:id=rename_id.get_untracked()
                attr:aria-label=move || format!("Rename {}", name())
                on_click=start_edit
            >
                <Avatar seed=avatar_seed_of(speaker) class="size-4" />
                <span class="truncate">{name}</span>
                <span class="text-muted-foreground text-xs">
                    {move || snapshot.with(|current| line_count_of(current, speaker))}
                </span>
                <PencilIcon class="text-muted-foreground size-3" />
            </Button>
        }
    };
    view! {
        <Show when=is_editing fallback=resting>
            <form class="flex items-center gap-1.5" on:submit=save on:keydown=leave>
                <Input
                    value=draft
                    class="w-36"
                    attr:aria-label="Name of the speaker"
                    node_ref=field
                    on_value_change=change_draft
                />
                <Button r#type="submit" disabled=cannot_save>
                    "Save name"
                </Button>
            </form>
        </Show>
    }
}

#[component]
fn TranscriptLine(
    index: usize,
    snapshot: RwSignal<Snapshot>,
    checked: RwSignal<Vec<usize>>,
    editing: RwSignal<Option<usize>>,
    draft: RwSignal<String>,
) -> impl IntoView {
    let line = &LINES[index];
    let speaker = Memo::new(move |_| snapshot.with(|current| current.speakers[index]));
    let name = move || snapshot.with(|current| current.names[speaker.get()].clone());
    let is_open = Memo::new(move |_| {
        checked.with(|kept| snapshot.with(|current| is_unsure(index, current, kept)))
    });
    let seed = Signal::derive(move || avatar_seed_of(speaker.get()));
    let confirm = move |_: ev::MouseEvent| checked.update(|kept| kept.push(index));
    let rename = move |_: ev::MouseEvent| {
        draft.set(untrack(name));
        editing.set(Some(speaker.get_untracked()));
    };
    let options = move || {
        let names = snapshot.with(|current| current.names.clone());
        let options = names.into_iter().enumerate().map(move |(option, label)| {
            let choose = move |_: ev::MouseEvent| {
                let next = snapshot.with_untracked(|current| reassigned(current, index, option));
                snapshot.set(next);
                checked.update(|kept| kept.push(index));
            };
            view! {
                <DropdownMenuItem on_click=choose>
                    <Avatar seed=avatar_seed_of(option) class="size-4" />
                    {label}
                </DropdownMenuItem>
            }
        });
        options.collect_view()
    };
    view! {
        <li class=move || cn(&[LINE, line_class_of(is_open.get())])>
            <Avatar seed=seed class="mt-0.5 size-8" />
            <div class="min-w-0">
                <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
                    <DropdownMenu>
                        <DropdownMenuTrigger class=TRIGGER>
                            {name} <ChevronDownIcon />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent>
                            <DropdownMenuGroup>
                                <DropdownMenuLabel>"Who says this"</DropdownMenuLabel>
                                {options}
                            </DropdownMenuGroup>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem on_click=rename>
                                <PencilIcon />
                                "Rename this speaker"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <span class="text-muted-foreground text-xs tabular-nums">{line.at}</span>
                    <Show when=move || is_open.get()>
                        <Badge variant=BadgeVariant::Warning>
                            {format!("{}% sure", line.confidence)}
                        </Badge>
                    </Show>
                </div>
                <p class="text-[13px] leading-relaxed text-pretty">{line.text}</p>
                <Show when=move || is_open.get()>
                    <Button
                        size=ButtonSize::Sm
                        variant=ButtonVariant::Link
                        class="h-auto max-w-full px-0 pt-1 text-start wrap-anywhere whitespace-normal"
                        on_click=confirm
                    >
                        {move || format!("Yes, this is {}", name())}
                    </Button>
                </Show>
            </div>
        </li>
    }
}

#[component]
pub fn AiStudio10() -> impl IntoView {
    let start = starting_snapshot();
    let speaker_count = start.names.len();
    let snapshot = RwSignal::new(start);
    let checked = RwSignal::new(Vec::<usize>::new());
    let editing = RwSignal::new(None::<usize>);
    let draft = RwSignal::new(String::new());
    let status = Signal::derive(move || {
        let unsure = checked.with(|kept| snapshot.with(|current| unsure_count(current, kept)));
        status_of(unsure)
    });
    let names = (0..speaker_count).map(move |speaker| {
        view! { <SpeakerName speaker=speaker snapshot=snapshot editing=editing draft=draft /> }
    });
    let lines = (0..LINES.len()).map(move |index| {
        view! {
            <TranscriptLine
                index=index
                snapshot=snapshot
                checked=checked
                editing=editing
                draft=draft
            />
        }
    });

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Opening day, planning call"
            hint=status
            note="Fictional recording. Name a speaker once and every line follows."
        >
            <div class="flex flex-wrap gap-2">{names.collect_view()}</div>
            <ol class="-mx-2 flex flex-col gap-0.5">{lines.collect_view()}</ol>
            <p class=HINT>"Click a name in the transcript to give the line to someone else."</p>
            <LiveRegion message=status />
        </PanelCard>
    }
}
