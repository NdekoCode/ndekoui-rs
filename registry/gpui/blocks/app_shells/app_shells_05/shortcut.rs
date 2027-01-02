use ndekoui_gpui::page;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::script::Script;

async fn listen(running: Script, on_press: Callback<()>) {
    while running.recv::<bool>().await.is_ok() {
        on_press.call(());
    }
}

fn stop(script: CopyValue<Option<Script>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

#[track_caller]
pub fn use_search_shortcut(window: &mut Window, cx: &mut App, on_press: Callback<()>) {
    let script = use_hook(window, cx, || CopyValue::new(None::<Script>));
    use_effect(window, cx, {
        let script = script.clone();
        move || {
            let running = follow_script();
            script.set(Some(running));
            spawn(listen(running, on_press.clone()));
        }
    });
    use_drop(window, cx, move || stop(script));
}

pub(super) fn follow_script() -> Script {
    Script::run(|item| async move {
        let _keys = page::page_keys(move |pressed| {
            let is_wanted = pressed.has_command() && pressed.is_letter("k");
            if is_wanted {
                let _ = item.send(true);
            }
            is_wanted
        });
        let _ = item.recv::<bool>().await;
    })
}
