use ndekoui_gpui::drawing::{RenderRoots, Roots, roots};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{SearchIcon, ShieldCheckIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::lib::recipes::control_recipe;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::command::{
    CommandDialog, CommandEmpty, CommandGroup, CommandInput, CommandItem, CommandList,
};
use crate::components::ui::kbd::Kbd;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};

use super::data::{AGENT_ORDER, NavGroup, PageId, agent_of};

fn search_field_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .hidden()
        .h_8()
        .w_56()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .px_2p5()
        .text_left()
        .at_container_named("app", px(672.0), |look| look.flex())
}

fn heading_of(group: &NavGroup) -> &'static str {
    let Some(label) = group.label else {
        return "Pages";
    };
    label
}

pub struct SearchTrigger {
    key: Key,
    on_open: EventHandler<()>,
}

roots!(SearchTrigger);
ndekoui_gpui::default_new!(SearchTrigger);

#[allow(dead_code)]
impl SearchTrigger {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_open: Callback::new(|_| {}),
        }
    }

    pub fn on_open(mut self, on_open: impl Fn(()) + 'static) -> Self {
        self.on_open = Callback::new(on_open);
        self
    }
}

impl RenderRoots for SearchTrigger {
    fn render_roots(self, _: &mut Window, _: &mut App) -> Roots {
        let Self { on_open, .. } = self;

        let field_look = cn([control_recipe(), search_field_look()]);
        Roots::new()
            .child(
                Button::new()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .at_container_named("app", px(672.0), |look| look.hidden()),
                    )
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconSm)
                    .aria_label("Search")
                    .on_click({
                        let on_open = on_open.clone();
                        move |_| on_open.call(())
                    })
                    .child(SearchIcon::new()),
            )
            .child(
                html::button()
                    .look(field_look)
                    .on_click(move |_| on_open.call(()))
                    .child(SearchIcon::new().look(Look::new().size_4().flex_shrink_0()))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().truncate())
                            .child("Search"),
                    )
                    .child(Kbd::new().child("⌘K")),
            )
    }
}

pub struct SearchPalette {
    key: Key,
    open: bool,
    groups: &'static [NavGroup],
    can_review: bool,
    on_open_change: EventHandler<bool>,
    on_navigate: EventHandler<PageId>,
    on_review: EventHandler<()>,
}

component!(SearchPalette);

#[allow(dead_code)]
impl SearchPalette {
    #[track_caller]
    pub fn new(groups: &'static [NavGroup]) -> Self {
        Self {
            key: Key::here(),
            open: false,
            groups,
            can_review: false,
            on_open_change: Callback::new(|_| {}),
            on_navigate: Callback::new(|_| {}),
            on_review: Callback::new(|_| {}),
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn can_review(mut self, can_review: bool) -> Self {
        self.can_review = can_review;
        self
    }

    pub fn on_open_change(mut self, on_open_change: impl Fn(bool) + 'static) -> Self {
        self.on_open_change = Callback::new(on_open_change);
        self
    }

    pub fn on_navigate(mut self, on_navigate: impl Fn(PageId) + 'static) -> Self {
        self.on_navigate = Callback::new(on_navigate);
        self
    }

    pub fn on_review(mut self, on_review: impl Fn(()) + 'static) -> Self {
        self.on_review = Callback::new(on_review);
        self
    }
}

impl RenderOnce for SearchPalette {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            open,
            groups,
            can_review,
            on_open_change,
            on_navigate,
            on_review,
            ..
        } = self;

        let review = {
            let on_open_change = on_open_change.clone();
            move |_: String| {
                on_open_change.call(false);
                on_review.call(());
            }
        };
        let go_to_agents = {
            let on_navigate = on_navigate.clone();
            let on_open_change = on_open_change.clone();
            move |_: String| {
                on_open_change.call(false);
                on_navigate.call(PageId::Agents);
            }
        };
        let agents = AGENT_ORDER.map(agent_of);
        CommandDialog::new()
            .open(open)
            .on_open_change({
                let on_open_change = on_open_change.clone();
                move |event| on_open_change.call(event)
            })
            .title("Search")
            .description("Go to a page, an agent or a request")
            .child(CommandInput::new().placeholder("Go to a page, an agent or a request"))
            .child(
                CommandList::new()
                    .child(CommandEmpty::new().child("Nothing matches. Try the name of an agent."))
                    .when(can_review, |parent| {
                        parent.child(
                            CommandGroup::new().heading("Actions").child(
                                CommandItem::new()
                                    .on_select(review)
                                    .child(ShieldCheckIcon::new())
                                    .child("Review requests"),
                            ),
                        )
                    })
                    .children(groups.iter().map(|group| {
                        CommandGroup::new()
                            .key(group.id)
                            .heading(heading_of(group))
                            .children(group.items.iter().map(|item| {
                                CommandItem::new()
                                    .key(item.label)
                                    .value(format!("{} {}", group.id, item.label))
                                    .on_select({
                                        let item = item;
                                        let on_navigate = on_navigate.clone();
                                        let on_open_change = on_open_change.clone();
                                        move |_: String| {
                                            on_open_change.call(false);
                                            on_navigate.call(item.id);
                                        }
                                    })
                                    .child((item.icon).draw().into_any_element())
                                    .child(item.label)
                            }))
                    }))
                    .child(
                        CommandGroup::new()
                            .heading("Agents")
                            .children(agents.into_iter().map(|agent| {
                                CommandItem::new()
                                    .key(agent.name)
                                    .value(format!("agent {}", agent.name))
                                    .on_select(go_to_agents.clone())
                                    .child(
                                        MeshTile::new()
                                            .seed(agent.name)
                                            .color(series_color_of(agent.series))
                                            .size(MeshTileSize::Sm),
                                    )
                                    .child(agent.name)
                            })),
                    ),
            )
    }
}
