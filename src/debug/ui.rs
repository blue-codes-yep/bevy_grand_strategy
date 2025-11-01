// Debug UI overlay
use bevy::prelude::*;
use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use crate::terrain::generation::{TerrainConfig, TerrainGenerationStats};
use crate::terrain::rendering::TerrainEntity;

/// Debug settings resource
#[derive(Resource)]
pub struct DebugSettings {
    pub show_debug_ui: bool,
    pub show_wireframe: bool,
}

impl Default for DebugSettings {
    fn default() -> Self {
        Self {
            show_debug_ui: true,
            show_wireframe: false,
        }
    }
}

/// Marker component for debug UI entities
#[derive(Component)]
pub struct DebugUiMarker;

/// System to handle keyboard input for debug settings
pub fn debug_input_system(
    mut debug_settings: ResMut<DebugSettings>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut terrain_materials: Query<&mut MeshMaterial3d<StandardMaterial>, With<TerrainEntity>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Toggle debug UI with F3
    if keyboard.just_pressed(KeyCode::F3) {
        debug_settings.show_debug_ui = !debug_settings.show_debug_ui;
    }

    // Toggle wireframe with F4
    if keyboard.just_pressed(KeyCode::F4) {
        debug_settings.show_wireframe = !debug_settings.show_wireframe;
        
        // Update terrain material
        for material_handle in terrain_materials.iter_mut() {
            if let Some(material) = materials.get_mut(material_handle.id()) {
                if debug_settings.show_wireframe {
                    material.base_color = Color::srgb(0.8, 0.8, 0.8);
                } else {
                    material.base_color = Color::srgb(0.3, 0.5, 0.3);
                }
            }
        }
    }
}

/// System to render debug UI overlay
pub fn debug_ui_system(
    mut commands: Commands,
    debug_settings: Res<DebugSettings>,
    diagnostics: Res<DiagnosticsStore>,
    terrain_config: Option<Res<TerrainConfig>>,
    terrain_stats: Option<Res<TerrainGenerationStats>>,
    terrain_query: Query<Entity, With<TerrainEntity>>,
    existing_ui: Query<Entity, With<DebugUiMarker>>,
) {
    // Clear existing UI
    for entity in existing_ui.iter() {
        commands.entity(entity).despawn();
    }

    if !debug_settings.show_debug_ui {
        return;
    }

    // Build debug text
    let mut debug_text = String::new();
    debug_text.push_str("=== TERRAIN DEBUG INFO ===\n\n");
    
    // Performance
    debug_text.push_str("Performance:\n");
    if let Some(fps_diagnostic) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) {
        if let Some(fps) = fps_diagnostic.smoothed() {
            debug_text.push_str(&format!("  FPS: {:.1}\n", fps));
        }
    }
    if let Some(frame_time) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FRAME_TIME) {
        if let Some(time) = frame_time.smoothed() {
            debug_text.push_str(&format!("  Frame Time: {:.2}ms\n", time));
        }
    }
    
    debug_text.push_str("\nTerrain Generation:\n");
    if let Some(config) = terrain_config {
        debug_text.push_str(&format!("  Dimensions: {}x{}x{}\n", config.width, config.height, config.depth));
        debug_text.push_str(&format!("  Seed: {}\n", config.seed));
        debug_text.push_str(&format!("  Noise Scale: {:.3}\n", config.noise_scale));
        debug_text.push_str(&format!("  ISO Level: {:.3}\n", config.iso_level));
    }
    
    if let Some(stats) = terrain_stats {
        debug_text.push_str(&format!("  Generation Time: {:.3}s\n", stats.generation_time_secs));
        debug_text.push_str(&format!("  Total Voxels: {}\n", stats.voxel_count));
        debug_text.push_str(&format!("  Voxels/sec: {:.0}\n", stats.voxel_count as f32 / stats.generation_time_secs));
        
        let performance_ok = stats.generation_time_secs < 10.0;
        if performance_ok {
            debug_text.push_str("  ✓ Performance requirement met (<10s)\n");
        } else {
            debug_text.push_str("  ✗ Performance requirement NOT met (≥10s)\n");
        }
    }
    
    debug_text.push_str("\nVisualization:\n");
    debug_text.push_str(&format!("  Wireframe: {}\n", if debug_settings.show_wireframe { "ON" } else { "OFF" }));
    
    debug_text.push_str("\nEntities:\n");
    let terrain_count = terrain_query.iter().count();
    debug_text.push_str(&format!("  Terrain Entities: {}\n", terrain_count));
    
    debug_text.push_str("\nControls:\n");
    debug_text.push_str("  F3: Toggle this UI\n");
    debug_text.push_str("  F4: Toggle wireframe\n");

    // Spawn debug text UI
    commands.spawn((
        DebugUiMarker,
        Text::new(debug_text),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(10.0),
            top: Val::Px(10.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 1.0, 1.0)),
    ));
}
