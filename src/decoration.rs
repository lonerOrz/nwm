//! Window Decoration Rendering
//!
//! Provides decoration styling and rendering for window titlebars.
//! Supports title text, control buttons (close, minimize, maximize), and hover effects.

use crate::protocol::Area;

/// RGBA color tuple (0-255 per component)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8);

impl Color {
    pub fn to_f32(self) -> (f32, f32, f32, f32) {
        (
            self.0 as f32 / 255.0,
            self.1 as f32 / 255.0,
            self.2 as f32 / 255.0,
            self.3 as f32 / 255.0,
        )
    }

    pub fn to_u32(self) -> u32 {
        ((self.0 as u32) << 24) | ((self.1 as u32) << 16) | ((self.2 as u32) << 8) | (self.3 as u32)
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(Self(r, g, b, 255))
        } else if hex.len() == 8 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            Some(Self(r, g, b, a))
        } else {
            None
        }
    }
}

impl Default for Color {
    fn default() -> Self {
        Self(0, 0, 0, 255)
    }
}

impl From<(u8, u8, u8)> for Color {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Self(r, g, b, 255)
    }
}

impl From<(u8, u8, u8, u8)> for Color {
    fn from((r, g, b, a): (u8, u8, u8, u8)) -> Self {
        Self(r, g, b, a)
    }
}

/// Decoration button identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecorationButton {
    Close,
    Minimize,
    Maximize,
}

impl DecorationButton {
    pub fn all() -> [Self; 3] {
        [Self::Close, Self::Maximize, Self::Minimize]
    }
}

/// Decoration style configuration
#[derive(Debug, Clone)]
pub struct DecorationStyle {
    pub height: i32,
    pub position: DecorationPosition,
    pub bg_color: Color,
    pub focused_bg_color: Color,
    pub text_color: Color,
    pub button_color: Color,
    pub font_family: String,
    pub font_size: i32,
    pub border_width: i32,
}

impl Default for DecorationStyle {
    fn default() -> Self {
        Self {
            height: 24,
            position: DecorationPosition::Top,
            bg_color: Color(46, 52, 64, 255),
            focused_bg_color: Color(59, 66, 82, 255),
            text_color: Color(216, 222, 233, 255),
            button_color: Color(94, 129, 172, 255),
            font_family: "sans-serif".to_string(),
            font_size: 11,
            border_width: 2,
        }
    }
}

impl DecorationStyle {
    pub fn dark() -> Self {
        Self {
            height: 24,
            position: DecorationPosition::Top,
            bg_color: Color(46, 52, 64, 255),
            focused_bg_color: Color(59, 66, 82, 255),
            text_color: Color(216, 222, 233, 255),
            button_color: Color(94, 129, 172, 255),
            font_family: "sans-serif".to_string(),
            font_size: 11,
            border_width: 2,
        }
    }

    pub fn light() -> Self {
        Self {
            height: 24,
            position: DecorationPosition::Top,
            bg_color: Color(220, 220, 220, 255),
            focused_bg_color: Color(240, 240, 240, 255),
            text_color: Color(50, 50, 50, 255),
            button_color: Color(80, 80, 80, 255),
            font_family: "sans-serif".to_string(),
            font_size: 11,
            border_width: 2,
        }
    }
}

/// Decoration position
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecorationPosition {
    Top,
    Bottom,
}

/// Decoration renderer for window titlebars
#[derive(Debug, Clone)]
pub struct DecorationRenderer {
    style: DecorationStyle,
    button_width: i32,
    button_padding: i32,
    title_padding: i32,
    hover_button: Option<DecorationButton>,
}

impl DecorationRenderer {
    pub fn new(style: DecorationStyle) -> Self {
        Self {
            style,
            button_width: 24,
            button_padding: 4,
            title_padding: 8,
            hover_button: None,
        }
    }

    pub fn with_style(mut self, style: DecorationStyle) -> Self {
        self.style = style;
        self
    }

    pub fn style(&self) -> &DecorationStyle {
        &self.style
    }

    pub fn button_width(&self) -> i32 {
        self.button_width
    }

    pub fn height(&self) -> i32 {
        self.style.height
    }

    pub fn buttons_width(&self) -> i32 {
        3 * self.button_width
    }

    pub fn title_max_width(&self, total_width: i32) -> i32 {
        let buttons_width = self.buttons_width();
        total_width - buttons_width - self.title_padding * 2
    }

    pub fn truncate_title(&self, title: &str, max_width: i32) -> String {
        if max_width <= 0 || title.is_empty() {
            return String::new();
        }

        let ellipsis = "...";
        let ellipsis_width = 16;
        let available = max_width - ellipsis_width;

        if available <= 0 {
            return ellipsis.to_string();
        }

        let mut left = 0;
        let mut right = title.len();
        while left < right {
            let mid = (left + right + 1) / 2;
            let test = &title[..mid];
            let width = test.len() * 8;
            if width <= available as usize {
                left = mid;
            } else {
                right = mid - 1;
            }
        }

        if left > 0 && left < title.len() {
            format!("{}...", &title[..left])
        } else {
            title.to_string()
        }
    }

    pub fn hit_test_button(&self, x: i32, y: i32, width: i32) -> Option<DecorationButton> {
        let buttons_start = width - self.buttons_width();
        if x < buttons_start || y < 0 || y >= self.style.height {
            return None;
        }

        let offset = x - buttons_start;
        let button_index = (offset / self.button_width) as usize;

        let buttons = [
            DecorationButton::Minimize,
            DecorationButton::Maximize,
            DecorationButton::Close,
        ];
        if button_index < buttons.len() {
            return Some(buttons[button_index]);
        }

        None
    }

    pub fn update_hover(&mut self, x: i32, y: i32, width: i32) -> bool {
        let button = self.hit_test_button(x, y, width);
        if button != self.hover_button {
            self.hover_button = button;
            return true;
        }
        false
    }

    pub fn hover_button(&self) -> Option<DecorationButton> {
        self.hover_button
    }

    pub fn clear_hover(&mut self) {
        self.hover_button = None;
    }

    pub fn button_x(&self, button: DecorationButton, total_width: i32) -> i32 {
        let buttons = [
            DecorationButton::Minimize,
            DecorationButton::Maximize,
            DecorationButton::Close,
        ];
        let idx = buttons.iter().position(|b| *b == button).unwrap_or(0);
        total_width - (buttons.len() - idx) as i32 * self.button_width
    }
}

/// Calculate decoration geometry for a window
#[derive(Debug, Clone)]
pub struct DecorationGeometry {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl DecorationGeometry {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn for_window(
        window_x: i32,
        window_y: i32,
        window_width: i32,
        window_height: i32,
        style: &DecorationStyle,
    ) -> Self {
        match style.position {
            DecorationPosition::Top => Self {
                x: window_x,
                y: window_y - style.height,
                width: window_width,
                height: style.height,
            },
            DecorationPosition::Bottom => Self {
                x: window_x,
                y: window_y + window_height,
                width: window_width,
                height: style.height,
            },
        }
    }

    pub fn area(&self) -> Area {
        Area::new(self.x, self.y, self.width, self.height)
    }
}

/// Manager for multiple window decorations
#[derive(Default)]
pub struct DecorationManager {
    renderers: std::collections::HashMap<u32, DecorationRenderer>,
    style: DecorationStyle,
}

impl DecorationManager {
    pub fn new(style: DecorationStyle) -> Self {
        Self {
            renderers: std::collections::HashMap::new(),
            style,
        }
    }

    pub fn get_or_create_renderer(&mut self, window_id: u32) -> &DecorationRenderer {
        self.renderers
            .entry(window_id)
            .or_insert_with(|| DecorationRenderer::new(self.style.clone()))
    }

    pub fn get_renderer_mut(&mut self, window_id: u32) -> Option<&mut DecorationRenderer> {
        self.renderers.get_mut(&window_id)
    }

    pub fn remove(&mut self, window_id: u32) {
        self.renderers.remove(&window_id);
    }

    pub fn clear(&mut self) {
        self.renderers.clear();
    }

    pub fn set_style(&mut self, style: DecorationStyle) {
        self.style = style;
        for renderer in self.renderers.values_mut() {
            *renderer = DecorationRenderer::new(self.style.clone());
        }
    }

    pub fn style(&self) -> &DecorationStyle {
        &self.style
    }

    pub fn renderer_count(&self) -> usize {
        self.renderers.len()
    }
}

/// Border color configuration
#[derive(Debug, Clone)]
pub struct BorderConfig {
    pub width: i32,
    pub color: Color,
    pub focused_color: Color,
}

impl Default for BorderConfig {
    fn default() -> Self {
        Self {
            width: 2,
            color: Color(76, 76, 76, 255),
            focused_color: Color(82, 148, 226, 255),
        }
    }
}

impl BorderConfig {
    pub fn new(width: i32, color: Color, focused_color: Color) -> Self {
        Self {
            width,
            color,
            focused_color,
        }
    }

    pub fn color_for_focus(&self, focused: bool) -> Color {
        if focused {
            self.focused_color
        } else {
            self.color
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_conversion() {
        let color = Color(255, 128, 64, 255);
        let (r, g, b, a) = color.to_f32();
        assert!((r - 1.0).abs() < 0.01);
        assert!((g - 0.502).abs() < 0.01);
        assert!((b - 0.251).abs() < 0.01);
        assert!((a - 1.0).abs() < 0.01);
    }

    #[test]
    fn test_color_from_hex() {
        let color = Color::from_hex("#FF8040").unwrap();
        assert_eq!(color.0, 255);
        assert_eq!(color.1, 128);
        assert_eq!(color.2, 64);
        assert_eq!(color.3, 255);
    }

    #[test]
    fn test_decoration_style_default() {
        let style = DecorationStyle::default();
        assert_eq!(style.height, 24);
        assert_eq!(style.position, DecorationPosition::Top);
    }

    #[test]
    fn test_hit_test_button() {
        let renderer = DecorationRenderer::new(DecorationStyle::default());

        assert!(renderer.hit_test_button(10, 10, 100).is_none());

        let close = renderer.hit_test_button(95, 10, 100);
        assert_eq!(close, Some(DecorationButton::Close));

        let minimize = renderer.hit_test_button(50, 10, 100);
        assert_eq!(minimize, Some(DecorationButton::Minimize));
    }

    #[test]
    fn test_decoration_geometry() {
        let style = DecorationStyle::default();
        let geom = DecorationGeometry::for_window(0, 0, 800, 600, &style);

        assert_eq!(geom.y, -24);
        assert_eq!(geom.height, 24);
    }

    #[test]
    fn test_border_config() {
        let border = BorderConfig::default();
        assert_eq!(border.color_for_focus(false).0, 76);
        assert_eq!(border.color_for_focus(true).0, 82);
    }

    #[test]
    fn test_truncate_title() {
        let renderer = DecorationRenderer::new(DecorationStyle::default());
        let result = renderer.truncate_title("Hello World", 50);
        assert!(result.ends_with("...") || result.len() <= 50);
    }
}

/// Tab bar orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TabOrientation {
    Horizontal,
    Vertical,
}

/// Tab decoration configuration
#[derive(Debug, Clone)]
pub struct TabDecorationConfig {
    pub size: i32,
    pub orientation: TabOrientation,
    pub gap: i32,
    pub border_width: i32,
    pub show_buttons: bool,
}

impl Default for TabDecorationConfig {
    fn default() -> Self {
        Self {
            size: 30,
            orientation: TabOrientation::Vertical,
            gap: 0,
            border_width: 0,
            show_buttons: true,
        }
    }
}

/// Tab decoration renderer
#[derive(Debug, Clone)]
pub struct TabDecorationRenderer {
    config: TabDecorationConfig,
    style: DecorationStyle,
    width: i32,
    height: i32,
}

impl TabDecorationRenderer {
    pub fn new(config: TabDecorationConfig, style: DecorationStyle) -> Self {
        Self {
            config,
            style,
            width: 0,
            height: 0,
        }
    }

    pub fn update_dimensions(&mut self, area_width: i32, area_height: i32) {
        match self.config.orientation {
            TabOrientation::Horizontal => {
                self.width = area_width - 2 * self.config.gap + 2 * self.config.border_width;
                self.height = self.config.size;
            }
            TabOrientation::Vertical => {
                self.width = self.config.size;
                self.height = area_height - 2 * self.config.gap + 2 * self.config.border_width;
            }
        }
    }

    pub fn dimensions(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    pub fn calculate_tab_geometry(&self, tab_index: i32, total_tabs: i32) -> (i32, i32, i32, i32) {
        if total_tabs <= 0 {
            return (0, 0, 0, 0);
        }

        match self.config.orientation {
            TabOrientation::Horizontal => {
                let tab_width = self.width / total_tabs;
                let x = tab_index * tab_width;
                (x, 0, tab_width, self.height)
            }
            TabOrientation::Vertical => {
                let tab_height = self.height / total_tabs;
                let y = tab_index * tab_height;
                (0, y, self.width, tab_height)
            }
        }
    }

    pub fn hit_test_tab(&self, x: i32, y: i32, total_tabs: i32) -> Option<i32> {
        if total_tabs <= 0 || x < 0 || y < 0 {
            return None;
        }

        match self.config.orientation {
            TabOrientation::Horizontal => {
                if y >= 0 && y < self.height {
                    let tab_width = self.width / total_tabs;
                    let tab = x / tab_width;
                    if tab >= 0 && tab < total_tabs {
                        return Some(tab);
                    }
                }
                None
            }
            TabOrientation::Vertical => {
                if x >= 0 && x < self.width {
                    let tab_height = self.height / total_tabs;
                    let tab = y / tab_height;
                    if tab >= 0 && tab < total_tabs {
                        return Some(tab);
                    }
                }
                None
            }
        }
    }

    pub fn config(&self) -> &TabDecorationConfig {
        &self.config
    }

    pub fn style(&self) -> &DecorationStyle {
        &self.style
    }
}

/// Tab decoration manager for multiple windows
#[derive(Default)]
pub struct TabDecorationManager {
    renderers: std::collections::HashMap<u32, TabDecorationRenderer>,
    config: TabDecorationConfig,
    style: DecorationStyle,
}

impl TabDecorationManager {
    pub fn new(config: TabDecorationConfig, style: DecorationStyle) -> Self {
        Self {
            renderers: std::collections::HashMap::new(),
            config,
            style,
        }
    }

    pub fn get_or_create(&mut self, window_id: u32) -> &TabDecorationRenderer {
        self.renderers
            .entry(window_id)
            .or_insert_with(|| TabDecorationRenderer::new(self.config.clone(), self.style.clone()))
    }

    pub fn get_mut(&mut self, window_id: u32) -> Option<&mut TabDecorationRenderer> {
        self.renderers.get_mut(&window_id)
    }

    pub fn remove(&mut self, window_id: u32) {
        self.renderers.remove(&window_id);
    }

    pub fn clear(&mut self) {
        self.renderers.clear();
    }

    pub fn set_config(&mut self, config: TabDecorationConfig) {
        self.config = config;
        for renderer in self.renderers.values_mut() {
            *renderer = TabDecorationRenderer::new(self.config.clone(), self.style.clone());
        }
    }

    pub fn set_style(&mut self, style: DecorationStyle) {
        self.style = style;
    }

    pub fn renderer_count(&self) -> usize {
        self.renderers.len()
    }
}
