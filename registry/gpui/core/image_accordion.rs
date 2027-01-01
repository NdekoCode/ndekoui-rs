use gpui::{BoxShadow, ClickEvent, Role};
use ndekoui_gpui::Orientation;
use ndekoui_gpui::prelude::*;

const PANEL_GROUP: &str = "panel";

const ACTIVE: &str = "active";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageAccordionItem {
    pub id: String,
    pub src: String,
    pub alt: String,
    pub title: String,
    pub description: Option<String>,
    pub href: Option<String>,
}

fn list_look_of(orientation: Orientation) -> Look {
    let look = Look::new().flex().flex_col().gap_2().h(px(448.0));
    match orientation {
        Orientation::Horizontal => look.sm(|look| look.h_80().flex_row()),
        Orientation::Vertical => look,
    }
}

fn item_look() -> Look {
    Look::new()
        .min_h_0()
        .min_w_0()
        .flex_basis(px(0.0))
        .flex_grow(1.0)
        .flex_shrink_1()
        .transition(Moves::SIZE, 500, Curve::OutStrong)
        .when_data(ACTIVE, |look| look.flex_grow(4.0))
}

fn panel_look() -> Look {
    Look::new()
        .relative()
        .size_full()
        .cursor_pointer()
        .overflow_hidden()
        .rounded(theme().radius_xl)
        .bg(theme().foreground.opacity(0.04))
        .focus_visible(|look| {
            look.ring_offset(px(2.0), theme().background)
                .ring(px(2.0), theme().ring)
        })
}

fn caption_look() -> Look {
    let fall = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.08));
    Look::new()
        .absolute()
        .bottom_3()
        .left_3()
        .flex()
        .flex_col()
        .w_56()
        .gap_0p5()
        .rounded(theme().radius_lg)
        .bg(theme().card.opacity(0.9))
        .px_3()
        .py_2()
        .text_color(theme().card_foreground)
        .shadow_css(&[fall.blur_radius(px(2.0))])
        .pointer_events_none()
        .opacity(0.0)
        .translate_y(px(4.0))
        .transition(Moves::OPACITY | Moves::MOVE, 100, Curve::OutStrong)
        .group_data(PANEL_GROUP, ACTIVE, |look| {
            look.opacity(1.0)
                .translate_y(px(0.0))
                .transition_delay(150)
                .transition_duration(200)
        })
}

fn first_id_of(items: &[ImageAccordionItem]) -> String {
    let first = items.first();
    first.map(|item| item.id.clone()).unwrap_or_default()
}

pub struct ImageAccordion {
    key: Key,
    items: Vec<ImageAccordionItem>,
    default_value: Option<SharedString>,
    value: Option<SharedString>,
    on_value_change: Option<EventHandler<String>>,
    orientation: Orientation,
    look: Look,
}

component!(ImageAccordion);
ndekoui_gpui::default_new!(ImageAccordion);

impl ImageAccordion {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            items: Vec::new(),
            default_value: None,
            value: None,
            on_value_change: None,
            orientation: Orientation::default(),
            look: Look::new(),
        }
    }

    pub fn items(mut self, items: Vec<ImageAccordionItem>) -> Self {
        self.items = items;
        self
    }

    pub fn default_value(mut self, default_value: impl Into<SharedString>) -> Self {
        self.default_value = Some(default_value.into());
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn on_value_change(mut self, handler: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(handler));
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for ImageAccordion {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let first_id = first_id_of(&self.items);
        let asked = self.default_value.map(String::from);
        let internal_value = use_signal(window, cx, || asked.unwrap_or(first_id));
        let own_id = internal_value.get();
        let held = self.value.map(String::from);
        let active_id = held.unwrap_or(own_id);
        let opened_id = active_id.clone();
        let on_value_change = self.on_value_change;
        let activate = Callback::new(move |id: String| {
            if id == opened_id {
                return;
            }
            internal_value.set(id.clone());
            if let Some(on_value_change) = &on_value_change {
                on_value_change.call(id);
            }
        });
        let mut panels = Vec::new();
        for item in self.items {
            let panel = AccordionPanel {
                key: Key::here().named(SharedString::from(item.id.clone())),
                is_active: item.id == active_id,
                item,
                activate: activate.clone(),
            };
            panels.push(panel);
        }
        div()
            .id("panels")
            .role(Role::List)
            .look(cn([list_look_of(self.orientation), self.look]))
            .children(panels)
    }
}

struct AccordionPanel {
    key: Key,
    item: ImageAccordionItem,
    is_active: bool,
    activate: Callback<String>,
}

component!(AccordionPanel);

impl RenderOnce for AccordionPanel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            item,
            is_active,
            activate,
            ..
        } = self;
        let fresh_focus = cx.focus_handle();
        let focus = use_hook(window, cx, || fresh_focus);
        let had_focus = use_hook(window, cx, || CopyValue::new(false));
        let has_focus = focus.is_focused(window);
        let has_just_focused = has_focus && !had_focus.get();
        had_focus.set(has_focus);
        let id = item.id.clone();
        let open = Callback::new(move |()| activate.call(id.clone()));
        if has_just_focused {
            let open = open.clone();
            window.defer(cx, move |_, _| open.call(()));
        }
        let is_link = item.href.is_some();
        let mut role = Role::Button;
        if is_link {
            role = Role::Link;
        }
        let address = item.href.clone().filter(|href| href.contains(':'));
        let open_on_press = open.clone();
        let press = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            let address = address.as_ref().filter(|_| is_active);
            if let Some(address) = address {
                cx.open_url(address);
            }
            open_on_press.call(());
        };
        let open_on_hover = move |is_over: &bool, _: &mut Window, _: &mut App| {
            if *is_over {
                open.call(());
            }
        };
        let panel = div()
            .id("panel")
            .role(role)
            .aria_label(item.title.clone())
            .when(!is_link, |panel| panel.aria_expanded(is_active))
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .on_click(press)
            .on_hover(open_on_hover)
            .look(panel_look())
            .group(PANEL_GROUP)
            .data(ACTIVE, is_active)
            .children(panel_content(item));
        div()
            .id("item")
            .role(Role::ListItem)
            .look(item_look())
            .data(ACTIVE, is_active)
            .child(panel)
    }
}

fn panel_content(item: ImageAccordionItem) -> [AnyElement; 2] {
    let picture_look = Look::new()
        .absolute()
        .inset_0()
        .size_full()
        .object_fit(ObjectFit::Cover);
    let picture = img(SharedString::from(item.src))
        .look(picture_look)
        .id("picture")
        .role(Role::Image)
        .aria_label(item.alt);
    let title = div()
        .truncate()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .child(item.title);
    let description = item.description.map(|description| {
        div()
            .line_clamp(2)
            .text_xs()
            .text_color(theme().muted_foreground)
            .child(description)
    });
    let caption = div()
        .look(caption_look())
        .child(title)
        .children(description);
    [picture.into_any_element(), caption.into_any_element()]
}
