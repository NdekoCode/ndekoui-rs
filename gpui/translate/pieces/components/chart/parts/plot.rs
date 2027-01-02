use ndekoui_gpui::state::provide;

use super::morph_path::PathView;

/// Each path of the layer is a drawing of its own, over the whole layer.
impl RenderOnce for PathLayer {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let view = PathView {
            width: VIEW_WIDTH,
            height: self.height,
        };
        let layer = Look::new().absolute().inset_0().size_full();
        let look = cn([layer, self.look.unwrap_or_default()]);
        provide(view, div().look(look).children(self.children))
    }
}
