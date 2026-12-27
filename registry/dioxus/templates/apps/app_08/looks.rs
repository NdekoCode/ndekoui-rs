use super::model::{Pane, Side};

pub const PANEL_TITLE: &str =
    "flex h-9 shrink-0 items-center justify-between gap-2 px-3 text-[13px] font-medium";

pub fn move_look_of(is_up: bool) -> &'static str {
    if is_up {
        return "text-success-foreground tabular-nums";
    }
    "text-destructive-ink tabular-nums"
}

pub fn side_look_of(side: Side) -> &'static str {
    match side {
        Side::Buy => "text-success-foreground w-8 font-medium",
        Side::Sell => "text-destructive-ink w-8 font-medium",
    }
}

pub fn pane_look_of(pane: Pane, shown: Pane) -> &'static str {
    if pane == shown {
        return "flex";
    }
    "hidden @5xl:flex"
}
