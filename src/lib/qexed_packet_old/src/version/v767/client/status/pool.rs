use crate::{nullpacket::NullPacket, version::v767::client::status::{ping_request::PingRequest, status_request::StatusRequest}};
qexed_packet_macros::id_to_packet!([
   StatusRequest,
   PingRequest
], NullPacket);
