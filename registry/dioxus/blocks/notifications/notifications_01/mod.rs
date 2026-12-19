pub mod data;
pub mod inbox_glyphs;
pub mod inbox_row;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{BellIcon, CheckIcon, ChevronRightIcon, InboxIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence,
    use_presence_list, use_row_presence, use_swap,
};
use ndekoui_dioxus::use_prefers_reduced_motion;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::popover::{
    Align, Popover, PopoverContent, PopoverTitle, PopoverTrigger,
};

use self::data::{ASSIGNED_TASKS, INBOX, InboxItem, TEAM_KEY, WORKSPACE_NAME};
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

fn key_of(item: &InboxItem) -> &'static str {
    item.id
}

/// The notifications, each row folding open or closed as it arrives or
/// is archived; or, once none is left, the empty state. The two fade into
/// each other in place. A leaving pane keeps the items it last drew.
#[component]
fn InboxPane(
    items: Vec<InboxItem>,
    presence: PresenceRow,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
) -> Element {
    let presence = use_row_presence(presence, FADE_MOTION);
    let list = use_presence_list(&items, key_of, PresenceMode::Sync);
    let rows = list.rows();
    if items.is_empty() {
        return rsx! {
            div {
                style: presence.style(),
                "data-ndekoui-pop": presence.pop_id(),
                "data-ndekoui-presence": presence.mark(),
                onmounted: move |event| presence.on_mounted(event),
                div { class: "flex flex-col items-center px-6 py-10 text-center",
                    span { class: "keycap-3d text-muted-foreground flex size-9 items-center justify-center rounded-lg",
                        InboxIcon {}
                    }
                    p { class: "mt-3 text-sm font-medium", "No notifications" }
                    p { class: "text-muted-foreground mt-1 max-w-64 text-[13px] text-balance",
                        "Mentions, assignments and comments on your tasks arrive here"
                    }
                }
            }
        };
    }
    rsx! {
        ul {
            aria_label: "Notifications",
            class: "max-h-[24rem] overflow-y-auto px-1.5 pb-1.5",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            for row in rows {
                InboxRow {
                    key: "{row.key}",
                    item: row.item,
                    presence: row.presence,
                    on_open,
                    on_toggle_read,
                    on_archive,
                }
            }
        }
    }
}

/// The body of the inbox, easing to the height of the list or of the empty
/// state.
#[component]
fn InboxBody(
    items: Signal<Vec<InboxItem>>,
    on_open: EventHandler<&'static str>,
    on_toggle_read: EventHandler<&'static str>,
    on_archive: EventHandler<&'static str>,
) -> Element {
    let current = items.read().clone();
    let swap = use_swap(&current, |list: &Vec<InboxItem>| !list.is_empty());
    let panes = swap.rows();
    rsx! {
        AnimatedSize {
            div { class: "relative",
                for pane in panes {
                    InboxPane {
                        key: "{pane.key}",
                        items: pane.item,
                        presence: pane.presence,
                        on_open,
                        on_toggle_read,
                        on_archive,
                    }
                }
            }
        }
    }
}

/// An issue tracker page whose bell opens the inbox: each notification
/// opens, toggles its read state or is archived, the bell's dot leaves once
/// all is read, and the list gives way to an empty state once all is
/// archived.
#[component]
pub fn Notifications01() -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let mut items = use_signal(|| INBOX.to_vec());
    let unread_count = unread_count_of(&items.read());
    let has_unread = unread_count > 0;
    let dot_motion = dot_motion_of(should_reduce_motion());
    let dot = use_presence(has_unread, dot_motion);
    let bell_label = bell_label_of(unread_count);
    let unread_label = unread_label_of(unread_count);
    let open = move |item_id: &'static str| {
        let mut current = items.write();
        mark_read(&mut current, item_id);
    };
    let toggle = move |item_id: &'static str| {
        let mut current = items.write();
        toggle_read(&mut current, item_id);
    };
    let archive = move |item_id: &'static str| {
        let mut current = items.write();
        current.retain(|item| item.id != item_id);
    };
    let read_all = move |_| {
        let mut current = items.write();
        mark_all_read(&mut current);
    };
    let trigger_variants = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    // The merge drops the size's corner for the variant's, as the React render does.
    let trigger_class = cn(&[&trigger_variants]);
    rsx! {
        div { class: "bg-background text-foreground flex min-h-svh flex-col",
            header { class: "hairline-b border-border flex h-11 shrink-0 items-center justify-between gap-3 px-3 sm:px-5",
                nav {
                    aria_label: "Breadcrumb",
                    class: "flex min-w-0 items-center gap-1.5 text-[13px]",
                    span { class: "text-muted-foreground", "{WORKSPACE_NAME}" }
                    ChevronRightIcon { class: "text-muted-foreground size-3.5" }
                    span { class: "truncate font-medium", "My issues" }
                }
                Popover {
                    PopoverTrigger { class: trigger_class, aria_label: bell_label,
                        BellIcon {}
                        if dot.is_mounted() {
                            span {
                                aria_hidden: "true",
                                class: "bg-primary ring-background absolute top-1 right-1 size-2 rounded-full ring-2",
                                style: dot.style(),
                                "data-ndekoui-presence": dot.mark(),
                                onmounted: move |event| dot.on_mounted(event),
                            }
                        }
                    }
                    PopoverContent {
                        align: Align::End,
                        class: "w-[26rem] max-w-[calc(100vw-1rem)] p-0",
                        div { class: "flex h-11 items-center justify-between gap-2 ps-4 pe-2",
                            div { class: "flex items-baseline gap-2",
                                PopoverTitle { class: "text-[13px] leading-none font-semibold",
                                    "Inbox"
                                }
                                span { class: "text-muted-foreground text-xs tabular-nums",
                                    "{unread_label}"
                                }
                            }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                disabled: !has_unread,
                                onclick: read_all,
                                class: "text-muted-foreground",
                                CheckIcon {}
                                "Mark all as read"
                            }
                        }
                        InboxBody {
                            items,
                            on_open: open,
                            on_toggle_read: toggle,
                            on_archive: archive,
                        }
                    }
                }
            }
            main { class: "mx-auto w-full max-w-2xl px-4 py-8 sm:px-6",
                h1 { class: "text-sm font-semibold", "My issues" }
                p { class: "text-muted-foreground text-xs", "Assigned to you in {WORKSPACE_NAME} Web" }
                ul { class: "bg-card hairline-ring ring-border hairline-divide-y divide-border mt-4 overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]",
                    for task in ASSIGNED_TASKS.iter() {
                        li {
                            key: "{task.number}",
                            class: "flex h-11 items-center gap-3 px-3 text-[13px]",
                            IssueTypeGem { issue_type: task.issue_type }
                            span { class: "text-muted-foreground w-14 shrink-0 text-xs tabular-nums",
                                "{TEAM_KEY}-{task.number}"
                            }
                            span { class: "min-w-0 flex-1 truncate", "{task.title}" }
                            span { class: "text-muted-foreground hidden text-xs sm:inline",
                                "{task.status}"
                            }
                        }
                    }
                }
            }
        }
    }
}
