use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WorldManager {
    /// 是否启用读写功能,禁用后将无法读写数据
    pub enabled: bool,
    
    /// 是否启动玩家空间(即和其他玩家分离的私有维度)
    pub player_space: bool,
    
    /// 是否启用原版跨维度传送(玩家私有空间不生效)
    pub original_dimensional_teleportation: bool,
    
    /// 主世界配置
    pub overworld: OverworldConfig,
    
    /// 下界维度配置
    pub nether: NetherConfig,
    
    /// 末地维度配置
    pub the_end: EndConfig,
    
    /// 基岩之下维度配置
    pub below_the_bedrock: BelowBedrockConfig,
    
    /// 玩家私有空间配置
    pub player_dimensions: PlayerDimensionConfig,
    
    /// 全局世界设置
    pub global: GlobalWorldConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GlobalWorldConfig {
    /// 区块缓存有效期（秒）(在玩家离开后)
    pub cache_ttl_seconds: u64,
    
    /// 玩家周围缓存的区块范围
    pub cache_range_players: u32,
    
    /// 世界自动保存间隔（秒）
    pub auto_save_interval: u64,
    
    /// 是否启用世界边界
    pub world_border_enabled: bool,
    
    /// 世界边界半径（方块数）
    pub world_border_radius: f64,
    
    /// 世界边界中心点X坐标
    pub world_border_center_x: f64,
    
    /// 世界边界中心点Z坐标
    pub world_border_center_z: f64,
    
    /// 世界边界伤害量（每秒）
    pub world_border_damage: f64,
    
    /// 世界边界缓冲区域大小（方块数）
    pub world_border_buffer: f64,
    
    /// 实体清理范围（方块数）
    pub entity_cleaning_range: u32,
    
    /// 实体清理间隔（秒）
    pub entity_cleaning_interval: u64,
    
    /// 最大实体数量（每区块）
    pub max_entities_per_chunk: u32,
    
    /// 最大掉落物数量（每区块）
    pub max_items_per_chunk: u32,
    
    /// 是否启用经验球清理
    pub experience_orb_cleaning: bool,
    
    /// 经验球清理时间（秒）
    pub experience_orb_ttl: u64,
    
    /// 掉落物清理时间（秒）
    pub item_ttl: u64,
    
    /// 箭矢清理时间（秒）
    pub arrow_ttl: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct OverworldConfig {
    /// 是否启用主世界
    pub enabled: bool,
    
    /// 是否启用昼夜循环
    pub day_night_cycle: bool,
    
    /// 是否启用天气变化
    pub weather_cycle: bool,
    
    /// 是否允许玩家在床上睡觉
    pub allow_sleeping: bool,
    
    /// 是否启用潮汐循环
    pub tide_cycle: bool,
    
    /// 是否启用冰和雪的生成
    pub ice_snow_formation: bool,
    
    /// 是否启用植被蔓延（草、菌丝等）
    pub vegetation_spread: bool,
    
    /// 是否启用树叶腐烂
    pub leaf_decay: bool,
    
    /// 是否启用火势蔓延
    pub fire_spread: bool,
    
    /// 是否启用液体流动
    pub liquid_flow: bool,
    
    /// 是否启用方块物理（沙砾、沙子下落等）
    pub block_physics: bool,
    
    /// 世界生成种子
    pub seed: Option<i64>,
    
    /// 是否生成结构（村庄、要塞等）
    pub generate_structures: bool,
    
    /// 世界类型：default, flat, large_biomes, amplified, single_biome
    pub world_type: String,
    
    /// 是否生成奖励箱
    pub generate_bonus_chest: bool,
    
    /// 是否允许生成幻翼
    pub phantoms_spawn: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetherConfig {
    /// 是否启用地狱维度
    pub enabled: bool,
    
    /// 是否启用火势蔓延
    pub fire_spread: bool,
    
    /// 是否启用液体流动
    pub liquid_flow: bool,
    
    /// 是否生成下界堡垒
    pub generate_fortresses: bool,
    
    /// 是否生成堡垒遗迹
    pub generate_bastions: bool,
    
    /// 是否允许在下界使用床
    pub allow_bed_usage: bool,
    
    /// 猪灵是否会在非下界维度僵尸化
    pub piglin_zombification: bool,
    
    /// 世界生成种子
    pub seed: Option<i64>,
    
    /// 下界传送门搜索半径
    pub portal_search_radius: u32,
    
    /// 是否启用岩浆块伤害
    pub magma_block_damage: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EndConfig {
    /// 是否启用末地维度
    pub enabled: bool,
    
    /// 是否生成末地城
    pub generate_cities: bool,
    
    /// 是否生成末地船
    pub generate_ships: bool,
    
    /// 是否生成末地门
    pub generate_gateway: bool,
    
    /// 末影龙是否生成
    pub dragon_spawn: bool,
    
    /// 击败末影龙后是否生成返回传送门
    pub create_exit_portal: bool,
    
    /// 末地石保护（防止被破坏）
    pub end_stone_protection: bool,
    
    /// 世界生成种子
    pub seed: Option<i64>,
    
    /// 末影龙战斗重置时间（秒）
    pub dragon_respawn_cooldown: u64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BelowBedrockConfig {
    /// 是否启用基岩之下维度
    pub enabled: bool,
    
    /// 维度高度限制（Y坐标最小值）
    pub min_y: i32,
    
    /// 维度高度限制（Y坐标最大值）
    pub max_y: i32,
    
    /// 是否启用特殊光照规则
    pub custom_lighting: bool,
    
    /// 是否生成特殊结构
    pub generate_structures: bool,
    
    /// 世界生成种子
    pub seed: Option<i64>,
    
    /// 维度进入方式：portal, command, both
    pub access_method: String,
    
    /// 是否允许原版生物生成
    pub vanilla_mob_spawning: bool,
    
    /// 是否启用自定义生物生成
    pub custom_mob_spawning: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PlayerDimensionConfig {
    /// 是否启用玩家私有维度
    pub enabled: bool,
    
    /// 每个玩家的私有维度大小（区块数）
    pub dimension_size_chunks: u32,
    
    /// 私有维度默认世界类型
    pub default_world_type: String,
    
    /// 是否在玩家首次加入时生成私有维度
    pub generate_on_first_join: bool,
    
    /// 玩家离开后维度保存时间（秒）
    pub save_after_leave_seconds: u64,
    
    /// 是否允许其他玩家访问私有维度
    pub allow_visitors: bool,
    
    /// 私有维度传送权限：all, friends, none
    pub teleport_permission: String,
    
    /// 是否在私有维度中启用原版机制
    pub vanilla_mechanics: bool,
    
    /// 私有维度重置选项：never, on_death, manual
    pub reset_option: String,
}

impl Default for WorldManager {
    fn default() -> Self {
        WorldManager {
            enabled: true,
            player_space: false,
            original_dimensional_teleportation: true,
            overworld: OverworldConfig::default(),
            nether: NetherConfig::default(),
            the_end: EndConfig::default(),
            below_the_bedrock: BelowBedrockConfig::default(),
            player_dimensions: PlayerDimensionConfig::default(),
            global: GlobalWorldConfig::default(),
        }
    }
}

impl Default for GlobalWorldConfig {
    fn default() -> Self {
        GlobalWorldConfig {
            cache_ttl_seconds: 120,
            cache_range_players: 5,
            auto_save_interval: 300,
            world_border_enabled: false,
            world_border_radius: 10000.0,
            world_border_center_x: 0.0,
            world_border_center_z: 0.0,
            world_border_damage: 0.2,
            world_border_buffer: 5.0,
            entity_cleaning_range: 128,
            entity_cleaning_interval: 30,
            max_entities_per_chunk: 25,
            max_items_per_chunk: 40,
            experience_orb_cleaning: true,
            experience_orb_ttl: 300,
            item_ttl: 600,
            arrow_ttl: 60,
        }
    }
}

impl Default for OverworldConfig {
    fn default() -> Self {
        OverworldConfig {
            enabled: true,
            day_night_cycle: true,
            weather_cycle: true,
            allow_sleeping: true,
            tide_cycle: true,
            ice_snow_formation: true,
            vegetation_spread: true,
            leaf_decay: true,
            fire_spread: true,
            liquid_flow: true,
            block_physics: true,
            seed: None,
            generate_structures: true,
            world_type: "default".to_string(),
            generate_bonus_chest: false,
            phantoms_spawn: true,
        }
    }
}

impl Default for NetherConfig {
    fn default() -> Self {
        NetherConfig {
            enabled: true,
            fire_spread: true,
            liquid_flow: true,
            generate_fortresses: true,
            generate_bastions: true,
            allow_bed_usage: false,
            piglin_zombification: true,
            seed: None,
            portal_search_radius: 128,
            magma_block_damage: true,
        }
    }
}

impl Default for EndConfig {
    fn default() -> Self {
        EndConfig {
            enabled: true,
            generate_cities: true,
            generate_ships: true,
            generate_gateway: true,
            dragon_spawn: true,
            create_exit_portal: true,
            end_stone_protection: false,
            seed: None,
            dragon_respawn_cooldown: 3600,
        }
    }
}

impl Default for BelowBedrockConfig {
    fn default() -> Self {
        BelowBedrockConfig {
            enabled: false,
            min_y: -512,
            max_y: -64,
            custom_lighting: true,
            generate_structures: true,
            seed: None,
            access_method: "both".to_string(),
            vanilla_mob_spawning: false,
            custom_mob_spawning: true,
        }
    }
}

impl Default for PlayerDimensionConfig {
    fn default() -> Self {
        PlayerDimensionConfig {
            enabled: false,
            dimension_size_chunks: 100,
            default_world_type: "default".to_string(),
            generate_on_first_join: true,
            save_after_leave_seconds: 3600,
            allow_visitors: true,
            teleport_permission: "friends".to_string(),
            vanilla_mechanics: true,
            reset_option: "never".to_string(),
        }
    }
}

impl WorldManager {
    /// 检查是否有任何维度启用
    pub fn has_enabled_dimensions(&self) -> bool {
        self.overworld.enabled || 
        self.nether.enabled || 
        self.the_end.enabled || 
        self.below_the_bedrock.enabled ||
        self.player_dimensions.enabled
    }
    
    /// 获取启用的维度数量
    pub fn enabled_dimension_count(&self) -> u32 {
        let mut count = 0;
        if self.overworld.enabled { count += 1; }
        if self.nether.enabled { count += 1; }
        if self.the_end.enabled { count += 1; }
        if self.below_the_bedrock.enabled { count += 1; }
        if self.player_dimensions.enabled { count += 1; }
        count
    }
    
    /// 获取所有启用的维度名称
    pub fn get_enabled_dimension_names(&self) -> Vec<&str> {
        let mut names = Vec::new();
        if self.overworld.enabled { names.push("overworld"); }
        if self.nether.enabled { names.push("nether"); }
        if self.the_end.enabled { names.push("the_end"); }
        if self.below_the_bedrock.enabled { names.push("below_bedrock"); }
        if self.player_dimensions.enabled { names.push("player_dimensions"); }
        names
    }
    
    /// 验证配置是否有效
    pub fn validate(&self) -> Result<(), &'static str> {
        if !self.enabled {
            return Ok(());
        }
        
        if !self.has_enabled_dimensions() {
            return Err("至少需要启用一个维度");
        }
        
        if self.global.cache_ttl_seconds == 0 {
            return Err("缓存有效期必须大于0");
        }
        
        if self.global.auto_save_interval == 0 {
            return Err("自动保存间隔必须大于0");
        }
        
        if self.global.world_border_enabled && self.global.world_border_radius <= 0.0 {
            return Err("世界边界半径必须大于0");
        }
        
        if self.below_the_bedrock.enabled && self.below_the_bedrock.min_y >= self.below_the_bedrock.max_y {
            return Err("基岩之下维度的最小Y坐标必须小于最大Y坐标");
        }
        
        Ok(())
    }
}