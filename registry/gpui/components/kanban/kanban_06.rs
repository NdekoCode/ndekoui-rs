use gpui::{ClickEvent, FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html::WebKey;
use ndekoui_gpui::icons::{PlusIcon, XIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::kanban::parts::board::{
    KanbanBoard, KanbanZone, Landing, lane_look, lanes_look,
};
use crate::components::kanban::parts::lane_head::LaneHead;
use crate::components::kanban::parts::moves::{Zone, cards_in, sent_to, without_card};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::input::Input;

fn frame_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .flex()
        .w_full()
        .min_w_0()
        .max_w(rems(56.0))
        .flex_col()
        .gap_3()
        .rounded(theme().radius_2xl)
        .p_3()
}

fn add_row_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.05))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const LONGEST: usize = 80;

const STAGES: [(&str, &str, &str); 3] = [
    ("idea", "Ideas", "var(--series-3)"),
    ("writing", "Writing", "var(--series-1)"),
    ("issue", "In the May issue", "var(--series-2)"),
];

const FIRST_STORIES: [(&str, &str); 5] = [
    ("story-1", "Who repaints the lighthouse each spring"),
    ("story-2", "A day with the ferry captain"),
    ("story-3", "Recipe: nettle soup"),
    ("story-4", "The harbour in 1954, in letters"),
    ("story-5", "Readers' photos of the storm"),
];

#[derive(Clone, Debug, PartialEq)]
struct Story {
    id: String,
    title: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Removal {
    title: String,
    before: Vec<Zone>,
}

fn first_stories() -> Vec<Story> {
    let stories = FIRST_STORIES.map(|(id, title)| Story {
        id: id.to_string(),
        title: title.to_string(),
    });
    stories.to_vec()
}

fn first_zones() -> Vec<Zone> {
    vec![
        Zone::new("idea", &["story-1", "story-5"]),
        Zone::new("writing", &["story-2"]),
        Zone::new("issue", &["story-3", "story-4"]),
    ]
}

fn title_of(stories: &[Story], id: &str) -> String {
    let found = stories.iter().find(|story| story.id == id);
    found.map(|story| story.title.clone()).unwrap_or_default()
}

fn stage_label_of(id: &str) -> String {
    let found = STAGES.into_iter().find(|stage| stage.0 == id);
    found.map(|stage| stage.1.to_string()).unwrap_or_default()
}

fn story_of(count: usize, text: &str) -> Option<Story> {
    let title = text.trim();
    if title.is_empty() {
        return None;
    }
    let number = count + 1;
    let title: String = title.chars().take(LONGEST).collect();
    Some(Story {
        id: format!("story-{number}"),
        title,
    })
}

fn focus_mounted(event: FocusHandle) {
    spawn(async move {
        control::focus(&event);
    });
}

struct StoryForm {
    key: Key,
    stage: &'static str,
    on_add: EventHandler<String>,
    on_close: EventHandler<()>,
}

component!(StoryForm);

impl StoryForm {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            stage: "",
            on_add: Callback::new(|_| {}),
            on_close: Callback::new(|_| {}),
        }
    }

    pub fn stage(mut self, stage: &'static str) -> Self {
        self.stage = stage;
        self
    }

    pub fn on_add(mut self, on_add: impl Fn(String) + 'static) -> Self {
        self.on_add = Callback::new(on_add);
        self
    }

    pub fn on_close(mut self, on_close: impl Fn(()) + 'static) -> Self {
        self.on_close = Callback::new(on_close);
        self
    }
}

impl RenderOnce for StoryForm {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            stage,
            on_add,
            on_close,
            ..
        } = self;

        let text = use_signal(window, cx, String::new);
        let is_blank = text.read().trim().is_empty();
        let send = {
            let text = text.clone();
            move |_: FormEvent| {
                prevent_default();
                on_add.call(text());
                text.set(String::new());
            }
        };
        let press_key = {
            let on_close = on_close.clone();
            move |event: KeyDownEvent| {
                if html::key_of(&event) == WebKey::Escape {
                    prevent_default();
                    on_close.call(());
                }
            }
        };
        control::form(
            send,
            div()
                .look(
                    Look::new()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .transition(Moves::OPACITY | Moves::MOVE, 150, Curve::Default)
                        .motion_reduce(|look| look.no_transition())
                        .starting(|look| look.translate_y(rems(-0.25)).opacity(0.0)),
                )
                .child(
                    Input::new()
                        .value(text())
                        .placeholder("Title of the story")
                        .aria_label(format!("New story in {stage}"))
                        .on_value_change(move |next: String| text.set(next))
                        .on_key_down(press_key)
                        .on_mounted(focus_mounted),
                )
                .child(
                    div()
                        .look(Look::new().flex().justify_end().gap_1())
                        .child(
                            Button::new()
                                .r#type("button")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Sm)
                                .on_click(move |_| on_close.call(()))
                                .child("Close"),
                        )
                        .child(
                            Button::new()
                                .r#type("submit")
                                .size(ButtonSize::Sm)
                                .disabled(is_blank)
                                .child("Add story"),
                        ),
                ),
        )
    }
}

pub struct Kanban06 {
    key: Key,
}

component!(Kanban06);
ndekoui_gpui::default_new!(Kanban06);

#[allow(dead_code)]
impl Kanban06 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Kanban06 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let zones = use_signal(window, cx, first_zones);
        let stories = use_signal(window, cx, first_stories);
        let writing_in = use_signal(window, cx, || None::<&'static str>);
        let removal = use_signal(window, cx, || None::<Removal>);
        let label_of = use_callback(window, cx, {
            let stories = stories.clone();
            move |id: String| title_of(&stories.read(), &id)
        });
        let zone_label_of = use_callback(window, cx, |id: String| stage_label_of(&id));
        let face = use_callback(window, cx, {
            let stories = stories.clone();
            move |id: String| {
                let title = title_of(&stories.read(), &id);
                div()
                    .look(
                        Look::new()
                            .pr_6()
                            .font_weight(FontWeight::MEDIUM)
                            .transition(Moves::OPACITY, 200, Curve::Default)
                            .starting(|look| look.opacity(0.0)),
                    )
                    .child(title)
                    .into_any_element()
            }
        });
        let tools = use_callback(window, cx, {
            let removal = removal.clone();
            let stories = stories.clone();
            let zones = zones.clone();
            move |id: String| {
                let title = title_of(&stories.read(), &id);
                let label = format!("Remove {title}");
                let remove = {
                    let removal = removal.clone();
                    let zones = zones.clone();
                    move |_: ClickEvent| {
                        let before = zones.cloned();
                        zones.set(without_card(&before, &id));
                        let title = title.clone();
                        removal.set(Some(Removal { title, before }));
                    }
                };
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .absolute()
                            .right_1()
                            .top_1(),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label(label)
                    .on_click(remove)
                    .child(XIcon::new())
                    .into_any_element()
            }
        });
        let add = {
            let removal = removal.clone();
            let zones = zones.clone();
            move |stage: &'static str, text: String| {
                let story = story_of(stories.peek().len(), &text);
                let Some(story) = story else {
                    return;
                };
                let next = sent_to(&zones.peek(), &story.id, stage);
                stories.write().push(story);
                zones.set(next);
                removal.set(None);
            }
        };
        let undo = {
            let removal = removal.clone();
            let zones = zones.clone();
            move |_: ClickEvent| {
                if let Some(removal) = std::mem::take(&mut *removal.write()) {
                    zones.set(removal.before);
                }
            }
        };
        let removed_title = removal.read().as_ref().map(|removal| removal.title.clone());
        div()
            .look(frame_look())
            .role(Role::Region)
            .aria_label("Newsletter board")
            .child(
                div()
                    .look(
                        Look::new()
                            .px_1()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("Harbour newsletter"),
            )
            .child(
                KanbanBoard::new(
                    zones,
                    move |event| label_of.call(event),
                    move |event| zone_label_of.call(event),
                    move |event| face.call(event),
                )
                .tools(move |event| tools.call(event))
                .on_drop(move |_: Landing| removal.set(None))
                .child(div().look(lanes_look()).children(STAGES.into_iter().map(
                    |(id, title, color)| {
                        KanbanZone::new()
                            .key(id)
                            .look(lane_look())
                            .id(id)
                            .empty("No story yet")
                            .header(
                                LaneHead::new()
                                    .title(title)
                                    .color(color)
                                    .count(cards_in(&zones.read(), id).len())
                                    .into_any_element(),
                            )
                            .map(|parent| {
                                if writing_in() == Some(id) {
                                    return parent.child(
                                        StoryForm::new()
                                            .stage(title)
                                            .on_add({
                                                let add = add.clone();
                                                move |text: String| add(id, text)
                                            })
                                            .on_close({
                                                let writing_in = writing_in.clone();
                                                move |_: ()| writing_in.set(None)
                                            }),
                                    );
                                }
                                parent.child(
                                    html::button()
                                        .look(add_row_look())
                                        .aria_label(format!("Add a story to {title}"))
                                        .on_click({
                                            let writing_in = writing_in.clone();
                                            move |_| writing_in.set(Some(id))
                                        })
                                        .child(PlusIcon::new().look(Look::new().size_4()))
                                        .child("Add a story"),
                                )
                            })
                    },
                ))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .h_8()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .px_1(),
                    )
                    .when_some(removed_title, |parent, title| {
                        parent
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .min_w_0()
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(format!("Removed: {title}")),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(undo)
                                    .child("Put it back"),
                            )
                    }),
            )
    }
}
