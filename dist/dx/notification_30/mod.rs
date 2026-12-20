use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CheckIcon, LoaderIcon};
use ndekoui_dioxus::time::wait_ms;
use ndekoui_dioxus::{cn, use_id};

use crate::components::switch::Switch;

use self::parts::sender_avatar::{NotificationKind, kind_meta_of};
use self::parts::swap::Swap;

#[derive(Clone, Copy, PartialEq)]
struct Preference {
    kind: NotificationKind,
    title: &'static str,
    trigger: &'static str,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SaveState {
    Idle,
    Saving,
    Saved,
}

const PREFERENCES: [Preference; 5] = [
    Preference {
        kind: NotificationKind::Mention,
        title: "Mentions",
        trigger: "Someone writes your name in a task, a comment or a document",
    },
    Preference {
        kind: NotificationKind::Assigned,
        title: "Assignments",
        trigger: "A task is assigned to you or taken off your plate",
    },
    Preference {
        kind: NotificationKind::Comment,
        title: "Comments on your tasks",
        trigger: "Someone replies on a task you created or follow",
    },
    Preference {
        kind: NotificationKind::Status,
        title: "Status changes",
        trigger: "A task you follow moves to another column",
    },
    Preference {
        kind: NotificationKind::Invite,
        title: "Invitations",
        trigger: "You are invited to a team or a project",
    },
];

/// Whether each kind of notification is on.
#[derive(Clone, Copy, PartialEq)]
struct Enabled {
    mention: bool,
    assigned: bool,
    comment: bool,
    status: bool,
    invite: bool,
}

const INITIAL_ENABLED: Enabled = Enabled {
    mention: true,
    assigned: true,
    comment: true,
    status: false,
    invite: true,
};

const SAVE_DELAY_MS: u64 = 600;

const BADGE: &str = "chip-3d inline-flex size-7 shrink-0 items-center justify-center rounded-full transition-opacity duration-200";

const PANEL: &str = "bg-card hairline-ring ring-border w-full max-w-[28rem] rounded-xl px-4 pt-4 pb-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

fn is_enabled_in(enabled: &Enabled, kind: NotificationKind) -> bool {
    match kind {
        NotificationKind::Mention => enabled.mention,
        NotificationKind::Assigned => enabled.assigned,
        NotificationKind::Comment => enabled.comment,
        NotificationKind::Status => enabled.status,
        NotificationKind::Invite => enabled.invite,
    }
}

fn with_kind(enabled: Enabled, kind: NotificationKind, is_enabled: bool) -> Enabled {
    let mut next = enabled;
    match kind {
        NotificationKind::Mention => next.mention = is_enabled,
        NotificationKind::Assigned => next.assigned = is_enabled,
        NotificationKind::Comment => next.comment = is_enabled,
        NotificationKind::Status => next.status = is_enabled,
        NotificationKind::Invite => next.invite = is_enabled,
    }
    next
}

fn enabled_count_of(enabled: &Enabled) -> usize {
    let is_on = |preference: &&Preference| is_enabled_in(enabled, preference.kind);
    PREFERENCES.iter().filter(is_on).count()
}

fn save_label_of(state: SaveState) -> &'static str {
    if state == SaveState::Saving {
        return "Saving";
    }
    if state == SaveState::Saved {
        return "Saved";
    }
    "Saved automatically"
}

fn enabled_count_label_of(count: usize) -> String {
    if count == 1 {
        return "1 kind on".to_string();
    }
    format!("{count} kinds on")
}

fn faded_of(is_enabled: bool) -> &'static str {
    if is_enabled {
        return "";
    }
    "opacity-45"
}

fn stop(mut timer: CopyValue<Option<Task>>) {
    let running = timer.take();
    if let Some(task) = running {
        task.cancel();
    }
}

/// Waits `SAVE_DELAY_MS`, then marks the change saved.
async fn finish_saving(mut state: Signal<SaveState>, mut timer: CopyValue<Option<Task>>) {
    wait_ms(SAVE_DELAY_MS).await;
    timer.set(None);
    state.set(SaveState::Saved);
}

/// Saving at each change, then saved once the last change has waited
/// `SAVE_DELAY_MS`.
fn use_save_state() -> (SaveState, impl FnMut() + Copy) {
    let mut state = use_signal(|| SaveState::Idle);
    let mut timer = use_hook(|| CopyValue::new(None::<Task>));
    use_drop(move || stop(timer));
    let save = move || {
        stop(timer);
        state.set(SaveState::Saving);
        let task = spawn(finish_saving(state, timer));
        timer.set(Some(task));
    };
    (state(), save)
}

/// One kind of notification with the switch that turns it on or off.
#[component]
fn PreferenceRow(
    preference: Preference,
    is_enabled: bool,
    on_toggle: EventHandler<(NotificationKind, bool)>,
) -> Element {
    let label_id = use_id();
    let trigger_id = use_id();
    let labelled_by = label_id.clone();
    let described_by = trigger_id.clone();
    let meta = kind_meta_of(preference.kind);
    let badge_style = format!("--chip:{}", meta.color);
    let faded = faded_of(is_enabled);
    let badge_class = cn(&[BADGE, faded]);
    let kind = preference.kind;
    rsx! {
        li { class: "flex items-center gap-3 py-2.5",
            span { aria_hidden: "true", style: badge_style, class: badge_class,
                {(meta.glyph)("size-3.5")}
            }
            div { class: "min-w-0 flex-1",
                p { id: label_id, class: "text-[13px] leading-5 font-medium", "{preference.title}" }
                p { id: trigger_id, class: "text-muted-foreground text-xs", "{preference.trigger}" }
            }
            Switch {
                checked: is_enabled,
                on_checked_change: move |checked: bool| on_toggle.call((kind, checked)),
                aria_labelledby: labelled_by,
                aria_describedby: described_by,
            }
        }
    }
}

/// The kinds of notification to receive, saved as soon as one changes.
#[component]
pub fn Notification30() -> Element {
    let title_id = use_id();
    let mut enabled = use_signal(|| INITIAL_ENABLED);
    let (save_state, mut save) = use_save_state();
    let is_saving = save_state == SaveState::Saving;
    let enabled_count = enabled_count_of(&enabled.read());
    let enabled_count_label = enabled_count_label_of(enabled_count);
    let save_label = save_label_of(save_state);
    let swap_key = is_saving.to_string();
    let toggle = move |(kind, is_enabled): (NotificationKind, bool)| {
        let next = with_kind(*enabled.peek(), kind, is_enabled);
        enabled.set(next);
        save();
    };
    rsx! {
        section { aria_labelledby: title_id.clone(), class: PANEL,
            header { class: "flex items-start justify-between gap-3",
                div {
                    h3 { id: title_id, class: "text-sm font-medium", "Notify me about" }
                    p { class: "text-muted-foreground text-xs tabular-nums", "{enabled_count_label}" }
                }
                p {
                    role: "status",
                    class: "text-muted-foreground flex h-5 items-center gap-1.5 text-xs",
                    Swap { swap_key,
                        if is_saving {
                            LoaderIcon { class: "size-3.5 animate-spin" }
                        }
                        if !is_saving {
                            CheckIcon { class: "size-3.5" }
                        }
                    }
                    "{save_label}"
                }
            }
            ul { aria_label: "Kinds of notification", class: "mt-2",
                for preference in PREFERENCES {
                    PreferenceRow {
                        key: "{preference.title}",
                        preference,
                        is_enabled: is_enabled_in(&enabled.read(), preference.kind),
                        on_toggle: toggle,
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
