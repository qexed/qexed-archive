use crate::nullpacket::NullPacket;
use crate::version::v772::client::login::login_start::LoginStart;
use crate::version::v772::client::login::encryption_begin::EncryptionBegin;
use crate::version::v772::client::login::login_plugin_response::LoginPluginResponse;
use crate::version::v772::client::login::login_acknowledged::LoginAcknowledged;
use crate::version::v772::client::login::cookie_response::CookieResponse;
qexed_packet_macros::id_to_packet!([
    LoginStart,
    EncryptionBegin,
    LoginPluginResponse,
    LoginAcknowledged,
    CookieResponse,
], NullPacket);
