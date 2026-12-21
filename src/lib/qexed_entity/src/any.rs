use crate::Entity;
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
use std::any::{Any, TypeId};
use std::collections::HashMap;

/// 实体类型特征，提供实体类型识别和转换功能
pub trait EntityAny: Send + Sync {
    /// 获取实体的命名空间ID
    fn get_namespaced_id(&self) -> Option<&str>;
    
    /// 获取实体类型枚举
    fn get_entity_type(&self) -> EntityType;
    
    /// 转换为 Any 引用，用于向下转换
    fn as_any(&self) -> &dyn Any;
    
    /// 转换为可变 Any 引用
    fn as_any_mut(&mut self) -> &mut dyn Any;
    
    /// 获取基础实体引用
    fn as_entity(&self) -> &Entity;
    
    /// 获取可变基础实体引用
    fn as_entity_mut(&mut self) -> &mut Entity;
    
    /// 克隆实体（需要具体类型实现）
    fn clone_box(&self) -> Box<dyn EntityAny>;
}

// 为 Box<dyn EntityAny> 实现 Clone
impl Clone for Box<dyn EntityAny> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

/// 实体类型枚举
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EntityType {
    // 生物实体
    Player,
    Zombie,
    Skeleton,
    Creeper,
    Cow,
    Pig,
    Sheep,
    Chicken,
    Spider,
    Enderman,
    Witch,
    // 抛射物
    Arrow,
    Snowball,
    Egg,
    EnderPearl,
    Fireball,
    // 其他实体
    Item,
    ExperienceOrb,
    Tnt,
    FallingBlock,
    Boat,
    Minecart,
    // 未知实体类型
    Unknown(String),
}

impl EntityType {
    /// 从命名空间ID创建实体类型
    pub fn from_namespaced_id(id: &str) -> Self {
        match id {
            "minecraft:player" => EntityType::Player,
            "minecraft:zombie" => EntityType::Zombie,
            "minecraft:skeleton" => EntityType::Skeleton,
            "minecraft:creeper" => EntityType::Creeper,
            "minecraft:cow" => EntityType::Cow,
            "minecraft:pig" => EntityType::Pig,
            "minecraft:sheep" => EntityType::Sheep,
            "minecraft:chicken" => EntityType::Chicken,
            "minecraft:spider" => EntityType::Spider,
            "minecraft:enderman" => EntityType::Enderman,
            "minecraft:witch" => EntityType::Witch,
            "minecraft:arrow" => EntityType::Arrow,
            "minecraft:snowball" => EntityType::Snowball,
            "minecraft:egg" => EntityType::Egg,
            "minecraft:ender_pearl" => EntityType::EnderPearl,
            "minecraft:fireball" => EntityType::Fireball,
            "minecraft:item" => EntityType::Item,
            "minecraft:experience_orb" => EntityType::ExperienceOrb,
            "minecraft:tnt" => EntityType::Tnt,
            "minecraft:falling_block" => EntityType::FallingBlock,
            "minecraft:boat" => EntityType::Boat,
            "minecraft:minecart" => EntityType::Minecart,
            _ => EntityType::Unknown(id.to_string()),
        }
    }
    
    /// 获取命名空间ID
    pub fn to_namespaced_id(&self) -> String {
        match self {
            EntityType::Player => "minecraft:player".to_string(),
            EntityType::Zombie => "minecraft:zombie".to_string(),
            EntityType::Skeleton => "minecraft:skeleton".to_string(),
            EntityType::Creeper => "minecraft:creeper".to_string(),
            EntityType::Cow => "minecraft:cow".to_string(),
            EntityType::Pig => "minecraft:pig".to_string(),
            EntityType::Sheep => "minecraft:sheep".to_string(),
            EntityType::Chicken => "minecraft:chicken".to_string(),
            EntityType::Spider => "minecraft:spider".to_string(),
            EntityType::Enderman => "minecraft:enderman".to_string(),
            EntityType::Witch => "minecraft:witch".to_string(),
            EntityType::Arrow => "minecraft:arrow".to_string(),
            EntityType::Snowball => "minecraft:snowball".to_string(),
            EntityType::Egg => "minecraft:egg".to_string(),
            EntityType::EnderPearl => "minecraft:ender_pearl".to_string(),
            EntityType::Fireball => "minecraft:fireball".to_string(),
            EntityType::Item => "minecraft:item".to_string(),
            EntityType::ExperienceOrb => "minecraft:experience_orb".to_string(),
            EntityType::Tnt => "minecraft:tnt".to_string(),
            EntityType::FallingBlock => "minecraft:falling_block".to_string(),
            EntityType::Boat => "minecraft:boat".to_string(),
            EntityType::Minecart => "minecraft:minecart".to_string(),
            EntityType::Unknown(id) => id.clone(),
        }
    }
    
    /// 判断是否为生物实体
    pub fn is_living_entity(&self) -> bool {
        matches!(
            self,
            EntityType::Player |
            EntityType::Zombie | EntityType::Skeleton | EntityType::Creeper |
            EntityType::Cow | EntityType::Pig | EntityType::Sheep | EntityType::Chicken |
            EntityType::Spider | EntityType::Enderman | EntityType::Witch
        )
    }
    
    /// 判断是否为抛射物
    pub fn is_projectile(&self) -> bool {
        matches!(
            self,
            EntityType::Arrow | EntityType::Snowball | EntityType::Egg |
            EntityType::EnderPearl | EntityType::Fireball
        )
    }
}

/// 实体类型注册表
#[derive(Default)]
pub struct EntityRegistry {
    registry: HashMap<EntityType, fn(Entity) -> Box<dyn EntityAny>>,
}

impl EntityRegistry {
    pub fn new() -> Self {
        Self {
            registry: HashMap::new(),
        }
    }
    
    /// 注册实体类型
    pub fn register<E: EntityAny + 'static>(&mut self, entity_type: EntityType) {
        self.registry.insert(entity_type, |entity| {
            // 这里需要具体的实体类型转换逻辑
            // 暂时使用通用包装
            Box::new(GenericEntityWrapper(entity))
        });
    }
    
    /// 根据实体类型创建具体实体
    pub fn create_entity(&self, entity_type: EntityType, base_entity: Entity) -> Option<Box<dyn EntityAny>> {
        self.registry.get(&entity_type).map(|creator| creator(base_entity))
    }
    
    /// 根据命名空间ID创建实体
    pub fn create_entity_from_id(&self, id: &str, base_entity: Entity) -> Option<Box<dyn EntityAny>> {
        let entity_type = EntityType::from_namespaced_id(id);
        self.create_entity(entity_type, base_entity)
    }
}

/// 通用实体包装器，实现 EntityAny trait
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenericEntityWrapper(pub Entity);

impl EntityAny for GenericEntityWrapper {
    fn get_namespaced_id(&self) -> Option<&str> {
        self.0.id.as_deref()
    }
    
    fn get_entity_type(&self) -> EntityType {
        if let Some(id) = &self.0.id {
            EntityType::from_namespaced_id(id)
        } else {
            EntityType::Unknown("unknown".to_string())
        }
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
    
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    
    fn as_entity(&self) -> &Entity {
        &self.0
    }
    
    fn as_entity_mut(&mut self) -> &mut Entity {
        &mut self.0
    }
    
    fn clone_box(&self) -> Box<dyn EntityAny> {
        Box::new(self.clone())
    }
}

// 为具体实体类型实现 EntityAny
// 这里以僵尸为例，其他实体类型可以类似实现

/// 僵尸实体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZombieEntity {
    pub base: Entity,
    /// 僵尸特有字段：是否为幼年僵尸
    pub is_baby: bool,
    /// 僵尸特有字段：是否可以破坏门
    pub can_break_doors: bool,
    /// 僵尸特有字段：是否正在转化为溺尸
    pub converting_to_drowned: bool,
}

impl ZombieEntity {
    pub fn new(base: Entity) -> Self {
        Self {
            base,
            is_baby: false,
            can_break_doors: true,
            converting_to_drowned: false,
        }
    }
}

impl EntityAny for ZombieEntity {
    fn get_namespaced_id(&self) -> Option<&str> {
        Some("minecraft:zombie")
    }
    
    fn get_entity_type(&self) -> EntityType {
        EntityType::Zombie
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
    
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    
    fn as_entity(&self) -> &Entity {
        &self.base
    }
    
    fn as_entity_mut(&mut self) -> &mut Entity {
        &mut self.base
    }
    
    fn clone_box(&self) -> Box<dyn EntityAny> {
        Box::new(self.clone())
    }
}

/// 实体类型转换工具
pub struct EntityConverter;

impl EntityConverter {
    /// 将基础实体转换为具体类型的实体
    pub fn convert_to_specific(entity: Entity) -> Box<dyn EntityAny> {
        if let Some(id) = &entity.id {
            match id.as_str() {
                "minecraft:zombie" => Box::new(ZombieEntity::new(entity)),
                "minecraft:skeleton" => Box::new(GenericEntityWrapper(entity)),
                "minecraft:creeper" => Box::new(GenericEntityWrapper(entity)),
                // 添加更多实体类型的匹配...
                _ => Box::new(GenericEntityWrapper(entity)),
            }
        } else {
            Box::new(GenericEntityWrapper(entity))
        }
    }
    
    /// 尝试将 EntityAny 向下转换为具体类型
    pub fn downcast_ref<E: EntityAny + 'static>(entity: &dyn EntityAny) -> Option<&E> {
        entity.as_any().downcast_ref::<E>()
    }
    
    /// 尝试将 EntityAny 向下转换为可变具体类型
    pub fn downcast_mut<E: EntityAny + 'static>(entity: &mut dyn EntityAny) -> Option<&mut E> {
        entity.as_any_mut().downcast_mut::<E>()
    }
    
    /// 根据实体类型判断是否需要特殊处理
    pub fn needs_special_handling(entity_type: &EntityType) -> bool {
        matches!(
            entity_type,
            EntityType::Player | 
            EntityType::Zombie | 
            EntityType::Creeper // 添加需要特殊处理的实体类型
        )
    }
}

// 为 Entity 结构体添加 EntityAny 实现，使其可以作为基础实体使用
impl EntityAny for Entity {
    fn get_namespaced_id(&self) -> Option<&str> {
        self.id.as_deref()
    }
    
    fn get_entity_type(&self) -> EntityType {
        if let Some(id) = &self.id {
            EntityType::from_namespaced_id(id)
        } else {
            EntityType::Unknown("unknown".to_string())
        }
    }
    
    fn as_any(&self) -> &dyn Any {
        self
    }
    
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    
    fn as_entity(&self) -> &Entity {
        self
    }
    
    fn as_entity_mut(&mut self) -> &mut Entity {
        self
    }
    
    fn clone_box(&self) -> Box<dyn EntityAny> {
        Box::new(self.clone())
    }
}

// 扩展 Entity 结构体，添加类型相关的方法
impl Entity {
    /// 获取实体类型
    pub fn get_entity_type(&self) -> EntityType {
        if let Some(id) = &self.id {
            EntityType::from_namespaced_id(id)
        } else {
            EntityType::Unknown("unknown".to_string())
        }
    }
    
    /// 判断是否为生物实体
    pub fn is_living_entity(&self) -> bool {
        self.get_entity_type().is_living_entity()
    }
    
    /// 判断是否为抛射物
    pub fn is_projectile(&self) -> bool {
        self.get_entity_type().is_projectile()
    }
    
    /// 转换为具体类型的实体
    pub fn to_specific_entity(self) -> Box<dyn EntityAny> {
        EntityConverter::convert_to_specific(self)
    }
    
    /// 检查是否为特定类型的实体
    pub fn is_entity_type(&self, entity_type: EntityType) -> bool {
        self.get_entity_type() == entity_type
    }
    
    /// 检查命名空间ID是否匹配
    pub fn matches_id(&self, id: &str) -> bool {
        self.id.as_deref() == Some(id)
    }
}

// 在测试模块中添加 EntityAny 相关的测试
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_entity_type_conversion() {
        let zombie_entity = Entity {
            id: Some("minecraft:zombie".to_owned()),
            ..Default::default()
        };
        
        let entity_type = zombie_entity.get_entity_type();
        assert_eq!(entity_type, EntityType::Zombie);
        assert!(entity_type.is_living_entity());
        assert!(!entity_type.is_projectile());
        
        let arrow_entity = Entity {
            id: Some("minecraft:arrow".to_owned()),
            ..Default::default()
        };
        
        let arrow_type = arrow_entity.get_entity_type();
        assert_eq!(arrow_type, EntityType::Arrow);
        assert!(arrow_type.is_projectile());
        assert!(!arrow_type.is_living_entity());
    }
    
    #[test]
    fn test_entity_any_trait() {
        let mut entity = Entity {
            id: Some("minecraft:zombie".to_owned()),
            custom_name: Some("Test Zombie".to_owned()),
            ..Default::default()
        };
        
        // 测试基础实体实现 EntityAny
        assert_eq!(entity.get_namespaced_id(), Some("minecraft:zombie"));
        assert_eq!(entity.get_entity_type(), EntityType::Zombie);
        assert!(entity.is_living_entity());
        
        // 测试转换为具体类型
        let specific_entity = entity.clone().to_specific_entity();
        assert_eq!(specific_entity.get_entity_type(), EntityType::Zombie);
        
        // 测试类型匹配
        assert!(entity.matches_id("minecraft:zombie"));
        assert!(entity.is_entity_type(EntityType::Zombie));
    }
    
    #[test]
    fn test_entity_converter() {
        let entity = Entity {
            id: Some("minecraft:zombie".to_owned()),
            ..Default::default()
        };
        
        // 测试转换
        let specific_entity = EntityConverter::convert_to_specific(entity);
        assert_eq!(specific_entity.get_entity_type(), EntityType::Zombie);
        
        // 测试特殊处理判断
        assert!(EntityConverter::needs_special_handling(&EntityType::Zombie));
        assert!(EntityConverter::needs_special_handling(&EntityType::Player));
    }
    
    #[test]
    fn test_entity_registry() {
        let mut registry = EntityRegistry::new();
        
        // 注册实体类型
        registry.register::<GenericEntityWrapper>(EntityType::Zombie);
        registry.register::<GenericEntityWrapper>(EntityType::Skeleton);
        
        let base_entity = Entity {
            id: Some("minecraft:zombie".to_owned()),
            ..Default::default()
        };
        
        // 测试创建实体
        if let Some(specific_entity) = registry.create_entity_from_id("minecraft:zombie", base_entity) {
            assert_eq!(specific_entity.get_entity_type(), EntityType::Zombie);
        } else {
            panic!("Failed to create entity from registry");
        }
    }
    
    #[test]
    fn test_zombie_entity() {
        let base_entity = Entity {
            id: Some("minecraft:zombie".to_owned()),
            custom_name: Some("Baby Zombie".to_owned()),
            ..Default::default()
        };
        
        let mut zombie = ZombieEntity::new(base_entity);
        zombie.is_baby = true;
        zombie.can_break_doors = false;
        
        // 测试 ZombieEntity 实现 EntityAny
        assert_eq!(zombie.get_namespaced_id(), Some("minecraft:zombie"));
        assert_eq!(zombie.get_entity_type(), EntityType::Zombie);
        
        // 测试向下转换
        if let Some(zombie_ref) = EntityConverter::downcast_ref::<ZombieEntity>(&zombie) {
            assert!(zombie_ref.is_baby);
            assert!(!zombie_ref.can_break_doors);
        } else {
            panic!("Failed to downcast to ZombieEntity");
        }
    }
}