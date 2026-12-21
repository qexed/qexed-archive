use crate::{
    living_entity::avatar::Avatar,
    projectile::throwable_projectile::throwable_item_projectile::thrown_enderpearl::ThrownEnderpearl, types,
};
use crab_nbt::serde::bool::deserialize_bool;
use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeSeq};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    #[serde(flatten)]
    pub avatar: Avatar,
    /// 保存此存档基础数据存储文件的游戏的数据版本。如果此项不存在则游戏认为此项是-1。
    #[serde(rename = "DataVersion")]
    #[serde(default = "default_data_version")]
    pub data_version: i32,
    /// 玩家拥有的能力。
    #[serde(default)]
    pub abilities: Abilities,

    /// 玩家被任何爆炸击退时，此数据才存在，表示被爆炸击退时的坐标。当玩家落地、陷入方块、切换为创造模式、使用末影珍珠和紫颂果传送时此值被清除。
    #[serde(default)]
    pub current_explosion_impact_pos: Option<CurrentExplosionImpactPos>,
    /// 爆炸击退减少摔落伤害的最长时间，按游戏刻计。玩家被风弹物品风弹所产生的风爆击退或使用重锤时此值被设置为40游戏刻（2秒），被其他爆炸波及、或NBT列表/JSON数组current_explosion_impact_pos被清除时设置为0。此值达到0时清除NBT列表/JSON数组current_explosion_impact_pos和布尔型ignore_fall_damage_from_current_explosion。
    #[serde(default)]
    pub current_impulse_context_reset_grace_time: i32,
    #[serde(rename = "Dimension")]
    #[serde(default)]
    pub dimension: Option<String>,
    /// 与玩家绑定的末影珍珠数据。如果玩家没有绑定的末影珍珠，则此项不存在。
    #[serde(default)]
    pub ender_pearls: Option<Vec<EnderPearls>>,
    // /// 玩家末影箱里的物品。末影箱中一共有27个槽位，超出槽位范围的物品不会被加载。
    // TODO:暂未实现
    // pub EnderItems:Vec<Item>,
    #[serde(default)]
    #[serde(rename = "playerGameType")]
    pub player_game_type:i32,
}

// 默认值函数
fn default_data_version() -> i32 {
    -1 // 根据注释，如果不存在则认为是-1
}

impl Default for Player {
    fn default() -> Self {
        Self {
            avatar: Avatar::default(), // 假设 Avatar 实现了 Default
            data_version: default_data_version(),
            abilities: Abilities::default(),
            current_explosion_impact_pos: None,
            current_impulse_context_reset_grace_time: 0,
            dimension: None,
            ender_pearls: None,
            player_game_type:0,
        }
    }
}

impl Player {
    pub fn new(uuid: uuid::Uuid) -> Player {
        // 这里需要根据实际情况创建 Avatar
        // 暂时使用默认值，您可能需要修改这里
        let mut p:Player  = Default::default();
        p.avatar.living_entity.entity.uuid=types::NbtUuid(uuid);
        p
    }
}

/// 玩家能力
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Abilities {
    /// 玩家是否正在飞行。
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub flying: bool,
    /// 玩家的飞行速度。如果此项不存在则游戏认为此项是0.05。
    #[serde(rename = "flySpeed")]
    #[serde(default = "default_fly_speed")]
    pub fly_speed: f32,
    /// 玩家是否可以立刻摧毁方块、选取方块时是否允许保存方块实体数据、使用铁砧是否不消耗经验值且不会过于昂贵、是否立刻破坏载具等。
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub instabuild: bool,
    /// 玩家是否能抵抗绝大多数伤害。如果为true，玩家不消耗饥饿值、通过下界传送门的时间被改变、身上的火可以快速熄灭，且只会受到带有#bypasses_invulnerability标签的伤害。
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub invulnerable: bool,
    /// 玩家是否可以摧毁、放置和调整方块和盔甲架。如果此项不存在则游戏认为此项是true。
    #[serde(default = "default_may_build")]
    #[serde(deserialize_with = "deserialize_bool")]
    #[serde(rename = "mayBuild")]
    pub may_build: bool,
    /// 玩家是否能飞行，阻止玩家因为飞行而被服务器踢出。
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    #[serde(rename = "mayfly")]
    pub may_fly: bool,
    /// 步行速度。如果单精度浮点数flySpeed不存在则游戏认为此项是0.1。
    #[serde(rename = "walkSpeed")]
    #[serde(default = "default_walk_speed")]
    pub walk_speed: f32,
}

// Abilities 的默认值函数
fn default_fly_speed() -> f32 {
    0.05
}

fn default_walk_speed() -> f32 {
    0.1
}

fn default_may_build() -> bool {
    true
}

impl Default for Abilities {
    fn default() -> Self {
        Self {
            flying: false,
            fly_speed: default_fly_speed(),
            instabuild: false,
            invulnerable: false,
            may_build: default_may_build(),
            may_fly: false,
            walk_speed: default_walk_speed(),
        }
    }
}

/// 玩家被任何爆炸击退时，此数据才存在，表示被爆炸击退时的坐标。当玩家落地、陷入方块、切换为创造模式、使用末影珍珠和紫颂果传送时此值被清除。
#[derive(Debug, Clone, Default)]
pub struct CurrentExplosionImpactPos {
    /// 击退时的X坐标。玩家使用重锤猛击时，如果Y坐标高于玩家当前位置，则会被设置为玩家当前的X坐标。
    pub x: f64,
    /// 击退时的Y坐标。玩家使用重锤猛击时，如果此值高于玩家当前位置，则会被设置为玩家当前的Y坐标。
    pub y: f64,
    /// 击退时的Z坐标。玩家使用重锤猛击时，如果Y坐标高于玩家当前位置，则会被设置为玩家当前的Z坐标。
    pub z: f64,
}

// 手动实现 Serialize：将 Pos 转为 List<Double>
impl Serialize for CurrentExplosionImpactPos {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(3))?; // 固定长度3
        seq.serialize_element(&self.x)?;
        seq.serialize_element(&self.y)?;
        seq.serialize_element(&self.z)?;
        seq.end()
    }
}

// 手动实现 Deserialize：从 List<Double> 解析为 Pos
impl<'de> Deserialize<'de> for CurrentExplosionImpactPos {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // 反序列化为 Vec<f64>
        let values = <Vec<f64>>::deserialize(deserializer)?;

        // 验证列表长度必须为3（X/Y/Z）
        if values.len() != 3 {
            return Err(serde::de::Error::invalid_length(
                values.len(),
                &"a sequence of exactly 3 elements (x, y, z)",
            ));
        }

        Ok(CurrentExplosionImpactPos {
            x: values[0],
            y: values[1],
            z: values[2],
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EnderPearls {
    #[serde(default)]
    pub ender_pearl_dimension: Option<String>,
    // #[serde(flatten)]
    // pub thrown_enderpearl: ThrownEnderpearl,
}

// 使用示例和测试
#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use crab_nbt::serde::{
        de::{from_bytes, from_bytes_unnamed},
        ser::{to_bytes, to_bytes_unnamed},
    };
    use flate2::read::GzDecoder;
    use std::io::Read;
    use std::{fs::File, path::PathBuf};

    #[test]
    fn test_player_default() {
        let player = Player::default();
        
        // 测试默认值
        assert_eq!(player.data_version, -1);
        assert_eq!(player.current_impulse_context_reset_grace_time, 0);
        assert!(player.current_explosion_impact_pos.is_none());
        assert!(player.dimension.is_none());
        assert!(player.ender_pearls.is_none());
        
        // 测试 Abilities 默认值
        assert!(!player.abilities.flying);
        assert_eq!(player.abilities.fly_speed, 0.05);
        assert!(!player.abilities.instabuild);
        assert!(!player.abilities.invulnerable);
        assert!(player.abilities.may_build);
        assert!(!player.abilities.may_fly);
        assert_eq!(player.abilities.walk_speed, 0.1);
    }

    #[test]
    fn test_current_explosion_impact_pos_default() {
        let pos = CurrentExplosionImpactPos::default();
        assert_eq!(pos.x, 0.0);
        assert_eq!(pos.y, 0.0);
        assert_eq!(pos.z, 0.0);
    }

    #[test]
    fn test_ender_pearls_default() {
        let pearls = EnderPearls::default();
        assert!(pearls.ender_pearl_dimension.is_none());
        // ThrownEnderpearl 应该有合理的默认值
    }

    #[test]
    fn test_entity_from_compressed_file() {
        // 假设在 test/player.dat 有一个 GZip 压缩的测试文件
        let test_file_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("test")
            .join("player_nbt_test.dat");

        // 如果测试文件存在，尝试解压并解析
        if test_file_path.exists() {
            match File::open(&test_file_path) {
                Ok(file) => {
                    // 创建 GZip 解码器
                    let mut decoder = GzDecoder::new(file);
                    let mut decompressed_data = Vec::new();

                    match decoder.read_to_end(&mut decompressed_data) {
                        Ok(_) => {
                            let mut bytes = Bytes::copy_from_slice(&decompressed_data);
                            // 使用解压后的数据进行解析
                            match from_bytes::<Player>(&mut bytes) {
                                Ok(player) => {
                                    println!("Successfully parsed entity from compressed file:");
                                    println!("ID: {:?}", player.avatar.living_entity.entity.id);
                                    println!(
                                        "Position: ({}, {}, {})",
                                        player.avatar.living_entity.entity.pos.x,
                                        player.avatar.living_entity.entity.pos.y,
                                        player.avatar.living_entity.entity.pos.z
                                    );
                                    println!(
                                        "Rotation: (yaw: {}, pitch: {})",
                                        player.avatar.living_entity.entity.rotation.yaw,
                                        player.avatar.living_entity.entity.rotation.pitch
                                    );

                                    // 验证基本字段存在
                                    // assert!(!player.avatar.living_entity.entity.id.is_empty());
                                }
                                Err(e) => {
                                    // 如果解压成功但解析失败，测试失败
                                    panic!("Failed to parse entity from decompressed data: {}", e);
                                }
                            }
                        }
                        Err(e) => {
                            // 如果解压失败，测试失败
                            panic!("Failed to decompress file: {}", e);
                        }
                    }
                }
                Err(e) => {
                    panic!("Failed to open test file: {}", e);
                }
            }
        } else {
            // 如果测试文件不存在，跳过测试
            println!("Test file not found at {:?}, skipping test", test_file_path);
        }
    }

    // #[test]
    // fn test_serialize_deserialize_current_explosion_impact_pos() {
    //     let pos = CurrentExplosionImpactPos {
    //         x: 1.0,
    //         y: 2.0,
    //         z: 3.0,
    //     };

    //     // 测试序列化
    //     let serialized = to_bytes_unnamed(&pos).unwrap();
        
    //     // 测试反序列化
    //     let mut bytes = Bytes::from(serialized);
    //     let deserialized: CurrentExplosionImpactPos = from_bytes_unnamed(&mut bytes).unwrap();
        
    //     assert_eq!(deserialized.x, 1.0);
    //     assert_eq!(deserialized.y, 2.0);
    //     assert_eq!(deserialized.z, 3.0);
    // }
}