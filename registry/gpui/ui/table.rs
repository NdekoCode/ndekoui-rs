use gpui::{Role, TextAlign};
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::table::{
    RowScope, TableLayout, TableScope, table_cell, use_table, use_table_cell, use_table_row,
};

const FIXED: &str = "table-fixed";

const ROW: &str = "tr";

fn table_container() -> Look {
    Look::new().relative().w_full().overflow_x_scroll()
}

fn table() -> Look {
    Look::new()
        .flex()
        .flex_col()
        .w_full()
        .text_size(px(13.0))
        .line_height(relative(1.5))
}

fn table_header() -> Look {
    let line = theme().border;
    Look::new().descendants(ROW, move |look| look.hairline_b().border_color(line))
}

fn table_body() -> Look {
    Look::new().descendants(ROW, |look| look.last(|look| look.border_0()))
}

fn table_footer() -> Look {
    Look::new()
        .hairline_t()
        .border_color(theme().border)
        .font_weight(FontWeight::MEDIUM)
        .descendants(ROW, |look| look.last(|look| look.border_b_0()))
}

fn table_row() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    Look::new()
        .flex()
        .w_full()
        .hairline_b()
        .border_color(theme.border)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(move |look| look.bg(ink.opacity(0.025)))
        .when_data("state=selected", move |look| {
            look.bg(theme.primary.opacity(0.06))
        })
}

fn tight_around_checkbox(look: Look) -> Look {
    look.w(px(1.0)).pr_0()
}

/// The content of a cell stands in the middle of its height.
fn any_cell() -> Look {
    Look::new().flex().flex_col().justify_center()
}

fn table_head() -> Look {
    any_cell()
        .h_10()
        .px_3()
        .text_left()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(theme().muted_foreground)
}

fn table_data() -> Look {
    any_cell().p_3()
}

fn table_caption() -> Look {
    Look::new()
        .order(1)
        .mt_4()
        .text_center()
        .text_size(rems(0.75))
        .line_height(relative(4.0 / 3.0))
        .text_color(theme().muted_foreground)
}

control! {
    Table as "table" {}
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut layout = TableLayout::Auto;
        if self.attributes.is_marked(FIXED) {
            layout = TableLayout::Fixed;
        }
        let scope = use_table(window, cx, layout);
        let least = Look::new().min_w(scope.least_width());
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Table);
        let table = attributes
            .draw(cn([table(), least, self.look]))
            .children(self.children)
            .child(scope.watcher());
        let container = div()
            .id("table-container")
            .look(table_container())
            .child(table);
        provide(scope, container)
    }
}

macro_rules! table_parts {
    ($($name:ident as $slot:literal from $own:ident with $role:expr;)*) => {
        $(
            control! {
                $name as $slot {}
            }

            impl RenderOnce for $name {
                fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
                    let mut attributes = self.attributes;
                    attributes.set_default_role($role);
                    attributes
                        .draw(cn([$own(), self.look]))
                        .children(self.children)
                }
            }
        )*
    };
}

table_parts! {
    TableHeader as "table-header" from table_header with Role::RowGroup;
    TableBody as "table-body" from table_body with Role::RowGroup;
    TableFooter as "table-footer" from table_footer with Role::RowGroup;
    TableCaption as "table-caption" from table_caption with Role::Caption;
}

control! {
    TableRow as "table-row" {}
}

impl RenderOnce for TableRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_table_row(window, cx);
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Row);
        let row = attributes
            .draw(cn([table_row(), self.look]))
            .tag(ROW)
            .children(self.children);
        provide(scope, row)
    }
}

/// `text-right` also moves what is not a text.
fn aligned(mut look: Look) -> Look {
    match look.style().text.text_align {
        Some(TextAlign::Right) => look.items_end(),
        Some(TextAlign::Center) => look.items_center(),
        _ => look,
    }
}

macro_rules! table_cells {
    ($($name:ident as $slot:literal from $own:ident with $role:expr, $tag:literal;)*) => {
        $(
            control! {
                $name as $slot {
                    texts { scope, aria_sort }
                    numbers { colspan }
                }
            }

            impl RenderOnce for $name {
                fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
                    let table = use_context::<TableScope>(window, cx);
                    let row = use_context::<RowScope>(window, cx);
                    let span = self.colspan.unwrap_or(1.0) as usize;
                    let cell = use_table_cell(window, cx);
                    let mut own = $own();
                    if cell.has_checkbox() {
                        own = tight_around_checkbox(own);
                    }
                    let look = aligned(cn([own, self.look]));
                    let mut attributes = self.attributes;
                    attributes.set_default_role($role);
                    table_cell(table, row, span, look, move |look| {
                        let drawn = attributes.draw(look).tag($tag).children(self.children);
                        provide(cell, drawn)
                    })
                }
            }
        )*
    };
}

table_cells! {
    TableHead as "table-head" from table_head with Role::ColumnHeader, "th";
    TableCell as "table-cell" from table_data with Role::Cell, "td";
}
