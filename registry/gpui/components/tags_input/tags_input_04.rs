use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::icons::{CheckIcon, CircleDashedIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonVariant};
use crate::components::ui::chip::Chip;
use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::input::Input;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::tags_input::TagsInput;

fn card_look() -> Look {
    Look::new()
        .bg(theme().background)
        .ring(theme().hairline, theme().border)
        .grid()
        .w_full()
        .min_w_0()
        .max_w(rems(48.0))
        .gap_1()
        .rounded(theme().radius_2xl)
        .p_1()
        .md(|look| look.grid_columns(&[Track::Fr(1.0), Track::Rem(16.0)]))
}

fn form_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_w_0()
        .flex_col()
        .gap_4()
        .rounded(theme().radius_xl)
        .p_5()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
}

const FEWEST_TOPICS: usize = 2;

const MOST_TOPICS: usize = 5;

const TOPICS: [&str; 8] = [
    "Rivers",
    "Walking",
    "Maps",
    "Birdwatching",
    "Slow travel",
    "Trains",
    "Winter",
    "Camping",
];

const COLOURS: [&str; 5] = [
    "var(--series-1)",
    "var(--series-2)",
    "var(--series-3)",
    "var(--series-4)",
    "var(--series-5)",
];

fn topic_offers() -> Vec<String> {
    TOPICS.map(str::to_string).to_vec()
}

fn colour_of(index: usize) -> &'static str {
    COLOURS[index % COLOURS.len()]
}

fn checks_of(title: &str, topics: &[String], writers: &[String]) -> [(&'static str, bool); 3] {
    [
        ("A title", !title.trim().is_empty()),
        ("At least 2 topics", topics.len() >= FEWEST_TOPICS),
        ("Somebody signed it", !writers.is_empty()),
    ]
}

fn byline_of(writers: &[String]) -> String {
    match writers {
        [] => "Nobody signed it yet".to_string(),
        [writer] => format!("By {writer}"),
        [others @ .., last] => format!("By {} and {last}", others.join(", ")),
    }
}

fn shown_title_of(title: &str) -> String {
    let title = title.trim();
    if title.is_empty() {
        return "Untitled story".to_string();
    }
    title.to_string()
}

fn publish_label_of(is_online: bool) -> &'static str {
    if is_online {
        return "Take it offline";
    }
    "Publish the story"
}

pub struct TagsInput04 {
    key: Key,
}

component!(TagsInput04);
ndekoui_gpui::default_new!(TagsInput04);

#[allow(dead_code)]
impl TagsInput04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for TagsInput04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let title = use_signal(window, cx, || "Following the Vell on foot".to_string());
        let topics = use_signal(window, cx, || vec!["Rivers".to_string()]);
        let writers = use_signal(window, cx, || vec!["Ilse Marrow".to_string()]);
        let is_online = use_signal(window, cx, || false);
        let checks = checks_of(&title.read(), &topics.read(), &writers.read());
        let is_ready = checks.iter().all(|(_, is_done)| *is_done);
        let shown_title = shown_title_of(&title.read());
        let byline = byline_of(&writers.read());
        div()
            .look(card_look())
            .role(Role::Region)
            .aria_label("Story details")
            .child(
                div()
                    .look(form_look())
                    .child(
                        Field::new().child(FieldLabel::new().child("Title")).child(
                            Input::new()
                                .disabled(is_online())
                                .value(title())
                                .on_value_change(move |next: String| title.set(next)),
                        ),
                    )
                    .child(
                        TagsInput::new()
                            .label("Topics")
                            .placeholder("Add a topic")
                            .max(MOST_TOPICS)
                            .suggestions(topic_offers())
                            .disabled(is_online())
                            .value(topics())
                            .on_value_change({
                                let topics = topics.clone();
                                move |next: Vec<String>| topics.set(next)
                            }),
                    )
                    .child(
                        TagsInput::new()
                            .label("Writers")
                            .placeholder("Add a writer, then a comma")
                            .disabled(is_online())
                            .value(writers())
                            .on_value_change(move |next: Vec<String>| writers.set(next)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_wrap().gap_x_4().gap_y_1())
                            .role(Role::List)
                            .children(checks.into_iter().map(|(name, is_done)| {
                                div()
                                    .id(name)
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .flex()
                                            .items_center()
                                            .gap_1p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .map(|parent| {
                                        if is_done {
                                            return parent
                                                .child(
                                                    CheckIcon::new().look(
                                                        Look::new()
                                                            .text_color(theme().success_foreground)
                                                            .size_3p5(),
                                                    ),
                                                )
                                                .child(
                                                    div()
                                                        .look(Look::new().sr_only())
                                                        .child("Done:"),
                                                );
                                        }
                                        parent
                                            .child(
                                                CircleDashedIcon::new()
                                                    .look(Look::new().size_3p5()),
                                            )
                                            .child(
                                                div().look(Look::new().sr_only()).child("To do:"),
                                            )
                                    })
                                    .child(name)
                            })),
                    )
                    .map(|parent| {
                        if is_online() {
                            return parent.child(
                                Button::new()
                                    .variant(ButtonVariant::Outline)
                                    .on_click(move |_| is_online.set(false))
                                    .child(publish_label_of(true)),
                            );
                        }
                        parent.child(
                            Button::new()
                                .disabled(!is_ready)
                                .on_click({
                                    let is_online = is_online.clone();
                                    move |_| is_online.set(true)
                                })
                                .child(publish_label_of(false)),
                        )
                    }),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_2p5().p_4())
                    .role(Role::Article)
                    .aria_label("Preview")
                    .child(
                        MeshTile::new()
                            .look(
                                Look::new()
                                    .aspect_ratio(16.0 / 9.0)
                                    .h_auto()
                                    .w_full()
                                    .rounded(theme().radius_lg),
                            )
                            .seed("river walk"),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM)
                                    .balance(),
                            )
                            .child(shown_title),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(byline),
                    )
                    .child(
                        div().look(Look::new().flex().flex_wrap().gap_1()).children(
                            topics
                                .cloned()
                                .into_iter()
                                .enumerate()
                                .map(|(index, topic)| {
                                    div()
                                        .id(topic.clone())
                                        .look(
                                            Look::new()
                                                .transition(
                                                    Moves::MOVE | Moves::OPACITY,
                                                    150,
                                                    Curve::Default,
                                                )
                                                .starting(|look| look.scale(0.9).opacity(0.0)),
                                        )
                                        .child(
                                            Chip::new()
                                                .color(css_color(colour_of(index)))
                                                .child(topic),
                                        )
                                }),
                        ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().success_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .when(is_online(), |parent| parent.child("Online now")),
                    ),
            )
    }
}
