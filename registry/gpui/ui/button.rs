use gpui::{
    BoxShadow, ClickEvent, FocusHandle, FontWeight, KeyDownEvent, Pixels, Role, black, white,
};
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    FocusEvents, Form, PressEvents, Pressable, use_focus_events, use_focus_handle,
};
use ndekoui_gpui::html::PointerEvent;
use ndekoui_gpui::page;
use ndekoui_gpui::paint::mix;
use ndekoui_gpui::prelude::*;

use crate::components::ui::label::use_labelled;

const TEXT: Pixels = px(13.0);

const SUBMIT: &str = "submit";

#[allow(dead_code, reason = "an app uses only some of the variants")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    #[default]
    Default,
    Destructive,
    Outline,
    Secondary,
    Ghost,
    Link,
}

fn edge_of(color: Hsla) -> Hsla {
    let is_dark = theme().is_dark;
    if is_dark {
        return mix(white(), color, 0.15);
    }
    mix(black(), color, 0.18)
}

fn raised(color: Hsla, ink: Hsla) -> Look {
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.14)).blur_radius(px(2.0));
    let top_light = BoxShadow::new(px(0.0), px(1.0), white().opacity(0.12)).inset();
    let hovered = color.opacity(0.9);
    let edge = edge_of(color);
    // The web fades the button as one picture: its words stay clear on the faded colour.
    let faded_ink = mix(ink, theme().card, 0.5);
    Look::new()
        .bg(color)
        .text_color(ink)
        .shadow_css(&[shade, top_light])
        .ring(theme().hairline, edge)
        .hover(move |look| look.bg(hovered))
        .disabled(move |look| {
            look.opacity(1.0)
                .bg(color.opacity(0.5))
                .text_color(faded_ink)
                .ring_color(edge.opacity(0.5))
        })
}

fn outline() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.05)).blur_radius(px(2.0));
    let opened = move |look: Look| look.bg(ink.opacity(0.04));
    let opened_at_night = move |look: Look| look.bg(ink.opacity(0.08));
    Look::new()
        .bg(theme.card)
        .text_color(ink)
        .shadow_css(&[shade])
        .ring(theme.hairline, ink.opacity(0.12))
        .hover(move |look| look.bg(ink.opacity(0.03)))
        .when_data("popup-open", opened)
        .when_data("aria-expanded", opened)
        .dark(move |look| {
            look.bg(ink.opacity(0.04))
                .ring_color(ink.opacity(0.15))
                .hover(move |look| look.bg(ink.opacity(0.07)))
                .when_data("popup-open", opened_at_night)
                .when_data("aria-expanded", opened_at_night)
                .focus_visible(move |look| look.ring_color(theme.ring))
        })
}

fn secondary() -> Look {
    let ink = theme().foreground;
    Look::new()
        .bg(ink.opacity(0.06))
        .text_color(ink)
        .hover(move |look| look.bg(ink.opacity(0.09)))
}

fn ghost() -> Look {
    let theme = theme();
    let ink = theme.foreground;
    let veiled = move |look: Look| look.bg(ink.opacity(0.05));
    Look::new()
        .rounded(theme.radius_md)
        .hover(move |look| look.bg(ink.opacity(0.05)).text_color(ink))
        .when_data("popup-open", veiled)
        .when_data("aria-expanded", veiled)
}

fn link() -> Look {
    let theme = theme();
    Look::new()
        .rounded(theme.radius_md)
        .text_color(theme.primary_ink)
        .hover(|look| look.underline())
}

impl ButtonVariant {
    pub fn look(self) -> Look {
        let theme = theme();
        match self {
            Self::Default => raised(theme.primary, theme.primary_foreground),
            Self::Destructive => raised(theme.destructive, white()),
            Self::Outline => outline(),
            Self::Secondary => secondary(),
            Self::Ghost => ghost(),
            Self::Link => link(),
        }
    }
}

#[allow(dead_code, reason = "an app uses only some of the sizes")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Sm,
    #[default]
    Default,
    Lg,
    IconSm,
    Icon,
    IconLg,
}

impl ButtonSize {
    pub fn look(self) -> Look {
        let radius = theme().radius_md;
        let look = Look::new();
        match self {
            Self::Sm => look
                .h_7()
                .px_2p5()
                .text_size(rems(0.75))
                .line_height(relative(4.0 / 3.0)),
            Self::Default => look.rounded(radius).h_8().px_3p5().text_size(TEXT),
            Self::Lg => look.rounded(radius).h_9().px_4().text_size(TEXT),
            Self::IconSm => look.size_7(),
            Self::Icon => look.size_8(),
            Self::IconLg => look.size_9(),
        }
    }
}

fn button_base() -> Look {
    let theme = theme();
    let glides = Moves::COLORS | Moves::SHADOW | Moves::MOVE;
    Look::new()
        .group("button")
        .relative()
        .hugs()
        .flex()
        .flex_shrink_0()
        .cursor_pointer()
        .select_none()
        .items_center()
        .justify_center()
        .gap_2()
        .whitespace_nowrap()
        .rounded_full()
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .transition(glides, 150, Curve::OutStrong)
        .focus_visible(move |look| {
            look.ring(px(2.0), theme.ring)
                .ring_offset(px(2.0), theme.background)
        })
        .active(|look| look.unless_data("aria-haspopup", |look| look.scale(0.97)))
        .disabled(|look| look.pointer_events_none().opacity(0.5))
        .svg_look(|look| look.flex_shrink_0())
        .svg_default(|look| look.size_4())
}

pub fn button_variants(variant: ButtonVariant, size: ButtonSize) -> Look {
    cn([button_base(), variant.look(), size.look()])
}

control! {
    Button as "button" {
        props {
            variant: ButtonVariant = ButtonVariant::default(),
            size: ButtonSize = ButtonSize::default(),
            disabled: bool = false,
            focusable_when_disabled: bool = false,
        }
        texts { href, download, r#type }
        events {
            on_click(ClickEvent),
            on_mouse_down(ClickEvent),
            on_pointer_down(PointerEvent),
            on_pointer_up(PointerEvent),
            on_pointer_leave(()),
            on_pointer_cancel(()),
            on_key_down(KeyDownEvent),
            on_key_up(KeyDownEvent),
            on_focus(()),
            on_blur(()),
            on_context_menu(ClickEvent),
            on_mounted(FocusHandle),
        }
    }
}

fn role_of(is_link: bool) -> Role {
    if is_link {
        return Role::Link;
    }
    Role::Button
}

struct Press {
    on_click: Option<Callback<ClickEvent>>,
    href: Option<SharedString>,
    download: Option<SharedString>,
    submitted: Option<Form>,
}

impl Press {
    fn run(&self, event: &ClickEvent, window: &mut Window, cx: &mut App) {
        let asked = control::handle(window, cx, || {
            if let Some(on_click) = &self.on_click {
                on_click.call(event.clone());
            }
        });
        if asked.prevents_default {
            return;
        }
        if let Some(form) = &self.submitted {
            form.submit();
        }
        if let (Some(name), Some(href)) = (&self.download, &self.href) {
            page::save(name.to_string(), href);
            return;
        }
        control::follow(self.href.as_deref(), cx);
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_enabled = !self.disabled;
        let hears_keys = is_enabled || self.focusable_when_disabled;
        let held_focus = use_focus_handle(window, cx);
        let focus = self
            .attributes
            .focus_of(window, cx, &held_focus, hears_keys);
        let events = FocusEvents {
            on_focus: self.on_focus,
            on_blur: self.on_blur,
            on_mounted: self.on_mounted,
        };
        use_focus_events(window, cx, &focus, events);
        if let Some(name) = self.attributes.name() {
            let named = focus.clone();
            use_labelled(window, cx, name, move |window, cx| named.focus(window, cx));
        }
        let form = try_use_context::<Form>(window, cx);
        let submits = self.r#type.as_deref() == Some(SUBMIT);
        let is_link = self.href.is_some();
        let press = Press {
            on_click: self.on_click,
            href: self.href,
            download: self.download,
            submitted: form.filter(|_| submits),
        };
        let mut attributes = self.attributes;
        attributes.set_default_role(role_of(is_link));
        let mut variant_look = button_variants(self.variant, self.size);
        if self.look.is_clear_when_disabled() {
            let clear = variant_look.without_disabled();
            variant_look = clear.disabled(|look| look.pointer_events_none());
        }
        let look = cn([variant_look, self.look]);
        let element = attributes.draw(look);
        let events = PressEvents {
            on_mouse_down: self.on_mouse_down,
            on_pointer_down: self.on_pointer_down,
            on_pointer_up: self.on_pointer_up,
            on_pointer_leave: self.on_pointer_leave,
            on_context_menu: self.on_context_menu,
            on_key_down: self.on_key_down,
            on_key_up: self.on_key_up,
        };
        let element = events.unless(self.disabled).hear(element);
        let pressable = Pressable {
            focus,
            is_disabled: self.disabled,
            is_focusable_when_disabled: self.focusable_when_disabled,
        };
        pressable
            .press(element, window, move |event, window, cx| {
                press.run(event, window, cx);
            })
            .children(self.children)
            .a11y_disabled(self.disabled)
    }
}
