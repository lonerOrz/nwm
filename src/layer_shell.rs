//! LayerShell support for NWM
//!
//! Implements river-layer-shell-v1 protocol for status bars, overlays, etc.

use crate::types::{OutputId, Rect};
use bitflags::bitflags;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    Background = 0,
    Bottom = 1,
    Top = 2,
    Overlay = 3,
}

impl Layer {
    pub fn from_u32(v: u32) -> Self {
        match v {
            0 => Layer::Background,
            1 => Layer::Bottom,
            2 => Layer::Top,
            _ => Layer::Overlay,
        }
    }
}

bitflags! {
    #[derive(Clone, Copy, PartialEq, Eq, Hash)]
    pub struct Anchor: u32 {
        const TOP = 1;
        const BOTTOM = 2;
        const LEFT = 4;
        const RIGHT = 8;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyboardInteractivity {
    None = 0,
    OnDemand = 1,
    Exclusive = 2,
}

impl KeyboardInteractivity {
    pub fn from_u32(v: u32) -> Self {
        match v {
            1 => KeyboardInteractivity::OnDemand,
            2 => KeyboardInteractivity::Exclusive,
            _ => KeyboardInteractivity::None,
        }
    }
}

#[derive(Clone)]
pub struct LayerSurface {
    pub object_id: u32,
    pub output: Option<OutputId>,
    pub layer: Layer,
    pub anchor: Anchor,
    pub exclusive_zone: i32,
    pub keyboard_interactivity: KeyboardInteractivity,
    pub size: (u32, u32),
    pub position: (i32, i32),
    pub namespace: String,
}

impl LayerSurface {
    pub fn new(object_id: u32) -> Self {
        Self {
            object_id,
            output: None,
            layer: Layer::Top,
            anchor: Anchor::TOP,
            exclusive_zone: 0,
            keyboard_interactivity: KeyboardInteractivity::None,
            size: (0, 0),
            position: (0, 0),
            namespace: String::new(),
        }
    }

    pub fn with_layer(mut self, layer: Layer) -> Self {
        self.layer = layer;
        self
    }

    pub fn with_anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn with_exclusive_zone(mut self, zone: i32) -> Self {
        self.exclusive_zone = zone;
        self
    }

    pub fn with_namespace(mut self, ns: &str) -> Self {
        self.namespace = ns.to_string();
        self
    }

    pub fn calculate_geometry(&self, output_rect: Rect) -> Rect {
        let mut x = output_rect.x;
        let mut y = output_rect.y;
        let mut width = output_rect.width;
        let mut height = output_rect.height;

        if self.anchor.contains(Anchor::TOP) {
            height = self.exclusive_zone.max(0) as u32;
            y = output_rect.y;
        } else if self.anchor.contains(Anchor::BOTTOM) {
            height = self.exclusive_zone.max(0) as u32;
            y = output_rect.y + output_rect.height as i32 - height as i32;
        }

        if self.anchor.contains(Anchor::LEFT) {
            width = self.exclusive_zone.max(0) as u32;
            x = output_rect.x;
        } else if self.anchor.contains(Anchor::RIGHT) {
            width = self.exclusive_zone.max(0) as u32;
            x = output_rect.x + output_rect.width as i32 - width as i32;
        }

        Rect::new(x, y, width, height)
    }
}

pub struct LayerShellManager {
    surfaces: std::collections::HashMap<u32, LayerSurface>,
    pending_surfaces: Vec<LayerSurface>,
}

impl LayerShellManager {
    pub fn new() -> Self {
        Self {
            surfaces: std::collections::HashMap::new(),
            pending_surfaces: Vec::new(),
        }
    }

    pub fn handle_new_surface(
        &mut self,
        object_id: u32,
        output: Option<OutputId>,
        layer: Layer,
        anchor: Anchor,
        exclusive_zone: i32,
        keyboard_interactivity: KeyboardInteractivity,
        namespace: String,
    ) {
        let surface = LayerSurface {
            object_id,
            output,
            layer,
            anchor,
            exclusive_zone,
            keyboard_interactivity,
            size: (0, 0),
            position: (0, 0),
            namespace,
        };

        if layer == Layer::Top {
            self.pending_surfaces.push(surface);
        } else {
            self.surfaces.insert(object_id, surface);
        }
    }

    pub fn get_surface(&self, object_id: u32) -> Option<&LayerSurface> {
        self.surfaces.get(&object_id)
    }

    pub fn remove_surface(&mut self, object_id: u32) {
        self.surfaces.remove(&object_id);
        self.pending_surfaces.retain(|s| s.object_id != object_id);
    }

    pub fn get_top_surfaces(&self) -> Vec<&LayerSurface> {
        self.surfaces
            .values()
            .filter(|s| s.layer == Layer::Top)
            .collect()
    }

    pub fn get_overlay_surfaces(&self) -> Vec<&LayerSurface> {
        self.surfaces
            .values()
            .filter(|s| s.layer == Layer::Overlay)
            .collect()
    }

    pub fn get_bottom_surfaces(&self) -> Vec<&LayerSurface> {
        self.surfaces
            .values()
            .filter(|s| s.layer == Layer::Bottom)
            .collect()
    }

    pub fn calculate_excluded_area(&self, output_rect: Rect) -> Rect {
        let mut excluded_x = output_rect.x;
        let mut excluded_y = output_rect.y;
        let mut excluded_width = 0u32;
        let mut excluded_height = 0u32;

        for surface in self.surfaces.values() {
            if surface.layer == Layer::Top || surface.layer == Layer::Bottom {
                let geom = surface.calculate_geometry(output_rect);

                if surface.anchor.contains(Anchor::TOP) {
                    excluded_height += geom.height;
                    excluded_y = output_rect.y;
                } else if surface.anchor.contains(Anchor::BOTTOM) {
                    excluded_height += geom.height;
                }

                if surface.anchor.contains(Anchor::LEFT) {
                    excluded_width += geom.width;
                    excluded_x = output_rect.x;
                } else if surface.anchor.contains(Anchor::RIGHT) {
                    excluded_width += geom.width;
                }
            }
        }

        Rect::new(excluded_x, excluded_y, excluded_width, excluded_height)
    }
}

impl Default for LayerShellManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_layer_from_u32() {
        assert_eq!(Layer::from_u32(0), Layer::Background);
        assert_eq!(Layer::from_u32(1), Layer::Bottom);
        assert_eq!(Layer::from_u32(2), Layer::Top);
        assert_eq!(Layer::from_u32(3), Layer::Overlay);
    }

    #[test]
    fn test_anchor_bitflags() {
        let top = Anchor::TOP;
        let bottom = Anchor::BOTTOM;
        let left = Anchor::LEFT;
        let right = Anchor::RIGHT;

        assert!(top.contains(Anchor::TOP));
        assert!(!top.contains(Anchor::BOTTOM));

        let combined = top | bottom;
        assert!(combined.contains(Anchor::TOP));
        assert!(combined.contains(Anchor::BOTTOM));
        assert!(!combined.contains(Anchor::LEFT));

        assert!(left.contains(Anchor::LEFT));
        assert!(right.contains(Anchor::RIGHT));
    }

    #[test]
    fn test_keyboard_interactivity() {
        assert_eq!(
            KeyboardInteractivity::from_u32(0),
            KeyboardInteractivity::None
        );
        assert_eq!(
            KeyboardInteractivity::from_u32(1),
            KeyboardInteractivity::OnDemand
        );
        assert_eq!(
            KeyboardInteractivity::from_u32(2),
            KeyboardInteractivity::Exclusive
        );
    }

    #[test]
    fn test_layer_surface_geometry_top() {
        let surface = LayerSurface::new(1)
            .with_anchor(Anchor::TOP)
            .with_exclusive_zone(30);

        let output_rect = Rect::new(0, 0, 1920, 1080);
        let geom = surface.calculate_geometry(output_rect);

        assert_eq!(geom.x, 0);
        assert_eq!(geom.y, 0);
        assert_eq!(geom.width, 1920);
        assert_eq!(geom.height, 30);
    }

    #[test]
    fn test_layer_surface_geometry_bottom() {
        let surface = LayerSurface::new(1)
            .with_anchor(Anchor::BOTTOM)
            .with_exclusive_zone(40);

        let output_rect = Rect::new(0, 0, 1920, 1080);
        let geom = surface.calculate_geometry(output_rect);

        assert_eq!(geom.x, 0);
        assert_eq!(geom.y, 1040);
        assert_eq!(geom.width, 1920);
        assert_eq!(geom.height, 40);
    }

    #[test]
    fn test_layer_surface_geometry_left() {
        let surface = LayerSurface::new(1)
            .with_anchor(Anchor::LEFT)
            .with_exclusive_zone(200);

        let output_rect = Rect::new(0, 0, 1920, 1080);
        let geom = surface.calculate_geometry(output_rect);

        assert_eq!(geom.x, 0);
        assert_eq!(geom.y, 0);
        assert_eq!(geom.width, 200);
        assert_eq!(geom.height, 1080);
    }

    #[test]
    fn test_layer_shell_manager() {
        let mut mgr = LayerShellManager::new();

        mgr.handle_new_surface(
            1,
            None,
            Layer::Overlay,
            Anchor::TOP,
            30,
            KeyboardInteractivity::None,
            "waybar".to_string(),
        );

        let surfaces = mgr.get_overlay_surfaces();
        assert_eq!(surfaces.len(), 1);

        mgr.remove_surface(1);
        assert!(mgr.get_overlay_surfaces().is_empty());
    }

    #[test]
    fn test_calculate_excluded_area() {
        let mut mgr = LayerShellManager::new();

        mgr.handle_new_surface(
            1,
            None,
            Layer::Bottom,
            Anchor::TOP,
            30,
            KeyboardInteractivity::None,
            "waybar".to_string(),
        );

        mgr.handle_new_surface(
            2,
            None,
            Layer::Bottom,
            Anchor::BOTTOM,
            40,
            KeyboardInteractivity::None,
            "dwm".to_string(),
        );

        let output_rect = Rect::new(0, 0, 1920, 1080);
        let excluded = mgr.calculate_excluded_area(output_rect);

        assert_eq!(excluded.height, 70);
    }
}
