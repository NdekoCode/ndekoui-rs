use gpui::KeyDownEvent;
use ndekoui_gpui::control::prevent_default;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::SearchIcon;
use ndekoui_gpui::prelude::*;

use crate::components::sidebar::parts::demo::{BrandRow, DemoFrame, PageButton, PageView, glyph};
use crate::components::sidebar::parts::pages::{PAGES, page_of, pages_of};
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::kbd::{Kbd, KbdGroup};
use crate::components::ui::sidebar::{
    Sidebar, SidebarBreakpoint, SidebarContent, SidebarGroup, SidebarGroupLabel, SidebarHeader,
    SidebarInset, SidebarMenu, SidebarProvider, SidebarVariant,
};

const MAIN: [&str; 5] = ["inbox", "tasks", "calendar", "orders", "customers"];

fn search_button_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.04))
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_full()
        .items_center()
        .gap_2()
        .rounded(theme().radius_md)
        .px_2()
        .text_size(px(13.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| look.bg(theme().foreground.opacity(0.07)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
}

const MAX_RECENT: usize = 3;

fn with_recent(recent: &[&'static str], id: &'static str) -> Vec<&'static str> {
    let mut next = recent.to_vec();
    if MAIN.contains(&id) {
        return next;
    }
    next.retain(|recent_id| *recent_id != id);
    next.insert(0, id);
    next.truncate(MAX_RECENT);
    next
}

fn is_search_shortcut(event: &KeyDownEvent) -> bool {
    let key = html::key_of(&event).to_string();
    let is_key = key.to_lowercase() == "k";
    let modifiers = event.keystroke.modifiers;
    let has_command = modifiers.platform || modifiers.control;
    is_key && has_command
}

pub struct Sidebar07 {
    key: Key,
}

component!(Sidebar07);
ndekoui_gpui::default_new!(Sidebar07);

#[allow(dead_code)]
impl Sidebar07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Sidebar07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || "calendar".to_string());
        let is_searching = use_signal(window, cx, || false);
        let recent = use_signal(window, cx, || vec!["reports", "files"]);
        let open_page = {
            let active = active.clone();
            let is_searching = is_searching.clone();
            let recent = recent.clone();
            move |id: &'static str| {
                let next = with_recent(&recent.peek(), id);
                recent.set(next);
                active.set(id.to_string());
                is_searching.set(false);
            }
        };
        let follow_shortcut = {
            let is_searching = is_searching.clone();
            move |event: KeyDownEvent| {
                if !is_search_shortcut(&event) {
                    return;
                }
                prevent_default();
                is_searching.set(true);
            }
        };
        DemoFrame::new()
            .child(
                html::tag()
                    .look(Look::new().bg(theme().foreground.opacity(0.03)).h_full())
                    .on_key_down(follow_shortcut)
                    .child(
                        SidebarProvider::new()
                            .look(Look::new().h_full())
                            .contained(true)
                            .breakpoint(SidebarBreakpoint::Compact)
                            .child(
                                Sidebar::new()
                                    .variant(SidebarVariant::Floating)
                                    .label("Halden navigation")
                                    .child(
                                        SidebarHeader::new()
                                            .child(BrandRow::new().name("Halden"))
                                            .child(
                                                html::button()
                                                    .look(search_button_look())
                                                    .aria_haspopup("dialog")
                                                    .on_click({
                                                        let is_searching = is_searching.clone();
                                                        move |_| is_searching.set(true)
                                                    })
                                                    .child(
                                                        SearchIcon::new().look(
                                                            Look::new().size_4().flex_shrink_0(),
                                                        ),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .min_w_0()
                                                                    .flex_1()
                                                                    .truncate()
                                                                    .text_left(),
                                                            )
                                                            .child("Search"),
                                                    )
                                                    .child(
                                                        KbdGroup::new()
                                                            .child(Kbd::new().child("Ctrl"))
                                                            .child(Kbd::new().child("K")),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        SidebarContent::new()
                                            .child(SidebarGroup::new().child(
                                                SidebarMenu::new().children(
                                                    pages_of(&MAIN).into_iter().map(|page| {
                                                        PageButton::new(page, active).key(page.id)
                                                    }),
                                                ),
                                            ))
                                            .child(
                                                SidebarGroup::new()
                                                    .child(
                                                        SidebarGroupLabel::new()
                                                            .child("Found lately"),
                                                    )
                                                    .child(SidebarMenu::new().children(
                                                        pages_of(&recent.read()).into_iter().map(
                                                            |page| {
                                                                PageButton::new(page, active)
                                                                    .key(page.id)
                                                            },
                                                        ),
                                                    )),
                                            ),
                                    ),
                            )
                            .child(
                                SidebarInset::new()
                                    .look(Look::new().bg(transparent_black()))
                                    .children(PageView::new(page_of(&active())).roots(window, cx)),
                            ),
                    ),
            )
            .child(
                CommandDialog::new()
                    .open(is_searching())
                    .on_open_change(move |next: bool| is_searching.set(next))
                    .title("Search Halden")
                    .description("Find a page and open it.")
                    .child(
                        CommandInput::new()
                            .placeholder("Search pages")
                            .aria_label("Search pages"),
                    )
                    .child(
                        CommandList::new()
                            .child(CommandEmpty::new().child("No page has that name"))
                            .child(CommandGroup::new().heading("Pages").children(
                                PAGES.iter().map(|page| {
                                    CommandItem::new()
                                        .key(page.id)
                                        .value(page.label)
                                        .on_select({
                                            let open_page = open_page.clone();
                                            let page = page;
                                            move |_: String| open_page(page.id)
                                        })
                                        .child(glyph(page.icon))
                                        .child(page.label)
                                }),
                            )),
                    ),
            )
    }
}
