use leptos::ev;
use leptos::prelude::*;

use ndekoui_leptos::icons::UndoIcon;
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::page_moves::reveal_in;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::panel::{HINT, Meter, PICK, PanelCard};

const ROW: &str = "flex w-full items-center gap-3 px-3 py-2.5";

const LIST: &str = "focus-visible:ring-ring/25 flex max-h-80 flex-col gap-0.5 overflow-y-auto rounded-lg p-0.5 outline-none focus-visible:ring-[3px]";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tag {
    Question,
    Problem,
    Praise,
}

const TAGS: [Tag; 3] = [Tag::Question, Tag::Problem, Tag::Praise];

struct Example {
    text: &'static str,
    source: &'static str,
    tag: Option<Tag>,
}

static EXAMPLES: [Example; 8] = [
    Example {
        text: "Can I change the address after the order is paid?",
        source: "Email",
        tag: Some(Tag::Question),
    },
    Example {
        text: "The lamp arrived with a broken switch.",
        source: "Chat",
        tag: Some(Tag::Problem),
    },
    Example {
        text: "The new checkout took me ten seconds, lovely.",
        source: "Survey",
        tag: None,
    },
    Example {
        text: "Do you deliver to Faroe on Saturdays?",
        source: "Chat",
        tag: None,
    },
    Example {
        text: "I was charged twice for order 4418.",
        source: "Email",
        tag: None,
    },
    Example {
        text: "The person on the phone was patient and kind.",
        source: "Survey",
        tag: None,
    },
    Example {
        text: "My voucher disappears when I go back one step.",
        source: "Chat",
        tag: None,
    },
    Example {
        text: "Is the oak table available in a darker finish?",
        source: "Email",
        tag: None,
    },
];

type Tags = [Option<Tag>; EXAMPLES.len()];

fn starting_tags() -> Tags {
    let mut tags = [None; EXAMPLES.len()];
    for (index, example) in EXAMPLES.iter().enumerate() {
        tags[index] = example.tag;
    }
    tags
}

fn label_of(tag: Tag) -> &'static str {
    match tag {
        Tag::Question => "Question",
        Tag::Problem => "Problem",
        Tag::Praise => "Praise",
    }
}

fn variant_of(tag: Tag) -> BadgeVariant {
    match tag {
        Tag::Question => BadgeVariant::Info,
        Tag::Problem => BadgeVariant::Destructive,
        Tag::Praise => BadgeVariant::Success,
    }
}

fn tag_of_key(key: &str) -> Option<Tag> {
    match key {
        "1" => Some(Tag::Question),
        "2" => Some(Tag::Problem),
        "3" => Some(Tag::Praise),
        _ => None,
    }
}

fn is_listed(tag: Option<Tag>, view: &str) -> bool {
    match view {
        "open" => tag.is_none(),
        "done" => tag.is_some(),
        _ => true,
    }
}

fn listed_rows(tags: &Tags, view: &str) -> Vec<usize> {
    let mut rows = Vec::new();
    for (index, tag) in tags.iter().enumerate() {
        if is_listed(*tag, view) {
            rows.push(index);
        }
    }
    rows
}

fn done_count(tags: &Tags) -> usize {
    tags.iter().flatten().count()
}

fn next_open(tags: &Tags, from: usize) -> usize {
    let count = tags.len();
    for step in 1..=count {
        let index = (from + step) % count;
        if tags[index].is_none() {
            return index;
        }
    }
    from
}

fn moved(rows: &[usize], active: usize, key: &str) -> Option<usize> {
    let position = rows.iter().position(|row| *row == active);
    let position = position.unwrap_or_default();
    let next = match key {
        "ArrowDown" => position + 1,
        "ArrowUp" => position.saturating_sub(1),
        _ => return None,
    };
    let last = rows.len().checked_sub(1)?;
    Some(rows[next.min(last)])
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "All"),
        Segment::new("open", "To label"),
        Segment::new("done", "Labelled"),
    ]
}

fn row_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

fn row_class_of(is_active: bool) -> String {
    if is_active {
        return cn(&[PICK, ROW, "bg-primary/[0.08]"]);
    }
    cn(&[PICK, ROW, "hover:bg-foreground/[0.03]"])
}

fn percent_of(done: usize) -> f64 {
    let share = done as f64 / EXAMPLES.len() as f64;
    share * 100.0
}

fn empty_line_of(view: &str) -> &'static str {
    if view == "open" {
        return "Every row has a label. The set is ready to use.";
    }
    "No labelled row yet."
}

fn badge_view(tag: Option<Tag>) -> impl IntoView {
    let Some(tag) = tag else {
        return view! { <Badge variant=BadgeVariant::Outline>"No label"</Badge> }.into_any();
    };
    view! {
        <Badge
            variant=variant_of(tag)
            class="transition-[opacity,scale] duration-150 starting:scale-90 starting:opacity-0"
        >
            {label_of(tag)}
        </Badge>
    }
    .into_any()
}

#[component]
fn ExampleRow(
    index: usize,
    base: RwSignal<String>,
    tags: RwSignal<Tags>,
    active: RwSignal<usize>,
) -> impl IntoView {
    let is_active = move || active.get() == index;
    let tag = Memo::new(move |_| tags.get()[index]);
    view! {
        <button
            type="button"
            id=row_id_of(&base.read_untracked(), index)
            tabindex="-1"
            aria-pressed=move || is_active().to_string()
            class=move || row_class_of(is_active())
            on:click=move |_| active.set(index)
        >
            <span class="min-w-0 flex-1 text-[13px]">
                {EXAMPLES[index].text}
                <span class="text-muted-foreground block text-xs">{EXAMPLES[index].source}</span>
            </span>
            {move || badge_view(tag.get())}
        </button>
    }
}

#[component]
pub fn AiStudio04() -> impl IntoView {
    let tags = RwSignal::new(starting_tags());
    let past = RwSignal::new(Vec::<Tags>::new());
    let view = RwSignal::new("all".to_string());
    let active = RwSignal::new(2_usize);
    let base = RwSignal::new(use_id());
    let rows = Memo::new(move |_| view.with(|name| listed_rows(&tags.get(), name)));
    let done = Signal::derive(move || done_count(&tags.get()));
    let total = EXAMPLES.len();

    let go_to = move |index: usize| {
        active.set(index);
        let list = base.read_untracked();
        reveal_in(&list, &row_id_of(&list, index), 2.0);
    };
    let put = move |tag: Tag| {
        let before = tags.get_untracked();
        let index = active.get_untracked();
        let is_visible = view.with_untracked(|name| is_listed(before[index], name));
        if !is_visible {
            return;
        }
        past.update(|kept| kept.push(before));
        tags.update(|current| current[index] = Some(tag));
        let after = tags.get_untracked();
        go_to(next_open(&after, index));
    };
    let press = move |event: ev::KeyboardEvent| {
        let key = event.key();
        if let Some(tag) = tag_of_key(&key) {
            put(tag);
            return;
        }
        let shown = rows.get_untracked();
        let Some(next) = moved(&shown, active.get_untracked(), &key) else {
            return;
        };
        event.prevent_default();
        go_to(next);
    };
    let undo = move |_: ev::MouseEvent| {
        let last = past.try_update(Vec::pop).flatten();
        if let Some(last) = last {
            tags.set(last);
        }
    };
    let has_no_past = Signal::derive(move || past.with(Vec::is_empty));
    let change_view = move |next: String| view.set(next);
    let progress = Signal::derive(move || percent_of(done.get()));
    let tag_buttons = TAGS.into_iter().enumerate().map(move |(index, tag)| {
        let choose = move |_: ev::MouseEvent| put(tag);
        view! {
            <Button size=ButtonSize::Sm variant=ButtonVariant::Outline on_click=choose>
                {label_of(tag)}
                <Kbd>{index + 1}</Kbd>
            </Button>
        }
    });

    view! {
        <PanelCard
            class="max-w-2xl"
            title="Label the examples"
            hint="Fictional customer messages. Pick a row, then press 1, 2 or 3."
            action=move || {
                view! {
                    <Button variant=ButtonVariant::Ghost disabled=has_no_past on_click=undo>
                        <UndoIcon />
                        "Undo"
                    </Button>
                }
            }
        >
            <div class="flex flex-col gap-2">
                <span aria-live="polite" class="text-[13px] tabular-nums">
                    {move || format!("{} of {total} labelled", done.get())}
                </span>
                <Meter value=progress label="Labelled rows" />
            </div>
            <Segments
                value=view
                segments=segments()
                label="Rows shown"
                on_value_change=change_view
            />
            <div
                id=base.get_untracked()
                tabindex="0"
                role="group"
                aria-label="Examples"
                class=LIST
                on:keydown=press
            >
                <For each=move || rows.get() key=|index| *index let:index>
                    <ExampleRow index=index base=base tags=tags active=active />
                </For>
                <Show when=move || rows.with(Vec::is_empty)>
                    <p class="text-muted-foreground px-3 py-10 text-center text-[13px]">
                        {move || view.with(|name| empty_line_of(name))}
                    </p>
                </Show>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                {tag_buttons.collect_view()}
                <span class=HINT>"The next open row is picked for you."</span>
            </div>
        </PanelCard>
    }
}
