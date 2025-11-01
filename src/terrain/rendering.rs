// Terrain rendering system
use crate::terrain::generation::{TerrainConfig, VoxelGrid};
use crate::terrain::meshing::generate_mesh;
use bevy::prelude::*;

/// Marker component for the terrain entity
#[derive(Component)]
pub struct TerrainEntity;

/// Resource to hold the generated terrain mesh handle
#[derive(Resource)]
pub struct GeneratedTerrainMesh {
    pub mesh_handle: Handle<Mesh>,
}

/// System to spawn the terrain entity with mesh and material
/// This system runs after mesh generation and creates the visual terrain entity
pub fn spawn_terrain_entity(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    voxel_grid: Res<VoxelGrid>,
    config: Res<TerrainConfig>,
) {
    info!("Spawning terrain entity...");

    // Generate mesh using Marching Cubes algorithm
    let mesh = generate_mesh(&voxel_grid, &config);
    let mesh_handle = meshes.add(mesh);

    // Create a material for the terrain
    // Vertex colors are automatically used when present in the mesh
    let material_handle = materials.add(StandardMaterial {
        base_color: Color::WHITE, // White base to multiply with vertex colors
        perceptual_roughness: 0.9,
        ..default()
    });

    // Spawn the terrain entity with mesh and material components
    // The entity is marked as static (non-moving) for rendering optimization
    commands.spawn((
        TerrainEntity,
        Mesh3d(mesh_handle.clone()),
        MeshMaterial3d(material_handle),
        Transform::from_xyz(0.0, 0.0, 0.0),
        // Mark as static - this entity won't move, allowing for optimizations
        StaticMeshEntity,
    ));

    // Store the mesh handle as a resource for potential future use
    commands.insert_resource(GeneratedTerrainMesh { mesh_handle });

    info!("Terrain entity spawned and marked as static");
}

/// Marker component to indicate this mesh entity is static (non-moving)
/// This allows the renderer to apply optimizations for static geometry
#[derive(Component)]
pub struct StaticMeshEntity;
