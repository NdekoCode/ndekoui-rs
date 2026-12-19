use std::collections::BTreeMap;

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{Icon, SettingsIcon, TriangleAlertIcon, UsersIcon};
use ndekoui_leptos::use_id;

use crate::components::ui::company_mark::CompanyMark;

use super::danger_zone::DangerZone;
use super::data::{
    INVITE_POLICIES, ROLE_OPTIONS, TIME_ZONES, WORKSPACE_FACTS, WORKSPACE_HOST, WORKSPACE_ID,
    WorkspaceField, WorkspaceSectionId, WorkspaceValues, workspace_field_section_of,
    workspace_section_keys_of,
};
use super::role_choice::RoleChoice;
use super::settings_kit::{
    NavItem, SETTINGS_SURFACE_BASE, SectionPanel, SectionTabs, SelectRow, SettingsDraft,
    SettingsPage, SettingsRow, SettingsSection, SwitchRow, TextRow, UnsavedBar, has_change_in,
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

fn focus_by_id(id: &str) {
    let Some(element) = document().get_element_by_id(id) else {
        return;
    };
    let Ok(field) = element.dyn_into::<HtmlElement>() else {
        return;
    };
    let _ = field.focus();
}

fn focus_field(field: WorkspaceField) {
    let field_id = field_id_of(field);
    request_animation_frame(move || focus_by_id(&field_id));
}

/// The workspace has no logo of its own yet, so it wears a mark drawn from its id: renaming it
/// keeps the mark.
#[component]
fn WorkspaceTile() -> impl IntoView {
    view! { <CompanyMark seed=WORKSPACE_ID class="size-10 rounded-lg" /> }
}

fn nav_item_of(section: &Section, settings: SettingsDraft<WorkspaceValues>) -> NavItem {
    let keys = workspace_section_keys_of(section.id);
    let has_changes = Signal::derive(move || {
        let changed_keys = settings.changed_keys();
        has_change_in(&changed_keys, keys)
    });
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
    shown_errors: RwSignal<WorkspaceErrors>,
    field: WorkspaceField,
    edit: impl FnOnce(&mut WorkspaceValues),
) {
    settings.change(edit);
    let next = shown_errors.with_untracked(|errors| without_error(errors, field));
    if let Some(next) = next {
        shown_errors.set(next);
    }
}

fn draft_text(
    settings: SettingsDraft<WorkspaceValues>,
    read: fn(&WorkspaceValues) -> String,
) -> Signal<String> {
    Signal::derive(move || settings.with_draft(read))
}

fn draft_choice(
    settings: SettingsDraft<WorkspaceValues>,
    read: fn(&WorkspaceValues) -> &'static str,
) -> Signal<&'static str> {
    Signal::derive(move || settings.with_draft(read))
}

fn shown_error_of(
    shown_errors: RwSignal<WorkspaceErrors>,
    field: WorkspaceField,
) -> Signal<Option<String>> {
    Signal::derive(move || shown_errors.with(|errors| errors.get(field).cloned()))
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
pub fn WorkspacePage(
    values: WorkspaceValues,
    on_saved: Callback<WorkspaceValues>,
) -> impl IntoView {
    let settings = use_settings_draft(values, on_saved);
    let section = RwSignal::new(SECTIONS[0].id);
    let has_switched = RwSignal::new(false);
    let shown_errors = RwSignal::new(WorkspaceErrors::new());
    let role_heading_id = use_id();
    let saved_name = Signal::derive(move || settings.with_saved(|saved| saved.name.clone()));
    let page_line = Signal::derive(move || saved_name.with(|name| page_line_of(name)));
    let fix_message = Signal::derive(move || shown_errors.with(fix_message_of));
    let slug_line = Signal::derive(move || settings.with_draft(|draft| slug_line_of(&draft.slug)));
    let domain_line =
        Signal::derive(move || settings.with_draft(|draft| domain_line_of(&draft.allowed_domain)));
    let nav_items: Vec<NavItem> = SECTIONS
        .iter()
        .map(|section| nav_item_of(section, settings))
        .collect();
    let open_section = move |next_section: WorkspaceSectionId| {
        section.set(next_section);
        has_switched.set(true);
    };
    let save = Callback::new(move |()| {
        let errors = settings.with_draft(errors_of);
        let first_field = first_error_field_of(&errors);
        shown_errors.set(errors);
        let Some(first_field) = first_field else {
            settings.save();
            return;
        };
        let field_section = workspace_field_section_of(first_field);
        if field_section != section.get_untracked() {
            open_section(field_section);
        }
        focus_field(first_field);
    });
    let discard = Callback::new(move |()| {
        settings.discard();
        shown_errors.set(WorkspaceErrors::new());
    });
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
    let is_bar_shown = Signal::derive(move || settings.is_bar_shown());
    let status = Signal::derive(move || settings.status());
    let change_count = Signal::derive(move || settings.changed_keys().len());
    let section_value = Signal::derive(move || section.get());
    let animates_in = Signal::derive(move || has_switched.get());
    let name = draft_text(settings, |draft| draft.name.clone());
    let slug = draft_text(settings, |draft| draft.slug.clone());
    let allowed_domain = draft_text(settings, |draft| draft.allowed_domain.clone());
    let time_zone = draft_choice(settings, |draft| draft.time_zone);
    let default_role = draft_choice(settings, |draft| draft.default_role);
    let invite_policy = draft_choice(settings, |draft| draft.invite_policy);
    let approve_joins = Signal::derive(move || settings.with_draft(|draft| draft.approve_joins));
    // Read three times by a panel that draws again on each visit.
    let role_heading = StoredValue::new(role_heading_id);
    let bar = move || {
        view! {
            <UnsavedBar
                is_shown=is_bar_shown
                status=status
                change_count=change_count
                message=fix_message
                on_discard=discard
                on_save=save
            />
        }
    };
    // Built lazily, inside the tabs, so each panel reads their context; as `AnyView`, so the
    // page's view type stays shallow enough to compile.
    let general_panel = move || {
        view! {
            <SectionPanel value="general" animates_in=animates_in>
                <SettingsSection
                    title="General"
                    line="How the workspace shows in the sidebar, links and emails"
                >
                    <SettingsRow
                        label="Workspace tile"
                        line=|| "No logo yet, so the tile shows the first letter of the name"
                    >
                        <WorkspaceTile />
                    </SettingsRow>
                    <TextRow
                        input_id=field_id_of("name")
                        label="Name"
                        line="Shown in the sidebar and in invitations"
                        value=name
                        error=shown_error_of(shown_errors, "name")
                        auto_complete="organization"
                        max_length=48
                        on_value_change=change_name
                    />
                    <TextRow
                        input_id=field_id_of("slug")
                        label="Address"
                        line=slug_line
                        value=slug
                        error=shown_error_of(shown_errors, "slug")
                        auto_complete="off"
                        max_length=40
                        on_value_change=change_slug
                    />
                    <SelectRow
                        label="Time zone"
                        line="Days in reports and timesheets close at midnight here"
                        value=time_zone
                        options=TIME_ZONES
                        on_value_change=change_time_zone
                    />
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    let members_panel = move || {
        view! {
            <SectionPanel value="members" animates_in=animates_in>
                <section
                    aria-labelledby=role_heading.get_value()
                    class="flex flex-col gap-3"
                >
                    <div class="flex flex-col gap-0.5">
                        <h2 id=role_heading.get_value() class="text-sm font-medium">
                            "Default role for new members"
                        </h2>
                        <p class="text-muted-foreground text-xs">
                            "Given to everyone who joins from now on; people already in keep their role"
                        </p>
                    </div>
                    <div class=SETTINGS_SURFACE_BASE>
                        <RoleChoice
                            labelled_by=role_heading.get_value()
                            options=ROLE_OPTIONS
                            value=default_role
                            on_value_change=change_role
                        />
                    </div>
                </section>
                <SettingsSection
                    title="Joining"
                    line="Invitations and the people who can send them"
                >
                    <SelectRow
                        label="Who can invite"
                        line="Invitations last 7 days"
                        value=invite_policy
                        options=INVITE_POLICIES
                        on_value_change=change_invite_policy
                    />
                    <SwitchRow
                        label="Approve new members"
                        line=|| "People who join with a link wait until an admin lets them in"
                        checked=approve_joins
                        on_checked_change=change_approve_joins
                    />
                    <TextRow
                        input_id=field_id_of("allowedDomain")
                        label="Allowed email domain"
                        line=domain_line
                        placeholder="company.com"
                        value=allowed_domain
                        error=shown_error_of(shown_errors, "allowedDomain")
                        auto_complete="off"
                        max_length=64
                        on_value_change=change_domain
                    />
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    let danger_panel = move || {
        view! {
            <SectionPanel value="danger" animates_in=animates_in>
                <SettingsSection
                    title="Danger zone"
                    line="These apply at once and do not wait for Save"
                >
                    <DangerZone workspace_name=saved_name />
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    view! {
        <SettingsPage
            title="Workspace"
            line=page_line
            bar=bar
        >
            <SectionTabs
                label="Workspace sections"
                items=nav_items
                value=section_value
                on_value_change=open_section
            >
                {general_panel}
                {members_panel}
                {danger_panel}
            </SectionTabs>
        </SettingsPage>
    }
}
