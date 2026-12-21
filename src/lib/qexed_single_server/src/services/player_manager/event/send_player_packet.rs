use std::{any::Any, sync::Arc};

use qexed_net::net_types::packet::Packet;
use tokio::sync::{Mutex, mpsc::UnboundedSender};

use crate::{
    server::{self, Server},
    services::player_manager::event::{
        PlayerEvent, PlayerEventSender, PlayerEventType, PlayerRequest, PlayerResult,
    },
};

#[derive(Debug)]
pub struct SendPlayPacketResult {
    is_true: bool,
    message: String,
}
impl SendPlayPacketResult {
    pub fn new(is_true: bool, message: String) -> Self {
        SendPlayPacketResult { is_true, message }
    }
}
impl PlayerResult for SendPlayPacketResult {
    fn is_true(&self) -> bool {
        self.is_true
    }

    fn message(&self) -> String {
        self.message.clone()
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
pub struct SendPlayPacket {
    send: Option<tokio::sync::oneshot::Sender<Box<dyn PlayerResult>>>,
}
impl SendPlayPacket {
    pub fn new() -> (Self, tokio::sync::oneshot::Receiver<Box<dyn PlayerResult>>) {
        let (s, r) = tokio::sync::oneshot::channel();
        (SendPlayPacket { send: Some(s) }, r)
    }
}
impl PlayerEvent for SendPlayPacket {
    fn get_type(&self) -> super::PlayerEventType {
        PlayerEventType::SendPlayPacket
    }

    fn get_request(&self) -> super::PlayerRequest {
        super::PlayerRequest::SendPlayPacket
    }

    fn get_uuid(&self) -> uuid::Uuid {
        uuid::Uuid::new_v4()
    }

    fn get_result_send(&mut self) -> tokio::sync::oneshot::Sender<Box<dyn PlayerResult>> {
        self.send
            .take()
            .expect("get_result_send should only be called once")
    }
}
