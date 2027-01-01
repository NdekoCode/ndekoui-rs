use gpui::{
    AbsoluteLength, Bounds, ClickEvent, FocusHandle, KeyDownEvent, KeyUpEvent, MouseDownEvent,
    Pixels, Role,
};
use gpui_base::A11yDisabledExt;
use ndekoui_gpui::Orientation;
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    FocusEvents, Held, Place, PressEvents, Pressable, Roving, use_focus_events, use_focus_handle,
    use_held, use_place, use_roving,
};
use ndekoui_gpui::motion::{Transition, use_moving_value};
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::toggle_group::{is_pressed_in_group, toggle_group_values};

use crate::components::ui::toggle::{ToggleSize, ToggleVariant, toggle_variants};

const TRAVEL_SPRING: Transition = Transition::spring(0.3, 0.0);

const NO_TRAVEL: Transition = Transition::Instant;

fn tint_of(variant: ToggleVariant) -> Look {
    let ink = theme().foreground;
    let is_outline = variant == ToggleVariant::Outline;
    if is_outline {
        return Look::new()
            .bg(ink.opacity(0.05))
            .dark(move |look| look.bg(ink.opacity(0.09)));
    }
    Look::new().bg(ink.opacity(0.07))
}

fn travelling_item() -> Look {
    let clear = transparent_black();
    Look::new()
        .relative()
        .when_data("pressed", move |look| look.bg(clear))
        .dark(move |look| look.when_data("pressed", move |look| look.bg(clear)))
}

fn group(orientation: Orientation) -> Look {
    let look = Look::new()
        .relative()
        .flex()
        .w_fit()
        .items_center()
        .gap_0p5();
    if orientation == Orientation::Vertical {
        return look.flex_col();
    }
    look
}

fn travel_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return NO_TRAVEL;
    }
    TRAVEL_SPRING
}

#[derive(Clone)]
struct ToggleGroupScope {
    values: Held<Vec<String>>,
    roving: Roving,
    place: Place,
    disabled: bool,
    multiple: bool,
    variant: ToggleVariant,
    size: ToggleSize,
    travels: bool,
    /// The corners of the pressed item, which its plate takes.
    radius: CopyValue<AbsoluteLength>,
}

control! {
    ToggleGroup as "toggle-group" {
        props {
            variant: ToggleVariant = ToggleVariant::default(),
            size: ToggleSize = ToggleSize::default(),
            travel: bool = false,
            multiple: bool = false,
            default_value: Vec<String> = Vec::new(),
            disabled: bool = false,
            loop_focus: bool = true,
            orientation: Orientation = Orientation::default(),
        }
        options { value: Vec<String>, indicator_look: Look }
        events { on_value_change(Vec<String>) }
    }
}

/// The plate behind the pressed item. It is drawn before the items, so that it passes under all
/// their texts on its way.
struct TravellingIndicator {
    key: Key,
    to: Bounds<Pixels>,
    radius: AbsoluteLength,
    look: Look,
}

component!(TravellingIndicator);

impl RenderOnce for TravellingIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let should_reduce_motion = use_prefers_reduced_motion(cx);
        let travel = travel_of(should_reduce_motion);
        let Bounds { origin, size } = self.to;
        let left = use_moving_value(window, cx, origin.x.into(), &travel, 0.0);
        let top = use_moving_value(window, cx, origin.y.into(), &travel, 0.0);
        let width = use_moving_value(window, cx, size.width.into(), &travel, 0.0);
        let height = use_moving_value(window, cx, size.height.into(), &travel, 0.0);
        let place = Look::new()
            .absolute()
            .left(px(left as f32))
            .top(px(top as f32))
            .w(px(width as f32))
            .h(px(height as f32))
            .rounded(self.radius);
        div()
            .id("toggle-group-indicator")
            .look(cn([place, self.look]))
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_value = self.default_value;
        let values = use_held(
            window,
            cx,
            self.value,
            || default_value,
            self.on_value_change,
        );
        let travels = self.travel && !self.multiple;
        let scope = ToggleGroupScope {
            values,
            roving: use_roving(window, cx, self.orientation.into(), self.loop_focus),
            place: use_place(window, cx),
            disabled: self.disabled,
            multiple: self.multiple,
            variant: self.variant,
            size: self.size,
            travels,
            radius: use_hook(window, cx, || CopyValue::new(theme().radius_md.into())),
        };
        let has_pressed = !values.get().is_empty();
        let shows_plate = travels && has_pressed;
        let place = scope.place.in_row().filter(|_| shows_plate);
        let own_plate = self.indicator_look.unwrap_or_default();
        let plate = place.map(|to| TravellingIndicator {
            key: Key::here(),
            to,
            radius: *scope.radius.peek(),
            look: cn([tint_of(self.variant), own_plate]),
        });
        let is_vertical = self.orientation == Orientation::Vertical;
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Group);
        let row = attributes
            .draw(cn([group(self.orientation), self.look]))
            .data("orientation=vertical", is_vertical)
            .data("orientation=horizontal", !is_vertical)
            .data("multiple", self.multiple)
            .data("disabled", self.disabled)
            .when(travels, |row| row.child(scope.place.of_row()))
            .children(plate)
            .children(self.children);
        provide(scope, row)
    }
}

control! {
    ToggleGroupItem as "toggle-group-item" {
        props { disabled: bool = false }
        options { variant: ToggleVariant, size: ToggleSize }
        texts { value }
        events {
            on_pressed_change(bool),
            on_click(ClickEvent),
            on_mouse_down(MouseDownEvent),
            on_pointer_down(MouseDownEvent),
            on_key_down(KeyDownEvent),
            on_key_up(KeyUpEvent),
            on_focus(()),
            on_blur(()),
            on_mounted(FocusHandle),
        }
    }
}

fn press_item(group: &ToggleGroupScope, value: &str) -> bool {
    let values = group.values.peek();
    let is_pressed = !is_pressed_in_group(&values, value);
    let next = toggle_group_values(&values, value, is_pressed, group.multiple);
    group.values.change(next);
    is_pressed
}

impl RenderOnce for ToggleGroupItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let group = use_context::<ToggleGroupScope>(window, cx);
        let made_value = use_id(window, cx);
        let given = self.value.filter(|value| !value.is_empty());
        let value = given.unwrap_or_else(|| made_value.into());
        let is_disabled = group.disabled || self.disabled;
        let is_pressed = is_pressed_in_group(&group.values.get(), &value);
        let held_focus = use_focus_handle(window, cx);
        let is_stop = group
            .roving
            .join(window, &value, &held_focus, is_disabled, None);
        let focus = self.attributes.focus_of(window, cx, &held_focus, is_stop);
        let focus_events = FocusEvents {
            on_focus: self.on_focus,
            on_blur: self.on_blur,
            on_mounted: self.on_mounted,
        };
        use_focus_events(window, cx, &focus, focus_events);
        let events = PressEvents {
            on_mouse_down: self.on_mouse_down,
            on_pointer_down: self.on_pointer_down,
            on_key_down: self.on_key_down,
            on_key_up: self.on_key_up,
            ..PressEvents::default()
        };
        let variant = self.variant.unwrap_or(group.variant);
        let size = self.size.unwrap_or(group.size);
        let mut travelling = Look::new();
        if group.travels {
            travelling = travelling_item();
        }
        let mut look = cn([toggle_variants(variant, size), travelling, self.look]);
        let corner = look.style().corner_radii.top_left;
        if let Some(corner) = corner.filter(|_| is_pressed) {
            group.radius.set(corner);
        }
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::Button);
        let element = attributes
            .draw(look)
            .aria_toggled(is_pressed.into())
            .data("pressed", is_pressed);
        let element = events.unless(is_disabled).hear(element);
        let pressable = Pressable {
            focus,
            is_disabled,
            is_focusable_when_disabled: false,
        };
        let is_measured = group.travels && is_pressed;
        let place = is_measured.then(|| group.place.of_item());
        let on_click = self.on_click;
        let on_pressed_change = self.on_pressed_change;
        let roving = group.roving;
        let own_value = value.clone();
        pressable
            .press(element, window, move |event, window, cx| {
                control::handle(window, cx, || {
                    if let Some(on_click) = &on_click {
                        on_click.call(event.clone());
                    }
                    let is_pressed = press_item(&group, &value);
                    if let Some(on_pressed_change) = &on_pressed_change {
                        on_pressed_change.call(is_pressed);
                    }
                });
            })
            .on_key_down(move |event, window, cx| {
                roving.press(event, &own_value, window, cx);
            })
            .children(place)
            .children(self.children)
            .a11y_disabled(is_disabled)
    }
}
