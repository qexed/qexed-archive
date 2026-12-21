use crab_nbt::nbt;
use qexed_net::net_types::packet::Packet;
use qexed_packet::version::v772::server::play::kick_disconnect::KickDisconnect;
use std::sync::Arc;
use tokio::sync::Mutex;

/// 发送踢出包并关闭连接
pub async fn send_kick_packet(packet_write: Arc<Mutex<qexed_net::PacketSend>>, reason: String) {
    let mut pk = KickDisconnect::default();
    pk.reason = nbt!("root nbt_inner name", {
        "text": reason,
        "color": "red",
        "bold": true
    });

    let mut packet_write_guard = packet_write.lock().await;
    let _ = packet_write_guard.send(&pk).await;
    let _ = packet_write_guard.shutdown().await;
    drop(packet_write_guard)
}

/// 关闭包发送器
pub async fn close_packet_sender(pk_send: &tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>) {
    let _ = pk_send.closed().await;
}
