use std::time::Duration;

use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, LoaderIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::ui::switch::Switch;

use super::parts::sender_avatar::{NotificationKind, kind_meta_of};
use super::parts::swap::Swap;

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

fn clear_timer(timer: StoredValue<Option<TimeoutHandle>>) {
    let running = timer.try_update_value(Option::take).flatten();
    if let Some(handle) = running {
        handle.clear();
    }
}

/// Saving at each change, then saved once the last change has waited
/// `SAVE_DELAY_MS`.
fn use_save_state() -> (Signal<SaveState>, Callback<()>) {
    let state = RwSignal::new(SaveState::Idle);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    on_cleanup(move || clear_timer(timer));
    let save = Callback::new(move |_: ()| {
        clear_timer(timer);
        state.set(SaveState::Saving);
        let finish = move || {
            timer.try_set_value(None);
            state.try_set(SaveState::Saved);
        };
        let delay = Duration::from_millis(SAVE_DELAY_MS);
        let started = set_timeout_with_handle(finish, delay).ok();
        timer.try_set_value(started);
    });
    (state.into(), save)
}

/// One kind of notification with the switch that turns it on or off.
#[component]
fn PreferenceRow(
    preference: Preference,
    is_enabled: Signal<bool>,
    on_toggle: Callback<(NotificationKind, bool)>,
) -> impl IntoView {
    let label_id = use_id();
    let trigger_id = use_id();
    let labelled_by = label_id.clone();
    let described_by = trigger_id.clone();
    let meta = kind_meta_of(preference.kind);
    let badge_style = format!("--chip:{}", meta.color);
    let badge_class = move || {
        let faded = faded_of(is_enabled.get());
        cn(&[BADGE, faded])
    };
    let kind = preference.kind;
    let toggle = move |checked: bool| on_toggle.run((kind, checked));
    view! {
        <li class="flex items-center gap-3 py-2.5">
            <span aria-hidden="true" style=badge_style class=badge_class>
                {(meta.glyph)("size-3.5")}
            </span>
            <div class="min-w-0 flex-1">
                <p id=label_id class="text-[13px] leading-5 font-medium">
                    {preference.title}
                </p>
                <p id=trigger_id class="text-muted-foreground text-xs">
                    {preference.trigger}
                </p>
            </div>
            <Switch
                checked=is_enabled
                on_checked_change=toggle
                attr:aria-labelledby=labelled_by
                attr:aria-describedby=described_by
            />
        </li>
    }
}

/// The kinds of notification to receive, saved as soon as one changes.
#[component]
pub fn Notification30() -> impl IntoView {
    let title_id = use_id();
    let labelled_by = title_id.clone();
    let enabled = RwSignal::new(INITIAL_ENABLED);
    let (save_state, save) = use_save_state();
    let is_saving = move || save_state.get() == SaveState::Saving;
    let enabled_count_label = move || {
        let count = enabled.with(enabled_count_of);
        enabled_count_label_of(count)
    };
    let save_label = move || save_label_of(save_state.get());
    let swap_key = Signal::derive(move || is_saving().to_string());
    let toggle = Callback::new(move |(kind, is_enabled): (NotificationKind, bool)| {
        enabled.update(|current| *current = with_kind(*current, kind, is_enabled));
        save.run(());
    });
    view! {
        <section aria-labelledby=labelled_by class=PANEL>
            <header class="flex items-start justify-between gap-3">
                <div>
                    <h3 id=title_id class="text-sm font-medium">
                        "Notify me about"
                    </h3>
                    <p class="text-muted-foreground text-xs tabular-nums">{enabled_count_label}</p>
                </div>
                <p role="status" class="text-muted-foreground flex h-5 items-center gap-1.5 text-xs">
                    <Swap swap_key=swap_key>
                        <Show when=is_saving>
                            <LoaderIcon class="size-3.5 animate-spin" />
                        </Show>
                        <Show when=move || !is_saving()>
                            <CheckIcon class="size-3.5" />
                        </Show>
                    </Swap>
                    {save_label}
                </p>
            </header>
            <ul aria-label="Kinds of notification" class="mt-2">
                <For each=move || PREFERENCES key=|preference| preference.title let:preference>
                    <PreferenceRow
                        preference=preference
                        is_enabled=Signal::derive(move || {
                            enabled.with(|current| is_enabled_in(current, preference.kind))
                        })
                        on_toggle=toggle
                    />
                </For>
            </ul>
        </section>
    }
}
