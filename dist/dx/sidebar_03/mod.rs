use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    ChartBarIcon, ChevronRightIcon, Icon, ListCollapseIcon, ListTreeIcon, PackageIcon, ReceiptIcon,
    TagIcon,
};

use crate::components::sidebar_03::parts::demo::{BrandRow, DemoFrame, PageBar, glyph};
use crate::components::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupAction,
    SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButtonSize,
    SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, SidebarProvider,
    sidebar_menu_button_variants,
};

struct Leaf {
    id: &'static str,
    label: &'static str,
}

struct Section {
    id: &'static str,
    label: &'static str,
    icon: Icon,
    leaves: &'static [Leaf],
}

impl PartialEq for Section {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

static SECTIONS: [Section; 4] = [
    Section {
        id: "catalogue",
        label: "Catalogue",
        icon: TagIcon,
        leaves: &[
            Leaf {
                id: "products",
                label: "Products",
            },
            Leaf {
                id: "collections",
                label: "Collections",
            },
            Leaf {
                id: "price-lists",
                label: "Price lists",
            },
        ],
    },
    Section {
        id: "warehouse",
        label: "Warehouse",
        icon: PackageIcon,
        leaves: &[
            Leaf {
                id: "stock",
                label: "Stock",
            },
            Leaf {
                id: "transfers",
                label: "Transfers",
            },
            Leaf {
                id: "suppliers",
                label: "Suppliers",
            },
            Leaf {
                id: "returns",
                label: "Returns",
            },
        ],
    },
    Section {
        id: "sales",
        label: "Sales",
        icon: ReceiptIcon,
        leaves: &[
            Leaf {
                id: "orders",
                label: "Orders",
            },
            Leaf {
                id: "quotes",
                label: "Quotes",
            },
        ],
    },
    Section {
        id: "analytics",
        label: "Analytics",
        icon: ChartBarIcon,
        leaves: &[
            Leaf {
                id: "overview",
                label: "Overview",
            },
            Leaf {
                id: "forecasts",
                label: "Forecasts",
            },
        ],
    },
];

const CHEVRON: &str = "size-3.5 transition-transform duration-200 ease-(--ease-out-strong) motion-reduce:transition-none";

const PANE: &str = "flex flex-1 flex-col gap-3 overflow-y-auto px-4 pb-4";

const LEAF_TILE: &str = "bg-foreground/[0.03] hover:bg-foreground/[0.06] focus-visible:ring-ring/25 flex h-10 items-center justify-between rounded-lg px-3 text-left text-[13px] font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px]";

fn turn_of(is_open: bool) -> &'static str {
    if is_open {
        return "rotate-90";
    }
    "rotate-0"
}

fn section_of(leaf_id: &str) -> &'static Section {
    let found = SECTIONS.iter().find(|section| {
        let mut leaves = section.leaves.iter();
        leaves.any(|leaf| leaf.id == leaf_id)
    });
    found.unwrap_or(&SECTIONS[0])
}

fn label_of(leaf_id: &str) -> &'static str {
    let section = section_of(leaf_id);
    let found = section.leaves.iter().find(|leaf| leaf.id == leaf_id);
    match found {
        Some(leaf) => leaf.label,
        None => section.label,
    }
}

fn all_section_ids() -> Vec<&'static str> {
    SECTIONS.iter().map(|section| section.id).collect()
}

fn toggled(open_ids: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let is_open = open_ids.contains(&id);
    let mut next = open_ids.to_vec();
    if is_open {
        next.retain(|open_id| *open_id != id);
        return next;
    }
    next.push(id);
    next
}

fn all_label_of(is_all_open: bool) -> &'static str {
    if is_all_open {
        return "Close every section";
    }
    "Open every section"
}

#[component]
fn SectionItem(
    section: &'static Section,
    active: Signal<&'static str>,
    open_ids: Signal<Vec<&'static str>>,
) -> Element {
    let mut active = active;
    let mut open_ids = open_ids;
    let is_open = open_ids.read().contains(&section.id);
    let holds_active = section_of(active()) == section;
    let is_quiet = holds_active && !is_open;
    let trigger_class = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
    let chevron_class = cn(&[CHEVRON, turn_of(is_open)]);
    let toggle = move |_: bool| {
        let next = toggled(&open_ids.peek(), section.id);
        open_ids.set(next);
    };
    rsx! {
        SidebarMenuItem {
            Collapsible { open: is_open, on_open_change: toggle,
                CollapsibleTrigger { class: trigger_class,
                    {glyph(section.icon)}
                    span { class: "min-w-0 flex-1 truncate", "{section.label}" }
                    if is_quiet {
                        span { class: "bg-primary size-1.5 rounded-full",
                            span { class: "sr-only", "Holds the open page" }
                        }
                    }
                    ChevronRightIcon { class: chevron_class }
                }
                CollapsibleContent {
                    SidebarMenuSub {
                        for leaf in section.leaves.iter() {
                            SidebarMenuSubItem { key: "{leaf.id}",
                                SidebarMenuSubButton {
                                    is_active: active() == leaf.id,
                                    onclick: move |_| active.set(leaf.id),
                                    span { class: "min-w-0 flex-1 truncate", "{leaf.label}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Sidebar03() -> Element {
    let mut active = use_signal(|| "stock");
    let mut open_ids = use_signal(|| vec!["warehouse"]);
    let is_all_open = open_ids.read().len() == SECTIONS.len();
    let section = section_of(active());
    let toggle_all = move |_: MouseEvent| {
        if is_all_open {
            open_ids.set(Vec::new());
            return;
        }
        open_ids.set(all_section_ids());
    };
    rsx! {
        DemoFrame {
            SidebarProvider { contained: true, breakpoint: SidebarBreakpoint::Compact, class: "h-full",
                Sidebar { label: "Store navigation",
                    SidebarHeader {
                        BrandRow { name: "Harbor store" }
                    }
                    SidebarContent {
                        SidebarGroup {
                            SidebarGroupLabel { "Manage" }
                            SidebarGroupAction { label: all_label_of(is_all_open), onclick: toggle_all,
                                if is_all_open {
                                    ListCollapseIcon {}
                                } else {
                                    ListTreeIcon {}
                                }
                            }
                            SidebarMenu {
                                for section in SECTIONS.iter() {
                                    SectionItem { key: "{section.id}", section, active, open_ids }
                                }
                            }
                        }
                    }
                }
                SidebarInset {
                    PageBar { title: label_of(active()) }
                    div { class: PANE,
                        p { class: "text-muted-foreground text-[13px]", "Also in {section.label}" }
                        div { class: "grid gap-1.5",
                            for leaf in section.leaves.iter().filter(|leaf| leaf.id != active()) {
                                button {
                                    key: "{leaf.id}",
                                    r#type: "button",
                                    class: LEAF_TILE,
                                    onclick: move |_| active.set(leaf.id),
                                    "{leaf.label}"
                                    ChevronRightIcon { class: "text-muted-foreground size-3.5" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;
