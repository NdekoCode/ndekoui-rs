use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{FileTextIcon, PinIcon};

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::{PRESS_LEAD_MS, use_press};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::live_region::LiveRegion;

use super::parts::people::{AMARA, JONAS, Person};
use super::parts::pressed_shape::pressed_shape_of;
use super::parts::use_card_demo::use_card_demo;
use super::parts::use_peek::{use_hover, use_peek};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaperFile {
    pub name: &'static str,
    /// The kind and the size as they read: "PDF", "2.4 MB".
    pub kind: &'static str,
    pub size: &'static str,
    /// When it last changed, as the card shows it: "Edited 2h ago".
    pub edited: &'static str,
}

const FILE_GEM: &str = "--gem:var(--primary)";

const STACK: &str = "group/stack @container relative block h-60 w-full cursor-pointer rounded-xl text-start outline-none transition-[scale] duration-150 ease-(--ease-out-strong) active:scale-[0.98] focus-visible:ring-ring focus-visible:ring-offset-background focus-visible:ring-2 focus-visible:ring-offset-4";

/// A piece rises first and turns a moment later: the second delay is the
/// one of its rotation.
const MOVING: &str = "origin-bottom transition-[translate,rotate] duration-300 ease-(--ease-out-strong) [transition-delay:0ms,70ms]";

const SHEET: &str = "bg-card hairline-ring ring-border absolute inset-x-14 bottom-4 flex h-32 flex-col gap-2 rounded-lg p-3 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Two profile cards fan out side by side, so they narrow under 20rem to
/// keep the names in the clear.
const PROFILE: &str = "bg-card hairline-ring ring-border absolute bottom-24 flex h-14 w-36 items-center gap-2 rounded-lg p-2 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @max-xs:w-32";

/// Each sheet rests behind the card with its top showing, and has its own
/// place in the fan.
const SHEET_POSES: [&str; 3] = [
    "-translate-y-3 -rotate-2 group-data-[fanned=true]/stack:-translate-x-6 group-data-[fanned=true]/stack:-translate-y-16 group-data-[fanned=true]/stack:rotate-[-8deg]",
    "-translate-y-3 rotate-2 group-data-[fanned=true]/stack:translate-x-6 group-data-[fanned=true]/stack:-translate-y-16 group-data-[fanned=true]/stack:rotate-[8deg]",
    "-translate-y-5 group-data-[fanned=true]/stack:-translate-y-20",
];

const PROFILE_POSES: [&str; 2] = [
    "start-7 -rotate-6 group-data-[fanned=true]/stack:-translate-x-5 group-data-[fanned=true]/stack:-translate-y-12 group-data-[fanned=true]/stack:rotate-[-10deg] @max-3xs:start-5",
    "end-7 rotate-6 group-data-[fanned=true]/stack:translate-x-5 group-data-[fanned=true]/stack:-translate-y-12 group-data-[fanned=true]/stack:rotate-[10deg] @max-3xs:end-5",
];

const PRESS_LEAD: f64 = PRESS_LEAD_MS as f64;

#[component]
fn Sheet(pose: &'static str) -> impl IntoView {
    let sheet = cn(&[SHEET, MOVING]);
    let classes = cn(&[&sheet, pose]);
    view! {
        <span aria-hidden="true" class=classes>
            <span class="bg-foreground/10 h-1 w-2/3 rounded-full"></span>
            <span class="bg-foreground/10 h-1 rounded-full"></span>
            <span class="bg-foreground/10 h-1 w-5/6 rounded-full"></span>
        </span>
    }
}

#[component]
fn ProfileCard(person: Person, pose: &'static str) -> impl IntoView {
    let profile = cn(&[PROFILE, MOVING]);
    let classes = cn(&[&profile, pose]);
    view! {
        <span aria-hidden="true" class=classes>
            <Avatar seed=person.name class="size-7 @max-xs:size-6" />
            <span class="min-w-0">
                <span class="block truncate text-xs font-medium">{person.name}</span>
                <span class="text-muted-foreground block truncate text-xs">{person.role}</span>
            </span>
        </span>
    }
}

fn shared_with_of(people: &[Person]) -> String {
    if people.is_empty() {
        return "not shared yet".to_string();
    }
    let names: Vec<&str> = people.iter().map(|person| person.name).collect();
    let list = names.join(" and ");
    format!("shared with {list}")
}

/// A file with the papers and the people it is shared with tucked behind
/// it. A look closer fans them out; a press keeps them fanned.
#[component]
fn PaperStack(
    file: PaperFile,
    /// The people the file is shared with. The first two have their card
    /// behind it.
    people: Vec<Person>,
    /// Whether the stack stays fanned out once the pointer has left.
    #[prop(into)]
    is_pinned: Signal<bool>,
    #[prop(into)] on_pinned_change: Callback<bool>,
    /// Fans the stack out with no pointer on it, for a demonstration.
    #[prop(into, optional)]
    is_fanned: Signal<bool>,
    /// Shows the stack held down, for a demonstration that presses it.
    #[prop(into, optional)]
    is_pressed: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let peek = use_peek();
    let is_held_open = move || is_fanned.get() || is_pinned.get();
    let shows_fan = move || peek.is_peeking() || is_held_open();
    let shared_with = shared_with_of(&people);
    let label = format!("{}, {shared_with}. Keep the papers fanned out", file.name);
    let toggle_pinned = move |_| {
        let next_is_pinned = !is_pinned.get_untracked();
        on_pinned_change.run(next_is_pinned);
    };
    let classes = move || {
        let pressed_shape = pressed_shape_of(is_pressed.get());
        let caller_classes = class.get().unwrap_or_default();
        cn(&[STACK, pressed_shape, &caller_classes])
    };
    let swap_key = Signal::derive(move || is_pinned.get().to_string());
    let kind_and_size = format!("{} · {}", file.kind, file.size);
    let shown_people: Vec<Person> = people.iter().take(PROFILE_POSES.len()).copied().collect();
    let sheets = move || {
        SHEET_POSES
            .iter()
            .map(|pose| view! { <Sheet pose=*pose /> })
            .collect_view()
    };
    let profiles = move || {
        shown_people
            .iter()
            .zip(PROFILE_POSES)
            .map(|(person, pose)| view! { <ProfileCard person=*person pose=pose /> })
            .collect_view()
    };
    let avatars = move || {
        people
            .iter()
            .map(|person| {
                view! {
                    <Avatar seed=person.name class="ring-card -ms-1.5 size-5 ring-2 first:ms-0" />
                }
            })
            .collect_view()
    };
    view! {
        <button
            type="button"
            aria-pressed=move || is_pinned.get().to_string()
            aria-label=label
            data-fanned=move || shows_fan().to_string()
            on:click=toggle_pinned
            on:pointerenter=move |event| peek.hover.starts(&event)
            on:pointerleave=move |_| peek.hover.ends()
            on:focus=move |event| peek.focus_enters(&event)
            on:blur=move |_| peek.focus_leaves()
            class=classes
        >
            {sheets}
            {profiles}
            <span class="bg-card hairline-ring ring-border absolute inset-x-10 bottom-0 flex h-36 flex-col justify-between rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] @max-xs:inset-x-4">
                <span class="flex items-start gap-3">
                    <span
                        style=FILE_GEM
                        class="gem-plate flex size-9 shrink-0 items-center justify-center rounded-lg"
                    >
                        <FileTextIcon class="size-4" />
                    </span>
                    <span class="min-w-0 flex-1">
                        <span class="line-clamp-2 text-[13px] font-medium">{file.name}</span>
                        <span class="text-muted-foreground block truncate text-xs tabular-nums">
                            {kind_and_size}
                        </span>
                    </span>
                    <Swap swap_key=swap_key class="mt-0.5">
                        <Show when=move || is_pinned.get()>
                            <PinIcon fill="currentColor" class="text-primary-ink size-4" />
                        </Show>
                        <Show when=move || !is_pinned.get()>
                            <PinIcon class="text-muted-foreground size-4" />
                        </Show>
                    </Swap>
                </span>
                <span class="flex items-center justify-between gap-2">
                    <span class="flex items-center">{avatars}</span>
                    <span class="text-muted-foreground truncate text-xs">{file.edited}</span>
                </span>
            </span>
        </button>
    }
}

const FILE: PaperFile = PaperFile {
    name: "Board report, third quarter.pdf",
    kind: "PDF",
    size: "2.4 MB",
    edited: "Edited 2h ago",
};

fn announcement_of(is_pinned: bool) -> String {
    if is_pinned {
        return "The papers stay fanned out".to_string();
    }
    "The papers are back behind the card".to_string()
}

/// A stack of papers behind a file card: a look closer fans the papers
/// and the people it is shared with out, a press keeps them fanned. The
/// demonstration fans it, pins it and lets it go.
#[component]
pub fn Card10() -> impl IntoView {
    let is_pinned = RwSignal::new(false);
    let is_fanned = RwSignal::new(false);
    let announcement = RwSignal::new(String::new());
    let (pressed, press) = use_press::<()>();
    let hover = use_hover();
    let start_over = move || {
        is_pinned.set(false);
        is_fanned.set(false);
    };
    // Only a person's press is said: a pointer resting on the stack pauses
    // the demonstration, and that pause must stay silent.
    let pin_from_stack = Callback::new(move |next_is_pinned: bool| {
        is_pinned.set(next_is_pinned);
        let message = announcement_of(next_is_pinned);
        announcement.set(message);
    });
    let steps = vec![
        AutoplayStep::new(1500.0, move || is_fanned.set(true)),
        AutoplayStep::new(1700.0, move || press.run(())),
        AutoplayStep::new(PRESS_LEAD, move || is_pinned.set(true)),
        AutoplayStep::new(500.0, move || is_fanned.set(false)),
        AutoplayStep::new(1900.0, move || press.run(())),
        AutoplayStep::new(PRESS_LEAD, move || is_pinned.set(false)),
    ];
    let is_enabled = Signal::derive(move || !hover.is_hovered());
    let options = AutoplayOptions::new()
        .loop_after(1400.0)
        .on_reset(start_over)
        .enabled(is_enabled);
    let demo = use_card_demo(steps, options);
    // A pointer on the piece only pauses the demonstration: its fan holds
    // then, and lets go once a person took over.
    let holds_demo_pose = move || demo.is_autoplaying.get() || hover.is_hovered();
    let is_demo_fanned = Signal::derive(move || is_fanned.get() && holds_demo_pose());
    let is_pressed = Signal::derive(move || pressed.get().is_some());
    let message = Signal::derive(move || announcement.get());
    view! {
        <div
            node_ref=demo.node_ref
            class="min-h-60 w-full max-w-[20rem]"
            on:pointerenter=move |event| hover.starts(&event)
            on:pointerleave=move |_| hover.ends()
        >
            <PaperStack
                file=FILE
                people=vec![AMARA, JONAS]
                is_pinned=is_pinned
                on_pinned_change=pin_from_stack
                is_fanned=is_demo_fanned
                is_pressed=is_pressed
            />
            <LiveRegion message=message />
        </div>
    }
}
