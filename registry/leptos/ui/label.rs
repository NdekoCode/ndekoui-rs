use leptos::prelude::*;
use ndekoui_leptos::cn;

/// The classes of a label, which the field's label shares.
pub const LABEL_RECIPE: &str = "flex select-none items-center gap-2 text-[13px] font-medium leading-none text-foreground peer-disabled:cursor-not-allowed peer-disabled:opacity-50 peer-data-disabled:cursor-not-allowed peer-data-disabled:opacity-50 group-data-disabled:pointer-events-none group-data-disabled:opacity-50";

/// A `<label>` for a control: around a checkbox or a switch, or pointing at
/// one through `attr:r#for`. It fades with a disabled control drawn just
/// before it, or inside a disabled field. Its other attributes reach the
/// `<label>` through `attr:`.
#[component]
pub fn Label(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[LABEL_RECIPE, &caller_classes])
    });

    view! {
        <label data-slot="label" class=classes>
            {children.map(|children| children())}
        </label>
    }
}
