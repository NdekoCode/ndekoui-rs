use gpui::{ClickEvent, Role};
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::ArrowRightIcon;
use ndekoui_gpui::prelude::*;

use crate::components::lib::recipes::focus_ring;
use crate::components::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use super::callout::Callout;
use super::code_block::CodeBlock;
use super::inline_text::InlineText;
use super::install::{Install, InstallControls};
use super::pages::{Block, PageId, PageLink};

fn table_tray_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn link_look() -> Look {
    Look::new()
        .group("group")
        .text_color(theme().primary_ink)
        .flex()
        .items_center()
        .gap_1p5()
        .rounded(theme().radius_sm)
        .py_1()
        .text_size(px(15.0))
        .font_weight(FontWeight::MEDIUM)
        .hover(|look| look.underline())
}

fn bullet_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.3))
        .size_1p5()
        .flex_shrink_0()
        .using(|look, vars| look.translate_y(vars.em(-0.15)))
        .rounded_full()
}

fn table_row_of(row: &'static [&'static str; 2]) -> AnyElement {
    let [name, meaning] = *row;
    TableRow::new()
        .key(name)
        .child(
            TableCell::new()
                .look(
                    Look::new()
                        .px_3()
                        .py_2p5()
                        .font_family(MONO)
                        .text_xs()
                        .line_height(rems(1.0))
                        .whitespace_nowrap(),
                )
                .child(name),
        )
        .child(
            TableCell::new()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .px_3()
                        .py_2p5(),
                )
                .child(meaning),
        )
        .into_any_element()
}

fn link_of(link: &'static PageLink, on_open_page: EventHandler<PageId>) -> AnyElement {
    let href = format!("#{}", link.page_id.id());
    let look = cn([link_look(), focus_ring()]);
    let open = {
        let link = link.clone();
        move |_: ClickEvent| {
            prevent_default();
            on_open_page.call(link.page_id);
        }
    };
    div()
        .id(href.clone())
        .child(
            html::anchor()
                .look(look)
                .href(href.clone())
                .on_click(open)
                .child(link.label)
                .child(
                    ArrowRightIcon::new().look(
                        Look::new()
                            .size_4()
                            .transition(Moves::MOVE, 100, Curve::Default)
                            .group_hover("group", |look| look.translate_x(rems(0.125))),
                    ),
                ),
        )
        .into_any_element()
}

fn block_view_of(
    window: &mut Window,
    cx: &mut App,
    index: usize,
    block: &'static Block,
    install: InstallControls,
    on_open_page: EventHandler<PageId>,
) -> AnyElement {
    match block {
        Block::Text { text } => div()
            .id(index)
            .look(Look::new().text_size(px(15.0)).line_height(rems(1.75)))
            .children(InlineText::new().text(*text).roots(window, cx))
            .into_any_element(),
        Block::List { items } => div()
            .id(index)
            .look(
                Look::new()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .text_size(px(15.0))
                    .line_height(rems(1.5)),
            )
            .role(Role::List)
            .children(items.iter().map(|&item| {
                div()
                    .id(item)
                    .look(Look::new().flex().items_baseline().gap_3())
                    .child(div().look(bullet_look()).data("aria-hidden", true))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .children(InlineText::new().text(item).roots(window, cx)),
                    )
            }))
            .into_any_element(),
        Block::Code { code } => CodeBlock::new().key(index).code(*code).into_any_element(),
        Block::Callout { tone, text } => Callout::new(*tone)
            .key(index)
            .children(InlineText::new().text(*text).roots(window, cx))
            .into_any_element(),
        Block::Install => Install::new(install).key(index).into_any_element(),
        Block::Table { head, rows } => div()
            .id(index)
            .look(table_tray_look())
            .child(
                Table::new()
                    .child(
                        TableHeader::new().child(
                            TableRow::new().children(
                                head.iter()
                                    .map(|&title| TableHead::new().key(title).child(title)),
                            ),
                        ),
                    )
                    .child(TableBody::new().children(rows.iter().map(|row| table_row_of(row)))),
            )
            .into_any_element(),
        Block::Links { links } => div()
            .id(index)
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .children(links.iter().map(|link| link_of(link, on_open_page.clone())))
            .into_any_element(),
    }
}

pub struct DocBlocks {
    key: Key,
    blocks: &'static [Block],
    install: InstallControls,
    on_open_page: EventHandler<PageId>,
}

roots!(DocBlocks);

#[allow(dead_code)]
impl DocBlocks {
    #[track_caller]
    pub fn new(blocks: &'static [Block], install: InstallControls) -> Self {
        Self {
            key: Key::here(),
            blocks,
            install,
            on_open_page: Callback::new(|_| {}),
        }
    }

    pub fn on_open_page(mut self, on_open_page: impl Fn(PageId) + 'static) -> Self {
        self.on_open_page = Callback::new(on_open_page);
        self
    }
}

impl RenderRoots for DocBlocks {
    fn render_roots(self, window: &mut Window, cx: &mut App) -> Roots {
        let Self {
            blocks,
            install,
            on_open_page,
            ..
        } = self;

        Roots::new().children(blocks.iter().enumerate().map(|(index, block)| {
            block_view_of(
                window,
                cx,
                index,
                block,
                install.clone(),
                on_open_page.clone(),
            )
        }))
    }
}
