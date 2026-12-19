//! The classes the column labels, the group bands and the rows share, so
//! their cells line up.

pub const TASK_GRID: &str = "grid items-center gap-x-2 px-2 sm:px-4 grid-cols-[1.25rem_1.75rem_minmax(0,1fr)_3.75rem] @2xl:grid-cols-[1.25rem_1.75rem_4rem_1.75rem_minmax(0,1fr)_4.25rem_4.25rem] @4xl:grid-cols-[1.25rem_1.75rem_4rem_1.75rem_minmax(0,1fr)_11rem_4.25rem_4.25rem]";

pub const PRIORITY_CELL: &str = "hidden @2xl:flex";

pub const ID_CELL: &str = "hidden @2xl:flex";

pub const LABELS_CELL: &str = "hidden min-w-0 @4xl:flex";

pub const DUE_CELL: &str = "hidden @2xl:flex";

pub const GUTTER_CELL: &str = "flex items-center justify-center";

pub const DRAFT_TITLE_CELL: &str = "col-[3/-1] @2xl:col-[5/-1]";

pub const ROW_CLASS: &str = "group/row relative h-10 overflow-hidden hairline-b border-border transition-colors duration-150 hover:bg-foreground/[0.025]";

pub const SELECTED_ROW: &str = "bg-primary/[0.06] hover:bg-primary/[0.08]";

pub const TRACKED_ROW: &str =
    "before:absolute before:inset-y-0 before:left-0 before:w-0.5 before:bg-primary";

pub const BAND_FILL: &str = "bg-[color-mix(in_oklab,var(--foreground)_3%,var(--background))]";

pub const COUNT_CHIP: &str = "inline-flex h-5 min-w-5 items-center justify-center rounded-sm bg-foreground/[0.06] px-1.5 text-xs font-medium text-muted-foreground";

pub const CELL_TRIGGER: &str = "inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none transition-colors duration-150 hover:bg-foreground/5 focus-visible:ring-[3px] focus-visible:ring-ring/25 data-popup-open:bg-foreground/5";

pub const HOVER_ONLY: &str = "opacity-0 transition-opacity duration-150 group-hover/row:opacity-100 group-focus-within/row:opacity-100 in-data-popup-open:opacity-100 pointer-coarse:opacity-100";
