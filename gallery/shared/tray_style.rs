pub const TRAY: &str = "bg-foreground/[0.05] rounded-[1.75rem] p-1.5 dark:bg-foreground/[0.07]";

pub const TRAY_GRID: &str = "grid grid-cols-1 gap-1.5";

// NOTE: the corners of a cell are the corners of the tray less its padding, so the two curves stay parallel.
pub const TRAY_CELL: &str =
    "bg-card relative min-w-0 rounded-[calc(1.75rem-0.375rem)] shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

pub const TRAY_CORNERS: &str = "rounded-[calc(1.75rem-0.375rem)]";

pub const TRAY_CELL_LINK: &str =
    "group focus-visible:ring-ring/40 block overflow-hidden outline-none focus-visible:ring-[3px]";

fn cell_span_of(cells_in_row: usize) -> &'static str {
    match cells_in_row {
        1 => "lg:col-span-12",
        2 => "lg:col-span-6",
        3 => "lg:col-span-4",
        _ => "lg:col-span-3",
    }
}

// NOTE: for a tray of twelve columns. Seven cells by four make rows of 4 and 3, so no row ends on a hole.
pub fn even_cell_spans(cell_count: usize, cells_per_row: usize) -> Vec<&'static str> {
    let row_count = cell_count.div_ceil(cells_per_row);
    let mut spans = Vec::with_capacity(cell_count);
    for rows_left in (1..=row_count).rev() {
        let cells_left = cell_count - spans.len();
        let cells_in_row = cells_left.div_ceil(rows_left);
        let span = cell_span_of(cells_in_row);
        for _ in 0..cells_in_row {
            spans.push(span);
        }
    }
    spans
}

pub const CORNER_TILES: &str = "pointer-events-none absolute right-3 bottom-3 grid grid-cols-[repeat(4,2.5rem)] grid-rows-[repeat(3,2.5rem)] gap-1.5";

pub const CORNER_FIELD: &str = "col-span-full row-span-full grid grid-cols-subgrid grid-rows-subgrid mask-t-from-50% mask-l-from-40%";

pub const CORNER_ICON: &str = "keycap-3d text-foreground col-start-4 row-start-3 flex items-center justify-center rounded-[0.7rem]";

pub const CORNER_SQUARES: [&str; 6] = [
    "hairline-ring ring-foreground/[0.13] rounded-[0.7rem] col-start-2 row-start-1",
    "hairline-ring ring-foreground/[0.13] rounded-[0.7rem] col-start-4 row-start-1",
    "hairline-ring ring-foreground/[0.13] rounded-[0.7rem] col-start-1 row-start-2",
    "hairline-ring ring-foreground/[0.13] rounded-[0.7rem] col-start-3 row-start-2 transition-[background-color,box-shadow] duration-300 group-hover:bg-primary/12 group-hover:ring-primary/30 group-focus-visible:bg-primary/12 group-focus-visible:ring-primary/30",
    "hairline-ring ring-foreground/[0.13] rounded-[0.7rem] col-start-2 row-start-3",
    "hairline-ring ring-foreground/[0.13] rounded-[0.7rem] col-start-3 row-start-3",
];
