use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{ChevronDownIcon, InfoIcon};
use ndekoui_gpui::motion::{CubicBezier, PresenceMotion, Target, Transition, use_presence};
use ndekoui_gpui::number_format::{
    Currency, NumberFormat, NumberFormatOptions, NumberLocale, NumberStyle,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::checkbox::Checkbox;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Active,
    Inactive,
    Pending,
}

#[derive(Clone)]
struct Account {
    id: &'static str,
    name: &'static str,
    email: &'static str,
    location: &'static str,
    status: Status,
    balance: i32,
    note: Option<&'static str>,
}

const ACCOUNTS: &[Account] = &[
    Account {
        id: "1",
        name: "Jordan Hayes",
        email: "jordan.hayes@example.com",
        location: "Toronto, Canada",
        status: Status::Active,
        balance: 1250,
        note: Some("Asked to move the renewal to the first week of December."),
    },
    Account {
        id: "2",
        name: "Anna Novak",
        email: "anna.novak@example.com",
        location: "Prague, Czechia",
        status: Status::Active,
        balance: 600,
        note: None,
    },
    Account {
        id: "3",
        name: "Kenji Watanabe",
        email: "kenji.watanabe@example.com",
        location: "Osaka, Japan",
        status: Status::Inactive,
        balance: 650,
        note: Some("Paused the account while the team is reorganised. Check in again in January."),
    },
    Account {
        id: "4",
        name: "Lina Haddad",
        email: "lina.haddad@example.com",
        location: "Lyon, France",
        status: Status::Active,
        balance: 0,
        note: None,
    },
    Account {
        id: "5",
        name: "Ama Mensah",
        email: "ama.mensah@example.com",
        location: "Accra, Ghana",
        status: Status::Pending,
        balance: -1000,
        note: Some("The last invoice bounced. A new card was requested on the billing page."),
    },
];

const COLUMN_COUNT: usize = 7;

fn expander_look() -> Look {
    Look::new().w_px().py_0().pr_0()
}

fn text_look() -> Look {
    Look::new().whitespace_nowrap()
}

fn figure_look() -> Look {
    Look::new().text_right().tabular()
}

const EASE_OUT_STRONG: CubicBezier = CubicBezier::new(0.23, 1.0, 0.32, 1.0);

const INSTANT: Transition = Transition::tween(0.0, EASE_OUT_STRONG);

const NOTE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: Transition::tween(0.2, EASE_OUT_STRONG),
    delay: 0.0,
    exit_transition: Transition::tween(0.12, EASE_OUT_STRONG),
    exit_delay: 0.0,
};

const INSTANT_VARIANTS: PresenceMotion = PresenceMotion {
    transition: INSTANT,
    exit_transition: INSTANT,
    ..NOTE_VARIANTS
};

fn all_ids() -> Vec<String> {
    ACCOUNTS
        .iter()
        .map(|account| account.id.to_string())
        .collect::<Vec<String>>()
}

fn row_look_of(can_expand: bool) -> Look {
    if can_expand {
        return Look::new().border_b_0();
    }
    Look::new()
}

fn status_variants_of(status: Status) -> BadgeVariant {
    match status {
        Status::Active => BadgeVariant::Success,
        Status::Inactive => BadgeVariant::Secondary,
        Status::Pending => BadgeVariant::Warning,
    }
}

fn status_text(status: Status) -> &'static str {
    match status {
        Status::Active => "Active",
        Status::Inactive => "Inactive",
        Status::Pending => "Pending",
    }
}

fn currency(value: f64) -> String {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn expand_label_of(is_expanded: bool, name: &str) -> String {
    if is_expanded {
        return format!("Hide the note on {name}");
    }
    format!("Show the note on {name}")
}

fn note_variants_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return INSTANT_VARIANTS;
    }
    NOTE_VARIANTS
}

fn toggled(ids: &[String], id: &str, is_in: bool) -> Vec<String> {
    let others = ids
        .iter()
        .filter(|entry| **entry != id)
        .cloned()
        .collect::<Vec<String>>();
    if is_in {
        return [others, vec![id.to_string()]].concat();
    }
    others
}

#[allow(dead_code)]
struct NoteRow {
    key: Key,
    note: &'static str,
    is_expanded: bool,
    is_selected: bool,
}

component!(NoteRow);

#[allow(dead_code)]
impl NoteRow {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            note: "",
            is_expanded: false,
            is_selected: false,
        }
    }

    pub fn note(mut self, note: &'static str) -> Self {
        self.note = note;
        self
    }

    pub fn is_expanded(mut self, is_expanded: bool) -> Self {
        self.is_expanded = is_expanded;
        self
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }
}

impl RenderOnce for NoteRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            note, is_expanded, ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let variants = note_variants_of(should_reduce_motion());
        let presence = use_presence(window, cx, is_expanded, variants);
        TableRow::new()
            .look(Look::new().hover(|look| look.bg(transparent_black())))
            .child(
                TableCell::new()
                    .look(Look::new().p_0())
                    .colspan(COLUMN_COUNT)
                    .child(
                        AnimatedSize::new()
                            .look(Look::new().mx_0())
                            .content_look(Look::new().px_0())
                            .when(presence.is_mounted(), |parent| {
                                parent.child(
                                    div()
                                        .look(cn([
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .flex()
                                                .items_start()
                                                .gap_3()
                                                .px_3()
                                                .pb_3(),
                                            presence.look(),
                                        ]))
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .flex()
                                                        .h_5()
                                                        .w_7()
                                                        .flex_shrink_0()
                                                        .items_center()
                                                        .justify_center(),
                                                )
                                                .data("aria-hidden", true)
                                                .child(InfoIcon::new().look(Look::new().size_4())),
                                        )
                                        .child(
                                            div().look(Look::new().text_size(px(13.0))).child(note),
                                        )
                                        .carried(presence),
                                )
                            }),
                    ),
            )
    }
}

pub struct Table17 {
    key: Key,
}

component!(Table17);
ndekoui_gpui::default_new!(Table17);

#[allow(dead_code)]
impl Table17 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Table17 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let selected_ids: Signal<Vec<String>> = use_signal(window, cx, Vec::new);
        let expanded_ids: Signal<Vec<String>> = use_signal(window, cx, Vec::new);
        let selected_count = selected_ids().len();
        let is_all_selected = selected_count == ACCOUNTS.len();
        let has_selection = selected_count > 0;
        let is_partly_selected = has_selection && !is_all_selected;
        let toggle_all = {
            let selected_ids = selected_ids.clone();
            move |checked: bool| {
                if checked {
                    selected_ids.set(all_ids());
                    return;
                }
                selected_ids.set(Vec::new());
            }
        };
        div().look(Look::new().w_full()).child(
            Table::new()
                .child(
                    TableHeader::new().child(
                        TableRow::new()
                            .look(Look::new().hover(|look| look.bg(transparent_black())))
                            .child(
                                TableHead::new()
                                    .look(expander_look())
                                    .child(div().look(Look::new().sr_only()).child("Notes")),
                            )
                            .child(
                                TableHead::new().look(text_look()).child(
                                    Checkbox::new()
                                        .checked(is_all_selected)
                                        .indeterminate(is_partly_selected)
                                        .on_checked_change(toggle_all)
                                        .aria_label("Select all rows"),
                                ),
                            )
                            .child(TableHead::new().look(text_look()).child("Name"))
                            .child(TableHead::new().look(text_look()).child("Email"))
                            .child(TableHead::new().look(text_look()).child("Location"))
                            .child(TableHead::new().look(text_look()).child("Status"))
                            .child(TableHead::new().look(figure_look()).child("Balance")),
                    ),
                )
                .child(TableBody::new().children(ACCOUNTS.iter().map(|account| {
                    let is_selected = selected_ids().iter().any(|entry| entry == account.id);
                    let is_expanded = expanded_ids().iter().any(|entry| entry == account.id);
                    let toggle_expanded = {
                        let account = account.clone();
                        let expanded_ids = expanded_ids.clone();
                        let is_expanded = is_expanded.clone();
                        move |_| {
                            expanded_ids.with_mut(|current| {
                                *current = toggled(current, account.id, !is_expanded);
                            });
                        }
                    };
                    let toggle_one = {
                        let account = account.clone();
                        let selected_ids = selected_ids.clone();
                        move |checked: bool| {
                            selected_ids.with_mut(|current| {
                                *current = toggled(current, account.id, checked);
                            });
                        }
                    };
                    let can_expand = account.note.is_some();
                    Roots::new()
                        .child(
                            TableRow::new()
                                .key(account.id)
                                .look(row_look_of(can_expand))
                                .child(TableCell::new().look(expander_look()).when(
                                    can_expand,
                                    |parent| {
                                        parent.child(
                                            Button::new()
                                                .look(
                                                    Look::new()
                                                        .text_color(theme().muted_foreground)
                                                        .hover(|look| {
                                                            look.text_color(theme().foreground)
                                                        }),
                                                )
                                                .variant(ButtonVariant::Ghost)
                                                .size(ButtonSize::IconSm)
                                                .on_click(toggle_expanded)
                                                .aria_expanded(is_expanded)
                                                .aria_label(expand_label_of(
                                                    is_expanded,
                                                    account.name,
                                                ))
                                                .child(
                                                    ChevronDownIcon::new().look(
                                                        Look::new()
                                                            .transition(
                                                                Moves::MOVE,
                                                                200,
                                                                Curve::OutStrong,
                                                            )
                                                            .group_data(
                                                                "button",
                                                                "aria-expanded",
                                                                |look| look.rotate(180.0),
                                                            ),
                                                    ),
                                                ),
                                        )
                                    },
                                ))
                                .child(
                                    TableCell::new().look(text_look()).child(
                                        Checkbox::new()
                                            .checked(is_selected)
                                            .on_checked_change(toggle_one)
                                            .aria_label(format!("Select {}", account.name)),
                                    ),
                                )
                                .child(
                                    TableCell::new().look(text_look()).child(
                                        div()
                                            .look(Look::new().font_weight(FontWeight::MEDIUM))
                                            .child(account.name),
                                    ),
                                )
                                .child(
                                    TableCell::new().look(text_look()).child(
                                        div()
                                            .look(Look::new().text_color(theme().muted_foreground))
                                            .child(account.email),
                                    ),
                                )
                                .child(TableCell::new().look(text_look()).child(account.location))
                                .child(
                                    TableCell::new().look(text_look()).child(
                                        Badge::new()
                                            .variant(status_variants_of(account.status))
                                            .child(status_text(account.status)),
                                    ),
                                )
                                .child(
                                    TableCell::new()
                                        .look(figure_look())
                                        .child(currency(f64::from(account.balance))),
                                ),
                        )
                        .when_some(account.note, |parent, note| {
                            parent.child(
                                NoteRow::new()
                                    .note(note)
                                    .is_expanded(is_expanded)
                                    .is_selected(is_selected),
                            )
                        })
                        .into_any_element()
                }))),
        )
    }
}
