// Voxel grid generation with noise
use bevy::prelude::*;

/// Configuration for terrain generation
#[derive(Resource, Clone)]
pub struct TerrainConfig {
    pub width: usize,
    pub height: usize,
    pub depth: usize,
    pub seed: u64,
    pub noise_scale: f32,
    pub iso_level: f32,
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self {
            width: 512,
            height: 128,
            depth: 512,
            seed: 12345,
            noise_scale: 0.008, // Larger scale for broader terrain features
            iso_level: 0.5, // Surface threshold for height-based terrain
        }
    }
}

/// 3D voxel grid storing density values
#[derive(Resource)]
pub struct VoxelGrid {
    data: Vec<f32>,
    dimensions: (usize, usize, usize),
}

impl VoxelGrid {
    /// Create a new voxel grid with the given dimensions
    pub fn new(width: usize, height: usize, depth: usize) -> Self {
        let size = width * height * depth;
        Self {
            data: vec![0.0; size],
            dimensions: (width, height, depth),
        }
    }

    /// Get the dimensions of the voxel grid
    pub fn dimensions(&self) -> (usize, usize, usize) {
        self.dimensions
    }

    /// Convert 3D coordinates to 1D index
    #[inline]
    pub fn index(&self, x: usize, y: usize, z: usize) -> usize {
        let (width, height, _depth) = self.dimensions;
        x + y * width + z * width * height
    }

    /// Get voxel value at coordinates
    pub fn get(&self, x: usize, y: usize, z: usize) -> f32 {
        let idx = self.index(x, y, z);
        self.data[idx]
    }

    /// Set voxel value at coordinates
    pub fn set(&mut self, x: usize, y: usize, z: usize, value: f32) {
        let idx = self.index(x, y, z);
        self.data[idx] = value;
    }

    /// Get reference to the raw data
    pub fn data(&self) -> &[f32] {
        &self.data
    }

    /// Get mutable reference to the raw data
    pub fn data_mut(&mut self) -> &mut [f32] {
        &mut self.data
    }
}

use noise::{NoiseFn, Perlin};

/// Resource to track terrain generation timing
#[derive(Resource)]
pub struct TerrainGenerationStats {
    pub generation_time_secs: f32,
    pub voxel_count: usize,
}

/// System to generate voxel grid using Perlin noise
pub fn generate_voxel_grid(
    mut commands: Commands,
    config: Res<TerrainConfig>,
) {
    info!("Starting voxel grid generation...");
    info!("  Dimensions: {}x{}x{}", config.width, config.height, config.depth);
    info!("  Seed: {}", config.seed);
    info!("  Noise scale: {}", config.noise_scale);
    info!("  ISO level: {}", config.iso_level);
    
    let start_time = std::time::Instant::now();

    let mut grid = VoxelGrid::new(config.width, config.height, config.depth);
    let perlin = Perlin::new(config.seed as u32);

    let (width, height, depth) = grid.dimensions();
    let total_voxels = width * height * depth;

    // Generate voxel density values using layered noise for natural terrain
    for z in 0..depth {
        for y in 0..height {
            for x in 0..width {
                let nx = x as f64 * config.noise_scale as f64;
                let nz = z as f64 * config.noise_scale as f64;

                // Sample 2D noise for base terrain height (multiple octaves for detail)
                // Base noise creates large continental features
                let base_noise = perlin.get([nx, nz]) as f32;
                // Detail adds regional variation
                let detail_noise = perlin.get([nx * 3.0, nz * 3.0]) as f32 * 0.3;
                // Fine noise adds local texture
                let fine_noise = perlin.get([nx * 8.0, nz * 8.0]) as f32 * 0.15;
                
                // Combine noise octaves for varied terrain
                let combined_noise = base_noise + detail_noise + fine_noise;
                
                // Normalize to 0-1 range
                let normalized = (combined_noise + 1.45) / 2.9; // Account for octave sum
                
                // Apply power curve to create distinct regions
                // Lower values (< 0.5) stay flat, higher values become mountains
                let shaped = if normalized < 0.5 {
                    // Flatten low areas more (plains)
                    normalized * 0.8
                } else {
                    // Steepen high areas (mountains)
                    0.4 + (normalized - 0.5) * 1.4
                };
                
                // Map to terrain height with good range (15-75% of height)
                let terrain_height = shaped * 0.6 + 0.15;
                let target_height = terrain_height * height as f32;

                // Calculate density: positive below surface, negative above
                // This creates a solid terrain with a clear surface
                let density = target_height - y as f32;

                grid.set(x, y, z, density);
            }
        }
    }

    let elapsed = start_time.elapsed();
    let elapsed_secs = elapsed.as_secs_f32();
    
    info!(
        "Voxel grid generation complete in {:.3}s ({} voxels, {:.0} voxels/sec)",
        elapsed_secs,
        total_voxels,
        total_voxels as f32 / elapsed_secs
    );

    // Store generation statistics
    commands.insert_resource(TerrainGenerationStats {
        generation_time_secs: elapsed_secs,
        voxel_count: total_voxels,
    });

    commands.insert_resource(grid);
}
