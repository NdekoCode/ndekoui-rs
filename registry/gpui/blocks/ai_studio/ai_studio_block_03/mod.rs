pub mod data;
pub mod detail;
pub mod panel;
pub mod picture;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{BookmarkIcon, BrushIcon, UndoIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::focus_on;
use crate::components::ui::segments::{Segment, Segments};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};
use crate::components::ui::textarea::Textarea;

use self::data::{
    IDEAS, RATIOS, STYLES, Shot, alt_of, listed, next_id_of, ratio_look_of, shot_with, shots_of,
    starting_order, starting_shots, with_kept,
};
use self::detail::Detail;
use self::panel::{enter_look, hint_look, use_delay, well_look};
use self::picture::Picture;

const DRAW_MS: u64 = 1_600;

const SEED_STEP: u32 = 71;

fn tile_look() -> Look {
    Look::new()
        .group("group")
        .relative()
        .block()
        .w_full()
        .cursor_pointer()
        .overflow_hidden()
        .rounded(theme().radius_lg)
        .transition(Moves::SHADOW | Moves::MOVE, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
        .active(|look| look.scale(0.99))
        .motion_reduce(|look| look.active(|look| look.scale(1.0)))
}

fn tile_id_of(base: &str, id: usize) -> String {
    format!("{base}-{id}")
}

fn tile_look_of(is_open: bool) -> Look {
    if is_open {
        return cn([
            tile_look(),
            enter_look(),
            Look::new()
                .ring(px(2.0), theme().primary)
                .ring_offset(px(2.0), theme().background),
        ]);
    }
    cn([tile_look(), enter_look()])
}

fn waiting_look_of(ratio: &str) -> Look {
    cn([
        well_look(),
        Look::new().w_full().animate(Animation::Pulse),
        ratio_look_of(ratio),
    ])
}

fn body_look_of(has_detail: bool) -> Look {
    if has_detail {
        return Look::new().grid().gap_5().at_container(px(896.0), |look| {
            look.grid_columns(&[Track::Fr(1.0), Track::Rem(20.0)])
                .items_start()
        });
    }
    Look::new().grid().gap_5()
}

fn ratio_segments() -> Vec<Segment> {
    let ratios = RATIOS.into_iter();
    ratios
        .map(|(value, label)| Segment::new(value, label))
        .collect()
}

fn filter_segments() -> Vec<Segment> {
    vec![Segment::new("all", "All"), Segment::new("kept", "Kept")]
}

fn status_of(shown: usize, is_drawing: bool, waiting: usize) -> String {
    if is_drawing {
        let pictures = count_of(waiting, "picture", None);
        return format!("Drawing {pictures}");
    }
    count_of(shown, "picture", None)
}

fn empty_line_of(shows_kept: bool) -> &'static str {
    if shows_kept {
        return "Nothing kept yet. Open a picture and keep it.";
    }
    "No picture yet. Describe one above."
}

pub struct AiStudioBlock03 {
    key: Key,
}

component!(AiStudioBlock03);
ndekoui_gpui::default_new!(AiStudioBlock03);

#[allow(dead_code)]
impl AiStudioBlock03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiStudioBlock03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shots = use_signal(window, cx, starting_shots);
        let order = use_signal(window, cx, starting_order);
        let drawing = use_signal(window, cx, starting_order);
        let is_drawing = use_signal(window, cx, || false);
        let open = use_signal(window, cx, || None::<usize>);
        let filter = use_signal(window, cx, || "all".to_string());
        let removed = use_signal(window, cx, || None::<(usize, Shot)>);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let current = order();
        let busy = is_drawing();
        let shows_kept = filter() == "kept";
        let shown = listed(&shots.read(), shows_kept);
        let detail = shot_with(&shots.read(), open());
        let body_look = body_look_of(detail.is_some());
        let is_blank = current.prompt.trim().is_empty();
        let waits_here = busy && !shows_kept;

        use_delay(window, cx, is_drawing, DRAW_MS, {
            let drawing = drawing.clone();
            let is_drawing = is_drawing.clone();
            let removed = removed.clone();
            let shots = shots.clone();
            move || {
                let after_removed = removed.peek().as_ref().map_or(0, |(_, shot)| shot.id + 1);
                let first_id = next_id_of(&shots.peek()).max(after_removed);
                let fresh = shots_of(&drawing.peek(), first_id);
                shots.write().extend(fresh);
                is_drawing.set(false);
            }
        });
        let draw = {
            let drawing = drawing.clone();
            let filter = filter.clone();
            let is_drawing = is_drawing.clone();
            let order = order.clone();
            move |_| {
                let next_seed = order.peek().seed + SEED_STEP;
                order.write().seed = next_seed;
                drawing.set(order.peek().clone());
                filter.set("all".to_string());
                is_drawing.set(true);
            }
        };
        let bring_back = {
            let removed = removed.clone();
            let shots = shots.clone();
            move |_| {
                let last = removed.write().take();
                if let Some((place, shot)) = last {
                    let place = place.min(shots.peek().len());
                    shots.write().insert(place, shot);
                }
            }
        };

        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(vh(100.0))
                    .w_full(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(72.0))
                            .flex_col()
                            .gap_5()
                            .p_4()
                            .at_container(px(768.0), |look| look.p_6()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_end()
                                    .justify_between()
                                    .gap_3(),
                            )
                            .child(
                                div()
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_lg()
                                                    .line_height(rems(1.75))
                                                    .font_weight(FontWeight::SEMIBOLD),
                                            )
                                            .child("Image studio"),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(
                                                "Describe a landscape, keep the good ones, vary the best.",
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(hint_look())
                                    .child("Simulated: the pictures are drawn from their seed."),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().card)
                                    .ring(theme().hairline, theme().border)
                                    .flex()
                                    .flex_col()
                                    .gap_3()
                                    .rounded(theme().radius_xl)
                                    .p_4(),
                            )
                            .role(Role::Region)
                            .aria_label("New pictures")
                            .child(
                                Textarea::new()
                                    .value(current.prompt.clone())
                                    .aria_label("Describe the picture")
                                    .placeholder("Describe the picture")
                                    .on_value_change({
                                        let order = order.clone();
                                        move |next: String| order.write().prompt = next
                                    }),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().gap_1p5())
                                    .children(
                                        IDEAS
                                            .into_iter()
                                            .map(|idea| {
                                                Button::new()
                                                    .key(idea)
                                                    .size(ButtonSize::Sm)
                                                    .variant(ButtonVariant::Ghost)
                                                    .on_click({
                                                        let idea = idea;
                                                        let order = order.clone();
                                                        move |_| order.write().prompt = idea.to_string()
                                                    })
                                                    .child(idea)
                                            }),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                                    .child(
                                        Select::new()
                                            .value(Some(current.style.clone()))
                                            .on_value_change({
                                                let order = order.clone();
                                                move |next: Option<String>| {
                                                    if let Some(style) = next {
                                                        order.write().style = style;
                                                    }
                                                }
                                            })
                                            .child(
                                                SelectTrigger::new()
                                                    .look(Look::new().w_40())
                                                    .aria_label("Style")
                                                    .child(SelectValue::new()),
                                            )
                                            .child(
                                                SelectContent::new()
                                                    .children(
                                                        STYLES
                                                            .into_iter()
                                                            .map(|style| {
                                                                SelectItem::new().key(style).value(style).child(style)
                                                            }),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        Segments::new()
                                            .value(current.ratio.clone())
                                            .segments(ratio_segments())
                                            .label("Shape")
                                            .on_value_change({
                                                let order = order.clone();
                                                move |next: String| order.write().ratio = next
                                            }),
                                    )
                                    .child(
                                        Button::new()
                                            .look(Look::new().ml_auto())
                                            .disabled(is_blank || busy)
                                            .on_click(draw)
                                            .child(BrushIcon::new())
                                            .child("Draw 4 pictures"),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(body_look)
                            .child(
                                div()
                                    .look(
                                        Look::new().container().flex().min_w_0().flex_col().gap_3(),
                                    )
                                    .role(Role::Region)
                                    .aria_label("Gallery")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .flex()
                                                    .min_h_8()
                                                    .flex_wrap()
                                                    .items_center()
                                                    .gap_3(),
                                            )
                                            .child(
                                                Segments::new()
                                                    .value(filter())
                                                    .segments(filter_segments())
                                                    .label("Pictures to show")
                                                    .on_value_change({
                                                        let filter = filter.clone();
                                                        move |next: String| filter.set(next)
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .look(hint_look())
                                                    .role(Role::Status)
                                                    .child(status_of(shown.len(), busy, drawing.read().count)),
                                            )
                                            .when(
                                                removed.read().is_some(),
                                                |parent| {
                                                    parent
                                                        .child(
                                                            Button::new()
                                                                .look(Look::new().ml_auto())
                                                                .size(ButtonSize::Sm)
                                                                .variant(ButtonVariant::Ghost)
                                                                .on_click(bring_back)
                                                                .child(UndoIcon::new())
                                                                .child("Bring back the last one"),
                                                        )
                                                },
                                            ),
                                    )
                                    .when(
                                        shown.is_empty() && !waits_here,
                                        |parent| {
                                            parent
                                                .child(
                                                    div()
                                                        .look(
                                                            Look::new()
                                                                .text_color(theme().muted_foreground)
                                                                .py_16()
                                                                .text_center()
                                                                .text_size(px(13.0)),
                                                        )
                                                        .child(empty_line_of(shows_kept)),
                                                )
                                        },
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .grid()
                                                    .grid_cols(2)
                                                    .items_start()
                                                    .gap_3()
                                                    .at_container(px(576.0), |look| look.grid_cols(3))
                                                    .at_container(px(896.0), |look| look.grid_cols(4)),
                                            )
                                            .when(
                                                waits_here,
                                                |parent| {
                                                    parent
                                                        .children(
                                                            (0..drawing.read().count)
                                                                .map(|place| {
                                                                    div()
                                                                        .id(format!("waiting-{place}"))
                                                                        .look(waiting_look_of(&drawing.read().ratio))
                                                                        .data("aria-hidden", true)
                                                                }),
                                                        )
                                                },
                                            )
                                            .children(
                                                shown
                                                    .into_iter()
                                                    .map(|shot| {
                                                        html::button()
                                                            .key(shot.id)
                                                            .look(tile_look_of(open() == Some(shot.id)))
                                                            .id(tile_id_of(&base.peek(), shot.id))
                                                            .aria_label(format!("Open: {}", alt_of(& shot)))
                                                            .aria_pressed(open() == Some(shot.id))
                                                            .on_click({
                                                                let open = open.clone();
                                                                let shot = shot.clone();
                                                                move |_| open.set(Some(shot.id))
                                                            })
                                                            .child(
                                                                Picture::new()
                                                                    .look(
                                                                        cn([Look::new().w_full(), ratio_look_of(&shot.ratio)]),
                                                                    )
                                                                    .seed(shot.seed)
                                                                    .label(alt_of(&shot)),
                                                            )
                                                            .when(
                                                                shot.is_kept,
                                                                |parent| {
                                                                    parent
                                                                        .child(
                                                                            div()
                                                                                .look(
                                                                                    Look::new()
                                                                                        .bg(theme().card)
                                                                                        .absolute()
                                                                                        .top_2()
                                                                                        .right_2()
                                                                                        .size_6()
                                                                                        .flex()
                                                                                        .flex_col()
                                                                                        .items_center()
                                                                                        .justify_center()
                                                                                        .rounded(theme().radius_md)
                                                                                        .svg_look(|look| look.size_3p5()),
                                                                                )
                                                                                .data("aria-hidden", true)
                                                                                .child(BookmarkIcon::new()),
                                                                        )
                                                                },
                                                            )
                                                    }),
                                            ),
                                    ),
                            )
                            .when_some(
                                detail,
                                |parent, shot| {
                                    parent
                                        .child(
                                            Detail::new(shot.clone())
                                                .key(shot.id)
                                                .is_busy(busy)
                                                .on_close({
                                                    let open = open.clone();
                                                    let shot = shot.clone();
                                                    move |_| {
                                                        open.set(None);
                                                        focus_on(&tile_id_of(&base.peek(), shot.id));
                                                    }
                                                })
                                                .on_keep({
                                                    let shot = shot.clone();
                                                    let shots = shots.clone();
                                                    move |_| {
                                                        let next = with_kept(&shots.peek(), shot.id);
                                                        shots.set(next);
                                                    }
                                                })
                                                .on_vary({
                                                    let shot = shot.clone();
                                                    {
                                                        let order = order.clone();
                                                        move |_| {
                                                            let mut next = order.peek().clone();
                                                            next.prompt = shot.prompt.clone();
                                                            next.style = shot.style.clone();
                                                            next.ratio = shot.ratio.clone();
                                                            next.seed = shot.seed + 1;
                                                            drawing.set(next);
                                                            filter.set("all".to_string());
                                                            is_drawing.set(true);
                                                        }
                                                    }
                                                })
                                                .on_reuse({
                                                    let shot = shot.clone();
                                                    move |_| {
                                                        let mut next = order.peek().clone();
                                                        next.prompt = shot.prompt.clone();
                                                        next.style = shot.style.clone();
                                                        next.ratio = shot.ratio.clone();
                                                        order.set(next);
                                                    }
                                                })
                                                .on_remove(move |_| {
                                                    let place = shots
                                                        .peek()
                                                        .iter()
                                                        .position(|entry| entry.id == shot.id);
                                                    if let Some(place) = place {
                                                        let gone = shots.write().remove(place);
                                                        removed.set(Some((place, gone)));
                                                    }
                                                    open.set(None);
                                                }),
                                        )
                                },
                            ),
                    ),
            )
    }
}
