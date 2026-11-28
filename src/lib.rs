
pub mod apikey;

pub static GREET: u8 = 0xAA;
pub static NONCE: u8 = 0x10;
pub static RESPONSE: u8 = 0x20;
pub static OK: u8 = 0x21;
pub static FAIL: u8 = 0xFF;
pub static HEARTBEAT: u8 = 0x30;
/// MESSAGE LAYOUT
/// 0x35 - LEN - TITLE - LEN - MESSAGE
pub static MESSAGE: u8 = 0x35;
pub static BYE: u8 = 0xBB;