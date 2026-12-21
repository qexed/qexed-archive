use crate::{nullpacket::NullPacket, version::v767::client::handshake::handshake::Handshake};
qexed_packet_macros::id_to_packet!([
    Handshake,
], NullPacket);
