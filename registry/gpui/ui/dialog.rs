use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    AnyElement, App, FocusHandle, FontWeight, IntoElement, RenderOnce, SharedString, Window, black,
    div, px,
};
use gpui_base::motion::{Easing, Presence, PresencePhase, Transition};
use gpui_base::{Dialog as DialogPrimitive, DialogHandle};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use ndekoui_gpui::theme::{Theme, drop, ring};

const APPEAR: Duration = Duration::from_millis(200);
const VEIL: f32 = 0.4;
const RISE: f32 = 8.0;

struct Focus {
    inside: FocusHandle,
    before: Option<FocusHandle>,
    was_open: bool,
}

#[derive(IntoElement)]
pub struct Dialog {
    handle: DialogHandle,
    title: SharedString,
    description: Option<SharedString>,
    children: Vec<AnyElement>,
    footer: Vec<AnyElement>,
}

impl Dialog {
    pub fn new(handle: &DialogHandle, title: impl Into<SharedString>) -> Self {
        Self {
            handle: handle.clone(),
            title: title.into(),
            description: None,
            children: Vec::new(),
            footer: Vec::new(),
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn footer(mut self, action: impl IntoElement) -> Self {
        self.footer.push(action.into_any_element());
        self
    }
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let is_open = self.handle.is_open();
        let focus = window.use_keyed_state("dialog-focus", cx, |_, cx| Focus {
            inside: cx.focus_handle(),
            before: None,
            was_open: false,
        });
        let was_open = focus.read(cx).was_open;
        if is_open != was_open {
            let focused = window.focused(cx);
            let next = focus.update(cx, |focus, _| {
                focus.was_open = is_open;
                if is_open {
                    focus.before = focused;
                    return Some(focus.inside.clone());
                }
                focus.before.take()
            });
            if let Some(next) = next {
                window.defer(cx, move |window, cx| next.focus(window, cx));
            }
        }

        let curve = Easing::cubic_bezier(0.23, 1.0, 0.32, 1.0).expect("a curve in range");
        let presence = Presence::new("dialog-presence", is_open)
            .transition(Transition::new(APPEAR).easing(curve))
            .sample(window, cx);
        if presence.phase == PresencePhase::Absent {
            return div().into_any_element();
        }

        let shown = presence.progress;
        let close_handle = self.handle.clone();
        let close = Button::new("dialog-x")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconSm)
            .on_click(move |_, window, cx| close_handle.close(window, cx))
            .child("×");
        let mut heading = div().flex().flex_col().gap(px(6.0)).pr(px(32.0)).child(
            div()
                .text_size(px(18.0))
                .line_height(px(22.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(self.title.clone()),
        );
        if let Some(description) = self.description {
            let line = div()
                .text_size(px(13.0))
                .text_color(theme.muted_foreground)
                .child(description);
            heading = heading.child(line);
        }
        let has_footer = !self.footer.is_empty();
        let popup = div()
            .relative()
            .top(px(RISE * (1.0 - shown)))
            .w(px(512.0))
            .max_w(window.viewport_size().width - px(32.0))
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .rounded(px(18.0))
            .bg(theme.card)
            .text_color(theme.card_foreground)
            .shadow(vec![
                ring(theme.border, px(1.0)),
                drop(black().opacity(0.08), px(20.0), px(25.0)),
            ])
            .opacity(shown)
            .occlude()
            .child(heading)
            .children(self.children)
            .when(has_footer, |popup| {
                let actions = div().flex().justify_end().gap_2().children(self.footer);
                popup.child(actions)
            })
            .child(div().absolute().top(px(12.0)).right(px(12.0)).child(close));

        let inside = focus.read(cx).inside.clone();
        let state = self.handle.clone();
        DialogPrimitive::new(cx)
            .focus_handle(inside)
            .open(true)
            .on_open_change(move |open, _reason, window, cx| {
                if !open {
                    state.close(window, cx);
                }
            })
            .accessibility_label(self.title)
            .backdrop(div().size_full().bg(black().opacity(VEIL * shown)))
            .popup(popup)
            .into_any_element()
    }
}
