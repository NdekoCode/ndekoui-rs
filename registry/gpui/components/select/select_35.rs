use ndekoui_gpui::icons::ReactBrandIcon;
use ndekoui_gpui::paint;
use ndekoui_gpui::prelude::*;

use crate::components::ui::field::{Field, FieldLabel};
use crate::components::ui::select::{
    Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
};

fn mark_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .size_4()
        .flex_shrink_0()
}

struct Framework {
    value: &'static str,
    name: &'static str,
    mark: fn() -> AnyElement,
}

impl PartialEq for Framework {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

const FRAMEWORKS: &[Framework] = &[
    Framework {
        value: "react",
        name: "React",
        mark: react_mark,
    },
    Framework {
        value: "nextjs",
        name: "Next.js",
        mark: nextjs_mark,
    },
    Framework {
        value: "gatsby",
        name: "Gatsby",
        mark: gatsby_mark,
    },
];

fn react_mark() -> AnyElement {
    ReactBrandIcon.draw().look(mark_look()).into_any_element()
}

fn nextjs_mark() -> AnyElement {
    paint::vector(24.0, 24.0)
        .look(cn([
            Look::new().stroke_width(px(1.75)),
            Look::new().using(|look, vars| look.stroke(vars.current())),
            mark_look(),
        ]))
        .data("aria-hidden", true)
        .shape(
            paint::circle(12.0, 12.0, 9.0)
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round")
                .attribute("stroke-linejoin", "round"),
        )
        .shape(
            paint::path("M9 15.5v-7l7.5 10")
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round")
                .attribute("stroke-linejoin", "round"),
        )
        .shape(
            paint::path("M15 8.5v4.5")
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round")
                .attribute("stroke-linejoin", "round"),
        )
        .into_any_element()
}

fn gatsby_mark() -> AnyElement {
    paint::vector(24.0, 24.0)
        .look(cn([
            Look::new().stroke_width(px(1.75)),
            Look::new().using(|look, vars| look.stroke(vars.current())),
            mark_look(),
        ]))
        .data("aria-hidden", true)
        .shape(
            paint::circle(12.0, 12.0, 9.0)
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round")
                .attribute("stroke-linejoin", "round"),
        )
        .shape(
            paint::path("M3.5 13.5 10.5 20.5")
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round")
                .attribute("stroke-linejoin", "round"),
        )
        .shape(
            paint::path("M6 6.5 17.5 18")
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round")
                .attribute("stroke-linejoin", "round"),
        )
        .shape(
            paint::path("M13 12h8")
                .attribute("fill", "none")
                .attribute("stroke-linecap", "round")
                .attribute("stroke-linejoin", "round"),
        )
        .into_any_element()
}

struct FrameworkName {
    key: Key,
    framework: &'static Framework,
}

component!(FrameworkName);

impl FrameworkName {
    #[track_caller]
    pub fn new(framework: &'static Framework) -> Self {
        Self {
            key: Key::here(),
            framework,
        }
    }
}

impl RenderOnce for FrameworkName {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { framework, .. } = self;

        let mark = (framework.mark)();
        div()
            .look(Look::new().flex().min_w_0().items_center().gap_2())
            .child(mark)
            .child(div().look(Look::new().truncate()).child(framework.name))
    }
}

fn draw_framework_label(value: String) -> AnyElement {
    let found = FRAMEWORKS.iter().find(|framework| framework.value == value);
    let Some(framework) = found else {
        return value.into_any_element();
    };
    FrameworkName::new(framework).into_any_element()
}

pub struct Select35 {
    key: Key,
}

component!(Select35);
ndekoui_gpui::default_new!(Select35);

#[allow(dead_code)]
impl Select35 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select35 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Framework"))
            .child(
                Select::new()
                    .label_view(Callback::new(draw_framework_label))
                    .default_value("nextjs")
                    .child(
                        SelectTrigger::new()
                            .child(SelectValue::new().placeholder("Pick a framework")),
                    )
                    .child(
                        SelectContent::new().children(FRAMEWORKS.iter().map(|framework| {
                            SelectItem::new()
                                .key(framework.value)
                                .value(framework.value)
                                .label(framework.name)
                                .child(FrameworkName::new(framework))
                        })),
                    ),
            )
    }
}
