pub mod data;
pub mod work_split;

use dioxus::prelude::*;

use self::work_split::WorkSplit;

/// One bar that shows how a week splits between busywork and judgment: the
/// caption lights word by word and the blocks flip one after another while two
/// percentages tick across, on its own when it enters the screen or following a
/// progress value.
#[component]
pub fn AiProduct05() -> Element {
    rsx! {
        WorkSplit {
        }
    }
}
