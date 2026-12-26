use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::{PlusIcon, XIcon};

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, LANE, LANES, Landing};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in, sent_to, without_card};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const ADD_ROW: &str = "text-muted-foreground hover:bg-foreground/5 hover:text-foreground focus-visible:ring-ring/25 flex h-8 w-full cursor-pointer items-center gap-2 rounded-md px-2 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const LONGEST: usize = 80;

const STAGES: [(&str, &str, &str); 3] = [
    ("idea", "Ideas", "var(--series-3)"),
    ("writing", "Writing", "var(--series-1)"),
    ("issue", "In the May issue", "var(--series-2)"),
];

const FIRST_STORIES: [(&str, &str); 5] = [
    ("story-1", "Who repaints the lighthouse each spring"),
    ("story-2", "A day with the ferry captain"),
    ("story-3", "Recipe: nettle soup"),
    ("story-4", "The harbour in 1954, in letters"),
    ("story-5", "Readers' photos of the storm"),
];

#[derive(Clone, Debug, PartialEq)]
struct Story {
    id: String,
    title: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Removal {
    title: String,
    before: Vec<Zone>,
}

fn first_stories() -> Vec<Story> {
    let stories = FIRST_STORIES.map(|(id, title)| Story {
        id: id.to_string(),
        title: title.to_string(),
    });
    stories.to_vec()
}

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("idea", &["story-1", "story-5"]),
        Zone::new("writing", &["story-2"]),
        Zone::new("issue", &["story-3", "story-4"]),
    ]
}

fn title_of(stories: &[Story], id: &str) -> String {
    let found = stories.iter().find(|story| story.id == id);
    found.map(|story| story.title.clone()).unwrap_or_default()
}

fn stage_label_of(id: &str) -> String {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1.to_string()).unwrap_or_default()
}

fn story_of(count: usize, text: &str) -> Option<Story> {
    let title = text.trim();
    if title.is_empty() {
        return None;
    }
    let number = count + 1;
    let title: String = title.chars().take(LONGEST).collect();
    Some(Story {
        id: format!("story-{number}"),
        title,
    })
}

#[component]
fn StoryForm(
    stage: &'static str,
    #[prop(into)] on_add: Callback<String>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let field = NodeRef::<html::Input>::new();
    Effect::new(move |_| {
        if let Some(input) = field.get() {
            let _ = input.focus();
        }
    });
    let is_blank = Signal::derive(move || text.with(|text| text.trim().is_empty()));
    let send = move |event: ev::SubmitEvent| {
        event.prevent_default();
        on_add.run(text.get_untracked());
        text.set(String::new());
    };
    let press_key = move |event: ev::KeyboardEvent| {
        if event.key() == "Escape" {
            event.prevent_default();
            on_close.run(());
        }
    };
    view! {
        <form
            on:submit=send
            class="flex flex-col gap-2 transition-[opacity,translate] duration-150 starting:-translate-y-1 starting:opacity-0 motion-reduce:transition-none"
        >
            <Input
                node_ref=field
                value=text
                on_value_change=move |next: String| text.set(next)
                attr:placeholder="Title of the story"
                attr:aria-label=format!("New story in {stage}")
                on:keydown=press_key
            />
            <div class="flex justify-end gap-1">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| on_close.run(())
                >
                    "Close"
                </Button>
                <Button r#type="submit" size=ButtonSize::Sm disabled=is_blank>
                    "Add story"
                </Button>
            </div>
        </form>
    }
}

#[component]
pub fn Kanban06() -> impl IntoView {
    let zones = RwSignal::new(first_zones());
    let stories = RwSignal::new(first_stories());
    let writing_in = RwSignal::new(None::<&'static str>);
    let removal = RwSignal::new(None::<Removal>);
    let face = move |id: String| {
        let title = stories.with_untracked(|stories| title_of(stories, &id));
        view! {
            <p class="pe-6 font-medium text-pretty break-words transition-opacity duration-200 starting:opacity-0">
                {title}
            </p>
        }
        .into_any()
    };
    let tools = move |id: String| {
        let title = stories.with_untracked(|stories| title_of(stories, &id));
        let label = format!("Remove {title}");
        let remove = move |_: ev::MouseEvent| {
            let before = zones.get_untracked();
            zones.set(without_card(&before, &id));
            let title = title.clone();
            removal.set(Some(Removal { title, before }));
        };
        view! {
            <Button
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                class="text-muted-foreground absolute end-1 top-1"
                attr:aria-label=label
                on_click=remove
            >
                <XIcon />
            </Button>
        }
        .into_any()
    };
    let add = move |stage: &'static str, text: String| {
        let story = story_of(stories.with_untracked(Vec::len), &text);
        let Some(story) = story else {
            return;
        };
        let next = zones.with_untracked(|zones| sent_to(zones, &story.id, stage));
        stories.update(|stories| stories.push(story));
        zones.set(next);
        removal.set(None);
    };
    let undo = move |_: ev::MouseEvent| {
        if let Some(removal) = removal.get_untracked() {
            zones.set(removal.before);
        }
        removal.set(None);
    };
    let removed_line = move || {
        let removal = removal.get()?;
        Some(view! {
            <p class="text-muted-foreground min-w-0 truncate text-xs">
                {format!("Removed: {}", removal.title)}
            </p>
            <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=undo>
                "Put it back"
            </Button>
        })
    };
    let lanes = move || {
        let lanes = STAGES.into_iter().map(move |(id, title, color)| {
            let count = Signal::derive(move || zones.with(|zones| cards_in(zones, id).len()));
            let is_writing = move || writing_in.get() == Some(id);
            let add_row = move || {
                view! {
                    <button
                        type="button"
                        aria-label=format!("Add a story to {title}")
                        class=ADD_ROW
                        on:click=move |_| writing_in.set(Some(id))
                    >
                        <PlusIcon class="size-4" />
                        "Add a story"
                    </button>
                }
            };
            view! {
                <KanbanZone
                    id=id
                    empty="No story yet"
                    class=LANE
                    header=move || view! { <LaneHead title=title color=color count=count /> }
                >
                    <Show when=is_writing fallback=add_row>
                        <StoryForm
                            stage=title
                            on_add=move |text: String| add(id, text)
                            on_close=move |_: ()| writing_in.set(None)
                        />
                    </Show>
                </KanbanZone>
            }
        });
        lanes.collect_view()
    };
    view! {
        <section aria-label="Newsletter board" class=FRAME>
            <h3 class="px-1 text-sm font-medium">"Harbour newsletter"</h3>
            <KanbanBoard
                zones=zones
                label_of=move |id: String| stories.with(|stories| title_of(stories, &id))
                zone_label_of=|id: String| stage_label_of(&id)
                face=face
                tools=tools
                on_drop=move |_: Landing| removal.set(None)
            >
                <div class=LANES>{lanes()}</div>
            </KanbanBoard>
            <div aria-live="polite" class="flex h-8 items-center justify-between gap-3 px-1">
                {removed_line}
            </div>
        </section>
    }
}
