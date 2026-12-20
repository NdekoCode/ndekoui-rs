use dioxus::prelude::*;
use ndekoui_dioxus::icons::{Icon, IconProps, InboxIcon, MailIcon, SmartphoneIcon};
use ndekoui_dioxus::position::Align;
use ndekoui_dioxus::use_id;

use self::parts::aside_frame::{AsideCloseButton, AsideDescription, AsidePreview, AsideTitle};
use crate::components::recipes::ControlSize;
use crate::components::animated_size::AnimatedSize;
use crate::components::checkbox::Checkbox;
use crate::components::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::switch::Switch;

/// Whether each channel is on for one event: inbox, e-mail, mobile.
type ChannelSettings = [bool; 3];

/// The settings of every event, in the order of `EventSetting::slot`.
type Settings = [ChannelSettings; 7];

struct Channel {
    label: &'static str,
    icon: Icon,
}

#[derive(PartialEq)]
struct EventSetting {
    slot: usize,
    label: &'static str,
}

#[derive(PartialEq)]
struct EventGroup {
    label: &'static str,
    events: &'static [EventSetting],
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Choice {
    value: &'static str,
    label: &'static str,
}

const CHANNELS: [Channel; 3] = [
    Channel {
        label: "Inbox",
        icon: InboxIcon,
    },
    Channel {
        label: "E-mail",
        icon: MailIcon,
    },
    Channel {
        label: "Mobile",
        icon: SmartphoneIcon,
    },
];

const GROUPS: [EventGroup; 3] = [
    EventGroup {
        label: "Tasks",
        events: &[
            EventSetting {
                slot: 0,
                label: "Assigned to me",
            },
            EventSetting {
                slot: 1,
                label: "Status changed",
            },
            EventSetting {
                slot: 2,
                label: "Due tomorrow",
            },
        ],
    },
    EventGroup {
        label: "Comments",
        events: &[
            EventSetting {
                slot: 3,
                label: "I am mentioned",
            },
            EventSetting {
                slot: 4,
                label: "Replies to me",
            },
        ],
    },
    EventGroup {
        label: "Time",
        events: &[
            EventSetting {
                slot: 5,
                label: "Timer left running",
            },
            EventSetting {
                slot: 6,
                label: "Timesheet approved",
            },
        ],
    },
];

const INITIAL_SETTINGS: Settings = [
    [true, true, true],
    [true, false, false],
    [true, true, false],
    [true, true, true],
    [true, false, true],
    [false, false, false],
    [false, false, false],
];

const HOURS: [Choice; 7] = [
    Choice {
        value: "18",
        label: "18:00",
    },
    Choice {
        value: "19",
        label: "19:00",
    },
    Choice {
        value: "20",
        label: "20:00",
    },
    Choice {
        value: "21",
        label: "21:00",
    },
    Choice {
        value: "07",
        label: "07:00",
    },
    Choice {
        value: "08",
        label: "08:00",
    },
    Choice {
        value: "09",
        label: "09:00",
    },
];

const DIGESTS: [Choice; 3] = [
    Choice {
        value: "daily",
        label: "Every day at 09:00",
    },
    Choice {
        value: "weekly",
        label: "Mondays at 09:00",
    },
    Choice {
        value: "never",
        label: "No digest",
    },
];

fn switched_on_count(settings: &Settings, group: &EventGroup) -> usize {
    let mut count = 0;
    for event in group.events {
        let channels = settings[event.slot];
        let switched_on = channels.iter().filter(|is_on| **is_on);
        count += switched_on.count();
    }
    count
}

/// The settings with `channel` of each event set to `is_on`, or every
/// channel when `channel` is `None`.
fn with_channels(
    settings: &Settings,
    slots: &[usize],
    channel: Option<usize>,
    is_on: bool,
) -> Settings {
    let mut next = *settings;
    for slot in slots {
        let Some(channel) = channel else {
            next[*slot] = [is_on; 3];
            continue;
        };
        next[*slot][channel] = is_on;
    }
    next
}

fn item_labels_of(options: &[Choice]) -> Vec<ItemLabel> {
    let labels = options
        .iter()
        .map(|option| ItemLabel::new(option.value, option.label));
    labels.collect()
}

/// The option a select value names, if any.
fn option_of(options: &[Choice], value: Option<String>) -> Option<Choice> {
    let value = value?;
    let mut candidates = options.iter();
    let found = candidates.find(|candidate| candidate.value == value);
    found.copied()
}

fn channel_glyph_of(channel: &Channel) -> Element {
    let props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };
    (channel.icon)(props)
}

#[component]
fn SmallSelect(
    label: &'static str,
    value: Signal<&'static str>,
    options: &'static [Choice],
) -> Element {
    let mut value = value;
    let items = item_labels_of(options);
    let picked = Some(Some(value().to_string()));
    let change_value = move |next_value: Option<String>| {
        let option = option_of(options, next_value);
        if let Some(option) = option {
            value.set(option.value);
        }
    };
    rsx! {
        Select { items, value: picked, on_value_change: change_value,
            SelectTrigger { size: ControlSize::Sm, aria_label: label, class: "w-auto", SelectValue {} }
            SelectContent { align: Align::End,
                for option in options {
                    SelectItem { key: "{option.value}", value: option.value, "{option.label}" }
                }
            }
        }
    }
}

/// A group's heading row, with a checkbox for all its switches, then one
/// row per event.
#[component]
fn GroupRows(group: &'static EventGroup, settings: Signal<Settings>) -> Element {
    let mut settings = settings;
    let checkbox_id = use_id();
    let total = group.events.len() * CHANNELS.len();
    let on_count = switched_on_count(&settings.read(), group);
    let is_all_on = on_count == total;
    let is_some_on = on_count > 0;
    let is_not_all_on = !is_all_on;
    let is_mixed = is_some_on && is_not_all_on;
    let toggle_group = move |_: bool| {
        let slots: Vec<usize> = group.events.iter().map(|event| event.slot).collect();
        let next = with_channels(&settings.read(), &slots, None, !is_all_on);
        settings.set(next);
    };
    let current = *settings.read();
    rsx! {
        tbody { class: "hairline-divide-y divide-border",
            tr {
                th {
                    scope: "rowgroup",
                    colspan: "4",
                    class: "pt-4 pb-1.5 text-left",
                    span { class: "flex items-center gap-2",
                        Checkbox {
                            id: "{checkbox_id}",
                            checked: is_all_on,
                            indeterminate: is_mixed,
                            on_checked_change: toggle_group,
                        }
                        label {
                            r#for: "{checkbox_id}",
                            class: "cursor-pointer text-xs font-medium",
                            "{group.label}"
                        }
                    }
                }
            }
            for event in group.events {
                tr { key: "{event.slot}",
                    th {
                        scope: "row",
                        class: "py-2 pr-2 text-left text-[13px] font-normal",
                        "{event.label}"
                    }
                    for (channel_index, channel) in CHANNELS.iter().enumerate() {
                        td {
                            key: "{channel_index}",
                            class: "w-14 py-2 text-center",
                            Switch {
                                checked: current[event.slot][channel_index],
                                on_checked_change: move |next_is_on: bool| {
                                    let next = with_channels(
                                        &settings.read(),
                                        &[event.slot],
                                        Some(channel_index),
                                        next_is_on,
                                    );
                                    settings.set(next);
                                },
                                aria_label: format!("{} in {}", event.label, channel.label),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Which events reach which channel, quiet hours and the digest.
#[component]
fn NotificationSettings() -> Element {
    let settings = use_signal(|| INITIAL_SETTINGS);
    let mut is_quiet = use_signal(|| true);
    let quiet_from = use_signal(|| "20");
    let quiet_to = use_signal(|| "08");
    let digest = use_signal(|| "daily");
    let quiet_switch_id = use_id();
    let quiet_line_id = use_id();
    let is_quiet_now = is_quiet();
    rsx! {
        div { class: "flex flex-col gap-6 p-5",
            div { class: "flex items-start gap-3",
                div { class: "flex min-w-0 flex-1 flex-col gap-1",
                    AsideTitle { "Notifications" }
                    AsideDescription { "Where each event reaches you, saved as you change it" }
                }
                AsideCloseButton {
                    label: "Close notification settings",
                    class: "-mt-1 -mr-2",
                }
            }
            table { class: "w-full border-collapse",
                thead {
                    tr {
                        th { scope: "col", class: "text-left",
                            span { class: "sr-only", "Event" }
                        }
                        for channel in CHANNELS.iter() {
                            th {
                                key: "{channel.label}",
                                scope: "col",
                                class: "text-muted-foreground w-14 pb-1 text-[11px] font-medium",
                                span { class: "flex flex-col items-center gap-1",
                                    {channel_glyph_of(channel)}
                                    "{channel.label}"
                                }
                            }
                        }
                    }
                }
                for group in GROUPS.iter() {
                    GroupRows { key: "{group.label}", group, settings }
                }
            }
            section { "aria-label": "Quiet hours", class: "flex flex-col",
                div { class: "flex items-start gap-3",
                    div { class: "flex min-w-0 flex-1 flex-col gap-0.5",
                        label {
                            r#for: "{quiet_switch_id}",
                            class: "text-sm font-medium",
                            "Quiet hours"
                        }
                        p {
                            id: "{quiet_line_id}",
                            class: "text-muted-foreground text-xs",
                            "Mobile stays silent, the inbox keeps everything"
                        }
                    }
                    Switch {
                        id: "{quiet_switch_id}",
                        checked: is_quiet_now,
                        on_checked_change: move |next: bool| is_quiet.set(next),
                        aria_describedby: "{quiet_line_id}",
                    }
                }
                AnimatedSize {
                    if is_quiet_now {
                        div { class: "flex items-center gap-2 pt-3 text-[13px]",
                            span { class: "text-muted-foreground", "From" }
                            SmallSelect {
                                label: "Quiet hours start",
                                value: quiet_from,
                                options: &HOURS,
                            }
                            span { class: "text-muted-foreground", "to" }
                            SmallSelect {
                                label: "Quiet hours end",
                                value: quiet_to,
                                options: &HOURS,
                            }
                        }
                    }
                }
            }
            section {
                "aria-label": "Digest",
                class: "flex items-center justify-between gap-3",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h3 { class: "text-sm font-medium", "Digest" }
                    p { class: "text-muted-foreground text-xs", "What you missed, in one e-mail" }
                }
                SmallSelect {
                    label: "Digest frequency",
                    value: digest,
                    options: &DIGESTS,
                }
            }
        }
    }
}

fn notification_settings(_: ()) -> Element {
    rsx! {
        NotificationSettings {}
    }
}

/// Notification settings: a switch per event and channel, quiet hours and
/// a digest.
#[component]
pub fn Aside04() -> Element {
    rsx! {
        AsidePreview {
            trigger_label: "Open notification settings",
            content: notification_settings,
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
