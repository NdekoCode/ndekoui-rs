use std::borrow::Cow;
use std::collections::BTreeMap;

use gpui::{ClickEvent, Empty, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{CircleIcon, PlusIcon};
use ndekoui_gpui::motion::{
    CubicBezier, Length, PresenceMode, PresenceMotion, PresenceRow, Target, Transition,
    use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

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
    ChoiceCards, DangerRow, InlineTextRow, SelectRow, SettingsPage, SettingsSection, SwitchRow,
    focus_mounted, select_labels_of, settings_surface_look,
};
use super::sidebar_parts::PersonAvatar;

#[derive(Clone)]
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

fn add_button_look() -> Look {
    Look::new()
        .hairline_border()
        .text_color(theme().muted_foreground)
        .border_color(theme().foreground.opacity(0.2))
        .flex()
        .h_11()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .border_dashed()
        .px_4()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.text_color(theme().foreground)
                .border_color(theme().foreground.opacity(0.35))
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn status_tile_look() -> Look {
    Look::new()
        .using(|look, vars| look.chip_3d(vars.color_or("chip", vars.current())))
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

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

fn has_inner_dot(domain: &str) -> bool {
    let mut characters = domain.chars();
    characters.next();
    characters.next_back();
    let inner = characters.as_str();
    inner.contains('.')
}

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

struct ProfilePage {
    key: Key,
    settings: Signal<SettingsState>,
}

component!(ProfilePage);

impl ProfilePage {
    #[track_caller]
    pub fn new(settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            settings,
        }
    }
}

impl RenderOnce for ProfilePage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { settings, .. } = self;

        let full_name = settings.read().full_name.clone();
        let job_title = settings.read().title.clone();
        let email = settings.read().email.clone();
        let time_zone = settings.read().time_zone;
        let dialog_title = format!("Delete the account of {full_name}?");
        let object_name = full_name.clone();
        SettingsPage::new()
            .title("Profile")
            .line("How your teammates see you across Lattice Studio")
            .child(
                SettingsSection::new()
                    .title("Identity")
                    .child(
                        InlineTextRow::new(validate_name)
                            .label("Full name")
                            .line("Shown on tasks, comments and timesheets")
                            .value(full_name)
                            .on_save({
                                let settings = settings.clone();
                                move |next: String| settings.write().full_name = next
                            }),
                    )
                    .child(
                        InlineTextRow::new(validate_name)
                            .label("Title")
                            .line("A few words under your name in member lists")
                            .value(job_title)
                            .on_save({
                                let settings = settings.clone();
                                move |next: String| settings.write().title = next
                            }),
                    )
                    .child(
                        InlineTextRow::new(validate_email)
                            .label("E-mail")
                            .line("Where invitations and summaries are sent")
                            .value(email)
                            .input_type("email")
                            .on_save({
                                let settings = settings.clone();
                                move |next: String| settings.write().email = next
                            }),
                    ),
            )
            .child(
                SettingsSection::new()
                    .title("Region")
                    .child(
                        SelectRow::new(TIME_ZONES)
                            .label("Time zone")
                            .line("Days and timesheets start at midnight here")
                            .value(time_zone)
                            .on_value_change(move |next: &'static str| {
                                settings.write().time_zone = next;
                            }),
                    ),
            )
            .child(
                SettingsSection::new()
                    .title("Danger zone")
                    .child(
                        DangerRow::new(ACCOUNT_CONSEQUENCES)
                            .label("Delete account")
                            .line(
                                "Removes your profile, your time entries and your access to every workspace",
                            )
                            .dialog_title(dialog_title)
                            .action_label("Delete account")
                            .object_name(object_name)
                            .scheduled_line(
                                "Deletion scheduled: your account closes in 14 days unless you cancel",
                            ),
                    ),
            )
    }
}

struct PreferencesPage {
    key: Key,
    settings: Signal<SettingsState>,
}

component!(PreferencesPage);

impl PreferencesPage {
    #[track_caller]
    pub fn new(settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            settings,
        }
    }
}

impl RenderOnce for PreferencesPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { settings, .. } = self;

        let week_start = settings.read().week_start;
        let remind_to_track = settings.read().remind_to_track;
        let stop_when_idle = settings.read().stop_when_idle;
        let show_seconds = settings.read().show_seconds;
        SettingsPage::new()
            .title("Preferences")
            .line("Choices that only change the app for you")
            .child(
                SettingsSection::new().title("Calendar").child(
                    SelectRow::new(WEEK_STARTS)
                        .label("Start of the week")
                        .line("Used by timesheets, cycles and date pickers")
                        .value(week_start)
                        .on_value_change({
                            let settings = settings.clone();
                            move |next: &'static str| settings.write().week_start = next
                        }),
                ),
            )
            .child(
                SettingsSection::new()
                    .title("Time tracking")
                    .child(
                        SwitchRow::new()
                            .label("Remind me to track time")
                            .line("A notice when you open a task in progress without a timer")
                            .checked(remind_to_track)
                            .on_checked_change({
                                let settings = settings.clone();
                                move |next: bool| settings.write().remind_to_track = next
                            }),
                    )
                    .child(
                        SwitchRow::new()
                            .label("Pause the timer when I am idle")
                            .line("After 10 minutes without keyboard or pointer activity")
                            .checked(stop_when_idle)
                            .on_checked_change({
                                let settings = settings.clone();
                                move |next: bool| settings.write().stop_when_idle = next
                            }),
                    )
                    .child(
                        SwitchRow::new()
                            .label("Show seconds")
                            .line("In the timer of the top bar and on task cards")
                            .checked(show_seconds)
                            .on_checked_change(move |next: bool| {
                                settings.write().show_seconds = next;
                            }),
                    ),
            )
    }
}

struct NotificationsPage {
    key: Key,
    settings: Signal<SettingsState>,
}

component!(NotificationsPage);

impl NotificationsPage {
    #[track_caller]
    pub fn new(settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            settings,
        }
    }
}

impl RenderOnce for NotificationsPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { settings, .. } = self;

        let email = settings.read().email.clone();
        let email_line = format!("Sent to {email}.");
        let mail_assignments = settings.read().mail_assignments;
        let mail_mentions = settings.read().mail_mentions;
        let mail_weekly_summary = settings.read().mail_weekly_summary;
        let app_comments = settings.read().app_comments;
        let app_status_changes = settings.read().app_status_changes;
        SettingsPage::new()
            .title("Notifications")
            .line("What reaches your inbox and your e-mail")
            .child(
                SettingsSection::new()
                    .title("E-mail")
                    .line(email_line)
                    .child(
                        SwitchRow::new()
                            .label("Assignments")
                            .line("When someone assigns you a task")
                            .checked(mail_assignments)
                            .on_checked_change({
                                let settings = settings.clone();
                                move |next: bool| settings.write().mail_assignments = next
                            }),
                    )
                    .child(
                        SwitchRow::new()
                            .label("Mentions")
                            .line("When someone writes your name in a comment")
                            .checked(mail_mentions)
                            .on_checked_change({
                                let settings = settings.clone();
                                move |next: bool| settings.write().mail_mentions = next
                            }),
                    )
                    .child(
                        SwitchRow::new()
                            .label("Weekly summary")
                            .line("Your hours and finished tasks, every Monday morning")
                            .checked(mail_weekly_summary)
                            .on_checked_change({
                                let settings = settings.clone();
                                move |next: bool| {
                                    settings.write().mail_weekly_summary = next;
                                }
                            }),
                    ),
            )
            .child(
                SettingsSection::new()
                    .title("Inbox")
                    .child(
                        SwitchRow::new()
                            .label("Comments on my tasks")
                            .line("Every new comment on a task you own")
                            .checked(app_comments)
                            .on_checked_change({
                                let settings = settings.clone();
                                move |next: bool| settings.write().app_comments = next
                            }),
                    )
                    .child(
                        SwitchRow::new()
                            .label("Status changes")
                            .line("When a task you follow moves to another status")
                            .checked(app_status_changes)
                            .on_checked_change(move |next: bool| {
                                settings.write().app_status_changes = next;
                            }),
                    ),
            )
    }
}

struct TeamGeneralPage {
    key: Key,
    settings: Signal<SettingsState>,
}

component!(TeamGeneralPage);

impl TeamGeneralPage {
    #[track_caller]
    pub fn new(settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            settings,
        }
    }
}

impl RenderOnce for TeamGeneralPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { settings, .. } = self;

        let team_name = settings.read().team_name.clone();
        let team_key = settings.read().team_key.clone();
        let visibility = settings.read().visibility;
        let page_line = format!("The name, the key and the visibility of the {team_name} team");
        let dialog_title = format!("Delete the {team_name} team?");
        let object_name = team_name.clone();
        SettingsPage::new()
            .title("General")
            .line(page_line)
            .child(
                SettingsSection::new()
                    .title("Team")
                    .child(
                        InlineTextRow::new(validate_name)
                            .label("Name")
                            .line("Shown in the sidebar and in every switcher")
                            .value(team_name)
                            .on_save({
                                let settings = settings.clone();
                                move |next: String| settings.write().team_name = next
                            }),
                    )
                    .child(
                        InlineTextRow::new(validate_team_key)
                            .label("Key")
                            .line("The prefix of task numbers, such as LAT-142")
                            .value(team_key)
                            .on_save({
                                let settings = settings.clone();
                                move |next: String| settings.write().team_key = next
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Visibility"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Changes what people outside the team can see"),
                            ),
                    )
                    .child(
                        ChoiceCards::new(VISIBILITY_OPTIONS)
                            .label("Visibility")
                            .value(visibility)
                            .on_value_change(move |next: &'static str| {
                                settings.write().visibility = next;
                            }),
                    ),
            )
            .child(
                SettingsSection::new().title("Danger zone").child(
                    DangerRow::new(TEAM_CONSEQUENCES)
                        .label("Delete team")
                        .line("Removes the team, its board and its cycles for every member")
                        .dialog_title(dialog_title)
                        .action_label("Delete team")
                        .object_name(object_name)
                        .scheduled_line(
                            "Deletion scheduled: the team closes in 14 days unless you cancel",
                        ),
                ),
            )
    }
}

fn role_line_of(is_current_user: bool, title: &'static str) -> &'static str {
    if is_current_user {
        return "You cannot change your own role";
    }
    title
}

fn role_of(state: &SettingsState, person_id: &str) -> Option<String> {
    let role = state.roles.get(person_id)?;
    Some(role.to_string())
}

fn select_role_in(settings: Signal<SettingsState>, person_id: &'static str, next: Option<String>) {
    let Some(next) = next else {
        return;
    };
    let found = ROLE_OPTIONS.iter().find(|option| option.value == next);
    let Some(option) = found else {
        return;
    };
    settings.write().roles.insert(person_id, option.value);
}

struct MemberRow {
    key: Key,
    person: &'static Person,
    settings: Signal<SettingsState>,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(person: &'static Person, settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            person,
            settings,
        }
    }
}

impl RenderOnce for MemberRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            person, settings, ..
        } = self;

        let is_current_user = person.id == CURRENT_USER_ID;
        let role_line = role_line_of(is_current_user, person.role);
        let role = role_of(&settings.read(), person.id);
        let trigger_label = format!("Role of {}", person.name);
        div()
            .look(
                Look::new()
                    .flex()
                    .min_h(rems(3.5))
                    .items_center()
                    .gap_3()
                    .px_4()
                    .py_2p5(),
            )
            .child(PersonAvatar::new(person).look(Look::new().size_8()))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(div().look(Look::new().truncate()).child(person.name))
                            .when(is_current_user, |parent| {
                                parent.child(
                                    Badge::new()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .variant(BadgeVariant::Secondary)
                                        .child("You"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(role_line),
                    ),
            )
            .child(
                Select::new()
                    .items(select_labels_of(ROLE_OPTIONS))
                    .value(role)
                    .on_value_change(move |next: Option<String>| {
                        select_role_in(settings, person.id, next)
                    })
                    .disabled(is_current_user)
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().w(rems(7.0)))
                            .size(ControlSize::Sm)
                            .aria_label(trigger_label)
                            .child(SelectValue::new()),
                    )
                    .child(
                        SelectContent::new().children(ROLE_OPTIONS.iter().map(|option| {
                            SelectItem::new()
                                .key(option.value)
                                .value(option.value)
                                .child(option.label)
                        })),
                    ),
            )
    }
}

struct TeamMembersPage {
    key: Key,
    settings: Signal<SettingsState>,
}

component!(TeamMembersPage);

impl TeamMembersPage {
    #[track_caller]
    pub fn new(settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            settings,
        }
    }
}

impl RenderOnce for TeamMembersPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { settings, .. } = self;

        let section_title = format!("{} members", PEOPLE.len());
        SettingsPage::new()
            .title("Members")
            .line("Managers change the team’s settings and viewers read without editing")
            .child(
                SettingsSection::new().title(section_title).children(
                    PEOPLE
                        .iter()
                        .map(|person| MemberRow::new(person, settings).key(person.id)),
                ),
            )
    }
}

fn is_status(kind: &str) -> bool {
    kind == STATUS_KIND
}

fn value_tile_of(value: &PropertyValue, kind: &'static str) -> AnyElement {
    if is_status(kind) {
        let tile_style = Look::new().var("chip", css_color(value.color));
        return div()
            .look(cn([tile_style, status_tile_look()]))
            .child(
                CircleIcon::new()
                    .look(Look::new().size_3p5())
                    .stroke_width(2.25),
            )
            .into_any_element();
    }
    Chip::new()
        .color(css_color(value.color))
        .child(value.name.clone())
        .into_any_element()
}

struct ValueRow {
    key: Key,
    value: PropertyValue,
    kind: &'static str,
    presence: PresenceRow,
}

component!(ValueRow);

impl ValueRow {
    #[track_caller]
    pub fn new(value: PropertyValue, presence: PresenceRow) -> Self {
        Self {
            key: Key::here(),
            value,
            kind: "",
            presence,
        }
    }

    pub fn kind(mut self, kind: &'static str) -> Self {
        self.kind = kind;
        self
    }
}

impl RenderOnce for ValueRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            kind,
            presence,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = row_variants_of(should_reduce_motion());
        let presence = use_row_presence(window, cx, presence, motion);
        let is_status_kind = is_status(kind);
        let count = task_count_label(value.task_count);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().h_12().items_center().gap_3().px_4())
                    .child(value_tile_of(&value, kind))
                    .map(|parent| {
                        if is_status_kind {
                            return parent.child(
                                div()
                                    .look(
                                        Look::new()
                                            .min_w_0()
                                            .flex_1()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(value.name.clone()),
                            );
                        }
                        parent.child(div().look(Look::new().flex_1()))
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(count),
                    ),
            )
            .carried(presence)
    }
}

fn value_key_of(value: &PropertyValue) -> Cow<'static, str> {
    value.id.clone()
}

fn is_taken(values: &[PropertyValue], lower_name: &str) -> bool {
    let mut names = values.iter().map(|value| value.name.to_lowercase());
    names.any(|name| name == lower_name)
}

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

fn stop_adding(is_adding: Signal<bool>, error: Signal<Option<String>>) {
    is_adding.set(false);
    error.set(None);
}

fn stop_on_escape(event: KeyDownEvent, is_adding: Signal<bool>, error: Signal<Option<String>>) {
    if html::key_of(&event) != WebKey::Escape {
        return;
    }
    prevent_default();
    stop_adding(is_adding, error);
}

struct PropertyList {
    key: Key,
    kind: &'static str,
    values: Vec<PropertyValue>,
    on_add: EventHandler<String>,
}

component!(PropertyList);

impl PropertyList {
    #[track_caller]
    pub fn new(values: Vec<PropertyValue>) -> Self {
        Self {
            key: Key::here(),
            kind: "",
            values,
            on_add: Callback::new(|_| {}),
        }
    }

    pub fn kind(mut self, kind: &'static str) -> Self {
        self.kind = kind;
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(String) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }
}

impl RenderOnce for PropertyList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            kind,
            values,
            on_add,
            ..
        } = self;

        let is_adding = use_signal(window, cx, || false);
        let draft = use_signal(window, cx, String::new);
        let error = use_signal(window, cx, || None::<String>);
        let current_error = error();
        let has_error = current_error.is_some();
        let error_text = current_error.unwrap_or_default();
        let list = use_presence_list(window, cx, &values, value_key_of, PresenceMode::Sync);
        let rows = list.rows();
        let placeholder = format!("Name of the {kind}");
        let field_label = format!("Name of the new {kind}");
        let add_label = format!("Add {kind}");
        let start_adding = {
            let draft = draft.clone();
            let error = error.clone();
            let is_adding = is_adding.clone();
            move |_: ClickEvent| {
                draft.set(String::new());
                error.set(None);
                is_adding.set(true);
            }
        };
        let change_draft = {
            let draft = draft.clone();
            let error = error.clone();
            move |next: String| {
                draft.set(next);
                error.set(None);
            }
        };
        let add_value = {
            let draft = draft.clone();
            let error = error.clone();
            let kind = kind;
            move |_: FormEvent| {
                prevent_default();
                let name = draft.peek().trim().to_string();
                let problem = add_problem_of(kind, &name, &values);
                if let Some(problem) = problem {
                    error.set(Some(problem));
                    return;
                }
                on_add.call(name);
                draft.set(String::new());
            }
        };
        div()
            .look(Look::new().flex().flex_col().gap_2())
            .child(
                div()
                    .look(settings_surface_look())
                    .role(Role::List)
                    .children(rows.into_iter().map(|row| {
                        ValueRow::new(row.item, row.presence)
                            .key(row.key.to_string())
                            .kind(kind)
                    })),
            )
            .map(|parent| {
                if is_adding() {
                    return parent.child(control::form(
                        add_value,
                        div()
                            .look(Look::new().flex().flex_col().gap_1p5())
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        Input::new()
                                            .value(draft())
                                            .placeholder(placeholder)
                                            .aria_label(field_label)
                                            .aria_invalid(has_error)
                                            .on_value_change(change_draft)
                                            .on_key_down({
                                                let error = error.clone();
                                                let is_adding = is_adding.clone();
                                                move |event: KeyDownEvent| {
                                                    stop_on_escape(event, is_adding, error)
                                                }
                                            })
                                            .on_mounted(focus_mounted),
                                    )
                                    .child(
                                        Button::new()
                                            .r#type("button")
                                            .variant(ButtonVariant::Ghost)
                                            .on_click(move |_| stop_adding(is_adding, error))
                                            .child("Done"),
                                    )
                                    .child(Button::new().r#type("submit").child("Add")),
                            )
                            .when(has_error, |parent| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().destructive_ink)
                                                .text_xs()
                                                .line_height(rems(1.0)),
                                        )
                                        .child(error_text),
                                )
                            }),
                    ));
                }
                parent.child(
                    html::button()
                        .look(add_button_look())
                        .on_click(start_adding)
                        .child(PlusIcon::new().look(Look::new().size_4()))
                        .child(add_label),
                )
            })
    }
}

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

struct StatusesPage {
    key: Key,
    settings: Signal<SettingsState>,
}

component!(StatusesPage);

impl StatusesPage {
    #[track_caller]
    pub fn new(settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            settings,
        }
    }
}

impl RenderOnce for StatusesPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { settings, .. } = self;

        let statuses = settings.read().statuses.clone();
        SettingsPage::new()
            .title("Statuses")
            .line("The steps a task goes through, in the order of the board")
            .child(
                PropertyList::new(statuses.clone())
                    .kind(STATUS_KIND)
                    .on_add(move |name: String| add_value_to(&mut settings.write().statuses, name)),
            )
    }
}

struct LabelsPage {
    key: Key,
    settings: Signal<SettingsState>,
}

component!(LabelsPage);

impl LabelsPage {
    #[track_caller]
    pub fn new(settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            settings,
        }
    }
}

impl RenderOnce for LabelsPage {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { settings, .. } = self;

        let labels = settings.read().labels.clone();
        SettingsPage::new()
            .title("Labels")
            .line("Tags that group tasks across projects and statuses")
            .child(
                PropertyList::new(labels.clone())
                    .kind(LABEL_KIND)
                    .on_add(move |name: String| add_value_to(&mut settings.write().labels, name)),
            )
    }
}

pub struct SettingsView {
    key: Key,
    page_id: PageId,
    settings: Signal<SettingsState>,
}

component!(SettingsView);

#[allow(dead_code)]
impl SettingsView {
    #[track_caller]
    pub fn new(page_id: PageId, settings: Signal<SettingsState>) -> Self {
        Self {
            key: Key::here(),
            page_id,
            settings,
        }
    }
}

impl RenderOnce for SettingsView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            page_id, settings, ..
        } = self;

        match page_id {
            PageId::SettingsProfile => ProfilePage::new(settings).into_any_element(),
            PageId::SettingsPreferences => PreferencesPage::new(settings).into_any_element(),
            PageId::SettingsNotifications => NotificationsPage::new(settings).into_any_element(),
            PageId::SettingsTeamGeneral => TeamGeneralPage::new(settings).into_any_element(),
            PageId::SettingsTeamMembers => TeamMembersPage::new(settings).into_any_element(),
            PageId::SettingsStatuses => StatusesPage::new(settings).into_any_element(),
            PageId::SettingsLabels => LabelsPage::new(settings).into_any_element(),
            _ => Empty.into_any_element(),
        }
    }
}
