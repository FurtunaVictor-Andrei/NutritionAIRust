use serde::Deserialize;
pub enum Timing { Eaten, Planned }   

pub struct ParsedItem {
    pub name: String,        
    pub quantity: f32,
    pub unit: String,        
    pub timing: Timing,
}


#[derive(Debug, Clone, Deserialize)]
pub struct Food {
    pub id: u32,
    pub name: String,
    pub cal100g: f32,
    pub protein100g: f32,
    pub carbs100g: f32,
    pub fat100g: f32,
}