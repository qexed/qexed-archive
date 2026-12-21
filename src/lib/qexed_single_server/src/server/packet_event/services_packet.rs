use dashmap::DashMap;
use qexed_net::net_types::packet::Packet;

#[derive(Debug,Default)]
pub struct ServicesPacketManager{
    pub listen_packet:DashMap<u32,Vec<tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>>>,
}