//! One item alone on a page, as `app/view/_present/item-presentation.tsx`
//! sets it: centred in the window between the mark and the name of the
//! library above it and its install command below, so a recording of the tab
//! carries the brand.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowLeftIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::kit::PreviewWidth;
use crate::site::framework_switch::FrameworkSwitch;
use crate::site::install_command::InstallCommand;
use crate::site::logo::NdekoUiLogo;
use crate::site::preview_stage::PreviewStage;
use crate::site::theme_toggle::ThemeToggle;

const STAGE: &str = "bg-card hairline-ring ring-border min-h-0 flex-1 rounded-2xl p-4 sm:p-10 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BAR: &str = "flex h-14 shrink-0 items-center gap-3 px-3 sm:px-6";

/// Long enough for an item to settle after it appears, short enough that a
/// demo growing later keeps its top edge.
const SETTLE_MS: u64 = 1500;

/// The same room as the catalogue tile gives the kind of item, a little
/// wider for a page of its own.
fn content_width_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "max-w-sm",
        PreviewWidth::Wide => "max-w-2xl",
        PreviewWidth::Full => "max-w-5xl",
    }
}

#[component]
pub fn ItemPresentation(
    /// The item's title, such as `Button`.
    title: &'static str,
    /// The item's name, such as `button`.
    item_name: &'static str,
    /// What the link back to the catalogue is called, such as the category
    /// of the item.
    back_label: &'static str,
    /// Where the link back to the catalogue points.
    back_href: String,
    /// The room the item's preview takes.
    width: PreviewWidth,
    children: Children,
) -> impl IntoView {
    let max_width_class = content_width_of(width);
    let content_class = cn(&["flex w-full justify-center", max_width_class]);
    let back_name = format!("Back to {back_label}");
    view! {
        <div class="bg-foreground/[0.025] flex h-dvh flex-col">
            <header class=BAR>
                <a
                    href="/"
                    class="focus-visible:ring-ring/25 flex w-fit shrink-0 items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]"
                >
                    <NdekoUiLogo class="size-7" />
                    "ndekoui"
                </a>
                <span aria-hidden="true" class="text-muted-foreground/50">
                    "/"
                </span>
                <h1 class="min-w-0 truncate text-[13px] font-medium">{title}</h1>
                <div class="ms-auto flex shrink-0 items-center gap-1">
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        class="text-muted-foreground"
                        href=back_href
                        attr:aria-label=back_name
                    >
                        <ArrowLeftIcon />
                        <span class="hidden sm:inline">{back_label}</span>
                    </Button>
                    <FrameworkSwitch is_compact=true />
                    <ThemeToggle />
                </div>
            </header>
            <main class="flex min-h-0 flex-1 px-3 sm:px-6">
                <PreviewStage class=STAGE recentres_on_height=true settle_ms=SETTLE_MS>
                    <div class=content_class>{children()}</div>
                </PreviewStage>
            </main>
            <footer class=BAR>
                <p class="text-muted-foreground min-w-0 truncate font-mono text-[11px]">
                    {item_name}
                </p>
                <InstallCommand item_name class="ms-auto hidden md:flex" />
            </footer>
        </div>
    }
}
