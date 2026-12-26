pub mod data;
pub mod work_split;

use leptos::prelude::*;

use self::work_split::WorkSplit;

#[component]
pub fn AiProduct05() -> impl IntoView {
    view! { <WorkSplit /> }
}
