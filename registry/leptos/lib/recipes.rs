//! The class recipes the parts share: the field control, the floating
//! surfaces and the menu rows.

#![allow(dead_code, reason = "a project uses only some of the recipes")]

/// The transition of a popup that opens from its trigger, kept in one
/// place because `MENU_POPUP` holds it too.
macro_rules! popup_transition {
    () => {
        "origin-(--transform-origin) transition-[opacity,scale] duration-150 ease-(--ease-out-strong) data-ending-style:duration-100 data-starting-style:scale-95 data-starting-style:opacity-0 data-ending-style:scale-95 data-ending-style:opacity-0"
    };
}

pub const FOCUS_RING: &str =
    "focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-ring/25";

pub const CONTROL_RECIPE: &str = concat!(
    "w-full min-w-0 rounded-md border border-transparent bg-card text-base text-foreground ",
    "shadow-[0_1px_2px_rgb(0_0_0/0.05)] hairline-ring ring-foreground/12 outline-none ",
    "transition-[color,box-shadow,border-color] duration-150 ",
    "selection:bg-primary selection:text-primary-foreground placeholder:text-muted-foreground/75 md:text-[13px] ",
    "dark:bg-foreground/[0.04] dark:ring-foreground/15 ",
    "focus-visible:border-foreground/30 focus-visible:ring-[3px] focus-visible:ring-ring/25 dark:focus-visible:border-foreground/25 dark:focus-visible:ring-ring/25 ",
    "aria-invalid:border-destructive/60 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 ",
    "data-invalid:border-destructive/60 data-invalid:ring-destructive/20 dark:data-invalid:ring-destructive/40 ",
    "disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50",
);

/// The three heights of a field control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlSize {
    Sm,
    #[default]
    Default,
    Lg,
}

impl ControlSize {
    pub fn class(self) -> &'static str {
        match self {
            Self::Sm => "h-7 px-2 text-xs md:text-xs",
            Self::Default => "h-8 px-2.5",
            Self::Lg => "h-9 px-3",
        }
    }
}

pub const POPUP_TRANSITION: &str = popup_transition!();

pub const MENU_POPUP: &str = concat!(
    "surface-raised max-h-(--available-height) min-w-48 overflow-y-auto rounded-xl p-1 outline-none ",
    popup_transition!(),
);

pub const MENU_ITEM: &str = concat!(
    "relative flex h-8 w-full cursor-default select-none items-center gap-2.5 rounded-md px-2 text-[13px] text-foreground outline-none ",
    "data-highlighted:bg-foreground/5 data-disabled:pointer-events-none data-disabled:opacity-50 ",
    "[&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground",
);

pub const MENU_ITEM_DESTRUCTIVE: &str = "text-destructive-ink data-highlighted:bg-destructive/10 [&_svg:not([class*='text-'])]:text-destructive-ink";

pub const MENU_LABEL: &str = "px-2 py-1.5 text-xs font-medium text-muted-foreground";

pub const MENU_SEPARATOR: &str = "-mx-1 my-1 h-(--hairline) bg-border";

pub const MENU_SHORTCUT: &str =
    "ml-auto text-xs tabular-nums tracking-normal text-muted-foreground";

pub const OVERLAY_BACKDROP: &str = "fixed inset-0 z-50 bg-black/40 backdrop-blur-xs transition-opacity duration-200 data-starting-style:opacity-0 data-ending-style:opacity-0";
