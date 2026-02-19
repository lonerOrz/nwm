//! Operation manager - handles window operations

use crate::types::{Rect, WindowId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationType {
    None,
    Move,
    Resize,
    MoveResize,
    Scroll,
}

pub struct Operation {
    pub op_type: OperationType,
    pub window_id: Option<WindowId>,
    pub initial_rect: Option<Rect>,
    pub initial_cursor: (i32, i32),
    pub edges: u32,
}

impl Operation {
    pub fn new() -> Self {
        Self {
            op_type: OperationType::None,
            window_id: None,
            initial_rect: None,
            initial_cursor: (0, 0),
            edges: 0,
        }
    }

    pub fn start_move(&mut self, window_id: WindowId, cursor: (i32, i32), rect: Rect) {
        self.op_type = OperationType::Move;
        self.window_id = Some(window_id);
        self.initial_rect = Some(rect);
        self.initial_cursor = cursor;
    }

    pub fn start_resize(
        &mut self,
        window_id: WindowId,
        cursor: (i32, i32),
        rect: Rect,
        edges: u32,
    ) {
        self.op_type = OperationType::Resize;
        self.window_id = Some(window_id);
        self.initial_rect = Some(rect);
        self.initial_cursor = cursor;
        self.edges = edges;
    }

    pub fn end(&mut self) {
        self.op_type = OperationType::None;
        self.window_id = None;
        self.initial_rect = None;
    }

    pub fn is_active(&self) -> bool {
        self.op_type != OperationType::None
    }
}

impl Default for Operation {
    fn default() -> Self {
        Self::new()
    }
}

pub struct OperationManager {
    current_operation: Operation,
}

impl OperationManager {
    pub fn new() -> Self {
        Self {
            current_operation: Operation::new(),
        }
    }

    pub fn start_move(&mut self, window_id: WindowId, cursor: (i32, i32), rect: Rect) {
        self.current_operation.start_move(window_id, cursor, rect);
    }

    pub fn start_resize(
        &mut self,
        window_id: WindowId,
        cursor: (i32, i32),
        rect: Rect,
        edges: u32,
    ) {
        self.current_operation
            .start_resize(window_id, cursor, rect, edges);
    }

    pub fn end_operation(&mut self) {
        self.current_operation.end();
    }

    pub fn get_operation(&self) -> &Operation {
        &self.current_operation
    }

    pub fn update_cursor(&mut self, cursor: (i32, i32)) -> Option<(Rect, Rect)> {
        let initial_rect = self.current_operation.initial_rect?;
        let initial_cursor = self.current_operation.initial_cursor;

        let dx = cursor.0 - initial_cursor.0;
        let dy = cursor.1 - initial_cursor.1;

        let new_rect = match self.current_operation.op_type {
            OperationType::Move => Rect {
                x: initial_rect.x + dx,
                y: initial_rect.y + dy,
                width: initial_rect.width,
                height: initial_rect.height,
            },
            OperationType::Resize => {
                let mut new = initial_rect;

                if self.current_operation.edges & 0b0001 != 0 {
                    new.y += dy;
                    new.height = new.height.saturating_sub(dy as u32);
                }
                if self.current_operation.edges & 0b0010 != 0 {
                    new.height = new.height.saturating_add(dy as u32);
                }
                if self.current_operation.edges & 0b0100 != 0 {
                    new.x += dx;
                    new.width = new.width.saturating_sub(dx as u32);
                }
                if self.current_operation.edges & 0b1000 != 0 {
                    new.width = new.width.saturating_add(dx as u32);
                }

                new
            }
            _ => return None,
        };

        Some((initial_rect, new_rect))
    }
}

impl Default for OperationManager {
    fn default() -> Self {
        Self::new()
    }
}
