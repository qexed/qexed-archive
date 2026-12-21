use std::{any::Any, sync::Arc};

use qexed_net::net_types::packet::Packet;
use tokio::sync::{Mutex, mpsc::UnboundedSender, oneshot};

use crate::server::Server;
pub mod pipe;
pub mod send_player_packet;
pub type PlayerEventSender = UnboundedSender<Box<dyn PlayerEvent>>;
pub trait PlayerEvent: std::fmt::Debug + Send + Sync{
    fn get_type(&self)->PlayerEventType;
    fn get_request(&self)->PlayerRequest;
    fn get_uuid(&self)->uuid::Uuid;
    fn get_result_send(&mut self)->oneshot::Sender<Box<dyn PlayerResult>>;
}
pub enum PlayerEventType {
    // 玩家的Api服务
    PlayerJoin,
    PlayerLeave,
    PlayerTp,
    PlayerMove,
    PlayerAction,
    // 公共Api服务
    GetPipe,
    SendPlayPacket,
    DeletePipe,
    FindPlayerUUID,
}
#[derive(Debug)]
pub enum PlayerRequest {
    GetPipe{
        server: Arc<Server>,
        uuid: uuid::Uuid,
        name: String,
        packet_write: Arc<Mutex<qexed_net::PacketSend>>,
        pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
    },
    DeletePipe{
        uuid: uuid::Uuid,
    },
    SendPlayPacket,
}
pub trait PlayerResult: std::fmt::Debug + Send + Sync + Any {
    fn is_true(&self)->bool;
    fn message(&self)->String;
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}
#[derive(Debug)]
pub struct NullResult{}

#[derive(Debug)]
pub struct NotFindPlayerResult{}
impl NotFindPlayerResult {
    pub fn new()->Self{
        NotFindPlayerResult {}
    }
}
impl PlayerResult for NotFindPlayerResult {
    fn is_true(&self)->bool {
        false
    }

    fn message(&self)->String {
       "未找到目标玩家".to_string()
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
    
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[derive(Debug)]
pub struct DeletePlayerResult{}
impl DeletePlayerResult {
    pub fn new()->Self{
        DeletePlayerResult {}
    }
}
impl PlayerResult for DeletePlayerResult {
    fn is_true(&self)->bool {
        true
    }

    fn message(&self)->String {
       "删除成功".to_string()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
//     fn new(result:oneshot::Sender<Box<dyn PlayerResult>>)->Self;