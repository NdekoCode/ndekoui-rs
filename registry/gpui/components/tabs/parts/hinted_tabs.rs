use ndekoui_gpui::drawing::Roots;
use ndekoui_gpui::icons::{BoxIcon, HouseIcon, PanelsTopLeftIcon};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::tabs::TabsTab as TabsTabPrimitive;

use crate::components::ui::tabs::tab;
use crate::components::ui::tooltip::{
    TOOLTIP_GLIDE_CLOSE_DELAY, TooltipHandle, TooltipPayload, TooltipStore, TooltipTrigger,
    TriggerRender,
};

fn icon_count_look() -> Look {
    Look::new()
        .keycap_3d()
        .absolute()
        .top_neg_1p5()
        .left_full()
        .flex()
        .h_4()
        .min_w_4()
        .translate_x(rems(-0.5))
        .items_center()
        .justify_center()
        .rounded(px(4.0))
        .px_0p5()
        .text_size(px(10.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .text_color(theme().muted_foreground)
}

const HINT_DELAY: u32 = 0;

fn tab_of(value: &'static str, label: &'static str, trigger: TriggerRender) -> AnyElement {
    TabsTabPrimitive::new()
        .look(tab())
        .value(value)
        .when_some(trigger.id, |tab, id| tab.id(id))
        .aria_label(label)
        .children(trigger.children)
        .into_any_element()
}

struct HintedTab {
    key: Key,
    value: &'static str,
    label: &'static str,
    hint: &'static str,
    tab_hint: TooltipHandle<&'static str>,
    children: Vec<AnyElement>,
}

component!(HintedTab);

impl HintedTab {
    #[track_caller]
    pub fn new(tab_hint: TooltipHandle<&'static str>) -> Self {
        Self {
            key: Key::here(),
            value: "",
            label: "",
            hint: "",
            tab_hint,
            children: Vec::new(),
        }
    }

    pub fn value(mut self, value: &'static str) -> Self {
        self.value = value;
        self
    }

    pub fn label(mut self, label: &'static str) -> Self {
        self.label = label;
        self
    }

    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }
}

impl ParentElement for HintedTab {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for HintedTab {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            value,
            label,
            hint,
            tab_hint,
            children,
            ..
        } = self;

        let render = use_callback(window, cx, move |trigger: TriggerRender| {
            tab_of(value, label, trigger)
        });
        TooltipTrigger::new()
            .handle(TooltipStore::from(tab_hint))
            .payload(TooltipPayload::new(hint))
            .delay(HINT_DELAY)
            .close_delay(TOOLTIP_GLIDE_CLOSE_DELAY)
            .render(Callback::new(move |event| render.call(event)))
            .children(children)
    }
}

pub struct HintedTabs {
    key: Key,
    tab_hint: TooltipHandle<&'static str>,
}

component!(HintedTabs);

#[allow(dead_code)]
impl HintedTabs {
    #[track_caller]
    pub fn new(tab_hint: TooltipHandle<&'static str>) -> Self {
        Self {
            key: Key::here(),
            tab_hint,
        }
    }
}

impl RenderOnce for HintedTabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { tab_hint, .. } = self;

        Roots::new()
            .child(
                HintedTab::new(tab_hint)
                    .value("overview")
                    .label("Overview")
                    .hint("Overview")
                    .child(HouseIcon::new()),
            )
            .child(
                HintedTab::new(tab_hint)
                    .value("projects")
                    .label("Projects, 3 active")
                    .hint("Projects")
                    .child(
                        div()
                            .look(Look::new().relative().flex())
                            .child(PanelsTopLeftIcon::new())
                            .child(div().look(icon_count_look()).child("3")),
                    ),
            )
            .child(
                HintedTab::new(tab_hint)
                    .value("packages")
                    .label("Packages")
                    .hint("Packages")
                    .child(BoxIcon::new()),
            )
    }
}
