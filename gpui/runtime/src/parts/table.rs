//! The columns of a table. GPUI lays out boxes and grids, where a row knows nothing of the rows
//! around it: each cell measures its content, and every cell of a column takes the width that the
//! widest one needs, as `table-layout: auto` does.

use std::panic::Location;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, DefiniteLength, Display, Element, ElementId,
    GlobalElementId, InspectorElementId, IntoElement, LayoutId, Length, Pixels, Size, Style,
    Styled, Window, canvas, px, size,
};

use crate::look::Look;
use crate::state::{CopyValue, try_use_context, use_hook};

/// `w-px` and `w-0` ask for the smallest width that holds the content.
const TIGHT: Pixels = px(1.0);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TableLayout {
    #[default]
    Auto,
    /// `table-fixed`: the content counts for nothing, the columns without a width share the rest.
    Fixed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Column {
    natural: Pixels,
    least: Pixels,
    has_width: bool,
    takes_the_rest: bool,
}

impl Column {
    fn joined(self, other: Self) -> Self {
        Self {
            natural: self.natural.max(other.natural),
            least: self.least.max(other.least),
            has_width: self.has_width || other.has_width,
            takes_the_rest: self.takes_the_rest || other.takes_the_rest,
        }
    }
}

#[derive(Clone, Copy)]
pub struct TableScope {
    layout: TableLayout,
    /// What the last draw measured.
    columns: CopyValue<Vec<Column>>,
    /// Filled by the cells of this draw.
    measured: CopyValue<Vec<Column>>,
}

#[track_caller]
pub fn use_table(window: &mut Window, cx: &mut App, layout: TableLayout) -> TableScope {
    let table = TableScope {
        layout,
        columns: use_hook(window, cx, || CopyValue::new(Vec::new())),
        measured: use_hook(window, cx, || CopyValue::new(Vec::new())),
    };
    let measured = table.measured.with_mut(std::mem::take);
    let has_cells = !measured.is_empty();
    if has_cells {
        table.columns.set(measured);
    }
    table
}

impl TableScope {
    /// Under this width the table scrolls in its container.
    pub fn least_width(self) -> Pixels {
        let columns = self.columns.peek();
        let widths = columns.iter().map(|column| column.least);
        widths.fold(px(0.0), |sum, width| sum + width)
    }

    /// The last child of the table: draws it again when a column has changed.
    pub fn watcher(self) -> impl IntoElement {
        let compare = move |_: Bounds<Pixels>, window: &mut Window, _: &mut App| {
            let is_settled = *self.columns.peek() == *self.measured.peek();
            if !is_settled {
                window.request_animation_frame();
            }
        };
        canvas(compare, |_, (), _, _| {}).absolute().size_0()
    }

    fn record(self, index: usize, column: Column) {
        self.measured.with_mut(|columns| {
            let is_new = columns.len() <= index;
            if is_new {
                columns.resize(index + 1, Column::default());
            }
            columns[index] = columns[index].joined(column);
        });
    }

    fn known(self, index: usize) -> Option<Column> {
        self.columns.peek().get(index).copied()
    }

    fn has_a_taker(self) -> bool {
        let columns = self.columns.peek();
        columns.iter().any(|column| column.takes_the_rest)
    }

    fn has_only_widths(self) -> bool {
        let columns = self.columns.peek();
        columns.iter().all(|column| column.has_width)
    }

    /// The share of the free space that a column takes.
    fn growth(self, column: Column) -> f32 {
        if self.has_a_taker() {
            return f32::from(u8::from(column.takes_the_rest));
        }
        let keeps_its_width = column.has_width && !self.has_only_widths();
        if keeps_its_width {
            return 0.0;
        }
        let is_fixed = self.layout == TableLayout::Fixed;
        if is_fixed {
            return 1.0;
        }
        column.natural.into()
    }
}

/// Counts the cells of a row.
#[derive(Clone, Copy)]
pub struct RowScope {
    next: CopyValue<usize>,
}

#[track_caller]
pub fn use_table_row(window: &mut Window, cx: &mut App) -> RowScope {
    let next = use_hook(window, cx, || CopyValue::new(0));
    next.set(0);
    RowScope { next }
}

impl RowScope {
    fn claim(self, span: usize) -> usize {
        let index = *self.next.peek();
        self.next.set(index + span);
        index
    }
}

/// A cell around a checkbox is as narrow as the checkbox.
#[derive(Clone, Copy)]
pub struct CellScope {
    has_checkbox: CopyValue<bool>,
}

#[track_caller]
pub fn use_table_cell(window: &mut Window, cx: &mut App) -> CellScope {
    let has_checkbox = use_hook(window, cx, || CopyValue::new(false));
    CellScope { has_checkbox }
}

impl CellScope {
    /// Known from the second draw of the cell.
    pub fn has_checkbox(self) -> bool {
        *self.has_checkbox.peek()
    }
}

/// Called by a checkbox.
pub fn tell_cell_of_checkbox(window: &mut Window, cx: &mut App) {
    if let Some(cell) = try_use_context::<CellScope>(window, cx) {
        cell.has_checkbox.set(true);
    }
}

#[derive(Clone, Copy)]
enum Width {
    Free,
    /// `w-full max-w-0`: takes the rest, and its content asks for nothing.
    Squeezed,
    Tight,
    Given(DefiniteLength),
    Rest,
}

/// Takes the width out of the look of a cell: it belongs to the column.
fn width_of(look: &mut Look) -> Width {
    let most = look.style().max_size.width;
    let is_squeezed = most == Some(px(0.0).into());
    if is_squeezed {
        look.style().max_size.width = None;
        look.style().size.width = None;
        return Width::Squeezed;
    }
    let Some(Length::Definite(width)) = look.style().size.width.take() else {
        return Width::Free;
    };
    match width {
        DefiniteLength::Fraction(share) if share >= 1.0 => Width::Rest,
        DefiniteLength::Absolute(length) if length.to_pixels(px(16.0)) <= TIGHT => Width::Tight,
        width => Width::Given(width),
    }
}

/// A cell in its column. `draw` receives the look without its width.
pub fn table_cell<E: IntoElement>(
    table: TableScope,
    row: RowScope,
    span: usize,
    mut look: Look,
    draw: impl FnOnce(Look) -> E,
) -> TableCellSlot {
    let width = width_of(&mut look);
    look.blocks_to_columns();
    let content = draw(look.w_full()).into_any_element();
    let span = span.max(1);
    TableCellSlot {
        table,
        index: row.claim(span),
        span,
        width,
        content,
    }
}

pub struct TableCellSlot {
    table: TableScope,
    index: usize,
    span: usize,
    width: Width,
    content: AnyElement,
}

fn width_in(
    space: AvailableSpace,
    layout_id: LayoutId,
    window: &mut Window,
    cx: &mut App,
) -> Pixels {
    let available = size(space, AvailableSpace::MaxContent);
    window.compute_layout(layout_id, available, cx);
    let width = window.layout_bounds(layout_id).size.width;
    // A second pass drops the place kept by the reading: the cell has another one in its row.
    window.compute_layout(layout_id, available, cx);
    width
}

impl TableCellSlot {
    fn measure(&self, layout_id: LayoutId, window: &mut Window, cx: &mut App) -> Column {
        let is_fixed = self.table.layout == TableLayout::Fixed;
        let given = match self.width {
            Width::Given(DefiniteLength::Absolute(length)) => {
                Some(length.to_pixels(window.rem_size()))
            }
            _ => None,
        };
        if is_fixed {
            let width = given.unwrap_or_default();
            return Column {
                natural: width,
                least: width,
                has_width: given.is_some(),
                takes_the_rest: false,
            };
        }
        if matches!(self.width, Width::Squeezed) {
            return Column {
                takes_the_rest: true,
                ..Column::default()
            };
        }
        let natural = width_in(AvailableSpace::MaxContent, layout_id, window, cx);
        let least = width_in(AvailableSpace::MinContent, layout_id, window, cx);
        let mut column = Column {
            natural,
            least,
            has_width: false,
            takes_the_rest: matches!(self.width, Width::Rest),
        };
        if matches!(self.width, Width::Tight) {
            column.natural = least;
            column.has_width = true;
        }
        if let Some(given) = given {
            column.natural = given.max(least);
            column.has_width = true;
        }
        column
    }

    fn style_of(&self, own: Column) -> Style {
        let mut natural = px(0.0);
        let mut least = px(0.0);
        let mut growth = 0.0;
        let mut shrinks = false;
        for index in self.index..self.index + self.span {
            let column = self.table.known(index).unwrap_or(own);
            natural += column.natural;
            least += column.least;
            growth += self.table.growth(column);
            shrinks |= !column.has_width;
        }
        Style {
            display: Display::Flex,
            flex_grow: growth,
            flex_shrink: f32::from(u8::from(shrinks)),
            flex_basis: natural.into(),
            min_size: Size {
                width: least.into(),
                height: Length::Auto,
            },
            ..Style::default()
        }
    }
}

impl Element for TableCellSlot {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let content_id = self.content.request_layout(window, cx);
        let own = self.measure(content_id, window, cx);
        let is_alone = self.span == 1;
        if is_alone {
            self.table.record(self.index, own);
        }
        let style = self.style_of(own);
        let layout_id = window.request_layout(style, [content_id], cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.content.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        (): &mut (),
        (): &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.content.paint(window, cx);
    }
}
