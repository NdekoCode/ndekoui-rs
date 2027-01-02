use ndekoui_gpui::icons::{
    CalendarIcon, FolderIcon, HomeIcon, Icon, InboxIcon, SearchIcon, SettingsIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::dock::{Dock, DockIcon, DockItem, DockLabel, DockSeparator};

#[derive(Clone, Copy)]
struct Place {
    title: &'static str,
    icon: Icon,
}

const PLACES: [Place; 4] = [
    Place {
        title: "Home",
        icon: HomeIcon,
    },
    Place {
        title: "Inbox",
        icon: InboxIcon,
    },
    Place {
        title: "Projects",
        icon: FolderIcon,
    },
    Place {
        title: "Calendar",
        icon: CalendarIcon,
    },
];

const TOOLS: [Place; 2] = [
    Place {
        title: "Search",
        icon: SearchIcon,
    },
    Place {
        title: "Settings",
        icon: SettingsIcon,
    },
];

fn item_look() -> Look {
    Look::new()
        .keycap_3d()
        .aspect_square()
        .rounded_full()
        .focus_visible(|look| {
            look.ring(px(2.0), theme().ring)
                .ring_offset(px(2.0), theme().background)
        })
}

fn icon_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_full()
}

fn place_icon(icon: Icon) -> AnyElement {
    icon.draw().look(icon_look()).into_any_element()
}

fn dock_link(place: Place) -> AnyElement {
    DockItem::new()
        .key(place.title)
        .look(item_look())
        .href("#")
        .child(DockLabel::new().child(place.title))
        .child(DockIcon::new().child(place_icon(place.icon)))
        .into_any_element()
}

pub struct DockLinks {
    key: Key,
}

component!(DockLinks);
ndekoui_gpui::default_new!(DockLinks);

#[allow(dead_code)]
impl DockLinks {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DockLinks {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .look(
                Look::new()
                    .absolute()
                    .bottom_2()
                    .left_1_2()
                    .max_w_full()
                    .translate_x(relative(-0.5)),
            )
            .child(
                Dock::new()
                    .look(Look::new().items_end().pb_3())
                    .item_size(36.0)
                    .magnification(64.0)
                    .panel_height(58.0)
                    .children(PLACES.into_iter().map(dock_link))
                    .child(DockSeparator::new().look(Look::new().mb_1p5().h_6().self_end()))
                    .children(TOOLS.into_iter().map(dock_link)),
            )
    }
}
