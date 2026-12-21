use crab_nbt::serde::{de::{from_bytes, from_bytes_unnamed}, ser::{to_bytes, to_bytes_unnamed}};
use serde::{Deserialize, Serialize};
use bytes::Bytes;
use crab_nbt::serde::arrays::IntArray;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memories{
    // 暂时

}