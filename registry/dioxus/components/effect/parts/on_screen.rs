use ndekoui_dioxus::visibility::use_document_visible;

use super::page::{Scene, use_scene_reading};

const WATCH: &str = r#"(element) => {
  let isInView = false;
  function follow(entries) {
    const latest = entries.at(-1);
    if (!latest) {
      return;
    }
    const isIntersecting = latest.isIntersecting;
    if (isIntersecting === isInView) {
      return;
    }
    isInView = isIntersecting;
    dioxus.send(isInView);
  }
  const observer = new IntersectionObserver(follow);
  observer.observe(element);
  return () => observer.disconnect();
}"#;

#[derive(Clone, Copy, PartialEq)]
pub struct OnScreen {
    pub scene: Scene,
    pub is_on_screen: bool,
}

pub fn use_on_screen() -> OnScreen {
    let body = WATCH.to_string();
    let (scene, is_in_view) = use_scene_reading::<bool>(Some(body));
    let is_tab_visible = use_document_visible();
    let reported = is_in_view();
    let in_view = reported.unwrap_or_default();
    let tab_visible = is_tab_visible();
    let is_on_screen = in_view && tab_visible;
    OnScreen {
        scene,
        is_on_screen,
    }
}
