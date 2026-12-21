use crate::version::v758::client::login::encryption_response::EncryptionResponse;
use crate::version::v758::client::login::login_plugin_response::LoginPluginResponse;
use crate::version::v758::client::login::login_start::LoginStart;
use crate::nullpacket::NullPacket;

qexed_packet_macros::id_to_packet!([
    LoginStart,
    EncryptionResponse,
    LoginPluginResponse,
], NullPacket);
