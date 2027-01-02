use ndekoui_gpui::icons::{
    BoxIcon, ChartLineIcon, ComponentIcon, EclipseIcon, FileTextIcon, HomeIcon, Icon, MailIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::dock::{Dock, DockIcon, DockItem, DockLabel};

fn icon_look() -> Look {
    Look::new().text_color(theme().muted_foreground).size_full()
}

struct Place {
    title: &'static str,
    icon: Icon,
}

const PLACES: [Place; 7] = [
    Place {
        title: "Home",
        icon: HomeIcon,
    },
    Place {
        title: "Products",
        icon: BoxIcon,
    },
    Place {
        title: "Components",
        icon: ComponentIcon,
    },
    Place {
        title: "Activity",
        icon: ChartLineIcon,
    },
    Place {
        title: "Change log",
        icon: FileTextIcon,
    },
    Place {
        title: "Email",
        icon: MailIcon,
    },
    Place {
        title: "Theme",
        icon: EclipseIcon,
    },
];

fn place_icon(icon: Icon) -> AnyElement {
    icon.draw().look(icon_look()).into_any_element()
}

pub struct AppleStyleDock {
    key: Key,
}

component!(AppleStyleDock);
ndekoui_gpui::default_new!(AppleStyleDock);

#[allow(dead_code)]
impl AppleStyleDock {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AppleStyleDock {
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
            .child(Dock::new().look(Look::new().items_end().pb_3()).children(
                PLACES.into_iter().map(|place| {
                    DockItem::new()
                        .key(place.title)
                        .look(Look::new().keycap_3d().aspect_square().rounded_full())
                        .child(DockLabel::new().child(place.title))
                        .child(DockIcon::new().child(place_icon(place.icon)))
                }),
            ))
    }
}
