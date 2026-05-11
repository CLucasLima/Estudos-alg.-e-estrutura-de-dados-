use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {

    pub id: u32,

    pub name: String,

    pub category: String,

    pub brand: String,

    pub tags: Vec<String>,
}