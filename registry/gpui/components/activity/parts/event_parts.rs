use ndekoui_gpui::css::css_color;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{
    ArrowRightIcon, CalendarIcon, CircleDashedIcon, ClockIcon, HashIcon, MessageCircleIcon,
    PlusIcon, UserIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::chip::Chip;

use super::activity_model::{
    ActivityChange, ActivityEvent, ActivityField, ActivityKind, ChangeValue, EventBody, label_of,
};
use super::glyphs::{
    PersonAvatar, PriorityGlyph, PriorityId, StatusGlyph, priority_name_of, status_name_of,
};
use super::people::{actor_name_of, person_of};
use super::time::{duration_label_of, short_date_of};

fn glyph_frame_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .relative()
        .flex()
        .size_6()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded_full()
        .svg_look(|look| look.size_3())
}

fn detail_look() -> Look {
    Look::new()
        .flex()
        .max_w_full()
        .flex_wrap()
        .items_center()
        .gap_x_1p5()
        .gap_y_1()
        .text_size(px(13.0))
}

fn old_value_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .items_center()
        .gap_1()
        .text_color(theme().muted_foreground)
}

fn removed_value_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .items_center()
        .gap_1()
        .text_color(theme().muted_foreground)
        .text_decoration_color(theme().foreground.opacity(0.3))
        .line_through()
}

fn new_value_look() -> Look {
    Look::new()
        .flex()
        .min_w_0()
        .items_center()
        .gap_1()
        .text_color(theme().foreground)
}

fn kind_glyph_of(kind: ActivityKind) -> AnyElement {
    match kind {
        ActivityKind::Created => PlusIcon::new().into_any_element(),
        ActivityKind::Comment => MessageCircleIcon::new().into_any_element(),
        ActivityKind::Status => CircleDashedIcon::new().into_any_element(),
        ActivityKind::Assignee => UserIcon::new().into_any_element(),
        ActivityKind::Estimate => ClockIcon::new().into_any_element(),
        ActivityKind::Due => CalendarIcon::new().into_any_element(),
        ActivityKind::Label => HashIcon::new().into_any_element(),
        ActivityKind::Priority => PriorityGlyph::new(PriorityId::High)
            .look(Look::new().text_color(theme().muted_foreground))
            .into_any_element(),
    }
}

pub struct EventGlyph {
    key: Key,
    kind: ActivityKind,
    look: Look,
}

component!(EventGlyph);

#[allow(dead_code)]
impl EventGlyph {
    #[track_caller]
    pub fn new(kind: ActivityKind) -> Self {
        Self {
            key: Key::here(),
            kind,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for EventGlyph {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { kind, look, .. } = self;

        let frame = cn([glyph_frame_look(), look]);
        div().look(frame).child(kind_glyph_of(kind))
    }
}

#[derive(Clone)]
struct Wording {
    changed: &'static str,
    set: &'static str,
    cleared: &'static str,
}

fn wording_of(field: ActivityField) -> Wording {
    match field {
        ActivityField::Status => Wording {
            changed: "changed the status",
            set: "set the status",
            cleared: "cleared the status",
        },
        ActivityField::Assignee => Wording {
            changed: "reassigned the task",
            set: "assigned",
            cleared: "unassigned",
        },
        ActivityField::Estimate => Wording {
            changed: "changed the estimate",
            set: "set the estimate",
            cleared: "cleared the estimate",
        },
        ActivityField::Priority => Wording {
            changed: "changed the priority",
            set: "set the priority",
            cleared: "cleared the priority",
        },
        ActivityField::Due => Wording {
            changed: "moved the due date",
            set: "set the due date",
            cleared: "removed the due date",
        },
        ActivityField::Label => Wording {
            changed: "swapped the label",
            set: "added the label",
            cleared: "removed the label",
        },
    }
}

pub fn verb_of(change: ActivityChange) -> &'static str {
    let wording = wording_of(change.field);
    let has_from = change.from.is_some();
    let has_to = change.to.is_some();
    let is_replacement = has_from && has_to;
    if is_replacement {
        return wording.changed;
    }
    if has_to {
        return wording.set;
    }
    wording.cleared
}

pub fn sentence_of(event: &ActivityEvent) -> &'static str {
    match event.body {
        EventBody::Created => "created the task",
        EventBody::Comment(_) => "commented",
        EventBody::Change(change) => verb_of(change),
    }
}

fn value_node_of(value: ChangeValue) -> Roots {
    match value {
        ChangeValue::Status(status) => Roots::new()
            .child(StatusGlyph::new(status))
            .child(status_name_of(status)),
        ChangeValue::Priority(priority) => Roots::new()
            .child(PriorityGlyph::new(priority))
            .child(priority_name_of(priority)),
        ChangeValue::Person(person_id) => {
            let person = person_of(person_id);
            Roots::new()
                .child(PersonAvatar::new(person).look(Look::new().size_4().text_size(px(8.0))))
                .child(person.first_name)
        }
        ChangeValue::Minutes(minutes) => Roots::new().child(
            div()
                .look(Look::new().tabular())
                .child(duration_label_of(minutes)),
        ),
        ChangeValue::Day(day) => {
            Roots::new().child(div().look(Look::new().tabular()).child(short_date_of(day)))
        }
        ChangeValue::Label(label_id) => {
            let label = label_of(label_id);
            Roots::new().child(Chip::new().color(css_color(label.color)).child(label.name))
        }
    }
}

pub struct ChangeDetail {
    key: Key,
    change: ActivityChange,
    look: Look,
}

component!(ChangeDetail);

#[allow(dead_code)]
impl ChangeDetail {
    #[track_caller]
    pub fn new(change: ActivityChange) -> Self {
        Self {
            key: Key::here(),
            change,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ChangeDetail {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { change, look, .. } = self;

        let has_from = change.from.is_some();
        let has_to = change.to.is_some();
        let is_replacement = has_from && has_to;
        let is_removal = has_from && !has_to;
        let replaced = change.from.filter(|_| is_replacement);
        let removed = change.from.filter(|_| is_removal);
        let looks = cn([detail_look(), look]);
        div()
            .look(looks)
            .when_some(replaced, |parent, from| {
                parent
                    .child(div().look(old_value_look()).children(value_node_of(from)))
                    .child(
                        ArrowRightIcon::new().look(
                            Look::new()
                                .text_color(theme().muted_foreground.opacity(0.7))
                                .size_3(),
                        ),
                    )
                    .child(div().look(Look::new().sr_only()).child("to"))
            })
            .when_some(removed, |parent, from| {
                parent.child(
                    div()
                        .look(removed_value_look())
                        .children(value_node_of(from)),
                )
            })
            .when_some(change.to, |parent, to| {
                parent.child(div().look(new_value_look()).children(value_node_of(to)))
            })
    }
}

pub struct ActorName {
    key: Key,
    actor_id: &'static str,
}

component!(ActorName);
ndekoui_gpui::default_new!(ActorName);

#[allow(dead_code)]
impl ActorName {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            actor_id: "",
        }
    }

    pub fn actor_id(mut self, actor_id: &'static str) -> Self {
        self.actor_id = actor_id;
        self
    }
}

impl RenderOnce for ActorName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { actor_id, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().foreground)
                    .font_weight(FontWeight::MEDIUM),
            )
            .child(actor_name_of(actor_id))
    }
}
