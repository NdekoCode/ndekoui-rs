use ndekoui_gpui::html;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::comment_model::{CommentItem, segments_of};
use super::people::{Person, actor_name_of, person_of};
use super::time::relative_time_of;

pub fn mention_chip_look() -> Look {
    Look::new()
        .rounded(px(4.0))
        .bg(theme().primary.opacity(0.1))
        .hugs_letters()
        .px_0p5()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme().primary_ink)
        .dark(|look| look.bg(theme().primary.opacity(0.2)))
}

pub fn text_action_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_6()
        .cursor_pointer()
        .items_center()
        .gap_1()
        .rounded(theme().radius_md)
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn comment_text_look() -> Look {
    Look::new()
        .text_size(px(13.0))
        .line_height(rems(1.25))
        .whitespace_normal()
}

pub struct PersonAvatar {
    key: Key,
    person: Person,
    look: Look,
}

component!(PersonAvatar);

#[allow(dead_code)]
impl PersonAvatar {
    #[track_caller]
    pub fn new(person: Person) -> Self {
        Self {
            key: Key::here(),
            person,
            look: Look::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PersonAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { person, look, .. } = self;

        let looks = cn([Look::new().size_7().text_size(px(10.0)), look]);
        Avatar::new().look(looks).seed(person.name)
    }
}

pub struct CommentText {
    key: Key,
    body: String,
    look: Look,
}

component!(CommentText);
ndekoui_gpui::default_new!(CommentText);

#[allow(dead_code)]
impl CommentText {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            body: String::new(),
            look: Look::new(),
        }
    }

    pub fn body(mut self, body: impl Into<String>) -> Self {
        self.body = body.into();
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for CommentText {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { body, look, .. } = self;

        let segments = segments_of(&body);
        let looks = cn([comment_text_look(), look]);
        html::sentence()
            .look(looks)
            .children(segments.into_iter().map(|segment| {
                let text = SharedString::from(segment.text);
                if segment.is_mention {
                    let chip = div().look(mention_chip_look());
                    return chip.child(text).into_any_element();
                }
                text.into_any_element()
            }))
    }
}

pub struct CommentMeta {
    key: Key,
    comment: CommentItem,
    children: Vec<AnyElement>,
}

component!(CommentMeta);

#[allow(dead_code)]
impl CommentMeta {
    #[track_caller]
    pub fn new(comment: CommentItem) -> Self {
        Self {
            key: Key::here(),
            comment,
            children: Vec::new(),
        }
    }
}

impl ParentElement for CommentMeta {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CommentMeta {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            comment, children, ..
        } = self;

        div()
            .look(
                Look::new()
                    .flex()
                    .min_w_0()
                    .items_baseline()
                    .gap_1p5()
                    .text_size(px(13.0)),
            )
            .child(
                div()
                    .look(Look::new().truncate().font_weight(FontWeight::MEDIUM))
                    .child(actor_name_of(comment.author_id)),
            )
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground))
                    .data("aria-hidden", true)
                    .child("·"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(relative_time_of(comment.at)),
            )
            .children(children)
    }
}

pub struct CommentBlock {
    key: Key,
    comment: CommentItem,
    avatar_look: Look,
    meta: Option<AnyElement>,
    actions: Option<AnyElement>,
    look: Look,
    children: Vec<AnyElement>,
}

component!(CommentBlock);

#[allow(dead_code)]
impl CommentBlock {
    #[track_caller]
    pub fn new(comment: CommentItem) -> Self {
        Self {
            key: Key::here(),
            comment,
            avatar_look: Look::new(),
            meta: None,
            actions: None,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn avatar_look(mut self, avatar_look: Look) -> Self {
        self.avatar_look = avatar_look;
        self
    }

    pub fn meta(mut self, meta: impl IntoElement) -> Self {
        self.meta = Some(meta.into_any_element());
        self
    }

    pub fn actions(mut self, actions: impl IntoElement) -> Self {
        self.actions = Some(actions.into_any_element());
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for CommentBlock {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CommentBlock {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            comment,
            avatar_look,
            meta,
            actions,
            look,
            children,
            ..
        } = self;

        let looks = cn([Look::new().flex().gap_3(), look]);
        let person = person_of(comment.author_id);
        let body = comment.body.clone();
        div()
            .look(looks)
            .child(PersonAvatar::new(person).look(avatar_look))
            .child(
                div()
                    .look(Look::new().min_w_0().flex_1())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .min_h_7()
                                    .items_center()
                                    .justify_between()
                                    .gap_2(),
                            )
                            .child(CommentMeta::new(comment).children(meta))
                            .children(actions),
                    )
                    .map(|parent| {
                        if children.is_empty() {
                            return parent.child(CommentText::new().body(body));
                        }
                        parent.children(children)
                    }),
            )
    }
}
