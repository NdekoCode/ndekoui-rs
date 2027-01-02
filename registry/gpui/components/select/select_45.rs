use gpui::Empty;
use ndekoui_gpui::icons::{
    BlocksIcon, BrainIcon, CpuIcon, DatabaseIcon, GlobeIcon, Icon, LayoutIcon, LineChartIcon,
    NetworkIcon, SearchIcon, ServerIcon,
};
use ndekoui_gpui::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_gpui::prelude::*;

use crate::components::ui::combobox::{
    Combobox, ComboboxContent, ComboboxEmpty, ComboboxInput, ComboboxItem, ComboboxList,
    ComboboxSelectTrigger, ComboboxValue, ItemLabel,
};
use crate::components::ui::field::{Field, FieldLabel};

struct Service {
    value: &'static str,
    label: &'static str,
    icon: Icon,
    count: i32,
}

const SERVICES: &[Service] = &[
    Service {
        value: "analytics",
        label: "Analytics platform",
        icon: LineChartIcon,
        count: 2451,
    },
    Service {
        value: "ai",
        label: "AI services",
        icon: BrainIcon,
        count: 1832,
    },
    Service {
        value: "databases",
        label: "Database systems",
        icon: DatabaseIcon,
        count: 1654,
    },
    Service {
        value: "compute",
        label: "Compute resources",
        icon: CpuIcon,
        count: 943,
    },
    Service {
        value: "network",
        label: "Network services",
        icon: NetworkIcon,
        count: 832,
    },
    Service {
        value: "web",
        label: "Web services",
        icon: GlobeIcon,
        count: 654,
    },
    Service {
        value: "monitoring",
        label: "Monitoring tools",
        icon: SearchIcon,
        count: 432,
    },
    Service {
        value: "servers",
        label: "Server management",
        icon: ServerIcon,
        count: 321,
    },
    Service {
        value: "infrastructure",
        label: "Infrastructure",
        icon: BlocksIcon,
        count: 234,
    },
    Service {
        value: "frontend",
        label: "Frontend services",
        icon: LayoutIcon,
        count: 123,
    },
];

fn count_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .ml_auto()
        .flex()
        .h_5()
        .flex_shrink_0()
        .items_center()
        .rounded(px(5.0))
        .px_1p5()
        .text_size(px(11.0))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
}

fn service_item_label(row: &Service) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

fn services_item_labels() -> Vec<ItemLabel> {
    SERVICES.iter().map(service_item_label).collect()
}

fn service_of(value: &str) -> Option<&'static Service> {
    SERVICES.iter().find(|service| service.value == value)
}

fn count_text(count: i32) -> String {
    let value = f64::from(count);
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn service_name(service: &Service) -> AnyElement {
    let glyph = (service.icon)
        .draw()
        .look(
            Look::new()
                .text_color(theme().muted_foreground)
                .size_4()
                .flex_shrink_0(),
        )
        .into_any_element();
    div()
        .look(Look::new().flex().min_w_0().items_center().gap_2())
        .child(glyph)
        .child(div().look(Look::new().truncate()).child(service.label))
        .into_any_element()
}

fn selected_service_of(values: Vec<String>) -> AnyElement {
    let first = values.first();
    let found = first.and_then(|value| service_of(value));
    let Some(service) = found else {
        return "Pick a service category".into_any_element();
    };
    service_name(service)
}

fn draw_service(item: ItemLabel) -> AnyElement {
    let found = service_of(&item.value);
    let Some(service) = found else {
        return Empty.into_any_element();
    };
    let count = count_text(service.count);
    ComboboxItem::new()
        .key(item.value.clone())
        .value(item.value.clone())
        .child(service_name(service))
        .child(div().look(count_look()).child(count))
        .into_any_element()
}

pub struct Select45 {
    key: Key,
}

component!(Select45);
ndekoui_gpui::default_new!(Select45);

#[allow(dead_code)]
impl Select45 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Select45 {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = services_item_labels();
        Field::new()
            .look(Look::new().w_full().max_w_80())
            .child(FieldLabel::new().child("Service category"))
            .child(
                Combobox::new()
                    .items(items)
                    .child(
                        ComboboxSelectTrigger::new()
                            .child(ComboboxValue::new().render(selected_service_of)),
                    )
                    .child(
                        ComboboxContent::new()
                            .look(Look::new().flex().flex_col().p_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .hairline_b()
                                            .border_color(theme().border)
                                            .flex()
                                            .h_10()
                                            .flex_shrink_0()
                                            .items_center()
                                            .gap_2()
                                            .px_3(),
                                    )
                                    .child(
                                        SearchIcon::new().look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .size_4()
                                                .flex_shrink_0(),
                                        ),
                                    )
                                    .child(
                                        ComboboxInput::new()
                                            .look(Look::new().h_full().px_0())
                                            .aria_label("Search services")
                                            .placeholder("Search services"),
                                    ),
                            )
                            .child(ComboboxEmpty::new().child("No service matches your search."))
                            .child(
                                ComboboxList::new()
                                    .look(
                                        Look::new()
                                            .max_h_72()
                                            .overflow_y_scroll()
                                            .p_1()
                                            .empty(|look| look.hidden()),
                                    )
                                    .each(Callback::new(draw_service)),
                            ),
                    ),
            )
    }
}
