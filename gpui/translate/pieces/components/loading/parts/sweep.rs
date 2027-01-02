use gpui::px;
use ndekoui_gpui::frames::use_box;
use ndekoui_gpui::time::now_ms;

#[derive(Clone, Copy)]
struct SweepContext(Signal<SweepLight>);

const BAND_WIDTH_PX: f64 = 280.0;

const SPEED_PX_PER_MS: f64 = 0.7;

/// The part of a turn the band takes to cross the window. It waits for the rest.
const PASS_SHARE: f64 = 0.72;

/// Every band of the window is at the same place at the same time: one light passes over all.
impl RenderOnce for SweepBand {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let block = use_box(window, cx);
        window.request_animation_frame();
        let width = f64::from(window.viewport_size().width);
        let travel = width + BAND_WIDTH_PX;
        let turn_ms = travel / SPEED_PX_PER_MS / PASS_SHARE;
        let turn = (now_ms() / turn_ms).fract();
        let share = (turn / PASS_SHARE).min(1.0);
        let block_left = block.get().map_or(0.0, |place| f64::from(place.left()));
        let left = share * travel - BAND_WIDTH_PX - block_left;
        div()
            .absolute()
            .inset(px(0.0))
            .child(block.probe())
            .child(div().look(band_look()).left(px(left as f32)))
    }
}

impl RenderOnce for SweepScope {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_still = use_prefers_reduced_motion(window, cx)();
        let is_sweeping = self.is_active && !is_still;
        let next = light_of(is_sweeping);
        let light = use_signal(window, cx, || next);
        let has_changed = *light.peek() != next;
        if has_changed {
            light.set(next);
        }
        provide(SweepContext(light), Roots::from(self.children))
    }
}
