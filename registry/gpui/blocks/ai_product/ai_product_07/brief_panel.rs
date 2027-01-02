use gpui::Role;
use ndekoui_gpui::css::css_color;
use ndekoui_gpui::motion::{TravelGroup, use_travel};
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::ControlSize;
use crate::components::ui::chat_motion::Fold;
use crate::components::ui::chip::Chip;
use crate::components::ui::input::Input;
use crate::components::ui::settle::{Settle, SettleItem};

use super::data::{Direction, RESULT_COUNT, direction_of};
use super::direction_art::{DirectionArt, ResultDrawing};
use super::direction_tiles::{ART_TRAVEL, art_style_look};
use super::generate_bar::GenerateBar;
use super::session::{DirectionState, Phase};

fn panel_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .container()
        .flex()
        .flex_col()
        .gap_5()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .at_container(px(512.0), |look| look.p_5())
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn grid_look() -> Look {
    Look::new()
        .grid()
        .grid_cols(2)
        .gap_2()
        .at_container(px(512.0), |look| look.grid_cols(3))
}

fn slot_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .overflow_hidden()
        .rounded(theme().radius_lg)
}

struct Reveal {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(Reveal);

impl Reveal {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for Reveal {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// A new brief comes up once the drawing has travelled.
fn reveal_look_of(should_reduce_motion: bool) -> Look {
    if should_reduce_motion {
        return Look::new()
            .transition(Moves::OPACITY, 200, Curve::InOut)
            .starting(|look| look.opacity(0.0));
    }
    Look::new()
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .transition_delay(180)
        .starting(|look| look.opacity(0.0).translate_y(px(6.0)))
}

impl RenderOnce for Reveal {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { look, children, .. } = self;

        let reveal = reveal_look_of(prefers_reduced_motion(cx));
        div().look(cn([look, reveal])).children(children)
    }
}

struct EmptySlot {
    key: Key,
}

component!(EmptySlot);

impl EmptySlot {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for EmptySlot {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .hairline_border()
                    .border_color(theme().foreground.opacity(0.2))
                    .flex()
                    .min_h_48()
                    .flex_col()
                    .items_start()
                    .justify_center()
                    .gap_1()
                    .rounded(theme().radius_xl)
                    .border_dashed()
                    .p_6(),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_sm()
                            .line_height(rems(1.25))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("No direction picked yet"),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .max_w_96()
                            .text_size(px(13.0)),
                    )
                    .child(
                        "Its palette, type pair and three keywords land here as a brief you can change",
                    ),
            )
    }
}

struct PaletteChips {
    key: Key,
    direction: &'static Direction,
}

component!(PaletteChips);

impl PaletteChips {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for PaletteChips {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        div()
            .look(Look::new().flex().flex_wrap().gap_1p5())
            .role(Role::List)
            .aria_label("Palette")
            .children(direction.swatches.iter().map(|swatch| {
                div().id(swatch.name).child(
                    Chip::new()
                        .color(css_color(swatch.color))
                        .child(swatch.name),
                )
            }))
    }
}

struct TypePair {
    key: Key,
    direction: &'static Direction,
}

component!(TypePair);

impl TypePair {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for TypePair {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        let display_look = cn([
            Look::new()
                .text_xl()
                .line_height(relative(1.25))
                .font_weight(FontWeight::SEMIBOLD),
            direction.display.look(),
        ]);
        let text_look = cn([Look::new().text_size(px(13.0)), direction.text.look()]);
        let display_label = direction.display.label();
        let text_label = direction.text.label();
        div()
            .look(Look::new().flex().flex_col().gap_1())
            .child(
                div()
                    .look(display_look)
                    .child(format!("{display_label} for headlines")),
            )
            .child(
                div()
                    .look(text_look)
                    .child(format!("{text_label} for the text that is read at length")),
            )
    }
}

struct KeywordField {
    key: Key,
    index: usize,
    keyword: String,
    is_locked: bool,
    on_edit: EventHandler<(usize, String)>,
}

component!(KeywordField);

impl KeywordField {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            index: 0,
            keyword: String::new(),
            is_locked: false,
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn index(mut self, index: usize) -> Self {
        self.index = index;
        self
    }

    pub fn keyword(mut self, keyword: impl Into<String>) -> Self {
        self.keyword = keyword.into();
        self
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((usize, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for KeywordField {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            index,
            keyword,
            is_locked,
            on_edit,
            ..
        } = self;

        let number = index + 1;
        div().child(
            Input::new()
                .look(Look::new().w_auto().min_w_20())
                .size(ControlSize::Sm)
                .aria_label(format!("Keyword {number}"))
                .maxlength(24)
                .value(keyword)
                .disabled(is_locked)
                .on_value_change(move |text: String| on_edit.call((index, text))),
        )
    }
}

struct Keywords {
    key: Key,
    keywords: Vec<String>,
    is_locked: bool,
    on_edit: EventHandler<(usize, String)>,
}

component!(Keywords);

impl Keywords {
    #[track_caller]
    pub fn new(keywords: Vec<String>) -> Self {
        Self {
            key: Key::here(),
            keywords,
            is_locked: false,
            on_edit: Callback::new(|_| {}),
        }
    }

    pub fn is_locked(mut self, is_locked: bool) -> Self {
        self.is_locked = is_locked;
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn((usize, String)) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }
}

impl RenderOnce for Keywords {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            keywords,
            is_locked,
            on_edit,
            ..
        } = self;

        div()
            .look(Look::new().flex().flex_wrap().gap_1p5())
            .role(Role::List)
            .aria_label("Keywords")
            .children(keywords.iter().enumerate().map(|(index, keyword)| {
                KeywordField::new()
                    .key(index)
                    .index(index)
                    .keyword(keyword.clone())
                    .is_locked(is_locked)
                    .on_edit({
                        let on_edit = on_edit.clone();
                        move |event| on_edit.call(event)
                    })
            }))
    }
}

struct ResultSlots {
    key: Key,
}

component!(ResultSlots);

impl ResultSlots {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ResultSlots {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(grid_look())
            .role(Role::List)
            .data("aria-hidden", true)
            .children((0..RESULT_COUNT).map(|index| {
                div()
                    .id(index)
                    .look(slot_look())
                    .child(div().look(Look::new().block().aspect_ratio(4.0 / 3.0)))
            }))
    }
}

struct Results {
    key: Key,
    direction: &'static Direction,
}

component!(Results);

impl Results {
    #[track_caller]
    pub fn new(direction: &'static Direction) -> Self {
        Self {
            key: Key::here(),
            direction,
        }
    }
}

impl RenderOnce for Results {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { direction, .. } = self;

        div()
            .look(grid_look())
            .role(Role::List)
            .aria_label("Options")
            .children((0..RESULT_COUNT).map(|index| {
                div()
                    .id(index)
                    .look(slot_look())
                    .child(SettleItem::new().child(ResultDrawing::new(direction).index(index)))
            }))
    }
}

struct BriefArt {
    key: Key,
    direction: &'static Direction,
    group: TravelGroup,
}

component!(BriefArt);

impl BriefArt {
    #[track_caller]
    pub fn new(direction: &'static Direction, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            direction,
            group,
        }
    }
}

impl RenderOnce for BriefArt {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            direction, group, ..
        } = self;

        let part = group.part(direction.id.key());
        let travel = use_travel(window, cx, part, ART_TRAVEL);
        div()
            .look(cn([
                art_style_look(),
                Look::new().block().overflow_hidden(),
            ]))
            .child(DirectionArt::new(direction))
            .carried(travel)
    }
}

pub struct BriefPanel {
    key: Key,
    state: DirectionState,
    pressed: Option<&'static str>,
    group: TravelGroup,
    on_keyword: EventHandler<(usize, String)>,
    on_generate: EventHandler<()>,
    on_start_over: EventHandler<()>,
}

component!(BriefPanel);

#[allow(dead_code)]
impl BriefPanel {
    #[track_caller]
    pub fn new(state: DirectionState, group: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            state,
            pressed: None,
            group,
            on_keyword: Callback::new(|_| {}),
            on_generate: Callback::new(|_| {}),
            on_start_over: Callback::new(|_| {}),
        }
    }

    pub fn pressed(mut self, pressed: Option<&'static str>) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn on_keyword(mut self, on_keyword: impl Fn((usize, String)) + 'static) -> Self {
        self.on_keyword = Callback::new(on_keyword);
        self
    }

    pub fn on_generate(mut self, on_generate: impl Fn(()) + 'static) -> Self {
        self.on_generate = Callback::new(on_generate);
        self
    }

    pub fn on_start_over(mut self, on_start_over: impl Fn(()) + 'static) -> Self {
        self.on_start_over = Callback::new(on_start_over);
        self
    }
}

impl RenderOnce for BriefPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            state,
            pressed,
            group,
            on_keyword,
            on_generate,
            on_start_over,
            ..
        } = self;

        let Some(picked_id) = state.picked_id else {
            return EmptySlot::new().into_any_element();
        };
        let direction = direction_of(picked_id);
        let pick_key = picked_id.key();
        let is_generating = state.phase == Phase::Generating;
        let is_done = state.phase == Phase::Done;
        let has_results = is_generating || is_done;
        let is_generate_pressed = pressed == Some("generate");
        div()
            .look(panel_look())
            .role(Role::Region)
            .aria_label(format!("Brief: {}", direction.name))
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_col()
                            .gap_4()
                            .at_container(px(512.0), |look| look.flex_row().items_start()),
                    )
                    .child(
                        div()
                            .look(Look::new().w_full().max_w_72().flex_shrink_0())
                            .children(
                                [pick_key]
                                    .into_iter()
                                    .map(|key| BriefArt::new(direction, group).key(key)),
                            ),
                    )
                    .children([pick_key].into_iter().map(|key| {
                        Reveal::new()
                            .key(format!("{key}-brief"))
                            .look(Look::new().flex().min_w_0().flex_1().flex_col().gap_4())
                            .child(
                                div()
                                    .look(Look::new().flex().flex_col().gap_1())
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(direction.name),
                                    )
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().muted_foreground)
                                                    .text_size(px(13.0)),
                                            )
                                            .child(direction.line),
                                    ),
                            )
                            .child(PaletteChips::new(direction))
                            .child(TypePair::new(direction))
                    })),
            )
            .children([pick_key].into_iter().map(|key| {
                Reveal::new()
                    .key(format!("{key}-keywords"))
                    .look(Look::new().flex().flex_col().gap_2())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child("Keywords"),
                    )
                    .child(
                        Keywords::new(state.keywords.clone())
                            .is_locked(is_generating)
                            .on_edit({
                                let on_keyword = on_keyword.clone();
                                move |event| on_keyword.call(event)
                            }),
                    )
            }))
            .child(
                GenerateBar::new(state.phase)
                    .progress(state.progress)
                    .is_pressed(is_generate_pressed)
                    .on_generate(move |event| on_generate.call(event))
                    .on_start_over(move |event| on_start_over.call(event)),
            )
            .child(
                Fold::new()
                    .open(has_results)
                    .when(is_generating, |parent| parent.child(ResultSlots::new()))
                    .when(is_done, |parent| {
                        parent.child(Settle::new().is_shown(true).child(Results::new(direction)))
                    }),
            )
            .into_any_element()
    }
}
