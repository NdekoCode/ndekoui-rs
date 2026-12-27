use std::rc::Rc;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MenuIcon, XIcon};
use ndekoui_dioxus::motion::{ScrollContainer, scroll_script, use_running_script};
use ndekoui_dioxus::position::use_anchor;
use ndekoui_dioxus::{cn, use_id};

use crate::components::ui::button::{Button, ButtonVariant};

use super::mega_drawer::MegaDrawer;
use super::mega_menu::MegaMenu;
use super::mega_model::{HeaderActions, MegaMenuEntry, NavLink};

const WATCH_SCROLL: &str = r#"
const SCROLLED_AFTER_PX = 50;
const scroller = scrollerOf(container);
let wasScrolled = false;
followScroll(container, () => {
  const isScrolled = scroller.scrollTop > SCROLLED_AFTER_PX;
  if (isScrolled === wasScrolled) {
    return;
  }
  wasScrolled = isScrolled;
  dioxus.send(isScrolled);
});
"#;

const WATCH_ESCAPE: &str = r#"
listen(window, 'keydown', (event) => {
  if (event.key === 'Escape') {
    dioxus.send(true);
  }
});
"#;

const BAR: &str = "mx-auto mt-2 max-w-7xl px-6 transition-[max-width,padding,background-color,border-color,border-radius,box-shadow,backdrop-filter] duration-300 lg:px-12";

const SCROLLED_BAR: &str = "bg-background/50 hairline-ring ring-border max-w-5xl rounded-2xl border border-transparent backdrop-blur-lg lg:px-5";

const GLASS_BAR: &str = "bg-background/85 hairline-ring mt-4 max-w-6xl rounded-2xl shadow-[0_1px_2px_rgb(0_0_0/0.04),0_16px_40px_-20px_rgb(0_0_0/0.16)] ring-white/50 backdrop-blur-lg lg:px-5 dark:ring-white/10";

const DRAWER: &str = "mb-6 hidden w-full items-center justify-end space-y-8 border border-transparent lg:mb-0 lg:flex lg:w-fit lg:gap-6 lg:space-y-0";

const DRAWER_SHEET: &str = "max-lg:bg-background max-lg:hairline-ring max-lg:ring-border max-lg:max-h-[calc(var(--navbar-window,100dvh)-7rem)] max-lg:overflow-y-auto max-lg:overscroll-contain max-lg:rounded-[22px] max-lg:p-6 max-lg:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_16px_40px_-20px_rgb(0_0_0/0.16)] dark:max-lg:shadow-none";

const ACTION: &str = "border border-transparent px-2.5 text-sm max-lg:h-11";

fn menu_button_label_of(is_open: bool) -> &'static str {
    if is_open {
        return "Close menu";
    }
    "Open menu"
}

fn class_when(is_on: bool, class: &'static str) -> &'static str {
    if is_on {
        return class;
    }
    ""
}

fn use_is_scrolled(scroller: Option<ScrollContainer>) -> bool {
    let mut is_scrolled = use_signal(|| false);
    let source = scroll_script(scroller, WATCH_SCROLL);
    use_running_script(Some(source), move |scrolled: bool| {
        is_scrolled.set(scrolled);
    });
    is_scrolled()
}

#[component]
pub fn MegaHeader(
    logo: Element,
    menus: &'static [MegaMenuEntry],
    links: &'static [NavLink],
    actions: HeaderActions,
    #[props(default)] glass: bool,
    scroller_ref: Option<ScrollContainer>,
) -> Element {
    let mut is_open = use_signal(|| false);
    let is_scrolled = use_is_scrolled(scroller_ref);
    let drawer_id = use_id();
    let mut menu_button = use_signal(|| None::<Rc<MountedData>>);
    let bar = use_anchor();
    let is_shown = is_open();

    // NOTE: the focused link disappears with the drawer, and the browser would restart the keyboard
    // from the top of the page.
    let escape_script = is_shown.then(|| WATCH_ESCAPE.to_string());
    use_running_script(escape_script, move |_: bool| {
        is_open.set(false);
        let Some(button) = menu_button() else {
            return;
        };
        spawn(async move {
            let _ = button.set_focus(true).await;
        });
    });

    let is_glass = glass && !is_scrolled;
    let frame_class = cn(&["fixed top-0 z-20 w-full px-2", class_when(glass, "px-4")]);
    let bar_class = cn(&[
        BAR,
        class_when(is_scrolled, SCROLLED_BAR),
        class_when(is_glass, GLASS_BAR),
    ]);
    let menu_icon_class = cn(&[
        "size-6 duration-200",
        class_when(is_shown, "scale-0 rotate-180 opacity-0"),
    ]);
    let close_icon_class = cn(&[
        "absolute inset-0 m-auto size-6 duration-200",
        class_when(!is_shown, "scale-0 -rotate-180 opacity-0"),
    ]);
    let drawer_class = cn(&[DRAWER, DRAWER_SHEET, class_when(is_shown, "block")]);
    let first_action_class = cn(&[ACTION, class_when(is_scrolled, "lg:hidden")]);
    let scrolled_action_class = cn(&[ACTION, "hidden", class_when(is_scrolled, "lg:inline-flex")]);

    rsx! {
        header {
            div { class: frame_class,
                div {
                    "data-ndekoui-anchor": bar.mark(),
                    onmounted: move |event| bar.on_mounted(event),
                    class: bar_class,
                    div { class: "relative flex flex-wrap items-center justify-between gap-6 py-3 lg:gap-0 lg:py-4",
                        div { class: "flex w-full items-center justify-between lg:w-auto",
                            {logo}
                            button {
                                r#type: "button",
                                onmounted: move |event| menu_button.set(Some(event.data())),
                                onclick: move |_| is_open.set(!is_shown),
                                aria_label: menu_button_label_of(is_shown),
                                aria_expanded: "{is_shown}",
                                aria_controls: "{drawer_id}",
                                class: "relative z-20 -m-2.5 -mr-4 flex size-11 cursor-pointer items-center justify-center rounded-lg lg:hidden",
                                MenuIcon { stroke_width: 1.5, class: menu_icon_class }
                                XIcon { stroke_width: 1.5, class: close_icon_class }
                            }
                        }

                        div { class: "hidden lg:block",
                            MegaMenu { menus, links, anchor: bar }
                        }

                        div { id: "{drawer_id}", class: drawer_class,
                            MegaDrawer {
                                menus,
                                links,
                                on_follow: move |()| is_open.set(false),
                            }
                            div { class: "flex w-full flex-col space-y-3 sm:flex-row sm:gap-3 sm:space-y-0 md:w-fit",
                                Button {
                                    variant: ButtonVariant::Outline,
                                    href: actions.secondary.href,
                                    onclick: move |_| is_open.set(false),
                                    class: first_action_class.clone(),
                                    "{actions.secondary.label}"
                                }
                                Button {
                                    href: actions.primary.href,
                                    onclick: move |_| is_open.set(false),
                                    class: first_action_class,
                                    "{actions.primary.label}"
                                }
                                Button { href: actions.scrolled.href, class: scrolled_action_class,
                                    "{actions.scrolled.label}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
