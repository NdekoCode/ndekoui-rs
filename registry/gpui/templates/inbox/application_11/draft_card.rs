use gpui::Role;
use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::BookOpenIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::words::{count_of, leading_space_of};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::mesh_tile::MeshTile;
use crate::components::ui::streamed_text::{
    StreamCaret, ink_class_of, shown_count_of, use_revealed_count,
};

use super::data::{ARTICLES, Article, DraftToken, WRITER, draft_tokens};
use super::session::DRAFT_WORD_MS;

fn mark_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .h_4()
        .min_w_4()
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .px_1()
        .text_size(px(10.0))
        .line_height(relative(1.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn source_chip_look() -> Look {
    Look::new()
        .bg(theme().card)
        .flex()
        .h_7()
        .max_w_full()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .pl_1p5()
        .pr_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::OPACITY | Moves::MOVE, 300, Curve::OutStrong)
        .dark(|look| look.bg(theme().foreground.opacity(0.06)))
}

const LANDING_DELAY: [fn() -> Look; 3] = [
    || Look::new().transition_delay(0),
    || Look::new().transition_delay(100),
    || Look::new().transition_delay(200),
];

fn status_of(is_streaming: bool) -> String {
    if is_streaming {
        return "Writing".to_string();
    }
    count_of(ARTICLES.len(), "source", None)
}

fn landing_of(has_landed: bool) -> Look {
    if has_landed {
        return Look::new().scale(1.0).opacity(1.0);
    }
    Look::new().invisible().scale(1.04).opacity(0.0)
}

fn mark_look_of(ink: Option<Look>) -> Look {
    cn([mark_look(), Look::new().ml_1(), ink.unwrap_or_default()])
}

fn cite_view(article: u32, ink: Option<Look>) -> AnyElement {
    div()
        .look(mark_look_of(ink))
        .child(div().look(Look::new().sr_only()).child("Source "))
        .child(article.to_string())
        .into_any_element()
}

fn word_view(index: usize, text: String, ink: Option<Look>, has_caret: bool) -> Roots {
    Roots::new().child(leading_space_of(index)).child(
        div()
            .look(ink.unwrap_or_default())
            .child(text)
            .when(has_caret, |parent| parent.child(StreamCaret::new())),
    )
}

fn token_view(index: usize, token: DraftToken, shown: usize, is_streaming: bool) -> Roots {
    let is_shown = index < shown;
    let ink = ink_class_of(is_streaming, is_shown);
    let is_last_shown = index + 1 == shown;
    let has_caret = is_streaming && is_last_shown;
    match token {
        DraftToken::Cite(article) => Roots::new().child(cite_view(article, ink)),
        DraftToken::Word(text) => word_view(index, text, ink, has_caret),
    }
}

struct SourceChip {
    key: Key,
    article: &'static Article,
    order: usize,
    has_landed: bool,
}

component!(SourceChip);

impl SourceChip {
    #[track_caller]
    pub fn new(article: &'static Article) -> Self {
        Self {
            key: Key::here(),
            article,
            order: 0,
            has_landed: false,
        }
    }

    pub fn order(mut self, order: usize) -> Self {
        self.order = order;
        self
    }

    pub fn has_landed(mut self, has_landed: bool) -> Self {
        self.has_landed = has_landed;
        self
    }
}

impl RenderOnce for SourceChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            article,
            order,
            has_landed,
            ..
        } = self;

        let chip_look = cn([
            source_chip_look(),
            (LANDING_DELAY[order])(),
            landing_of(has_landed),
        ]);
        let number_look = cn([mark_look(), Look::new().rounded_full()]);

        div()
            .look(chip_look)
            .child(div().look(number_look).child(article.number.to_string()))
            .child(
                BookOpenIcon::new().look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .size_3p5()
                        .flex_shrink_0(),
                ),
            )
            .child(
                div()
                    .look(Look::new().min_w_0().truncate())
                    .child(article.title),
            )
    }
}

pub struct DraftCard {
    key: Key,
    is_streaming: bool,
    is_active: bool,
    is_insert_pressed: bool,
    on_insert: EventHandler<()>,
    on_edit: EventHandler<()>,
    on_discard: EventHandler<()>,
}

component!(DraftCard);
ndekoui_gpui::default_new!(DraftCard);

#[allow(dead_code)]
impl DraftCard {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_streaming: false,
            is_active: false,
            is_insert_pressed: false,
            on_insert: Callback::new(|_| {}),
            on_edit: Callback::new(|_| {}),
            on_discard: Callback::new(|_| {}),
        }
    }

    pub fn is_streaming(mut self, is_streaming: bool) -> Self {
        self.is_streaming = is_streaming;
        self
    }

    pub fn is_active(mut self, is_active: bool) -> Self {
        self.is_active = is_active;
        self
    }

    pub fn is_insert_pressed(mut self, is_insert_pressed: bool) -> Self {
        self.is_insert_pressed = is_insert_pressed;
        self
    }

    pub fn on_insert(mut self, on_insert: impl Fn(()) + 'static) -> Self {
        self.on_insert = Callback::new(on_insert);
        self
    }

    pub fn on_edit(mut self, on_edit: impl Fn(()) + 'static) -> Self {
        self.on_edit = Callback::new(on_edit);
        self
    }

    pub fn on_discard(mut self, on_discard: impl Fn(()) + 'static) -> Self {
        self.on_discard = Callback::new(on_discard);
        self
    }
}

impl RenderOnce for DraftCard {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            is_streaming,
            is_active,
            is_insert_pressed,
            on_insert,
            on_edit,
            on_discard,
            ..
        } = self;

        let tokens = use_hook(window, cx, draft_tokens);
        let total = tokens.len();
        let is_running = is_streaming && is_active;
        let count = use_revealed_count(window, cx, total, is_running, DRAFT_WORD_MS, 1);
        let shown = shown_count_of(is_streaming, count, total);
        let status = status_of(is_streaming);
        let has_landed = !is_streaming;
        let insert_look = pressed_solid_of(is_insert_pressed);

        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.04))
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .rounded(theme().radius_lg)
                    .p_3(),
            )
            .role(Role::Region)
            .aria_label("Draft from the copilot")
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_2())
                    .child(
                        MeshTile::new()
                            .seed(WRITER.name)
                            .color(series_color_of(WRITER.series)),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Draft from the copilot"),
                    )
                    .child(
                        Swap::new()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .swap_key(status.clone())
                            .content(move || status.clone()),
                    ),
            )
            .child(
                div()
                    .look(Look::new().text_size(px(13.0)).line_height(relative(1.625)))
                    .children(tokens.iter().enumerate().flat_map(|(index, token)| {
                        token_view(index, token.clone(), shown, is_streaming)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().gap_1p5())
                    .role(Role::List)
                    .aria_label("Sources of the draft")
                    .children(ARTICLES.iter().enumerate().map(|(order, article)| {
                        SourceChip::new(article)
                            .key(article.number.to_string())
                            .order(order)
                            .has_landed(has_landed)
                    })),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_wrap().items_center().gap_2())
                    .child(
                        Button::new()
                            .look(insert_look)
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .aria_label("Insert the draft")
                            .disabled(is_streaming)
                            .on_click(move |_| on_insert.call(()))
                            .child("Insert"),
                    )
                    .child(
                        Button::new()
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .aria_label("Edit the draft")
                            .disabled(is_streaming)
                            .on_click(move |_| on_edit.call(()))
                            .child("Edit"),
                    )
                    .child(
                        Button::new()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .r#type("button")
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Ghost)
                            .aria_label("Discard the draft")
                            .disabled(is_streaming)
                            .on_click(move |_| on_discard.call(()))
                            .child("Discard"),
                    ),
            )
    }
}
