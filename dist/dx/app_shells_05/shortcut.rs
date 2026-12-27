use dioxus::document::Eval;
use dioxus::prelude::*;

const FOLLOW: &str = r#"
const follow = (event) => {
  const isKey = event.key.toLowerCase() === "k";
  const hasCommand = event.metaKey || event.ctrlKey;
  const isWanted = isKey && hasCommand;
  if (!isWanted) {
    return;
  }
  event.preventDefault();
  dioxus.send(true);
};
document.addEventListener("keydown", follow);
await dioxus.recv();
document.removeEventListener("keydown", follow);
"#;

async fn listen(mut running: Eval, on_press: Callback<()>) {
    while running.recv::<bool>().await.is_ok() {
        on_press.call(());
    }
}

fn stop(script: CopyValue<Option<Eval>>) {
    let Ok(running) = script.try_peek() else {
        return;
    };
    let Some(running) = *running else {
        return;
    };
    let _ = running.send(true);
}

pub fn use_search_shortcut(on_press: Callback<()>) {
    let mut script = use_hook(|| CopyValue::new(None::<Eval>));
    use_effect(move || {
        let running = document::eval(FOLLOW);
        script.set(Some(running));
        spawn(listen(running, on_press));
    });
    use_drop(move || stop(script));
}
