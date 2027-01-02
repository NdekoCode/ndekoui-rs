use ndekoui_gpui::icons::{ChevronLeftIcon, PinIcon};
use ndekoui_gpui::prelude::*;

use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};

use super::data::PAGES;
use super::glyphs::icon_of;
use super::model::{Shell, path_text_of, pin_label_of};

pub struct Search {
    key: Key,
    shell: Signal<Shell>,
}

component!(Search);

#[allow(dead_code)]
impl Search {
    #[track_caller]
    pub fn new(shell: Signal<Shell>) -> Self {
        Self {
            key: Key::here(),
            shell,
        }
    }
}

impl RenderOnce for Search {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { shell, .. } = self;

        let shell = shell;
        let page = shell.read().page();
        let is_pinned = shell.read().is_pinned();
        let is_searching = shell.read().is_searching;
        CommandDialog::new()
            .open(is_searching)
            .on_open_change({
                let shell = shell.clone();
                move |next: bool| shell.write().is_searching = next
            })
            .title("Search the kitchen")
            .description("Go to a page or run an action")
            .child(CommandInput::new().placeholder("Go to a page or run an action"))
            .child(
                CommandList::new()
                    .child(
                        CommandEmpty::new()
                            .child("Nothing matches. Try the name of a dish or a supplier."),
                    )
                    .child(
                        CommandGroup::new()
                            .heading("Pages")
                            .children(PAGES.iter().map(|page| {
                                CommandItem::new()
                                    .key(page.id)
                                    .value(path_text_of(page))
                                    .on_select({
                                        let page = page;
                                        let shell = shell.clone();
                                        move |_: String| shell.write().open(page.id)
                                    })
                                    .child(icon_of(page.id).draw().into_any_element())
                                    .child(
                                        div()
                                            .look(Look::new().min_w_0().truncate())
                                            .child(path_text_of(page)),
                                    )
                            })),
                    )
                    .child(
                        CommandGroup::new()
                            .heading("Actions")
                            .child(
                                CommandItem::new()
                                    .value("Pin or unpin this page")
                                    .on_select({
                                        let shell = shell.clone();
                                        move |_: String| {
                                            shell.write().toggle_pin(page.id);
                                            shell.write().is_searching = false;
                                        }
                                    })
                                    .child(PinIcon::new())
                                    .child(pin_label_of(is_pinned)),
                            )
                            .child(
                                CommandItem::new()
                                    .value("Go back to the last page")
                                    .on_select(move |_: String| {
                                        shell.write().go_back();
                                        shell.write().is_searching = false;
                                    })
                                    .child(ChevronLeftIcon::new())
                                    .child("Go back to the last page"),
                            ),
                    ),
            )
    }
}
