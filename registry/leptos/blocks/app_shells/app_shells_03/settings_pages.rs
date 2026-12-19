use std::borrow::Cow;
use std::collections::BTreeMap;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CircleIcon, PlusIcon};
use ndekoui_leptos::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_leptos::{use_id, use_prefers_reduced_motion};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::select::{Select, SelectContent, SelectTrigger, SelectValue};

use super::data::{
    CURRENT_USER_ID, PEOPLE, PageId, Person, PropertyValue, ROLE_OPTIONS, TIME_ZONES,
    VISIBILITY_OPTIONS, WEEK_STARTS,
};
use super::settings_kit::{
    ChoiceCards, DangerRow, InlineTextRow, SETTINGS_SURFACE, SelectRow, SettingsPage,
    SettingsSection, SwitchRow, described_by_of, select_item_of, select_labels_of,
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

const ESCAPE_KEY: &str = "Escape";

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

fn validate_name(draft: &str) -> Option<&'static str> {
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

fn validate_email(draft: &str) -> Option<&'static str> {
    if !is_email(draft) {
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

fn validate_team_key(draft: &str) -> Option<&'static str> {
    if !is_team_key(draft) {
        return Some("Use 2 to 5 capital letters, such as LAT");
    }
    None
}

/// One value of the settings, followed.
fn field_of<T: Send + Sync + 'static>(
    settings: RwSignal<SettingsState>,
    read: fn(&SettingsState) -> T,
) -> Signal<T> {
    Signal::derive(move || settings.with(read))
}

/// The profile: the name, title and e-mail, the time zone, and the account's deletion.
#[component]
fn ProfilePage(settings: RwSignal<SettingsState>) -> impl IntoView {
    let full_name = field_of(settings, |state| state.full_name.clone());
    let job_title = field_of(settings, |state| state.title.clone());
    let email = field_of(settings, |state| state.email.clone());
    let time_zone = field_of(settings, |state| state.time_zone);
    let dialog_title = Signal::derive(move || {
        let name = full_name.get();
        format!("Delete the account of {name}?")
    });
    let save_full_name = move |next: String| {
        settings.update(|state| state.full_name = next);
    };
    let save_title = move |next: String| {
        settings.update(|state| state.title = next);
    };
    let save_email = move |next: String| {
        settings.update(|state| state.email = next);
    };
    let change_time_zone = move |next: &'static str| {
        settings.update(|state| state.time_zone = next);
    };
    view! {
        <SettingsPage title="Profile" line="How your teammates see you across Lattice Studio">
            <SettingsSection title="Identity">
                <InlineTextRow
                    label="Full name"
                    line="Shown on tasks, comments and timesheets"
                    value=full_name
                    validate=validate_name
                    on_save=save_full_name
                />
                <InlineTextRow
                    label="Title"
                    line="A few words under your name in member lists"
                    value=job_title
                    validate=validate_name
                    on_save=save_title
                />
                <InlineTextRow
                    label="E-mail"
                    line="Where invitations and summaries are sent"
                    value=email
                    input_type="email"
                    validate=validate_email
                    on_save=save_email
                />
            </SettingsSection>
            <SettingsSection title="Region">
                <SelectRow
                    label="Time zone"
                    line="Days and timesheets start at midnight here"
                    value=time_zone
                    options=TIME_ZONES
                    on_value_change=change_time_zone
                />
            </SettingsSection>
            <SettingsSection title="Danger zone">
                <DangerRow
                    label="Delete account"
                    line="Removes your profile, your time entries and your access to every workspace"
                    dialog_title=dialog_title
                    action_label="Delete account"
                    object_name=full_name
                    consequences=ACCOUNT_CONSEQUENCES
                    scheduled_line="Deletion scheduled: your account closes in 14 days unless you cancel"
                />
            </SettingsSection>
        </SettingsPage>
    }
}

/// The person's own choices: the start of the week and how time tracking behaves.
#[component]
fn PreferencesPage(settings: RwSignal<SettingsState>) -> impl IntoView {
    let week_start = field_of(settings, |state| state.week_start);
    let remind_to_track = field_of(settings, |state| state.remind_to_track);
    let stop_when_idle = field_of(settings, |state| state.stop_when_idle);
    let show_seconds = field_of(settings, |state| state.show_seconds);
    let change_week_start = move |next: &'static str| {
        settings.update(|state| state.week_start = next);
    };
    let change_remind_to_track = move |next: bool| {
        settings.update(|state| state.remind_to_track = next);
    };
    let change_stop_when_idle = move |next: bool| {
        settings.update(|state| state.stop_when_idle = next);
    };
    let change_show_seconds = move |next: bool| {
        settings.update(|state| state.show_seconds = next);
    };
    view! {
        <SettingsPage title="Preferences" line="Choices that only change the app for you">
            <SettingsSection title="Calendar">
                <SelectRow
                    label="Start of the week"
                    line="Used by timesheets, cycles and date pickers"
                    value=week_start
                    options=WEEK_STARTS
                    on_value_change=change_week_start
                />
            </SettingsSection>
            <SettingsSection title="Time tracking">
                <SwitchRow
                    label="Remind me to track time"
                    line="A notice when you open a task in progress without a timer"
                    checked=remind_to_track
                    on_checked_change=change_remind_to_track
                />
                <SwitchRow
                    label="Pause the timer when I am idle"
                    line="After 10 minutes without keyboard or pointer activity"
                    checked=stop_when_idle
                    on_checked_change=change_stop_when_idle
                />
                <SwitchRow
                    label="Show seconds"
                    line="In the timer of the top bar and on task cards"
                    checked=show_seconds
                    on_checked_change=change_show_seconds
                />
            </SettingsSection>
        </SettingsPage>
    }
}

/// What reaches the person by e-mail and in the inbox.
#[component]
fn NotificationsPage(settings: RwSignal<SettingsState>) -> impl IntoView {
    let email_line = Signal::derive(move || {
        let email = settings.with(|state| state.email.clone());
        format!("Sent to {email}.")
    });
    let mail_assignments = field_of(settings, |state| state.mail_assignments);
    let mail_mentions = field_of(settings, |state| state.mail_mentions);
    let mail_weekly_summary = field_of(settings, |state| state.mail_weekly_summary);
    let app_comments = field_of(settings, |state| state.app_comments);
    let app_status_changes = field_of(settings, |state| state.app_status_changes);
    let change_mail_assignments = move |next: bool| {
        settings.update(|state| state.mail_assignments = next);
    };
    let change_mail_mentions = move |next: bool| {
        settings.update(|state| state.mail_mentions = next);
    };
    let change_mail_weekly_summary = move |next: bool| {
        settings.update(|state| state.mail_weekly_summary = next);
    };
    let change_app_comments = move |next: bool| {
        settings.update(|state| state.app_comments = next);
    };
    let change_app_status_changes = move |next: bool| {
        settings.update(|state| state.app_status_changes = next);
    };
    view! {
        <SettingsPage title="Notifications" line="What reaches your inbox and your e-mail">
            <SettingsSection title="E-mail" line=email_line>
                <SwitchRow
                    label="Assignments"
                    line="When someone assigns you a task"
                    checked=mail_assignments
                    on_checked_change=change_mail_assignments
                />
                <SwitchRow
                    label="Mentions"
                    line="When someone writes your name in a comment"
                    checked=mail_mentions
                    on_checked_change=change_mail_mentions
                />
                <SwitchRow
                    label="Weekly summary"
                    line="Your hours and finished tasks, every Monday morning"
                    checked=mail_weekly_summary
                    on_checked_change=change_mail_weekly_summary
                />
            </SettingsSection>
            <SettingsSection title="Inbox">
                <SwitchRow
                    label="Comments on my tasks"
                    line="Every new comment on a task you own"
                    checked=app_comments
                    on_checked_change=change_app_comments
                />
                <SwitchRow
                    label="Status changes"
                    line="When a task you follow moves to another status"
                    checked=app_status_changes
                    on_checked_change=change_app_status_changes
                />
            </SettingsSection>
        </SettingsPage>
    }
}

/// The team's name, key and visibility, and its deletion.
#[component]
fn TeamGeneralPage(settings: RwSignal<SettingsState>) -> impl IntoView {
    let team_name = field_of(settings, |state| state.team_name.clone());
    let team_key = field_of(settings, |state| state.team_key.clone());
    let visibility = field_of(settings, |state| state.visibility);
    let page_line = Signal::derive(move || {
        let name = team_name.get();
        format!("The name, the key and the visibility of the {name} team")
    });
    let dialog_title = Signal::derive(move || {
        let name = team_name.get();
        format!("Delete the {name} team?")
    });
    let save_team_name = move |next: String| {
        settings.update(|state| state.team_name = next);
    };
    let save_team_key = move |next: String| {
        settings.update(|state| state.team_key = next);
    };
    let change_visibility = move |next: &'static str| {
        settings.update(|state| state.visibility = next);
    };
    view! {
        <SettingsPage title="General" line=page_line>
            <SettingsSection title="Team">
                <InlineTextRow
                    label="Name"
                    line="Shown in the sidebar and in every switcher"
                    value=team_name
                    validate=validate_name
                    on_save=save_team_name
                />
                <InlineTextRow
                    label="Key"
                    line="The prefix of task numbers, such as LAT-142"
                    value=team_key
                    validate=validate_team_key
                    on_save=save_team_key
                />
            </SettingsSection>
            <section class="flex flex-col gap-3">
                <div class="flex flex-col gap-0.5">
                    <h2 class="text-sm font-medium">"Visibility"</h2>
                    <p class="text-muted-foreground text-xs">
                        "Changes what people outside the team can see"
                    </p>
                </div>
                <ChoiceCards
                    label="Visibility"
                    value=visibility
                    options=VISIBILITY_OPTIONS
                    on_value_change=change_visibility
                />
            </section>
            <SettingsSection title="Danger zone">
                <DangerRow
                    label="Delete team"
                    line="Removes the team, its board and its cycles for every member"
                    dialog_title=dialog_title
                    action_label="Delete team"
                    object_name=team_name
                    consequences=TEAM_CONSEQUENCES
                    scheduled_line="Deletion scheduled: the team closes in 14 days unless you cancel"
                />
            </SettingsSection>
        </SettingsPage>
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

fn member_row_of(
    person: &'static Person,
    settings: RwSignal<SettingsState>,
) -> impl IntoView + use<> {
    let is_current_user = person.id == CURRENT_USER_ID;
    let role_line = role_line_of(is_current_user, person.role);
    let role = Signal::derive(move || settings.with(|state| role_of(state, person.id)));
    let select_role = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = ROLE_OPTIONS.iter().find(|option| option.value == next);
        let Some(option) = found else {
            return;
        };
        settings.update(|state| {
            state.roles.insert(person.id, option.value);
        });
    };
    let trigger_label = format!("Role of {}", person.name);
    let you_badge = is_current_user.then(|| {
        view! {
            <Badge variant=BadgeVariant::Secondary class="text-muted-foreground">
                "You"
            </Badge>
        }
    });
    // The list draws its items again each time it opens.
    let items = move || {
        let items = ROLE_OPTIONS.iter().map(select_item_of);
        items.collect_view()
    };
    view! {
        <div class="flex min-h-14 items-center gap-3 px-4 py-2.5">
            <PersonAvatar person=person class="size-8" />
            <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                <p class="flex items-center gap-2 text-[13px] font-medium">
                    <span class="truncate">{person.name}</span>
                    {you_badge}
                </p>
                <p class="text-muted-foreground truncate text-xs">{role_line}</p>
            </div>
            <Select
                items=select_labels_of(ROLE_OPTIONS)
                value=role
                on_value_change=select_role
                disabled=is_current_user
            >
                <SelectTrigger size=ControlSize::Sm attr:aria-label=trigger_label class="w-28">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>{items}</SelectContent>
            </Select>
        </div>
    }
}

/// The members of the team, each with the role they hold.
#[component]
fn TeamMembersPage(settings: RwSignal<SettingsState>) -> impl IntoView {
    let section_title = format!("{} members", PEOPLE.len());
    let rows = move || {
        let rows = PEOPLE.iter().map(|person| member_row_of(person, settings));
        rows.collect_view()
    };
    view! {
        <SettingsPage
            title="Members"
            line="Managers change the team’s settings and viewers read without editing"
        >
            <SettingsSection title=section_title>{rows}</SettingsSection>
        </SettingsPage>
    }
}

fn is_status(kind: &str) -> bool {
    kind == STATUS_KIND
}

/// The picture of a value: a tile in its colour for a status, the label itself as a chip.
fn value_tile_of(value: &PropertyValue, kind: &'static str) -> AnyView {
    let color = value.color;
    if is_status(kind) {
        let tile_style = format!("--chip:{color}");
        let tile = view! {
            <span style=tile_style class=STATUS_TILE>
                <CircleIcon class="size-3.5" stroke_width=2.25 />
            </span>
        };
        return tile.into_any();
    }
    let name = value.name.to_string();
    let chip = view! { <Chip color=color>{name}</Chip> };
    chip.into_any()
}

/// A status writes its name beside its tile; a label already shows it in its chip.
fn value_name_of(value: &PropertyValue, kind: &'static str) -> AnyView {
    if is_status(kind) {
        let name = value.name.to_string();
        let shown = view! {
            <span class="min-w-0 flex-1 truncate text-[13px] font-medium">{name}</span>
        };
        return shown.into_any();
    }
    view! { <span class="flex-1"></span> }.into_any()
}

/// A row of a property list, opening into its place and closing when it leaves.
#[component]
fn ValueRow(
    value: PropertyValue,
    kind: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let tile = value_tile_of(&value, kind);
    let name = value_name_of(&value, kind);
    let count = task_count_label(value.task_count);
    view! {
        <li class="overflow-hidden" style=move || presence.style() node_ref=presence.node()>
            <div class="flex h-12 items-center gap-3 px-4">
                {tile}
                {name}
                <span class="text-muted-foreground text-xs tabular-nums">{count}</span>
            </div>
        </li>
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

/// The values of a property, then a form that adds one at the end of the list.
#[component]
fn PropertyList(
    kind: &'static str,
    #[prop(into)] values: Signal<Vec<PropertyValue>>,
    #[prop(into)] on_add: Callback<String>,
) -> impl IntoView {
    let is_adding = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let error = RwSignal::new(None::<String>);
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || row_variants_of(should_reduce_motion.get()));
    let error_id = StoredValue::new(use_id());
    let has_error = Signal::derive(move || error.with(Option::is_some));
    let described_by = Signal::derive(move || {
        let id = error_id.get_value();
        described_by_of(has_error.get(), &id)
    });
    let is_invalid = move || has_error.get().to_string();
    let list = use_presence_list(values, value_key_of, PresenceMode::Sync);
    let placeholder = StoredValue::new(format!("Name of the {kind}"));
    let field_label = StoredValue::new(format!("Name of the new {kind}"));
    let add_label = StoredValue::new(format!("Add {kind}"));
    let field = NodeRef::<html::Input>::new();
    // The field takes the focus once the form is in the page, as React's `autoFocus`.
    Effect::new(move |_| {
        let Some(input) = field.get() else {
            return;
        };
        let _ = input.focus();
    });
    let start_adding = move |_: ev::MouseEvent| {
        draft.set(String::new());
        error.set(None);
        is_adding.set(true);
    };
    let stop_adding = move || {
        is_adding.set(false);
        error.set(None);
    };
    let change_draft = move |next: String| {
        draft.set(next);
        error.set(None);
    };
    let handle_key_down = move |event: ev::KeyboardEvent| {
        if event.key() == ESCAPE_KEY {
            event.prevent_default();
            stop_adding();
        }
    };
    let add_value = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let name = draft.with_untracked(|text| text.trim().to_string());
        let problem = values.with_untracked(|current| add_problem_of(kind, &name, current));
        if let Some(problem) = problem {
            error.set(Some(problem));
            return;
        }
        on_add.run(name);
        draft.set(String::new());
    };
    view! {
        <div class="flex flex-col gap-2">
            <ul class=SETTINGS_SURFACE>
                <For each=move || list.rows() key=|row| row.key.clone() let:row>
                    <ValueRow value=row.item kind=kind presence=row.presence motion=motion />
                </For>
            </ul>
            <Show when=move || is_adding.get()>
                <form on:submit=add_value class="flex flex-col gap-1.5">
                    <div class="flex items-center gap-2">
                        <Input
                            node_ref=field
                            value=draft
                            on_value_change=change_draft
                            aria_describedby=described_by
                            attr:placeholder=placeholder.get_value()
                            attr:aria-label=field_label.get_value()
                            attr:aria-invalid=is_invalid
                            on:keydown=handle_key_down
                        />
                        <Button
                            r#type="button"
                            variant=ButtonVariant::Ghost
                            on_click=move |_: ev::MouseEvent| stop_adding()
                        >
                            "Done"
                        </Button>
                        <Button r#type="submit">"Add"</Button>
                    </div>
                    <Show when=move || has_error.get()>
                        <p id=error_id.get_value() class="text-destructive-ink text-xs">
                            {move || error.get()}
                        </p>
                    </Show>
                </form>
            </Show>
            <Show when=move || !is_adding.get()>
                <button type="button" on:click=start_adding class=ADD_BUTTON>
                    <PlusIcon class="size-4" />
                    {add_label.get_value()}
                </button>
            </Show>
        </div>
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
fn StatusesPage(settings: RwSignal<SettingsState>) -> impl IntoView {
    let statuses = field_of(settings, |state| state.statuses.clone());
    let add_status = move |name: String| {
        settings.update(|state| add_value_to(&mut state.statuses, name));
    };
    view! {
        <SettingsPage
            title="Statuses"
            line="The steps a task goes through, in the order of the board"
        >
            <PropertyList kind=STATUS_KIND values=statuses on_add=add_status />
        </SettingsPage>
    }
}

/// The labels of the tasks, with a way to add one.
#[component]
fn LabelsPage(settings: RwSignal<SettingsState>) -> impl IntoView {
    let labels = field_of(settings, |state| state.labels.clone());
    let add_label = move |name: String| {
        settings.update(|state| add_value_to(&mut state.labels, name));
    };
    view! {
        <SettingsPage title="Labels" line="Tags that group tasks across projects and statuses">
            <PropertyList kind=LABEL_KIND values=labels on_add=add_label />
        </SettingsPage>
    }
}

fn page_of(page_id: PageId, settings: RwSignal<SettingsState>) -> AnyView {
    match page_id {
        PageId::SettingsProfile => view! { <ProfilePage settings=settings /> }.into_any(),
        PageId::SettingsPreferences => view! { <PreferencesPage settings=settings /> }.into_any(),
        PageId::SettingsNotifications => {
            view! { <NotificationsPage settings=settings /> }.into_any()
        }
        PageId::SettingsTeamGeneral => view! { <TeamGeneralPage settings=settings /> }.into_any(),
        PageId::SettingsTeamMembers => view! { <TeamMembersPage settings=settings /> }.into_any(),
        PageId::SettingsStatuses => view! { <StatusesPage settings=settings /> }.into_any(),
        PageId::SettingsLabels => view! { <LabelsPage settings=settings /> }.into_any(),
        _ => ().into_any(),
    }
}

/// The settings page `page_id` names. It follows the page only, so a saved value keeps the
/// page and the state of its rows.
#[component]
pub fn SettingsView(
    #[prop(into)] page_id: Signal<PageId>,
    settings: RwSignal<SettingsState>,
) -> impl IntoView {
    move || page_of(page_id.get(), settings)
}
