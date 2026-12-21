use qexed_net::net_types::packet::Packet;
use tokio::sync::Mutex;
use std::sync::Arc;
use chrono::{Utc,DateTime};
pub async fn alive_fn(pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,packet_write: Arc<Mutex<qexed_net::PacketSend>>){
    loop {
        let now: DateTime<Utc> = Utc::now();
        let guard= now.timestamp_millis() as u64;
        let mut alive_pk = qexed_net::packet::packet_pool::KeepAliveClientPlay::new();
        alive_pk.alive_id = guard;
        let _ = pk_send.send(Box::new(qexed_net::packet::packet_pool::QexedAliveIdUpdate::new(guard)));
        {
            let mut pw = packet_write.lock().await;
            let result = pw.send(&alive_pk).await;
            drop(pw);
            if result.is_err(){
                return ;
            }
        }
        tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
    }
}