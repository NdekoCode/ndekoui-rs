pub mod article_page;
pub mod contents;
pub mod data;
pub mod model;

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::CheckIcon;
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::sidebar::{SidebarInset, SidebarProvider, SidebarTrigger};

use self::article_page::ArticlePage;
use self::contents::Contents;
use self::data::Article;
use self::model::{Reader, anchor_of, read_label_of};

fn outline_link_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .block()
        .rounded(theme().radius_md)
        .px_2()
        .py_1()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.text_color(theme().foreground))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

struct Outline {
    key: Key,
    article: &'static Article,
}

component!(Outline);

impl Outline {
    #[track_caller]
    pub fn new(article: &'static Article) -> Self {
        Self {
            key: Key::here(),
            article,
        }
    }
}

impl RenderOnce for Outline {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { article, .. } = self;

        div()
            .look(
                Look::new()
                    .sticky()
                    .top_0()
                    .hidden()
                    .w(rems(13.0))
                    .flex_shrink_0()
                    .self_start()
                    .px_3()
                    .py_9()
                    .at_container_named("sidebar", px(1024.0), |look| look.block()),
            )
            .role(Role::Navigation)
            .aria_label("On this page")
            .child(
                div()
                    .look(
                        Look::new()
                            .px_2()
                            .pb_1p5()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child("On this page"),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .role(Role::List)
                    .children(article.parts.iter().map(|part| {
                        div().id(part.id).child(
                            html::anchor()
                                .look(outline_link_look())
                                .href(anchor_of(part.id))
                                .child(part.title),
                        )
                    })),
            )
    }
}

struct DocsBar {
    key: Key,
    reader: Signal<Reader>,
}

component!(DocsBar);

impl DocsBar {
    #[track_caller]
    pub fn new(reader: Signal<Reader>) -> Self {
        Self {
            key: Key::here(),
            reader,
        }
    }
}

impl RenderOnce for DocsBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { reader, .. } = self;

        let reader = reader;
        let article = reader.read().article();
        let is_read = reader.read().is_read(article.id);
        div()
            .look(
                Look::new()
                    .flex()
                    .h(rems(3.5))
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .px_3(),
            )
            .child(SidebarTrigger::new().label("Toggle the contents"))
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
                    .child(article.title),
            )
            .child(
                Button::new()
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .aria_pressed(is_read)
                    .on_click(move |_| reader.write().toggle_read())
                    .when(is_read, |parent| {
                        parent.child(
                            CheckIcon::new()
                                .look(Look::new().text_color(theme().success_foreground)),
                        )
                    })
                    .child(read_label_of(is_read)),
            )
    }
}

pub struct AppShells09 {
    key: Key,
}

component!(AppShells09);
ndekoui_gpui::default_new!(AppShells09);

#[allow(dead_code)]
impl AppShells09 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppShells09 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let reader = use_signal(window, cx, Reader::new);
        let article = reader.read().article();
        let message = reader.read().spoken.clone();
        div()
            .look(
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .h(vh(100.0))
                    .w_full()
                    .overflow_hidden(),
            )
            .child(
                SidebarProvider::new()
                    .look(Look::new().h_full())
                    .child(Contents::new(reader))
                    .child(SidebarInset::new().child(DocsBar::new(reader)).children(
                        std::iter::once(article).map(|shown| {
                            div()
                                .id(shown.id)
                                .look(Look::new().flex().min_h_0().flex_1().overflow_y_scroll())
                                .role(Role::Main)
                                .child(ArticlePage::new(shown, reader))
                                .child(Outline::new(shown))
                        }),
                    )),
            )
            .child(LiveRegion::new().message(message))
    }
}
