use leptos::prelude::*;
use ndekoui_leptos::position::Align;
use ndekoui_leptos::use_id;

use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

use super::channel_sections::{ChannelEvents, Fold, SwappingLine};
use super::data::{
    CHANNELS, Channel, ChannelId, DELIVERIES, NotificationValues, QUIET_TIMES, SwitchKey,
    delivery_line_of,
};
use super::settings_kit::{
    ChoiceOption, ChoiceRow, ErrorPresence, NavItem, SectionPanel, SectionTabs, SettingsDraft,
    SettingsPage, SettingsRow, SettingsSection, SwitchRow, UnsavedBar, described_by_of,
    has_change_in, use_settings_draft,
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

fn time_item_of(time: &'static ChoiceOption) -> impl IntoView + use<> {
    view! { <SelectItem value=time.value>{time.label}</SelectItem> }
}

#[component]
fn TimeSelect(
    label: &'static str,
    value: Signal<&'static str>,
    described_by: Signal<Option<String>>,
    is_invalid: Signal<bool>,
    #[prop(into)] on_value_change: Callback<&'static str>,
) -> impl IntoView {
    let picked = Signal::derive(move || Some(value.get().to_string()));
    let change_value = move |next: Option<String>| {
        let Some(next) = next else {
            return;
        };
        let found = QUIET_TIMES.iter().find(|candidate| candidate.value == next);
        if let Some(option) = found {
            on_value_change.run(option.value);
        }
    };
    let invalid_text = move || is_invalid.get().to_string();
    let described = move || described_by.get();
    // The list draws its items again each time it opens.
    let items = move || {
        let items = QUIET_TIMES.iter().map(time_item_of);
        items.collect_view()
    };
    view! {
        <Select items=time_labels() value=picked on_value_change=change_value>
            <SelectTrigger
                attr:aria-label=label
                attr:aria-invalid=invalid_text
                attr:aria-describedby=described
                class="w-24 tabular-nums"
            >
                <SelectValue />
            </SelectTrigger>
            <SelectContent align=Align::End>{items}</SelectContent>
        </Select>
    }
}

fn nav_item_of(channel: &'static Channel, settings: SettingsDraft<NotificationValues>) -> NavItem {
    let keys = channel.keys;
    let has_changes = Signal::derive(move || {
        let changed_keys = settings.changed_keys();
        has_change_in(&changed_keys, keys)
    });
    NavItem {
        id: channel.id,
        label: channel.label,
        icon: channel.icon,
        has_changes,
    }
}

fn switch_of(values: Signal<NotificationValues>, key: SwitchKey) -> Signal<bool> {
    Signal::derive(move || values.with(|values| values.is_on(key)))
}

fn off_of(values: Signal<NotificationValues>, key: SwitchKey) -> Signal<bool> {
    Signal::derive(move || {
        let is_on = values.with(|values| values.is_on(key));
        !is_on
    })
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
    on_saved: Callback<NotificationValues>,
) -> impl IntoView {
    let settings = use_settings_draft(values, on_saved);
    let channel_id = RwSignal::new(CHANNELS[0].id);
    let has_switched = RwSignal::new(false);
    let is_quiet_error_shown = RwSignal::new(false);
    let quiet_error_id = use_id();
    let presence_error_id = StoredValue::new(quiet_error_id.clone());
    let values = Signal::derive(move || settings.with_draft(NotificationValues::clone));
    let email = channel_of("email");
    let push = channel_of("push");
    let desktop = channel_of("desktop");
    let quiet_error = Signal::derive(move || values.with(quiet_error_of));
    let has_quiet_error = Signal::derive(move || quiet_error.with(Option::is_some));
    let shows_quiet_error = Signal::derive(move || {
        let is_shown = is_quiet_error_shown.get();
        let has_error = has_quiet_error.get();
        is_shown && has_error
    });
    let shown_quiet_error =
        Signal::derive(move || shown_error_of(shows_quiet_error.get(), quiet_error.get()));
    let quiet_described_by =
        Signal::derive(move || described_by_of(shows_quiet_error.get(), &quiet_error_id));
    let quiet_line = Signal::derive(move || values.with(quiet_line_of));
    let shows_quiet_times = Signal::derive(move || values.with(shows_quiet_times_of));
    let delivery_line = Signal::derive(move || {
        let line = values.with(|values| delivery_line_of(values.email_delivery));
        line.to_string()
    });
    let save_message = Signal::derive(move || save_message_of(shows_quiet_error.get()));
    let nav_items: Vec<NavItem> = CHANNELS
        .iter()
        .map(|channel| nav_item_of(channel, settings))
        .collect();
    let open_channel = move |next_channel_id: ChannelId| {
        channel_id.set(next_channel_id);
        has_switched.set(true);
    };
    let switch_value = Callback::new(move |(key, checked): (SwitchKey, bool)| {
        set_switch(settings, key, checked);
    });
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
    let save = Callback::new(move |()| {
        if has_quiet_error.get_untracked() {
            is_quiet_error_shown.set(true);
            open_channel("push");
            return;
        }
        settings.save();
    });
    let discard = Callback::new(move |()| {
        settings.discard();
        is_quiet_error_shown.set(false);
    });
    let is_bar_shown = Signal::derive(move || settings.is_bar_shown());
    let status = Signal::derive(move || settings.status());
    let change_count = Signal::derive(move || settings.changed_keys().len());
    let channel_value = Signal::derive(move || channel_id.get());
    let animates_in = Signal::derive(move || has_switched.get());
    let email_delivery = Signal::derive(move || settings.with_draft(|draft| draft.email_delivery));
    let quiet_from = Signal::derive(move || settings.with_draft(|draft| draft.quiet_from));
    let quiet_to = Signal::derive(move || settings.with_draft(|draft| draft.quiet_to));
    let quiet_hours = switch_of(values, "quietHours");
    let desktop_sound = switch_of(values, "desktopSound");
    let desktop_preview = switch_of(values, "desktopPreview");
    let email_off = off_of(values, "emailOn");
    let push_off = off_of(values, "pushOn");
    let desktop_off = off_of(values, "desktopOn");
    let bar = move || {
        view! {
            <UnsavedBar
                is_shown=is_bar_shown
                status=status
                change_count=change_count
                message=save_message
                on_discard=discard
                on_save=save
            />
        }
    };
    // Built lazily, inside the tabs, so each panel reads their context; as `AnyView`, so the
    // page's view type stays shallow enough to compile.
    let email_panel = move || {
        view! {
            <SectionPanel value="email" animates_in=animates_in>
                <ChannelEvents channel=email values=values on_switch=switch_value />
                <SettingsSection
                    title="Delivery"
                    line="Group emails so your inbox stays readable"
                >
                    <ChoiceRow
                        label="Send emails"
                        line=move || view! { <SwappingLine text=delivery_line /> }
                        value=email_delivery
                        options=DELIVERIES
                        disabled=email_off
                        on_value_change=change_delivery
                    />
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    let push_panel = move || {
        view! {
            <SectionPanel value="push" animates_in=animates_in>
                <ChannelEvents channel=push values=values on_switch=switch_value />
                <SettingsSection
                    title="Quiet hours"
                    line="Your phone stays silent at night, in your time zone"
                >
                    <div>
                        <SwitchRow
                            label="Quiet hours"
                            line=move || view! { <SwappingLine text=quiet_line /> }
                            checked=quiet_hours
                            disabled=push_off
                            on_checked_change=change_quiet_hours
                        />
                        <Fold is_open=shows_quiet_times>
                            <SettingsRow
                                label="Silent between"
                                line=|| "Push waits and arrives together when it ends"
                            >
                                <div class="flex items-center gap-2">
                                    <TimeSelect
                                        label="Quiet hours start"
                                        value=quiet_from
                                        described_by=quiet_described_by
                                        is_invalid=shows_quiet_error
                                        on_value_change=change_quiet_from
                                    />
                                    <span class="text-muted-foreground text-xs">"and"</span>
                                    <TimeSelect
                                        label="Quiet hours end"
                                        value=quiet_to
                                        described_by=quiet_described_by
                                        is_invalid=shows_quiet_error
                                        on_value_change=change_quiet_to
                                    />
                                </div>
                                <ErrorPresence
                                    id=presence_error_id.get_value()
                                    error=shown_quiet_error
                                />
                            </SettingsRow>
                        </Fold>
                    </div>
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    let desktop_panel = move || {
        view! {
            <SectionPanel value="desktop" animates_in=animates_in>
                <ChannelEvents channel=desktop values=values on_switch=switch_value />
                <SettingsSection
                    title="On screen"
                    line="How a desktop notification looks and sounds"
                >
                    <SwitchRow
                        label="Play a sound"
                        line=|| "A short chime, at most once a minute"
                        checked=desktop_sound
                        disabled=desktop_off
                        on_checked_change=change_sound
                    />
                    <SwitchRow
                        label="Show the message"
                        line=|| "Off shows only who wrote and on which task"
                        checked=desktop_preview
                        disabled=desktop_off
                        on_checked_change=change_preview
                    />
                </SettingsSection>
            </SectionPanel>
        }
        .into_any()
    };
    view! {
        <SettingsPage
            title="Notifications"
            line="Choose what reaches you on each channel. Mentions and tasks assigned to you always land in the app inbox."
            bar=bar
        >
            <SectionTabs
                label="Channels"
                items=nav_items
                value=channel_value
                on_value_change=open_channel
            >
                {email_panel}
                {push_panel}
                {desktop_panel}
            </SectionTabs>
        </SettingsPage>
    }
}
