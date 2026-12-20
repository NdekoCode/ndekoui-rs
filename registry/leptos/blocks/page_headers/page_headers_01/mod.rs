pub mod condensed_bar;
pub mod data;
pub mod header_actions;
pub mod panels;
pub mod session;
pub mod title_editor;

use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::js_sys::Array;
use leptos::web_sys::{
    Element, HtmlElement, IntersectionObserver, IntersectionObserverEntry,
    IntersectionObserverInit, ScrollBehavior, ScrollToOptions,
};
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::icons::{CalendarIcon, ListChecksIcon};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::word_roll::WordRoll;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::breadcrumb::{
    Breadcrumb, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, BreadcrumbSeparator,
};
use crate::components::ui::chip::Chip;
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsPanel, TabsTab};

use self::condensed_bar::CondensedBar;
use self::data::{MEMBERS, PROJECT, TABS, Tab, WORKSPACE};
use self::header_actions::HeaderActions;
use self::panels::{ActivityPanel, FilesPanel, OverviewPanel, TasksPanel};
use self::session::{HeaderAction, LOOP_AFTER_MS, initial, reducer, resting, script};
use self::title_editor::TitleEditor;

/// The bar is 48px high: the title counts as gone once it has passed under it.
const UNDER_THE_BAR: &str = "-48px 0px 0px 0px";

const COPIED_FOR_MS: u64 = 1600;

const PROJECT_LINK: &str = "https://morrow.example/projects/harbour-street";

const SHOWN_MEMBERS: usize = 4;

const ARCHIVED: &str = "Archived";

/// Where the focus goes back once the title editor closes.
const EDIT_OR_MORE: &str = "[data-action=\"edit\"], [data-action=\"more\"]";

/// What the observer calls with the entries it reports.
type EntriesCallback = Closure<dyn FnMut(Array, IntersectionObserver)>;

fn tab_of(value: &str) -> Option<&'static str> {
    let tab = TABS.iter().find(|candidate| candidate.id == value)?;
    Some(tab.id)
}

fn status_label_of(is_archived: bool) -> &'static str {
    if is_archived {
        return ARCHIVED;
    }
    PROJECT.status
}

fn status_color_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "var(--muted-foreground)";
    }
    "var(--success)"
}

fn watch_line_of(is_watching: bool) -> &'static str {
    if is_watching {
        return "You are watching this project";
    }
    "You stopped watching this project"
}

fn scroll_behavior_of(should_reduce_motion: bool) -> ScrollBehavior {
    if should_reduce_motion {
        return ScrollBehavior::Auto;
    }
    ScrollBehavior::Smooth
}

fn archive_line_of(is_archived: bool) -> &'static str {
    if is_archived {
        return "Project archived";
    }
    "Project restored"
}

fn status_labels() -> Vec<String> {
    let current = PROJECT.status.to_string();
    let archived = ARCHIVED.to_string();
    vec![current, archived]
}

fn scroll_frame(frame: &Element, top: f64, behavior: ScrollBehavior) {
    let options = ScrollToOptions::new();
    options.set_top(top);
    options.set_behavior(behavior);
    frame.scroll_to_with_scroll_to_options(&options);
}

fn focus_in(root: NodeRef<Div>, selector: &str) {
    let Some(root) = root.get_untracked() else {
        return;
    };
    let Ok(Some(target)) = root.query_selector(selector) else {
        return;
    };
    let Ok(target) = target.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = target.focus();
}

/// Focuses the element `selector` finds in the block, once the page has drawn the change.
fn focus_later(root: NodeRef<Div>, selector: &'static str) {
    request_animation_frame(move || focus_in(root, selector));
}

/// Whether the last entry says the title row has passed above the bar, none without an entry.
fn is_condensed_of(entries: &Array) -> Option<bool> {
    let last = entries.at(-1);
    let entry = last.dyn_into::<IntersectionObserverEntry>().ok()?;
    let root_bounds = entry.root_bounds();
    let root_top = root_bounds.map_or(0.0, |bounds| bounds.top());
    let row_top = entry.bounding_client_rect().top();
    let is_above = row_top < root_top;
    let is_gone = !entry.is_intersecting();
    Some(is_gone && is_above)
}

/// Follows the title row through the frame. Dropping it stops watching.
struct CondenseWatch {
    observer: IntersectionObserver,
    _on_entries: EntriesCallback,
}

impl CondenseWatch {
    fn start(frame: &Element, row: &Element, is_condensed: RwSignal<bool>) -> Option<Self> {
        let on_entries =
            EntriesCallback::new(move |entries: Array, _observer: IntersectionObserver| {
                let Some(next) = is_condensed_of(&entries) else {
                    return;
                };
                is_condensed.try_set(next);
            });
        let options = IntersectionObserverInit::new();
        options.set_root(Some(frame));
        options.set_root_margin(UNDER_THE_BAR);
        options.set_threshold(&JsValue::from_f64(0.0));
        let callback = on_entries.as_ref().unchecked_ref();
        let observer = IntersectionObserver::new_with_options(callback, &options).ok()?;
        observer.observe(row);
        let watch = Self {
            observer,
            _on_entries: on_entries,
        };
        Some(watch)
    }
}

impl Drop for CondenseWatch {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn tab_button_of(
    tab: &'static Tab,
    pressed: Signal<Option<&'static str>>,
) -> impl IntoView + use<> {
    let control = format!("tab-{}", tab.id);
    let class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some(control.as_str());
        pressed_quiet_of(is_pressed).to_string()
    });
    let count = tab.count.map(|count| {
        view! { <span class="text-muted-foreground text-xs tabular-nums">{count}</span> }
    });
    view! {
        <TabsTab value=tab.id class=class>
            {tab.label}
            {count}
        </TabsTab>
    }
}

fn member_avatar_of(name: &'static &'static str) -> impl IntoView + use<> {
    let seed = *name;
    view! { <Avatar seed=seed class="ring-background size-5 ring-2" /> }
}

/// A project page header that folds into a bar as the page scrolls: a breadcrumb, a title to
/// rename in place, the status, the people and the progress, actions that fold into More when the
/// row runs out of room, and tabs over the project's overview, tasks, files and activity.
#[component]
pub fn PageHeaders01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<Div, _, _>(config);
    let node_ref = session.node_ref;
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let restart = session.restart;
    let take_over = session.take_over;
    let copy_timer = use_timeouts();
    let should_reduce_motion = use_prefers_reduced_motion();
    let frame_ref = NodeRef::<Div>::new();
    let row_ref = NodeRef::<Div>::new();
    let watch = StoredValue::new_local(None::<CondenseWatch>);
    let is_condensed = RwSignal::new(false);
    let title = RwSignal::new(PROJECT.title.to_string());
    let is_editing = RwSignal::new(false);
    let is_watching = RwSignal::new(false);
    let is_link_copied = RwSignal::new(false);
    let is_archived = RwSignal::new(false);
    let spoken = RwSignal::new(String::new());
    let done = f64::from(PROJECT.tasks_done);
    let total = f64::from(PROJECT.tasks_total);
    let progress = done / total;
    let share_done = progress * 100.0;
    let percent = share_done.round();
    let progress_style = format!("transform:scaleX({progress})");
    let status_label = Signal::derive(move || status_label_of(is_archived.get()).to_string());
    let status_color = Signal::derive(move || status_color_of(is_archived.get()).to_string());
    let other_members = MEMBERS.len() - SHOWN_MEMBERS;
    let shown_members = &MEMBERS[..SHOWN_MEMBERS];
    let message = Signal::derive(move || {
        let text = spoken.get();
        spoken_unless(is_autoplaying.get(), &text).to_string()
    });
    let can_replay = Signal::derive(move || is_finished.get() && !is_autoplaying.get());
    let scroll_request = Memo::new(move |_| state.with(|state| state.scroll_request));
    let scroll_top = Memo::new(move |_| state.with(|state| state.scroll_top));
    let tab_value = Signal::derive(move || state.with(|state| state.tab.to_string()));
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let request = scroll_request.get();
        let top = scroll_top.get();
        if request == 0 {
            return;
        }
        let Some(frame) = frame_ref.get_untracked() else {
            return;
        };
        scroll_frame(&frame, top, ScrollBehavior::Smooth);
    });
    Effect::new(move |_| {
        let Some(frame) = frame_ref.get() else {
            return;
        };
        let Some(row) = row_ref.get() else {
            return;
        };
        let started = CondenseWatch::start(&frame, &row, is_condensed);
        // Setting the new watch drops the last one, which stops it.
        watch.set_value(started);
    });
    on_cleanup(move || {
        let stopped = watch.try_update_value(Option::take);
        drop(stopped);
    });
    // A wheel or a trackpad scrolling the frame is a person reading: the demonstration stops for
    // good.
    let yield_to_wheel = move |_: ev::WheelEvent| {
        if is_autoplaying.get_untracked() {
            take_over.run(());
        }
    };
    let pick_tab = move |value: String| {
        let Some(tab) = tab_of(&value) else {
            return;
        };
        act.run(HeaderAction::TabPicked { tab });
    };
    let start_editing = Callback::new(move |()| {
        let behavior = scroll_behavior_of(should_reduce_motion.get_untracked());
        if let Some(frame) = frame_ref.get_untracked() {
            scroll_frame(&frame, 0.0, behavior);
        }
        is_editing.set(true);
    });
    let leave_editing = Callback::new(move |()| {
        is_editing.set(false);
        focus_later(node_ref, EDIT_OR_MORE);
    });
    let save_title = Callback::new(move |next: String| {
        let line = format!("Project renamed to {next}");
        title.set(next);
        spoken.set(line);
        leave_editing.run(());
    });
    let share = Callback::new(move |()| {
        spawn_local(async move {
            let is_copied = write_text(PROJECT_LINK).await;
            if !is_copied {
                spoken.try_set("The link could not be copied".to_string());
                return;
            }
            is_link_copied.try_set(true);
            spoken.try_set("Link to the project copied".to_string());
            copy_timer.schedule(
                move || {
                    is_link_copied.try_set(false);
                },
                COPIED_FOR_MS,
            );
        });
    });
    let toggle_watching = Callback::new(move |()| {
        let next = !is_watching.get_untracked();
        is_watching.set(next);
        let line = watch_line_of(next);
        spoken.set(line.to_string());
    });
    let toggle_archived = Callback::new(move |()| {
        let next = !is_archived.get_untracked();
        is_archived.set(next);
        let line = archive_line_of(next);
        spoken.set(line.to_string());
    });
    let replay = Callback::new(move |()| {
        if let Some(frame) = frame_ref.get_untracked() {
            frame.set_scroll_top(0);
        }
        restart.run(());
    });
    let title_row = move || {
        if is_editing.get() {
            let current = title.get_untracked();
            return view! {
                <TitleEditor title=current on_save=save_title on_cancel=leave_editing />
            }
            .into_any();
        }
        view! {
            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-2">
                <h1 class="text-2xl font-semibold text-balance @sm:text-3xl">
                    {move || title.get()}
                </h1>
                <Chip color=status_color>
                    <WordRoll text=status_label labels=status_labels() />
                </Chip>
            </div>
            <HeaderActions
                row_ref=row_ref
                is_watching=is_watching
                is_link_copied=is_link_copied
                is_archived=is_archived
                on_edit=start_editing
                on_share=share
                on_watch=toggle_watching
                on_archive=toggle_archived
            />
        }
        .into_any()
    };
    let member_avatars = shown_members.iter().map(member_avatar_of);
    let member_avatars = member_avatars.collect_view();
    let lead_line = view! {
        <li class="flex items-center gap-2">
            <Avatar seed=PROJECT.lead class="size-5" />
            <span>
                <span class="text-foreground">{PROJECT.lead}</span>
                " leads"
            </span>
        </li>
    };
    let tasks_line = format!(
        "{} of {} tasks done",
        PROJECT.tasks_done, PROJECT.tasks_total
    );
    let members_line = format!("{} members", MEMBERS.len());
    let not_shown_line = format!(", {other_members} not shown");
    let percent_line = format!("{percent}%");
    // Parts as `AnyView`, so the page's view type stays shallow enough to compile.
    let top_bar = view! {
        <div class="flex min-h-7 items-center gap-3">
            <Breadcrumb attr:class="min-w-0 flex-1">
                <BreadcrumbList>
                    <BreadcrumbItem>
                        <BreadcrumbLink href=WORKSPACE.href class="flex items-center gap-1.5">
                            <CompanyMark
                                seed=WORKSPACE.name.to_string()
                                size=CompanyMarkSize::Sm
                            />
                            {WORKSPACE.name}
                        </BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem>
                        <BreadcrumbLink href=WORKSPACE.projects_href>"Projects"</BreadcrumbLink>
                    </BreadcrumbItem>
                    <BreadcrumbSeparator />
                    <BreadcrumbItem class="min-w-0">
                        <BreadcrumbPage class="truncate">{move || title.get()}</BreadcrumbPage>
                    </BreadcrumbItem>
                </BreadcrumbList>
            </Breadcrumb>
            <ReplayButton is_shown=can_replay on_replay=replay label="Replay" />
        </div>
    }
    .into_any();
    let facts = view! {
        <ul class="text-muted-foreground flex flex-wrap items-center gap-x-5 gap-y-2 text-[13px]">
            {lead_line}
            <li class="flex items-center gap-1.5">
                <CalendarIcon class="size-4" />
                {PROJECT.due}
            </li>
            <li class="flex items-center gap-1.5 tabular-nums">
                <ListChecksIcon class="size-4" />
                {tasks_line}
            </li>
            <li class="flex items-center gap-2">
                <span class="flex -space-x-1.5" aria-hidden="true">
                    {member_avatars}
                </span>
                <span class="tabular-nums">
                    {members_line}
                    <span class="sr-only">{not_shown_line}</span>
                </span>
            </li>
        </ul>
    }
    .into_any();
    let progress_row = view! {
        <div class="flex items-center gap-3">
            <div
                role="progressbar"
                aria-label="Tasks done"
                aria-valuemin="0"
                aria-valuemax=PROJECT.tasks_total
                aria-valuenow=PROJECT.tasks_done
                class="bg-foreground/10 h-1.5 flex-1 overflow-hidden rounded-full"
            >
                <div
                    style=progress_style
                    class="bg-primary h-full w-full origin-left rounded-full"
                ></div>
            </div>
            <span class="text-muted-foreground w-9 text-end text-xs tabular-nums">
                {percent_line}
            </span>
        </div>
    }
    .into_any();
    let header = view! {
        <header class="flex flex-col gap-4">
            {top_bar}
            <div node_ref=row_ref class="relative flex items-start gap-3">
                {title_row}
            </div>
            {facts}
            {progress_row}
        </header>
    }
    .into_any();
    let tab_buttons = move || {
        let buttons = TABS.iter().map(move |tab| tab_button_of(tab, pressed));
        buttons.collect_view()
    };
    let tabs = view! {
        <Tabs value=tab_value on_value_change=pick_tab class="gap-6">
            <div class="relative -mx-4 overflow-x-auto px-4 @2xl:mx-0 @2xl:px-0">
                <TabsList>{tab_buttons}</TabsList>
            </div>
            <TabsPanel value="overview">
                <OverviewPanel />
            </TabsPanel>
            <TabsPanel value="tasks">
                <TasksPanel />
            </TabsPanel>
            <TabsPanel value="files">
                <FilesPanel />
            </TabsPanel>
            <TabsPanel value="activity">
                <ActivityPanel />
            </TabsPanel>
        </Tabs>
    }
    .into_any();
    view! {
        <div
            node_ref=node_ref
            class="bg-background text-foreground @container relative flex h-dvh min-h-[36rem] w-full flex-col overflow-hidden"
        >
            <div
                node_ref=frame_ref
                on:wheel=yield_to_wheel
                class="relative min-h-0 flex-1 overflow-y-auto overscroll-contain"
            >
                <div class="sticky top-0 z-20 h-0">
                    <CondensedBar
                        is_shown=is_condensed
                        title=title
                        status_label=status_label
                        status_color=status_color
                        progress=progress
                        on_edit=start_editing
                    />
                </div>
                <div class="mx-auto flex max-w-5xl flex-col gap-6 px-4 pt-5 pb-16 @2xl:px-8 @2xl:pt-8">
                    {header}
                    {tabs}
                </div>
            </div>
            <LiveRegion message=message />
        </div>
    }
}
