use leptos::prelude::*;
use ndekoui_leptos::icons::{Icon, IconProps, InboxIcon, MailIcon, SmartphoneIcon};
use ndekoui_leptos::position::Align;
use ndekoui_leptos::use_id;

use super::parts::aside_frame::{AsideCloseButton, AsideDescription, AsidePreview, AsideTitle};
use crate::components::lib::recipes::ControlSize;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

/// Whether each channel is on for one event: inbox, e-mail, mobile.
type ChannelSettings = [bool; 3];

/// The settings of every event, in the order of `EventSetting::slot`.
type Settings = [ChannelSettings; 7];

struct Channel {
    label: &'static str,
    icon: Icon,
}

struct EventSetting {
    slot: usize,
    label: &'static str,
}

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

fn channel_glyph_of(channel: &Channel) -> AnyView {
    let props = IconProps::builder().class("size-4").build();
    (channel.icon)(props)
}

#[component]
fn SmallSelect(
    label: &'static str,
    value: RwSignal<&'static str>,
    options: &'static [Choice],
) -> impl IntoView {
    let items = item_labels_of(options);
    let picked = Signal::derive(move || {
        let current = value.get().to_string();
        Some(Some(current))
    });
    let change_value = move |next_value: Option<String>| {
        let option = option_of(options, next_value);
        if let Some(option) = option {
            value.set(option.value);
        }
    };
    let rows = move || {
        let rows = options
            .iter()
            .map(|option| view! { <SelectItem value=option.value>{option.label}</SelectItem> });
        rows.collect_view()
    };
    view! {
        <Select items=items value=picked on_value_change=change_value>
            <SelectTrigger size=ControlSize::Sm attr:aria-label=label class="w-auto">
                <SelectValue />
            </SelectTrigger>
            <SelectContent align=Align::End>{rows}</SelectContent>
        </Select>
    }
}

/// One channel's switch for one event.
#[component]
fn ChannelSwitch(
    settings: RwSignal<Settings>,
    event: &'static EventSetting,
    channel_index: usize,
) -> impl IntoView {
    let channel = &CHANNELS[channel_index];
    let is_on = Signal::derive(move || settings.with(|all| all[event.slot][channel_index]));
    let change = move |next_is_on: bool| {
        settings.update(|all| {
            let next = with_channels(all, &[event.slot], Some(channel_index), next_is_on);
            *all = next;
        });
    };
    let label = format!("{} in {}", event.label, channel.label);
    view! {
        <td class="w-14 py-2 text-center">
            <Switch checked=is_on on_checked_change=change attr:aria-label=label />
        </td>
    }
}

/// A group's heading row, with a checkbox for all its switches, then one
/// row per event.
#[component]
fn GroupRows(group: &'static EventGroup, settings: RwSignal<Settings>) -> impl IntoView {
    let checkbox_id = use_id();
    let total = group.events.len() * CHANNELS.len();
    let on_count = Signal::derive(move || settings.with(|all| switched_on_count(all, group)));
    let is_all_on = Signal::derive(move || on_count.get() == total);
    let is_mixed = Signal::derive(move || {
        let is_some_on = on_count.get() > 0;
        let is_not_all_on = !is_all_on.get();
        is_some_on && is_not_all_on
    });
    let toggle_group = move |_: bool| {
        let slots: Vec<usize> = group.events.iter().map(|event| event.slot).collect();
        let is_on = !is_all_on.get_untracked();
        settings.update(|all| {
            let next = with_channels(all, &slots, None, is_on);
            *all = next;
        });
    };
    let rows = group
        .events
        .iter()
        .map(|event| {
            let switches = (0..CHANNELS.len())
                .map(|channel_index| {
                    view! {
                        <ChannelSwitch settings=settings event=event channel_index=channel_index />
                    }
                })
                .collect_view();
            view! {
                <tr>
                    <th scope="row" class="py-2 pr-2 text-left text-[13px] font-normal">
                        {event.label}
                    </th>
                    {switches}
                </tr>
            }
        })
        .collect_view();
    view! {
        <tbody class="hairline-divide-y divide-border">
            <tr>
                <th scope="rowgroup" colspan="4" class="pt-4 pb-1.5 text-left">
                    <span class="flex items-center gap-2">
                        <Checkbox
                            id=checkbox_id.clone()
                            checked=is_all_on
                            indeterminate=is_mixed
                            on_checked_change=toggle_group
                        />
                        <label for=checkbox_id class="cursor-pointer text-xs font-medium">
                            {group.label}
                        </label>
                    </span>
                </th>
            </tr>
            {rows}
        </tbody>
    }
    .into_any()
}

/// Which events reach which channel, quiet hours and the digest.
#[component]
fn NotificationSettings() -> impl IntoView {
    let settings = RwSignal::new(INITIAL_SETTINGS);
    let is_quiet = RwSignal::new(true);
    let quiet_from = RwSignal::new("20");
    let quiet_to = RwSignal::new("08");
    let digest = RwSignal::new("daily");
    let quiet_switch_id = use_id();
    let quiet_line_id = use_id();
    let channel_heads = CHANNELS
        .iter()
        .map(|channel| {
            view! {
                <th scope="col" class="text-muted-foreground w-14 pb-1 text-[11px] font-medium">
                    <span class="flex flex-col items-center gap-1">
                        {channel_glyph_of(channel)} {channel.label}
                    </span>
                </th>
            }
        })
        .collect_view();
    let groups = move || {
        let groups = GROUPS
            .iter()
            .map(|group| view! { <GroupRows group=group settings=settings /> });
        groups.collect_view()
    };
    let quiet_range = move || {
        let is_shown = is_quiet.get();
        is_shown.then(|| {
            view! {
                <div class="flex items-center gap-2 pt-3 text-[13px]">
                    <span class="text-muted-foreground">"From"</span>
                    <SmallSelect label="Quiet hours start" value=quiet_from options=&HOURS />
                    <span class="text-muted-foreground">"to"</span>
                    <SmallSelect label="Quiet hours end" value=quiet_to options=&HOURS />
                </div>
            }
        })
    };
    let header = view! {
        <div class="flex items-start gap-3">
            <div class="flex min-w-0 flex-1 flex-col gap-1">
                <AsideTitle>"Notifications"</AsideTitle>
                <AsideDescription>"Where each event reaches you, saved as you change it"</AsideDescription>
            </div>
            <AsideCloseButton label="Close notification settings" class="-mt-1 -mr-2" />
        </div>
    }
    .into_any();
    let table = view! {
        <table class="w-full border-collapse">
            <thead>
                <tr>
                    <th scope="col" class="text-left">
                        <span class="sr-only">"Event"</span>
                    </th>
                    {channel_heads}
                </tr>
            </thead>
            {groups}
        </table>
    }
    .into_any();
    let quiet_hours = view! {
        <section aria-label="Quiet hours" class="flex flex-col">
            <div class="flex items-start gap-3">
                <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                    <label for=quiet_switch_id.clone() class="text-sm font-medium">
                        "Quiet hours"
                    </label>
                    <p id=quiet_line_id.clone() class="text-muted-foreground text-xs">
                        "Mobile stays silent, the inbox keeps everything"
                    </p>
                </div>
                <Switch
                    id=quiet_switch_id
                    checked=is_quiet
                    on_checked_change=move |next: bool| is_quiet.set(next)
                    attr:aria-describedby=quiet_line_id
                />
            </div>
            <AnimatedSize>{quiet_range}</AnimatedSize>
        </section>
    }
    .into_any();
    view! {
        <div class="flex flex-col gap-6 p-5">
            {header}
            {table}
            {quiet_hours}
            <section aria-label="Digest" class="flex items-center justify-between gap-3">
                <div class="flex min-w-0 flex-col gap-0.5">
                    <h3 class="text-sm font-medium">"Digest"</h3>
                    <p class="text-muted-foreground text-xs">"What you missed, in one e-mail"</p>
                </div>
                <SmallSelect label="Digest frequency" value=digest options=&DIGESTS />
            </section>
        </div>
    }
}

/// Notification settings: a switch per event and channel, quiet hours and
/// a digest.
#[component]
pub fn Aside04() -> impl IntoView {
    view! {
        <AsidePreview trigger_label="Open notification settings">
            <NotificationSettings />
        </AsidePreview>
    }
}
