use ndekoui_gpui::page;
use ndekoui_gpui::page::PageKey;
use ndekoui_gpui::script::Script;

fn walk_step_of(pressed: &PageKey) -> i64 {
    if pressed.is_letter("j") {
        return 1;
    }
    if pressed.is_letter("k") {
        return -1;
    }
    0
}

pub(super) fn follow_walk_script() -> Script {
    Script::run(|item| async move {
        let Ok([has_previous, has_next]) = item.recv::<[bool; 2]>().await else {
            return;
        };
        let _keys = page::page_keys(move |pressed| {
            let is_ignored = pressed.is_typing || pressed.is_in_menu || !pressed.is_bare();
            if is_ignored {
                return false;
            }
            let step = walk_step_of(pressed);
            let can_step = match step {
                1 => has_next,
                -1 => has_previous,
                _ => false,
            };
            if can_step {
                let _ = item.send(step);
            }
            can_step
        });
        let _ = item.recv::<bool>().await;
    })
}
