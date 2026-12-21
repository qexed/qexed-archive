use std::sync::Arc;

use qexed_packet::version::v772::status::PacketState;


impl super::Server {
    pub async fn packet_listen(
        self: Arc<Self>,
        mut rx: tokio::sync::mpsc::UnboundedReceiver<Vec<u8>>,
        pk_send: tokio::sync::mpsc::UnboundedSender<Box<dyn qexed_net::net_types::packet::Packet>>,
        packet_write: Arc<tokio::sync::Mutex<qexed_net::PacketSend>>, // status: Arc<PacketState>,
        socketaddr: std::net::SocketAddr,
    ) -> anyhow::Result<()> {
        let mut status = PacketState::Handshaking;
        let server = Arc::clone(&self);
        let proxy = { server.config.lock().await.game.proxy };
        let mut player_name: String = "无名".to_string().to_owned();
        let mut player_uuid: uuid::Uuid = uuid::Uuid::nil();
        let mut locale: String = "zh_cn".to_owned();
        let mut view_distance: i8 = 12;
        
        while let Some(message) = rx.recv().await {
            if message.len()==0{
                break;
            }
            // log::info!("{:?}", message);
            let pk = qexed_packet::version::v772::read_packet(message.clone(), status)?;
            // log::info!("{:?}", pk);
            match status {
                PacketState::Handshaking => match pk.id() {
                    0x00 => {
                        if let Some(handshake) =
                            pk.as_any()
                                .downcast_ref::<qexed_packet::version::v772::client::handshaking::set_protocol::SetProtocol>()
                        {
                            match handshake.next_state.0 {
                                1 => status = PacketState::Status,
                                2 => {
                                    match proxy {
                                        0 => {}
                                        1 => {
                                            if let Some(_bc_ip_forward) = qexed_core::utils::bc_ip_forward::BcIpForward::decode(
                                                handshake.server_host.clone(),
                                            ) {
                                                // let _ = pk_send.send(Box::new(qexed_net::packet::packet_pool::QexedBcIpForward::new(bc_ip_forward)));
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
                                _ => {}
                            }
                        }
                    }
                    _ => {}
                },
                PacketState::Status => qexed_packet_macros::packet_match!(pk,
                    qexed_packet::version::v772::client::status,
                    {
                        case! ID_PingStart =>
                            ping_start::PingStart as _packet {
                            let server = Arc::clone(&server);
                            let pw = Arc::clone(&packet_write);
                            server.services.ping_response(pw).await;
                        }
                        case! ID_Ping =>
                            ping::Ping as packet {
                            let mut response_pk = qexed_packet::version::v772::server::status::ping::Ping::default();
                            response_pk.time = packet.time;
                            let _ = packet_write.lock().await.send(&response_pk).await;
                        }
                        default! {
                            log::warn!("Unknown packet ID in Status state: {}", pk.id());
                        }
                    }
                ),
                PacketState::Login => qexed_packet_macros::packet_match!(pk,
                    qexed_packet::version::v772::client::login,
                    {
                        case! ID_LoginStart =>
                            login_start::LoginStart as loginpk {
                            let config = qexed_config::get_global_config().unwrap();
                            if config.game.proxy==0{
                                if config.game.network_compression_threshold >= 0 {
                                    let mut pk = qexed_packet::version::v772::server::login::compress::Compress::default();
                                    pk.threshold = qexed_net::net_types::var_int::VarInt(
                                        config.game.network_compression_threshold,
                                    );
                                    {
                                        let mut packet_write = packet_write.lock().await;
                                        let _ = packet_write.send(&pk).await;
                                        packet_write.set_compression(true);
                                        drop(packet_write);
                                    }
                                }
                            }
                            if !config.game.online_mode {
                                let mut pk = qexed_packet::version::v772::server::login::success::Success::default();
                                pk.username = loginpk.username.clone();
                                pk.uuid = loginpk.player_uuid.clone();
                                player_name = loginpk.username.clone();
                                player_uuid = loginpk.player_uuid.clone();

                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(&pk).await;
                                    drop(packet_write);
                                }
                                continue;
                            }
                            let is_check_true =
                                qexed_core::online::is_online(&loginpk.username, loginpk.player_uuid).await;
                            if is_check_true.is_err() {
                                let mut pk = qexed_packet::version::v772::server::login::disconnect::Disconnect::default();
                                pk.reason = serde_json::json!({"text": "请使用正版《我的世界》账户登录","color": "red","bold": true});
                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(&pk).await;
                                    let _ = packet_write.shutdown().await;
                                    drop(packet_write);
                                }
                                break;
                            } else if is_check_true.unwrap() == false {
                                let mut pk = qexed_packet::version::v772::server::login::disconnect::Disconnect::default();
                                pk.reason = serde_json::json!({"text": "请使用正版《我的世界》账户登录","color": "red","bold": true});
                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(&pk).await;
                                    let _ = packet_write.shutdown().await;
                                    drop(packet_write);
                                }
                                break;
                            }
                            // // 请求加密
                            // let mut pk = qexed_packet::version::v772::server::login::encryption_begin::EncryptionBegin::default();
                            // let public_key= self.crypto_manager.get_public_key().to_vec();
                            // let verify_token= self.crypto_manager.generate_verify_token();
                            // pk.should_authenticate= true;
                            // // 当收到客户端的 EncryptionResponse 时，可以使用私钥解密
                            // // let shared_secret = crypto_manager.decrypt_shared_secret(&encrypted_secret);
                            // // let verify_token = crypto_manager.decrypt_verify_token(&encrypted_token);
                            // // pk.reason = serde_json::json!({"text": "请使用正版《我的世界》账户登录","color": "red","bold": true});
                            // {
                            //     let mut packet_write = packet_write.lock().await;
                            //     let _ = packet_write.send(&pk).await;
                            //     let _ = packet_write.shutdown().await;
                            //     drop(packet_write);
                            // }
                            {
                                let mut pk = qexed_packet::version::v772::server::login::success::Success::default();
                                pk.username = loginpk.username.clone();
                                pk.uuid = loginpk.player_uuid.clone();
                                player_name = loginpk.username.clone();
                                player_uuid = loginpk.player_uuid.clone();

                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(&pk).await;
                                    drop(packet_write);
                                }
                                continue;
                            }
                        }
                        case! ID_EncryptionBegin =>
                            encryption_begin::EncryptionBegin as packet {
                            log::info!("{:?}",packet);
                        }
                        case! ID_LoginPluginResponse =>
                            login_plugin_response::LoginPluginResponse as _packet {

                        }
                        case! ID_LoginAcknowledged =>
                            login_acknowledged::LoginAcknowledged as _packet {
                            status = PacketState::Configuration;

                        }
                        case! ID_CookieResponse =>
                            cookie_response::CookieResponse as _packet {

                        }
                        default! {
                            log::warn!("Unknown packet ID in Login state: {}", pk.id());
                        }
                    }
                ),
                PacketState::Configuration => qexed_packet_macros::packet_match!(pk,
                    qexed_packet::version::v772::client::configuration,
                    {
                        case! ID_Settings => settings::Settings as packet {
                            locale = packet.locale.clone();
                            view_distance = packet.view_distance;
                            // 发 SelectKnownPacks 数据包
                            let mut select_known_packs = qexed_packet::version::v772::server::configuration::select_known_packs::SelectKnownPacks::new();
                            select_known_packs.known_packs =vec![
                                qexed_packet::version::v772::types::KnownPacks {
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
                        case! ID_CookieResponse => cookie_response::CookieResponse as _packet {
                            // TODO: 暂时没使用
                        }
                        case! ID_CustomPayload => custom_payload::CustomPayload as _packet {
                            // TODO: 后端单独实现管理器
                        }
                        case! ID_FinishConfiguration => finish_configuration::FinishConfiguration as _packet {
                            
                            status = PacketState::Play;
                            let _ = pk_send.send(
                                Box::new(qexed_packet::version::v772::client::play::event::PrePlayerJoin{ player_name: player_name.clone(), player_uuid, locale: locale.clone(), view_distance })
                            );
                        }
                        case! ID_KeepAlive => keep_alive::KeepAlive as _packet {

                        }
                        case! ID_Pong => pong::Pong as _packet {

                        }
                        case! ID_ResourcePackReceive => resource_pack_receive::ResourcePackReceive as _packet {

                        }
                        case! ID_SelectKnownPacks => select_known_packs::SelectKnownPacks as _packet {
                            // 开始编写
                            // 处理已知包
                            // 对抗注册
                            let pks = qexed_core::registry::get_registry_data_packets();
                            for p in pks {
                                if let Some(p2) = p.as_any().downcast_ref::<qexed_packet::version::v772::server::configuration::registry_data::RegistryData>() {
                                    {
                                        let mut packet_write = packet_write.lock().await;
                                        let _ = packet_write.send(p2).await;
                                        drop(packet_write);
                                    }
                                }
                            }
                            // 发送 UpdateTags 数据包
                            if let Some(p2) = qexed_core::update_tags::get_update_tags_packet().as_any().downcast_ref::<qexed_packet::version::v772::server::configuration::tags::Tags>() {
                                {
                                    let mut packet_write = packet_write.lock().await;
                                    let _ = packet_write.send(p2).await;
                                    drop(packet_write);
                                }
                            }
                            // 发送 FinishConfigurationStoC 数据包
                            let finish_configuration = qexed_packet::version::v772::server::configuration::finish_configuration::FinishConfiguration::new();
                            {
                                let mut packet_write = packet_write.lock().await;
                                let _ = packet_write.send(&finish_configuration).await;
                                drop(packet_write);
                            }
                        }
                        case! ID_CustomClickAction => custom_click_action::CustomClickAction as _packet {

                        }
                        default! {
                            log::warn!("Unknown packet ID in Status state: {}", pk.id());
                        }
                    }
                ),

                PacketState::Play => {
                    let _ = pk_send.send(pk);
                },
            }
        }
        let mut pk = Box::new(qexed_packet::version::v772::client::play::event::PlayerLeft::default());
        if status==PacketState::Play{
            pk.isjoin=true
        }
        let _ = pk_send.send(pk);
        rx.close();
        drop(pk_send);
        Ok(())
    }
}
