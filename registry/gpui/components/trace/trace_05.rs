use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::icons::{LockIcon, MegaphoneIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::switch::Switch;
use crate::components::ui::textarea::Textarea;

use super::parts::looks::card_look;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Stage {
    Looking,
    Found,
    Watching,
    Solved,
}

const STAGES: [Stage; 4] = [Stage::Looking, Stage::Found, Stage::Watching, Stage::Solved];

impl Stage {
    fn name(self) -> &'static str {
        match self {
            Stage::Looking => "Looking into it",
            Stage::Found => "Cause found",
            Stage::Watching => "Watching",
            Stage::Solved => "Solved",
        }
    }

    fn variant(self) -> BadgeVariant {
        match self {
            Stage::Looking => BadgeVariant::Destructive,
            Stage::Found => BadgeVariant::Warning,
            Stage::Watching => BadgeVariant::Info,
            Stage::Solved => BadgeVariant::Success,
        }
    }
}

fn stage_named(name: &str) -> Option<Stage> {
    let mut stages = STAGES.into_iter();
    stages.find(|stage| stage.name() == name)
}

#[derive(Clone, Debug, PartialEq)]
struct Entry {
    id: usize,
    minute: usize,
    author: &'static str,
    text: String,
    stage: Option<Stage>,
    is_public: bool,
}

fn entry(id: usize, minute: usize, author: &'static str, text: &str) -> Entry {
    Entry {
        id,
        minute,
        author,
        text: text.to_string(),
        stage: None,
        is_public: false,
    }
}

fn first_entries() -> Vec<Entry> {
    vec![
        Entry {
            stage: Some(Stage::Looking),
            is_public: true,
            ..entry(
                0,
                0,
                "Milo Brandt",
                "New orders are refused with an empty page.",
            )
        },
        entry(
            1,
            6,
            "Suri Okafor",
            "The payment service answers, but after 40 seconds.",
        ),
        entry(
            2,
            15,
            "Milo Brandt",
            "Turned the card form off. Orders go through with payment at the door.",
        ),
        Entry {
            stage: Some(Stage::Found),
            is_public: true,
            ..entry(
                3,
                31,
                "Suri Okafor",
                "The bank changed its address last night. Our list was a day old.",
            )
        },
        Entry {
            stage: Some(Stage::Watching),
            is_public: true,
            ..entry(
                4,
                52,
                "Ines Varga",
                "The new address is in place and the card form is back.",
            )
        },
    ]
}

const FIRST_MINUTE: usize = 7 * 60 + 12;

const STEP_MINUTES: usize = 9;

fn line_look() -> Look {
    Look::new()
        .bg(theme().border)
        .absolute()
        .top_7()
        .bottom_0()
        .left(px(11.0))
        .w_px()
        .group_data("entry", "last", |look| look.hidden())
}

fn dot_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .text_color(theme().muted_foreground)
        .relative()
        .z(10)
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .svg_look(|look| look.size_3())
}

#[derive(Clone, Debug, PartialEq)]
struct Incident {
    entries: Vec<Entry>,
    only_public: bool,
    draft: String,
    stage: Stage,
    is_public: bool,
}

impl Incident {
    fn new() -> Self {
        Self {
            entries: first_entries(),
            only_public: false,
            draft: String::new(),
            stage: Stage::Watching,
            is_public: true,
        }
    }

    fn stage_now(&self) -> Stage {
        let mut entries = self.entries.iter().rev();
        let found = entries.find_map(|entry| entry.stage);
        found.unwrap_or(Stage::Looking)
    }

    fn last_minute(&self) -> usize {
        self.entries
            .last()
            .map(|entry| entry.minute)
            .unwrap_or_default()
    }

    fn duration_text(&self) -> String {
        let minutes = self.last_minute();
        if self.stage_now() == Stage::Solved {
            return format!("Lasted {minutes} minutes");
        }
        format!("Open for {minutes} minutes")
    }

    fn shown(&self) -> Vec<Entry> {
        let mut shown = self.entries.clone();
        shown.retain(|entry| entry.is_public || !self.only_public);
        shown
    }

    fn can_post(&self) -> bool {
        !self.draft.trim().is_empty()
    }

    fn post(&mut self) {
        if !self.can_post() {
            return;
        }
        let stage = Some(self.stage).filter(|stage| *stage != self.stage_now());
        let minute = self.last_minute() + STEP_MINUTES;
        let text = self.draft.trim().to_string();
        self.entries.push(Entry {
            id: self.entries.len(),
            minute,
            author: "Ines Varga",
            text,
            stage,
            is_public: self.is_public,
        });
        self.draft = String::new();
    }
}

fn clock_of(minute: usize) -> String {
    let total = FIRST_MINUTE + minute;
    let hours = total / 60 % 24;
    let minutes = total % 60;
    format!("{hours:02}:{minutes:02}")
}

fn segments() -> Vec<Segment> {
    vec![
        Segment::new("all", "Everything"),
        Segment::new("public", "Public updates"),
    ]
}

fn segment_of(only_public: bool) -> String {
    if only_public {
        return "public".to_string();
    }
    "all".to_string()
}

struct EntryView {
    key: Key,
    entry: Entry,
}

component!(EntryView);

impl EntryView {
    #[track_caller]
    pub fn new(entry: Entry) -> Self {
        Self {
            key: Key::here(),
            entry,
        }
    }
}

impl RenderOnce for EntryView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { entry, .. } = self;

        let author = entry.author;
        let is_public = entry.is_public;
        let has_stage = entry.stage.is_some();
        let stage = entry.stage.unwrap_or(Stage::Looking);
        div()
            .look(
                Look::new()
                    .group("entry")
                    .relative()
                    .flex()
                    .gap_3()
                    .pb_6()
                    .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
                    .last(|look| look.pb_0())
                    .motion_reduce(|look| look.transition_moves(Moves::OPACITY))
                    .starting(|look| look.translate_y(rems(-0.5)).opacity(0.0)),
            )
            .child(div().look(line_look()).data("aria-hidden", true))
            .child(div().look(dot_look()).map(|parent| {
                if is_public {
                    return parent.child(MegaphoneIcon::new());
                }
                parent.child(LockIcon::new())
            }))
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_6()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_2(),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(author),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .child(clock_of(entry.minute)),
                            )
                            .when(has_stage, |parent| {
                                parent.child(
                                    Badge::new().variant(stage.variant()).child(stage.name()),
                                )
                            })
                            .child(div().look(Look::new().sr_only()).map(|parent| {
                                if is_public {
                                    return parent.child("Public update");
                                }
                                parent.child("Team note")
                            })),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_size(px(13.0)),
                            )
                            .child(entry.text.clone()),
                    ),
            )
    }
}

pub struct Trace05 {
    key: Key,
}

component!(Trace05);
ndekoui_gpui::default_new!(Trace05);

#[allow(dead_code)]
impl Trace05 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Trace05 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let incident = use_signal(window, cx, Incident::new);
        let submit = {
            let incident = incident.clone();
            move |_: FormEvent| {
                prevent_default();
                incident.write().post();
            }
        };
        let choose_stage = {
            let incident = incident.clone();
            move |next: Option<String>| {
                let stage = next.and_then(|next| stage_named(&next));
                if let Some(stage) = stage {
                    incident.write().stage = stage;
                }
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(36.0))]))
            .role(Role::Region)
            .aria_label("Incident")
            .child(
                div()
                    .look(
                        Look::new()
                            .hairline_b()
                            .border_color(theme().border)
                            .flex()
                            .flex_col()
                            .gap_2()
                            .p_4(),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().items_center().justify_between().gap_2())
                            .children([incident.read().stage_now()].into_iter().map(|stage| {
                                Badge::new()
                                    .key(format!("{stage:?}"))
                                    .variant(stage.variant())
                                    .child(stage.name())
                            }))
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .role(Role::Status)
                                    .child(incident.read().duration_text()),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_base()
                                    .line_height(rems(1.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .balance(),
                            )
                            .child("Orders refused on the online shop"),
                    )
                    .child(
                        Segments::new()
                            .look(Look::new().w_fit())
                            .label("Entries")
                            .value(segment_of(incident.read().only_public))
                            .segments(segments())
                            .on_value_change({
                                let incident = incident.clone();
                                move |next: String| {
                                    incident.write().only_public = next == "public";
                                }
                            }),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col().p_4())
                    .role(Role::List)
                    .aria_label("Entries")
                    .children(
                        incident
                            .read()
                            .shown()
                            .into_iter()
                            .map(|entry| EntryView::new(entry.clone()).key(entry.id)),
                    ),
            )
            .child(control::form(
                submit,
                div()
                    .look(
                        Look::new()
                            .hairline_t()
                            .border_color(theme().border)
                            .bg(theme().foreground.opacity(0.02))
                            .flex()
                            .flex_col()
                            .gap_3()
                            .p_4(),
                    )
                    .child(
                        Textarea::new()
                            .look(Look::new().min_h_16())
                            .aria_label("What happened?")
                            .placeholder("What happened?")
                            .value(incident.read().draft.clone())
                            .on_value_change({
                                let incident = incident.clone();
                                move |next: String| incident.write().draft = next
                            }),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().items_center().gap_3())
                            .child(
                                Select::new()
                                    .value(Some(incident.read().stage.name().to_string()))
                                    .on_value_change(choose_stage)
                                    .child(
                                        SelectTrigger::new()
                                            .look(Look::new().w_40())
                                            .size(ControlSize::Sm)
                                            .aria_label("Stage after this note")
                                            .child(SelectValue::new()),
                                    )
                                    .child(SelectContent::new().children(STAGES.into_iter().map(
                                        |stage| {
                                            SelectItem::new()
                                                .key(format!("{stage:?}"))
                                                .value(stage.name())
                                                .child(stage.name())
                                        },
                                    ))),
                            )
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .cursor_pointer()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        Switch::new()
                                            .checked(incident.read().is_public)
                                            .on_checked_change({
                                                let incident = incident.clone();
                                                move |next: bool| incident.write().is_public = next
                                            }),
                                    )
                                    .child("Public"),
                            )
                            .child(
                                Button::new()
                                    .look(Look::new().ml_auto())
                                    .r#type("submit")
                                    .size(ButtonSize::Sm)
                                    .disabled(!incident.read().can_post())
                                    .child("Add to the timeline"),
                            ),
                    ),
            ))
    }
}
