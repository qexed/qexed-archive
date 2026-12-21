use crate::nullpacket::NullPacket;
use crate::version::v772::client::handshaking::set_protocol::SetProtocol;
use crate::version::v772::client::handshaking::legacy_server_list_ping::LegacyServerListPing;
qexed_packet_macros::id_to_packet!([
    SetProtocol,
    LegacyServerListPing,
 ], NullPacket);
