pub mod data;
pub mod inbox_glyphs;
pub mod inbox_row;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{BellIcon, CheckIcon, ChevronRightIcon, InboxIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use self::data::{ASSIGNED_TASKS, AssignedTask, INBOX, InboxItem, TEAM_KEY, WORKSPACE_NAME};
use self::inbox_glyphs::IssueTypeGem;
use self::inbox_row::InboxRow;

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const DOT_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const FADE_TRANSITION: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const FADE_MOTION: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: FADE_TRANSITION,
    delay: 0.0,
    exit_transition: FADE_TRANSITION,
    exit_delay: 0.0,
};

fn dot_scale_of(should_reduce_motion: bool) -> f64 {
    if should_reduce_motion {
        return 1.0;
    }
    0.4
}

fn dot_motion_of(should_reduce_motion: bool) -> PresenceMotion {
    let scale = dot_scale_of(should_reduce_motion);
    let hidden = Target {
        opacity: Some(0.0),
        scale: Some(scale),
        ..Target::NONE
    };
    let shown = Target {
        opacity: Some(1.0),
        scale: Some(1.0),
        ..Target::NONE
    };
    PresenceMotion {
        initial: hidden,
        animate: shown,
        exit: hidden,
        transition: DOT_TRANSITION,
        delay: 0.0,
        exit_transition: DOT_TRANSITION,
        exit_delay: 0.0,
    }
}

fn bell_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "Inbox, nothing unread".to_string();
    }
    if unread_count == 1 {
        return "Inbox, 1 unread".to_string();
    }
    format!("Inbox, {unread_count} unread")
}

fn unread_label_of(unread_count: usize) -> String {
    if unread_count == 0 {
        return "All read".to_string();
    }
    format!("{unread_count} unread")
}

fn unread_count_of(items: &[InboxItem]) -> usize {
    let unread = items.iter().filter(|item| item.is_unread);
    unread.count()
}

fn mark_read(items: &mut [InboxItem], item_id: &str) {
    for item in items.iter_mut() {
        if item.id == item_id {
            item.is_unread = false;
        }
    }
}

fn toggle_read(items: &mut [InboxItem], item_id: &str) {
    let found = items.iter_mut().find(|item| item.id == item_id);
    let Some(item) = found else {
        return;
    };
    item.is_unread = !item.is_unread;
}

fn mark_all_read(items: &mut [InboxItem]) {
    for item in items.iter_mut() {
        item.is_unread = false;
    }
}

/// The items the list draws: the current ones, or the last ones once the
/// list leaves empty, as React keeps a leaving child's last render.
fn kept_items_of(current: Vec<InboxItem>, previous: Option<&Vec<InboxItem>>) -> Vec<InboxItem> {
    if !current.is_empty() {
        return current;
    }
    let Some(previous) = previous else {
        return current;
    };
    previous.clone()
}

fn inbox_empty() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center px-6 py-10 text-center">
            <span class="keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg">
                <InboxIcon />
            </span>
            <p class="mt-3 text-sm font-medium">"No notifications"</p>
            <p class="text-muted-foreground mt-1 max-w-64 text-[13px] text-balance">
                "Mentions, assignments and comments on your tasks arrive here"
            </p>
        </div>
    }
}

/// The notifications, each row folding open or closed as it arrives or
/// is archived; or, once none is left, the empty state. The two fade into
/// each other in place.
#[component]
fn InboxPane(
    has_items: bool,
    presence: PresenceRow,
    items: RwSignal<Vec<InboxItem>>,
    on_open: Callback<&'static str>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let presence = use_row_presence(presence, FADE_MOTION);
    if !has_items {
        return view! {
            <div style=move || presence.style() node_ref=presence.node()>
                {inbox_empty()}
            </div>
        }
        .into_any();
    }
    let shown_items = Memo::new(move |previous: Option<&Vec<InboxItem>>| {
        let current = items.get();
        kept_items_of(current, previous)
    });
    let list = use_presence_list(shown_items, |item: &InboxItem| item.id, PresenceMode::Sync);
    view! {
        <ul
            aria-label="Notifications"
            class="max-h-[24rem] overflow-y-auto px-1.5 pb-1.5"
            style=move || presence.style()
            node_ref=presence.node()
        >
            <For each=move || list.rows() key=|row| row.key let:row>
                <InboxRow
                    item=row.item
                    presence=row.presence
                    items=shown_items
                    on_open=on_open
                    on_toggle_read=on_toggle_read
                    on_archive=on_archive
                />
            </For>
        </ul>
    }
    .into_any()
}

/// The body of the inbox, easing to the height of the list or of the empty
/// state.
#[component]
fn InboxBody(
    items: RwSignal<Vec<InboxItem>>,
    on_open: Callback<&'static str>,
    on_toggle_read: Callback<&'static str>,
    on_archive: Callback<&'static str>,
) -> impl IntoView {
    let has_items = Signal::derive(move || items.with(|all| !all.is_empty()));
    let swap = use_swap(has_items, |has_items: &bool| *has_items);
    view! {
        <AnimatedSize>
            <div class="relative">
                <For each=move || swap.rows() key=|row| row.key let:row>
                    <InboxPane
                        has_items=row.item
                        presence=row.presence
                        items=items
                        on_open=on_open
                        on_toggle_read=on_toggle_read
                        on_archive=on_archive
                    />
                </For>
            </div>
        </AnimatedSize>
    }
}

fn task_row_of(task: &'static AssignedTask) -> impl IntoView + use<> {
    let key = format!("{TEAM_KEY}-{}", task.number);
    view! {
        <li class="flex h-11 items-center gap-3 px-3 text-[13px]">
            <IssueTypeGem issue_type=task.issue_type />
            <span class="text-muted-foreground w-14 shrink-0 text-xs tabular-nums">{key}</span>
            <span class="min-w-0 flex-1 truncate">{task.title}</span>
            <span class="text-muted-foreground hidden text-xs sm:inline">{task.status}</span>
        </li>
    }
}

/// An issue tracker page whose bell opens the inbox: each notification
/// opens, toggles its read state or is archived, the bell's dot leaves once
/// all is read, and the list gives way to an empty state once all is
/// archived.
#[component]
pub fn Notifications01() -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let items = RwSignal::new(INBOX.to_vec());
    let unread_count = Signal::derive(move || items.with(|all| unread_count_of(all)));
    let has_unread = Signal::derive(move || unread_count.get() > 0);
    let has_none_unread = Signal::derive(move || !has_unread.get());
    let dot_motion = Signal::derive(move || dot_motion_of(should_reduce_motion.get()));
    let dot = use_presence(has_unread, dot_motion);
    let bell_label = move || bell_label_of(unread_count.get());
    let unread_label = move || unread_label_of(unread_count.get());
    let open = Callback::new(move |item_id: &'static str| {
        items.update(|current| mark_read(current, item_id));
    });
    let toggle = Callback::new(move |item_id: &'static str| {
        items.update(|current| toggle_read(current, item_id));
    });
    let archive = Callback::new(move |item_id: &'static str| {
        items.update(|current| current.retain(|item| item.id != item_id));
    });
    let read_all = move |_: leptos::ev::MouseEvent| items.update(|current| mark_all_read(current));
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    // The merge drops the size's corner for the variant's, as the React render does.
    let trigger_class = cn(&[&trigger_variants]);
    let tasks = move || {
        let rows = ASSIGNED_TASKS.iter().map(task_row_of);
        rows.collect_view()
    };
    view! {
        <div class="bg-background text-foreground flex min-h-svh flex-col">
            <header class="hairline-b border-border flex h-11 shrink-0 items-center justify-between gap-3 px-3 sm:px-5">
                <nav aria-label="Breadcrumb" class="flex min-w-0 items-center gap-1.5 text-[13px]">
                    <span class="text-muted-foreground">{WORKSPACE_NAME}</span>
                    <ChevronRightIcon class="text-muted-foreground size-3.5" />
                    <span class="truncate font-medium">"My issues"</span>
                </nav>
                <Popover>
                    <PopoverTrigger class=trigger_class attr:aria-label=bell_label>
                        <BellIcon />
                        <Show when=move || dot.is_mounted()>
                            <span
                                aria-hidden="true"
                                class="bg-primary ring-background absolute top-1 right-1 size-2 rounded-full ring-2"
                                style=move || dot.style()
                                node_ref=dot.node()
                            ></span>
                        </Show>
                    </PopoverTrigger>
                    <PopoverContent align=Align::End class="w-[26rem] max-w-[calc(100vw-1rem)] p-0">
                        <div class="flex h-11 items-center justify-between gap-2 ps-4 pe-2">
                            <div class="flex items-baseline gap-2">
                                <PopoverTitle class="text-[13px] leading-none font-semibold">
                                    "Inbox"
                                </PopoverTitle>
                                <span class="text-muted-foreground text-xs tabular-nums">
                                    {unread_label}
                                </span>
                            </div>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::Sm
                                disabled=has_none_unread
                                on_click=read_all
                                class="text-muted-foreground"
                            >
                                <CheckIcon />
                                "Mark all as read"
                            </Button>
                        </div>
                        <InboxBody
                            items=items
                            on_open=open
                            on_toggle_read=toggle
                            on_archive=archive
                        />
                    </PopoverContent>
                </Popover>
            </header>
            <main class="mx-auto w-full max-w-2xl px-4 py-8 sm:px-6">
                <h1 class="text-sm font-semibold">"My issues"</h1>
                <p class="text-muted-foreground text-xs">
                    "Assigned to you in "
                    {WORKSPACE_NAME}
                    " Web"
                </p>
                <ul class="bg-card hairline-ring ring-border hairline-divide-y divide-border mt-4 overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]">
                    {tasks}
                </ul>
            </main>
        </div>
    }
}
