pub mod throwable_projectile;
use serde::ser::SerializeSeq;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::Entity;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Projectile {
    #[serde(flatten)]
    pub entity: Entity,
}