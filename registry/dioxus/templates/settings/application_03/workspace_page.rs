use std::collections::BTreeMap;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{Icon, SettingsIcon, TriangleAlertIcon, UsersIcon};
use ndekoui_dioxus::use_id;

use crate::components::ui::company_mark::CompanyMark;

use super::danger_zone::DangerZone;
use super::data::{
    INVITE_POLICIES, ROLE_OPTIONS, TIME_ZONES, WORKSPACE_FACTS, WORKSPACE_HOST, WORKSPACE_ID,
    WorkspaceField, WorkspaceSectionId, WorkspaceValues, workspace_field_section_of,
    workspace_section_keys_of,
};
use super::role_choice::RoleChoice;
use super::settings_kit::{
    NavItem, SETTINGS_SURFACE_BASE, SectionPanel, SelectRow, SettingsDraft, SettingsPage,
    SettingsRow, SettingsSection, SwitchRow, TextRow, UnsavedBar, has_change_in, section_tabs,
    use_settings_draft,
};

/// The message of each field that holds an error, by the field's name.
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

/// Focuses the field whose id is sent, once the page has drawn the section that holds it.
const FOCUS_FIELD: &str = r#"
const id = await dioxus.recv();
requestAnimationFrame(() => {
  document.getElementById(id)?.focus();
});
"#;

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

/// Lowercase letters and digits, joined by single hyphens: `^[a-z0-9]+(-[a-z0-9]+)*$`.
fn slug_matches(slug: &str) -> bool {
    slug.split('-').all(is_slug_word)
}

/// Two or more labels of letters, digits and hyphens, joined by dots:
/// `^[a-z0-9-]+(\.[a-z0-9-]+)+$`.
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

/// The errors without `field`'s, or `None` when it had none.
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
    let script = document::eval(FOCUS_FIELD);
    let _ = script.send(field_id_of(field));
}

/// The workspace has no logo of its own yet, so it wears a mark drawn from its id: renaming it
/// keeps the mark.
#[component]
fn WorkspaceTile() -> Element {
    rsx! {
        CompanyMark { seed: WORKSPACE_ID, class: "size-10 rounded-lg" }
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

/// Edits one value and drops the error it showed.
fn change_field(
    settings: SettingsDraft<WorkspaceValues>,
    mut shown_errors: Signal<WorkspaceErrors>,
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

/// Workspace settings in three sections: the name and address, who joins and with which role,
/// and the danger zone. Edits wait in a draft that a bar saves or discards; saving with an
/// invalid field opens its section and focuses it. It starts from `values`, as last saved, and
/// hands each save to `on_saved`.
#[component]
pub fn WorkspacePage(values: WorkspaceValues, on_saved: EventHandler<WorkspaceValues>) -> Element {
    let settings = use_settings_draft(values, on_saved);
    let mut section = use_signal(|| SECTIONS[0].id);
    let mut has_switched = use_signal(|| false);
    let mut shown_errors = use_signal(WorkspaceErrors::new);
    let role_heading_id = use_id();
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
    let mut open_section = move |next_section: WorkspaceSectionId| {
        section.set(next_section);
        has_switched.set(true);
    };
    let save = move |()| {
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
    };
    let discard = move |()| {
        settings.discard();
        shown_errors.set(WorkspaceErrors::new());
    };
    let change_name = move |name: String| {
        change_field(settings, shown_errors, "name", move |draft| {
            draft.name = name
        });
    };
    let change_slug = move |slug: String| {
        let lowered = slug.to_lowercase();
        change_field(settings, shown_errors, "slug", move |draft| {
            draft.slug = lowered
        });
    };
    let change_time_zone = move |time_zone: &'static str| {
        change_field(settings, shown_errors, "timeZone", move |draft| {
            draft.time_zone = time_zone;
        });
    };
    let change_role = move |role: &'static str| {
        change_field(settings, shown_errors, "defaultRole", move |draft| {
            draft.default_role = role;
        });
    };
    let change_invite_policy = move |policy: &'static str| {
        change_field(settings, shown_errors, "invitePolicy", move |draft| {
            draft.invite_policy = policy;
        });
    };
    let change_approve_joins = move |checked: bool| {
        change_field(settings, shown_errors, "approveJoins", move |draft| {
            draft.approve_joins = checked;
        });
    };
    let change_domain = move |domain: String| {
        let lowered = domain.to_lowercase();
        change_field(settings, shown_errors, "allowedDomain", move |draft| {
            draft.allowed_domain = lowered;
        });
    };
    let animates_in = has_switched();
    let role_labelled_by = role_heading_id.clone();
    let role_choice_labelled_by = role_heading_id.clone();
    let bar = rsx! {
        UnsavedBar {
            is_shown: settings.is_bar_shown(),
            status: settings.status(),
            change_count: changed_keys.len(),
            message: fix_message,
            on_discard: discard,
            on_save: save,
        }
    };
    let panels = rsx! {
        SectionPanel { value: "general", animates_in,
            SettingsSection {
                title: "General",
                line: "How the workspace shows in the sidebar, links and emails",
                SettingsRow {
                    label: "Workspace tile",
                    line: rsx! { "No logo yet, so the tile shows the first letter of the name" },
                    WorkspaceTile {}
                }
                TextRow {
                    input_id: field_id_of("name"),
                    label: "Name",
                    line: "Shown in the sidebar and in invitations",
                    value: draft.name.clone(),
                    error: shown_error_of(&errors, "name"),
                    auto_complete: "organization",
                    max_length: 48,
                    on_value_change: change_name,
                }
                TextRow {
                    input_id: field_id_of("slug"),
                    label: "Address",
                    line: slug_line,
                    value: draft.slug.clone(),
                    error: shown_error_of(&errors, "slug"),
                    auto_complete: "off",
                    max_length: 40,
                    on_value_change: change_slug,
                }
                SelectRow {
                    label: "Time zone",
                    line: "Days in reports and timesheets close at midnight here",
                    value: draft.time_zone,
                    options: TIME_ZONES,
                    on_value_change: change_time_zone,
                }
            }
        }
        SectionPanel { value: "members", animates_in,
            section {
                aria_labelledby: role_labelled_by,
                class: "flex flex-col gap-3",
                div { class: "flex flex-col gap-0.5",
                    h2 { id: role_heading_id, class: "text-sm font-medium",
                        "Default role for new members"
                    }
                    p { class: "text-muted-foreground text-xs",
                        "Given to everyone who joins from now on; people already in keep their role"
                    }
                }
                div { class: SETTINGS_SURFACE_BASE,
                    RoleChoice {
                        labelled_by: role_choice_labelled_by,
                        options: ROLE_OPTIONS,
                        value: draft.default_role,
                        on_value_change: change_role,
                    }
                }
            }
            SettingsSection {
                title: "Joining",
                line: "Invitations and the people who can send them",
                SelectRow {
                    label: "Who can invite",
                    line: "Invitations last 7 days",
                    value: draft.invite_policy,
                    options: INVITE_POLICIES,
                    on_value_change: change_invite_policy,
                }
                SwitchRow {
                    label: "Approve new members",
                    line: rsx! { "People who join with a link wait until an admin lets them in" },
                    checked: draft.approve_joins,
                    on_checked_change: change_approve_joins,
                }
                TextRow {
                    input_id: field_id_of("allowedDomain"),
                    label: "Allowed email domain",
                    line: domain_line,
                    placeholder: "company.com",
                    value: draft.allowed_domain.clone(),
                    error: shown_error_of(&errors, "allowedDomain"),
                    auto_complete: "off",
                    max_length: 64,
                    on_value_change: change_domain,
                }
            }
        }
        SectionPanel { value: "danger", animates_in,
            SettingsSection {
                title: "Danger zone",
                line: "These apply at once and do not wait for Save",
                DangerZone { workspace_name: saved_name }
            }
        }
    };
    let tabs = section_tabs(
        "Workspace sections",
        &nav_items,
        section(),
        open_section,
        panels,
    );
    rsx! {
        SettingsPage { title: "Workspace", line: page_line, bar, {tabs} }
    }
}
