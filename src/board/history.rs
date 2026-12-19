use super::Board;

/// The boards that undo and redo walk through during one run.
///
/// Each step keeps the whole board on its other side, so every field, position
/// and identity comes back exactly.
#[derive(Debug, Default)]
pub struct UndoHistory {
    undo: Vec<Board>,
    redo: Vec<Board>,
}

impl UndoHistory {
    /// Records one completed change, given the board before it.
    pub fn record(&mut self, before: Board) {
        self.undo.push(before);
        self.redo.clear();
    }

    /// Steps `board` back. Returns whether there was a step to undo.
    pub fn undo(&mut self, board: &mut Board) -> bool {
        Self::step(&mut self.undo, &mut self.redo, board)
    }

    /// Steps `board` forward. Returns whether there was a step to redo.
    pub fn redo(&mut self, board: &mut Board) -> bool {
        Self::step(&mut self.redo, &mut self.undo, board)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn step(from: &mut Vec<Board>, to: &mut Vec<Board>, board: &mut Board) -> bool {
        let Some(target) = from.pop() else {
            return false;
        };
        to.push(std::mem::replace(board, target));
        true
    }
}
