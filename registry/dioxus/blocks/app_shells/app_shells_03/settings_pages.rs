use std::borrow::Cow;
use std::collections::BTreeMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CircleIcon, PlusIcon};
use ndekoui_dioxus::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::data::{
    CURRENT_USER_ID, PEOPLE, PageId, Person, PropertyValue, ROLE_OPTIONS, TIME_ZONES,
    VISIBILITY_OPTIONS, WEEK_STARTS,
};
use super::settings_kit::{
    ChoiceCards, DangerRow, InlineTextRow, SETTINGS_SURFACE, SelectRow, SettingsPage,
    SettingsSection, SwitchRow, described_by_of, focus_mounted, select_labels_of,
};
use super::sidebar_parts::PersonAvatar;

/// Everything the settings pages edit.
pub struct SettingsState {
    pub full_name: String,
    pub email: String,
    pub title: String,
    pub time_zone: &'static str,
    pub week_start: &'static str,
    pub remind_to_track: bool,
    pub stop_when_idle: bool,
    pub show_seconds: bool,
    pub mail_assignments: bool,
    pub mail_mentions: bool,
    pub mail_weekly_summary: bool,
    pub app_comments: bool,
    pub app_status_changes: bool,
    pub team_name: String,
    pub team_key: String,
    pub visibility: &'static str,
    /// Each person's role value, by person id.
    pub roles: BTreeMap<&'static str, &'static str>,
    pub statuses: Vec<PropertyValue>,
    pub labels: Vec<PropertyValue>,
}

const NEW_VALUE_COLORS: [&str; 5] = [
    "var(--primary)",
    "var(--info)",
    "var(--success)",
    "var(--warning)",
    "var(--destructive)",
];

const STATUS_KIND: &str = "status";

const LABEL_KIND: &str = "label";

const ADD_BUTTON: &str = "hairline-border text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 border-foreground/20 hover:border-foreground/35 flex h-11 cursor-pointer items-center gap-2 rounded-xl border-dashed px-4 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const STATUS_TILE: &str = "chip-3d flex size-6 shrink-0 items-center justify-center rounded-md";

const ACCOUNT_CONSEQUENCES: &[&str] = &[
    "You leave Lattice Studio and its 1 team",
    "Your 5 assigned tasks become unassigned",
    "Time you logged stays in the team reports, without your name",
];

const TEAM_CONSEQUENCES: &[&str] = &[
    "The 6 members lose access to the team’s tasks",
    "The 9 tasks of the team move to the workspace archive",
    "Time already logged stays in the workspace reports",
];

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const PRESENCE_IN: Transition = Transition::tween(0.2, EASE_OUT_STRONG);

const PRESENCE_OUT: Transition = Transition::tween(0.14, EASE_OUT_STRONG);

const ROW_PRESENCE: PresenceMotion = PresenceMotion {
    initial: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        height: Some(Length::Auto),
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        height: Some(Length::Px(0.0)),
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

const ROW_FADE: PresenceMotion = PresenceMotion {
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
    transition: PRESENCE_IN,
    delay: 0.0,
    exit_transition: PRESENCE_OUT,
    exit_delay: 0.0,
};

fn row_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return ROW_FADE;
    }
    ROW_PRESENCE
}

fn task_count_label(count: usize) -> String {
    if count == 1 {
        return "1 task".to_string();
    }
    format!("{count} tasks")
}

fn validate_name(draft: String) -> Option<&'static str> {
    if draft.is_empty() {
        return Some("Enter a name");
    }
    None
}

/// Whether a dot sits inside the domain, with a character on each side of it.
fn has_inner_dot(domain: &str) -> bool {
    let mut characters = domain.chars();
    characters.next();
    characters.next_back();
    let inner = characters.as_str();
    inner.contains('.')
}

/// Whether the draft reads as `name@company.com`: no space, one `@`, and a dot in the domain.
fn is_email(draft: &str) -> bool {
    let has_space = draft.chars().any(char::is_whitespace);
    if has_space {
        return false;
    }
    let Some((local, domain)) = draft.split_once('@') else {
        return false;
    };
    let has_second_at = domain.contains('@');
    if local.is_empty() || has_second_at {
        return false;
    }
    has_inner_dot(domain)
}

fn validate_email(draft: String) -> Option<&'static str> {
    if !is_email(&draft) {
        return Some("Enter an address like name@company.com");
    }
    None
}

/// Whether the draft is two to five capital letters.
fn is_team_key(draft: &str) -> bool {
    let length = draft.chars().count();
    let has_length = (2..=5).contains(&length);
    let is_capitals = draft
        .chars()
        .all(|character| character.is_ascii_uppercase());
    has_length && is_capitals
}

fn validate_team_key(draft: String) -> Option<&'static str> {
    if !is_team_key(&draft) {
        return Some("Use 2 to 5 capital letters, such as LAT");
    }
    None
}

/// The profile: the name, title and e-mail, the time zone, and the account's deletion.
#[component]
fn ProfilePage(mut settings: Signal<SettingsState>) -> Element {
    let full_name = settings.read().full_name.clone();
    let job_title = settings.read().title.clone();
    let email = settings.read().email.clone();
    let time_zone = settings.read().time_zone;
    let dialog_title = format!("Delete the account of {full_name}?");
    let object_name = full_name.clone();
    rsx! {
        SettingsPage {
            title: "Profile",
            line: "How your teammates see you across Lattice Studio",
            SettingsSection { title: "Identity",
                InlineTextRow {
                    label: "Full name",
                    line: "Shown on tasks, comments and timesheets",
                    value: full_name,
                    validate: validate_name,
                    on_save: move |next: String| settings.write().full_name = next,
                }
                InlineTextRow {
                    label: "Title",
                    line: "A few words under your name in member lists",
                    value: job_title,
                    validate: validate_name,
                    on_save: move |next: String| settings.write().title = next,
                }
                InlineTextRow {
                    label: "E-mail",
                    line: "Where invitations and summaries are sent",
                    value: email,
                    input_type: "email",
                    validate: validate_email,
                    on_save: move |next: String| settings.write().email = next,
                }
            }
            SettingsSection { title: "Region",
                SelectRow {
                    label: "Time zone",
                    line: "Days and timesheets start at midnight here",
                    value: time_zone,
                    options: TIME_ZONES,
                    on_value_change: move |next: &'static str| settings.write().time_zone = next,
                }
            }
            SettingsSection { title: "Danger zone",
                DangerRow {
                    label: "Delete account",
                    line: "Removes your profile, your time entries and your access to every workspace",
                    dialog_title,
                    action_label: "Delete account",
                    object_name,
                    consequences: ACCOUNT_CONSEQUENCES,
                    scheduled_line: "Deletion scheduled: your account closes in 14 days unless you cancel",
                }
            }
        }
    }
}

/// The person's own choices: the start of the week and how time tracking behaves.
#[component]
fn PreferencesPage(mut settings: Signal<SettingsState>) -> Element {
    let week_start = settings.read().week_start;
    let remind_to_track = settings.read().remind_to_track;
    let stop_when_idle = settings.read().stop_when_idle;
    let show_seconds = settings.read().show_seconds;
    rsx! {
        SettingsPage {
            title: "Preferences",
            line: "Choices that only change the app for you",
            SettingsSection { title: "Calendar",
                SelectRow {
                    label: "Start of the week",
                    line: "Used by timesheets, cycles and date pickers",
                    value: week_start,
                    options: WEEK_STARTS,
                    on_value_change: move |next: &'static str| settings.write().week_start = next,
                }
            }
            SettingsSection { title: "Time tracking",
                SwitchRow {
                    label: "Remind me to track time",
                    line: "A notice when you open a task in progress without a timer",
                    checked: remind_to_track,
                    on_checked_change: move |next: bool| settings.write().remind_to_track = next,
                }
                SwitchRow {
                    label: "Pause the timer when I am idle",
                    line: "After 10 minutes without keyboard or pointer activity",
                    checked: stop_when_idle,
                    on_checked_change: move |next: bool| settings.write().stop_when_idle = next,
                }
                SwitchRow {
                    label: "Show seconds",
                    line: "In the timer of the top bar and on task cards",
                    checked: show_seconds,
                    on_checked_change: move |next: bool| settings.write().show_seconds = next,
                }
            }
        }
    }
}

/// What reaches the person by e-mail and in the inbox.
#[component]
fn NotificationsPage(mut settings: Signal<SettingsState>) -> Element {
    let email = settings.read().email.clone();
    let email_line = format!("Sent to {email}.");
    let mail_assignments = settings.read().mail_assignments;
    let mail_mentions = settings.read().mail_mentions;
    let mail_weekly_summary = settings.read().mail_weekly_summary;
    let app_comments = settings.read().app_comments;
    let app_status_changes = settings.read().app_status_changes;
    rsx! {
        SettingsPage {
            title: "Notifications",
            line: "What reaches your inbox and your e-mail",
            SettingsSection { title: "E-mail", line: email_line,
                SwitchRow {
                    label: "Assignments",
                    line: "When someone assigns you a task",
                    checked: mail_assignments,
                    on_checked_change: move |next: bool| settings.write().mail_assignments = next,
                }
                SwitchRow {
                    label: "Mentions",
                    line: "When someone writes your name in a comment",
                    checked: mail_mentions,
                    on_checked_change: move |next: bool| settings.write().mail_mentions = next,
                }
                SwitchRow {
                    label: "Weekly summary",
                    line: "Your hours and finished tasks, every Monday morning",
                    checked: mail_weekly_summary,
                    on_checked_change: move |next: bool| settings.write().mail_weekly_summary = next,
                }
            }
            SettingsSection { title: "Inbox",
                SwitchRow {
                    label: "Comments on my tasks",
                    line: "Every new comment on a task you own",
                    checked: app_comments,
                    on_checked_change: move |next: bool| settings.write().app_comments = next,
                }
                SwitchRow {
                    label: "Status changes",
                    line: "When a task you follow moves to another status",
                    checked: app_status_changes,
                    on_checked_change: move |next: bool| settings.write().app_status_changes = next,
                }
            }
        }
    }
}

/// The team's name, key and visibility, and its deletion.
#[component]
fn TeamGeneralPage(mut settings: Signal<SettingsState>) -> Element {
    let team_name = settings.read().team_name.clone();
    let team_key = settings.read().team_key.clone();
    let visibility = settings.read().visibility;
    let page_line = format!("The name, the key and the visibility of the {team_name} team");
    let dialog_title = format!("Delete the {team_name} team?");
    let object_name = team_name.clone();
    rsx! {
        SettingsPage { title: "General", line: page_line,
            SettingsSection { title: "Team",
                InlineTextRow {
                    label: "Name",
                    line: "Shown in the sidebar and in every switcher",
                    value: team_name,
                    validate: validate_name,
                    on_save: move |next: String| settings.write().team_name = next,
                }
                InlineTextRow {
                    label: "Key",
                    line: "The prefix of task numbers, such as LAT-142",
                    value: team_key,
                    validate: validate_team_key,
                    on_save: move |next: String| settings.write().team_key = next,
                }
            }
            section { class: "flex flex-col gap-3",
                div { class: "flex flex-col gap-0.5",
                    h2 { class: "text-sm font-medium", "Visibility" }
                    p { class: "text-muted-foreground text-xs",
                        "Changes what people outside the team can see"
                    }
                }
                ChoiceCards {
                    label: "Visibility",
                    value: visibility,
                    options: VISIBILITY_OPTIONS,
                    on_value_change: move |next: &'static str| settings.write().visibility = next,
                }
            }
            SettingsSection { title: "Danger zone",
                DangerRow {
                    label: "Delete team",
                    line: "Removes the team, its board and its cycles for every member",
                    dialog_title,
                    action_label: "Delete team",
                    object_name,
                    consequences: TEAM_CONSEQUENCES,
                    scheduled_line: "Deletion scheduled: the team closes in 14 days unless you cancel",
                }
            }
        }
    }
}

fn role_line_of(is_current_user: bool, title: &'static str) -> &'static str {
    if is_current_user {
        return "You cannot change your own role";
    }
    title
}

/// The role value of a person, as the select shows it.
fn role_of(state: &SettingsState, person_id: &str) -> Option<String> {
    let role = state.roles.get(person_id)?;
    Some(role.to_string())
}

/// Records the picked role of a person, when it is one of the roles.
fn select_role_in(
    mut settings: Signal<SettingsState>,
    person_id: &'static str,
    next: Option<String>,
) {
    let Some(next) = next else {
        return;
    };
    let found = ROLE_OPTIONS.iter().find(|option| option.value == next);
    let Some(option) = found else {
        return;
    };
    settings.write().roles.insert(person_id, option.value);
}

/// A member of the team: their face, name and title, and the role they hold.
#[component]
fn MemberRow(person: &'static Person, settings: Signal<SettingsState>) -> Element {
    let is_current_user = person.id == CURRENT_USER_ID;
    let role_line = role_line_of(is_current_user, person.role);
    let role = role_of(&settings.read(), person.id);
    let trigger_label = format!("Role of {}", person.name);
    rsx! {
        div { class: "flex min-h-14 items-center gap-3 px-4 py-2.5",
            PersonAvatar { person, class: "size-8" }
            div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                p { class: "flex items-center gap-2 text-[13px] font-medium",
                    span { class: "truncate", "{person.name}" }
                    if is_current_user {
                        Badge {
                            variant: BadgeVariant::Secondary,
                            class: "text-muted-foreground",
                            "You"
                        }
                    }
                }
                p { class: "text-muted-foreground truncate text-xs", "{role_line}" }
            }
            Select {
                items: select_labels_of(ROLE_OPTIONS),
                value: role,
                on_value_change: move |next: Option<String>| select_role_in(settings, person.id, next),
                disabled: is_current_user,
                SelectTrigger {
                    size: ControlSize::Sm,
                    aria_label: trigger_label,
                    class: "w-28",
                    SelectValue {}
                }
                SelectContent {
                    for option in ROLE_OPTIONS.iter() {
                        SelectItem { key: "{option.value}", value: option.value, "{option.label}" }
                    }
                }
            }
        }
    }
}

/// The members of the team, each with the role they hold.
#[component]
fn TeamMembersPage(settings: Signal<SettingsState>) -> Element {
    let section_title = format!("{} members", PEOPLE.len());
    rsx! {
        SettingsPage {
            title: "Members",
            line: "Managers change the team’s settings and viewers read without editing",
            SettingsSection { title: section_title,
                for person in PEOPLE.iter() {
                    MemberRow { key: "{person.id}", person, settings }
                }
            }
        }
    }
}

fn is_status(kind: &str) -> bool {
    kind == STATUS_KIND
}

/// The picture of a value: a tile in its colour for a status, the label itself as a chip.
fn value_tile_of(value: &PropertyValue, kind: &'static str) -> Element {
    if is_status(kind) {
        let tile_style = format!("--chip:{}", value.color);
        return rsx! {
            span { style: tile_style, class: STATUS_TILE,
                CircleIcon { class: "size-3.5", stroke_width: 2.25 }
            }
        };
    }
    rsx! {
        Chip { color: value.color, "{value.name}" }
    }
}

/// A row of a property list, opening into its place and closing when it leaves.
#[component]
fn ValueRow(value: PropertyValue, kind: &'static str, presence: PresenceRow) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = row_variants_of(should_reduce_motion());
    let presence = use_row_presence(presence, motion);
    let is_status_kind = is_status(kind);
    let count = task_count_label(value.task_count);
    rsx! {
        li {
            class: "overflow-hidden",
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            div { class: "flex h-12 items-center gap-3 px-4",
                {value_tile_of(&value, kind)}
                if is_status_kind {
                    span { class: "min-w-0 flex-1 truncate text-[13px] font-medium",
                        "{value.name}"
                    }
                } else {
                    span { class: "flex-1" }
                }
                span { class: "text-muted-foreground text-xs tabular-nums", "{count}" }
            }
        }
    }
}

fn value_key_of(value: &PropertyValue) -> Cow<'static, str> {
    value.id.clone()
}

fn is_taken(values: &[PropertyValue], lower_name: &str) -> bool {
    let mut names = values.iter().map(|value| value.name.to_lowercase());
    names.any(|name| name == lower_name)
}

/// What keeps a name from being added: empty, or already taken in any case.
fn add_problem_of(kind: &str, name: &str, values: &[PropertyValue]) -> Option<String> {
    if name.is_empty() {
        return Some(format!("Enter the name of the {kind}."));
    }
    let lower_name = name.to_lowercase();
    if is_taken(values, &lower_name) {
        return Some(format!("A {kind} named {name} already exists"));
    }
    None
}

fn stop_adding(mut is_adding: Signal<bool>, mut error: Signal<Option<String>>) {
    is_adding.set(false);
    error.set(None);
}

fn stop_on_escape(event: KeyboardEvent, is_adding: Signal<bool>, error: Signal<Option<String>>) {
    if event.key() != Key::Escape {
        return;
    }
    event.prevent_default();
    stop_adding(is_adding, error);
}

/// The values of a property, then a form that adds one at the end of the list.
#[component]
fn PropertyList(
    kind: &'static str,
    values: Vec<PropertyValue>,
    on_add: EventHandler<String>,
) -> Element {
    let mut is_adding = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let error_id = use_id();
    let current_error = error();
    let has_error = current_error.is_some();
    let error_text = current_error.unwrap_or_default();
    let described_by = described_by_of(has_error, &error_id);
    let list = use_presence_list(&values, value_key_of, PresenceMode::Sync);
    let rows = list.rows();
    let placeholder = format!("Name of the {kind}");
    let field_label = format!("Name of the new {kind}");
    let add_label = format!("Add {kind}");
    let start_adding = move |_: MouseEvent| {
        draft.set(String::new());
        error.set(None);
        is_adding.set(true);
    };
    let change_draft = move |next: String| {
        draft.set(next);
        error.set(None);
    };
    let add_value = move |event: FormEvent| {
        event.prevent_default();
        let name = draft.peek().trim().to_string();
        let problem = add_problem_of(kind, &name, &values);
        if let Some(problem) = problem {
            error.set(Some(problem));
            return;
        }
        on_add.call(name);
        draft.set(String::new());
    };
    rsx! {
        div { class: "flex flex-col gap-2",
            ul { class: SETTINGS_SURFACE,
                for row in rows {
                    ValueRow {
                        key: "{row.key}",
                        value: row.item,
                        kind,
                        presence: row.presence,
                    }
                }
            }
            if is_adding() {
                form { onsubmit: add_value, class: "flex flex-col gap-1.5",
                    div { class: "flex items-center gap-2",
                        Input {
                            value: draft(),
                            placeholder,
                            aria_label: field_label,
                            aria_invalid: "{has_error}",
                            aria_describedby: described_by,
                            on_value_change: change_draft,
                            onkeydown: move |event: KeyboardEvent| stop_on_escape(event, is_adding, error),
                            onmounted: focus_mounted,
                        }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            onclick: move |_| stop_adding(is_adding, error),
                            "Done"
                        }
                        Button { r#type: "submit", "Add" }
                    }
                    if has_error {
                        p {
                            id: error_id,
                            class: "text-destructive-ink text-xs",
                            "{error_text}"
                        }
                    }
                }
            } else {
                button {
                    r#type: "button",
                    onclick: start_adding,
                    class: ADD_BUTTON,
                    PlusIcon { class: "size-4" }
                    "{add_label}"
                }
            }
        }
    }
}

/// A new value at the end of the list, its colour taken in turn and its id from its name.
fn new_value_of(name: String, values: &[PropertyValue]) -> PropertyValue {
    let count = values.len();
    let color_index = count % NEW_VALUE_COLORS.len();
    let lower_name = name.to_lowercase();
    let words: Vec<&str> = lower_name.split_whitespace().collect();
    let slug = words.join("-");
    let id = format!("{slug}-{count}");
    PropertyValue {
        id: Cow::Owned(id),
        name: Cow::Owned(name),
        color: NEW_VALUE_COLORS[color_index],
        task_count: 0,
    }
}

fn add_value_to(values: &mut Vec<PropertyValue>, name: String) {
    let added = new_value_of(name, values);
    values.push(added);
}

/// The statuses of the board, with a way to add one.
#[component]
fn StatusesPage(mut settings: Signal<SettingsState>) -> Element {
    let statuses = settings.read().statuses.clone();
    rsx! {
        SettingsPage {
            title: "Statuses",
            line: "The steps a task goes through, in the order of the board",
            PropertyList {
                kind: STATUS_KIND,
                values: statuses,
                on_add: move |name: String| add_value_to(&mut settings.write().statuses, name),
            }
        }
    }
}

/// The labels of the tasks, with a way to add one.
#[component]
fn LabelsPage(mut settings: Signal<SettingsState>) -> Element {
    let labels = settings.read().labels.clone();
    rsx! {
        SettingsPage {
            title: "Labels",
            line: "Tags that group tasks across projects and statuses",
            PropertyList {
                kind: LABEL_KIND,
                values: labels,
                on_add: move |name: String| add_value_to(&mut settings.write().labels, name),
            }
        }
    }
}

/// The settings page `page_id` names.
#[component]
pub fn SettingsView(page_id: PageId, settings: Signal<SettingsState>) -> Element {
    match page_id {
        PageId::SettingsProfile => rsx! {
            ProfilePage { settings }
        },
        PageId::SettingsPreferences => rsx! {
            PreferencesPage { settings }
        },
        PageId::SettingsNotifications => rsx! {
            NotificationsPage { settings }
        },
        PageId::SettingsTeamGeneral => rsx! {
            TeamGeneralPage { settings }
        },
        PageId::SettingsTeamMembers => rsx! {
            TeamMembersPage { settings }
        },
        PageId::SettingsStatuses => rsx! {
            StatusesPage { settings }
        },
        PageId::SettingsLabels => rsx! {
            LabelsPage { settings }
        },
        _ => rsx! {},
    }
}
