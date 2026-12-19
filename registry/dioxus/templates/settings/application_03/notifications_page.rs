use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::channel_sections::{ChannelEvents, Fold, SwappingLine};
use super::data::{
    CHANNELS, Channel, ChannelId, DELIVERIES, NotificationValues, QUIET_TIMES, SwitchKey,
    delivery_line_of,
};
use super::settings_kit::{
    ChoiceRow, ErrorPresence, NavItem, SectionPanel, SettingsDraft, SettingsPage, SettingsRow,
    SettingsSection, SwitchRow, UnsavedBar, described_by_of, has_change_in, section_tabs,
    use_settings_draft,
};

const SAME_TIMES_ERROR: &str = "Pick two different times";

fn channel_of(channel_id: ChannelId) -> &'static Channel {
    let channel = CHANNELS.iter().find(|candidate| candidate.id == channel_id);
    channel.unwrap_or(&CHANNELS[0])
}

fn quiet_error_of(values: &NotificationValues) -> Option<&'static str> {
    let is_same_time = values.quiet_from == values.quiet_to;
    let is_broken = values.is_on("quietHours") && is_same_time;
    if is_broken {
        return Some(SAME_TIMES_ERROR);
    }
    None
}

fn quiet_line_of(values: &NotificationValues) -> String {
    let has_quiet_hours = values.is_on("quietHours");
    if !has_quiet_hours {
        return "Push arrives at any hour".to_string();
    }
    format!(
        "Nothing buzzes from {} to {}, mentions included",
        values.quiet_from, values.quiet_to
    )
}

fn shown_error_of(is_shown: bool, error: Option<&'static str>) -> Option<String> {
    if is_shown {
        return error.map(str::to_string);
    }
    None
}

fn save_message_of(shows_quiet_error: bool) -> Option<String> {
    if shows_quiet_error {
        return Some("Fix the quiet hours to save".to_string());
    }
    None
}

fn shows_quiet_times_of(values: &NotificationValues) -> bool {
    let has_quiet_hours = values.is_on("quietHours");
    let is_push_on = values.is_on("pushOn");
    has_quiet_hours && is_push_on
}

fn time_labels() -> Vec<ItemLabel> {
    let labels = QUIET_TIMES
        .iter()
        .map(|time| ItemLabel::new(time.value.to_string(), time.label));
    labels.collect()
}

#[component]
fn TimeSelect(
    label: &'static str,
    value: &'static str,
    described_by: Option<String>,
    is_invalid: bool,
    on_value_change: EventHandler<&'static str>,
) -> Element {
    let picked = Some(value.to_string());
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = QUIET_TIMES.iter().find(|candidate| candidate.value == next);
        if let Some(option) = found {
            on_value_change.call(option.value);
        }
    };
    rsx! {
        Select {
            items: time_labels(),
            value: picked,
            on_value_change: change_value,
            SelectTrigger {
                aria_label: label,
                aria_invalid: "{is_invalid}",
                aria_describedby: described_by,
                class: "w-24 tabular-nums",
                SelectValue {}
            }
            SelectContent { align: Align::End,
                for time in QUIET_TIMES.iter() {
                    SelectItem { key: "{time.value}", value: time.value, "{time.label}" }
                }
            }
        }
    }
}

fn nav_item_of(channel: &'static Channel, changed_keys: &[&'static str]) -> NavItem {
    let has_changes = has_change_in(changed_keys, channel.keys);
    NavItem {
        id: channel.id,
        label: channel.label,
        icon: channel.icon,
        has_changes,
    }
}

fn set_switch(settings: SettingsDraft<NotificationValues>, key: SwitchKey, checked: bool) {
    settings.change(move |draft| {
        draft.switches.insert(key, checked);
    });
}

/// Notification settings by channel: email, mobile push and desktop. Each channel switch folds
/// its events away, quiet hours refuse to save with the same start and end, and a bar counts the
/// unsaved changes. It starts from `values`, as last saved, and hands each save to `on_saved`.
#[component]
pub fn NotificationsPage(
    values: NotificationValues,
    on_saved: EventHandler<NotificationValues>,
) -> Element {
    let settings = use_settings_draft(values, on_saved);
    let mut channel_id = use_signal(|| CHANNELS[0].id);
    let mut has_switched = use_signal(|| false);
    let mut is_quiet_error_shown = use_signal(|| false);
    let quiet_error_id = use_id();
    let draft = settings.with_draft(NotificationValues::clone);
    let email = channel_of("email");
    let push = channel_of("push");
    let desktop = channel_of("desktop");
    let quiet_error = quiet_error_of(&draft);
    let has_quiet_error = quiet_error.is_some();
    let shows_quiet_error = is_quiet_error_shown() && has_quiet_error;
    let shown_quiet_error = shown_error_of(shows_quiet_error, quiet_error);
    let quiet_described_by = described_by_of(shows_quiet_error, &quiet_error_id);
    let quiet_line = quiet_line_of(&draft);
    let shows_quiet_times = shows_quiet_times_of(&draft);
    let delivery_line = delivery_line_of(draft.email_delivery);
    let save_message = save_message_of(shows_quiet_error);
    let changed_keys = settings.changed_keys();
    let nav_items: Vec<NavItem> = CHANNELS
        .iter()
        .map(|channel| nav_item_of(channel, &changed_keys))
        .collect();
    let mut open_channel = move |next_channel_id: ChannelId| {
        channel_id.set(next_channel_id);
        has_switched.set(true);
    };
    let switch_value = move |(key, checked): (SwitchKey, bool)| set_switch(settings, key, checked);
    let change_delivery = move |delivery: &'static str| {
        settings.change(move |draft| draft.email_delivery = delivery);
    };
    let change_quiet_hours = move |checked: bool| {
        set_switch(settings, "quietHours", checked);
        is_quiet_error_shown.set(false);
    };
    let change_quiet_from = move |time: &'static str| {
        settings.change(move |draft| draft.quiet_from = time);
        is_quiet_error_shown.set(false);
    };
    let change_quiet_to = move |time: &'static str| {
        settings.change(move |draft| draft.quiet_to = time);
        is_quiet_error_shown.set(false);
    };
    let change_sound = move |checked: bool| set_switch(settings, "desktopSound", checked);
    let change_preview = move |checked: bool| set_switch(settings, "desktopPreview", checked);
    let save = move |()| {
        if has_quiet_error {
            is_quiet_error_shown.set(true);
            open_channel("push");
            return;
        }
        settings.save();
    };
    let discard = move |()| {
        settings.discard();
        is_quiet_error_shown.set(false);
    };
    let animates_in = has_switched();
    let is_email_off = !draft.is_on("emailOn");
    let is_push_off = !draft.is_on("pushOn");
    let is_desktop_off = !draft.is_on("desktopOn");
    let bar = rsx! {
        UnsavedBar {
            is_shown: settings.is_bar_shown(),
            status: settings.status(),
            change_count: changed_keys.len(),
            message: save_message,
            on_discard: discard,
            on_save: save,
        }
    };
    let panels = rsx! {
        SectionPanel { value: "email", animates_in,
            ChannelEvents {
                channel: email,
                values: draft.clone(),
                on_switch: switch_value,
            }
            SettingsSection {
                title: "Delivery",
                line: "Group emails so your inbox stays readable",
                ChoiceRow {
                    label: "Send emails",
                    line: rsx! {
                        SwappingLine { text: delivery_line }
                    },
                    value: draft.email_delivery,
                    options: DELIVERIES,
                    disabled: is_email_off,
                    on_value_change: change_delivery,
                }
            }
        }
        SectionPanel { value: "push", animates_in,
            ChannelEvents {
                channel: push,
                values: draft.clone(),
                on_switch: switch_value,
            }
            SettingsSection {
                title: "Quiet hours",
                line: "Your phone stays silent at night, in your time zone",
                div {
                    SwitchRow {
                        label: "Quiet hours",
                        line: rsx! {
                            SwappingLine { text: quiet_line }
                        },
                        checked: draft.is_on("quietHours"),
                        disabled: is_push_off,
                        on_checked_change: change_quiet_hours,
                    }
                    Fold { is_open: shows_quiet_times,
                        SettingsRow {
                            label: "Silent between",
                            line: rsx! { "Push waits and arrives together when it ends" },
                            div { class: "flex items-center gap-2",
                                TimeSelect {
                                    label: "Quiet hours start",
                                    value: draft.quiet_from,
                                    described_by: quiet_described_by.clone(),
                                    is_invalid: shows_quiet_error,
                                    on_value_change: change_quiet_from,
                                }
                                span { class: "text-muted-foreground text-xs", "and" }
                                TimeSelect {
                                    label: "Quiet hours end",
                                    value: draft.quiet_to,
                                    described_by: quiet_described_by,
                                    is_invalid: shows_quiet_error,
                                    on_value_change: change_quiet_to,
                                }
                            }
                            ErrorPresence { id: quiet_error_id, error: shown_quiet_error }
                        }
                    }
                }
            }
        }
        SectionPanel { value: "desktop", animates_in,
            ChannelEvents {
                channel: desktop,
                values: draft.clone(),
                on_switch: switch_value,
            }
            SettingsSection {
                title: "On screen",
                line: "How a desktop notification looks and sounds",
                SwitchRow {
                    label: "Play a sound",
                    line: rsx! { "A short chime, at most once a minute" },
                    checked: draft.is_on("desktopSound"),
                    disabled: is_desktop_off,
                    on_checked_change: change_sound,
                }
                SwitchRow {
                    label: "Show the message",
                    line: rsx! { "Off shows only who wrote and on which task" },
                    checked: draft.is_on("desktopPreview"),
                    disabled: is_desktop_off,
                    on_checked_change: change_preview,
                }
            }
        }
    };
    let tabs = section_tabs("Channels", &nav_items, channel_id(), open_channel, panels);
    rsx! {
        SettingsPage {
            title: "Notifications",
            line: "Choose what reaches you on each channel. Mentions and tasks assigned to you always land in the app inbox.",
            bar,
            {tabs}
        }
    }
}
