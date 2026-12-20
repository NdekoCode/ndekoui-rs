use dioxus::prelude::*;
use ndekoui_dioxus::icons::ArrowRightToLineIcon;
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMotion, Target, Transition, TravelGroup, use_layout_slide,
    use_position_travel, use_presence, use_travel_group,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use self::parts::motion_parts::RollingCount;
use self::parts::subtask_data::key_of;
use self::parts::subtask_parts::{StatusGlyph, StatusId};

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

/// Where the focus script takes the mark of the notes list.
const MARK_SLOT: &str = "__MARK__";

/// Where the focus script takes the index of the button to focus.
const INDEX_SLOT: &str = "__INDEX__";

/// Focuses the note button at `__INDEX__`, or the last one.
const FOCUS_NOTE: &str = r#"
const list = document.querySelector(`[data-ndekoui-slide="__MARK__"]`);
if (!list) {
  return;
}
const buttons = list.querySelectorAll("button");
const lastIndex = buttons.length - 1;
const targetIndex = Math.min(__INDEX__, lastIndex);
const target = buttons[targetIndex];
target?.focus();
"#;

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

/// Where the page draws the notes: the order of their lines.
fn notes_layout_of(notes: &[NoteLine]) -> String {
    let ids: Vec<&str> = notes.iter().map(|line| line.id).collect();
    ids.join("|")
}

/// Where the page draws the sub-tasks: the order of their lines.
fn converted_layout_of(lines: &[ConvertedLine]) -> String {
    let ids: Vec<&str> = lines
        .iter()
        .map(|converted_line| converted_line.line.id)
        .collect();
    ids.join("|")
}

#[component]
fn NoteRow(
    line: NoteLine,
    travel: TravelGroup,
    on_convert: EventHandler<(NoteLine, bool)>,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = travel_of(should_reduce_motion());
    let moved = use_position_travel(travel, transition);
    let label = format!("Make \"{}\" a sub-task", line.text);
    // A click that no pointer press came before comes from the keyboard,
    // as React reads it from `event.detail === 0`.
    let mut is_pointer_press = use_hook(|| CopyValue::new(false));
    let press = move |_| is_pointer_press.set(true);
    let convert = move |_| {
        let was_pointer_press = *is_pointer_press.peek();
        is_pointer_press.set(false);
        let is_from_keyboard = !was_pointer_press;
        on_convert.call((line, is_from_keyboard));
    };
    rsx! {
        li {
            class: NOTE_ROW,
            "data-ndekoui-travel": moved.mark(),
            onmounted: move |event| moved.on_mounted(event),
            span {
                "aria-hidden": "true",
                class: "bg-foreground/30 size-1 shrink-0 rounded-full",
            }
            span { class: "min-w-0 flex-1 text-[13px] leading-5", {line.text} }
            button {
                r#type: "button",
                onpointerdown: press,
                onclick: convert,
                aria_label: label,
                class: CONVERT,
                ArrowRightToLineIcon { class: "size-3.5 rotate-90" }
                "Sub-task"
            }
        }
    }
}

#[component]
fn SubtaskRow(line: ConvertedLine, travel: TravelGroup) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let transition = travel_of(should_reduce_motion());
    let moved = use_position_travel(travel, transition);
    let key = key_of(line.number);
    rsx! {
        li {
            class: "flex min-h-9 items-center gap-3 rounded-lg px-2.5",
            "data-ndekoui-travel": moved.mark(),
            onmounted: move |event| moved.on_mounted(event),
            StatusGlyph { status: StatusId::Todo }
            span { class: "text-muted-foreground w-16 shrink-0 text-xs tabular-nums",
                "{key}"
            }
            span { class: "min-w-0 flex-1 text-[13px] leading-5", {line.line.text} }
        }
    }
}

/// Notes that become sub-tasks: the line travels from the notes to the
/// sub-tasks, and the rows around it slide to their new places.
#[component]
pub fn Subtask07() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut notes = use_signal(|| NOTES.to_vec());
    let mut converted = use_signal(Vec::<ConvertedLine>::new);
    let mut announcement = use_signal(String::new);
    let mut focus_index = use_signal(|| None::<usize>);
    let groups: [TravelGroup; 4] = std::array::from_fn(|_| use_travel_group());
    let notes_slide = use_layout_slide();
    let converted_slide = use_layout_slide();
    let reduce = should_reduce_motion();
    let transition = travel_of(reduce);
    let notes_layout = notes_layout_of(&notes.read());
    let converted_layout = converted_layout_of(&converted.read());
    // Before the render changes the page, the lists measure where they stand.
    notes_slide.follow(&notes_layout, &transition, reduce);
    converted_slide.follow(&converted_layout, &transition, reduce);
    let has_no_notes = notes.read().is_empty();
    let has_converted = !converted.read().is_empty();
    let converted_count = converted.read().len();
    let empty_note = use_presence(has_no_notes, EMPTY_NOTE_FADE);
    // Effects run once the page shows the new notes.
    use_effect(move || {
        let index = focus_index();
        let _ = notes.read();
        let Some(index) = index else {
            return;
        };
        let Some(mark) = notes_slide.mark() else {
            return;
        };
        let target = index.to_string();
        let script = FOCUS_NOTE.replace(MARK_SLOT, &mark);
        let script = script.replace(INDEX_SLOT, &target);
        // The script needs no answer: it runs on its own.
        let _ = document::eval(&script);
    });
    let convert = move |(line, is_from_keyboard): (NoteLine, bool)| {
        let converted_lines = converted.peek().len();
        let count = u32::try_from(converted_lines).unwrap_or_default();
        let number = FIRST_NUMBER + count;
        if is_from_keyboard {
            let index = index_of_line(&notes.peek(), line);
            focus_index.set(index);
        }
        let kept = without_line(&notes.peek(), line);
        notes.set(kept);
        let converted_line = ConvertedLine { line, number };
        converted.write().push(converted_line);
        let key = key_of(number);
        announcement.set(format!("{} is now sub-task {key}", line.text));
    };
    rsx! {
        section { aria_label: "Notes and sub-tasks", class: "w-full max-w-md",
            h3 { class: "px-2.5 text-sm font-medium", "Notes" }
            ul {
                class: "mt-1.5",
                "data-ndekoui-slide": notes_slide.mark(),
                onmounted: move |event| notes_slide.on_mounted(event),
                for line in notes() {
                    NoteRow {
                        key: "{line.id}",
                        line,
                        travel: travel_group_of(&groups, line),
                        on_convert: convert,
                    }
                }
            }
            if empty_note.is_mounted() {
                p {
                    class: "text-muted-foreground px-2.5 py-2 text-[13px]",
                    style: empty_note.style(),
                    "data-ndekoui-presence": empty_note.mark(),
                    onmounted: move |event| empty_note.on_mounted(event),
                    "Every note is a sub-task now"
                }
            }
            div {
                class: "mt-5 flex items-baseline justify-between gap-3 px-2.5",
                "data-ndekoui-slide-item": notes_slide.mark(),
                onmounted: move |event| notes_slide.on_mounted(event),
                h3 { class: "text-sm font-medium", "Sub-tasks" }
                span { class: "text-muted-foreground text-xs",
                    RollingCount { value: converted_count }
                    " created from notes"
                }
            }
            ul {
                class: "mt-1.5",
                "data-ndekoui-slide": converted_slide.mark(),
                onmounted: move |event| converted_slide.on_mounted(event),
                for converted_line in converted() {
                    SubtaskRow {
                        key: "{converted_line.line.id}",
                        line: converted_line,
                        travel: travel_group_of(&groups, converted_line.line),
                    }
                }
            }
            if !has_converted {
                p { class: EMPTY_HINT, "Turn a note into a sub-task with the button on its line" }
            }
            p { aria_live: "polite", class: "sr-only", "{announcement}" }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
