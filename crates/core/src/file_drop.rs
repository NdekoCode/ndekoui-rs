#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragStep {
    Enter,
    Leave,
    Drop,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DragState {
    depth: u32,
    is_dragging: bool,
}

impl DragState {
    pub fn after(self, step: DragStep) -> Self {
        match step {
            DragStep::Enter => self.entered(),
            DragStep::Leave => self.left(),
            DragStep::Drop => Self::default(),
        }
    }

    fn entered(self) -> Self {
        let depth = self.depth.saturating_add(1);
        Self {
            depth,
            is_dragging: true,
        }
    }

    fn left(self) -> Self {
        let depth = self.depth.saturating_sub(1);
        let has_left_page = depth == 0;
        let is_dragging = self.is_dragging && !has_left_page;
        Self { depth, is_dragging }
    }

    pub fn stopped(self) -> Self {
        Self {
            depth: 0,
            is_dragging: self.is_dragging,
        }
    }

    pub fn is_dragging(self) -> bool {
        self.is_dragging
    }
}

pub fn added_files<T>(files: Vec<T>, multiple: bool) -> Vec<T> {
    if multiple {
        return files;
    }
    files.into_iter().take(1).collect()
}
