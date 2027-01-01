use gpui::{point, px};
use ndekoui_gpui::page;
use ndekoui_gpui::script::Script;

fn drop_target_at_script() -> Script {
    Script::run(|item| async move {
        let Ok((x, y)) = item.recv::<(f64, f64)>().await else {
            return;
        };
        let point = point(px(x as f32), px(y as f32));
        let agents = page::places_of("[data-drop-agent]");
        let hit = agents
            .into_iter()
            .find(|agent| agent.place.contains(&point));
        let _ = item.send(hit.map(|agent| agent.value));
    })
}
