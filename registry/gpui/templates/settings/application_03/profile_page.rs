use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{GlobeIcon, Icon, MailIcon, UserIcon};
use ndekoui_gpui::motion::{
    CubicBezier, PresenceMotion, PresenceRow, Target, Transition, use_row_presence, use_swap,
};
use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;

use super::data::{
    BIO_MAX_LENGTH, INITIAL_USERNAME, LANGUAGES, PROFILE_HOST, ProfileField, ProfileSectionId,
    ProfileValues, TIME_FORMATS, TIME_ZONES, WEEK_STARTS, profile_section_keys_of,
    time_format_sample_of,
};
use super::profile_fields::{BioRow, PhotoRow};
use super::settings_kit::{
    ChoiceRow, NavItem, SectionPanel, SelectRow, SettingsDraft, SettingsPage, SettingsSection,
    SwitchRow, TextRow, UnsavedBar, has_change_in, section_tabs, use_settings_draft,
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

fn focus_field(field: ProfileField) {
    page::focus_id(&field_id_of(field));
}

fn sample_key_of(format: &&'static str) -> &'static str {
    format
}

struct SampleRow {
    key: Key,
    format: &'static str,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(SampleRow);

impl SampleRow {
    #[track_caller]
    pub fn new(presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            format: "",
            presence,
            motion,
        }
    }

    pub fn format(mut self, format: &'static str) -> Self {
        self.format = format;
        self
    }
}

impl RenderOnce for SampleRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            format,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let sample = time_format_sample_of(format);
        div()
            .look(cn([Look::new().block(), presence.look()]))
            .child(sample)
            .carried(presence)
    }
}

struct TimeSample {
    key: Key,
    format: &'static str,
}

component!(TimeSample);

impl TimeSample {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            format: "",
        }
    }

    pub fn format(mut self, format: &'static str) -> Self {
        self.format = format;
        self
    }
}

impl RenderOnce for TimeSample {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { format, .. } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = sample_variants_of(should_reduce_motion());
        let samples = use_swap(window, cx, &format, sample_key_of);
        let rows = samples.rows();
        div()
            .look(Look::new().relative().block())
            .children(rows.into_iter().map(|row| {
                SampleRow::new(row.presence, motion)
                    .key(row.key)
                    .format(row.item)
            }))
    }
}

fn nav_item_of(section: &Section, changed_keys: &[&'static str]) -> NavItem {
    let keys = profile_section_keys_of(section.id);
    let has_changes = has_change_in(changed_keys, keys);
    NavItem {
        id: section.id,
        label: section.label,
        icon: section.icon,
        has_changes,
    }
}

fn change_field(
    settings: SettingsDraft<ProfileValues>,
    shown_errors: Signal<ProfileErrors>,
    field: ProfileField,
    edit: impl FnOnce(&mut ProfileValues),
) {
    settings.change(edit);
    let next = without_error(&shown_errors.peek(), field);
    if let Some(next) = next {
        shown_errors.set(next);
    }
}

fn shown_error_of(errors: &ProfileErrors, field: ProfileField) -> Option<String> {
    let error = errors.get(field);
    error.cloned()
}

fn page_line_of(workspace_name: &str) -> String {
    format!(
        "How you appear to the people of {workspace_name}, and how dates and times read for you."
    )
}

pub struct ProfilePage {
    key: Key,
    values: ProfileValues,
    workspace_name: String,
    on_saved: EventHandler<ProfileValues>,
}

component!(ProfilePage);

#[allow(dead_code)]
impl ProfilePage {
    #[track_caller]
    pub fn new(values: ProfileValues) -> Self {
        Self {
            key: Key::here(),
            values,
            workspace_name: String::new(),
            on_saved: Callback::new(|_| {}),
        }
    }

    pub fn workspace_name(mut self, workspace_name: impl Into<String>) -> Self {
        self.workspace_name = workspace_name.into();
        self
    }

    pub fn on_saved(mut self, on_saved: impl Fn(ProfileValues) + 'static) -> Self {
        self.on_saved = Callback::new(on_saved);
        self
    }
}

impl RenderOnce for ProfilePage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            values,
            workspace_name,
            on_saved,
            ..
        } = self;

        let settings = use_settings_draft(window, cx, values, on_saved);
        let page_line = page_line_of(&workspace_name);
        let section = use_signal(window, cx, || SECTIONS[0].id);
        let has_switched = use_signal(window, cx, || false);
        let shown_errors = use_signal(window, cx, ProfileErrors::new);
        let photo_error = use_signal(window, cx, || None::<String>);
        let errors = shown_errors.read().clone();
        let error_count = error_count_of(&errors);
        let fix_message = fix_message_of(error_count);
        let changed_keys = settings.changed_keys();
        let draft = settings.with_draft(ProfileValues::clone);
        let page_address = page_address_of(&draft.username);
        let is_email_changed = changed_keys.contains(&"email");
        let email_line = email_line_of(is_email_changed);
        let nav_items: Vec<NavItem> = SECTIONS
            .iter()
            .map(|section| nav_item_of(section, &changed_keys))
            .collect();
        let open_section = {
            let has_switched = has_switched.clone();
            let section = section.clone();
            move |next_section: ProfileSectionId| {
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
                let field_section = field_section_of(first_field);
                if field_section != *section.peek() {
                    open_section(field_section);
                }
                focus_field(first_field);
            }
        };
        let discard = {
            let photo_error = photo_error.clone();
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |()| {
                settings.discard();
                shown_errors.set(ProfileErrors::new());
                photo_error.set(None);
            }
        };
        let change_photo = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |photo: String| {
                change_field(settings, shown_errors, "photo", move |draft| {
                    draft.photo = photo
                });
            }
        };
        let change_photo_error = {
            let photo_error = photo_error.clone();
            move |error: Option<String>| photo_error.set(error)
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
        let change_username = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |username: String| {
                let lowered = username.to_lowercase();
                change_field(settings, shown_errors, "username", move |draft| {
                    draft.username = lowered;
                });
            }
        };
        let change_title = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |title: String| {
                change_field(settings, shown_errors, "title", move |draft| {
                    draft.title = title
                });
            }
        };
        let change_bio = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |bio: String| {
                change_field(settings, shown_errors, "bio", move |draft| draft.bio = bio);
            }
        };
        let change_email = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |email: String| {
                change_field(settings, shown_errors, "email", move |draft| {
                    draft.email = email
                });
            }
        };
        let change_phone = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |phone: String| {
                change_field(settings, shown_errors, "phone", move |draft| {
                    draft.phone = phone
                });
            }
        };
        let change_show_email = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |show_email: bool| {
                change_field(settings, shown_errors, "showEmail", move |draft| {
                    draft.show_email = show_email;
                });
            }
        };
        let change_language = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |language: &'static str| {
                change_field(settings, shown_errors, "language", move |draft| {
                    draft.language = language;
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
        let change_week_start = {
            let settings = settings.clone();
            let shown_errors = shown_errors.clone();
            move |week_start: &'static str| {
                change_field(settings, shown_errors, "weekStart", move |draft| {
                    draft.week_start = week_start;
                });
            }
        };
        let change_time_format = {
            let settings = settings.clone();
            move |time_format: &'static str| {
                change_field(settings, shown_errors, "timeFormat", move |draft| {
                    draft.time_format = time_format;
                });
            }
        };
        let animates_in = has_switched();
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
                    .value("profile")
                    .animates_in(animates_in)
                    .content({
                        let draft = draft.clone();
                        let errors = errors.clone();
                        move || {
                            SettingsSection::new()
                                .title("Public profile")
                                .line("Teammates see this next to your tasks, comments and time")
                                .child(
                                    PhotoRow::new()
                                        .photo(draft.photo.clone())
                                        .seed(INITIAL_USERNAME)
                                        .when_some(photo_error(), |parent, error| {
                                            parent.error(error)
                                        })
                                        .on_photo_change(change_photo.clone())
                                        .on_error(change_photo_error.clone()),
                                )
                                .child(
                                    TextRow::new()
                                        .input_id(field_id_of("name"))
                                        .label("Full name")
                                        .line("As it appears on invoices and reports")
                                        .value(draft.name.clone())
                                        .when_some(
                                            shown_error_of(&errors, "name"),
                                            |parent, error| parent.error(error),
                                        )
                                        .auto_complete("name")
                                        .max_length(60)
                                        .on_value_change(change_name.clone()),
                                )
                                .child(
                                    TextRow::new()
                                        .input_id(field_id_of("username"))
                                        .label("Username")
                                        .line(page_address.clone())
                                        .value(draft.username.clone())
                                        .when_some(
                                            shown_error_of(&errors, "username"),
                                            |parent, error| parent.error(error),
                                        )
                                        .auto_complete("username")
                                        .max_length(24)
                                        .on_value_change(change_username.clone()),
                                )
                                .child(
                                    TextRow::new()
                                        .input_id(field_id_of("title"))
                                        .label("Title")
                                        .line("Shown under your name in the member list")
                                        .value(draft.title.clone())
                                        .auto_complete("organization-title")
                                        .max_length(60)
                                        .on_value_change(change_title.clone()),
                                )
                                .child(
                                    BioRow::new()
                                        .value(draft.bio.clone())
                                        .max_length(BIO_MAX_LENGTH)
                                        .on_value_change(change_bio.clone()),
                                )
                        }
                    }),
            )
            .child(
                SectionPanel::new()
                    .value("contact")
                    .animates_in(animates_in)
                    .content({
                        let draft = draft.clone();
                        move || {
                            SettingsSection::new()
                                .title("How teammates reach you")
                                .line("Your email signs you in; your phone stays optional")
                                .child(
                                    TextRow::new()
                                        .input_id(field_id_of("email"))
                                        .r#type("email")
                                        .label("Email")
                                        .line(email_line)
                                        .value(draft.email.clone())
                                        .when_some(
                                            shown_error_of(&errors, "email"),
                                            |parent, error| parent.error(error),
                                        )
                                        .auto_complete("email")
                                        .on_value_change(change_email.clone()),
                                )
                                .child(
                                    TextRow::new()
                                        .input_id(field_id_of("phone"))
                                        .r#type("tel")
                                        .input_mode("tel")
                                        .label("Phone")
                                        .line("Optional, for urgent calls from your team")
                                        .placeholder("+234 803 555 0142")
                                        .value(draft.phone.clone())
                                        .when_some(
                                            shown_error_of(&errors, "phone"),
                                            |parent, error| parent.error(error),
                                        )
                                        .auto_complete("tel")
                                        .on_value_change(change_phone.clone()),
                                )
                                .child(
                                    SwitchRow::new()
                                        .label("Show my email to teammates")
                                        .line(
                                            "Off keeps it visible to workspace admins only"
                                                .into_any_element(),
                                        )
                                        .checked(draft.show_email)
                                        .on_checked_change(change_show_email.clone()),
                                )
                        }
                    }),
            )
            .child(
                SectionPanel::new()
                    .value("region")
                    .animates_in(animates_in)
                    .content(move || {
                        SettingsSection::new()
                            .title("Language and region")
                            .line("Applies to the app, your emails and your exports")
                            .child(
                                SelectRow::new(LANGUAGES)
                                    .label("Language")
                                    .line("Menus, emails and dates")
                                    .value(draft.language)
                                    .on_value_change(change_language.clone()),
                            )
                            .child(
                                SelectRow::new(TIME_ZONES)
                                    .label("Time zone")
                                    .line("Due dates and reminders follow it")
                                    .value(draft.time_zone)
                                    .on_value_change(change_time_zone.clone()),
                            )
                            .child(
                                ChoiceRow::new(WEEK_STARTS)
                                    .label("Week starts on")
                                    .line("Calendars and weekly reports".into_any_element())
                                    .value(draft.week_start)
                                    .on_value_change(change_week_start.clone()),
                            )
                            .child(
                                ChoiceRow::new(TIME_FORMATS)
                                    .label("Time format")
                                    .line(
                                        TimeSample::new()
                                            .format(draft.time_format)
                                            .into_any_element(),
                                    )
                                    .value(draft.time_format)
                                    .on_value_change(change_time_format.clone()),
                            )
                    }),
            )
            .into_any_element();
        let tabs = section_tabs(
            "Profile sections",
            &nav_items,
            section(),
            open_section,
            panels,
        );
        SettingsPage::new()
            .title("Profile")
            .line(page_line)
            .bar(bar)
            .child(tabs)
    }
}
