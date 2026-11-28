//! Files dragged over the whole page, as ndekoui's chat-file-upload follows
//! them. The window gets an enter and a leave for each element a drag
//! crosses, so the upload counts the enters not yet left: files stay over
//! the page until the count is back to zero or they are dropped.

/// What the window sees of a drag that carries files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragStep {
    /// The drag entered an element of the page.
    Enter,
    /// The drag left an element of the page.
    Leave,
    /// The files were dropped on the page.
    Drop,
}

/// How far a drag of files has gone into the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DragState {
    depth: u32,
    is_dragging: bool,
}

impl DragState {
    /// The state after `step`.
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

    /// The state once the page stops following drags, as when the upload
    /// is disabled: the count starts over, and whether files are over the
    /// page stays as it was, as ndekoui leaves it.
    pub fn stopped(self) -> Self {
        Self {
            depth: 0,
            is_dragging: self.is_dragging,
        }
    }

    /// Whether files are over the page.
    pub fn is_dragging(self) -> bool {
        self.is_dragging
    }
}

/// The files a pick or a drop adds: every one, or the first alone when the
/// upload takes a single file.
pub fn added_files<T>(files: Vec<T>, multiple: bool) -> Vec<T> {
    if multiple {
        return files;
    }
    files.into_iter().take(1).collect()
}
