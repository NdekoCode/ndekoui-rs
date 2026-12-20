use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::MenuIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::selected_mark::SelectedMark;
use crate::components::ui::sheet::{
    Sheet, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetSide, SheetTitle,
    SheetTrigger,
};

use super::brand_mark::FernpostMark;
use super::data::NavLink;

const LINK: &str = "text-foreground hover:bg-foreground/5 aria-[current=page]:bg-foreground/5 focus-visible:ring-ring/25 flex h-11 items-center justify-between rounded-md px-3 text-base font-medium transition-colors outline-none focus-visible:ring-[3px]";

fn current_attribute_of(is_current: bool) -> Option<&'static str> {
    if is_current {
        return Some("page");
    }
    None
}

/// The menu on phones: a sheet from the right with the same links, the
/// current one ticked, and the two actions at its foot. Following a link
/// closes it.
#[component]
pub fn MobileSheet(
    links: &'static [NavLink],
    current_id: &'static str,
    on_navigate: EventHandler<&'static str>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let trigger_variant = button_variants(ButtonVariant::Ghost, ButtonSize::Icon);
    let trigger_class = cn(&[&trigger_variant, "md:hidden"]);
    rsx! {
        Sheet {
            open: is_open(),
            on_open_change: move |value: bool| is_open.set(value),
            SheetTrigger { class: trigger_class, "aria-label": "Open menu", MenuIcon {} }
            SheetContent { side: SheetSide::Right,
                SheetHeader {
                    SheetTitle { class: "flex items-center gap-2",
                        FernpostMark {}
                        "Fernpost"
                    }
                    SheetDescription { "Newsletters for people who write every week" }
                }
                nav { "aria-label": "Main",
                    ul { class: "flex flex-col gap-0.5",
                        for link in links.iter() {
                            li { key: "{link.id}",
                                a {
                                    href: link.href,
                                    "aria-current": current_attribute_of(current_id == link.id),
                                    onclick: move |_| {
                                        on_navigate.call(link.id);
                                        is_open.set(false);
                                    },
                                    class: LINK,
                                    "{link.label}"
                                    if current_id == link.id {
                                        SelectedMark {}
                                    }
                                }
                            }
                        }
                    }
                }
                SheetFooter {
                    Button {
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Lg,
                        href: "#",
                        "Sign in"
                    }
                    Button { size: ButtonSize::Lg, href: "#", "Start writing" }
                }
            }
        }
    }
}
