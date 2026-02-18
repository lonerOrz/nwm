//! Protocol definitions for River PWM
//!
//! Core protocol types, protocol objects, and message encoding/decoding.

use std::io::{Cursor, Write};
use std::ops::{BitOr, BitOrAssign};

/// Window edge flags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WindowEdges(pub u32);

impl WindowEdges {
    pub const NONE: Self = Self(0);
    pub const TOP: Self = Self(1);
    pub const BOTTOM: Self = Self(2);
    pub const LEFT: Self = Self(4);
    pub const RIGHT: Self = Self(8);
    pub const ALL: Self = Self(15);

    pub fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

impl BitOr for WindowEdges {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for WindowEdges {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Window decoration hint
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecorationHint {
    OnlySupportsCsd = 0,
    PrefersCsd = 1,
    PrefersSsd = 2,
    NoPreference = 3,
}

/// Window capabilities
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WindowCapabilities(pub u32);

impl WindowCapabilities {
    pub const WINDOW_MENU: Self = Self(1);
    pub const MAXIMIZE: Self = Self(2);
    pub const FULLSCREEN: Self = Self(4);
    pub const MINIMIZE: Self = Self(8);

    pub fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

impl BitOr for WindowCapabilities {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

/// Keyboard modifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Modifiers(pub u32);

impl Modifiers {
    pub const NONE: Self = Self(0);
    pub const SHIFT: Self = Self(1);
    pub const CTRL: Self = Self(4);
    pub const MOD1: Self = Self(8); // Alt
    pub const MOD3: Self = Self(32);
    pub const MOD4: Self = Self(64); // Super/Logo
    pub const MOD5: Self = Self(128);
    pub const ALT: Self = Self(8);
    pub const LOGO: Self = Self(64);

    pub fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

impl BitOr for Modifiers {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for Modifiers {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// Window dimension hints
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DimensionHint {
    pub min_width: i32,
    pub min_height: i32,
    pub max_width: i32,
    pub max_height: i32,
}

/// Area with position and dimensions
#[derive(Debug, Clone, Copy, Default)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

impl Area {
    pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Position
#[derive(Debug, Clone, Copy, Default)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// Dimensions
#[derive(Debug, Clone, Copy, Default)]
pub struct Dimensions {
    pub width: i32,
    pub height: i32,
}

/// Border configuration
#[derive(Debug, Clone, Copy, Default)]
pub struct BorderConfig {
    pub edges: WindowEdges,
    pub width: i32,
    pub r: u32,
    pub g: u32,
    pub b: u32,
    pub a: u32,
}

impl BorderConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_edges(mut self, edges: WindowEdges) -> Self {
        self.edges = edges;
        self
    }

    pub fn with_width(mut self, width: i32) -> Self {
        self.width = width;
        self
    }

    pub fn with_color(mut self, r: u32, g: u32, b: u32) -> Self {
        self.r = r;
        self.g = g;
        self.b = b;
        self
    }
}

// ============================================
// Message Encoding/Decoding
// ============================================

/// Wayland message header size (8 bytes: 4 object_id + 4 size/opcode)
const HEADER_SIZE: usize = 8;

/// Represents a Wayland wire protocol message
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaylandMessage {
    /// Target object ID
    pub object_id: u32,
    /// Opcode (lower 16 bits of second word)
    pub opcode: u16,
    /// Message payload
    pub payload: Vec<u8>,
}

impl WaylandMessage {
    /// Create a new message
    pub fn new(object_id: u32, opcode: u16, payload: Vec<u8>) -> Self {
        Self {
            object_id,
            opcode,
            payload,
        }
    }

    /// Encode message to wire format
    pub fn encode(&self) -> Vec<u8> {
        let mut result = Vec::with_capacity(HEADER_SIZE + self.payload.len());
        // Header: object_id (u32) + size/opcode (u32)
        // Size includes header, upper 16 bits
        let size = HEADER_SIZE + self.payload.len();
        result.extend_from_slice(&self.object_id.to_le_bytes());
        result.extend_from_slice(&((size as u32) << 16 | self.opcode as u32).to_le_bytes());
        // Payload
        result.extend_from_slice(&self.payload);
        // Pad to 32-bit boundary
        let padding = (4 - (result.len() % 4)) % 4;
        for _ in 0..padding {
            result.push(0);
        }
        result
    }

    /// Decode message from wire format
    /// Returns (message, remaining_data)
    pub fn decode(data: &[u8]) -> Result<(Self, &[u8]), String> {
        if data.len() < HEADER_SIZE {
            return Err(format!(
                "Not enough data for header: have {}, need {}",
                data.len(),
                HEADER_SIZE
            ));
        }

        let object_id = u32::from_le_bytes(data[0..4].try_into().unwrap());
        let size_opcode = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let size = (size_opcode >> 16) as usize;
        let opcode = (size_opcode & 0xFFFF) as u16;

        if data.len() < size {
            return Err(format!(
                "Not enough data for message: have {}, need {}",
                data.len(),
                size
            ));
        }

        let payload = data[HEADER_SIZE..size].to_vec();
        // Calculate consumed bytes (padded to 32-bit boundary)
        let consumed = size + ((4 - (size % 4)) % 4);

        Ok((Self::new(object_id, opcode, payload), &data[consumed..]))
    }
}

/// Helper for encoding Wayland message arguments
#[derive(Debug, Default, Clone)]
pub struct MessageEncoder {
    data: Vec<u8>,
}

impl MessageEncoder {
    /// Create new encoder
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    /// Add int32
    pub fn int32(mut self, value: i32) -> Self {
        self.data.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Add uint32
    pub fn uint32(mut self, value: u32) -> Self {
        self.data.extend_from_slice(&value.to_le_bytes());
        self
    }

    /// Add new_id (same as uint32)
    pub fn new_id(self, value: u32) -> Self {
        self.uint32(value)
    }

    /// Add object ID (uint32, 0 for null)
    pub fn object(self, object_id: u32) -> Self {
        self.uint32(object_id)
    }

    /// Add string (with null terminator and padding)
    pub fn string(mut self, value: &str) -> Self {
        let encoded = value.as_bytes();
        self.data
            .extend_from_slice(&(encoded.len() as u32 + 1).to_le_bytes()); // Include null
        self.data.extend_from_slice(encoded);
        self.data.push(0); // Null terminator
                           // Pad to 32-bit boundary
        let padding = (4 - ((encoded.len() + 1) % 4)) % 4;
        for _ in 0..padding {
            self.data.push(0);
        }
        self
    }

    /// Add fixed array of bytes
    pub fn bytes(mut self, data: &[u8]) -> Self {
        self.data.extend_from_slice(data);
        self
    }

    /// Get encoded data
    pub fn into_bytes(self) -> Vec<u8> {
        self.data
    }
}

/// Helper for decoding Wayland message arguments
#[derive(Debug, Clone)]
pub struct MessageDecoder<'a> {
    data: &'a [u8],
    offset: usize,
}

impl<'a> MessageDecoder<'a> {
    /// Create decoder from byte slice
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, offset: 0 }
    }

    /// Read int32
    pub fn int32(&mut self) -> Result<i32, String> {
        self.read_bytes(4, |bytes| Ok(i32::from_le_bytes(bytes.try_into().unwrap())))
    }

    /// Read uint32
    pub fn uint32(&mut self) -> Result<u32, String> {
        self.read_bytes(4, |bytes| Ok(u32::from_le_bytes(bytes.try_into().unwrap())))
    }

    /// Read new_id (same as uint32)
    pub fn new_id(&mut self) -> Result<u32, String> {
        self.uint32()
    }

    /// Read object ID
    pub fn object_id(&mut self) -> Result<u32, String> {
        self.uint32()
    }

    /// Read string (null-terminated)
    pub fn string(&mut self) -> Result<Option<String>, String> {
        let length = self.uint32()? as usize;
        if length == 0 {
            return Ok(None);
        }

        // Length includes null terminator
        if self.offset + length > self.data.len() {
            return Err(format!(
                "Not enough data for string: have {}, need {}",
                self.data.len() - self.offset,
                length
            ));
        }

        // Extract string (exclude null terminator)
        let str_data = &self.data[self.offset..self.offset + length - 1];
        let result = String::from_utf8(str_data.to_vec())
            .map_err(|e| format!("Invalid UTF-8 in string: {}", e))?;

        self.offset += length;

        // Skip padding to 32-bit boundary
        let padding = (4 - (length % 4)) % 4;
        self.offset += padding;

        Ok(Some(result))
    }

    /// Read raw bytes
    pub fn bytes(&mut self, count: usize) -> Result<&[u8], String> {
        if self.offset + count > self.data.len() {
            return Err(format!(
                "Not enough data: have {}, need {}",
                self.data.len() - self.offset,
                count
            ));
        }
        let result = &self.data[self.offset..self.offset + count];
        self.offset += count;
        Ok(result)
    }

    /// Helper to read N bytes
    fn read_bytes<T, F>(&mut self, count: usize, f: F) -> Result<T, String>
    where
        F: FnOnce(&[u8]) -> Result<T, String>,
    {
        if self.offset + count > self.data.len() {
            return Err(format!(
                "Not enough data: have {}, need {}",
                self.data.len() - self.offset,
                count
            ));
        }
        let result = f(&self.data[self.offset..self.offset + count])?;
        self.offset += count;
        Ok(result)
    }

    /// Get remaining data
    pub fn remaining(&self) -> &[u8] {
        &self.data[self.offset..]
    }

    /// Check if more data available
    pub fn has_more(&self) -> bool {
        self.offset < self.data.len()
    }
}

/// Protocol object interface
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProtocolInterface {
    /// Interface name
    pub name: String,
    /// Interface version
    pub version: u32,
}

impl ProtocolInterface {
    /// Create new interface
    pub fn new(name: String, version: u32) -> Self {
        Self { name, version }
    }
}

/// Base trait for protocol objects
pub trait ProtocolObject: Send + Sync {
    /// Get object ID
    fn object_id(&self) -> u32;
    /// Get interface name
    fn interface_name(&self) -> &str;
    /// Check if object is still valid
    fn is_valid(&self) -> bool;
}

/// Simple protocol object wrapper
#[derive(Debug, Clone)]
pub struct ProtocolObjectData {
    pub object_id: u32,
    pub interface: String,
    pub version: u32,
}

impl ProtocolObjectData {
    /// Create new protocol object
    pub fn new(object_id: u32, interface: String, version: u32) -> Self {
        Self {
            object_id,
            interface,
            version,
        }
    }
}

impl ProtocolObject for ProtocolObjectData {
    fn object_id(&self) -> u32 {
        self.object_id
    }

    fn interface_name(&self) -> &str {
        &self.interface
    }

    fn is_valid(&self) -> bool {
        true
    }
}

/// XKB keysym values (common ones)
pub mod xkb {
    pub const A: u32 = 0x61;
    pub const B: u32 = 0x62;
    pub const C: u32 = 0x63;
    pub const D: u32 = 0x64;
    pub const E: u32 = 0x65;
    pub const F: u32 = 0x66;
    pub const G: u32 = 0x67;
    pub const H: u32 = 0x68;
    pub const I: u32 = 0x69;
    pub const J: u32 = 0x6a;
    pub const K: u32 = 0x6b;
    pub const L: u32 = 0x6c;
    pub const M: u32 = 0x6d;
    pub const N: u32 = 0x6e;
    pub const O: u32 = 0x6f;
    pub const P: u32 = 0x70;
    pub const Q: u32 = 0x71;
    pub const R: u32 = 0x72;
    pub const S: u32 = 0x73;
    pub const T: u32 = 0x74;
    pub const U: u32 = 0x75;
    pub const V: u32 = 0x76;
    pub const W: u32 = 0x77;
    pub const X: u32 = 0x78;
    pub const Y: u32 = 0x79;
    pub const Z: u32 = 0x7a;

    pub const _1: u32 = 0x31;
    pub const _2: u32 = 0x32;
    pub const _3: u32 = 0x33;
    pub const _4: u32 = 0x34;
    pub const _5: u32 = 0x35;
    pub const _6: u32 = 0x36;
    pub const _7: u32 = 0x37;
    pub const _8: u32 = 0x38;
    pub const _9: u32 = 0x39;
    pub const _0: u32 = 0x30;

    pub const RETURN: u32 = 0xff0d;
    pub const ESCAPE: u32 = 0xff1b;
    pub const SPACE: u32 = 0x20;

    pub const LEFT: u32 = 0xff51;
    pub const UP: u32 = 0xff52;
    pub const RIGHT: u32 = 0xff53;
    pub const DOWN: u32 = 0xff54;

    pub const TAB: u32 = 0xff09;
    pub const HOME: u32 = 0xff50;
    pub const END: u32 = 0xff57;
}

/// Mouse button codes
pub mod btn {
    pub const LEFT: u32 = 0x110;
    pub const RIGHT: u32 = 0x111;
    pub const MIDDLE: u32 = 0x112;
}

/// Parse color from hex string or RGBA tuple
pub fn parse_color(color: &str) -> (u32, u32, u32, u32) {
    let color = color.trim_start_matches('#');
    if color.len() == 6 {
        let r = u32::from_str_radix(&color[0..2], 16).unwrap_or(0);
        let g = u32::from_str_radix(&color[2..4], 16).unwrap_or(0);
        let b = u32::from_str_radix(&color[4..6], 16).unwrap_or(0);
        (r, g, b, 0xff)
    } else if color.len() == 8 {
        let r = u32::from_str_radix(&color[0..2], 16).unwrap_or(0);
        let g = u32::from_str_radix(&color[2..4], 16).unwrap_or(0);
        let b = u32::from_str_radix(&color[4..6], 16).unwrap_or(0);
        let a = u32::from_str_radix(&color[6..8], 16).unwrap_or(0xff);
        (r, g, b, a)
    } else {
        (0, 0, 0, 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_message_encode_decode() {
        // Test encoding
        let msg = WaylandMessage::new(1, 0, vec![0x01, 0x02, 0x03, 0x04]);
        let encoded = msg.encode();

        // Verify header
        assert_eq!(encoded[0..4], [1, 0, 0, 0]); // object_id = 1
        let size_opcode = u32::from_le_bytes(encoded[4..8].try_into().unwrap());
        let size = (size_opcode >> 16) as usize;
        let opcode = (size_opcode & 0xFFFF) as u16;
        assert_eq!(size, 12); // 8 header + 4 payload
        assert_eq!(opcode, 0);

        // Test decoding
        let (decoded, remaining) = WaylandMessage::decode(&encoded).unwrap();
        assert_eq!(decoded.object_id, 1);
        assert_eq!(decoded.opcode, 0);
        assert_eq!(decoded.payload, vec![0x01, 0x02, 0x03, 0x04]);
        assert!(remaining.is_empty());
    }

    #[test]
    fn test_encoder_int32() {
        let encoder = MessageEncoder::new().int32(42);
        assert_eq!(encoder.into_bytes(), vec![42, 0, 0, 0]);
    }

    #[test]
    fn test_encoder_uint32() {
        let encoder = MessageEncoder::new().uint32(0x12345678);
        assert_eq!(encoder.into_bytes(), vec![0x78, 0x56, 0x34, 0x12]);
    }

    #[test]
    fn test_encoder_string() {
        let encoder = MessageEncoder::new().string("test");
        // 4 bytes length + "test" + null + 3 bytes padding = 12 total
        assert_eq!(encoder.into_bytes().len(), 12);
    }

    #[test]
    fn test_decoder_int32() {
        let encoder = MessageEncoder::new().int32(-42);
        let data = encoder.into_bytes();
        let mut decoder = MessageDecoder::new(&data);
        assert_eq!(decoder.int32().unwrap(), -42);
    }

    #[test]
    fn test_decoder_string() {
        let encoder = MessageEncoder::new().string("hello");
        let data = encoder.into_bytes();
        let mut decoder = MessageDecoder::new(&data);
        assert_eq!(decoder.string().unwrap(), Some("hello".to_string()));
    }

    #[test]
    fn test_decoder_multiple_values() {
        let encoder = MessageEncoder::new().int32(100).uint32(200).string("test");
        let data = encoder.into_bytes();

        let mut decoder = MessageDecoder::new(&data);
        assert_eq!(decoder.int32().unwrap(), 100);
        assert_eq!(decoder.uint32().unwrap(), 200);
        assert_eq!(decoder.string().unwrap(), Some("test".to_string()));
    }
}
