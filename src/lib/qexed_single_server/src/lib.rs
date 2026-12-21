use anyhow::{Ok, Result};
use chrono::{DateTime, Utc};
use log::info;
use mongodb::Collection;
use qexed_core::utils::alloci32::ALLOC;
use qexed_net::net_types::bitset::Bitset;
use qexed_net::net_types::packet::Packet;
use qexed_net::net_types::var_int::VarInt;
use qexed_net::packet::packet_pool::{
    BcIpForward, GameEvent, KeepAliveServerPlay, LevelChunkWithLight, LoginCompression, PlayerChatStC, PlayerPosition, QexedAliveIdUpdate, QexedGloablTimeUpdate, QexedGlobalSystemMessage, QexedPingStatus, QexedPlayerJoin, UnloadChunk
};
use qexed_net::{
    mojang_online::query_mojang_for_usernames, net_types::packet::PacketState,
    packet::packet_pool::DisconnectLogin, player::Player, read_packet,
};
use rand::prelude::*;
use serde_json::json;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, Mutex, RwLock};
use tokio::{self, net::TcpListener};
use uuid::Uuid;
pub async fn main() -> Result<(), anyhow::Error> {
    log::info!(
        "启动我的世界服务器版本:{}",
        mc_config::version::version_text()
    );
    let config = qexed_config::get_global_config()?;
    let tcplistener = qexed_net::new_tcp_server(&config.network.ip, config.network.port).await?;
    start_task(tcplistener).await?;
    loop {
        // 暂时没想好这里干啥
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
    }
    Ok(())
}
struct Server {
    config: Arc<Mutex<qexed_config::Config>>,
    alloc_entity_id: Arc<Mutex<qexed_core::utils::alloci32::Alloci32>>,
    mongo_pool: Arc<Mutex<qexed_core::utils::mongo_dbconnection_pool::MongoDBConnectionPool>>,
    players:  Arc<AtomicU64>,
    player_conn: Arc<tokio::sync::RwLock<HashMap<Uuid, tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>>>>,
    player_global_broadcast_send:broadcast::Sender<Box<dyn Packet>>,
    player_global_broadcast_read:broadcast::Receiver<Box<dyn Packet>>,
    world_time:Arc<std::sync::atomic::AtomicI64>,
    world_day:Arc<std::sync::atomic::AtomicI64>,
    time_of_day_increasing:Arc<AtomicBool>,
}
impl Server {
    /// 添加玩家到服务器
    pub async fn add_player(
        &self,
        player_uuid: Uuid,
        send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
    ) {
        let mut conns = self.player_conn.write().await;
        conns.insert(player_uuid, send);
    }
    
    /// 从服务器移除玩家
    pub async fn remove_player(&self, player_uuid: Uuid) {
        let mut conns = self.player_conn.write().await;
        conns.remove(&player_uuid);
    }
    
    /// 获取指定玩家的发送通道
    pub async fn get_player(
        &self,
        player_uuid: Uuid,
    ) -> Option<tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>> {
        let conns = self.player_conn.read().await;
        conns.get(&player_uuid).cloned()
    }
    // 发送全局广播
    pub async fn send_gloabl_packet(&self,pk:Box<dyn Packet>){
        let _ = self.player_global_broadcast_send.send(pk);
    }
    pub async fn get_global_listen(&self)->broadcast::Receiver<Box<dyn Packet>>{
        return self.player_global_broadcast_send.subscribe();
    }
}
pub async fn start_task(tcplistener: TcpListener) -> anyhow::Result<(), anyhow::Error> {
    // 打印连接池状态（MongoDB Rust driver does not expose pool status directly）
    
    let server = init().await?;
    log::info!("创建mongodb连接成功");
    tokio::spawn(async move {
        let _ = listen(tcplistener, &Arc::clone(&server)).await;
    });
    Ok(())
    // let player_map_raw  = Arc::new(Mutex::new(HashMap::new()));
}

async fn init() -> anyhow::Result<Arc<Server>> {
    let players = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let config = Arc::new(Mutex::new(qexed_config::get_global_config()?));
    // 维护实体id信息
    let alloc_entity_id = Arc::new(Mutex::new(qexed_core::utils::alloci32::Alloci32::new()));
    // 连接monggodb
    let mongo_pool = Arc::new(Mutex::new(
        qexed_core::utils::mongo_dbconnection_pool::MongoDBConnectionPool::new().await?,
    ));
    // 创建玩家发送消息持(玩家进退服需要)
    let player_conn: Arc<RwLock<HashMap<Uuid, tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>>>> = Arc::new(RwLock::new(HashMap::new()));
    // 创建共享全局读写接收器
    let (player_global_broadcast_send,player_global_broadcast_read) = broadcast::channel(4096);
    // 从Mongodb数据库中读取世界时间信息
    // 这里暂时使用固定变量,方便开发
    // TODO:这里需要重做,临时性变量
    let mut world_time= Arc::new(AtomicI64::new(0));
    let mut world_day=Arc::new(AtomicI64::new(0));
    let time_of_day_increasing= Arc::new(AtomicBool::new(true));
    let server = Arc::new(Server {
        config,
        alloc_entity_id,
        mongo_pool,
        players,
        player_conn,
        player_global_broadcast_send,
        player_global_broadcast_read,
        world_time,
        world_day,
        time_of_day_increasing,
    });
    let server_arc_clone = Arc::clone(&server);
    // 启动心跳包维护
    tokio::spawn(async move {
        let server = Arc::clone(&server_arc_clone);
        loop {
            tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            let server = Arc::clone(&server);
            let is_err = mongo_pool_health_check(&server).await;
            drop(server);
            if is_err.is_err() {
                break;
            }
        }
        drop(server);
    });
    let server_arc_clone2 = Arc::clone(&server);
    // 启动时间广播
    tokio::spawn(async move {
        let server = Arc::clone(&server_arc_clone2);
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs_f64(0.05));

        // 初始化时间变量
        let mut world_time = server.world_time.load(std::sync::atomic::Ordering::Relaxed);
        let mut world_day = server.world_day.load(std::sync::atomic::Ordering::Relaxed);
        let mut time_of_day_increasing = server.time_of_day_increasing.load(std::sync::atomic::Ordering::Relaxed);

        loop {
            // 计算时间增量
            if time_of_day_increasing {
                // 增加时间
                world_time = world_time.wrapping_add(1); // 使用wrapping_add处理溢出

                // 计算world_day (通常基于world_time模24000或其他值)
                // 这里假设world_day是world_time模24000的结果
                world_day = world_time % 24000;

                // 更新服务器中的原子变量
                server.world_time.store(world_time, std::sync::atomic::Ordering::Relaxed);
                server.world_day.store(world_day, std::sync::atomic::Ordering::Relaxed);
            }

            // 检查是否需要更新time_of_day_increasing状态
            // 这里可以添加逻辑来控制时间是否应该继续增加
            // 例如：time_of_day_increasing = world_time < MAX_TIME;

            // 发送时间更新包
            let time_packet = Box::new(QexedGloablTimeUpdate::new(
                qexed_net::packet::packet_pool::SetTime { 
                    world_age: world_time, 
                    time_of_day: world_day, 
                    time_of_day_increasing 
                }
            ));

            if server.player_global_broadcast_send.send(time_packet).is_err() {
                log::debug!("时间广播通道已关闭，退出任务");
                break;
            }

            // 等待下一个tick
            interval.tick().await;

            // 从服务器重新加载状态（以防其他线程修改）
            time_of_day_increasing = server.time_of_day_increasing.load(std::sync::atomic::Ordering::Relaxed);
        }

        log::debug!("时间广播任务退出");
    });
    Ok(server)
}

async fn mongo_pool_health_check(server: &Arc<Server>) -> anyhow::Result<()> {
    server.mongo_pool.lock().await.health_check().await?;
    Ok(())
}
async fn listen(tcplistener: TcpListener, server: &Arc<Server>) -> Result<(), anyhow::Error> {
    let network_compression_threshold = {
        server
            .config
            .lock()
            .await
            .game
            .network_compression_threshold as usize
    };
    while let std::result::Result::Ok((socket, socketaddr)) = tcplistener.accept().await {
        let server: Arc<Server> = Arc::clone(server);
        // 原始数据包收发通过(2进制版)
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        let (rs, ws) = tokio::io::split(socket);

        let packet_socket = qexed_net::PacketListener::new(rs, ws, network_compression_threshold);
        let (pk_send, pk_listen) = tokio::sync::mpsc::unbounded_channel();

        // 客户端网络读写分离
        let (mut packet_read, packet_write) = packet_socket.split();
        let packet_write_raw: Arc<Mutex<qexed_net::PacketSend>> =
            Arc::new(Mutex::new(packet_write));
        let packet_write_listen = Arc::clone(&packet_write_raw);
        let packet_write_event = Arc::clone(&packet_write_raw);

        let server_listen: Arc<Server> = Arc::clone(&server);
        let pk_send2 = pk_send.clone(); // 克隆用于第二个任务
        // API:Send 数据包接口
        // 数据包层(处理初始数据包)
        // 我们的 packet_write 并没有使用锁,packet_listen 使用 packet_write 的情况只有在初始连接阶段使用
        tokio::spawn(async move {
            let _ = packet_listen(
                rx,
                pk_send.clone(),
                Arc::clone(&packet_write_listen),
                socketaddr.clone(),
                Arc::clone(&server_listen),
            )
            .await;
        });
        
        // 网络层,维持网络连接和连接状态的层
        tokio::spawn(async move {
            loop {
                let raw_packets = packet_read.read().await;
                if raw_packets.is_err() {
                    break;
                }
                let packets = raw_packets.unwrap();
                let _ = tx.send(packets);
            }
        });
        // 数据包处理函数
        // 我们的 packet_write 并没有使用锁,packet_listen 使用 packet_write 的情况只有在初始连接阶段使用
        // 但是在这个阶段有部分例外
        // 游戏进行前,纯查询类型的我们会在这里使用。
        tokio::spawn(async move {
            let _ = packet_event(
                pk_listen,
                pk_send2.clone(),
                Arc::clone(&packet_write_event),
                Arc::clone(&server),
                socketaddr.clone(),
            )
            .await;
        });
        // let player_map = Arc::clone(&player_map_raw);
        // let alloc_entity_id = Arc::clone(&alloc_entity_id);
        // let config = Arc::clone(&config);
        // let pool = Arc::clone(&pool);
        // let players_raw = Arc::clone(&players_raw);
    }
    Ok(())
}
async fn packet_listen(
    mut rx: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
    pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
    packet_write: Arc<Mutex<qexed_net::PacketSend>>, // status: Arc<PacketState>,
    socketaddr: std::net::SocketAddr,
    server: Arc<Server>,
) -> anyhow::Result<()> {
    let mut status = PacketState::Handshake;
    let mut is_login_finish = false;
    // raw_packets
    let proxy = { server.config.lock().await.game.proxy };
    let mut teleport_id_i32: i32 = 0;
    let mut player_conn_db: qexed_core::biology::player::Player;
    let mut player_name: String="无名".to_string().to_owned();
    let mut player_uuid: Uuid=Uuid::nil();
    let mut locale:String="zh_cn".to_owned();
    let mut view_distance:i8=12;
    let mut entity_id:i32=0;
    while let Some(message) = rx.recv().await {
        let pk = read_packet(message.clone(), status)?;
        // 我们仅在登录阶段完成后发包到下一个业务阶段,除非我们的数据包是这个业务阶段的结束
        // 部分特殊情况我们会构建一个非原版MC的特殊数据包(无ID)来表示特殊状态
        if is_login_finish {
            // 未解析的数据包我们不会发送
            if pk.id()!=0xfff{
                let _ = pk_send.send(pk);
            } else {
                // DEBUG,仅观看数据包内容本身。
                log::info!("{:?}", message)
            }
            
        } else {
            // log::info!("Other:{:?}", pk);
            // 我们需要在这个连接阶段处理玩家登录。
            match status {
                PacketState::Handshake => match pk.id() {
                    0x00 => {
                        if let Some(handshake) =
                            pk.as_any()
                                .downcast_ref::<qexed_net::packet::packet_pool::Handshake>()
                        {
                            match handshake.next_state.0 {
                                1 => status = PacketState::Status,
                                2 => {
                                    match proxy {
                                        0 => {}
                                        1 => {
                                            if let Some(bc_ip_forward) = BcIpForward::decode(
                                                handshake.server_address.clone(),
                                            ) {
                                                let _ = pk_send.send(Box::new(qexed_net::packet::packet_pool::QexedBcIpForward::new(bc_ip_forward)));
                                                // 暂时还没想好下来的逻辑,可以确定的是如果使用了代理
                                            } else {
                                                {
                                                    let mut packet_write =
                                                        packet_write.lock().await;
                                                    let _ = packet_write.shutdown().await;
                                                    break;
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                    status = PacketState::Login
                                }
                                3 => {
                                    // 谁tm告诉我这里是代理用的类型3？？？
                                    // bc服这个值是2.
                                    // qexed
                                }
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                },
                PacketState::Status => match pk.id() {
                    0x00 => {
                        if let Some(_) = pk
                            .as_any()
                            .downcast_ref::<qexed_net::packet::packet_pool::StatusRequest>()
                        {
                            let _ = pk_send.send(Box::new(QexedPingStatus::new()));
                        }
                    }
                    0x01 => {
                        if let Some(pingpk) = pk
                            .as_any()
                            .downcast_ref::<qexed_net::packet::packet_pool::PingRequest>()
                        {
                            let mut pk = qexed_net::packet::packet_pool::PingResponse::new();
                            pk.payload = pingpk.payload;
                            {
                                let _ = packet_write.lock().await.send(&pk).await;
                            }
                        }
                    }

                    _ => {}
                },
                PacketState::Login => match pk.id() {
                    0x00 => {
                        if let Some(loginpk) = pk
                            .as_any()
                            .downcast_ref::<qexed_net::packet::packet_pool::LoginStart>()
                        {
                            let config = qexed_config::get_global_config().unwrap();
                            if (!config.game.online_mode) || (proxy != 0) {
                                // 压缩设置数据包
                                // 
                                // if config.game.network_compression_threshold >= 0 {
                                //     let mut pk = LoginCompression::new();
                                //     pk.threshold = qexed_net::net_types::var_int::VarInt(
                                //         config.game.network_compression_threshold,
                                //     );
                                //     {
                                //         let mut packet_write = packet_write.lock().await;
                                //         let _ = packet_write.send(&pk).await;
                                //         packet_write.set_compression(true);
                                //         drop(packet_write);
                                //     }
                                // }
// 
                                // 登录成功数据包
                                let mut pk = qexed_net::packet::packet_pool::LoginSuccess::new();
                                pk.name = loginpk.player_name.clone();
                                pk.uuids = loginpk.player_uuid.clone();
                                player_name = loginpk.player_name.clone();
                                player_uuid = loginpk.player_uuid.clone();

                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(&pk).await;
                                    drop(packet_write);
                                }
                                continue;
                            } else {
                                let is_check_true =
                                    is_online(&loginpk.player_name, loginpk.player_uuid).await;
                                if is_check_true.is_err() {
                                    let mut pk = DisconnectLogin::new();
                                    pk.reason = json!({"text": "请使用正版《我的世界》账户登录","color": "red","bold": true});
                                    {
                                        let mut packet_write = packet_write.lock().await;
                                        let _ = packet_write.send(&pk).await;
                                        let _ = packet_write.shutdown().await;
                                        drop(packet_write);
                                    }
                                    break;
                                } else if is_check_true.unwrap() == false {
                                    let mut pk = DisconnectLogin::new();
                                    pk.reason = json!({"text": "请使用正版《我的世界》账户登录","color": "red","bold": true});
                                    {
                                        let mut packet_write = packet_write.lock().await;
                                        let _ = packet_write.send(&pk).await;
                                        let _ = packet_write.shutdown().await;
                                        drop(packet_write);
                                    }
                                    break;
                                }
                            }
                        }
                    }
                    // 0x02
                    0x03 => {
                        status = PacketState::Configuration;
                    }
                    _ => {}
                },
                PacketState::Configuration => {
                    match pk.id() {
                        0x00 => {
                            if let Some(pk) = pk
                        .as_any()
                        .downcast_ref::<qexed_net::packet::packet_pool::ClientInformationCtoS>(
                    ) {
                        // 暂时只处理这些,因为其他的暂时没用上
                        locale = pk.locale.clone();
                        view_distance = pk.view_distance;
                        // 发 SelectKnownPacks 数据包
                        let mut select_known_packs = qexed_net::packet::packet_pool::SelectKnownPacks::new();
                        select_known_packs.known_packs =vec![
                            qexed_net::packet::packet_pool::KnownPacks {
                                namespace: "minecraft".to_string(),
                                id: "core".to_string(),
                                version: "1.21.8".to_string(),
                            }
                        ];
                        {
                            let mut packet_write = packet_write.lock().await;
                            let _ = packet_write.send(&select_known_packs).await;
                            drop(packet_write);
                        }
                    }
                        }
                        0x02 => {
                            if let Some(pk) =
                                pk.as_any()
                                    .downcast_ref::<qexed_net::packet::packet_pool::PluginMessage>()
                            {
                                
                                let channel: &str = &pk.channel;
                                match channel {
                                    "minecraft:brand"=>{
                                        // let text = {
                                        //     // Create a BytesMut from the data
                                        //     let mut buf = bytes::BytesMut::new();
                                        //     buf.extend_from_slice(&pk.data);
                                        //     // Create a reader that borrows the buf
                                        //     let mut reader = qexed_net::packet::decode::PacketReader::new(Box::new(&mut buf));
                                        //     // Read the string and return it
                                        //     reader.string()
                                        // };
                                        // 
                                        let mut pk2 = qexed_net::packet::packet_pool::PluginMessageServer::new();
                                        pk2.channel = "minecraft:brand".to_owned();
                                        pk2.data = {
                                                 let mut buf = bytes::BytesMut::new();
                                                 let mut writer = qexed_net::packet::encode::PacketWriter::new(&mut buf);
                                                 // Read the string and return it
                                                 writer.string("Qexed");
                                                 buf.freeze().to_vec()
                                             };
                                        {
                                            let mut packet_write = packet_write.lock().await;
                                            let _ = packet_write.send(&pk2).await;
                                            drop(packet_write);
                                        }
                                    }
                                    _=>{
                                        log::info!("{:?}",pk);
                                    }
                                }
                                // 暂时不管,后面重新适配
                                // use rust_event::GLOBAL_EVENT_BUS;
                                // let bus = GLOBAL_EVENT_BUS.clone();
                                // drop(packet_socket);
                                // bus.emit::<qexed_core::event::plugin_message::RawPluginMessageEvent>((Arc::clone(&packet_socket_raw),pk.channel.clone(),pk.data.clone())).await;
                            }
                        }
                        0x03 => {
                            if let Some(_pk) = pk
                        .as_any()
                        .downcast_ref::<qexed_net::packet::packet_pool::FinishConfigurationCtoS>(
                    ) {
                        // 切换到play状态
                        status = PacketState::Play;
                    }
                        }
                        0x07 => {
                            if let Some(_pk) = pk
                        .as_any()
                        .downcast_ref::<qexed_net::packet::packet_pool::SelectKnownPacksCtoS>(
                            ) {
                        // 处理已知包
                        // 对抗注册
                        let pks = qexed_core::registry::get_registry_data_packets();
                        for p in pks {
                            if let Some(p2) = p.as_any().downcast_ref::<qexed_net::packet::packet_pool::RegistryData>() {
                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(p2).await;
                                    drop(packet_write);
                                }
                            }
                        }
                        // 发送 UpdateTags 数据包
                        if let Some(p2) = qexed_core::update_tags::get_update_tags_packet().as_any().downcast_ref::<qexed_net::packet::packet_pool::UpdateTags>() {
                            {
                                let mut packet_write = packet_write.lock().await;
                                let _ = packet_write.send(p2).await;
                                drop(packet_write);
                            }
                        }
                        let entity_result = server.alloc_entity_id.lock().await.get();
                        if entity_result.is_err() {
                            log::error!("获取实体ID失败");
                            // 发送disconnected 数据包,这里暂时没写
                            // todo: 需要完善
                            //
                            {
                                let mut packet_write = packet_write.lock().await;
                                let _ = packet_write.shutdown().await;
                                drop(packet_write);
                            }
                            break;
                        }
                        
                        entity_id = entity_result.unwrap();
                        let db = {
                            server.mongo_pool.lock().await.default_db()
                        };
                        
                        player_conn_db = match qexed_core::biology::player::Player::load_or_create(&db,player_uuid).await {
                            Result::Ok(player) => player,
                            Err(e) => {
                                log::error!("加载或创建玩家失败: {:?}", e);
                                // 发送disconnected 数据包,这里暂时没写
                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.shutdown().await;
                                    drop(packet_write);
                                }
                                break;
                            }
                        };
                        player_conn_db.entity_id = entity_id;
                        player_conn_db.username = player_name.clone();
                        player_conn_db.is_online = true;
                        player_conn_db.locale = locale.clone();
                        player_conn_db.view_distance = view_distance;

                        // 发送 FinishConfigurationStoC 数据包
                        let finish_configuration = qexed_net::packet::packet_pool::FinishConfigurationStoC::new();
                        {
                            let mut packet_write = packet_write.lock().await;
                            let _ = packet_write.send(&finish_configuration).await;
                            drop(packet_write);
                        }
                        // 发送 LoginPlay 数据包
                        let mut login_play = qexed_net::packet::packet_pool::LoginPlay::new();
                        login_play.entity_id = entity_id;
                        login_play.is_hardcore = false;// 硬核模式对我们暂时没啥用
                        login_play.dimension_names = vec!["minecraft:overworld".to_string(),"minecraft:the_end".to_string(),"minecraft:the_nether".to_string()];
                        {
                            let config = server.config.lock().await;
                            login_play.max_player = qexed_net::net_types::var_int::VarInt(config.game.max_player as i32);
                            login_play.view_distance = qexed_net::net_types::var_int::VarInt(config.game.chunk_render_distance as i32);
                            login_play.simulation_distance = qexed_net::net_types::var_int::VarInt(config.game.chunk_render_distance as i32);
                            drop(config);
                        }
                        login_play.reduced_debug_info = false; // 减少调试信息
                        login_play.enable_respawn_screen = false; // 启用重生界面
                        // TODO: 这里需要后续代码实现,这里暂时快速开发不做设置兼容
                        login_play.do_limited_crafting = false; // 限制制作，Doc都说没使用那就不管
                        login_play.dimension_type = VarInt(0); // 维度类型,暂时不管
                        login_play.dimension_name = "minecraft:overworld".to_string();
                        // 不显示哈希
                        login_play.hashed_seed = 0;
                        // 游戏模式,暂时只写生存,后面支持
                        login_play.game_mode = 0; // 0:生存,1:创造,2:冒险,3:旁观
                        login_play.previous_game_mode = -1; // 上一个游戏模式,暂时不管
                        login_play.is_debug = false; // 是否调试模式
                        login_play.is_flat = false; // 是否平坦世界
                        login_play.has_death_location = false; // 是否有死亡位置
                        login_play.portal_cooldown = qexed_net::net_types::var_int::VarInt(0); // 传送门冷却时间
                        login_play.sea_level = qexed_net::net_types::var_int::VarInt(63); // 海平面高度
                        login_play.enforces_secure_chat = false; // 强制安全聊天
                        {
                            let mut packet_write = packet_write.lock().await;
                            let _ = packet_write.send(&login_play).await;
                            drop(packet_write);
                        }
                        // Player::load_by_uuid(
                        // let collection: Collection<Player> = db.collection("players");
                        // let p = mongo_pool.lock().await;
                        // 保存数据库
                        player_conn_db.save(&db).await.unwrap();
                        // 传送玩家到指定位置
                        let mut pp = PlayerPosition::new();
                        teleport_id_i32 = 1;
                        pp.teleport_id = qexed_net::net_types::var_int::VarInt(teleport_id_i32);
                        // 暂时不管
                        // player_map.lock().await.insert(player_conn.uuid, Arc::clone(&player_conn_raw));
                        {
                            let mut packet_write = packet_write.lock().await;
                            let _ = packet_write.send(&pp).await;
                            drop(packet_write);
                        }
                        log::info!("进服数据包已发送")

                    }
                        }
                        _ => {
                            // log::info!("未知的数据包与内容:{:?}", packet.clone());
                        }
                    }
                }
                PacketState::Play => match pk.id() {
                    0x00 => {
                        // 玩家在接受服务端后的tp逻辑,我们这里显然是登录逻辑的继续。

                        if let Some(pk) = pk
                            .as_any()
                            .downcast_ref::<qexed_net::packet::packet_pool::AcceptTeleportation>(
                        ) {
                            // if !first_tp {
                            //     first_tp = true
                            // }
                            // 暂时没想好如果失败的逻辑
                            // if pk.teleport_id == qexed_net::net_types::var_int::VarInt(teleport_id_i32){
                            //
                            // }
                        }
                    }
                    0x0c => {
                        if let Some(_pk) =
                            pk.as_any()
                                .downcast_ref::<qexed_net::packet::packet_pool::ChunkBatchStart>()
                        {
                            // 处理 ChunkBatchStart 数据包
                            // log::info!("ChunkBatchStart 数据包: {:?}", pk);
                        }
                    }
                    0x1E => {
                        if let Some(_pk) =
                            pk.as_any()
                                .downcast_ref::<qexed_net::packet::packet_pool::MovePlayerPosRot>()
                        {
                            // 处理 MovePlayerPosRot 数据包
                            let mut ge = GameEvent::new();
                            ge.event = 13;
                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(&ge).await;
                                    drop(packet_write);
                                }
                            // 构建 SetChunkCacheCenter 数据包
                            let sccc = qexed_net::packet::packet_pool::SetChunkCacheCenter::new();
                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(&sccc).await;
                                    drop(packet_write);
                                }
                            // 发送玩家附近区块
                            let radius ={
                                server.config.lock().await.game.chunk_render_distance as i32
                            };
                            let mut chunks_pos: Vec<(i32, i32)>=vec![];
                            for x in -radius..=radius {
                                for z in -radius..=radius {
                                    chunks_pos.push((x,z));
                                    // 创建空区块
                                    let p_q =
                                        LevelChunkWithLight {
                                            chunk_x: x,
                                            chunk_z: z,
                                            data: qexed_net::net_types::chunk::Chunk {
                                                // 高度图 - 使用修复后的高度图
                                                heightmaps: create_heightmaps(),
                                                // 空的区块数据 - 使用修复后的编码函数
                                                data: encode_empty_chunk_data_1_21(),
                                                // 无方块实体
                                                block_entities: vec![],
                                            },
                                            light:create_light_data_for_all_sections(),// qexed_net::net_types::light::Light {
                                            //     // 空的光照掩码
                                            //     sky_light_mask:
                                            //         qexed_net::net_types::bitset::Bitset(vec![]),
                                            //     block_light_mask:
                                            //         qexed_net::net_types::bitset::Bitset(vec![]),
                                            //     empty_sky_light_mask:
                                            //         qexed_net::net_types::bitset::Bitset(vec![]),
                                            //     empty_block_light_mask:
                                            //         qexed_net::net_types::bitset::Bitset(vec![]),
                                            //     // 空的照明数据
                                            //     sky_light_arrays: vec![],
                                            //     block_light_arrays: vec![],
                                            // },
                                        };

                                    // 发送数据包
                                    {
                                        let mut packet_write = packet_write.lock().await;
                                        let _ = packet_write.send(&p_q).await;
                                        drop(packet_write);
                                    }
                                }
                            }
                            is_login_finish = true;
                            // 登录完成后将玩家对象移交给第三线程处理
                            let _ = pk_send.send(Box::new(qexed_net::packet::packet_pool::QexedPlayerJoin::new(
                                player_uuid,
                                entity_id,
                                locale.clone(),
                                radius.try_into().unwrap(),
                                chunks_pos,
                            )));
                            let pw = Arc::clone(&packet_write);
                            let ps = pk_send.clone();
                            tokio::spawn(async move {
                                qexed_core::event::join_server::alive_fn(ps,pw).await
                            });
                            // let players = Arc::clone(&players_raw);
                            // *players.lock().await += 1;
                            // drop(players);
                            // is_login_finish = true;
                            // let mut player_conn = player_conn_raw.lock().await;
                            // log::info!(
                            //     "玩家 {}[{}] 加入了游戏",
                            //     player_conn.username,
                            //     player_conn.uuid
                            // );
                            // player_conn.conn = Some(Arc::clone(&packet_socket_raw));
                            // drop(player_conn);
                        }
                    }
                    _ => {
                        // log::info!("未知的数据包与内容:{:?}", packets.clone());
                    }
                },
                _ => {}
            }
        }
    }
    if is_login_finish{
        let _ = pk_send.send(Box::new(qexed_net::packet::packet_pool::QexedPlayerExit::new(
            player_uuid,
        )));
// QexedPacket!(QexedPlayerJoin{
//     pub player:Uuid,
//     pub ip:String,
// },4098);
// QexedPacket!(QexedPlayerExit{
//     pub player:Uuid,
//     pub ip:String,
// },4099);        
    }
    // 网络断开数据包(特殊)
    // 构建:pass
    // let pk = xxx;
    // let _ = pk_send.send(pk);
    // 释放发送
    drop(pk_send);
    Ok(())
}
async fn packet_event(
    mut rx: tokio::sync::mpsc::UnboundedReceiver<Box<dyn Packet>>,
    pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
    packet_write: Arc<Mutex<qexed_net::PacketSend>>, // status: Arc<PacketState>,
    server: Arc<Server>,
    socketaddr: std::net::SocketAddr,
) -> anyhow::Result<()> {
    let mut player_conn: Arc<qexed_core::biology::player::Player> = Arc::new(qexed_core::biology::player::Player::new());
    let mut entity_id: i32=-1;
    let mut chunks_pos: Vec<(i32, i32)>=vec![];
    let mut view_distance:i8=10;
    while let Some(pk) = rx.recv().await {
        // 我们可以保证,这里的数据包要么是Qexed内部事件数据包,要么是play阶段数据包
        match pk.id() {
            // 玩家命令数据包
            6 =>{
                if let Some(cmd) =
                    pk.as_any()
                        .downcast_ref::<qexed_net::packet::packet_pool::ChatCommand>()
                {
                    if cmd.message=="players"{
                        let mut player_packet = qexed_net::packet::packet_pool::SystemChat::new();
                        let players = { server.players.load(std::sync::atomic::Ordering::SeqCst) };
                        let text = format!("在线玩家数:{}",players);
                            player_packet.content=crab_nbt::nbt!("root nbt_inner name", {
                                "text": text,
                            });
                        
                        {
                            let mut pw =packet_write.lock().await;
                            let _ = pw.send(&player_packet).await;
                            drop(pw);
                        }
                    }
                }
            },
            // 玩家聊天数据包
            8 =>{
                if let Some(chat) =
                    pk.as_any()
                        .downcast_ref::<qexed_net::packet::packet_pool::ChatMessageCtS>()
                {
                    // 暂时还没想好这个数据包干什么
                    log::info!("[玩家消息] <{}> {}",player_conn.username.clone(),chat.message);
                    // qexed_net::packet::packet_pool::PlayerChatStC::new();
                    let mut player_packet = qexed_net::packet::packet_pool::SystemChat::new();
                    let text = format!("<{}> {}",player_conn.username.clone(),chat.message);
                    player_packet.content=crab_nbt::nbt!("root nbt_inner name", {
                        "text": text,
                    });
                    server.send_gloabl_packet(Box::new(QexedGlobalSystemMessage::new(player_packet))).await;
                }
            }
            // 玩家移动数据包
            0x1D => {
                if let Some(pk_move) = pk.as_any().downcast_ref::<qexed_net::packet::packet_pool::MovePlayerPos>(){
                    let (load_chunk,delete_chunk) =get_need_update_chunk(&chunks_pos,view_distance,pk_move.x,pk_move.z);
                
                    // 处理删除的区块
                    // 将 delete_chunk 转换为 HashSet 以便快速查找
                    let delete_set: std::collections::HashSet<(i32, i32)> = delete_chunk.into_iter().collect();

                    // 使用 retain 方法一次性处理所有需要删除的区块
                    let mut removed_chunks = Vec::new();
                    chunks_pos.retain(|chunk| {
                        if delete_set.contains(chunk) {
                            removed_chunks.push(*chunk);
                            false // 返回 false 表示不保留该元素
                        } else {
                            true  // 返回 true 表示保留该元素
                        }
                    });

                    // 处理被删除的区块，发送数据包
                    for chunk in removed_chunks {
                        let p_q = UnloadChunk {
                            chunk_x: chunk.0,
                            chunk_z: chunk.1,
                        };

                        // 发送数据包
                        {
                            let mut packet_write = packet_write.lock().await;
                            let _ = packet_write.send(&p_q).await;
                            drop(packet_write);  // 不需要显式 drop，作用域结束会自动释放
                        }
                    }
                    // 处理要加入的区块
                    for chunk in load_chunk{
                        chunks_pos.push((chunk.0,chunk.1));
                        // 创建空区块
                        let p_q =
                            LevelChunkWithLight {
                                chunk_x: chunk.0,
                                chunk_z: chunk.1,
                                data: qexed_net::net_types::chunk::Chunk {
                                    // 高度图 - 使用修复后的高度图
                                    heightmaps: create_heightmaps(),
                                    // 空的区块数据 - 使用修复后的编码函数
                                    data: encode_empty_chunk_data_1_21(),
                                    // 无方块实体
                                    block_entities: vec![],
                                },
                                light:create_light_data_for_all_sections(),
                            };

                        // 发送数据包
                        {
                            let mut packet_write = packet_write.lock().await;
                            let _ = packet_write.send(&p_q).await;
                            drop(packet_write);
                        }
                    }
                    
                }                       
            },// Box::new(crate::packet::packet_pool::MovePlayerPos::new()),
            // 玩家移动数据包
            0x1E => {
                if let Some(pk_move) = pk.as_any().downcast_ref::<qexed_net::packet::packet_pool::MovePlayerPosRot>(){
                    let (load_chunk,delete_chunk) =get_need_update_chunk(&chunks_pos,view_distance,pk_move.x,pk_move.z);
                    // log::info!("原区块:{:?},即将读取的区块:{:?},删除的区块:{:?}",chunks_pos.clone(),load_chunk.clone(),delete_chunk.clone());
                    // 处理删除的区块
                    // 将 delete_chunk 转换为 HashSet 以便快速查找
                    let delete_set: std::collections::HashSet<(i32, i32)> = delete_chunk.into_iter().collect();
                    
                    // 使用 retain 方法一次性处理所有需要删除的区块
                    let mut removed_chunks = Vec::new();
                    chunks_pos.retain(|chunk| {
                        if delete_set.contains(chunk) {
                            removed_chunks.push(*chunk);
                            false // 返回 false 表示不保留该元素
                        } else {
                            true  // 返回 true 表示保留该元素
                        }
                    });

                    // 处理被删除的区块，发送数据包
                    for chunk in removed_chunks {
                        let p_q = UnloadChunk {
                            chunk_x: chunk.0,
                            chunk_z: chunk.1,
                        };

                        // 发送数据包
                        {
                            let mut packet_write = packet_write.lock().await;
                            let _ = packet_write.send(&p_q).await;
                            // drop(packet_write);  // 不需要显式 drop，作用域结束会自动释放
                        }
                    }
                    // 处理要加入的区块
                    for chunk in load_chunk{
                        chunks_pos.push((chunk.0,chunk.1));
                        // 创建空区块
                        let p_q =
                            LevelChunkWithLight {
                                chunk_x: chunk.0,
                                chunk_z: chunk.1,
                                data: qexed_net::net_types::chunk::Chunk {
                                    // 高度图 - 使用修复后的高度图
                                    heightmaps: create_heightmaps(),
                                    // 空的区块数据 - 使用修复后的编码函数
                                    data: encode_empty_chunk_data_1_21(),
                                    // 无方块实体
                                    block_entities: vec![],
                                },
                                light:create_light_data_for_all_sections(),
                            };

                        // 发送数据包
                        {
                            let mut packet_write = packet_write.lock().await;
                            let _ = packet_write.send(&p_q).await;
                            drop(packet_write);
                        }
                    }
                }
            },// Box::new(crate::packet::packet_pool::MovePlayerPosRot::new()),
            // Qexed 内部事件数据包:玩家 ping 查询
            4096 => {
                let mut pk = qexed_net::packet::packet_pool::StatusResponse::new();
                let players = { server.players.load(std::sync::atomic::Ordering::SeqCst) };
                let json_response =
                    qexed_core::utils::build_server_status::build_server_status(players);
                if json_response.is_err() {
                    log::error!(
                        "客户端 {}:{} 数据包构建失败",
                        { socketaddr.ip() },
                        { socketaddr.port() }
                    );
                    return Err(json_response.expect_err("查询数据包构建失败"));
                }
                pk.json_response = json_response.unwrap();
                {
                    let mut packet_write = packet_write.lock().await;
                    let _ = packet_write.send(&pk).await;
                }
            }
            // Qexed 内部事件数据包:玩家BC登录，Ip透传
            4097 => {
                if let Some(bc_ip_forward) =
                    pk.as_any()
                        .downcast_ref::<qexed_net::packet::packet_pool::QexedBcIpForward>()
                {
                    // 暂时还没想好这个数据包干什么
                }
            }
            // Qexed 内部事件数据包:玩家进服
            4098 => {
                if let Some(playerjoin) = pk.as_any().downcast_ref::<qexed_net::packet::packet_pool::QexedPlayerJoin>(){
                    {
                        
                        let counter = Arc::clone(&server.players);
                        counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        {
                            let db = {
                                server.mongo_pool.lock().await.default_db()
                            };
                                // 异步读取player_conn,涉及读写锁加锁
                            player_conn = match qexed_core::biology::player::Player::load_or_create(&db,playerjoin.player).await {
                                Result::Ok(player) => Arc::new(player),
                                Err(e) => {
                                    log::error!("加载或创建玩家失败: {:?}", e);
                                    // 发送disconnected 数据包,这里暂时没写
                                    {
                                        let mut packet_write = packet_write.lock().await;
                                        let _ = packet_write.shutdown().await;
                                        drop(packet_write);
                                    }
                                    break;
                                }
                            };
                            log::info!("玩家 {}[{}] 进入服务器",player_conn.username.clone(),playerjoin.player);
                        }
                        
                        let mut player_packet = qexed_net::packet::packet_pool::SystemChat::new();
                        let text = format!("{} 加入了服务器",player_conn.username.clone());
                        player_packet.content=crab_nbt::nbt!("root nbt_inner name", {
                            "text": text,
                            "color":"yellow"
                        });
                        server.add_player(player_conn.uuid, pk_send.clone()).await;
                        entity_id = playerjoin.entity_id;
                        chunks_pos = playerjoin.chunks_pos.clone();
                        view_distance = playerjoin.view_distance;
                        // 获取监听管道
                        let pk_send2 = pk_send.clone();
                        let gl = server.get_global_listen().await;
                        tokio::spawn(async move{
                            packet_global_event(pk_send2,gl).await;
                        });
                        server.send_gloabl_packet(Box::new(QexedGlobalSystemMessage::new(player_packet))).await;
                    }
                }
            }
            // Qexed 内部事件数据包:玩家退服
            4099 => {
                if let Some(playerexit) = pk.as_any().downcast_ref::<qexed_net::packet::packet_pool::QexedPlayerExit>(){
                    {
                        let counter = Arc::clone(&server.players);
                        counter.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                        let player = Arc::clone(&player_conn);
                        log::info!("玩家 {}[{}] 离开服务器",player.username,playerexit.player);
                    }
                    {
                        let db = {
                            server.mongo_pool.lock().await.default_db()
                        };
                        player_conn.save(&db).await.unwrap();
                    }
                    let mut player_packet = qexed_net::packet::packet_pool::SystemChat::new();
                        let text = format!("{} 退出了服务器",player_conn.username.clone());
                        player_packet.content=crab_nbt::nbt!("root nbt_inner name", {
                            "text": text,
                            "color":"yellow"
                        });
                    server.remove_player(player_conn.uuid).await;
                    rx.close();
                    server.send_gloabl_packet(Box::new(QexedGlobalSystemMessage::new(player_packet))).await;
                }
            }
            // Qexed 内部事件数据包:alive_id 更新事件,暂时不管
            4100 =>{

            }
            // Qexed 内部事件数据包:全局玩家进退服事件
            4101=>{
                if let Some(globalsystem_chat) = pk.as_any().downcast_ref::<qexed_net::packet::packet_pool::QexedGlobalSystemMessage>(){
                    {
                        let mut pw =packet_write.lock().await;
                        let _ = pw.send(&globalsystem_chat.system_chat).await;
                        drop(pw);
                    }
                }
            }
            // Qexed 内部事件数据包:全局时间更新事件
            4102=>{
                if let Some(gloabl_time_update) = pk.as_any().downcast_ref::<qexed_net::packet::packet_pool::QexedGloablTimeUpdate>(){
                    {
                        let mut pw =packet_write.lock().await;
                        let _ = pw.send(&gloabl_time_update.set_time).await;
                        drop(pw);
                    }
                }            
            }
            _ => {
                // log::info!("Other:{:?}", pk);
            }
        }
        // let mut pk = qexed_net::packet::packet_pool::StatusResponse::new();
        // let players = Arc::clone(&players_raw);
        // let json_response =
        //     qexed_core::utils::build_server_status::build_server_status(
        //         *players.lock().await,
        //     );
        // drop(players);
        // if json_response.is_err() {
        //     log::error!(
        //         "客户端 {}:{} 数据包解析错误",
        //         socketaddr.ip(),
        //         socketaddr.port()
        //     );
        //     return;
        // }
        // pk.json_response = json_response.unwrap();
        // let _ = packet_socket.send(&pk).await;
    }
    Ok(())
}
async fn packet_global_event(
    pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
    mut rx: broadcast::Receiver<Box<dyn Packet>> // 需改为可变引用
) {
    loop {
        match rx.recv().await { // 返回 Result 类型
            std::result::Result::Ok(pk) => {
                // 发送成功接收的数据包
                if pk_send.send(pk).is_err() {
                    // eprintln!("pk_send 接收端已关闭，终止任务");
                    break; // 通道关闭，退出循环
                }
            }
            Err(broadcast::error::RecvError::Lagged(n)) => {
                // 处理滞后：跳过丢失的消息或记录警告
                log::warn!("跳过 {} 条滞后消息", n);
            }
            Err(broadcast::error::RecvError::Closed) => {
                // 通道已关闭，退出循环
                break;
            }
        }
    }
}
// 下阶段登录检查(是否需要正版验证)
async fn is_online(player: &String, uuids: uuid::Uuid) -> Result<bool, anyhow::Error> {
    let config = qexed_config::get_global_config()?;
    if !config.game.online_mode {
        return Ok(true);
    };
    // 检查player是否使用uuid v3生成的,是的话绝对是盗版用户
    if let Some(version) = uuids.get_version() {
        if version != uuid::Version::Random {
            return Ok(false);
        }
    }

    // 2. 检查是否是离线模式特征 (前8字节全零)
    let bytes = uuids.as_bytes();
    if bytes[0..8] == [0; 8] {
        return Ok(false);
    }
    let user_data = query_mojang_for_usernames(uuids).await;
    if user_data.is_err() {
        return Ok(false);
    }
    if *player != user_data.unwrap().name {
        return Ok(false);
    }
    return Ok(true);
}
// 构建符合协议的状态响应

// 为 Minecraft 1.21.8 编码空区块数据
fn encode_empty_chunk_data_1_21() -> Vec<u8> {
    let mut data = Vec::new();

    // 1.21.8 使用 24 个区块段落 (从 y=-64 到 y=319)
    for d in 0..24 {
        // 段落非空气方块数量为 0
        // 段落非空气方块数量为 0
        if d == 0 {
            data.extend_from_slice(&256i16.to_be_bytes());
        } else {
            data.extend_from_slice(&0i16.to_be_bytes());
        }       

        // 方块状态
        if d == 0 {
            // 第一个段落有基岩和空气两种方块
            let bits_per_block = 4; // 需要至少4位来表示0-15的索引
            data.push(bits_per_block as u8);

            // 调色板长度 - 使用 VarInt 编码
            data.extend(encode_var_int(16)); // 需要定义16个调色板条目

            // 定义所有可能的调色板条目（0-15）
            for i in 0..16 {
                if i == 1 {
                    // 索引1对应基岩
                    data.extend(encode_var_int(1));
                } else {
                    // 其他索引对应空气
                    data.extend(encode_var_int(0));
                }
            }
        } else {
            // 其他段落只有空气方块
            let bits_per_block = 1; // 只需要1位，因为只有空气
            data.push(bits_per_block as u8);

            // 调色板长度 - 使用 VarInt 编码
            data.extend(encode_var_int(1));

            // 空气方块的 ID
            data.extend(encode_var_int(0));
        }       

        // 计算需要多少个 long 来存储 4096 个方块
        let bits_per_block = if d == 0 { 4 } else { 1 };
        let blocks_per_long = 64 / bits_per_block;
        let num_longs = (4096 + blocks_per_long - 1) / blocks_per_long;     

        // 设置方块数据
        if d == 0 {
            // 第一个段落: 最底层是基岩 (索引1)，其余是空气 (索引0)
            for i in 0..num_longs {
                let mut long_value = 0i64;

                // 每个long包含多个方块
                for j in 0..blocks_per_long {
                    let block_index = i * blocks_per_long + j;

                    // 检查这个方块是否在最底层 (y=-64)
                    if block_index < 256 {
                        // 最底层方块是基岩 (调色板索引1)
                        long_value |= 1 << (j * bits_per_block);
                    }
                    // 其他方块保持为0 (空气，调色板索引0)
                }

                data.extend_from_slice(&long_value.to_be_bytes());
            }
        } else {
            // 其他段落: 所有方块都是空气 (调色板索引 0)
            for _ in 0..num_longs {
                data.extend_from_slice(&0i64.to_be_bytes());
            }
        }


        // 生物群系数据
        // 使用调色板模式，只有一个生物群系
        let bits_per_biome = 1; // 只需要 1 位，因为只有一种生物群系
        data.push(bits_per_biome as u8);

        // 生物群系调色板长度 - 使用 VarInt 编码
        data.extend(encode_var_int(1));

        // 平原生物群系的 ID
        data.extend(encode_var_int(1));

        // 计算需要多少个 long 来存储 64 个生物群系 (4x4x4)
        let biomes_per_long = 64 / bits_per_biome;
        let num_biome_longs = (64 + biomes_per_long - 1) / biomes_per_long;

        // 所有生物群系都是平原 (调色板索引 0)
        for _ in 0..num_biome_longs {
            data.extend_from_slice(&0i64.to_be_bytes());
        }
    }
    data
}
fn create_heightmaps() -> Vec<qexed_net::net_types::heightmap::Heightmaps> {
    vec![
        qexed_net::net_types::heightmap::Heightmaps {
            type_id: VarInt(0), // MOTION_BLOCKING
            // 高度图应该包含 256 个值（16x16），每个值是一个 VarLong
            // 对于空区块，所有高度都是世界底部（-64）
            data: vec![0; 37], // 这个大小可能需要调整
        },
        qexed_net::net_types::heightmap::Heightmaps {
            type_id: VarInt(1), // WORLD_SURFACE
            data: vec![0; 37],  // 这个大小可能需要调整
        },
    ]
}
fn encode_var_int(value: i32) -> Vec<u8> {
    let mut value = value as u32;
    let mut buf = Vec::new();
    loop {
        if value & !0x7F == 0 {
            buf.push(value as u8);
            break;
        } else {
            buf.push((value as u8 & 0x7F) | 0x80);
            value >>= 7;
        }
    }
    buf
}
fn create_light_data_for_all_sections() -> qexed_net::net_types::light::Light {
    let total_sections = 24; // 从 y=-64 到 y=319
    
    // 1. 设置光照掩码 - 所有段落都需要更新光照
    let mut sky_light_mask = Bitset(vec![0; (total_sections + 63) / 64]);
    let mut block_light_mask = Bitset(vec![0; (total_sections + 63) / 64]);
    
    // 设置所有段落
    for i in 0..total_sections {
        let index = i / 64;
        let bit = i % 64;
        sky_light_mask.0[index] |= 1 << bit;
        block_light_mask.0[index] |= 1 << bit;
    }
    
    // 2. 空光照掩码设置为空（没有段落被标记为空）
    let empty_sky_light_mask = Bitset(vec![0; (total_sections + 63) / 64]);
    let empty_block_light_mask = Bitset(vec![0; (total_sections + 63) / 64]);
    
    // 3. 创建光照数据 - 为每个段落创建光照数据
    let mut sky_light_arrays = Vec::new();
    let mut block_light_arrays = Vec::new();
    
    for _ in 0..total_sections {
        let mut sky_light_data = vec![0u8; 2048];
        let mut block_light_data = vec![0u8; 2048];
        
        // 设置全部方块为最大方块光照 (15)
        for i in 0..2048 {
            block_light_data[i] = 0xFF; // 每个字节存储两个15值 (0xF = 15)
            // 同时设置天空光照为最大值
            sky_light_data[i] = 0xFF;
        }
        
        sky_light_arrays.push(sky_light_data);
        block_light_arrays.push(block_light_data);
    }
    
    // 4. 返回Light结构体
    qexed_net::net_types::light::Light {
        sky_light_mask,
        block_light_mask,
        empty_sky_light_mask,
        empty_block_light_mask,
        sky_light_arrays,
        block_light_arrays,
    }
}

/// 更新玩家位置，获取要加载和卸载的区块
pub fn get_need_update_chunk(
    chunks_pos: &[(i32, i32)],
    view_distance: i8,
    x: f64,
    z: f64
) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {

    
    // println!("玩家区块坐标: ({}, {})", chunk_x, chunk_z);
    
    // 2. 计算新的区块范围（确保视图距离有效）
    let view_distance = view_distance.max(0) as i32;
    if view_distance == 0 {
        // println!("警告：视图距离为0，不会加载任何区块");
        return (Vec::new(), Vec::new());
    }
    // 1. 计算玩家当前区块坐标（确保正确处理0值）
    // 更安全的方式（处理负坐标）：
    let chunk_x = if x >= 0.0 { 
        (x / 16.0).floor() as i32 
    } else { 
        (x / 16.0).ceil() as i32 
    };
    let chunk_z = if z >= 0.0 { 
        (z / 16.0).floor() as i32 
    } else { 
        (z / 16.0).ceil() as i32 
    };
    let min_x = chunk_x - view_distance;
    let max_x = chunk_x + view_distance;
    let min_z = chunk_z - view_distance;
    let max_z = chunk_z + view_distance;
    

    // 3. 生成新的区块集合
    let mut new_chunks_set = HashSet::new();
    for x in min_x..=max_x {
        for z in min_z..=max_z {
            new_chunks_set.insert((x, z));
        }
    }

    // 4. 当前已加载区块集合
    let current_chunks_set: HashSet<(i32, i32)> = chunks_pos.iter().copied().collect();

    
    // 5. 计算需要加载的区块（在新集合中但不在当前集合中）
    let load_chunk: Vec<(i32, i32)> = new_chunks_set
        .difference(&current_chunks_set)
        .copied()
        .collect();
    
    // 6. 计算需要卸载的区块（在当前集合中但不在新集合中）
    let delete_chunk: Vec<(i32, i32)> = current_chunks_set
        .difference(&new_chunks_set)
        .copied()
        .collect();
    

    
    if load_chunk.is_empty() && delete_chunk.is_empty() {

    } else {
                // 0. 记录输入参数
        println!("输入参数:");
        // println!("  view_distance: {}", view_distance);
        println!("  x: {:.6}, z: {:.6}", x, z);
        // println!("  chunks_pos: {:?}", chunks_pos);
        println!("新区块范围: X[{}, {}], Z[{}, {}]", min_x, max_x, min_z, max_z);
        println!("新区块数量: {}", new_chunks_set.len());
        println!("当前区块数量: {}", current_chunks_set.len());
        // 7. 详细日志
        println!("需要加载的区块数量: {}", load_chunk.len());
        println!("需要卸载的区块数量: {}", delete_chunk.len());
    }
    
    // 8. 返回结果
    (load_chunk, delete_chunk)
}