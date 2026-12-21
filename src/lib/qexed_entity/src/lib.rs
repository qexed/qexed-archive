pub mod living_entity;
pub mod memories;
pub mod types;
pub mod projectile;
pub mod any;
use std::fmt;
use crab_nbt::serde::bool::deserialize_bool;
use bytes::Bytes;
use crab_nbt::serde::arrays::IntArray;
use crab_nbt::serde::{
    de::{from_bytes, from_bytes_unnamed},
    ser::{to_bytes, to_bytes_unnamed},
};
use serde::ser::SerializeSeq;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
pub trait EntityAny{    
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entity {
    /// （命名空间ID）实体类型。
    pub id: Option<String>,

    /// （-20≤值≤实体最大空气值）当前实体所剩的空气值。
    #[serde(rename = "Air")]
    pub air: Option<i16>, // NBT 中使用 i16

    /// （文本组件）当前实体的自定义名称。
    #[serde(rename = "CustomName")]
    pub custom_name: Option<String>,

    /// 表示实体是否一直渲染名称。
    #[serde(rename = "CustomNameVisible")]
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub custom_name_visible: bool,

    /// 任意NBT数据。
    pub data: Option<EntityData>,
    #[serde(rename = "fall_distance")]
    /// 当前实体已经摔落的距离。
    pub fall_distance: f64,

    /// 正值代表距离火熄灭剩余的时间，负值表示当前实体能够在火中站立而不着火的时间。
    #[serde(rename = "Fire")]
    pub fire: i16, // NBT 中使用 i16

    /// 实体是否有发光的轮廓线。
    #[serde(rename = "Glowing")]
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub glowing: bool,

    /// 表示实体是否视觉上正在着火。
    #[serde(rename = "HasVisualFire")]
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub has_visual_fire: bool,

    /// 实体是否能抵抗绝大多数伤害。
    #[serde(rename = "Invulnerable")]
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub invulnerable: bool,

    /// 当前实体的速度，代表了下一游戏刻实体将要移动的距离向量。
    #[serde(rename = "Motion")]
    pub motion: Motion,

    /// 实体是否不会受到重力的影响。
    #[serde(rename = "NoGravity")]
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub no_gravity: bool,

    /// 实体是否正在接触地面。
    #[serde(rename = "OnGround")]
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub on_ground: bool,

    /// 正在骑乘当前实体的实体的数据，递归标签。
    #[serde(rename = "Passengers")]
    pub passengers: Option<Vec<Entity>>,

    /// 距离当前实体下一次可以穿过下界传送门传送的时间。
    #[serde(rename = "PortalCooldown")]
    pub portal_cooldown: i32,

    /// 当前实体的坐标。
    #[serde(rename = "Pos")]
    pub pos: Pos,

    /// 实体的旋转角度，使用角度制。
    #[serde(rename = "Rotation")]
    pub rotation: Rotation,

    /// 实体是否不会发出任何声音。
    #[serde(rename = "Silent")]
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_bool")]
    pub silent: bool,

    /// 实体的自定义记分板标签。
    #[serde(rename = "Tags")]
    pub tags: Option<Vec<String>>,

    /// 实体的冷冻时间。
    #[serde(rename = "TicksFrozen")]
    pub ticks_frozen: Option<i32>,

    /// （UUID）实体的UUID。
    #[serde(rename = "UUID")]
    pub uuid: types::NbtUuid,
}

/// 自定义数据字段
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityData {
    // 这里可以根据需要添加具体的字段
    // 目前作为一个通用的容器
}

/// 当前实体的速度，代表了下一游戏刻实体将要移动的距离向量。
#[derive(Debug, Clone)]
pub struct Motion {
    /// （-10≤值≤10）X轴速度分量。
    pub x: f64,
    /// （-10≤值≤10）Y轴速度分量。
    pub y: f64,
    /// （-10≤值≤10）Z轴速度分量。
    pub z: f64,
}
// 手动实现 Serialize：将 Pos 转为 List<Double>
impl Serialize for Motion {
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
impl<'de> Deserialize<'de> for Motion {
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

        Ok(Motion {
            x: values[0],
            y: values[1],
            z: values[2],
        })
    }
}

// 可选：添加 Debug 格式化，方便打印
impl fmt::Display for Motion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}
/// 坐标。
#[derive(Debug, Clone)]
pub struct Pos {
    /// （-30000512≤值≤30000512）X轴坐标。
    pub x: f64,
    /// （-20000000≤值≤20000000）Y轴坐标。
    pub y: f64,
    /// （-30000512≤值≤30000512）Z轴坐标。
    pub z: f64,
}
// 手动实现 Serialize：将 Pos 转为 List<Double>
impl Serialize for Pos {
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
impl<'de> Deserialize<'de> for Pos {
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

        Ok(Pos {
            x: values[0],
            y: values[1],
            z: values[2],
        })
    }
}



/// 旋转角度。
#[derive(Debug, Clone)]
pub struct Rotation {
    /// 当前实体以Y轴为中心，与正南方以顺时针方向旋转的视角角度。
    pub yaw: f32,
    /// （-90≤值≤90）当前实体与视角与水平面之间的倾斜角。
    pub pitch: f32,
}
impl Serialize for Rotation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut seq = serializer.serialize_seq(Some(2))?; // 固定长度3
        seq.serialize_element(&self.yaw)?;
        seq.serialize_element(&self.pitch)?;
        seq.end()
    }
}

// 手动实现 Deserialize：从 List<Double> 解析为 Rotation
impl<'de> Deserialize<'de> for Rotation {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // 反序列化为 Vec<f64>
        let values = <Vec<f32>>::deserialize(deserializer)?;
        
        // 验证列表长度必须为3（X/Y/Z）
        if values.len() != 2 {
            return Err(serde::de::Error::invalid_length(
                values.len(),
                &"a sequence of exactly 2 elements (yaw,pitch)",
            ));
        }

        Ok(Rotation {
            yaw: values[0],
            pitch: values[1],
        })
    }
}

// 为各个结构体实现默认值
impl Default for Entity {
    fn default() -> Self {
        Self {
            id: Some("minecraft:pig".to_owned()),
            air: None,
            custom_name: None,
            custom_name_visible: false,
            data: None,
            fall_distance: 0.0,
            fire: 0,
            glowing: false,
            has_visual_fire: false,
            invulnerable: false,
            motion: Motion::default(),
            no_gravity: false,
            on_ground: true,
            passengers: None,
            portal_cooldown: 0,
            pos: Pos::default(),
            rotation: Rotation::default(),
            silent: false,
            tags: None,
            ticks_frozen: None, 
            uuid:  crate::types::NbtUuid::from(uuid::Uuid::new_v4()),
        }
    }
}

impl Default for Motion {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}

impl Default for Pos {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 64.0,
            z: 0.0,
        }
    }
}

impl Default for Rotation {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            pitch: 0.0,
        }
    }
}

impl Default for EntityData {
    fn default() -> Self {
        Self {}
    }
}

// 序列化和反序列化实现
impl Entity {
    /// 将实体序列化为字节（无名 NBT 格式，用于网络）
    pub fn to_bytes_unnamed(&self) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let bytes_mut = to_bytes_unnamed(self)?;
        Ok(bytes_mut.to_vec())
    }
    pub fn to_bytes(&self, name: String) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
        let bytes_mut = to_bytes(self, name)?;
        Ok(bytes_mut.to_vec())
    }
    /// 从字节数据解析实体（无名 NBT 格式，用于网络）
    pub fn from_bytes_unnamed(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        let mut bytes = Bytes::copy_from_slice(bytes);
        from_bytes_unnamed(&mut bytes).map_err(|e| e.into())
    }
    /// 从字节数据解析实体（有名 NBT 格式，用于网络）
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, Box<dyn std::error::Error>> {
        let mut bytes = Bytes::copy_from_slice(bytes);
        from_bytes(&mut bytes).map_err(|e| e.into())
    }
    /// 创建一个简单的实体
    pub fn simple(id: Option<String>, pos: Pos) -> Self {
        Self {
            id,
            pos,
            ..Default::default()
        }
    }

    /// 设置实体的自定义名称
    pub fn with_custom_name(mut self, name: String) -> Self {
        self.custom_name = Some(name);
        self.custom_name_visible = true;
        self
    }

    /// 设置实体的运动速度
    pub fn with_motion(mut self, motion: Motion) -> Self {
        self.motion = motion;
        self
    }

    /// 设置实体的旋转角度
    pub fn with_rotation(mut self, rotation: Rotation) -> Self {
        self.rotation = rotation;
        self
    }

    /// 添加乘客
    pub fn add_passenger(mut self, passenger: Entity) -> Self {
        if let Some(ref mut passengers) = self.passengers {
            passengers.push(passenger);
        } else {
            self.passengers = Some(vec![passenger]);
        }
        self
    }

    /// 设置 UUID
    pub fn with_uuid(mut self, uuid:  crate::types::NbtUuid) -> Self {
        self.uuid = uuid;
        self
    }
}

// 为 Motion, Pos, Rotation 实现便利方法
impl Motion {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

impl Pos {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

impl Rotation {
    pub fn new(yaw: f32, pitch: f32) -> Self {
        Self { yaw, pitch }
    }
}

// 使用示例和测试
#[cfg(test)]
mod tests {

    use std::{
        fs::{self, File},
        io::Write,
    };

    use super::*;

    #[test]
    fn test_entity_serialization() {
        let entity = Entity {
            id: Some("minecraft:zombie".to_owned()),
            air: Some(300),
            custom_name: Some("Test Zombie".to_owned()),
            custom_name_visible: true,
            data: None,
            fall_distance: 0.0,
            fire: 0,
            glowing: false,
            has_visual_fire: false,
            invulnerable: false,
            motion: Motion::new(0.0, -0.1, 0.0),
            no_gravity: false,
            on_ground: true,
            passengers: None,
            portal_cooldown: 0,
            pos: Pos::new(100.5, 64.0, 200.3),
            rotation: Rotation::new(90.0, 0.0),
            silent: false,
            tags: Some(vec!["mob".to_owned(), "undead".to_owned()]),
            ticks_frozen: Some(0),
            uuid:  crate::types::NbtUuid::from(uuid::Uuid::new_v4()),
        };

        // 序列化测试
        let bytes = entity.to_bytes_unnamed().unwrap();
        assert!(!bytes.is_empty());

        // 反序列化测试
        let deserialized = Entity::from_bytes_unnamed(&bytes).unwrap();

        assert_eq!(deserialized.id, entity.id);
        assert_eq!(deserialized.air, entity.air);
        assert_eq!(deserialized.custom_name, entity.custom_name);
        assert_eq!(deserialized.fall_distance, entity.fall_distance);
        assert_eq!(deserialized.pos.x, entity.pos.x);
    }
    #[test]
    fn save_test_zombie() -> std::io::Result<()> {
        let entity = Entity {
            id: Some("minecraft:zombie".to_owned()),
            air: Some(300),
            custom_name: Some("Test Zombie".to_owned()),
            custom_name_visible: true,
            data: None,
            fall_distance: 0.0,
            fire: 0,
            glowing: false,
            has_visual_fire: false,
            invulnerable: false,
            motion: Motion::new(0.0, -0.1, 0.0),
            no_gravity: false,
            on_ground: true,
            passengers: None,
            portal_cooldown: 0,
            pos: Pos::new(100.5, 64.0, 200.3),
            rotation: Rotation::new(90.0, 0.0),
            silent: false,
            tags: Some(vec!["mob".to_owned(), "undead".to_owned()]),
            ticks_frozen: Some(0),
            uuid: crate::types::NbtUuid::from(uuid::Uuid::new_v4()),
        };

        let bytes = entity.to_bytes("".to_owned()).unwrap();

        // 确保目录存在
        fs::create_dir_all("test/summon")?;

        // 写入文件
        let mut file = File::create("test/summon/zombie.dat")?;
        file.write_all(&bytes)?;

        println!("成功保存测试僵尸数据到 test/summon/zombie.dat");
        Ok(())
    }
    #[test]
    fn test_builder_pattern() {
        let entity = Entity::simple(Some("minecraft:cow".to_owned()), Pos::new(10.0, 64.0, 20.0))
            .with_custom_name("Daisy".to_owned())
            .with_rotation(Rotation::new(45.0, 10.0));

        assert_eq!(entity.id, Some("minecraft:cow".to_owned()));
        assert_eq!(entity.custom_name, Some("Daisy".to_owned()));
        assert_eq!(entity.rotation.yaw, 45.0);
    }

    #[test]
    fn test_passengers() {
        let rider = Entity::simple(Some("minecraft:skeleton".to_owned()), Pos::default());
        let vehicle = Entity::simple(Some("minecraft:spider".to_owned()), Pos::default())
            .add_passenger(rider);

        assert!(vehicle.passengers.is_some());
        assert_eq!(vehicle.passengers.as_ref().unwrap().len(), 1);
        assert_eq!(
            vehicle.passengers.as_ref().unwrap()[0].id,
            Some("minecraft:skeleton".to_owned())
        );
    }

    #[test]
    fn test_motion_serialization() {
        let motion = Motion::new(1.5, 2.5, 3.5);
        let entity = Entity::default().with_motion(motion);

        let bytes = entity.to_bytes_unnamed().unwrap();
        let deserialized = Entity::from_bytes_unnamed(&bytes).unwrap();

        assert_eq!(deserialized.motion.x, 1.5);
        assert_eq!(deserialized.motion.y, 2.5);
        assert_eq!(deserialized.motion.z, 3.5);
    }

    #[test]
    fn test_uuid() {
        let uuid =crate::types::NbtUuid::from(uuid::Uuid::new_v4());
        let entity = Entity::default().with_uuid(uuid.clone());

        let bytes = entity.to_bytes_unnamed().unwrap();
        let deserialized = Entity::from_bytes_unnamed(&bytes).unwrap();

        assert_eq!(deserialized.uuid, uuid);
    }


    use std::path::PathBuf;
    use flate2::read::GzDecoder;
    use uuid::Uuid;
    use std::io::Read;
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
                            // 使用解压后的数据进行解析
                            match Entity::from_bytes(&decompressed_data) {
                                Ok(entity) => {
                                    println!("Successfully parsed entity from compressed file:");
                                    println!("ID: {:?}", entity.id);
                                    println!(
                                        "Position: ({}, {}, {})",
                                        entity.pos.x, entity.pos.y, entity.pos.z
                                    );
                                    println!(
                                        "Rotation: (yaw: {}, pitch: {})",
                                        entity.rotation.yaw, entity.rotation.pitch
                                    );

                                    // 验证基本字段存在
                                    // assert!(!entity.id.is_empty());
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
}
