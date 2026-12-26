use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{
    ChartBarIcon, ChevronRightIcon, Icon, ListCollapseIcon, ListTreeIcon, PackageIcon, ReceiptIcon,
    TagIcon,
};

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageBar, glyph};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::ui::sidebar::{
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
    active: RwSignal<&'static str>,
    open_ids: RwSignal<Vec<&'static str>>,
) -> impl IntoView {
    let is_open = Signal::derive(move || open_ids.with(|ids| ids.contains(&section.id)));
    let is_quiet = move || {
        let holds_active = section_of(active.get()) == section;
        holds_active && !is_open.get()
    };
    let trigger_class = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
    let chevron_class = Signal::derive(move || cn(&[CHEVRON, turn_of(is_open.get())]));
    let toggle = move |_: bool| open_ids.update(|ids| *ids = toggled(ids, section.id));
    let leaves = move || {
        let leaves = section.leaves.iter().map(move |leaf| {
            let is_active = Signal::derive(move || active.get() == leaf.id);
            let open = move |_: ev::MouseEvent| active.set(leaf.id);
            view! {
                <SidebarMenuSubItem>
                    <SidebarMenuSubButton is_active=is_active on_click=open>
                        <span class="min-w-0 flex-1 truncate">{leaf.label}</span>
                    </SidebarMenuSubButton>
                </SidebarMenuSubItem>
            }
        });
        leaves.collect_view()
    };
    view! {
        <SidebarMenuItem>
            <Collapsible open=is_open on_open_change=toggle>
                <CollapsibleTrigger class=trigger_class>
                    {glyph(section.icon)}
                    <span class="min-w-0 flex-1 truncate">{section.label}</span>
                    <Show when=is_quiet>
                        <span class="bg-primary size-1.5 rounded-full">
                            <span class="sr-only">"Holds the open page"</span>
                        </span>
                    </Show>
                    <ChevronRightIcon class=chevron_class />
                </CollapsibleTrigger>
                <CollapsibleContent>
                    <SidebarMenuSub>{leaves()}</SidebarMenuSub>
                </CollapsibleContent>
            </Collapsible>
        </SidebarMenuItem>
    }
}

#[component]
pub fn Sidebar03() -> impl IntoView {
    let active = RwSignal::new("stock");
    let open_ids = RwSignal::new(vec!["warehouse"]);
    let is_all_open = Signal::derive(move || open_ids.with(Vec::len) == SECTIONS.len());
    let toggle_all = move |_: ev::MouseEvent| {
        if is_all_open.get_untracked() {
            open_ids.set(Vec::new());
            return;
        }
        open_ids.set(all_section_ids());
    };
    let title = Signal::derive(move || label_of(active.get()).to_string());
    let hint = move || format!("Also in {}", section_of(active.get()).label);
    let section_rows = move || {
        let rows = SECTIONS.iter().map(move |section| {
            view! { <SectionItem section=section active=active open_ids=open_ids /> }
        });
        rows.collect_view()
    };
    let neighbours = move || {
        let shown = active.get();
        let leaves = section_of(shown).leaves.iter();
        let others = leaves
            .filter(move |leaf| leaf.id != shown)
            .map(move |leaf| {
                view! {
                    <button type="button" class=LEAF_TILE on:click=move |_| active.set(leaf.id)>
                        {leaf.label}
                        <ChevronRightIcon class="text-muted-foreground size-3.5" />
                    </button>
                }
            });
        others.collect_view()
    };
    view! {
        <DemoFrame>
            <SidebarProvider contained=true breakpoint=SidebarBreakpoint::Compact class="h-full">
                <Sidebar label="Store navigation">
                    <SidebarHeader>
                        <BrandRow name="Harbor store" />
                    </SidebarHeader>
                    <SidebarContent>
                        <SidebarGroup>
                            <SidebarGroupLabel>"Manage"</SidebarGroupLabel>
                            <SidebarGroupAction
                                label=Signal::derive(move || {
                                    all_label_of(is_all_open.get()).to_string()
                                })
                                on_click=toggle_all
                            >
                                <Show
                                    when=move || is_all_open.get()
                                    fallback=|| view! { <ListTreeIcon /> }
                                >
                                    <ListCollapseIcon />
                                </Show>
                            </SidebarGroupAction>
                            <SidebarMenu>{section_rows}</SidebarMenu>
                        </SidebarGroup>
                    </SidebarContent>
                </Sidebar>
                <SidebarInset>
                    <PageBar title=title />
                    <div class=PANE>
                        <p class="text-muted-foreground text-[13px]">{hint}</p>
                        <div class="grid gap-1.5">{neighbours}</div>
                    </div>
                </SidebarInset>
            </SidebarProvider>
        </DemoFrame>
    }
}
