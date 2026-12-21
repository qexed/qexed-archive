pub mod player;
use crate::living_entity::LivingEntity;
use serde::{Deserialize,  Serialize};
#[derive(Debug, Clone, Serialize, Deserialize,Default)]
pub struct Avatar {
    #[serde(flatten)]
    pub living_entity: LivingEntity
}
