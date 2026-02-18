//! Operation Manager Module
//!
//! Handles interactive operations like window moving and resizing.

use crate::objects::{SeatId, WindowId};
use crate::protocol::WindowEdges;

/// Operation type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationType {
    Move,
    Resize,
}

/// Interactive operation state
#[derive(Debug, Clone)]
pub struct Operation {
    pub window_id: WindowId,
    pub seat_id: SeatId,
    pub operation_type: OperationType,
    pub initial_x: i32,
    pub initial_y: i32,
    pub initial_width: i32,
    pub initial_height: i32,
    pub initial_cursor_x: i32,
    pub initial_cursor_y: i32,
    pub edges: WindowEdges,
}

impl Operation {
    pub fn new(
        window_id: WindowId,
        seat_id: SeatId,
        operation_type: OperationType,
        initial_x: i32,
        initial_y: i32,
        initial_width: i32,
        initial_height: i32,
    ) -> Self {
        Self {
            window_id,
            seat_id,
            operation_type,
            initial_x,
            initial_y,
            initial_width,
            initial_height,
            initial_cursor_x: 0,
            initial_cursor_y: 0,
            edges: WindowEdges::NONE,
        }
    }

    pub fn with_cursor(mut self, cursor_x: i32, cursor_y: i32) -> Self {
        self.initial_cursor_x = cursor_x;
        self.initial_cursor_y = cursor_y;
        self
    }

    pub fn with_edges(mut self, edges: WindowEdges) -> Self {
        self.edges = edges;
        self
    }

    pub fn calculate_new_geometry(&self, delta_x: i32, delta_y: i32) -> (i32, i32, i32, i32) {
        let mut x = self.initial_x;
        let mut y = self.initial_y;
        let mut width = self.initial_width;
        let mut height = self.initial_height;

        match self.operation_type {
            OperationType::Move => {
                x = self.initial_x + delta_x;
                y = self.initial_y + delta_y;
            }
            OperationType::Resize => {
                if self.edges.contains(WindowEdges::LEFT) {
                    x = self.initial_x + delta_x;
                    width = self.initial_width - delta_x;
                } else if self.edges.contains(WindowEdges::RIGHT) {
                    width = self.initial_width + delta_x;
                }

                if self.edges.contains(WindowEdges::TOP) {
                    y = self.initial_y + delta_y;
                    height = self.initial_height - delta_y;
                } else if self.edges.contains(WindowEdges::BOTTOM) {
                    height = self.initial_height + delta_y;
                }
            }
        }

        (x, y, width.max(1), height.max(1))
    }
}

/// Operation manager for interactive operations
#[derive(Debug, Default)]
pub struct OperationManager {
    active_operation: Option<Operation>,
}

impl OperationManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start_move(
        &mut self,
        window_id: WindowId,
        seat_id: SeatId,
        initial_x: i32,
        initial_y: i32,
        initial_width: i32,
        initial_height: i32,
    ) {
        self.active_operation = Some(Operation::new(
            window_id,
            seat_id,
            OperationType::Move,
            initial_x,
            initial_y,
            initial_width,
            initial_height,
        ));
    }

    pub fn start_resize(
        &mut self,
        window_id: WindowId,
        seat_id: SeatId,
        initial_x: i32,
        initial_y: i32,
        initial_width: i32,
        initial_height: i32,
        edges: WindowEdges,
    ) {
        self.active_operation = Some(
            Operation::new(
                window_id,
                seat_id,
                OperationType::Resize,
                initial_x,
                initial_y,
                initial_width,
                initial_height,
            )
            .with_edges(edges),
        );
    }

    pub fn end(&mut self) -> Option<Operation> {
        self.active_operation.take()
    }

    pub fn is_active(&self) -> bool {
        self.active_operation.is_some()
    }

    pub fn current_operation(&self) -> Option<&Operation> {
        self.active_operation.as_ref()
    }

    pub fn handle_delta(&mut self, delta_x: i32, delta_y: i32) -> Option<(i32, i32, i32, i32)> {
        if let Some(ref op) = self.active_operation {
            Some(op.calculate_new_geometry(delta_x, delta_y))
        } else {
            None
        }
    }
}
