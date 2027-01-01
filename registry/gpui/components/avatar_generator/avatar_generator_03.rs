use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{RefreshCwIcon, UsersIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::avatar_art::{ArtOptions, ArtShape, ArtStyle, AvatarArt};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::textarea::Textarea;

use super::parts::art_option::{card_look, enter_look};

const FIRST_NAMES: &str = "Mira Solberg
Ilan Brandt
Noor Haddad
Oskar Lindqvist
Tomasa Reyes
Wen Zhao
Aurelio Conti
Saoirse Byrne";

const MOST_FACES: usize = 24;

const STACKED: usize = 5;

fn names_of(text: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for line in text.lines() {
        let name = line.trim().to_string();
        let is_new = !name.is_empty() && !names.contains(&name);
        if is_new {
            names.push(name);
        }
    }
    names.truncate(MOST_FACES);
    names
}

fn skipped_count_of(text: &str) -> usize {
    let written = text.lines().filter(|line| !line.trim().is_empty()).count();
    written - names_of(text).len()
}

fn style_named(label: &str) -> ArtStyle {
    let mut styles = ArtStyle::ALL.into_iter();
    let found = styles.find(|style| style.label() == label);
    found.unwrap_or_default()
}

fn art_of(name: &str, style: ArtStyle, round: u32) -> ArtOptions {
    let is_first = round == 0;
    let is_named = style == ArtStyle::Initials;
    let seed = match is_first || is_named {
        true => name.to_string(),
        false => format!("{name} {round}"),
    };
    let options = ArtOptions::new(seed, style);
    if is_named {
        let base = options.palette_index();
        return options.with_palette((base + round as usize) % 6);
    }
    options.with_shape(ArtShape::Circle)
}

fn style_segments() -> Vec<Segment> {
    let styles = [
        ArtStyle::Face,
        ArtStyle::Critter,
        ArtStyle::Initials,
        ArtStyle::Rings,
    ];
    let segments = styles.into_iter();
    segments
        .map(|style| Segment::new(style.label(), style.label()))
        .collect()
}

fn summary_of(text: &str) -> String {
    let people = count_of(names_of(text).len(), "person", Some("people"));
    let skipped = skipped_count_of(text);
    if skipped == 0 {
        return people;
    }
    let lines = count_of(skipped, "line", None);
    format!("{people}, {lines} left out")
}

pub struct AvatarGenerator03 {
    key: Key,
}

component!(AvatarGenerator03);
ndekoui_gpui::default_new!(AvatarGenerator03);

#[allow(dead_code)]
impl AvatarGenerator03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AvatarGenerator03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = use_signal(window, cx, || FIRST_NAMES.to_string());
        let style = use_signal(window, cx, || ArtStyle::Face);
        let rounds = use_signal(window, cx, Vec::<String>::new);
        let names = names_of(&text.read());
        let round_of = {
            let rounds = rounds.clone();
            move |name: &str| {
                let redrawn = rounds.read();
                redrawn.iter().filter(|kept| *kept == name).count() as u32
            }
        };
        let hidden = names.len().saturating_sub(STACKED);
        div()
            .look(cn([
                card_look(),
                Look::new()
                    .grid()
                    .w_full()
                    .max_w(rems(48.0))
                    .gap_1p5()
                    .p_1p5()
                    .md(|look| look.grid_columns(&[Track::Rem(15.0), Track::Fr(1.0)])),
            ]))
            .role(Role::Region)
            .aria_label("Team avatars")
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.03))
                            .flex()
                            .flex_col()
                            .gap_2()
                            .rounded(theme().radius_lg)
                            .p_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Team"),
                    )
                    .child(
                        Textarea::new()
                            .look(Look::new().min_h(rems(11.0)).flex_1().text_size(px(13.0)))
                            .aria_label("Names, one per line")
                            .placeholder("One name per line")
                            .value(text())
                            .on_value_change({
                                let text = text.clone();
                                move |next: String| text.set(next)
                            }),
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
                            .role(Role::Status)
                            .child(summary_of(&text.read())),
                    ),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().flex_col().gap_4().p_2p5())
                    .child(
                        Segments::new()
                            .look(Look::new().max_w_full().overflow_x_scroll())
                            .label("Style of the set")
                            .value(style().label())
                            .segments(style_segments())
                            .on_value_change({
                                let style = style.clone();
                                move |label: String| style.set(style_named(&label))
                            }),
                    )
                    .when(names.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .flex()
                                        .flex_1()
                                        .flex_col()
                                        .items_center()
                                        .justify_center()
                                        .gap_2()
                                        .py_12()
                                        .text_size(px(13.0)),
                                )
                                .child(UsersIcon::new().look(Look::new().size_5()))
                                .child("Write a name to draw the first avatar."),
                        )
                    })
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .grid()
                                    .grid_cols(3)
                                    .gap_x_2()
                                    .gap_y_4()
                                    .sm(|look| look.grid_cols(4)),
                            )
                            .role(Role::List)
                            .children(names.iter().cloned().map(|name| {
                                div()
                                    .id(name.clone())
                                    .look(cn([
                                        Look::new()
                                            .group("group")
                                            .relative()
                                            .flex()
                                            .min_w_0()
                                            .flex_col()
                                            .items_center()
                                            .gap_1p5(),
                                        enter_look(),
                                    ]))
                                    .child(
                                        AvatarArt::new()
                                            .look(Look::new().size(rems(3.5)))
                                            .options(art_of(&name, style(), round_of(&name))),
                                    )
                                    .child(
                                        html::tag()
                                            .look(
                                                Look::new()
                                                    .max_w_full()
                                                    .truncate()
                                                    .text_xs()
                                                    .line_height(rems(1.0)),
                                            )
                                            .title(name.clone())
                                            .child(name.clone()),
                                    )
                                    .child(
                                        Button::new()
                                            .look(
                                                Look::new()
                                                    .absolute()
                                                    .top_9()
                                                    .left_1_2()
                                                    .ml_2()
                                                    .size_6()
                                                    .rounded_full()
                                                    .opacity(0.0)
                                                    .transition(Moves::OPACITY, 150, Curve::Default)
                                                    .group_hover("group", |look| look.opacity(1.0))
                                                    .focus_visible(|look| look.opacity(1.0)),
                                            )
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::IconSm)
                                            .aria_label(format!("Draw another one for {name}"))
                                            .on_click({
                                                let name = name.clone();
                                                {
                                                    let rounds = rounds.clone();
                                                    move |_| rounds.write().push(name.clone())
                                                }
                                            })
                                            .child(RefreshCwIcon::new().look(Look::new().size_3())),
                                    )
                            })),
                    )
                    .when(!names.is_empty(), |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .border_color(theme().foreground.opacity(0.1))
                                        .mt_auto()
                                        .flex()
                                        .items_center()
                                        .gap_3()
                                        .border_t_1()
                                        .pt_3(),
                                )
                                .child(
                                    div()
                                        .look(Look::new().flex().children_look(|look| {
                                            look.not_first(|look| look.ml_neg_2())
                                        }))
                                        .children(names.iter().take(STACKED).map(|name| {
                                            AvatarArt::new()
                                                .key(name.clone())
                                                .look(
                                                    Look::new()
                                                        .ring(px(2.0), theme().card)
                                                        .size_8(),
                                                )
                                                .options(art_of(name, style(), round_of(name)))
                                        })),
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
                                        .map(|parent| {
                                            if hidden > 0 {
                                                return parent.child(format!("and {hidden} more"));
                                            }
                                            parent.child("The whole team")
                                        }),
                                ),
                        )
                    }),
            )
    }
}
