use ndekoui_gpui::control::{Attributes, focus};
use ndekoui_gpui::icons::{ArrowLeftIcon, SearchIcon, UserIcon};
use ndekoui_gpui::motion::{Transition, use_moving_value};
use ndekoui_gpui::prelude::*;

use crate::components::ui::input::Input;
use ndekoui_gpui::layer::{BareButton, bare_button};

const TRANSITION: Transition = Transition::spring(0.2, 0.1);

const OPEN_WIDTH: f64 = 300.0;

const CLOSED_WIDTH: f64 = 98.0;

fn toolbar_width_of(is_open: bool) -> f64 {
    if is_open {
        return OPEN_WIDTH;
    }
    CLOSED_WIDTH
}

fn card_look() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .hairline_ring()
        .ring_color(theme.border)
        .shadow_css(&[shade])
}

fn button_look() -> Look {
    let theme = theme();
    Look::new()
        .relative()
        .flex()
        .size_9()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme.radius_lg)
        .text_color(theme.muted_foreground)
        .select_none()
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(move |look| {
            look.bg(theme.foreground.opacity(0.05))
                .text_color(theme.foreground)
        })
        .active(|look| look.scale(0.97))
        .focus_visible(move |look| look.ring(px(2.0), theme.ring))
        .disabled(|look| look.opacity(0.5))
}

fn field_look() -> Look {
    let theme = theme();
    Look::new()
        .h_9()
        .w_full()
        .rounded(theme.radius_lg)
        .border(px(0.0))
        .bg(transparent_black())
        .p_2()
        .text_size(rems(1.0))
        .text_color(theme.foreground)
        .hairline_ring()
        .ring_color(theme.border)
        .shadow_css(&[])
        .md(|look| look.text_size(px(13.0)))
        .focus_visible(move |look| look.ring(px(3.0), theme.ring.opacity(0.25)))
}

struct ToolButton {
    key: Key,
    label: &'static str,
    disabled: bool,
    on_click: Option<Callback<()>>,
    children: Vec<AnyElement>,
}

component!(ToolButton);

impl ToolButton {
    #[track_caller]
    fn new(label: &'static str) -> Self {
        Self {
            key: Key::here(),
            label,
            disabled: false,
            on_click: None,
            children: Vec::new(),
        }
    }

    fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    fn on_click(mut self, on_click: impl Fn(()) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }
}

impl ParentElement for ToolButton {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToolButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut attributes = Attributes::new("toolbar-button");
        attributes.set_label(SharedString::from(self.label));
        let button = BareButton {
            attributes,
            look: button_look(),
            disabled: self.disabled,
            focusable_when_disabled: false,
        };
        let on_click = self.on_click;
        let button = bare_button(window, cx, button, move |_, _, _| {
            if let Some(on_click) = &on_click {
                on_click.call(());
            }
        });
        button.children(self.children)
    }
}

pub struct ToolbarDynamic {
    key: Key,
}

component!(ToolbarDynamic);
ndekoui_gpui::default_new!(ToolbarDynamic);

impl ToolbarDynamic {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for ToolbarDynamic {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_open = use_signal(window, cx, || false);
        let is_still = use_prefers_reduced_motion(cx);
        let is_shown = is_open.get();
        let mut transition = TRANSITION;
        if is_still {
            transition = Transition::Instant;
        }
        let width = toolbar_width_of(is_shown);
        let width = use_moving_value(window, cx, width, &transition, 0.0);
        let icon = Look::new().size_5();
        let mut tools = div().flex().gap_2();
        if is_shown {
            let back = ToolButton::new("Back")
                .on_click(move |()| is_open.set(false))
                .child(ArrowLeftIcon::new().look(icon));
            let field = Input::new()
                .look(field_look())
                .aria_label("Search notes")
                .placeholder("Search notes")
                .on_mounted(|field| focus(&field));
            let field = div().relative().flex_1().min_w_0().child(field);
            tools = tools.child(back).child(field);
        } else {
            let profile = ToolButton::new("User profile")
                .disabled()
                .child(UserIcon::new().look(icon.clone()));
            let search = ToolButton::new("Search notes")
                .on_click(move |()| is_open.set(true))
                .child(SearchIcon::new().look(icon));
            tools = tools.child(profile).child(search);
        }
        let row = div()
            .w(px(width as f32))
            .overflow_hidden()
            .p_2()
            .child(tools);
        div()
            .id("toolbar")
            .absolute()
            .bottom_8()
            .on_mouse_down_out(move |_, _, _| {
                if *is_open.peek() {
                    is_open.set(false);
                }
            })
            .child(div().look(card_look()).child(row))
    }
}
