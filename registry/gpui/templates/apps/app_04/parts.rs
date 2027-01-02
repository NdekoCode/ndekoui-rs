use gpui::Role;
use ndekoui_gpui::icons::{CheckIcon, HeartIcon, Icon, SmileIcon, ThumbsUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::data::PEOPLE;
use super::model::{Presence, Reaction, presence_name_of};
use super::store::Store;

pub fn reaction_icon_of(reaction: Reaction) -> Icon {
    match reaction {
        Reaction::Like => ThumbsUpIcon,
        Reaction::Love => HeartIcon,
        Reaction::Smile => SmileIcon,
        Reaction::Done => CheckIcon,
    }
}

pub fn presence_tone_of(presence: Presence) -> Look {
    match presence {
        Presence::Active => Look::new().bg(theme().success),
        Presence::Away => Look::new().bg(theme().warning),
        Presence::Busy => Look::new().bg(theme().destructive),
        Presence::Offline => Look::new().bg(theme().muted_foreground.opacity(0.5)),
    }
}

pub struct Face {
    key: Key,
    store: Store,
    person: usize,
    look: Look,
}

component!(Face);

#[allow(dead_code)]
impl Face {
    #[track_caller]
    pub fn new(store: Store) -> Self {
        Self {
            key: Key::here(),
            store,
            person: 0,
            look: Look::new(),
        }
    }

    pub fn person(mut self, person: usize) -> Self {
        self.person = person;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for Face {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            store,
            person,
            look,
            ..
        } = self;

        let presence = store.read().presence_of(person);
        div()
            .look(Look::new().relative().h_fit().flex_shrink_0())
            .child(Avatar::new().look(look).seed(PEOPLE[person].name))
            .child(
                div()
                    .look(cn([
                        Look::new()
                            .ring(px(2.0), theme().background)
                            .absolute()
                            .right_neg_0p5()
                            .bottom_neg_0p5()
                            .size_2p5()
                            .rounded_full()
                            .transition(Moves::COLORS, 150, Curve::Default),
                        presence_tone_of(presence),
                    ]))
                    .child(
                        div()
                            .look(Look::new().sr_only())
                            .child(presence_name_of(presence)),
                    ),
            )
    }
}

pub struct TypingNote {
    key: Key,
    name: Option<&'static str>,
}

component!(TypingNote);
ndekoui_gpui::default_new!(TypingNote);

#[allow(dead_code)]
impl TypingNote {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            name: None,
        }
    }

    pub fn name(mut self, name: &'static str) -> Self {
        self.name = Some(name);
        self
    }
}

impl RenderOnce for TypingNote {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { name, .. } = self;

        div()
            .look(
                Look::new()
                    .text_color(theme().muted_foreground)
                    .h_5()
                    .px_1()
                    .text_xs()
                    .line_height(rems(1.0)),
            )
            .role(Role::Status)
            .when_some(name, |parent, name| {
                parent.child(
                    div()
                        .look(
                            Look::new()
                                .transition(Moves::OPACITY, 150, Curve::Default)
                                .starting(|look| look.opacity(0.0)),
                        )
                        .child(format!("{name} is typing")),
                )
            })
    }
}
