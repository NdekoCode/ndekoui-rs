use super::data::{PAGE_HEIGHT, PAGE_WIDTH, first_shapes};

pub const SMALLEST: f64 = 8.0;

const DRAG_SLACK_PX: f64 = 3.0;

const SNAP_PX: f64 = 5.0;

const HISTORY: usize = 100;

const ZOOMS: [f64; 9] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 3.0, 4.0];

const DUPLICATE_BY: f64 = 16.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Rectangle,
    Ellipse,
    Triangle,
    Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Draw(Kind),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    TopStart,
    TopEnd,
    BottomStart,
    BottomEnd,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    X,
    Y,
    Width,
    Height,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Left,
    Middle,
    Right,
    Top,
    Centre,
    Bottom,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub id: u32,
    pub kind: Kind,
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub paint: usize,
    pub opacity: f64,
    pub radius: f64,
    pub text: String,
    pub is_hidden: bool,
    pub is_locked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Grip {
    Move,
    Resize(u32, Corner),
    Draw(u32),
}

#[derive(Clone, Debug, PartialEq)]
struct Drag {
    grip: Grip,
    from_x: f64,
    from_y: f64,
    before: Vec<Shape>,
    is_moving: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Guides {
    pub x: Option<f64>,
    pub y: Option<f64>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Studio {
    pub shapes: Vec<Shape>,
    pub selected: Vec<u32>,
    pub tool: Tool,
    pub zoom: f64,
    pub is_fitted: bool,
    pub guides: Guides,
    pub are_layers_open: bool,
    pub is_panel_open: bool,
    pub message: String,
    drag: Option<Drag>,
    past: Vec<Vec<Shape>>,
    future: Vec<Vec<Shape>>,
    last_change: Option<&'static str>,
    next_id: u32,
}

pub const CORNERS: [Corner; 4] = [
    Corner::TopStart,
    Corner::TopEnd,
    Corner::BottomStart,
    Corner::BottomEnd,
];

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Rectangle => "Rectangle",
            Kind::Ellipse => "Ellipse",
            Kind::Triangle => "Triangle",
            Kind::Text => "Text",
        }
    }

    fn usual_size(self) -> (f64, f64) {
        match self {
            Kind::Text => (200.0, 32.0),
            _ => (120.0, 120.0),
        }
    }
}

impl Field {
    pub fn name(self) -> &'static str {
        match self {
            Field::X => "X",
            Field::Y => "Y",
            Field::Width => "Width",
            Field::Height => "Height",
        }
    }
}

impl Corner {
    pub fn place(self, shape: &Shape) -> (f64, f64) {
        let right = shape.x + shape.width;
        let bottom = shape.y + shape.height;
        match self {
            Corner::TopStart => (shape.x, shape.y),
            Corner::TopEnd => (right, shape.y),
            Corner::BottomStart => (shape.x, bottom),
            Corner::BottomEnd => (right, bottom),
        }
    }

    pub fn cursor(self) -> &'static str {
        match self {
            Corner::TopStart | Corner::BottomEnd => "cursor-nwse-resize",
            Corner::TopEnd | Corner::BottomStart => "cursor-nesw-resize",
        }
    }

    fn moves_left(self) -> bool {
        matches!(self, Corner::TopStart | Corner::BottomStart)
    }

    fn moves_top(self) -> bool {
        matches!(self, Corner::TopStart | Corner::TopEnd)
    }
}

impl Shape {
    pub fn points(&self) -> String {
        let middle = self.x + self.width / 2.0;
        let right = self.x + self.width;
        let bottom = self.y + self.height;
        format!("{middle},{} {right},{bottom} {},{bottom}", self.y, self.x)
    }

    pub fn field(&self, field: Field) -> f64 {
        match field {
            Field::X => self.x,
            Field::Y => self.y,
            Field::Width => self.width,
            Field::Height => self.height,
        }
    }

    fn set_field(&mut self, field: Field, value: f64) {
        match field {
            Field::X => self.x = value,
            Field::Y => self.y = value,
            Field::Width => self.width = value.max(1.0),
            Field::Height => self.height = value.max(1.0),
        }
    }

    fn align(&mut self, edge: Edge) {
        match edge {
            Edge::Left => self.x = 0.0,
            Edge::Middle => self.x = (PAGE_WIDTH - self.width) / 2.0,
            Edge::Right => self.x = PAGE_WIDTH - self.width,
            Edge::Top => self.y = 0.0,
            Edge::Centre => self.y = (PAGE_HEIGHT - self.height) / 2.0,
            Edge::Bottom => self.y = PAGE_HEIGHT - self.height,
        }
    }

    fn stretch(&mut self, corner: Corner, across: f64, down: f64) {
        if corner.moves_left() {
            let moved = across.min(self.width - SMALLEST);
            self.x += moved;
            self.width -= moved;
        } else {
            self.width = (self.width + across).max(SMALLEST);
        }
        if corner.moves_top() {
            let moved = down.min(self.height - SMALLEST);
            self.y += moved;
            self.height -= moved;
        } else {
            self.height = (self.height + down).max(SMALLEST);
        }
        self.round();
    }

    fn round(&mut self) {
        self.x = self.x.round();
        self.y = self.y.round();
        self.width = self.width.round();
        self.height = self.height.round();
    }

    fn lines_across(&self) -> [f64; 3] {
        [self.x, self.x + self.width / 2.0, self.x + self.width]
    }

    fn lines_down(&self) -> [f64; 3] {
        [self.y, self.y + self.height / 2.0, self.y + self.height]
    }
}

fn nearest_line(own: &[f64], others: &[f64], reach: f64) -> Option<(f64, f64)> {
    let mut best: Option<(f64, f64)> = None;
    for line in own {
        for other in others {
            let gap = other - line;
            let closest = best.map_or(reach, |(gap, _)| gap.abs());
            if gap.abs() < closest {
                best = Some((gap, *other));
            }
        }
    }
    best
}

pub fn first_studio() -> Studio {
    Studio {
        shapes: first_shapes(),
        selected: vec![2],
        tool: Tool::Select,
        zoom: 1.0,
        is_fitted: true,
        guides: Guides::default(),
        are_layers_open: false,
        is_panel_open: false,
        message: String::new(),
        drag: None,
        past: Vec::new(),
        future: Vec::new(),
        last_change: None,
        next_id: 20,
    }
}

impl Studio {
    pub fn shape(&self, id: u32) -> Option<&Shape> {
        self.shapes.iter().find(|shape| shape.id == id)
    }

    fn shape_mut(&mut self, id: u32) -> Option<&mut Shape> {
        self.shapes.iter_mut().find(|shape| shape.id == id)
    }

    pub fn only_selected(&self) -> Option<&Shape> {
        let [id] = self.selected[..] else {
            return None;
        };
        self.shape(id)
    }

    pub fn is_selected(&self, id: u32) -> bool {
        self.selected.contains(&id)
    }

    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    fn remember(&mut self, before: Vec<Shape>) {
        self.past.push(before);
        self.future.clear();
        let is_full = self.past.len() > HISTORY;
        if is_full {
            self.past.remove(0);
        }
    }

    fn record(&mut self) {
        self.last_change = None;
        self.remember(self.shapes.clone());
    }

    fn record_once(&mut self, change: &'static str) {
        let is_same = self.last_change == Some(change);
        if is_same {
            return;
        }
        self.record();
        self.last_change = Some(change);
    }

    fn keep_known_selection(&mut self) {
        let shapes = &self.shapes;
        self.selected
            .retain(|id| shapes.iter().any(|shape| shape.id == *id));
        self.last_change = None;
    }

    pub fn undo(&mut self) {
        self.cancel_drag();
        let Some(before) = self.past.pop() else {
            return;
        };
        let after = std::mem::replace(&mut self.shapes, before);
        self.future.push(after);
        self.keep_known_selection();
        self.message = "Undone".to_string();
    }

    pub fn redo(&mut self) {
        self.cancel_drag();
        let Some(after) = self.future.pop() else {
            return;
        };
        let before = std::mem::replace(&mut self.shapes, after);
        self.past.push(before);
        self.keep_known_selection();
        self.message = "Redone".to_string();
    }

    pub fn select(&mut self, id: u32, adds: bool) {
        self.last_change = None;
        self.tool = Tool::Select;
        if !adds {
            self.selected = vec![id];
            return;
        }
        if self.is_selected(id) {
            self.selected.retain(|other| *other != id);
            return;
        }
        self.selected.push(id);
    }

    pub fn clear_selection(&mut self) {
        self.last_change = None;
        self.selected.clear();
    }

    pub fn select_all(&mut self) {
        let shapes = self.shapes.iter();
        let free = shapes.filter(|shape| !shape.is_locked && !shape.is_hidden);
        self.selected = free.map(|shape| shape.id).collect();
        self.last_change = None;
    }

    fn new_shape(&mut self, kind: Kind, x: f64, y: f64, width: f64, height: f64) -> u32 {
        self.next_id += 1;
        let id = self.next_id;
        let same = self.shapes.iter().filter(|shape| shape.kind == kind);
        let number = same.count() + 1;
        let mut text = String::new();
        let mut paint = 3;
        if kind == Kind::Text {
            text = "Your words".to_string();
            paint = 0;
        }
        self.shapes.push(Shape {
            id,
            kind,
            name: format!("{} {number}", kind.name()),
            x,
            y,
            width,
            height,
            paint,
            opacity: 100.0,
            radius: 0.0,
            text,
            is_hidden: false,
            is_locked: false,
        });
        self.selected = vec![id];
        self.message = format!("{} added", kind.name());
        id
    }

    pub fn place_in_centre(&mut self) {
        let Tool::Draw(kind) = self.tool else {
            return;
        };
        let (width, height) = kind.usual_size();
        self.record();
        let x = (PAGE_WIDTH - width) / 2.0;
        let y = (PAGE_HEIGHT - height) / 2.0;
        self.new_shape(kind, x, y, width, height);
        self.tool = Tool::Select;
    }

    fn start_drag(&mut self, grip: Grip, x: f64, y: f64, before: Vec<Shape>) {
        self.drag = Some(Drag {
            grip,
            from_x: x,
            from_y: y,
            before,
            is_moving: false,
        });
    }

    pub fn press_shape(&mut self, id: u32, adds: bool, x: f64, y: f64) {
        let is_kept = self.is_selected(id) && !adds;
        if !is_kept {
            self.select(id, adds);
        }
        if self.is_selected(id) {
            self.start_drag(Grip::Move, x, y, self.shapes.clone());
        }
    }

    pub fn press_corner(&mut self, id: u32, corner: Corner, x: f64, y: f64) {
        self.start_drag(Grip::Resize(id, corner), x, y, self.shapes.clone());
    }

    pub fn press_page(&mut self, page_x: f64, page_y: f64, x: f64, y: f64) {
        let Tool::Draw(kind) = self.tool else {
            self.clear_selection();
            return;
        };
        let before = self.shapes.clone();
        let left = page_x.round();
        let top = page_y.round();
        let id = self.new_shape(kind, left, top, SMALLEST, SMALLEST);
        self.start_drag(Grip::Draw(id), x, y, before);
    }

    pub fn drag_to(&mut self, x: f64, y: f64) {
        let zoom = self.zoom;
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        let across = x - drag.from_x;
        let down = y - drag.from_y;
        let has_left = across.hypot(down) > DRAG_SLACK_PX;
        drag.is_moving = drag.is_moving || has_left;
        if !drag.is_moving {
            return;
        }
        let across = across / zoom;
        let down = down / zoom;
        match drag.grip {
            Grip::Move => self.move_from_start(across, down),
            Grip::Resize(id, corner) => self.stretch_from_start(id, corner, across, down),
            Grip::Draw(id) => {
                if let Some(shape) = self.shape_mut(id) {
                    shape.width = across.max(SMALLEST).round();
                    shape.height = down.max(SMALLEST).round();
                }
            }
        }
    }

    fn stretch_from_start(&mut self, id: u32, corner: Corner, across: f64, down: f64) {
        let drag = self.drag.as_ref();
        let origin = drag.and_then(|drag| drag.before.iter().find(|shape| shape.id == id));
        let Some(mut shape) = origin.cloned() else {
            return;
        };
        shape.stretch(corner, across, down);
        if let Some(kept) = self.shape_mut(id) {
            *kept = shape;
        }
    }

    fn move_from_start(&mut self, across: f64, down: f64) {
        let Some(drag) = self.drag.as_ref() else {
            return;
        };
        let mut moved = drag.before.clone();
        for shape in &mut moved {
            if self.selected.contains(&shape.id) && !shape.is_locked {
                shape.x += across;
                shape.y += down;
                shape.round();
            }
        }
        self.shapes = moved;
        self.snap();
    }

    fn snap(&mut self) {
        self.guides = Guides::default();
        let Some(own) = self.only_selected().cloned() else {
            return;
        };
        let mut across = vec![0.0, PAGE_WIDTH / 2.0, PAGE_WIDTH];
        let mut down = vec![0.0, PAGE_HEIGHT / 2.0, PAGE_HEIGHT];
        for shape in &self.shapes {
            let is_other = shape.id != own.id && !shape.is_hidden;
            if is_other {
                across.extend(shape.lines_across());
                down.extend(shape.lines_down());
            }
        }
        let reach = SNAP_PX / self.zoom;
        let near_x = nearest_line(&own.lines_across(), &across, reach);
        let near_y = nearest_line(&own.lines_down(), &down, reach);
        if let Some(shape) = self.shape_mut(own.id) {
            shape.x += near_x.map_or(0.0, |(gap, _)| gap);
            shape.y += near_y.map_or(0.0, |(gap, _)| gap);
        }
        self.guides = Guides {
            x: near_x.map(|(_, line)| line),
            y: near_y.map(|(_, line)| line),
        };
    }

    pub fn release(&mut self) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        self.guides = Guides::default();
        if let Grip::Draw(id) = drag.grip {
            self.tool = Tool::Select;
            self.finish_drawing(id, drag.is_moving);
        }
        let has_changed = self.shapes != drag.before;
        if has_changed {
            self.last_change = None;
            self.remember(drag.before);
        }
    }

    fn finish_drawing(&mut self, id: u32, was_dragged: bool) {
        if was_dragged {
            return;
        }
        if let Some(shape) = self.shape_mut(id) {
            let (width, height) = shape.kind.usual_size();
            shape.width = width;
            shape.height = height;
        }
    }

    pub fn cancel_drag(&mut self) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        self.guides = Guides::default();
        self.shapes = drag.before;
        self.keep_known_selection();
    }

    pub fn step_back(&mut self) {
        if self.drag.is_some() {
            self.cancel_drag();
            return;
        }
        if self.tool != Tool::Select {
            self.tool = Tool::Select;
            return;
        }
        self.clear_selection();
    }

    fn change_selected(&mut self, tag: Option<&'static str>, change: impl Fn(&mut Shape)) {
        let selected = self.selected.clone();
        let is_free = |shape: &Shape| selected.contains(&shape.id) && !shape.is_locked;
        let has_any = self.shapes.iter().any(is_free);
        if !has_any {
            return;
        }
        match tag {
            Some(tag) => self.record_once(tag),
            None => self.record(),
        }
        for shape in &mut self.shapes {
            if is_free(shape) {
                change(shape);
            }
        }
    }

    pub fn nudge(&mut self, across: f64, down: f64) {
        self.change_selected(Some("nudge"), |shape| {
            shape.x += across;
            shape.y += down;
        });
    }

    pub fn set_field(&mut self, field: Field, value: f64) {
        self.change_selected(Some(field.name()), |shape| shape.set_field(field, value));
    }

    pub fn set_opacity(&mut self, opacity: f64) {
        self.change_selected(Some("opacity"), |shape| shape.opacity = opacity);
    }

    pub fn set_radius(&mut self, radius: f64) {
        self.change_selected(Some("radius"), |shape| shape.radius = radius);
    }

    pub fn set_text(&mut self, text: &str) {
        self.change_selected(Some("text"), |shape| shape.text = text.to_string());
    }

    pub fn set_name(&mut self, name: &str) {
        self.change_selected(Some("name"), |shape| shape.name = name.to_string());
    }

    pub fn set_paint(&mut self, paint: usize) {
        self.change_selected(None, |shape| shape.paint = paint);
    }

    pub fn align(&mut self, edge: Edge) {
        self.change_selected(None, |shape| shape.align(edge));
    }

    pub fn toggle_hidden(&mut self, id: u32) {
        self.record();
        if let Some(shape) = self.shape_mut(id) {
            shape.is_hidden = !shape.is_hidden;
        }
    }

    pub fn toggle_locked(&mut self, id: u32) {
        self.record();
        if let Some(shape) = self.shape_mut(id) {
            shape.is_locked = !shape.is_locked;
        }
    }

    pub fn restack(&mut self, is_up: bool) {
        let Some(id) = self.only_selected().map(|shape| shape.id) else {
            return;
        };
        let index = self.shapes.iter().position(|shape| shape.id == id);
        let index = index.unwrap_or_default();
        let next = match is_up {
            true => index + 1,
            false => index.wrapping_sub(1),
        };
        if next >= self.shapes.len() {
            return;
        }
        self.record();
        self.shapes.swap(index, next);
        self.message = match is_up {
            true => "Moved forward".to_string(),
            false => "Moved backward".to_string(),
        };
    }

    pub fn duplicate(&mut self) {
        let shapes = self.shapes.iter();
        let copied = shapes.filter(|shape| self.selected.contains(&shape.id));
        let copied: Vec<Shape> = copied.cloned().collect();
        if copied.is_empty() {
            return;
        }
        self.record();
        self.selected.clear();
        for mut shape in copied {
            self.next_id += 1;
            shape.id = self.next_id;
            shape.name = format!("{} copy", shape.name);
            shape.x += DUPLICATE_BY;
            shape.y += DUPLICATE_BY;
            shape.is_locked = false;
            self.selected.push(shape.id);
            self.shapes.push(shape);
        }
        self.message = "Duplicated".to_string();
    }

    pub fn delete(&mut self) {
        let selected = std::mem::take(&mut self.selected);
        let is_gone = |shape: &Shape| selected.contains(&shape.id) && !shape.is_locked;
        let has_any = self.shapes.iter().any(is_gone);
        if !has_any {
            self.selected = selected;
            return;
        }
        self.record();
        self.shapes.retain(|shape| !is_gone(shape));
        self.message = "Deleted".to_string();
    }

    pub fn zoom_by(&mut self, is_in: bool) {
        let zoom = self.zoom;
        let mut steps = ZOOMS.into_iter();
        let next = match is_in {
            true => steps.find(|step| *step > zoom + 0.001),
            false => steps.rfind(|step| *step < zoom - 0.001),
        };
        if let Some(next) = next {
            self.zoom = next;
            self.is_fitted = false;
        }
    }

    pub fn fit(&mut self, width: f64, height: f64) {
        let margin = 48.0;
        let across = (width - margin) / PAGE_WIDTH;
        let down = (height - margin * 2.0) / PAGE_HEIGHT;
        self.zoom = across.min(down).clamp(ZOOMS[0], 2.0);
    }
}
