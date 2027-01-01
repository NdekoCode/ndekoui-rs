use std::rc::Rc;
use std::time::Duration;

use gpui::prelude::*;
use gpui::{
    App, Bounds, ElementId, FontWeight, IntoElement, Pixels, RenderOnce, SharedString, Window,
    black, canvas, div, px,
};
use gpui_base::motion::{Easing, Transition, transition};
use gpui_base::{Tab as TabPrimitive, Tabs as TabsPrimitive};

use ndekoui_gpui::theme::{Theme, drop, ring};

const SLIDE: Duration = Duration::from_millis(200);
const LIST_PADDING: Pixels = px(2.0);

type ChangeHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

fn ease_out_strong() -> Easing {
    Easing::cubic_bezier(0.23, 1.0, 0.32, 1.0).expect("a curve inside the unit range")
}

/// Where each tab stands, measured from the left edge of the list.
#[derive(Default)]
struct Places {
    list: Option<Bounds<Pixels>>,
    tabs: Vec<Option<Bounds<Pixels>>>,
}

/// A row of tabs with a pill that slides to the chosen one.
#[derive(IntoElement)]
pub struct SegmentedTabs {
    id: ElementId,
    tabs: Vec<(SharedString, SharedString)>,
    value: SharedString,
    on_change: Option<ChangeHandler>,
}

impl SegmentedTabs {
    pub fn new(id: impl Into<ElementId>, value: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            value: value.into(),
            on_change: None,
        }
    }

    pub fn tab(mut self, value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.tabs.push((value.into(), label.into()));
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for SegmentedTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(cx);
        let ink = theme.foreground;
        let count = self.tabs.len();
        let places = window.use_keyed_state("places", cx, |_, _| Places {
            list: None,
            tabs: vec![None; count],
        });
        let chosen = self.tabs.iter().position(|(value, _)| *value == self.value);
        let target = chosen.and_then(|index| {
            let places = places.read(cx);
            let list = places.list?;
            let tab = places.tabs.get(index).copied().flatten()?;
            Some((tab.left() - list.left(), tab.size.width))
        });
        let pill = target.map(|(left, width)| {
            let slide = Transition::new(SLIDE).easing(ease_out_strong());
            let left = transition("pill-left", left, slide.clone(), window, cx);
            let width = transition("pill-width", width, slide, window, cx);
            let fill = if theme.is_dark {
                theme.background.blend(ink.opacity(0.14))
            } else {
                theme.card
            };
            div()
                .absolute()
                .top(LIST_PADDING)
                .left(left)
                .w(width)
                .h(px(28.0))
                .rounded(px(8.0))
                .bg(fill)
                .shadow(vec![
                    ring(ink.opacity(0.1), px(1.0)),
                    drop(black().opacity(0.08), px(1.0), px(2.0)),
                ])
        });
        let list_places = places.clone();
        let list_probe = canvas(
            move |bounds, _window, cx| {
                list_places.update(cx, |places, cx| {
                    let is_new = places.list != Some(bounds);
                    if is_new {
                        places.list = Some(bounds);
                        cx.notify();
                    }
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
        .top_0()
        .left_0();

        let mut tabs = Vec::with_capacity(count);
        for (index, (value, label)) in self.tabs.into_iter().enumerate() {
            let is_chosen = chosen == Some(index);
            let text = if is_chosen {
                ink
            } else {
                theme.muted_foreground
            };
            let tab_places = places.clone();
            let probe = canvas(
                move |bounds, _window, cx| {
                    tab_places.update(cx, |places, cx| {
                        let is_new = places.tabs[index] != Some(bounds);
                        if is_new {
                            places.tabs[index] = Some(bounds);
                            cx.notify();
                        }
                    });
                },
                |_, _, _, _| {},
            )
            .absolute()
            .size_full()
            .top_0()
            .left_0();
            let on_change = self.on_change.clone();
            let focus = vec![ring(theme.ring.opacity(0.25), px(3.0))];
            let tab = TabPrimitive::new(("tab", index))
                .selected(is_chosen)
                .accessibility_label(label.clone())
                .relative()
                .flex()
                .items_center()
                .h(px(28.0))
                .px(px(12.0))
                .rounded(px(8.0))
                .text_size(px(13.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(text)
                .cursor_pointer()
                .hover(move |style| style.text_color(ink))
                .focus_visible(move |style| style.shadow(focus))
                .on_click(move |_, window, cx| {
                    if let Some(on_change) = &on_change {
                        on_change(&value, window, cx);
                    }
                })
                .child(probe)
                .child(label);
            tabs.push(tab);
        }

        TabsPrimitive::new(self.id)
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap(px(2.0))
            .p(LIST_PADDING)
            .rounded(px(10.0))
            .bg(ink.opacity(0.05))
            .child(list_probe)
            .children(pill)
            .children(tabs)
    }
}
