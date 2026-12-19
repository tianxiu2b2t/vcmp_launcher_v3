use crate::protocols::{JoinInfo, MsgIds, StoreFile, Version};

pub const PROTOCOL_VERSION: u8 = 6;
pub const NET_VERSION: u32 = 67400;
pub const BUILD_VERSION: u32 = 0;
pub const USES_UDP_COMPRESSION: bool = false;
pub const OLD_JOIN: bool = true;

pub fn ids() -> MsgIds {
    MsgIds {
        client_join: 0x98,
        join: 0xAF,
        special_signal: 0xB2,
        spawn_granted: 0xB6,
        client_message: 0xCB,
        player_text: 0xCD,
        server_data: 0xCF,
        request_class: 0xA5,
        request_spawn: 0xA6,
        spawn: 0xA7,
        storefiles_needed: 0xB9,
        connection_lost: 0x16,
        connection_attempt_failed: 0x11,
        no_free_incoming: 0x14,
        disconnection_notification: 0x15,
        connection_accepted: 0x10,
        new_incoming_connection: 0x13,
        invalid_password: 0x18,
        ip_recently_connected: 0x1A,
        incompatible_protocol: 0x19,
        download_progress: 0x1E,
        file_list_header: 0x22,
        file_list_file: 0x23,
        file_list_reference_push_ack: 0x24,
        file_list_reference_push: 0x4B,
        snd_receipt_acked: 0x0E,
        snd_receipt_loss: 0x0F,
    }
}

pub fn build_join(name: &[u8]) -> Result<Vec<u8>, String> {
    crate::protocols::build_join(Version::Rel006, name)
}

pub fn parse_join(data: &[u8]) -> Result<JoinInfo, String> {
    crate::protocols::parse_join(Version::Rel006, data)
}

pub fn build_store_request(files: &[StoreFile]) -> Vec<u8> {
    crate::protocols::build_store_request(Version::Rel006, files)
}
