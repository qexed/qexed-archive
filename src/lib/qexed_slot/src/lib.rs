// 使用正确的导入路径
use crab_nbt::serde::{de::{from_bytes, from_bytes_unnamed}, ser::{to_bytes, to_bytes_unnamed}};
use serde::{Deserialize, Serialize};
use bytes::Bytes;
use crab_nbt::serde::arrays::IntArray;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Slot {

}