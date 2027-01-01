use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

/// Tells where the slider starts and how wide it is.
fn capture_pointer_script(mark: &str, _: i32) -> Script {
    let place = page::place_of(&format!("ndekoui-scrubber={mark}"));
    Script::run(|item| async move {
        let Some(place) = place else {
            return;
        };
        let left = f64::from(place.left());
        let width = f64::from(place.size.width);
        let _ = item.send(vec![left, width]);
    })
}
