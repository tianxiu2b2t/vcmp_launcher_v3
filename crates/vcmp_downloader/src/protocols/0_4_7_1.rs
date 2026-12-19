use crate::protocols::{JoinInfo, MsgIds, StoreFile, Version};

pub const PROTOCOL_VERSION: u8 = 47;
pub const NET_VERSION: u32 = 67710;
pub const BUILD_VERSION: u32 = 0x66B660F1;
pub const USES_UDP_COMPRESSION: bool = false;
pub const OLD_JOIN: bool = false;

pub fn ids() -> MsgIds {
    MsgIds {
        client_join: 0x35,
        join: 0x4B,
        special_signal: 0x4E,
        spawn_granted: 0x52,
        client_message: 0x6A,
        player_text: 0x6C,
        server_data: 0x6E,
        request_class: 0x42,
        request_spawn: 0x43,
        spawn: 0x44,
        storefiles_needed: 0x58,
        connection_lost: 0x10,
        connection_attempt_failed: 0x11,
        no_free_incoming: 0x14,
        disconnection_notification: 0x15,
        connection_accepted: 0x16,
        new_incoming_connection: 0x17,
        invalid_password: 0x18,
        ip_recently_connected: 0x1A,
        incompatible_protocol: 0x1B,
        download_progress: 0x1E,
        file_list_header: 0x1F,
        file_list_file: 0x20,
        file_list_reference_push_ack: 0x21,
        file_list_reference_push: 0x22,
        snd_receipt_acked: 0x0E,
        snd_receipt_loss: 0x0F,
    }
}

pub fn build_join(name: &[u8]) -> Result<Vec<u8>, String> {
    crate::protocols::build_join(Version::V0471, name)
}

pub fn parse_join(data: &[u8]) -> Result<JoinInfo, String> {
    crate::protocols::parse_join(Version::V0471, data)
}

pub fn build_store_request(files: &[StoreFile]) -> Vec<u8> {
    crate::protocols::build_store_request(Version::V0471, files)
}
