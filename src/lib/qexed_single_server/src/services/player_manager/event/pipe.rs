use std::{any::Any, sync::Arc};

use qexed_net::net_types::packet::Packet;
use tokio::sync::{Mutex, mpsc::UnboundedSender};

use crate::{
    server::{self, Server},
    services::player_manager::event::{PlayerEvent, PlayerEventSender, PlayerEventType, PlayerRequest, PlayerResult},
};

#[derive(Debug)]
pub struct GetPipeResult {
    pub send: PlayerEventSender,
}
impl GetPipeResult {
    pub fn new(send: PlayerEventSender) -> Self {
        GetPipeResult { send: send }
    }
}
impl PlayerResult for GetPipeResult {
    fn is_true(&self) -> bool {
        true
    }

    fn message(&self) -> String {
        "已返回目标玩家管道".to_string()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
//     fn new(result:oneshot::Sender<Box<dyn PlayerResult>>)->Self;
#[derive(Debug)]
pub struct GetPipe {
    server: Arc<Server>,
    uuid: uuid::Uuid,
    name: String,
    packet_write: Arc<Mutex<qexed_net::PacketSend>>,
    pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
    send:Option<tokio::sync::oneshot::Sender<Box<dyn PlayerResult>>>,
}
impl GetPipe {
    pub fn new(
        server: Arc<Server>,
        uuid: uuid::Uuid,
        name: String,
        packet_write: Arc<Mutex<qexed_net::PacketSend>>,
        pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
    ) -> (Self,tokio::sync::oneshot::Receiver< Box<dyn PlayerResult>>) {
        let (s,r)=tokio::sync::oneshot::channel();
        (GetPipe { server, uuid, name, packet_write, pk_send, send: Some(s) },r)
    }
}
impl PlayerEvent for GetPipe {
    fn get_type(&self)->super::PlayerEventType {
        PlayerEventType::GetPipe
    }

    fn get_request(&self)->super::PlayerRequest {
        super::PlayerRequest::GetPipe {
            server:Arc::clone(&self.server), 
            uuid:self.uuid, 
            name:self.name.clone(), 
            packet_write:self.packet_write.clone(), 
            pk_send:self.pk_send.clone()
        }
    }

    fn get_uuid(&self)->uuid::Uuid {
        self.uuid
    }

    fn get_result_send(&mut self) -> tokio::sync::oneshot::Sender<Box<dyn PlayerResult>> {
        self.send.take().expect("get_result_send should only be called once")
    }
}
