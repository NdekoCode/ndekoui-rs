use dioxus::prelude::*;
use ndekoui_dioxus::cn;

/// The classes of a label, which the field's label shares.
pub const LABEL_RECIPE: &str = "flex select-none items-center gap-2 text-[13px] font-medium leading-none text-foreground peer-disabled:cursor-not-allowed peer-disabled:opacity-50 peer-data-disabled:cursor-not-allowed peer-data-disabled:opacity-50 group-data-disabled:pointer-events-none group-data-disabled:opacity-50";

/// A `<label>` for a control: around a checkbox or a switch, or pointing at
/// one through `r#for`. It fades with a disabled control drawn just before
/// it, or inside a disabled field. Its other attributes reach the `<label>`
/// through `attributes`.
#[component]
pub fn Label(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[LABEL_RECIPE, &caller_classes]);

    rsx! {
        label {
            "data-slot": "label",
            class: classes,
            ..attributes,
            {children}
        }
    }
}
