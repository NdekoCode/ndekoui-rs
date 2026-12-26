pub mod data;
pub mod work_split;

use dioxus::prelude::*;

use self::work_split::WorkSplit;

#[component]
pub fn AiProduct05() -> Element {
    rsx! {
        WorkSplit {
        }
    }
}
