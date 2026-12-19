use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::HtmlElement;
use ndekoui_leptos::icons::{GlobeIcon, Icon, MailIcon, UserIcon};
use ndekoui_leptos::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_leptos::use_prefers_reduced_motion;

use super::data::{
    BIO_MAX_LENGTH, INITIAL_USERNAME, LANGUAGES, PROFILE_HOST, ProfileField, ProfileSectionId,
    ProfileValues, TIME_FORMATS, TIME_ZONES, WEEK_STARTS, profile_section_keys_of,
    time_format_sample_of,
};
use super::profile_fields::{BioRow, PhotoRow};
use super::settings_kit::{
    ChoiceRow, NavItem, SectionPanel, SectionTabs, SelectRow, SettingsDraft, SettingsPage,
    SettingsSection, SwitchRow, TextRow, UnsavedBar, has_change_in, use_settings_draft,
};
use super::validation::{
    ProfileErrors, error_count_of, errors_of, field_section_of, first_error_field_of, without_error,
};

struct Section {
    id: ProfileSectionId,
    label: &'static str,
    icon: Icon,
}

const SECTIONS: [Section; 3] = [
    Section {
        id: "profile",
        label: "Profile",
        icon: UserIcon,
    },
    Section {
        id: "contact",
        label: "Contact",
        icon: MailIcon,
    },
    Section {
        id: "region",
        label: "Language and region",
        icon: GlobeIcon,
    },
];

const SAMPLE_TRANSITION: Transition = Transition::tween(0.15, CubicBezier::new(0.2, 0.0, 0.0, 1.0));

const SAMPLE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        y: Some(4.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        y: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        y: Some(-4.0),
        ..Target::NONE
    },
    transition: SAMPLE_TRANSITION,
    delay: 0.0,
    exit_transition: SAMPLE_TRANSITION,
    exit_delay: 0.0,
};

const FADE_HIDDEN: Target = Target {
    opacity: Some(0.0),
    ..Target::NONE
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: FADE_HIDDEN,
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: FADE_HIDDEN,
    transition: SAMPLE_TRANSITION,
    delay: 0.0,
    exit_transition: SAMPLE_TRANSITION,
    exit_delay: 0.0,
};

fn sample_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    SAMPLE_VARIANTS
}

fn field_id_of(field: ProfileField) -> String {
    format!("profile-{field}")
}

fn fix_message_of(count: usize) -> Option<String> {
    if count == 0 {
        return None;
    }
    if count == 1 {
        return Some("Fix 1 field to save".to_string());
    }
    Some(format!("Fix {count} fields to save"))
}

fn page_address_of(username: &str) -> String {
    let handle = username.trim();
    if handle.is_empty() {
        return format!("{PROFILE_HOST}your-name");
    }
    format!("{PROFILE_HOST}{handle}")
}

fn email_line_of(is_changed: bool) -> &'static str {
    if is_changed {
        return "A confirmation link goes to the new address before it replaces the old one";
    }
    "Verified, used to sign in and for notifications"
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

fn focus_field(field: ProfileField) {
    let field_id = field_id_of(field);
    request_animation_frame(move || focus_by_id(&field_id));
}

fn sample_key_of(format: &&'static str) -> &'static str {
    format
}

#[component]
fn SampleRow(
    format: &'static str,
    presence: PresenceRow,
    motion: Signal<PresenceMotion>,
) -> impl IntoView {
    let presence = use_row_presence(presence, motion);
    let sample = time_format_sample_of(format);
    view! {
        <span class="block" style=move || presence.style() node_ref=presence.node()>
            {sample}
        </span>
    }
}

/// The sample line under the time format swaps with the format it describes.
#[component]
fn TimeSample(format: Signal<&'static str>) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let motion = Signal::derive(move || sample_variants_of(should_reduce_motion.get()));
    let samples = use_swap(format, sample_key_of);
    view! {
        <span class="relative block">
            <For each=move || samples.rows() key=|row| row.key let:row>
                <SampleRow format=row.item presence=row.presence motion=motion />
            </For>
        </span>
    }
}

fn nav_item_of(section: &Section, settings: SettingsDraft<ProfileValues>) -> NavItem {
    let keys = profile_section_keys_of(section.id);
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
    settings: SettingsDraft<ProfileValues>,
    shown_errors: RwSignal<ProfileErrors>,
    field: ProfileField,
    edit: impl FnOnce(&mut ProfileValues),
) {
    settings.change(edit);
    let next = shown_errors.with_untracked(|errors| without_error(errors, field));
    if let Some(next) = next {
        shown_errors.set(next);
    }
}

fn draft_text(
    settings: SettingsDraft<ProfileValues>,
    read: fn(&ProfileValues) -> String,
) -> Signal<String> {
    Signal::derive(move || settings.with_draft(read))
}

fn draft_choice(
    settings: SettingsDraft<ProfileValues>,
    read: fn(&ProfileValues) -> &'static str,
) -> Signal<&'static str> {
    Signal::derive(move || settings.with_draft(read))
}

fn shown_error_of(
    shown_errors: RwSignal<ProfileErrors>,
    field: ProfileField,
) -> Signal<Option<String>> {
    Signal::derive(move || shown_errors.with(|errors| errors.get(field).cloned()))
}

fn page_line_of(workspace_name: &str) -> String {
    format!(
        "How you appear to the people of {workspace_name}, and how dates and times read for you."
    )
}

/// The profile page in three sections: the public profile, how teammates reach you, and
/// language and region. Edits wait in a draft; a bar counts them and saves or discards them
/// together, and saving with an invalid field opens its section and focuses it. It starts from
/// `values`, the profile as last saved, and hands each save to `on_saved`.
#[component]
pub fn ProfilePage(
    values: ProfileValues,
    #[prop(into)] workspace_name: Signal<String>,
    on_saved: Callback<ProfileValues>,
) -> impl IntoView {
    let settings = use_settings_draft(values, on_saved);
    let section = RwSignal::new(SECTIONS[0].id);
    let has_switched = RwSignal::new(false);
    let shown_errors = RwSignal::new(ProfileErrors::new());
    let photo_error = RwSignal::new(None::<String>);
    let fix_message = Signal::derive(move || {
        let count = shown_errors.with(error_count_of);
        fix_message_of(count)
    });
    let page_address =
        Signal::derive(move || settings.with_draft(|draft| page_address_of(&draft.username)));
    let email_line = Signal::derive(move || {
        let changed_keys = settings.changed_keys();
        let is_email_changed = changed_keys.contains(&"email");
        email_line_of(is_email_changed).to_string()
    });
    let nav_items: Vec<NavItem> = SECTIONS
        .iter()
        .map(|section| nav_item_of(section, settings))
        .collect();
    let open_section = move |next_section: ProfileSectionId| {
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
        let field_section = field_section_of(first_field);
        if field_section != section.get_untracked() {
            open_section(field_section);
        }
        focus_field(first_field);
    });
    let discard = Callback::new(move |()| {
        settings.discard();
        shown_errors.set(ProfileErrors::new());
        photo_error.set(None);
    });
    let change_photo = move |photo: String| {
        change_field(settings, shown_errors, "photo", move |draft| {
            draft.photo = photo
        });
    };
    let change_photo_error = move |error: Option<String>| photo_error.set(error);
    let change_name = move |name: String| {
        change_field(settings, shown_errors, "name", move |draft| {
            draft.name = name
        });
    };
    let change_username = move |username: String| {
        let lowered = username.to_lowercase();
        change_field(settings, shown_errors, "username", move |draft| {
            draft.username = lowered;
        });
    };
    let change_title = move |title: String| {
        change_field(settings, shown_errors, "title", move |draft| {
            draft.title = title
        });
    };
    let change_bio = move |bio: String| {
        change_field(settings, shown_errors, "bio", move |draft| draft.bio = bio);
    };
    let change_email = move |email: String| {
        change_field(settings, shown_errors, "email", move |draft| {
            draft.email = email
        });
    };
    let change_phone = move |phone: String| {
        change_field(settings, shown_errors, "phone", move |draft| {
            draft.phone = phone
        });
    };
    let change_show_email = move |show_email: bool| {
        change_field(settings, shown_errors, "showEmail", move |draft| {
            draft.show_email = show_email;
        });
    };
    let change_language = move |language: &'static str| {
        change_field(settings, shown_errors, "language", move |draft| {
            draft.language = language;
        });
    };
    let change_time_zone = move |time_zone: &'static str| {
        change_field(settings, shown_errors, "timeZone", move |draft| {
            draft.time_zone = time_zone;
        });
    };
    let change_week_start = move |week_start: &'static str| {
        change_field(settings, shown_errors, "weekStart", move |draft| {
            draft.week_start = week_start;
        });
    };
    let change_time_format = move |time_format: &'static str| {
        change_field(settings, shown_errors, "timeFormat", move |draft| {
            draft.time_format = time_format;
        });
    };
    let is_bar_shown = Signal::derive(move || settings.is_bar_shown());
    let status = Signal::derive(move || settings.status());
    let change_count = Signal::derive(move || settings.changed_keys().len());
    let section_value = Signal::derive(move || section.get());
    let animates_in = Signal::derive(move || has_switched.get());
    let photo = draft_text(settings, |draft| draft.photo.clone());
    let name = draft_text(settings, |draft| draft.name.clone());
    let username = draft_text(settings, |draft| draft.username.clone());
    let title = draft_text(settings, |draft| draft.title.clone());
    let bio = draft_text(settings, |draft| draft.bio.clone());
    let email = draft_text(settings, |draft| draft.email.clone());
    let phone = draft_text(settings, |draft| draft.phone.clone());
    let show_email = Signal::derive(move || settings.with_draft(|draft| draft.show_email));
    let language = draft_choice(settings, |draft| draft.language);
    let time_zone = draft_choice(settings, |draft| draft.time_zone);
    let week_start = draft_choice(settings, |draft| draft.week_start);
    let time_format = draft_choice(settings, |draft| draft.time_format);
    let photo_error_shown = Signal::derive(move || photo_error.get());
    let page_line = Signal::derive(move || workspace_name.with(|name| page_line_of(name)));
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
    let profile_panel = move || {
        view! {
            <SectionPanel value="profile" animates_in=animates_in>
                <SettingsSection
                    title="Public profile"
                    line="Teammates see this next to your tasks, comments and time"
                >
                    <PhotoRow
                        photo=photo
                        seed=INITIAL_USERNAME
                        error=photo_error_shown
                        on_photo_change=change_photo
                        on_error=change_photo_error
                    />
                    <TextRow
                        input_id=field_id_of("name")
                        label="Full name"
                        line="As it appears on invoices and reports"
                        value=name
                        error=shown_error_of(shown_errors, "name")
                        auto_complete="name"
                        max_length=60
                        on_value_change=change_name
                    />
                    <TextRow
                        input_id=field_id_of("username")
                        label="Username"
                        line=page_address
                        value=username
                        error=shown_error_of(shown_errors, "username")
                        auto_complete="username"
                        max_length=24
                        on_value_change=change_username
                    />
                    <TextRow
                        input_id=field_id_of("title")
                        label="Title"
                        line="Shown under your name in the member list"
                        value=title
                        auto_complete="organization-title"
                        max_length=60
                        on_value_change=change_title
                    />
                    <BioRow value=bio max_length=BIO_MAX_LENGTH on_value_change=change_bio />
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    let contact_panel = move || {
        view! {
            <SectionPanel value="contact" animates_in=animates_in>
                <SettingsSection
                    title="How teammates reach you"
                    line="Your email signs you in; your phone stays optional"
                >
                    <TextRow
                        input_id=field_id_of("email")
                        r#type="email"
                        label="Email"
                        line=email_line
                        value=email
                        error=shown_error_of(shown_errors, "email")
                        auto_complete="email"
                        on_value_change=change_email
                    />
                    <TextRow
                        input_id=field_id_of("phone")
                        r#type="tel"
                        input_mode="tel"
                        label="Phone"
                        line="Optional, for urgent calls from your team"
                        placeholder="+234 803 555 0142"
                        value=phone
                        error=shown_error_of(shown_errors, "phone")
                        auto_complete="tel"
                        on_value_change=change_phone
                    />
                    <SwitchRow
                        label="Show my email to teammates"
                        line=|| "Off keeps it visible to workspace admins only"
                        checked=show_email
                        on_checked_change=change_show_email
                    />
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    let region_panel = move || {
        view! {
            <SectionPanel value="region" animates_in=animates_in>
                <SettingsSection
                    title="Language and region"
                    line="Applies to the app, your emails and your exports"
                >
                    <SelectRow
                        label="Language"
                        line="Menus, emails and dates"
                        value=language
                        options=LANGUAGES
                        on_value_change=change_language
                    />
                    <SelectRow
                        label="Time zone"
                        line="Due dates and reminders follow it"
                        value=time_zone
                        options=TIME_ZONES
                        on_value_change=change_time_zone
                    />
                    <ChoiceRow
                        label="Week starts on"
                        line=|| "Calendars and weekly reports"
                        value=week_start
                        options=WEEK_STARTS
                        on_value_change=change_week_start
                    />
                    <ChoiceRow
                        label="Time format"
                        line=move || view! { <TimeSample format=time_format /> }
                        value=time_format
                        options=TIME_FORMATS
                        on_value_change=change_time_format
                    />
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    view! {
        <SettingsPage
            title="Profile"
            line=page_line
            bar=bar
        >
            <SectionTabs
                label="Profile sections"
                items=nav_items
                value=section_value
                on_value_change=open_section
            >
                {profile_panel}
                {contact_panel}
                {region_panel}
            </SectionTabs>
        </SettingsPage>
    }
}
