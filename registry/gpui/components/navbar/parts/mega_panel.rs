use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::navigation_menu::NavigationMenuLink;
use ndekoui_gpui::prelude::*;

use super::mega_inks::on_photo_look;
use super::mega_model::{MenuCard, MenuColumn, MenuLink, MenuPhoto, NavLink};

fn link_look() -> Look {
    Look::new()
        .flex()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .text_sm()
        .line_height(rems(1.25))
        .transition(Moves::COLORS | Moves::SHADOW, 150, Curve::Default)
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.5)))
}

fn link_ground_look() -> Look {
    Look::new()
        .hover(|look| look.bg(theme().foreground.opacity(0.05)))
        .focus(|look| look.bg(theme().foreground.opacity(0.05)))
        .dark(|look| {
            look.hover(|look| look.bg(theme().foreground.opacity(0.12)))
                .focus(|look| look.bg(theme().foreground.opacity(0.12)))
        })
}

fn word_link_look() -> Look {
    Look::new()
        .px_2p5()
        .py_2()
        .text_color(theme().muted_foreground)
        .hover(|look| look.text_color(theme().foreground))
}

fn ground_of(card: &MenuCard) -> Look {
    if card.photo.is_some() {
        return on_photo_look();
    }
    card.ink.look()
}

fn gap_of(column: &MenuColumn) -> Look {
    if column.card.is_some() {
        return Look::new().gap_1();
    }
    Look::new()
}

fn key_of(column: &MenuColumn) -> &'static str {
    if let Some(card) = column.card {
        return card.label;
    }
    let first = column.links.first();
    first.map(|link| link.label).unwrap_or_default()
}

fn card_photo(photo: MenuPhoto) -> AnyElement {
    div()
        .look(
            Look::new()
                .absolute()
                .left_0()
                .right_0()
                .top_12()
                .bottom_0()
                .z(-10)
                .overflow_hidden(),
        )
        .child(
            img(photo.src)
                .look(
                    Look::new()
                        .absolute()
                        .inset_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                )
                .aria_label(""),
        )
        .child(
            div().look(
                Look::new()
                    .absolute()
                    .left_0()
                    .right_0()
                    .top_0()
                    .h(rems(7.0))
                    .using(|look, vars| {
                        look.gradient(
                            180.0,
                            &[
                                (vars.color("night"), 0.0),
                                (vars.color("night").opacity(0.0), 1.0),
                            ],
                        )
                    }),
            ),
        )
        .into_any_element()
}

fn card_link(card: &MenuCard) -> AnyElement {
    let own_link_look = cn([
        link_look(),
        Look::new()
            .group("card")
            .flex_1()
            .items_stretch()
            .rounded(theme().radius_lg),
    ]);
    let ground_look = cn([
        Look::new()
            .relative()
            .flex()
            .min_h(rems(15.0))
            .w_full()
            .flex_col()
            .overflow_hidden()
            .rounded(theme().radius_lg),
        ground_of(card),
    ]);
    let photo = card.photo.map(card_photo);
    let picture = (card.picture)();
    NavigationMenuLink::new()
        .look(own_link_look)
        .close_on_click(true)
        .href(card.href)
        .child(
            div()
                .look(ground_look)
                .children(photo)
                .child(
                    div()
                        .look(Look::new().p_4().pb_0())
                        .child(
                            html::inline()
                                .look(
                                    Look::new()
                                        .text_base()
                                        .line_height(rems(1.5))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child(card.label)
                                .child(
                                    ArrowRightIcon::new()
                                        .look(
                                            Look::new()
                                                .ml_1p5()
                                                .block()
                                                .size_4()
                                                .transition(Moves::MOVE, 150, Curve::Default)
                                                .group_hover("card", |look| {
                                                    look.translate_x(rems(0.125))
                                                }),
                                        )
                                        .stroke_width(1.5),
                                ),
                        )
                        .child(
                            div()
                                .look(
                                    Look::new()
                                        .mt_1()
                                        .text_size(px(13.0))
                                        .line_height(rems(1.25))
                                        .using(|look, vars| {
                                            look.text_color(vars.color("ink-muted"))
                                        }),
                                )
                                .child(card.line),
                        ),
                )
                .child(
                    div()
                        .look(Look::new().mt_auto().px_4().pt_4())
                        .data("aria-hidden", true)
                        .child(picture),
                ),
        )
        .into_any_element()
}

fn page_link(link: &MenuLink) -> AnyElement {
    let Some(icon) = link.icon else {
        let word_look = cn([link_look(), link_ground_look(), word_link_look()]);
        return NavigationMenuLink::new()
            .look(word_look)
            .close_on_click(true)
            .href(link.href)
            .child(link.label)
            .into_any_element();
    };
    let own_link_look = cn([
        link_look(),
        link_ground_look(),
        Look::new().items_start().gap_3().p_2p5(),
    ]);
    let icon_look = Look::new()
        .text_color(theme().muted_foreground)
        .mt_0p5()
        .size_4()
        .flex_shrink_0();
    let glyph = icon
        .draw()
        .look(icon_look)
        .stroke_width(1.5)
        .into_any_element();
    let line = link.line.unwrap_or_default();
    NavigationMenuLink::new()
        .look(own_link_look)
        .close_on_click(true)
        .href(link.href)
        .child(glyph)
        .child(
            div()
                .look(Look::new().flex().flex_col().gap_0p5())
                .child(
                    div()
                        .look(Look::new().font_weight(FontWeight::MEDIUM))
                        .child(link.label),
                )
                .child(
                    div()
                        .look(
                            Look::new()
                                .text_color(theme().muted_foreground)
                                .text_xs()
                                .line_height(rems(1.0)),
                        )
                        .child(line),
                ),
        )
        .into_any_element()
}

fn more_link(link: NavLink) -> AnyElement {
    let own_link_look = cn([
        link_look(),
        link_ground_look(),
        word_link_look(),
        Look::new()
            .text_color(theme().foreground)
            .font_weight(FontWeight::MEDIUM),
    ]);
    NavigationMenuLink::new()
        .look(own_link_look)
        .close_on_click(true)
        .href(link.href)
        .child(link.label)
        .child(
            ArrowRightIcon::new()
                .look(Look::new().size_4())
                .stroke_width(1.5),
        )
        .into_any_element()
}

struct Column {
    key: Key,
    column: &'static MenuColumn,
}

component!(Column);

impl Column {
    #[track_caller]
    pub fn new(column: &'static MenuColumn) -> Self {
        Self {
            key: Key::here(),
            column,
        }
    }
}

impl RenderOnce for Column {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { column, .. } = self;

        let column_look = cn([Look::new().flex().flex_col(), gap_of(column)]);
        div()
            .look(column_look)
            .role(Role::List)
            .when_some(column.card.as_ref(), |parent, card| {
                parent.child(
                    div()
                        .look(Look::new().flex().flex_1())
                        .child(card_link(card)),
                )
            })
            .children(
                column
                    .links
                    .iter()
                    .map(|link| div().id(link.label).child(page_link(link))),
            )
            .when_some(column.more, |parent, more| {
                parent.child(div().child(more_link(more)))
            })
    }
}

pub struct MegaPanel {
    key: Key,
    columns: &'static [MenuColumn],
}

component!(MegaPanel);

#[allow(dead_code)]
impl MegaPanel {
    #[track_caller]
    pub fn new(columns: &'static [MenuColumn]) -> Self {
        Self {
            key: Key::here(),
            columns,
        }
    }
}

impl RenderOnce for MegaPanel {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { columns, .. } = self;

        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(4)
                    .gap_2()
                    .children_look(|look| look.min_w_0()),
            )
            .children(
                columns
                    .iter()
                    .map(|column| Column::new(column).key(key_of(column))),
            )
    }
}
