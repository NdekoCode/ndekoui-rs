use gpui::BoxShadow;
use ndekoui_gpui::control;
use ndekoui_gpui::prelude::*;

const HAS_ACTION: &str = "slot=card-action";

fn card() -> Look {
    let theme = theme();
    let shade = BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0));
    Look::new()
        .flex()
        .flex_col()
        .gap_5()
        .rounded(theme.radius_xl)
        .bg(theme.card)
        .py_5()
        .text_color(theme.card_foreground)
        .shadow_css(&[shade])
        .ring(theme.hairline, theme.border)
}

fn card_header() -> Look {
    Look::new()
        .grid()
        .grid_rows_min_content(2)
        .items_start()
        .gap_1()
        .px_5()
        .has_data(HAS_ACTION, |look| {
            look.grid_columns(&[Track::Fr(1.0), Track::Auto])
        })
}

fn card_title() -> Look {
    Look::new()
        .text_size(rems(0.875))
        .line_height(relative(1.375))
        .font_weight(FontWeight::MEDIUM)
}

fn card_description() -> Look {
    Look::new()
        .text_size(px(13.0))
        .line_height(relative(1.5))
        .text_color(theme().muted_foreground)
}

fn card_action() -> Look {
    Look::new()
        .col_start(2)
        .row_start(1)
        .row_span(2)
        .self_start()
        .flex()
        .justify_end()
}

fn card_content() -> Look {
    Look::new().px_5()
}

fn card_footer() -> Look {
    Look::new().flex().items_center().gap_2().px_5()
}

macro_rules! card_parts {
    ($($name:ident as $slot:literal from $own:ident;)*) => {
        $(
            control! {
                $name as $slot {}
            }

            impl RenderOnce for $name {
                fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
                    let look = cn([$own(), self.look]);
                    self.attributes.draw(look).children(self.children)
                }
            }
        )*
    };
}

card_parts! {
    Card as "card" from card;
    CardHeader as "card-header" from card_header;
    CardTitle as "card-title" from card_title;
    CardDescription as "card-description" from card_description;
    CardAction as "card-action" from card_action;
    CardContent as "card-content" from card_content;
    CardFooter as "card-footer" from card_footer;
}
