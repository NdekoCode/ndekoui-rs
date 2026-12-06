use leptos::ev;
use leptos::html::Section;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement};
use ndekoui_leptos::icons::ArrowRightToLineIcon;
use ndekoui_leptos::motion::{
    CubicBezier, LayoutSlide, PresenceMotion, Target, Transition, TravelGroup, use_layout_slide,
    use_position_travel, use_presence, use_travel_group,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::parts::motion_parts::RollingCount;
use super::parts::subtask_data::key_of;
use super::parts::subtask_parts::{StatusGlyph, StatusId, spoken_text_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NoteLine {
    id: &'static str,
    text: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ConvertedLine {
    line: NoteLine,
    number: u32,
}

const NOTES: [NoteLine; 4] = [
    NoteLine {
        id: "n1",
        text: "Finance wants the invoice number as the first column",
    },
    NoteLine {
        id: "n2",
        text: "Amounts keep two decimals, with a dot",
    },
    NoteLine {
        id: "n3",
        text: "Empty exports still download a header row",
    },
    NoteLine {
        id: "n4",
        text: "Name the file after the date range",
    },
];

const FIRST_NUMBER: u32 = 231;

const TRAVEL: Transition = Transition::spring(0.35, 0.0);

const INSTANT: Transition = Transition::Instant;

/// motion's own transition for opacity, as the note line gives none.
const OPACITY_DEFAULT: Transition = Transition::tween(0.3, CubicBezier::new(0.25, 0.1, 0.35, 1.0));

const FADED: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const EMPTY_NOTE_FADE: PresenceMotion = PresenceMotion {
    initial: FADED,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADED,
    transition: OPACITY_DEFAULT,
    delay: 0.0,
    exit_transition: OPACITY_DEFAULT,
    exit_delay: 0.0,
};

const NOTE_ROW: &str =
    "group/row hover:bg-foreground/[0.03] flex min-h-9 items-center gap-3 rounded-lg ps-2.5 pe-1";

const CONVERT: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 inline-flex h-7 shrink-0 cursor-pointer items-center gap-1.5 rounded-md px-2 text-xs font-medium opacity-0 transition-[opacity,background-color,color] outline-none group-focus-within/row:opacity-100 group-hover/row:opacity-100 focus-visible:ring-[3px] pointer-coarse:opacity-100";

const EMPTY_HINT: &str = "hairline-border border-foreground/20 text-muted-foreground mt-1.5 rounded-lg border-dashed px-3 py-2.5 text-[13px]";

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    TRAVEL
}

/// The travel group of a note line: one per line, as its `layoutId`.
fn travel_group_of(groups: &[TravelGroup; 4], line: NoteLine) -> TravelGroup {
    let mut lines = NOTES.iter();
    let index = lines.position(|note| note.id == line.id);
    let index = index.unwrap_or_default();
    groups[index]
}

fn without_line(notes: &[NoteLine], line: NoteLine) -> Vec<NoteLine> {
    let kept = notes.iter().filter(|note| note.id != line.id);
    kept.copied().collect()
}

fn index_of_line(notes: &[NoteLine], line: NoteLine) -> Option<usize> {
    let mut lines = notes.iter();
    lines.position(|note| note.id == line.id)
}

/// The buttons of the note rows, in order.
fn note_buttons_of(list: &Element) -> Vec<Element> {
    let mut buttons = Vec::new();
    let mut row = list.first_element_child();
    while let Some(element) = row {
        let found = element.query_selector("button");
        row = element.next_element_sibling();
        let button = found.ok().flatten();
        if let Some(button) = button {
            buttons.push(button);
        }
    }
    buttons
}

/// Focuses the note button at `index`, or the last one.
fn focus_note_button(section: &Element, index: usize) {
    let list = section.query_selector("ul");
    let Some(list) = list.ok().flatten() else {
        return;
    };
    let buttons = note_buttons_of(&list);
    let Some(last_index) = buttons.len().checked_sub(1) else {
        return;
    };
    let target_index = index.min(last_index);
    let target = buttons[target_index].clone();
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

#[component]
fn NoteRow(
    line: NoteLine,
    travel: TravelGroup,
    on_convert: Callback<(NoteLine, bool)>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || travel_of(should_reduce_motion.get()));
    let moved = use_position_travel(travel, transition);
    let label = format!("Make \"{}\" a sub-task", line.text);
    let convert = move |event: ev::MouseEvent| {
        let is_from_keyboard = event.detail() == 0;
        on_convert.run((line, is_from_keyboard));
    };
    view! {
        <li node_ref=moved.node() class=NOTE_ROW>
            <span aria-hidden="true" class="bg-foreground/30 size-1 shrink-0 rounded-full"></span>
            <span class="min-w-0 flex-1 text-[13px] leading-5">{line.text}</span>
            <button type="button" on:click=convert aria-label=label class=CONVERT>
                <ArrowRightToLineIcon class="size-3.5 rotate-90" />
                "Sub-task"
            </button>
        </li>
    }
}

#[component]
fn SubtaskRow(line: ConvertedLine, travel: TravelGroup) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = Signal::derive(move || travel_of(should_reduce_motion.get()));
    let moved = use_position_travel(travel, transition);
    view! {
        <li node_ref=moved.node() class="flex min-h-9 items-center gap-3 rounded-lg px-2.5">
            <StatusGlyph status=StatusId::Todo />
            <span class="text-muted-foreground w-16 shrink-0 text-xs tabular-nums">
                {key_of(line.number)}
            </span>
            <span class="min-w-0 flex-1 text-[13px] leading-5">{line.line.text}</span>
        </li>
    }
}

/// Measures both lists where they stand, before a note becomes a sub-task.
fn slide_lists(slides: [LayoutSlide; 2], should_reduce_motion: bool) {
    let transition = travel_of(should_reduce_motion);
    for slide in slides {
        slide.slide_on_change(transition, should_reduce_motion);
    }
}

/// Notes that become sub-tasks: the line travels from the notes to the
/// sub-tasks, and the rows around it slide to their new places.
#[component]
pub fn Subtask07() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let notes = RwSignal::new(NOTES.to_vec());
    let converted = RwSignal::new(Vec::<ConvertedLine>::new());
    let announcement = RwSignal::new(String::new());
    let focus_index = RwSignal::new(None::<usize>);
    let section_ref = NodeRef::<Section>::new();
    let groups: [TravelGroup; 4] = std::array::from_fn(|_| use_travel_group());
    let notes_slide = use_layout_slide();
    let converted_slide = use_layout_slide();
    let has_no_notes = Signal::derive(move || notes.with(Vec::is_empty));
    let has_converted = move || converted.with(|lines| !lines.is_empty());
    let converted_count = Signal::derive(move || converted.with(Vec::len));
    let empty_note = use_presence(has_no_notes, EMPTY_NOTE_FADE);
    // Effects run after the page shows the new notes.
    Effect::new(move |_| {
        let index = focus_index.get();
        notes.track();
        let Some(index) = index else {
            return;
        };
        let Some(section) = section_ref.get_untracked() else {
            return;
        };
        focus_note_button(&section, index);
    });
    let convert = Callback::new(move |(line, is_from_keyboard): (NoteLine, bool)| {
        let converted_lines = converted.with_untracked(Vec::len);
        let count = u32::try_from(converted_lines).unwrap_or_default();
        let number = FIRST_NUMBER + count;
        if is_from_keyboard {
            let index = notes.with_untracked(|current| index_of_line(current, line));
            focus_index.set(index);
        }
        let reduce = should_reduce_motion.get_untracked();
        slide_lists([notes_slide, converted_slide], reduce);
        notes.update(|current| *current = without_line(current, line));
        let converted_line = ConvertedLine { line, number };
        converted.update(|current| current.push(converted_line));
        let key = key_of(number);
        announcement.set(format!("{} is now sub-task {key}", line.text));
    });
    view! {
        <section node_ref=section_ref aria-label="Notes and sub-tasks" class="w-full max-w-md">
            <h3 class="px-2.5 text-sm font-medium">"Notes"</h3>
            <ul node_ref=notes_slide.node() class="mt-1.5">
                <For each=move || notes.get() key=|line| line.id let:line>
                    <NoteRow
                        line=line
                        travel=travel_group_of(&groups, line)
                        on_convert=convert
                    />
                </For>
            </ul>
            <Show when=move || empty_note.is_mounted()>
                <p
                    class="text-muted-foreground px-2.5 py-2 text-[13px]"
                    style=move || empty_note.style()
                    node_ref=empty_note.node()
                >
                    "Every note is a sub-task now"
                </p>
            </Show>
            <div
                node_ref=notes_slide.item()
                class="mt-5 flex items-baseline justify-between gap-3 px-2.5"
            >
                <h3 class="text-sm font-medium">"Sub-tasks"</h3>
                <span class="text-muted-foreground text-xs">
                    <RollingCount value=converted_count />
                    " created from notes"
                </span>
            </div>
            <ul node_ref=converted_slide.node() class="mt-1.5">
                <For each=move || converted.get() key=|converted_line| converted_line.line.id let:converted_line>
                    <SubtaskRow
                        line=converted_line
                        travel=travel_group_of(&groups, converted_line.line)
                    />
                </For>
            </ul>
            <Show when=move || !has_converted()>
                <p class=EMPTY_HINT>"Turn a note into a sub-task with the button on its line"</p>
            </Show>
            <p aria-live="polite" class="sr-only">
                {move || spoken_text_of(announcement.get())}
            </p>
        </section>
    }
}
