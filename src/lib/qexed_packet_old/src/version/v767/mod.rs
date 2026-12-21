use crate::version::v767::status::PacketState;
pub mod status;
pub mod client;
pub mod server;
pub fn read_packet(data: Vec<u8>,status:PacketState)->anyhow::Result<Box<dyn qexed_net::net_types::packet::Packet>>{
    let mut buf = bytes::BytesMut::new();
    buf.extend_from_slice(&data);
    let mut reader = qexed_net::packet::decode::PacketReader::new(Box::new(&mut buf));
    let id = reader.varint().0 as u32;
    let mut decoded = match status {
        PacketState::Handshake => client::handshake::pool::id_to_packet(id),
        PacketState::Status => client::status::pool::id_to_packet(id),
        PacketState::Login => todo!(),
        PacketState::Configuration => todo!(),
        PacketState::Play => todo!(),
        
    };
    decoded.deserialize(&mut reader);
    Ok(decoded)
}