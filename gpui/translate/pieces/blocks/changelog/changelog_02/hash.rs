use ndekoui_gpui::script::Script;

/// An app has no address: nothing is linked to.
fn follow_hash_script() -> Script {
    Script::run(|item| async move {
        let _ = item.send(String::new());
        let _ = item.recv::<()>().await;
    })
}

fn link_script() -> Script {
    Script::run(|item| async move {
        if let Ok(anchor) = item.recv::<String>().await {
            let _ = item.send(format!("#{anchor}"));
        }
    })
}
