use ndekoui_gpui::icons::{CheckIcon, LeafIcon, SearchIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::input::Input;
use crate::components::ui::sidebar::{
    Sidebar, SidebarContent, SidebarFooter, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarMenu, SidebarMenuButton, SidebarMenuButtonSize, SidebarMenuItem,
};

use super::data::{Article, SECTIONS};
use super::model::Reader;

fn meter_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

struct ArticleItem {
    key: Key,
    article: &'static Article,
    reader: Signal<Reader>,
}

component!(ArticleItem);

impl ArticleItem {
    #[track_caller]
    pub fn new(article: &'static Article, reader: Signal<Reader>) -> Self {
        Self {
            key: Key::here(),
            article,
            reader,
        }
    }
}

impl RenderOnce for ArticleItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            article, reader, ..
        } = self;

        let reader = reader;
        let is_active = reader.read().article().id == article.id;
        let is_read = reader.read().is_read(article.id);
        SidebarMenuItem::new().child(
            SidebarMenuButton::new()
                .look(Look::new().font_weight(FontWeight::NORMAL))
                .size(SidebarMenuButtonSize::Sm)
                .is_active(is_active)
                .on_click({
                    let article = article;
                    move |_| reader.write().open(article.id)
                })
                .child(
                    div()
                        .look(Look::new().min_w_0().flex_1().truncate())
                        .child(article.title),
                )
                .when(is_read, |parent| {
                    parent
                        .child(
                            CheckIcon::new().look(
                                Look::new()
                                    .text_color(theme().success_foreground)
                                    .size_3p5(),
                            ),
                        )
                        .child(div().look(Look::new().sr_only()).child("Read"))
                }),
        )
    }
}

pub struct Contents {
    key: Key,
    reader: Signal<Reader>,
}

component!(Contents);

#[allow(dead_code)]
impl Contents {
    #[track_caller]
    pub fn new(reader: Signal<Reader>) -> Self {
        Self {
            key: Key::here(),
            reader,
        }
    }
}

impl RenderOnce for Contents {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { reader, .. } = self;

        let reader = reader;
        let query = reader.read().query.clone();
        let has_no_match = reader.read().has_no_match();
        let mut sections = SECTIONS.to_vec();
        sections.retain(|section| !reader.read().articles_in(section).is_empty());
        let progress = reader.read().progress_text();
        let progress_style = reader.read().progress_style();
        Sidebar::new()
            .label("Guide")
            .width("17rem")
            .child(
                SidebarHeader::new()
                    .look(Look::new().gap_3().p_3())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .h_8()
                                    .items_center()
                                    .gap_2()
                                    .px_1()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::SEMIBOLD),
                            )
                            .child(
                                LeafIcon::new()
                                    .look(Look::new().text_color(theme().primary_ink).size_4()),
                            )
                            .child("Planter guide"),
                    )
                    .child(
                        div()
                            .look(Look::new().relative())
                            .child(
                                SearchIcon::new().look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .pointer_events_none()
                                        .absolute()
                                        .top_1_2()
                                        .left_2p5()
                                        .size_4()
                                        .translate_y(relative(-0.5)),
                                ),
                            )
                            .child(
                                Input::new()
                                    .look(Look::new().pl_8())
                                    .r#type("search")
                                    .aria_label("Filter the pages")
                                    .placeholder("Filter the pages")
                                    .value(query)
                                    .on_value_change({
                                        let reader = reader.clone();
                                        move |text: String| reader.write().query = text
                                    }),
                            ),
                    ),
            )
            .child(
                SidebarContent::new()
                    .when(has_no_match, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .px_5()
                                        .py_3()
                                        .text_xs()
                                        .line_height(rems(1.0)),
                                )
                                .child("No page says that. Try a shorter word."),
                        )
                    })
                    .children(sections.into_iter().map(|section| {
                        SidebarGroup::new()
                            .key(section)
                            .look(Look::new().py_1())
                            .child(SidebarGroupLabel::new().child(section))
                            .child(
                                SidebarMenu::new().children(
                                    reader
                                        .read()
                                        .articles_in(section)
                                        .into_iter()
                                        .map(|article| {
                                            ArticleItem::new(article, reader).key(article.id)
                                        }),
                                ),
                            )
                    })),
            )
            .child(
                SidebarFooter::new()
                    .look(Look::new().gap_1p5().p_4())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(progress),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .bg(theme().foreground.opacity(0.1))
                                    .h_1p5()
                                    .overflow_hidden()
                                    .rounded_full(),
                            )
                            .data("aria-hidden", true)
                            .child(div().look(cn([meter_look(), progress_style]))),
                    ),
            )
    }
}
