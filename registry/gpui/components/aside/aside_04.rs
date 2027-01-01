use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{Icon, InboxIcon, MailIcon, SmartphoneIcon};
use ndekoui_gpui::position::Align;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::select::{
    ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;

use super::parts::aside_frame::{AsideCloseButton, AsideDescription, AsidePreview, AsideTitle};

type ChannelSettings = [bool; 3];

type Settings = [ChannelSettings; 7];

struct Channel {
    label: &'static str,
    icon: Icon,
}

#[derive(PartialEq, Clone)]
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

fn option_of(options: &[Choice], value: Option<String>) -> Option<Choice> {
    let value = value?;
    let mut candidates = options.iter();
    let found = candidates.find(|candidate| candidate.value == value);
    found.copied()
}

fn channel_glyph_of(channel: &Channel) -> AnyElement {
    (channel.icon)
        .draw()
        .look(Look::new().size_4())
        .into_any_element()
}

struct SmallSelect {
    key: Key,
    label: &'static str,
    value: Signal<&'static str>,
    options: &'static [Choice],
}

component!(SmallSelect);

impl SmallSelect {
    #[track_caller]
    pub fn new(value: Signal<&'static str>, options: &'static [Choice]) -> Self {
        Self {
            key: Key::here(),
            label: "",
            value,
            options,
        }
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }
}

impl RenderOnce for SmallSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            label,
            value,
            options,
            ..
        } = self;

        let items = item_labels_of(options);
        let picked = Some(value().to_string());
        let change_value = {
            let options = options;
            move |next_value: Option<String>| {
                let option = option_of(options, next_value);
                if let Some(option) = option {
                    value.set(option.value);
                }
            }
        };
        Select::new()
            .items(items)
            .value(picked)
            .on_value_change(change_value)
            .child(
                SelectTrigger::new()
                    .look(Look::new().w_auto())
                    .size(ControlSize::Sm)
                    .aria_label(label)
                    .child(SelectValue::new()),
            )
            .child(
                SelectContent::new()
                    .align(Align::End)
                    .children(options.iter().map(|option| {
                        SelectItem::new()
                            .key(option.value)
                            .value(option.value)
                            .child(option.label)
                    })),
            )
    }
}

struct GroupRows {
    key: Key,
    group: &'static EventGroup,
    settings: Signal<Settings>,
}

component!(GroupRows);

impl GroupRows {
    #[track_caller]
    pub fn new(group: &'static EventGroup, settings: Signal<Settings>) -> Self {
        Self {
            key: Key::here(),
            group,
            settings,
        }
    }
}

impl RenderOnce for GroupRows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            group, settings, ..
        } = self;

        let settings = settings;
        let checkbox_id = use_id(window, cx);
        let total = group.events.len() * CHANNELS.len();
        let on_count = switched_on_count(&settings.read(), group);
        let is_all_on = on_count == total;
        let is_some_on = on_count > 0;
        let is_not_all_on = !is_all_on;
        let is_mixed = is_some_on && is_not_all_on;
        let toggle_group = {
            let group = group;
            let is_all_on = is_all_on.clone();
            let settings = settings.clone();
            move |_: bool| {
                let slots: Vec<usize> = group.events.iter().map(|event| event.slot).collect();
                let next = with_channels(&settings.read(), &slots, None, !is_all_on);
                settings.set(next);
            }
        };
        let current = *settings.read();
        html::table_part()
            .look(Look::new().children_look(|look| {
                look.not_last(|look| look.border_b(theme().hairline).border_color(theme().border))
            }))
            .child(
                html::table_row().child(
                    html::table_cell()
                        .look(Look::new().pt_4().pb_1p5().text_left())
                        .colspan(4)
                        .child(
                            div()
                                .look(Look::new().flex().items_center().gap_2())
                                .child(
                                    Checkbox::new()
                                        .id(checkbox_id.clone())
                                        .checked(is_all_on)
                                        .indeterminate(is_mixed)
                                        .on_checked_change(toggle_group),
                                )
                                .child(
                                    html::label()
                                        .look(
                                            Look::new()
                                                .cursor_pointer()
                                                .text_xs()
                                                .line_height(rems(1.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .r#for(checkbox_id)
                                        .child(group.label),
                                ),
                        ),
                ),
            )
            .children(group.events.iter().map(|event| {
                html::table_row()
                    .key(event.slot)
                    .child(
                        html::table_cell()
                            .look(
                                Look::new()
                                    .py_2()
                                    .pr_2()
                                    .text_left()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::NORMAL),
                            )
                            .child(event.label),
                    )
                    .children(CHANNELS.iter().enumerate().map(|(channel_index, channel)| {
                        html::table_cell()
                            .key(channel_index)
                            .look(Look::new().w(rems(3.5)).py_2p5().text_center())
                            .child(
                                Switch::new()
                                    .checked(current[event.slot][channel_index])
                                    .on_checked_change({
                                        let event = event.clone();
                                        let settings = settings.clone();
                                        move |next_is_on: bool| {
                                            let next = with_channels(
                                                &settings.read(),
                                                &[event.slot],
                                                Some(channel_index),
                                                next_is_on,
                                            );
                                            settings.set(next);
                                        }
                                    })
                                    .aria_label(format!("{} in {}", event.label, channel.label)),
                            )
                    }))
            }))
    }
}

struct NotificationSettings {
    key: Key,
}

component!(NotificationSettings);

impl NotificationSettings {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for NotificationSettings {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let settings = use_signal(window, cx, || INITIAL_SETTINGS);
        let is_quiet = use_signal(window, cx, || true);
        let quiet_from = use_signal(window, cx, || "20");
        let quiet_to = use_signal(window, cx, || "08");
        let digest = use_signal(window, cx, || "daily");
        let quiet_switch_id = use_id(window, cx);
        let is_quiet_now = is_quiet();
        div()
            .look(Look::new().flex().flex_col().gap_6().p_5())
            .child(
                div()
                    .look(Look::new().flex().items_start().gap_3())
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                            .child(AsideTitle::new().child("Notifications"))
                            .child(
                                AsideDescription::new()
                                    .child("Where each event reaches you, saved as you change it"),
                            ),
                    )
                    .child(
                        AsideCloseButton::new()
                            .look(Look::new().mt_neg_1().mr_neg_2())
                            .label("Close notification settings"),
                    ),
            )
            .child(
                html::table()
                    .look(Look::new().w_full())
                    .child(
                        html::table_part().child(
                            html::table_row()
                                .child(
                                    html::table_cell()
                                        .look(Look::new().text_left())
                                        .child(div().look(Look::new().sr_only()).child("Event")),
                                )
                                .children(CHANNELS.iter().map(|channel| {
                                    html::table_cell()
                                        .key(channel.label)
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .w(rems(3.5))
                                                .pb_1()
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .flex_col()
                                                        .items_center()
                                                        .gap_1(),
                                                )
                                                .child(channel_glyph_of(channel))
                                                .child(channel.label),
                                        )
                                })),
                        ),
                    )
                    .children(
                        GROUPS
                            .iter()
                            .map(|group| GroupRows::new(group, settings).key(group.label)),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::Region)
                    .aria_label("Quiet hours")
                    .child(
                        div()
                            .look(Look::new().flex().items_start().gap_3())
                            .child(
                                div()
                                    .look(
                                        Look::new().flex().min_w_0().flex_1().flex_col().gap_0p5(),
                                    )
                                    .child(
                                        html::label()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .r#for(quiet_switch_id.clone())
                                            .child("Quiet hours"),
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
                                                "Mobile stays silent, the inbox keeps everything",
                                            ),
                                    ),
                            )
                            .child(
                                Switch::new()
                                    .id(quiet_switch_id)
                                    .checked(is_quiet_now)
                                    .on_checked_change(move |next: bool| is_quiet.set(next)),
                            ),
                    )
                    .child(AnimatedSize::new().when(is_quiet_now, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .pt_3()
                                        .text_size(px(13.0)),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child("From"),
                                )
                                .child(
                                    SmallSelect::new(quiet_from, &HOURS).label("Quiet hours start"),
                                )
                                .child(
                                    div()
                                        .look(Look::new().text_color(theme().muted_foreground))
                                        .child("to"),
                                )
                                .child(SmallSelect::new(quiet_to, &HOURS).label("Quiet hours end")),
                        )
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().items_center().justify_between().gap_3())
                    .role(Role::Region)
                    .aria_label("Digest")
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().flex_col().gap_0p5())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Digest"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("What you missed, in one e-mail"),
                            ),
                    )
                    .child(SmallSelect::new(digest, &DIGESTS).label("Digest frequency")),
            )
    }
}

fn notification_settings(_: ()) -> AnyElement {
    NotificationSettings::new().into_any_element()
}

pub struct Aside04 {
    key: Key,
}

component!(Aside04);
ndekoui_gpui::default_new!(Aside04);

#[allow(dead_code)]
impl Aside04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Aside04 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        AsidePreview::new(notification_settings).trigger_label("Open notification settings")
    }
}
