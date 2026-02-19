//! Protocol message encoding and decoding

pub struct WaylandMessage {
    pub object_id: u32,
    pub opcode: u32,
    pub payload: Vec<u8>,
}

impl WaylandMessage {
    pub fn new(object_id: u32, opcode: u32, payload: &[u8]) -> Self {
        Self {
            object_id,
            opcode,
            payload: payload.to_vec(),
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let header_size = 8;
        let size = header_size + self.payload.len();
        let mut bytes = Vec::with_capacity(size);

        bytes.extend_from_slice(&(size as u32).to_le_bytes());
        bytes.extend_from_slice(&self.object_id.to_le_bytes());
        bytes.extend_from_slice(&self.opcode.to_le_bytes());
        bytes.extend_from_slice(&self.payload);

        bytes
    }

    pub fn decode(data: &[u8]) -> Result<(Self, &[u8]), ()> {
        if data.len() < 8 {
            return Err(());
        }

        let size = u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize;
        if data.len() < size {
            return Err(());
        }

        let object_id = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        let opcode = u32::from_le_bytes([data[8], data[9], data[10], data[11]]);
        let payload = data[12..size].to_vec();

        Ok((
            Self {
                object_id,
                opcode,
                payload,
            },
            &data[size..],
        ))
    }
}

pub struct ProtocolObject {
    pub object_id: u32,
    pub interface: String,
}

impl ProtocolObject {
    pub fn new(object_id: u32, interface: impl Into<String>) -> Self {
        Self {
            object_id,
            interface: interface.into(),
        }
    }
}

pub struct MessageEncoder {
    bytes: Vec<u8>,
}

impl MessageEncoder {
    pub fn new() -> Self {
        Self { bytes: Vec::new() }
    }

    pub fn uint32(mut self, value: u32) -> Self {
        self.bytes.extend_from_slice(&value.to_le_bytes());
        self
    }

    pub fn int32(self, value: i32) -> Self {
        self.uint32(value as u32)
    }

    pub fn string(mut self, value: &str) -> Self {
        let bytes = value.as_bytes();
        let len = bytes.len() as u32 + 1;
        self.bytes.extend_from_slice(&len.to_le_bytes());
        self.bytes.extend_from_slice(bytes);
        self.bytes.push(0);
        let padding = (4 - (len % 4)) % 4;
        self.bytes.extend(vec![0u8; padding as usize]);
        self
    }

    pub fn new_id(mut self, id: u32) -> Self {
        self.bytes.extend_from_slice(&id.to_le_bytes());
        self
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.bytes.clone()
    }
}

impl Default for MessageEncoder {
    fn default() -> Self {
        Self::new()
    }
}

pub struct MessageDecoder<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> MessageDecoder<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    pub fn uint32(&mut self) -> u32 {
        let value = u32::from_le_bytes([
            self.data[self.offset],
            self.data[self.offset + 1],
            self.data[self.offset + 2],
            self.data[self.offset + 3],
        ]);
        self.offset += 4;
        value
    }

    pub fn int32(&mut self) -> i32 {
        self.uint32() as i32
    }

    pub fn string(&mut self) -> String {
        let len = self.uint32() as usize;
        if len == 0 || self.offset + len > self.data.len() {
            return String::new();
        }
        let s = String::from_utf8_lossy(&self.data[self.offset..self.offset + len - 1]).to_string();
        self.offset += len;
        let padding = (4 - (len % 4)) % 4;
        self.offset += padding;
        s
    }

    pub fn fixed(&mut self, _amount: u32) -> f64 {
        self.uint32() as f64 / 256.0
    }
}

// Protocol interface constants
pub struct RiverWindowManagerV1;

impl RiverWindowManagerV1 {
    pub const INTERFACE: &'static str = "river_window_manager_v1";
    pub const VERSION: u32 = 1;

    pub const REQUEST_STOP: u32 = 0;
    pub const REQUEST_DESTROY: u32 = 1;
    pub const REQUEST_MANAGE_FINISH: u32 = 2;
    pub const REQUEST_MANAGE_DIRTY: u32 = 3;
    pub const REQUEST_RENDER_FINISH: u32 = 4;
    pub const REQUEST_GET_SHELL_SURFACE: u32 = 5;

    pub const EVENT_UNAVAILABLE: u32 = 0;
    pub const EVENT_FINISHED: u32 = 1;
    pub const EVENT_MANAGE_START: u32 = 2;
    pub const EVENT_RENDER_START: u32 = 3;
    pub const EVENT_SESSION_LOCKED: u32 = 4;
    pub const EVENT_SESSION_UNLOCKED: u32 = 5;
    pub const EVENT_WINDOW: u32 = 6;
    pub const EVENT_OUTPUT: u32 = 7;
    pub const EVENT_SEAT: u32 = 8;
}

pub struct RiverWindowV1;

impl RiverWindowV1 {
    pub const INTERFACE: &'static str = "river_window_v1";
    pub const VERSION: u32 = 1;

    pub const REQUEST_DESTROY: u32 = 0;
    pub const REQUEST_CLOSE: u32 = 1;
    pub const REQUEST_GET_NODE: u32 = 2;
    pub const REQUEST_PROPOSE_DIMENSIONS: u32 = 3;
    pub const REQUEST_HIDE: u32 = 4;
    pub const REQUEST_SHOW: u32 = 5;
    pub const REQUEST_USE_CSD: u32 = 6;
    pub const REQUEST_USE_SSD: u32 = 7;
    pub const REQUEST_SET_BORDERS: u32 = 8;
    pub const REQUEST_SET_TILED: u32 = 9;
    pub const REQUEST_SET_CAPABILITIES: u32 = 10;
    pub const REQUEST_INFORM_RESIZE_START: u32 = 11;
    pub const REQUEST_INFORM_RESIZE_END: u32 = 12;
    pub const REQUEST_INFORM_MAXIMIZED: u32 = 13;
    pub const REQUEST_INFORM_UNMAXIMIZED: u32 = 14;
    pub const REQUEST_INFORM_FULLSCREEN: u32 = 15;
    pub const REQUEST_INFORM_NOT_FULLSCREEN: u32 = 16;
    pub const REQUEST_FULLSCREEN: u32 = 17;
    pub const REQUEST_EXIT_FULLSCREEN: u32 = 18;
    pub const REQUEST_GET_DECORATION_ABOVE: u32 = 19;
    pub const REQUEST_GET_DECORATION_BELOW: u32 = 20;

    pub const EVENT_CLOSED: u32 = 0;
    pub const EVENT_DIMENSIONS_HINT: u32 = 1;
    pub const EVENT_DIMENSIONS: u32 = 2;
    pub const EVENT_APP_ID: u32 = 3;
    pub const EVENT_TITLE: u32 = 4;
    pub const EVENT_PARENT: u32 = 5;
    pub const EVENT_DECORATION_HINT: u32 = 6;
    pub const EVENT_POINTER_MOVE_REQUESTED: u32 = 7;
    pub const EVENT_POINTER_RESIZE_REQUESTED: u32 = 8;
    pub const EVENT_MAXIMIZE_REQUESTED: u32 = 9;
    pub const EVENT_UNMAXIMIZE_REQUESTED: u32 = 10;
    pub const EVENT_FULLSCREEN_REQUESTED: u32 = 11;
    pub const EVENT_EXIT_FULLSCREEN_REQUESTED: u32 = 12;
    pub const EVENT_MINIMIZE_REQUESTED: u32 = 13;
}

pub struct RiverOutputV1;

impl RiverOutputV1 {
    pub const INTERFACE: &'static str = "river_output_v1";
    pub const VERSION: u32 = 4;

    pub const EVENT_REMOVED: u32 = 0;
    pub const EVENT_WL_OUTPUT: u32 = 1;
    pub const EVENT_POSITION: u32 = 2;
    pub const EVENT_DIMENSIONS: u32 = 3;
    pub const EVENT_CURRENT_MODE: u32 = 4;
    pub const EVENT_MODE: u32 = 5;
    pub const EVENT_ENABLED: u32 = 6;
    pub const EVENT_DAMAGE: u32 = 7;
    pub const EVENT_GBUFFER: u32 = 8;
    pub const EVENT_FRAME: u32 = 9;
}

pub struct RiverSeatV1;

impl RiverSeatV1 {
    pub const INTERFACE: &'static str = "river_seat_v1";
    pub const VERSION: u32 = 6;

    pub const REQUEST_FOCUS_WINDOW: u32 = 0;
    pub const REQUEST_CLEAR_FOCUS: u32 = 1;
    pub const REQUEST_OP_START_POINTER: u32 = 2;
    pub const REQUEST_OP_END: u32 = 3;
    pub const REQUEST_GET_POINTER_BINDING: u32 = 4;

    pub const EVENT_REMOVED: u32 = 0;
    pub const EVENT_WL_SEAT: u32 = 1;
    pub const EVENT_KEYMAP: u32 = 2;
    pub const EVENT_REPEAT_INFO: u32 = 3;
    pub const EVENT_MODIFIERS: u32 = 4;
    pub const EVENT_CAPS: u32 = 5;
    pub const EVENT_POINTER_ENTER: u32 = 6;
    pub const EVENT_POINTER_LEAVE: u32 = 7;
    pub const EVENT_WINDOW_INTERACTION: u32 = 8;
    pub const EVENT_CMD_FOCUS_OUTPUT: u32 = 9;
    pub const EVENT_OP_DELTA: u32 = 10;
    pub const EVENT_OP_RELEASE: u32 = 11;
}

pub struct RiverNodeV1;

impl RiverNodeV1 {
    pub const INTERFACE: &'static str = "river_node_v1";
    pub const VERSION: u32 = 3;

    pub const REQUEST_SET_POSITION: u32 = 0;
    pub const REQUEST_PLACE_TOP: u32 = 1;
    pub const REQUEST_PLACE_BOTTOM: u32 = 2;
    pub const REQUEST_PLACE_ABOVE: u32 = 3;
    pub const REQUEST_PLACE_BELOW: u32 = 4;
    pub const REQUEST_DESTROY: u32 = 5;
}

pub struct RiverPointerBindingV1;

impl RiverPointerBindingV1 {
    pub const INTERFACE: &'static str = "river_pointer_binding_v1";
    pub const VERSION: u32 = 3;

    pub const REQUEST_ENABLE: u32 = 0;
    pub const REQUEST_DISABLE: u32 = 1;
    pub const REQUEST_DESTROY: u32 = 2;

    pub const EVENT_PRESSED: u32 = 0;
    pub const EVENT_RELEASED: u32 = 1;
}

pub struct RiverXkbBindingV1;

impl RiverXkbBindingV1 {
    pub const INTERFACE: &'static str = "river_xkb_binding_v1";
    pub const VERSION: u32 = 3;

    pub const REQUEST_SET_LAYOUT_OVERRIDE: u32 = 0;
    pub const REQUEST_ENABLE: u32 = 1;
    pub const REQUEST_DISABLE: u32 = 2;
    pub const REQUEST_DESTROY: u32 = 3;

    pub const EVENT_PRESSED: u32 = 0;
    pub const EVENT_RELEASED: u32 = 1;
}

pub struct RiverLayerShellV1;

impl RiverLayerShellV1 {
    pub const INTERFACE: &'static str = "river_layer_shell_v1";
    pub const VERSION: u32 = 1;

    pub const REQUEST_GET_OUTPUT: u32 = 0;
    pub const REQUEST_GET_SEAT: u32 = 1;
}

pub struct RiverLayerShellOutputV1;

impl RiverLayerShellOutputV1 {
    pub const INTERFACE: &'static str = "river_layer_shell_output_v1";
    pub const VERSION: u32 = 1;

    pub const REQUEST_SET_DEFAULT: u32 = 0;

    pub const EVENT_NON_EXCLUSIVE_AREA: u32 = 0;
}

pub struct RiverLayerShellSeatV1;

impl RiverLayerShellSeatV1 {
    pub const INTERFACE: &'static str = "river_layer_shell_seat_v1";
    pub const VERSION: u32 = 1;

    pub const EVENT_FOCUS_EXCLUSIVE: u32 = 0;
    pub const EVENT_FOCUS_NON_EXCLUSIVE: u32 = 1;
    pub const EVENT_FOCUS_NONE: u32 = 2;
}

pub struct RiverDecorationV1;

impl RiverDecorationV1 {
    pub const INTERFACE: &'static str = "river_decoration_v1";
    pub const VERSION: u32 = 1;

    pub const REQUEST_SET_OFFSET: u32 = 0;
    pub const REQUEST_SYNC_NEXT_COMMIT: u32 = 1;
    pub const REQUEST_DESTROY: u32 = 2;
}

pub struct RiverXkbBindingsV1;

impl RiverXkbBindingsV1 {
    pub const INTERFACE: &'static str = "river_xkb_bindings_v1";
    pub const VERSION: u32 = 1;

    pub const REQUEST_GET_XKB_BINDING: u32 = 0;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecorationHint {
    NoPreference = 0,
    PrefersCsd = 1,
    OnlySupportsCsd = 2,
}

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct Modifiers: u32 {
        const SHIFT = 0b0001;
        const CAPS = 0b0010;
        const CTRL = 0b0100;
        const ALT = 0b1000;
        const MOD2 = 0b10000;
        const MOD3 = 0b100000;
        const LOGO = 0b1000000;
        const MOD5 = 0b10000000;
    }
}

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct WindowEdges: u32 {
        const TOP = 0b0001;
        const BOTTOM = 0b0010;
        const LEFT = 0b0100;
        const RIGHT = 0b1000;
    }
}

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub struct WindowCapabilities: u32 {
        const TILED = 0b0001;
        const FULLSCREEN = 0b0010;
        const MAXIMIZED = 0b0100;
        const MINIMIZED = 0b1000;
    }
}

#[derive(Debug, Clone)]
pub struct DimensionHint {
    pub width: i32,
    pub height: i32,
    pub min_width: i32,
    pub min_height: i32,
    pub max_width: i32,
    pub max_height: i32,
    pub width_inc: i32,
    pub height_inc: i32,
    pub base_width: i32,
    pub base_height: i32,
}

impl Default for DimensionHint {
    fn default() -> Self {
        Self {
            width: 0,
            height: 0,
            min_width: 1,
            min_height: 1,
            max_width: i32::MAX,
            max_height: i32::MAX,
            width_inc: 1,
            height_inc: 1,
            base_width: 0,
            base_height: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone)]
pub struct Dimensions {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub struct BorderConfig {
    pub color: [u8; 4],
    pub width: u32,
}
