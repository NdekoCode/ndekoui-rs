use ndekoui_gpui::paint;
use ndekoui_gpui::state::{Signal, spawn, use_context, use_reactive_effect, use_signal};

/// The view box of the layer around a path.
#[derive(Clone, Copy, PartialEq)]
pub struct PathView {
    pub width: f64,
    pub height: f64,
}

impl RenderOnce for MorphPath {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_context::<PathView>(window, cx);
        let should_reduce_motion = use_prefers_reduced_motion(window, cx)();
        let first = self.d.clone();
        let shown = use_signal(window, cx, move || first);
        let running = use_signal(window, cx, || None::<Task>);
        let is_at_once = self.is_instant || should_reduce_motion;
        let deps = (self.d, is_at_once);
        use_reactive_effect(window, cx, deps, move |(d, is_at_once)| {
            let current = shown.peek().clone();
            if current == d {
                return;
            }
            let earlier = running.take();
            if let Some(earlier) = earlier {
                earlier.cancel();
            }
            if is_at_once {
                shown.set(d);
                return;
            }
            let task = spawn(glide(shown, current, d));
            running.set(Some(task));
        });
        let look = cn([self.look.unwrap_or_default(), self.style.unwrap_or_default()]);
        let line = paint::path(&shown())
            .look(look)
            .attribute("vector-effect", "non-scaling-stroke");
        let place = Look::new().absolute().inset_0().size_full();
        paint::vector(view.width as f32, view.height as f32)
            .stretched()
            .look(place)
            .shape(line)
    }
}
