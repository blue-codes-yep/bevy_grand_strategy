// Province ECS components
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Marker component for province entities
#[derive(Component, Debug, Clone, Copy)]
pub struct Province;

/// Unique identifier for each province
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ProvinceId(pub u32);

impl ProvinceId {
    pub fn new(id: u32) -> Self {
        Self(id)
    }
}

/// Owner of a province (optional - can be unowned)
#[derive(Component, Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Owner(pub Option<Entity>);

impl Default for Owner {
    fn default() -> Self {
        Self(None)
    }
}

impl Owner {
    pub fn new(owner: Option<Entity>) -> Self {
        Self(owner)
    }
    
    pub fn is_owned(&self) -> bool {
        self.0.is_some()
    }
    
    pub fn get(&self) -> Option<Entity> {
        self.0
    }
}

/// Population tracking for a province
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct Population {
    pub count: u64,
    pub growth_rate: f32,
}

impl Default for Population {
    fn default() -> Self {
        Self {
            count: 10000,
            growth_rate: 0.01,
        }
    }
}

impl Population {
    pub fn new(count: u64, growth_rate: f32) -> Self {
        Self { count, growth_rate }
    }
}

/// Resource types for economic simulation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceType {
    Food,
    Wood,
    Stone,
    Iron,
    Gold,
}

/// Terrain type for provinces
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TerrainType {
    Plains,
    Hills,
    Mountains,
    Forest,
    Desert,
    Water,
}

impl Default for TerrainType {
    fn default() -> Self {
        Self::Plains
    }
}

/// Economic and resource data for a province
#[derive(Component, Debug, Clone, Serialize, Deserialize)]
pub struct ProvinceData {
    pub resources: HashMap<ResourceType, f32>,
    pub development: f32,
    pub terrain_type: TerrainType,
}

impl Default for ProvinceData {
    fn default() -> Self {
        let mut resources = HashMap::new();
        resources.insert(ResourceType::Food, 100.0);
        resources.insert(ResourceType::Wood, 50.0);
        resources.insert(ResourceType::Stone, 30.0);
        resources.insert(ResourceType::Iron, 10.0);
        resources.insert(ResourceType::Gold, 5.0);
        
        Self {
            resources,
            development: 1.0,
            terrain_type: TerrainType::default(),
        }
    }
}

impl ProvinceData {
    pub fn new(terrain_type: TerrainType) -> Self {
        let mut data = Self::default();
        data.terrain_type = terrain_type;
        data
    }
    
    pub fn get_resource(&self, resource_type: ResourceType) -> f32 {
        *self.resources.get(&resource_type).unwrap_or(&0.0)
    }
    
    pub fn add_resource(&mut self, resource_type: ResourceType, amount: f32) {
        *self.resources.entry(resource_type).or_insert(0.0) += amount;
    }
}

/// Component bundle for creating a province entity
#[derive(Bundle)]
pub struct ProvinceBundle {
    pub province: Province,
    pub id: ProvinceId,
    pub owner: Owner,
    pub population: Population,
    pub data: ProvinceData,
}
