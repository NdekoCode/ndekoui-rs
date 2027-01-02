use gpui::ClickEvent;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{
    ChartBarIcon, ChevronRightIcon, Icon, ListCollapseIcon, ListTreeIcon, PackageIcon, ReceiptIcon,
    TagIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageBar, glyph};
use crate::components::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupAction,
    SidebarGroupLabel, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuButtonSize,
    SidebarMenuItem, SidebarMenuSub, SidebarMenuSubButton, SidebarMenuSubItem, SidebarProvider,
    sidebar_menu_button_variants,
};

#[derive(Clone)]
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

fn chevron_look() -> Look {
    Look::new()
        .size_3p5()
        .transition(Moves::MOVE, 200, Curve::OutStrong)
        .motion_reduce(|look| look.no_transition())
}

fn pane_look() -> Look {
    Look::new()
        .flex()
        .flex_1()
        .flex_col()
        .gap_3()
        .overflow_y_scroll()
        .px_4()
        .pb_4()
}

fn leaf_tile_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .flex()
        .h_10()
        .items_center()
        .justify_between()
        .rounded(theme().radius_lg)
        .px_3()
        .text_left()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.06)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

fn turn_of(is_open: bool) -> Look {
    if is_open {
        return Look::new().rotate(90.0);
    }
    Look::new().rotate(0.0)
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

struct SectionItem {
    key: Key,
    section: &'static Section,
    active: Signal<&'static str>,
    open_ids: Signal<Vec<&'static str>>,
}

component!(SectionItem);

impl SectionItem {
    #[track_caller]
    pub fn new(
        section: &'static Section,
        active: Signal<&'static str>,
        open_ids: Signal<Vec<&'static str>>,
    ) -> Self {
        Self {
            key: Key::here(),
            section,
            active,
            open_ids,
        }
    }
}

impl RenderOnce for SectionItem {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            section,
            active,
            open_ids,
            ..
        } = self;

        let active = active;
        let open_ids = open_ids;
        let is_open = open_ids.read().contains(&section.id);
        let holds_active = section_of(active()) == section;
        let is_quiet = holds_active && !is_open;
        let trigger_look = sidebar_menu_button_variants(SidebarMenuButtonSize::Default);
        let own_chevron_look = cn([chevron_look(), turn_of(is_open)]);
        let toggle = {
            let section = section;
            move |_: bool| {
                let next = toggled(&open_ids.peek(), section.id);
                open_ids.set(next);
            }
        };
        SidebarMenuItem::new().child(
            Collapsible::new()
                .open(is_open)
                .on_open_change(toggle)
                .child(
                    CollapsibleTrigger::new()
                        .look(trigger_look)
                        .child(glyph(section.icon))
                        .child(
                            div()
                                .look(Look::new().min_w_0().flex_1().truncate())
                                .child(section.label),
                        )
                        .when(is_quiet, |parent| {
                            parent.child(
                                div()
                                    .look(Look::new().bg(theme().primary).size_1p5().rounded_full())
                                    .child(
                                        div()
                                            .look(Look::new().sr_only())
                                            .child("Holds the open page"),
                                    ),
                            )
                        })
                        .child(ChevronRightIcon::new().look(own_chevron_look)),
                )
                .child(
                    CollapsibleContent::new().child(SidebarMenuSub::new().children(
                        section.leaves.iter().map(|leaf| {
                            SidebarMenuSubItem::new().key(leaf.id).child(
                                SidebarMenuSubButton::new()
                                    .is_active(active() == leaf.id)
                                    .on_click({
                                        let active = active.clone();
                                        let leaf = leaf.clone();
                                        move |_| active.set(leaf.id)
                                    })
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().flex_1().truncate())
                                            .child(leaf.label),
                                    ),
                            )
                        }),
                    )),
                ),
        )
    }
}

pub struct Sidebar03 {
    key: Key,
}

component!(Sidebar03);
ndekoui_gpui::default_new!(Sidebar03);

#[allow(dead_code)]
impl Sidebar03 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar03 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "stock");
        let open_ids = use_signal(window, cx, || vec!["warehouse"]);
        let is_all_open = open_ids.read().len() == SECTIONS.len();
        let section = section_of(active());
        let toggle_all = {
            let is_all_open = is_all_open.clone();
            let open_ids = open_ids.clone();
            move |_: ClickEvent| {
                if is_all_open {
                    open_ids.set(Vec::new());
                    return;
                }
                open_ids.set(all_section_ids());
            }
        };
        DemoFrame::new().child(
            SidebarProvider::new()
                .look(Look::new().h_full())
                .contained(true)
                .breakpoint(SidebarBreakpoint::Compact)
                .child(
                    Sidebar::new()
                        .label("Store navigation")
                        .child(SidebarHeader::new().child(BrandRow::new().name("Harbor store")))
                        .child(
                            SidebarContent::new().child(
                                SidebarGroup::new()
                                    .child(SidebarGroupLabel::new().child("Manage"))
                                    .child(
                                        SidebarGroupAction::new()
                                            .label(all_label_of(is_all_open))
                                            .on_click(toggle_all)
                                            .map(|parent| {
                                                if is_all_open {
                                                    return parent.child(ListCollapseIcon::new());
                                                }
                                                parent.child(ListTreeIcon::new())
                                            }),
                                    )
                                    .child(SidebarMenu::new().children(SECTIONS.iter().map(
                                        |section| {
                                            SectionItem::new(section, active, open_ids)
                                                .key(section.id)
                                        },
                                    ))),
                            ),
                        ),
                )
                .child(
                    SidebarInset::new()
                        .child(PageBar::new().title(label_of(active())))
                        .child(
                            div()
                                .look(pane_look())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child(format!("Also in {}", section.label)),
                                )
                                .child(
                                    div().look(Look::new().grid().gap_1p5()).children(
                                        section
                                            .leaves
                                            .iter()
                                            .filter(|leaf| leaf.id != active())
                                            .map(|leaf| {
                                                html::button()
                                                    .key(leaf.id)
                                                    .look(leaf_tile_look())
                                                    .on_click({
                                                        let active = active.clone();
                                                        let leaf = leaf.clone();
                                                        move |_| active.set(leaf.id)
                                                    })
                                                    .child(leaf.label)
                                                    .child(
                                                        ChevronRightIcon::new().look(
                                                            Look::new()
                                                                .text_color(
                                                                    theme().muted_foreground,
                                                                )
                                                                .size_3p5(),
                                                        ),
                                                    )
                                            }),
                                    ),
                                ),
                        ),
                ),
        )
    }
}
