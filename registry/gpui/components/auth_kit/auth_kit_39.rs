use gpui::{ClickEvent, Role};
use ndekoui_gpui::icons::{PauseIcon, PlayIcon, RefreshCwIcon, TriangleAlertIcon};
use ndekoui_gpui::prelude::*;

use crate::components::auth_kit::parts::account_kit::{
    ASSIGNABLE_ROLES, AccountPanel, RowText, panel_foot_look, row_look,
};
use crate::components::hooks::use_timeouts::use_timeouts;
use crate::components::lib::recipes::ControlSize;
use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::select::{
    Align, ItemLabel, Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::status_orb::{StatusOrb, StatusOrbTone};

const SYNC_MS: u64 = 1700;

const NO_ACCESS: &str = "none";

#[derive(Clone, Copy, PartialEq, Eq)]
struct Group {
    name: &'static str,
    people: usize,
    role: &'static str,
}

const GROUPS: [Group; 4] = [
    Group {
        name: "Design and research",
        people: 8,
        role: "member",
    },
    Group {
        name: "IT administrators",
        people: 2,
        role: "admin",
    },
    Group {
        name: "Accounting",
        people: 1,
        role: "viewer",
    },
    Group {
        name: "Freelancers and external partners",
        people: 5,
        role: NO_ACCESS,
    },
];

const SKIPPED: [(&str, &str); 2] = [
    ("Juno Hask", "No email in the directory"),
    ("Lena Marsh", "Same email as Priya Sandhill"),
];

type Roles = [&'static str; GROUPS.len()];

#[derive(Clone, Copy, PartialEq, Eq)]
enum SyncState {
    Idle,
    Running,
    Fresh,
    Paused,
}

fn first_roles() -> Roles {
    GROUPS.map(|group| group.role)
}

fn tone_of(sync: SyncState) -> StatusOrbTone {
    match sync {
        SyncState::Running => StatusOrbTone::Loading,
        SyncState::Paused => StatusOrbTone::Neutral,
        _ => StatusOrbTone::Success,
    }
}

fn title_of(sync: SyncState) -> &'static str {
    match sync {
        SyncState::Running => "Syncing now",
        SyncState::Paused => "Sync is paused",
        _ => "In sync",
    }
}

fn line_of(sync: SyncState) -> &'static str {
    match sync {
        SyncState::Idle => "Last run 14 minutes ago, next one in 46 minutes",
        SyncState::Running => "Reading groups and people from your directory",
        SyncState::Fresh => "Last run just now, next one in an hour",
        SyncState::Paused => "People who leave your company keep their access here",
    }
}

fn mapped_people_of(roles: &Roles) -> usize {
    let mut people = 0;
    for (index, group) in GROUPS.iter().enumerate() {
        if roles[index] != NO_ACCESS {
            people += group.people;
        }
    }
    people
}

fn unmapped_count_of(roles: &Roles) -> usize {
    roles.iter().filter(|role| **role == NO_ACCESS).count()
}

fn unmapped_line_of(count: usize) -> String {
    let groups = count_of(count, "group has", Some("groups have"));
    format!("{groups} no role. Those people cannot sign in.")
}

fn role_items() -> Vec<ItemLabel> {
    let mut items = vec![ItemLabel::new(NO_ACCESS, "No access")];
    for role in ASSIGNABLE_ROLES {
        items.push(ItemLabel::new(role.value(), role.label()));
    }
    items
}

fn role_named(value: Option<String>) -> &'static str {
    let picked = value.unwrap_or_default();
    let mut roles = ASSIGNABLE_ROLES.iter().map(|role| role.value());
    let found = roles.find(|role| *role == picked);
    found.unwrap_or(NO_ACCESS)
}

fn sync_icon_look_of(sync: SyncState) -> Look {
    if sync == SyncState::Running {
        return Look::new().size_3p5().animate(Animation::Spin);
    }
    Look::new().size_3p5()
}

struct GroupRow {
    key: Key,
    group: Group,
    role: &'static str,
    on_role: EventHandler<&'static str>,
}

component!(GroupRow);

impl GroupRow {
    #[track_caller]
    pub fn new(group: Group) -> Self {
        Self {
            key: Key::here(),
            group,
            role: "",
            on_role: Callback::new(|_| {}),
        }
    }

    pub fn role(mut self, role: &'static str) -> Self {
        self.role = role;
        self
    }

    pub fn on_role(mut self, on_role: impl Fn(&'static str) + 'static) -> Self {
        self.on_role = Callback::new(on_role);
        self
    }
}

impl RenderOnce for GroupRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            group,
            role,
            on_role,
            ..
        } = self;

        div()
            .look(row_look())
            .child(RowText::new().title(group.name).line(count_of(
                group.people,
                "person",
                Some("people"),
            )))
            .child(
                Select::new()
                    .items(role_items())
                    .value(Some(role.to_string()))
                    .on_value_change(move |value: Option<String>| on_role.call(role_named(value)))
                    .child(
                        SelectTrigger::new()
                            .look(Look::new().w(rems(7.5)).flex_shrink_0())
                            .size(ControlSize::Sm)
                            .aria_label(format!("Role for {}", group.name))
                            .child(SelectValue::new()),
                    )
                    .child(
                        SelectContent::new()
                            .align(Align::End)
                            .child(SelectItem::new().value(NO_ACCESS).child("No access"))
                            .children(ASSIGNABLE_ROLES.into_iter().map(|option| {
                                SelectItem::new()
                                    .key(option.value())
                                    .value(option.value())
                                    .child(option.label())
                            })),
                    ),
            )
    }
}

pub struct AuthKit39 {
    key: Key,
}

component!(AuthKit39);
ndekoui_gpui::default_new!(AuthKit39);

#[allow(dead_code)]
impl AuthKit39 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AuthKit39 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let sync = use_signal(window, cx, || SyncState::Idle);
        let roles = use_signal(window, cx, first_roles);
        let shows_skipped = use_signal(window, cx, || false);
        let timeouts = use_timeouts(window, cx);
        let current = sync();
        let current_roles = roles();
        let unmapped = unmapped_count_of(&current_roles);
        let mapped = mapped_people_of(&current_roles);
        let is_paused = current == SyncState::Paused;
        let is_running = current == SyncState::Running;
        let run = {
            let sync = sync.clone();
            let timeouts = timeouts.clone();
            move |_: ClickEvent| {
                sync.set(SyncState::Running);
                timeouts.schedule(
                    {
                        let sync = sync.clone();
                        move || sync.set(SyncState::Fresh)
                    },
                    SYNC_MS,
                );
            }
        };
        let toggle_pause = {
            let is_paused = is_paused.clone();
            move |_: ClickEvent| {
                if is_paused {
                    sync.set(SyncState::Running);
                    timeouts.schedule(
                        {
                            let sync = sync.clone();
                            move || sync.set(SyncState::Fresh)
                        },
                        SYNC_MS,
                    );
                    return;
                }
                timeouts.clear_all();
                sync.set(SyncState::Paused);
            }
        };

        AccountPanel::new()
            .look(Look::new().max_w(rems(42.0)))
            .title("Directory sync")
            .line("People and roles follow the groups of your company directory")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .mx_4()
                            .mb_3()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .rounded(theme().radius_lg)
                            .p_3()
                            .sm(|look| look.mx_5()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_w_0()
                                    .flex_1()
                                    .flex_basis(rems(14.0))
                                    .items_start()
                                    .gap_3(),
                            )
                            .role(Role::Status)
                            .child(StatusOrb::new().tone(tone_of(current)))
                            .child(
                                RowText::new()
                                    .title(title_of(current))
                                    .line(line_of(current)),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().gap_1p5())
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(toggle_pause)
                                    .map(|parent| {
                                        if is_paused {
                                            return parent
                                                .child(PlayIcon::new().look(Look::new().size_3p5()))
                                                .child("Resume");
                                        }
                                        parent
                                            .child(PauseIcon::new().look(Look::new().size_3p5()))
                                            .child("Pause")
                                    }),
                            )
                            .when(!is_paused, |parent| {
                                parent.child(
                                    Button::new()
                                        .look(Look::new().rounded(theme().radius_md))
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .disabled(is_running)
                                        .on_click(run)
                                        .child(
                                            RefreshCwIcon::new().look(sync_icon_look_of(current)),
                                        )
                                        .child("Sync now"),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .children_look(|look| {
                                look.not_last(|look| {
                                    look.border_b(theme().hairline).border_color(theme().border)
                                })
                            })
                            .flex()
                            .flex_col(),
                    )
                    .role(Role::List)
                    .children(GROUPS.into_iter().enumerate().map(|(index, group)| {
                        GroupRow::new(group)
                            .key(group.name)
                            .role(current_roles[index])
                            .on_role({
                                let roles = roles.clone();
                                move |role: &'static str| roles.write()[index] = role
                            })
                    })),
            )
            .child(
                Fold::new().open(unmapped > 0).child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().warning_foreground)
                                .flex()
                                .items_start()
                                .gap_2()
                                .px_4()
                                .py_3()
                                .text_xs()
                                .line_height(rems(1.0))
                                .sm(|look| look.px_5()),
                        )
                        .role(Role::Status)
                        .child(TriangleAlertIcon::new().look(Look::new().size_4().flex_shrink_0()))
                        .child(unmapped_line_of(unmapped)),
                ),
            )
            .child(
                Fold::new()
                    .open(shows_skipped())
                    .id("auth-kit-39-skipped")
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.03))
                                    .mx_4()
                                    .mb_3()
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .rounded(theme().radius_lg)
                                    .p_3()
                                    .sm(|look| look.mx_5()),
                            )
                            .role(Role::List)
                            .children(SKIPPED.into_iter().map(|(name, reason)| {
                                div()
                                    .id(name)
                                    .look(Look::new().flex().items_center().gap_3())
                                    .child(Avatar::new().look(Look::new().size_7()).seed(name))
                                    .child(RowText::new().title(name).line(reason))
                            })),
                    ),
            )
            .child(
                div()
                    .look(panel_foot_look())
                    .child(div().look(Look::new().tabular()).child(count_of(
                        mapped,
                        "person with access",
                        Some("people with access"),
                    )))
                    .child(
                        Button::new()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .aria_expanded(shows_skipped())
                            .on_click({
                                let shows_skipped = shows_skipped.clone();
                                move |_| shows_skipped.toggle()
                            })
                            .map(|parent| {
                                if shows_skipped() {
                                    return parent.child("Hide the 2 people skipped");
                                }
                                parent.child("See the 2 people skipped")
                            }),
                    ),
            )
    }
}
