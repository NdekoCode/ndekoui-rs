use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ArrowLeftIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::kit::PreviewWidth;
use crate::site::framework_switch::FrameworkSwitch;
use crate::site::install_command::InstallCommand;
use crate::site::logo::NdekoUiLogo;
use crate::site::preview_note::{PreviewNote, use_preview};
use crate::site::preview_stage::PreviewStage;
use crate::site::theme_toggle::ThemeToggle;

const STAGE: &str = "bg-card hairline-ring ring-border min-h-0 flex-1 rounded-2xl p-4 sm:p-10 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const GPUI_FRAME: &str =
    "bg-card hairline-ring ring-border block min-h-0 w-full flex-1 rounded-2xl";

const BAR: &str = "flex h-14 shrink-0 items-center gap-3 px-3 sm:px-6";

const SETTLE_MS: u64 = 1500;

fn content_width_of(width: PreviewWidth) -> &'static str {
    match width {
        PreviewWidth::Compact => "max-w-sm",
        PreviewWidth::Wide => "max-w-2xl",
        PreviewWidth::Full => "max-w-5xl",
    }
}

#[component]
pub fn ItemPresentation(
    title: &'static str,
    item_name: &'static str,
    #[prop(optional)] example: Option<&'static str>,
    back_label: &'static str,
    back_href: String,
    width: PreviewWidth,
    children: ChildrenFn,
) -> impl IntoView {
    let max_width_class = content_width_of(width);
    let content_class = cn(&["flex w-full justify-center", max_width_class]);
    let back_name = format!("Back to {back_label}");
    let preview = use_preview(example.unwrap_or(item_name));
    let gpui_page = Memo::new(move |_| preview.get().gpui_page());
    let children = StoredValue::new(children);
    let content_class = StoredValue::new(content_class);
    let stage = move || match gpui_page.get() {
        Some(address) => {
            view! { <iframe src=address title=title class=GPUI_FRAME></iframe> }.into_any()
        }
        None => {
            let class = content_class.get_value();
            view! {
                <PreviewStage class=STAGE recentres_on_height=true settle_ms=SETTLE_MS>
                    <div class=class>{children.with_value(|children| children())}</div>
                </PreviewStage>
            }
            .into_any()
        }
    };
    view! {
        <div class="bg-foreground/[0.025] flex h-dvh flex-col">
            <header class=BAR>
                <a
                    href="/"
                    class="focus-visible:ring-ring/25 flex w-fit shrink-0 items-center gap-2.5 rounded-lg text-[15px] font-semibold outline-none focus-visible:ring-[3px]"
                >
                    <NdekoUiLogo class="size-7" />
                    <span class="max-sm:sr-only">"ndekoui"</span>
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
            <main class="flex min-h-0 flex-1 px-3 sm:px-6">{stage}</main>
            <footer class=BAR>
                <div class="flex min-w-0 flex-col">
                    <p class="text-muted-foreground truncate font-mono text-[11px]">{item_name}</p>
                    <PreviewNote preview class="truncate text-[11px]" />
                </div>
                <InstallCommand item_name class="ms-auto hidden md:flex" />
            </footer>
        </div>
    }
}
