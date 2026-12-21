use crate::nullpacket::NullPacket;
use crate::version::v772::client::status::ping_start::PingStart;
use crate::version::v772::client::status::ping::Ping;
qexed_packet_macros::id_to_packet!([
    PingStart,
    Ping,
 ], NullPacket);
