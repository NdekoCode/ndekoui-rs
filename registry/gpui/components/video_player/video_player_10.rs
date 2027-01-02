use gpui::Role;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::text_field::FormEvent;
use ndekoui_gpui::{control, html};

use crate::components::lib::media_clock::{format_clock, spoken_clock_of};
use crate::components::ui::audio_player::{
    MediaOptions, MediaSeekBar, SpeedButton, use_media_player,
};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::Button;
use crate::components::ui::textarea::Textarea;
use crate::components::ui::video_player::{VideoControls, VideoPlayer, VideoStage};

use super::parts::control_row::{ControlRow, card_look, mark_style_of};
use super::parts::scene::{Scene, SceneKind};

const DURATION: f64 = 72_000.0;

const SHOWN_FOR: f64 = 5_000.0;

const ME: &str = "Sam Ferreira";

fn root_look() -> Look {
    Look::new().container().w_full().max_w(rems(56.0)).p_3()
}

fn grid_look() -> Look {
    Look::new().grid().gap_4().at_container(px(672.0), |look| {
        look.grid_columns(&[Track::Fr(1.0), Track::Rem(18.0)])
    })
}

fn rail_look() -> Look {
    Look::new().container().relative().h_6()
}

fn pin_look() -> Look {
    Look::new()
        .absolute()
        .top_0()
        .translate_x(relative(-0.5))
        .rounded_full()
        .transition(Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| look.scale(1.1))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.4)))
        .motion_reduce(|look| look.no_transition())
}

fn row_look() -> Look {
    Look::new()
        .flex()
        .w_full()
        .items_start()
        .gap_2p5()
        .rounded(theme().radius_lg)
        .p_2()
        .text_left()
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.04)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn active_row_look() -> Look {
    Look::new()
        .bg(theme().primary.opacity(0.1))
        .hover(|look| look.bg(theme().primary.opacity(0.1)))
}

#[derive(Clone, Debug, PartialEq)]
struct Comment {
    id: u32,
    author: &'static str,
    at: f64,
    text: String,
}

fn comment_of(id: u32, author: &'static str, at: f64, text: &str) -> Comment {
    Comment {
        id,
        author,
        at,
        text: text.to_string(),
    }
}

fn first_comments() -> Vec<Comment> {
    vec![
        comment_of(
            1,
            "Noor Haddad",
            6_000.0,
            "The boat should enter a second later",
        ),
        comment_of(
            2,
            "Tomas Verrill",
            27_000.0,
            "Lovely light here, keep this one",
        ),
        comment_of(
            3,
            "Noor Haddad",
            51_000.0,
            "Can we hold on the waves until the music ends?",
        ),
    ]
}

fn is_active_at(comment: &Comment, position: f64) -> bool {
    let since = position - comment.at;
    (0.0..SHOWN_FOR).contains(&since)
}

fn row_look_of(is_active: bool) -> Look {
    if is_active {
        return active_row_look();
    }
    Look::new()
}

fn next_id_of(comments: &[Comment]) -> u32 {
    let highest = comments.iter().map(|comment| comment.id).max();
    highest.unwrap_or_default() + 1
}

fn with_comment(comments: &[Comment], at: f64, text: &str) -> Vec<Comment> {
    let id = next_id_of(comments);
    let mut next = comments.to_vec();
    next.push(comment_of(id, ME, at, text));
    next.sort_by(|first, second| first.at.total_cmp(&second.at));
    next
}

fn pin_label_of(comment: &Comment) -> String {
    let author = comment.author;
    let clock = spoken_clock_of(comment.at);
    format!("Comment from {author} at {clock}")
}

fn submit_words_of(position: f64) -> String {
    let clock = format_clock(position);
    format!("Comment at {clock}")
}

pub struct VideoPlayer10 {
    key: Key,
}

component!(VideoPlayer10);
ndekoui_gpui::default_new!(VideoPlayer10);

#[allow(dead_code)]
impl VideoPlayer10 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for VideoPlayer10 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let player = use_media_player(window, cx, MediaOptions::simulated(DURATION));
        let comments = use_signal(window, cx, first_comments);
        let draft = use_signal(window, cx, String::new);
        let is_blank = draft.read().trim().is_empty();
        let write = {
            let draft = draft.clone();
            let player = player.clone();
            move |text: String| {
                player.pause();
                draft.set(text);
            }
        };
        let submit = {
            let comments = comments.clone();
            let draft = draft.clone();
            let player = player.clone();
            move |_: FormEvent| {
                prevent_default();
                let text = draft.peek().trim().to_string();
                if text.is_empty() {
                    return;
                }
                let at = *player.position.peek();
                let next = with_comment(&comments.peek(), at, &text);
                comments.set(next);
                draft.set(String::new());
            }
        };
        div().look(cn([card_look(), root_look()])).child(
            div()
                .look(grid_look())
                .child(
                    div().look(Look::new().min_w_0()).child(
                        VideoPlayer::new()
                            .look(Look::new().rounded(theme().radius_lg))
                            .player(player)
                            .label("Harbour film, draft 3")
                            .child(
                                VideoStage::new()
                                    .player(player)
                                    .child(Scene::new(SceneKind::Coast).time(player.position())),
                            )
                            .child(
                                VideoControls::new()
                                    .player(player)
                                    .child(div().look(rail_look()).children(
                                        comments().into_iter().map(|comment| {
                                            html::button()
                                                .key(comment.id.to_string())
                                                .look(cn([
                                                    pin_look(),
                                                    mark_style_of(comment.at, DURATION),
                                                ]))
                                                .aria_label(pin_label_of(&comment))
                                                .on_click({
                                                    let comment = comment.clone();
                                                    let player = player.clone();
                                                    move |_| player.seek(comment.at)
                                                })
                                                .child(
                                                    Avatar::new()
                                                        .look(Look::new().size_6())
                                                        .seed(comment.author),
                                                )
                                        }),
                                    ))
                                    .child(
                                        MediaSeekBar::new()
                                            .player(player)
                                            .label("Seek in the draft"),
                                    )
                                    .child(
                                        ControlRow::new(player)
                                            .child(SpeedButton::new().player(player)),
                                    ),
                            ),
                    ),
                )
                .child(
                    div()
                        .look(Look::new().flex().min_w_0().flex_col().gap_3())
                        .child(
                            div()
                                .look(Look::new().flex().items_baseline().justify_between().px_2())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_sm()
                                                .line_height(rems(1.25))
                                                .font_weight(FontWeight::MEDIUM),
                                        )
                                        .child("Harbour film, draft 3"),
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
                                        .child(format!("{} comments", comments.read().len())),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .flex()
                                        .max_h_72()
                                        .flex_col()
                                        .gap_0p5()
                                        .overflow_y_scroll(),
                                )
                                .role(Role::List)
                                .children(comments().into_iter().map(|comment| {
                                    div().id(comment.id.to_string()).child(
                                        html::button()
                                            .look(cn([
                                                row_look(),
                                                row_look_of(is_active_at(
                                                    &comment,
                                                    player.position(),
                                                )),
                                            ]))
                                            .on_click({
                                                let comment = comment.clone();
                                                let player = player.clone();
                                                move |_| player.seek(comment.at)
                                            })
                                            .child(
                                                Avatar::new()
                                                    .look(Look::new().size_6())
                                                    .seed(comment.author),
                                            )
                                            .child(
                                                div()
                                                    .look(Look::new().min_w_0().flex_1())
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .flex()
                                                                    .items_baseline()
                                                                    .justify_between()
                                                                    .gap_2(),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .truncate()
                                                                            .text_xs()
                                                                            .line_height(rems(1.0))
                                                                            .font_weight(
                                                                                FontWeight::MEDIUM,
                                                                            ),
                                                                    )
                                                                    .child(comment.author),
                                                            )
                                                            .child(
                                                                div()
                                                                    .look(
                                                                        Look::new()
                                                                            .text_color(
                                                                                theme().primary_ink,
                                                                            )
                                                                            .text_xs()
                                                                            .line_height(rems(1.0))
                                                                            .tabular(),
                                                                    )
                                                                    .child(format_clock(
                                                                        comment.at,
                                                                    )),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .block()
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child(comment.text.clone()),
                                                    ),
                                            ),
                                    )
                                })),
                        )
                        .child(control::form(
                            submit,
                            div()
                                .look(Look::new().mt_auto().flex().flex_col().items_end().gap_2())
                                .child(
                                    Textarea::new()
                                        .look(Look::new().w_full())
                                        .value(draft())
                                        .on_value_change(write)
                                        .aria_label("Your comment")
                                        .placeholder("Say what you see at this moment"),
                                )
                                .child(
                                    Button::new()
                                        .r#type("submit")
                                        .disabled(is_blank)
                                        .child(submit_words_of(player.position())),
                                ),
                        )),
                ),
        )
    }
}
