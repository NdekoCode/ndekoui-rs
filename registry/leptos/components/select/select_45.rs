use leptos::prelude::*;
use ndekoui_leptos::icons::{
    BlocksIcon, BrainIcon, CpuIcon, DatabaseIcon, GlobeIcon, Icon, IconProps, LayoutIcon,
    LineChartIcon, NetworkIcon, SearchIcon, ServerIcon,
};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};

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

const COUNT_CLASS: &str = "keycap-3d text-muted-foreground ms-auto inline-flex h-5 shrink-0 items-center rounded-[5px] px-1.5 text-[11px] font-medium tabular-nums";

/// The label the trigger shows for one row's value.
fn service_item_label(row: &Service) -> ItemLabel {
    ItemLabel::new(row.value, row.label)
}

/// The labels the trigger shows for the values of `SERVICES`.
fn services_item_labels() -> Vec<ItemLabel> {
    SERVICES.iter().map(service_item_label).collect()
}

/// The row that holds `value`.
fn service_of(value: &str) -> Option<&'static Service> {
    SERVICES.iter().find(|service| service.value == value)
}

/// `count` with its thousands grouped, as `Intl.NumberFormat('en-US')`.
fn count_text(count: i32) -> String {
    let value = f64::from(count);
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(value)
}

fn service_name(service: &'static Service) -> impl IntoView + use<> {
    let glyph = (service.icon)(
        IconProps::builder()
            .class("text-muted-foreground size-4 shrink-0")
            .build(),
    );
    let text = service.label;
    view! {
        <span class="flex min-w-0 items-center gap-2">
            {glyph}
            <span class="truncate">{text}</span>
        </span>
    }
}

/// The chosen service's name, or the prompt while none is chosen.
fn selected_service_of(values: Vec<String>) -> AnyView {
    let first = values.first();
    let found = first.and_then(|value| service_of(value));
    let Some(service) = found else {
        return "Pick a service category".into_any();
    };
    service_name(service).into_any()
}

fn draw_service(item: ItemLabel) -> AnyView {
    let found = service_of(&item.value);
    let Some(service) = found else {
        return ().into_any();
    };
    let value = item.value;
    let count = count_text(service.count);
    view! {
        <ComboboxItem value=value>
            {service_name(service)}
            <span class=COUNT_CLASS>{count.clone()}</span>
        </ComboboxItem>
    }
    .into_any()
}

/// A searchable select whose options show an icon and a count, and
/// whose trigger shows the chosen option's icon.
#[component]
pub fn Select45() -> impl IntoView {
    let items = services_item_labels();
    let each = Callback::new(draw_service);
    let chosen = Callback::new(selected_service_of);
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel>"Service category"</FieldLabel>
            <Combobox items=items>
                <ComboboxSelectTrigger>
                    <ComboboxValue children=chosen />
                </ComboboxSelectTrigger>
                <ComboboxContent class="flex flex-col p-0">
                    <div
                        class="hairline-b border-border flex h-10 shrink-0 items-center gap-2 px-3"
                    >
                        <SearchIcon class="text-muted-foreground size-4 shrink-0" />
                        <ComboboxInput
                            attr:aria-label="Search services"
                            attr:placeholder="Search services"
                            class="h-full px-0"
                        />
                    </div>
                    <ComboboxEmpty>"No service matches your search."</ComboboxEmpty>
                    <ComboboxList class="max-h-72 overflow-y-auto p-1 empty:hidden" each=each />
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
