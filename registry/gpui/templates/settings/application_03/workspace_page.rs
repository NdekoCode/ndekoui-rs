use std::collections::BTreeMap;

use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{Icon, SettingsIcon, TriangleAlertIcon, UsersIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::{html, page};

use crate::components::ui::company_mark::CompanyMark;

use super::danger_zone::DangerZone;
use super::data::{
    INVITE_POLICIES, ROLE_OPTIONS, TIME_ZONES, WORKSPACE_FACTS, WORKSPACE_HOST, WORKSPACE_ID,
    WorkspaceField, WorkspaceSectionId, WorkspaceValues, workspace_field_section_of,
    workspace_section_keys_of,
};
use super::role_choice::RoleChoice;
use super::settings_kit::{
    NavItem, SectionPanel, SelectRow, SettingsDraft, SettingsPage, SettingsRow, SettingsSection,
    SwitchRow, TextRow, UnsavedBar, has_change_in, section_tabs, settings_surface_base_look,
    use_settings_draft,
};

type WorkspaceErrors = BTreeMap<WorkspaceField, String>;

struct Section {
    id: WorkspaceSectionId,
    label: &'static str,
    icon: Icon,
}

const SECTIONS: [Section; 3] = [
    Section {
        id: "general",
        label: "General",
        icon: SettingsIcon,
    },
    Section {
        id: "members",
        label: "Members",
        icon: UsersIcon,
    },
    Section {
        id: "danger",
        label: "Danger zone",
        icon: TriangleAlertIcon,
    },
];

const FIELD_ORDER: [WorkspaceField; 3] = ["name", "slug", "allowedDomain"];

fn is_slug_character(character: char) -> bool {
    let is_lowercase = character.is_ascii_lowercase();
    let is_digit = character.is_ascii_digit();
    is_lowercase || is_digit
}

fn is_domain_character(character: char) -> bool {
    let is_slug_part = is_slug_character(character);
    let is_hyphen = character == '-';
    is_slug_part || is_hyphen
}

fn is_slug_word(word: &str) -> bool {
    let is_empty = word.is_empty();
    if is_empty {
        return false;
    }
    word.chars().all(is_slug_character)
}

fn is_domain_label(label: &str) -> bool {
    let is_empty = label.is_empty();
    if is_empty {
        return false;
    }
    label.chars().all(is_domain_character)
}

fn slug_matches(slug: &str) -> bool {
    slug.split('-').all(is_slug_word)
}

fn domain_matches(domain: &str) -> bool {
    let has_dot = domain.contains('.');
    if !has_dot {
        return false;
    }
    domain.split('.').all(is_domain_label)
}

fn errors_of(values: &WorkspaceValues) -> WorkspaceErrors {
    let mut errors = WorkspaceErrors::new();
    let name = values.name.trim();
    let domain = values.allowed_domain.trim();
    let has_domain = !domain.is_empty();
    let is_slug_valid = slug_matches(&values.slug);
    let is_domain_valid = domain_matches(domain);
    let is_domain_malformed = has_domain && !is_domain_valid;
    if name.is_empty() {
        errors.insert("name", "Give the workspace a name".to_string());
    }
    if !is_slug_valid {
        let message = "Use lowercase letters and digits, joined by single hyphens";
        errors.insert("slug", message.to_string());
    }
    if is_domain_malformed {
        let message = "Enter a domain like lattice.example, without the @";
        errors.insert("allowedDomain", message.to_string());
    }
    errors
}

fn first_error_field_of(errors: &WorkspaceErrors) -> Option<WorkspaceField> {
    let field = FIELD_ORDER
        .iter()
        .find(|candidate| errors.contains_key(*candidate));
    field.copied()
}

fn without_error(errors: &WorkspaceErrors, field: WorkspaceField) -> Option<WorkspaceErrors> {
    let has_error = errors.contains_key(field);
    if !has_error {
        return None;
    }
    let mut next = errors.clone();
    next.remove(field);
    Some(next)
}

fn fix_message_of(errors: &WorkspaceErrors) -> Option<String> {
    let count = errors.len();
    if count == 0 {
        return None;
    }
    if count == 1 {
        return Some("Fix 1 field to save".to_string());
    }
    Some(format!("Fix {count} fields to save"))
}

fn slug_line_of(slug: &str) -> String {
    let address = format!("{WORKSPACE_HOST}{slug}");
    format!("{address}, old links redirect for 30 days")
}

fn domain_line_of(domain: &str) -> String {
    let trimmed = domain.trim();
    if trimmed.is_empty() {
        return "Empty: people join only with an invitation".to_string();
    }
    format!("Anyone with an @{trimmed} address can join")
}

fn field_id_of(field: WorkspaceField) -> String {
    format!("workspace-{field}")
}

fn focus_field(field: WorkspaceField) {
    page::focus_id(&field_id_of(field));
}

struct WorkspaceTile {
    key: Key,
}

component!(WorkspaceTile);

impl WorkspaceTile {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for WorkspaceTile {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        CompanyMark::new()
            .look(Look::new().size_10().rounded(theme().radius_lg))
            .seed(WORKSPACE_ID)
    }
}

fn nav_item_of(section: &Section, changed_keys: &[&'static str]) -> NavItem {
    let keys = workspace_section_keys_of(section.id);
    let has_changes = has_change_in(changed_keys, keys);
    NavItem {
        id: section.id,
        label: section.label,
        icon: section.icon,
        has_changes,
    }
}

fn change_field(
    settings: SettingsDraft<WorkspaceValues>,
    shown_errors: Signal<WorkspaceErrors>,
    field: WorkspaceField,
    edit: impl FnOnce(&mut WorkspaceValues),
) {
    settings.change(edit);
    let next = without_error(&shown_errors.peek(), field);
    if let Some(next) = next {
        shown_errors.set(next);
    }
}

fn shown_error_of(errors: &WorkspaceErrors, field: WorkspaceField) -> Option<String> {
    let error = errors.get(field);
    error.cloned()
}

fn page_line_of(saved_name: &str) -> String {
    let members = WORKSPACE_FACTS.members;
    format!(
        "The name, the address and who can join {saved_name}. Changes here apply to all {members} members."
    )
}

pub struct WorkspacePage {
    key: Key,
    values: WorkspaceValues,
    on_saved: EventHandler<WorkspaceValues>,
}

component!(WorkspacePage);

#[allow(dead_code)]
impl WorkspacePage {
    #[track_caller]
    pub fn new(values: WorkspaceValues) -> Self {
        Self {
            key: Key::here(),
            values,
            on_saved: Callback::new(|_| {}),
        }
    }

    pub fn on_saved(mut self, on_saved: impl Fn(WorkspaceValues) + 'static) -> Self {
        self.on_saved = Callback::new(on_saved);
        self
    }
}

impl RenderOnce for WorkspacePage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            values, on_saved, ..
        } = self;

        let settings = use_settings_draft(window, cx, values, on_saved);
        let section = use_signal(window, cx, || SECTIONS[0].id);
        let has_switched = use_signal(window, cx, || false);
        let shown_errors = use_signal(window, cx, WorkspaceErrors::new);
        let role_heading_id = use_id(window, cx);
        let errors = shown_errors.read().clone();
        let saved_name = settings.with_saved(|saved| saved.name.clone());
        let page_line = page_line_of(&saved_name);
        let fix_message = fix_message_of(&errors);
        let changed_keys = settings.changed_keys();
        let draft = settings.with_draft(WorkspaceValues::clone);
        let slug_line = slug_line_of(&draft.slug);
        let domain_line = domain_line_of(&draft.allowed_domain);
        let nav_items: Vec<NavItem> = SECTIONS
            .iter()
            .map(|section| nav_item_of(section, &changed_keys))
            .collect();
        let open_section = {
            let has_switched = has_switched.clone();
            let section = section.clone();
            move |next_section: WorkspaceSectionId| {
                section.set(next_section);
                has_switched.set(true);
            }
        };
        let save = {
            let open_section = open_section.clone();
            let section = section.clone();
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |()| {
                let errors = settings.with_draft(errors_of);
                let first_field = first_error_field_of(&errors);
                shown_errors.set(errors);
                let Some(first_field) = first_field else {
                    settings.save();
                    return;
                };
                let field_section = workspace_field_section_of(first_field);
                if field_section != *section.peek() {
                    open_section(field_section);
                }
                focus_field(first_field);
            }
        };
        let discard = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |()| {
                settings.discard();
                shown_errors.set(WorkspaceErrors::new());
            }
        };
        let change_name = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |name: String| {
                change_field(settings, shown_errors, "name", move |draft| {
                    draft.name = name
                });
            }
        };
        let change_slug = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |slug: String| {
                let lowered = slug.to_lowercase();
                change_field(settings, shown_errors, "slug", move |draft| {
                    draft.slug = lowered
                });
            }
        };
        let change_time_zone = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |time_zone: &'static str| {
                change_field(settings, shown_errors, "timeZone", move |draft| {
                    draft.time_zone = time_zone;
                });
            }
        };
        let change_role = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |role: &'static str| {
                change_field(settings, shown_errors, "defaultRole", move |draft| {
                    draft.default_role = role;
                });
            }
        };
        let change_invite_policy = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |policy: &'static str| {
                change_field(settings, shown_errors, "invitePolicy", move |draft| {
                    draft.invite_policy = policy;
                });
            }
        };
        let change_approve_joins = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |checked: bool| {
                change_field(settings, shown_errors, "approveJoins", move |draft| {
                    draft.approve_joins = checked;
                });
            }
        };
        let change_domain = {
            let settings = settings.clone();
            move |domain: String| {
                let lowered = domain.to_lowercase();
                change_field(settings, shown_errors, "allowedDomain", move |draft| {
                    draft.allowed_domain = lowered;
                });
            }
        };
        let animates_in = has_switched();
        let role_choice_labelled_by = role_heading_id.clone();
        let bar = UnsavedBar::new(settings.status())
            .is_shown(settings.is_bar_shown())
            .change_count(changed_keys.len())
            .when_some(fix_message, |parent, message| parent.message(message))
            .on_discard(discard)
            .on_save(save)
            .into_any_element();
        let panels = Roots::new()
            .child(
                SectionPanel::new()
                    .value("general")
                    .animates_in(animates_in)
                    .content({
                        let draft = draft.clone();
                        let errors = errors.clone();
                        move || {
                            SettingsSection::new()
                                .title("General")
                                .line(
                                    "How the workspace shows in the sidebar, links and emails",
                                )
                                .child(
                                    SettingsRow::new()
                                        .label("Workspace tile")
                                        .line(
                                            "No logo yet, so the tile shows the first letter of the name"
                                                .into_any_element(),
                                        )
                                        .child(WorkspaceTile::new()),
                                )
                                .child(
                                    TextRow::new()
                                        .input_id(field_id_of("name"))
                                        .label("Name")
                                        .line("Shown in the sidebar and in invitations")
                                        .value(draft.name.clone())
                                        .when_some(
                                            shown_error_of(&errors, "name"),
                                            |parent, error| parent.error(error),
                                        )
                                        .auto_complete("organization")
                                        .max_length(48)
                                        .on_value_change(change_name.clone()),
                                )
                                .child(
                                    TextRow::new()
                                        .input_id(field_id_of("slug"))
                                        .label("Address")
                                        .line(slug_line.clone())
                                        .value(draft.slug.clone())
                                        .when_some(
                                            shown_error_of(&errors, "slug"),
                                            |parent, error| parent.error(error),
                                        )
                                        .auto_complete("off")
                                        .max_length(40)
                                        .on_value_change(change_slug.clone()),
                                )
                                .child(
                                    SelectRow::new(TIME_ZONES)
                                        .label("Time zone")
                                        .line(
                                            "Days in reports and timesheets close at midnight here",
                                        )
                                        .value(draft.time_zone)
                                        .on_value_change(change_time_zone.clone()),
                                )
                        }
                    }),
            )
            .child(
                SectionPanel::new()
                    .value("members")
                    .animates_in(animates_in)
                    .content(move || {
                        Roots::new()
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_3())
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_0p5())
                                            .child(
                                                html::tag()
                                                    .look(
                                                        Look::new()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .id(role_heading_id.clone())
                                                    .child("Default role for new members"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(
                                                        "Given to everyone who joins from now on; people already in keep their role",
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(settings_surface_base_look())
                                            .child(
                                                RoleChoice::new(ROLE_OPTIONS)
                                                    .labelled_by(role_choice_labelled_by.clone())
                                                    .value(draft.default_role)
                                                    .on_value_change(change_role.clone()),
                                            ),
                                    ),
                            )
                            .child(
                                SettingsSection::new()
                                    .title("Joining")
                                    .line("Invitations and the people who can send them")
                                    .child(
                                        SelectRow::new(INVITE_POLICIES)
                                            .label("Who can invite")
                                            .line("Invitations last 7 days")
                                            .value(draft.invite_policy)
                                            .on_value_change(change_invite_policy.clone()),
                                    )
                                    .child(
                                        SwitchRow::new()
                                            .label("Approve new members")
                                            .line(
                                                "People who join with a link wait until an admin lets them in"
                                                    .into_any_element(),
                                            )
                                            .checked(draft.approve_joins)
                                            .on_checked_change(change_approve_joins.clone()),
                                    )
                                    .child(
                                        TextRow::new()
                                            .input_id(field_id_of("allowedDomain"))
                                            .label("Allowed email domain")
                                            .line(domain_line.clone())
                                            .placeholder("company.com")
                                            .value(draft.allowed_domain.clone())
                                            .when_some(
                                                shown_error_of(&errors, "allowedDomain"),
                                                |parent, error| parent.error(error),
                                            )
                                            .auto_complete("off")
                                            .max_length(64)
                                            .on_value_change(change_domain.clone()),
                                    ),
                            )
                    }),
            )
            .child(
                SectionPanel::new()
                    .value("danger")
                    .animates_in(animates_in)
                    .content(move || {
                        SettingsSection::new()
                            .title("Danger zone")
                            .line("These apply at once and do not wait for Save")
                            .child(DangerZone::new().workspace_name(saved_name.clone()))
                    }),
            )
            .into_any_element();
        let tabs = section_tabs(
            "Workspace sections",
            &nav_items,
            section(),
            open_section,
            panels,
        );
        SettingsPage::new()
            .title("Workspace")
            .line(page_line)
            .bar(bar)
            .child(tabs)
    }
}
