use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::prelude::*;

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

#[allow(dead_code)]
struct TimeSelect {
    key: Key,
    label: &'static str,
    value: &'static str,
    described_by: Option<String>,
    is_invalid: bool,
    on_value_change: EventHandler<&'static str>,
}

component!(TimeSelect);

#[allow(dead_code)]
impl TimeSelect {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            label: "",
            value: "",
            described_by: None,
            is_invalid: false,
            on_value_change: Callback::new(|_| {}),
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn described_by(mut self, described_by: impl Into<String>) -> Self {
        self.described_by = Some(described_by.into());
        self
    }

    pub fn is_invalid(mut self, is_invalid: bool) -> Self {
        self.is_invalid = is_invalid;
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(&'static str) + 'static) -> Self {
        self.on_value_change = Callback::new(on_value_change);
        self
    }
}

impl RenderOnce for TimeSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            is_invalid,
            on_value_change,
            ..
        } = self;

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
        Select::new()
            .items(time_labels())
            .value(picked)
            .on_value_change(change_value)
            .child(
                SelectTrigger::new()
                    .look(Look::new().w_24().tabular())
                    .aria_label(label)
                    .aria_invalid(is_invalid)
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new()
                    .align(Align::End)
                    .children(QUIET_TIMES.iter().map(|time| {
                        SelectItem::new()
                            .key(time.value)
                            .value(time.value)
                            .child(time.label)
                    })),
            )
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

pub struct NotificationsPage {
    key: Key,
    values: NotificationValues,
    on_saved: EventHandler<NotificationValues>,
}

component!(NotificationsPage);

#[allow(dead_code)]
impl NotificationsPage {
    #[track_caller]
    pub fn new(values: NotificationValues) -> Self {
        Self {
            key: Key::here(),
            values,
            on_saved: Callback::new(|_| {}),
        }
    }

    pub fn on_saved(mut self, on_saved: impl Fn(NotificationValues) + 'static) -> Self {
        self.on_saved = Callback::new(on_saved);
        self
    }
}

impl RenderOnce for NotificationsPage {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            values, on_saved, ..
        } = self;

        let settings = use_settings_draft(window, cx, values, on_saved);
        let channel_id = use_signal(window, cx, || CHANNELS[0].id);
        let has_switched = use_signal(window, cx, || false);
        let is_quiet_error_shown = use_signal(window, cx, || false);
        let quiet_error_id = use_id(window, cx);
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
        let open_channel = {
            let channel_id = channel_id.clone();
            let has_switched = has_switched.clone();
            move |next_channel_id: ChannelId| {
                channel_id.set(next_channel_id);
                has_switched.set(true);
            }
        };
        let switch_value = {
            let settings = settings.clone();
            move |(key, checked): (SwitchKey, bool)| set_switch(settings, key, checked)
        };
        let change_delivery = {
            let settings = settings.clone();
            move |delivery: &'static str| {
                settings.change(move |draft| draft.email_delivery = delivery);
            }
        };
        let change_quiet_hours = {
            let is_quiet_error_shown = is_quiet_error_shown.clone();
            let settings = settings.clone();
            move |checked: bool| {
                set_switch(settings, "quietHours", checked);
                is_quiet_error_shown.set(false);
            }
        };
        let change_quiet_from = {
            let is_quiet_error_shown = is_quiet_error_shown.clone();
            let settings = settings.clone();
            move |time: &'static str| {
                settings.change(move |draft| draft.quiet_from = time);
                is_quiet_error_shown.set(false);
            }
        };
        let change_quiet_to = {
            let is_quiet_error_shown = is_quiet_error_shown.clone();
            let settings = settings.clone();
            move |time: &'static str| {
                settings.change(move |draft| draft.quiet_to = time);
                is_quiet_error_shown.set(false);
            }
        };
        let change_sound = {
            let settings = settings.clone();
            move |checked: bool| set_switch(settings, "desktopSound", checked)
        };
        let change_preview = {
            let settings = settings.clone();
            move |checked: bool| set_switch(settings, "desktopPreview", checked)
        };
        let save = {
            let is_quiet_error_shown = is_quiet_error_shown.clone();
            let open_channel = open_channel.clone();
            let settings = settings.clone();
            move |()| {
                if has_quiet_error {
                    is_quiet_error_shown.set(true);
                    open_channel("push");
                    return;
                }
                settings.save();
            }
        };
        let discard = {
            let settings = settings.clone();
            move |()| {
                settings.discard();
                is_quiet_error_shown.set(false);
            }
        };
        let animates_in = has_switched();
        let is_email_off = !draft.is_on("emailOn");
        let is_push_off = !draft.is_on("pushOn");
        let is_desktop_off = !draft.is_on("desktopOn");
        let bar = UnsavedBar::new(settings.status())
            .is_shown(settings.is_bar_shown())
            .change_count(changed_keys.len())
            .when_some(save_message, |parent, message| parent.message(message))
            .on_discard(discard)
            .on_save(save)
            .into_any_element();
        let panels = Roots::new()
            .child(
                SectionPanel::new()
                    .value("email")
                    .animates_in(animates_in)
                    .content({
                        {
                            let draft = draft.clone();
                            let switch_value = switch_value.clone();
                            move || {
                                Roots::new()
                                    .child(
                                        ChannelEvents::new(&email, draft.clone())
                                            .on_switch(switch_value.clone()),
                                    )
                                    .child(
                                        SettingsSection::new()
                                            .title("Delivery")
                                            .line("Group emails so your inbox stays readable")
                                            .child(
                                                ChoiceRow::new(DELIVERIES)
                                                    .label("Send emails")
                                                    .line(
                                                        SwappingLine::new().text(delivery_line).into_any_element(),
                                                    )
                                                    .value(draft.email_delivery)
                                                    .disabled(is_email_off)
                                                    .on_value_change(change_delivery.clone()),
                                            ),
                                    )
                            }
                        }
                    }),
            )
            .child(
                SectionPanel::new()
                    .value("push")
                    .animates_in(animates_in)
                    .content({
                        {
                            let draft = draft.clone();
                            let switch_value = switch_value.clone();
                            move || {
                                Roots::new()
                                    .child(
                                        ChannelEvents::new(&push, draft.clone())
                                            .on_switch(switch_value.clone()),
                                    )
                                    .child(
                                        SettingsSection::new()
                                            .title("Quiet hours")
                                            .line("Your phone stays silent at night, in your time zone")
                                            .child(
                                                div()
                                                    .child(
                                                        SwitchRow::new()
                                                            .label("Quiet hours")
                                                            .line(
                                                                SwappingLine::new()
                                                                    .text(quiet_line.clone())
                                                                    .into_any_element(),
                                                            )
                                                            .checked(draft.is_on("quietHours"))
                                                            .disabled(is_push_off)
                                                            .on_checked_change(change_quiet_hours.clone()),
                                                    )
                                                    .child(
                                                        Fold::new()
                                                            .is_open(shows_quiet_times)
                                                            .child(
                                                                SettingsRow::new()
                                                                    .label("Silent between")
                                                                    .line(
                                                                        "Push waits and arrives together when it ends"
                                                                            .into_any_element(),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .look(Look::new().flex().items_center().gap_2())
                                                                            .child(
                                                                                TimeSelect::new()
                                                                                    .label("Quiet hours start")
                                                                                    .value(draft.quiet_from)
                                                                                    .when_some(
                                                                                        quiet_described_by.clone(),
                                                                                        |parent, described_by| parent.described_by(described_by),
                                                                                    )
                                                                                    .is_invalid(shows_quiet_error)
                                                                                    .on_value_change(change_quiet_from.clone()),
                                                                            )
                                                                            .child(
                                                                                div()
                                                                                    .look(
                                                                                        Look::new()
                                                                                            .text_color(theme().muted_foreground)
                                                                                            .text_xs()
                                                                                            .line_height(rems(1.0)),
                                                                                    )
                                                                                    .child("and"),
                                                                            )
                                                                            .child(
                                                                                TimeSelect::new()
                                                                                    .label("Quiet hours end")
                                                                                    .value(draft.quiet_to)
                                                                                    .when_some(
                                                                                        quiet_described_by.clone(),
                                                                                        |parent, described_by| parent.described_by(described_by),
                                                                                    )
                                                                                    .is_invalid(shows_quiet_error)
                                                                                    .on_value_change(change_quiet_to.clone()),
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        ErrorPresence::new()
                                                                            .id(quiet_error_id.clone())
                                                                            .when_some(
                                                                                shown_quiet_error.clone(),
                                                                                |parent, error| parent.error(error),
                                                                            ),
                                                                    ),
                                                            ),
                                                    ),
                                            ),
                                    )
                            }
                        }
                    }),
            )
            .child(
                SectionPanel::new()
                    .value("desktop")
                    .animates_in(animates_in)
                    .content({
                        move || {
                            Roots::new()
                                .child(
                                    ChannelEvents::new(&desktop, draft.clone())
                                        .on_switch(switch_value.clone()),
                                )
                                .child(
                                    SettingsSection::new()
                                        .title("On screen")
                                        .line("How a desktop notification looks and sounds")
                                        .child(
                                            SwitchRow::new()
                                                .label("Play a sound")
                                                .line(
                                                    "A short chime, at most once a minute".into_any_element(),
                                                )
                                                .checked(draft.is_on("desktopSound"))
                                                .disabled(is_desktop_off)
                                                .on_checked_change(change_sound.clone()),
                                        )
                                        .child(
                                            SwitchRow::new()
                                                .label("Show the message")
                                                .line(
                                                    "Off shows only who wrote and on which task"
                                                        .into_any_element(),
                                                )
                                                .checked(draft.is_on("desktopPreview"))
                                                .disabled(is_desktop_off)
                                                .on_checked_change(change_preview.clone()),
                                        ),
                                )
                        }
                    }),
            )
            .into_any_element();
        let tabs = section_tabs("Channels", &nav_items, channel_id(), open_channel, panels);
        SettingsPage::new()
            .title("Notifications")
            .line(
                "Choose what reaches you on each channel. Mentions and tasks assigned to you always land in the app inbox.",
            )
            .bar(bar)
            .child(tabs)
    }
}
