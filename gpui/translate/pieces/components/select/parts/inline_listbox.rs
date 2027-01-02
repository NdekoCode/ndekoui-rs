use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

fn option_at_script(_: &str, x: &str, y: &str) -> Script {
    let point = page::point_of(x, y);
    Script::run(move |item| async move {
        let options = page::places_of("[data-option]");
        let hit = options
            .into_iter()
            .find(|option| option.place.contains(&point));
        let _ = item.send(hit.map(|option| option.value));
    })
}
