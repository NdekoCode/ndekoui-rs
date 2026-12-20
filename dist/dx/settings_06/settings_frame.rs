use dioxus::prelude::*;
use ndekoui_dioxus::use_id;

pub const SURFACE: &str = "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)] dark:bg-foreground/[0.03]";

/// A settings page that follows its own width: one column, the title above, the sections under
/// it. `mark` and `on_mounted` let the session find the block; `aside` sits beside the title:
/// the Replay of the demonstration.
#[component]
pub fn SettingsFrame(
    mark: Option<String>,
    on_mounted: EventHandler<MountedEvent>,
    title: &'static str,
    #[props(into)] line: String,
    aside: Element,
    children: Element,
) -> Element {
    rsx! {
        div {
            "data-ndekoui-autoplay": mark,
            onmounted: move |event| on_mounted.call(event),
            class: "bg-background text-foreground @container min-h-dvh w-full",
            div { class: "mx-auto flex w-full max-w-3xl flex-col gap-8 px-4 py-8 @2xl:px-6 @2xl:py-10",
                header { class: "flex flex-wrap items-start gap-x-3 gap-y-2",
                    div { class: "flex min-w-0 flex-1 basis-64 flex-col gap-1",
                        h1 { class: "text-2xl font-semibold text-balance @xl:text-3xl",
                            "{title}"
                        }
                        p { class: "text-muted-foreground text-[13px] text-pretty",
                            "{line}"
                        }
                    }
                    {aside}
                }
                {children}
            }
        }
    }
}

/// One titled part of the page: its line under the title, then its content.
#[component]
pub fn SettingsSection(title: &'static str, line: Element, children: Element) -> Element {
    let heading_id = use_id();
    let labelled_by = heading_id.clone();
    rsx! {
        section { "aria-labelledby": labelled_by, class: "flex flex-col gap-3",
            div { class: "flex flex-wrap items-end justify-between gap-x-3 gap-y-2",
                div { class: "flex min-w-0 flex-col gap-0.5",
                    h2 { id: heading_id, class: "text-sm font-medium", "{title}" }
                    p { class: "text-muted-foreground text-xs text-pretty", {line} }
                }
            }
            {children}
        }
    }
}
