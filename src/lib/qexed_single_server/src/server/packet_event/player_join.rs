use std::sync::Arc;
use anyhow::{Result, Context};
use qexed_entity::living_entity::avatar::player::Player;
use qexed_net::net_types::packet::Packet;
use qexed_packet::version::v772::client::play::event::PrePlayerJoin;
use tokio::sync::Mutex;
use crab_nbt::nbt;

use super::common::send_kick_packet;
use super::ConnectionState;

pub struct PlayerJoinHandler;

impl PlayerJoinHandler {
    pub async fn handle_pre_player_join(
        server: Arc<super::super::super::Server>,
        packet: &PrePlayerJoin,
        packet_write: Arc<Mutex<qexed_net::PacketSend>>,
        pk_send: &tokio::sync::mpsc::UnboundedSender<Box<dyn Packet>>,
        connection_state: &mut ConnectionState,
    ) -> Result<bool> {
        connection_state.is_joined = true;
        connection_state.player_uuid = packet.player_uuid.clone();

        log::info!("玩家预加入: {:?}", packet);
        let server = server.clone();
        let player_task = server.services.player_pypi_init(server.clone(), pk_send.clone(), packet_write.clone(), packet.player_uuid.clone(), packet.player_name.clone()).await;
        if player_task.is_err(){
            send_kick_packet(
                packet_write,
                "服务器内部错误:登录失败".to_string(),
            ).await;
            return Ok(true);
        }
        connection_state.player_event_sender = Some(player_task.unwrap());
        return Ok(connection_state.send_login_packet_event().await?);
    }

}
use crate::Server;
use qexed_config::Config;
use qexed_net::net_types::{ var_int::VarInt};
impl crate::Server {
    pub async fn build_player_join_packet(
        self: Arc<Self>,
        entity_id: i32,
        player: Player,
        config2: Arc<Mutex<Config>>,
    ) -> qexed_packet::version::v772::server::play::login::Login {
        let config = config2.lock().await;
        let mut login_play = qexed_packet::version::v772::server::play::login::Login::new();
        login_play.entity_id = entity_id;
        login_play.is_hardcore = false; // 硬核模式对我们暂时没啥用
        login_play.dimension_names = vec![
            "minecraft:overworld".to_string(),
            "minecraft:the_end".to_string(),
            "minecraft:the_nether".to_string(),
        ];
        login_play.max_player =
            qexed_net::net_types::var_int::VarInt(config.game.max_player as i32);
        login_play.view_distance =
            qexed_net::net_types::var_int::VarInt(config.game.chunk_render_distance as i32);
        login_play.simulation_distance =
            qexed_net::net_types::var_int::VarInt(config.game.chunk_render_distance as i32);

        login_play.reduced_debug_info = false; // 减少调试信息
        login_play.enable_respawn_screen = false; // 启用重生界面
        // TODO: 这里需要后续代码实现,这里暂时快速开发不做设置兼容
        login_play.do_limited_crafting = false; // 限制制作，Doc都说没使用那就不管
        
        match player.dimension {

            // Some(val) if val == "minecraft:overworld".to_string()=>{
            //     login_play.dimension_type = VarInt(0);
            //     login_play.dimension_name = val;
            // },
            // Some(val) if val == "minecraft:the_end".to_string()=>{
            //     login_play.dimension_type = VarInt(1);
            //     login_play.dimension_name = val;
            // },
            // Some(val) if val == "minecraft:the_nether".to_string()=>{
            //     login_play.dimension_type = VarInt(2);
            //     login_play.dimension_name = val;
            // },
            _ =>{
                login_play.dimension_type = VarInt(0); // 维度类型(0:主世界,1:地狱,2:末地)
                login_play.dimension_name = "minecraft:overworld".to_string();
            }
            
        }
        // 不显示哈希
        login_play.hashed_seed = 0;
        // 游戏模式,暂时只写生存,后面支持
        login_play.game_mode = 0;//player.player_game_type as u8; // 0:生存,1:创造,2:冒险,3:旁观
        login_play.previous_game_mode = -1; // 上一个游戏模式,暂时不管
        login_play.is_debug = false; // 是否调试模式
        login_play.is_flat = false; // 是否平坦世界
        login_play.has_death_location = false; // 是否有死亡位置
        login_play.portal_cooldown = qexed_net::net_types::var_int::VarInt(0); // 传送门冷却时间
        login_play.sea_level = qexed_net::net_types::var_int::VarInt(63); // 海平面高度
        login_play.enforces_secure_chat = false; // 强制安全聊天
        login_play
    }
}
