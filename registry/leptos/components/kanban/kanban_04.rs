use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::CalendarIcon;

use crate::components::kanban::parts::board::{KanbanBoard, KanbanZone, LANE, LANES};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in, sent_to, zone_holding};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle,
};
use crate::components::ui::textarea::Textarea;

const FRAME: &str = "bg-background hairline-ring ring-border flex w-full min-w-0 max-w-4xl flex-col gap-3 rounded-2xl p-3";

const STEP: &str = "hover:bg-foreground/[0.04] flex min-h-9 cursor-pointer items-center gap-2.5 rounded-md px-2 text-[13px] transition-colors duration-150";

const STEP_DONE: &str = "text-muted-foreground line-through";

#[derive(Clone, Debug, PartialEq)]
struct Step {
    text: &'static str,
    is_done: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Task {
    id: &'static str,
    title: &'static str,
    who: &'static str,
    due: &'static str,
    steps: Vec<Step>,
    note: String,
}

const STAGES: [(&str, &str, &str); 3] = [
    ("plan", "To plan", "var(--series-3)"),
    ("doing", "Under way", "var(--series-1)"),
    ("done", "Done", "var(--series-2)"),
];

fn task(
    id: &'static str,
    title: &'static str,
    who: &'static str,
    due: &'static str,
    done: &[&'static str],
    open: &[&'static str],
) -> Task {
    let done = done.iter().copied().map(|text| Step {
        text,
        is_done: true,
    });
    let open = open.iter().copied().map(|text| Step {
        text,
        is_done: false,
    });
    Task {
        id,
        title,
        who,
        due,
        steps: done.chain(open).collect(),
        note: String::new(),
    }
}

fn first_tasks() -> Vec<Task> {
    vec![
        task(
            "open-1",
            "Kiln demonstration",
            "Nora Beck",
            "12 May",
            &["Book the small kiln", "Ask Jon to help"],
            &["Glaze six test bowls"],
        ),
        task(
            "open-2",
            "Signs for the street",
            "Theo Marsh",
            "9 May",
            &["Measure the gate"],
            &["Draw the arrow sign", "Print two copies"],
        ),
        task(
            "open-3",
            "Clay table for children",
            "Lou Ferrand",
            "12 May",
            &[],
            &["Order 20 kg of clay", "Find low chairs", "Cover the floor"],
        ),
        task(
            "open-4",
            "Tea and cake",
            "Nora Beck",
            "11 May",
            &["Ask the bakery", "Count the cups"],
            &[],
        ),
    ]
}

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("plan", &["open-3"]),
        Zone::new("doing", &["open-1", "open-2"]),
        Zone::new("done", &["open-4"]),
    ]
}

fn title_of(tasks: &[Task], id: &str) -> String {
    let found = tasks.iter().find(|task| task.id == id);
    found.map(|task| task.title.to_string()).unwrap_or_default()
}

fn stage_label_of(id: &str) -> String {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1.to_string()).unwrap_or_default()
}

fn is_done_zone(zones: &[Zone], id: &str) -> bool {
    let index = zone_holding(zones, id);
    index.is_some_and(|index| zones[index].id == "done")
}

fn done_count_of(task: &Task) -> usize {
    task.steps.iter().filter(|step| step.is_done).count()
}

fn steps_text_of(task: &Task) -> String {
    let done = done_count_of(task);
    let whole = task.steps.len();
    format!("{done} of {whole} steps")
}

fn bar_style_of(task: &Task) -> String {
    let done = done_count_of(task) as f64;
    let whole = task.steps.len().max(1) as f64;
    let share = done / whole;
    format!("transform:scaleX({share})")
}

fn step_tone_of(is_done: bool) -> &'static str {
    if is_done {
        return STEP_DONE;
    }
    ""
}

fn toggled(tasks: &mut [Task], id: &str, index: usize) {
    let Some(task) = tasks.iter_mut().find(|task| task.id == id) else {
        return;
    };
    let step = &mut task.steps[index];
    step.is_done = !step.is_done;
}

fn noted(tasks: &mut [Task], id: &str, note: String) {
    let found = tasks.iter_mut().find(|task| task.id == id);
    if let Some(task) = found {
        task.note = note;
    }
}

fn task_face(task: Task) -> AnyView {
    view! {
        <p class="font-medium text-pretty">{task.title}</p>
        <p class="text-muted-foreground mt-1 flex items-center gap-1.5 text-xs">
            <Avatar seed=task.who class="size-5" />
            <span class="min-w-0 truncate">{task.who}</span>
            <CalendarIcon class="ms-auto size-3 shrink-0" />
            <span class="shrink-0 tabular-nums">{task.due}</span>
        </p>
    }
    .into_any()
}

#[component]
fn TaskSheet(
    id: String,
    tasks: RwSignal<Vec<Task>>,
    #[prop(into)] is_finished: Signal<bool>,
    #[prop(into)] on_finish: Callback<()>,
) -> impl IntoView {
    let own_id = StoredValue::new(id);
    let task = Memo::new(move |_| {
        own_id.with_value(|id| {
            tasks.with(|tasks| tasks.iter().find(|task| task.id == id.as_str()).cloned())
        })
    });
    let first = task.get_untracked();
    let title = first.as_ref().map(|task| task.title);
    let steps = first.map(|task| task.steps).unwrap_or_default();
    let about = move || {
        let task = task.get()?;
        let steps = steps_text_of(&task);
        Some(format!("{}, due {}. {steps}.", task.who, task.due))
    };
    let note = Signal::derive(move || task.get().map(|task| task.note).unwrap_or_default());
    let is_early = Signal::derive(move || {
        let task = task.get();
        task.is_none_or(|task| done_count_of(&task) < task.steps.len())
    });
    let rows = steps.into_iter().enumerate().map(move |(index, step)| {
        let is_done = Memo::new(move |_| {
            let task = task.get();
            task.is_some_and(|task| task.steps[index].is_done)
        });
        let toggle = move |_: bool| {
            own_id.with_value(|id| tasks.update(|tasks| toggled(tasks, id, index)));
        };
        view! {
            <li>
                <label class=STEP>
                    <Checkbox checked=is_done on_checked_change=toggle />
                    <span class=move || step_tone_of(is_done.get())>{step.text}</span>
                </label>
            </li>
        }
    });
    let write_note = move |next: String| {
        own_id.with_value(|id| tasks.update(|tasks| noted(tasks, id, next)));
    };
    let finish = move || {
        view! {
            <Button disabled=is_early on_click=move |_: ev::MouseEvent| on_finish.run(())>
                "Move to Done"
            </Button>
        }
    };
    view! {
        <SheetHeader>
            <SheetTitle>{title}</SheetTitle>
            <SheetDescription>{about}</SheetDescription>
        </SheetHeader>
        <div class="flex flex-col gap-5">
            <ul aria-label="Steps" class="-mx-2 flex flex-col">
                {rows.collect_view()}
            </ul>
            <label class="flex flex-col gap-1.5 text-[13px] font-medium">
                "Note"
                <Textarea
                    value=note
                    attr:placeholder="What the next person should know"
                    on_value_change=write_note
                />
            </label>
        </div>
        <SheetFooter>
            <Show when=move || is_finished.get() fallback=finish>
                <p class="text-success-foreground text-[13px]">"This task is in Done."</p>
            </Show>
        </SheetFooter>
    }
}

#[component]
pub fn Kanban04() -> impl IntoView {
    let zones = RwSignal::new(first_zones());
    let tasks = RwSignal::new(first_tasks());
    let opened = RwSignal::new(String::new());
    let is_open = RwSignal::new(false);
    let found = move |id: &str| {
        tasks.with_untracked(|tasks| tasks.iter().find(|task| task.id == id).cloned())
    };
    let face = move |id: String| found(&id).map(task_face).into_any();
    let tools = move |id: String| {
        let Some(first) = found(&id) else {
            return ().into_any();
        };
        let title = first.title;
        let task = Memo::new(move |_| {
            let task = tasks.with(|tasks| tasks.iter().find(|task| task.id == first.id).cloned());
            task.unwrap_or_else(|| first.clone())
        });
        let open = move |_: ev::MouseEvent| {
            opened.set(id.clone());
            is_open.set(true);
        };
        view! {
            <div class="flex items-center gap-2 ps-2.5 pe-1 pb-1">
                <span
                    aria-hidden="true"
                    class="bg-foreground/10 h-1 w-10 overflow-hidden rounded-full"
                >
                    <span
                        style=move || task.with(bar_style_of)
                        class="bg-primary block h-full origin-left transition-transform duration-200 motion-reduce:transition-none"
                    ></span>
                </span>
                <span class="text-muted-foreground text-xs tabular-nums">
                    {move || task.with(steps_text_of)}
                </span>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Sm
                    class="ms-auto"
                    attr:aria-label=format!("Open {title}")
                    on_click=open
                >
                    "Open"
                </Button>
            </div>
        }
        .into_any()
    };
    let is_finished = Signal::derive(move || {
        let id = opened.get();
        zones.with(|zones| is_done_zone(zones, &id))
    });
    let finish = move |_: ()| {
        let id = opened.get_untracked();
        zones.update(|zones| *zones = sent_to(zones, &id, "done"));
        is_open.set(false);
    };
    let lanes = move || {
        let lanes = STAGES.into_iter().map(move |(id, title, color)| {
            let count = Signal::derive(move || zones.with(|zones| cards_in(zones, id).len()));
            view! {
                <KanbanZone
                    id=id
                    empty="Drop a task here"
                    class=LANE
                    header=move || view! { <LaneHead title=title color=color count=count /> }
                />
            }
        });
        lanes.collect_view()
    };
    view! {
        <section aria-label="Open day board" class=FRAME>
            <h3 class="px-1 text-sm font-medium">"Pottery open day"</h3>
            <KanbanBoard
                zones=zones
                label_of=move |id: String| tasks.with(|tasks| title_of(tasks, &id))
                zone_label_of=|id: String| stage_label_of(&id)
                face=face
                tools=tools
            >
                <div class=LANES>{lanes()}</div>
            </KanbanBoard>
            <Sheet open=is_open on_open_change=move |next: bool| is_open.set(next)>
                <SheetContent>
                    {move || {
                        view! {
                            <TaskSheet
                                id=opened.get()
                                tasks=tasks
                                is_finished=is_finished
                                on_finish=finish
                            />
                        }
                    }}
                </SheetContent>
            </Sheet>
        </section>
    }
}
