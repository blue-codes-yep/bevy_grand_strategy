// Terrain system plugin
use bevy::prelude::*;
use crate::terrain::generation::{TerrainConfig, generate_voxel_grid};
use crate::terrain::rendering::spawn_terrain_entity;

pub struct TerrainPlugin;

impl Plugin for TerrainPlugin {
    fn build(&self, app: &mut App) {
        app
            // Initialize terrain configuration resource
            .init_resource::<TerrainConfig>()
            // Add terrain generation and rendering systems
            .add_systems(Startup, (
                generate_voxel_grid,
                spawn_terrain_entity,
            ).chain()); // Chain ensures voxel generation completes before rendering
    }
}
