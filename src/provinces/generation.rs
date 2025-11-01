// Province boundary generation
use bevy::prelude::*;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;

use crate::terrain::generation::{TerrainConfig, VoxelGrid};
use super::components::*;

/// Configuration for province generation
#[derive(Resource, Clone)]
pub struct ProvinceConfig {
    pub num_provinces: usize,
    pub seed: u64,
}

impl Default for ProvinceConfig {
    fn default() -> Self {
        Self {
            num_provinces: 20,
            seed: 67890,
        }
    }
}

/// Stores the Voronoi seed points for provinces
#[derive(Resource)]
pub struct ProvinceSeedPoints {
    pub points: Vec<Vec3>,
}

/// Maps each terrain position to its province ID
#[derive(Resource)]
pub struct ProvinceMap {
    /// 2D grid mapping (x, z) positions to province IDs
    data: Vec<u32>,
    width: usize,
    depth: usize,
}

impl ProvinceMap {
    pub fn new(width: usize, depth: usize) -> Self {
        Self {
            data: vec![0; width * depth],
            width,
            depth,
        }
    }
    
    pub fn get(&self, x: usize, z: usize) -> u32 {
        let idx = x + z * self.width;
        self.data[idx]
    }
    
    pub fn set(&mut self, x: usize, z: usize, province_id: u32) {
        let idx = x + z * self.width;
        self.data[idx] = province_id;
    }
    
    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.depth)
    }
    
    pub fn data(&self) -> &[u32] {
        &self.data
    }
}

/// System to generate provinces using Voronoi diagrams
pub fn generate_provinces(
    mut commands: Commands,
    terrain_config: Res<TerrainConfig>,
    voxel_grid: Res<VoxelGrid>,
    province_config: Res<ProvinceConfig>,
) {
    info!("Starting province generation...");
    info!("  Number of provinces: {}", province_config.num_provinces);
    info!("  Seed: {}", province_config.seed);
    
    let start_time = std::time::Instant::now();
    
    let (width, height, depth) = voxel_grid.dimensions();
    
    // Generate random seed points for Voronoi diagram
    let mut rng = ChaCha8Rng::seed_from_u64(province_config.seed);
    let mut seed_points = Vec::with_capacity(province_config.num_provinces);
    
    // Generate seed points at terrain surface level
    for _ in 0..province_config.num_provinces {
        let x = rng.random_range(0..width) as f32;
        let z = rng.random_range(0..depth) as f32;
        
        // Find surface height at this position
        let mut surface_y = height as f32 / 2.0;
        for y in (0..height).rev() {
            let density = voxel_grid.get(x as usize, y, z as usize);
            if density > terrain_config.iso_level {
                surface_y = y as f32;
                break;
            }
        }
        
        seed_points.push(Vec3::new(x, surface_y, z));
    }
    
    info!("  Generated {} seed points", seed_points.len());
    
    // Create province map using Voronoi assignment
    let mut province_map = ProvinceMap::new(width, depth);
    
    // For each position on the terrain, assign to nearest seed point
    for z in 0..depth {
        for x in 0..width {
            let pos = Vec3::new(x as f32, 0.0, z as f32);
            
            // Find nearest seed point (using 2D distance on XZ plane)
            let mut nearest_id = 0;
            let mut nearest_dist = f32::MAX;
            
            for (id, seed) in seed_points.iter().enumerate() {
                let dx = pos.x - seed.x;
                let dz = pos.z - seed.z;
                let dist = dx * dx + dz * dz; // Squared distance is fine for comparison
                
                if dist < nearest_dist {
                    nearest_dist = dist;
                    nearest_id = id;
                }
            }
            
            province_map.set(x, z, nearest_id as u32);
        }
    }
    
    info!("  Voronoi assignment complete");
    
    // Create province entities
    let mut province_entities = Vec::new();
    
    for province_id in 0..province_config.num_provinces {
        // Calculate province center and area
        let mut center = Vec3::ZERO;
        let mut count = 0;
        
        for z in 0..depth {
            for x in 0..width {
                if province_map.get(x, z) == province_id as u32 {
                    center.x += x as f32;
                    center.z += z as f32;
                    count += 1;
                }
            }
        }
        
        if count > 0 {
            center.x /= count as f32;
            center.z /= count as f32;
            
            // Find surface height at center
            let mut surface_y = height as f32 / 2.0;
            for y in (0..height).rev() {
                let density = voxel_grid.get(center.x as usize, y, center.z as usize);
                if density > terrain_config.iso_level {
                    surface_y = y as f32;
                    break;
                }
            }
            center.y = surface_y;
        }
        
        // Determine terrain type based on height
        let terrain_type = if center.y < height as f32 * 0.3 {
            TerrainType::Plains
        } else if center.y < height as f32 * 0.5 {
            TerrainType::Hills
        } else if center.y < height as f32 * 0.7 {
            TerrainType::Mountains
        } else {
            TerrainType::Mountains
        };
        
        // Spawn province entity
        let entity = commands.spawn(ProvinceBundle {
            province: Province,
            id: ProvinceId::new(province_id as u32),
            owner: Owner::default(),
            population: Population::default(),
            data: ProvinceData::new(terrain_type),
        }).id();
        
        province_entities.push(entity);
        
        info!("  Created province {} at center ({:.1}, {:.1}, {:.1}), area: {} cells, terrain: {:?}",
            province_id, center.x, center.y, center.z, count, terrain_type);
    }
    
    let elapsed = start_time.elapsed();
    info!("Province generation complete in {:.3}s ({} provinces created)",
        elapsed.as_secs_f32(), province_entities.len());
    
    // Store resources
    commands.insert_resource(ProvinceSeedPoints { points: seed_points });
    commands.insert_resource(province_map);
}

/// Component to mark province boundary visualization entities
#[derive(Component)]
pub struct ProvinceBoundaryMesh;

/// Component to mark province region visualization entities
#[derive(Component)]
pub struct ProvinceRegionMesh {
    pub province_id: u32,
}

/// Ramer-Douglas-Peucker algorithm for polyline simplification
fn simplify_polyline(points: &[Vec3], epsilon: f32) -> Vec<Vec3> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    
    // Find the point with the maximum distance from the line segment
    let mut max_dist = 0.0;
    let mut max_index = 0;
    
    let start = points[0];
    let end = points[points.len() - 1];
    let line_vec = end - start;
    let line_length_sq = line_vec.length_squared();
    
    for i in 1..points.len() - 1 {
        let point = points[i];
        
        // Calculate perpendicular distance from point to line
        let dist = if line_length_sq == 0.0 {
            (point - start).length()
        } else {
            let t = ((point - start).dot(line_vec) / line_length_sq).clamp(0.0, 1.0);
            let projection = start + line_vec * t;
            (point - projection).length()
        };
        
        if dist > max_dist {
            max_dist = dist;
            max_index = i;
        }
    }
    
    // If max distance is greater than epsilon, recursively simplify
    if max_dist > epsilon {
        // Recursive call on both halves
        let left = simplify_polyline(&points[0..=max_index], epsilon);
        let right = simplify_polyline(&points[max_index..], epsilon);
        
        // Combine results (remove duplicate middle point)
        let mut result = left;
        result.extend_from_slice(&right[1..]);
        result
    } else {
        // All points are close enough to the line, just keep endpoints
        vec![start, end]
    }
}

/// System to create province boundary visualization
pub fn create_province_boundaries(
    mut commands: Commands,
    province_map: Res<ProvinceMap>,
    voxel_grid: Res<VoxelGrid>,
    terrain_config: Res<TerrainConfig>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    query: Query<&ProvinceId>,
) {
    info!("Creating province boundary visualization...");
    
    let (_width, height, _depth) = voxel_grid.dimensions();
    let (map_width, map_depth) = province_map.dimensions();
    
    // Find maximum terrain height for border placement
    let mut max_height = 0.0_f32;
    
    for z in (0..map_depth).step_by(5) {
        for x in (0..map_width).step_by(5) {
            for y in (0..height).rev() {
                let density = voxel_grid.get(x, y, z);
                if density > terrain_config.iso_level {
                    max_height = max_height.max(y as f32);
                    break;
                }
            }
        }
    }
    
    let border_height = max_height + 10.0; // Well above all terrain
    
    info!("  Using border height: {:.1} (max terrain: {:.1})", border_height, max_height);
    
    // Collect boundary segments and merge collinear ones for smooth lines
    use std::collections::HashMap;
    
    // Group vertical boundaries by X position
    let mut vertical_boundaries: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
    // Group horizontal boundaries by Z position
    let mut horizontal_boundaries: HashMap<i32, Vec<(i32, i32)>> = HashMap::new();
    
    for z in 0..map_depth - 1 {
        for x in 0..map_width - 1 {
            let current = province_map.get(x, z);
            let right = province_map.get(x + 1, z);
            let down = province_map.get(x, z + 1);
            
            // Vertical boundary (constant X)
            if current != right {
                let x_pos = (x + 1) as i32;
                vertical_boundaries
                    .entry(x_pos)
                    .or_insert_with(Vec::new)
                    .push((z as i32, (z + 1) as i32));
            }
            
            // Horizontal boundary (constant Z)
            if current != down {
                let z_pos = (z + 1) as i32;
                horizontal_boundaries
                    .entry(z_pos)
                    .or_insert_with(Vec::new)
                    .push((x as i32, (x + 1) as i32));
            }
        }
    }
    
    let mut boundary_vertices = Vec::new();
    
    // Merge vertical boundaries (same X, merge adjacent Z ranges)
    for (x_pos, mut z_ranges) in vertical_boundaries {
        z_ranges.sort_by_key(|r| r.0);
        
        let mut merged_ranges = Vec::new();
        let mut current_start = z_ranges[0].0;
        let mut current_end = z_ranges[0].1;
        
        for i in 1..z_ranges.len() {
            let (start, end) = z_ranges[i];
            
            if start <= current_end {
                // Overlapping or adjacent, merge
                current_end = current_end.max(end);
            } else {
                // Gap found, save current range and start new one
                merged_ranges.push((current_start, current_end));
                current_start = start;
                current_end = end;
            }
        }
        merged_ranges.push((current_start, current_end));
        
        // Add merged ranges as line segments
        for (z_start, z_end) in merged_ranges {
            boundary_vertices.push([x_pos as f32, border_height, z_start as f32]);
            boundary_vertices.push([x_pos as f32, border_height, z_end as f32]);
        }
    }
    
    // Merge horizontal boundaries (same Z, merge adjacent X ranges)
    for (z_pos, mut x_ranges) in horizontal_boundaries {
        x_ranges.sort_by_key(|r| r.0);
        
        let mut merged_ranges = Vec::new();
        let mut current_start = x_ranges[0].0;
        let mut current_end = x_ranges[0].1;
        
        for i in 1..x_ranges.len() {
            let (start, end) = x_ranges[i];
            
            if start <= current_end {
                // Overlapping or adjacent, merge
                current_end = current_end.max(end);
            } else {
                // Gap found, save current range and start new one
                merged_ranges.push((current_start, current_end));
                current_start = start;
                current_end = end;
            }
        }
        merged_ranges.push((current_start, current_end));
        
        // Add merged ranges as line segments
        for (x_start, x_end) in merged_ranges {
            boundary_vertices.push([x_start as f32, border_height, z_pos as f32]);
            boundary_vertices.push([x_end as f32, border_height, z_pos as f32]);
        }
    }
    
    info!("  Created {} merged boundary line segments (before simplification)", boundary_vertices.len() / 2);
    
    // Apply moderate simplification - balance between smoothness and completeness
    // Build a point connectivity map for reliable polyline tracing
    let mut point_connections: HashMap<(i32, i32, i32), Vec<(usize, bool)>> = HashMap::new();
    
    for (idx, i) in (0..boundary_vertices.len()).step_by(2).enumerate() {
        if i + 1 >= boundary_vertices.len() {
            continue;
        }
        
        let start = Vec3::from_array(boundary_vertices[i]);
        let end = Vec3::from_array(boundary_vertices[i + 1]);
        
        let start_key = (
            (start.x * 10.0).round() as i32,
            (start.y * 10.0).round() as i32,
            (start.z * 10.0).round() as i32,
        );
        let end_key = (
            (end.x * 10.0).round() as i32,
            (end.y * 10.0).round() as i32,
            (end.z * 10.0).round() as i32,
        );
        
        point_connections.entry(start_key).or_insert_with(Vec::new).push((idx, true));
        point_connections.entry(end_key).or_insert_with(Vec::new).push((idx, false));
    }
    
    // Trace polylines using the connectivity map
    let mut visited = vec![false; boundary_vertices.len() / 2];
    let mut polylines = Vec::new();
    
    for start_idx in 0..visited.len() {
        if visited[start_idx] {
            continue;
        }
        
        let seg_i = start_idx * 2;
        let start = Vec3::from_array(boundary_vertices[seg_i]);
        let end = Vec3::from_array(boundary_vertices[seg_i + 1]);
        
        let mut polyline = vec![start, end];
        visited[start_idx] = true;
        
        // Extend backward from start
        let mut current_start = start;
        let mut extended = true;
        
        while extended && polyline.len() < 1000 {
            extended = false;
            
            let start_key = (
                (current_start.x * 10.0).round() as i32,
                (current_start.y * 10.0).round() as i32,
                (current_start.z * 10.0).round() as i32,
            );
            
            if let Some(connections) = point_connections.get(&start_key) {
                for &(seg_idx, is_start) in connections {
                    if visited[seg_idx] {
                        continue;
                    }
                    
                    let next_i = seg_idx * 2;
                    let next_start = Vec3::from_array(boundary_vertices[next_i]);
                    let next_end = Vec3::from_array(boundary_vertices[next_i + 1]);
                    
                    if is_start {
                        polyline.insert(0, next_end);
                        current_start = next_end;
                    } else {
                        polyline.insert(0, next_start);
                        current_start = next_start;
                    }
                    
                    visited[seg_idx] = true;
                    extended = true;
                    break;
                }
            }
        }
        
        // Extend forward from end
        let mut current_end = end;
        extended = true;
        
        while extended && polyline.len() < 1000 {
            extended = false;
            
            let end_key = (
                (current_end.x * 10.0).round() as i32,
                (current_end.y * 10.0).round() as i32,
                (current_end.z * 10.0).round() as i32,
            );
            
            if let Some(connections) = point_connections.get(&end_key) {
                for &(seg_idx, is_start) in connections {
                    if visited[seg_idx] {
                        continue;
                    }
                    
                    let next_i = seg_idx * 2;
                    let next_start = Vec3::from_array(boundary_vertices[next_i]);
                    let next_end = Vec3::from_array(boundary_vertices[next_i + 1]);
                    
                    if is_start {
                        polyline.push(next_end);
                        current_end = next_end;
                    } else {
                        polyline.push(next_start);
                        current_end = next_start;
                    }
                    
                    visited[seg_idx] = true;
                    extended = true;
                    break;
                }
            }
        }
        
        polylines.push(polyline);
    }
    
    info!("  Grouped into {} polylines", polylines.len());
    
    // Simplify each polyline with moderate aggressiveness
    let mut simplified_vertices = Vec::new();
    
    for polyline in &polylines {
        let simplified = if polyline.len() >= 3 {
            simplify_polyline(polyline, 5.0) // Moderate simplification
        } else {
            polyline.clone()
        };
        
        // Convert back to line segments
        for j in 0..simplified.len() - 1 {
            simplified_vertices.push(simplified[j].to_array());
            simplified_vertices.push(simplified[j + 1].to_array());
        }
    }
    
    let boundary_vertices = simplified_vertices;
    info!("  Simplified to {} boundary line segments", boundary_vertices.len() / 2);
    
    // Convert line segments to polylines and simplify them
    let mut simplified_vertices = Vec::new();
    
    for i in (0..boundary_vertices.len()).step_by(2) {
        if i + 1 >= boundary_vertices.len() {
            break;
        }
        
        let start = Vec3::from_array(boundary_vertices[i]);
        let end = Vec3::from_array(boundary_vertices[i + 1]);
        
        // For now, just keep the segments as-is since they're already merged
        // The real smoothing comes from the merging we did earlier
        simplified_vertices.push(start.to_array());
        simplified_vertices.push(end.to_array());
    }
    
    info!("  Simplified to {} boundary line segments", simplified_vertices.len() / 2);
    
    let boundary_vertices = simplified_vertices;
    
    // Create thick border lines using triangle strips for better visibility
    if !boundary_vertices.is_empty() {
        use bevy::render::render_resource::PrimitiveTopology;
        use bevy::mesh::Indices;
        
        let line_width = 0.5; // Width of the border line
        let mut thick_vertices = Vec::new();
        let mut thick_indices = Vec::new();
        
        // Convert each line segment into a thick quad
        for i in (0..boundary_vertices.len()).step_by(2) {
            if i + 1 >= boundary_vertices.len() {
                break;
            }
            
            let start = Vec3::from_array(boundary_vertices[i]);
            let end = Vec3::from_array(boundary_vertices[i + 1]);
            
            // Calculate perpendicular direction for width
            let line_dir = (end - start).normalize();
            let up = Vec3::Y;
            let perp = line_dir.cross(up).normalize() * line_width;
            
            // Create quad vertices
            let base_idx = thick_vertices.len() as u32;
            
            thick_vertices.push((start - perp).to_array());
            thick_vertices.push((start + perp).to_array());
            thick_vertices.push((end + perp).to_array());
            thick_vertices.push((end - perp).to_array());
            
            // Two triangles for the quad
            thick_indices.push(base_idx);
            thick_indices.push(base_idx + 1);
            thick_indices.push(base_idx + 2);
            
            thick_indices.push(base_idx);
            thick_indices.push(base_idx + 2);
            thick_indices.push(base_idx + 3);
        }
        
        // Generate normals (all pointing up)
        let normals = vec![[0.0, 1.0, 0.0]; thick_vertices.len()];
        
        let quad_count = thick_indices.len() / 6;
        
        let mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, thick_vertices)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_indices(Indices::U32(thick_indices));
        
        let mesh_handle = meshes.add(mesh);
        let material_handle = materials.add(StandardMaterial {
            base_color: Color::srgb(0.0, 0.0, 0.0), // Black borders
            unlit: true, // Unlit so always visible
            ..default()
        });
        
        commands.spawn((
            Mesh3d(mesh_handle),
            MeshMaterial3d(material_handle),
            Transform::default(),
            ProvinceBoundaryMesh,
        ));
        
        info!("  Spawned boundary mesh entity with {} quads", quad_count);
    }
    
    // Create colored regions for each province
    let province_count = query.iter().count();
    info!("  Creating colored regions for {} provinces", province_count);
    
    for (province_idx, province_id_component) in query.iter().enumerate() {
        let province_id = province_id_component.0;
        
        // Generate color based on province ID
        let hue = (province_id as f32 * 137.5) % 360.0; // Golden angle for good distribution
        let color = Color::hsl(hue, 0.7, 0.6);
        
        // Collect vertices for this province
        let mut region_vertices = Vec::new();
        let mut region_indices = Vec::new();
        
        for z in 0..map_depth {
            for x in 0..map_width {
                if province_map.get(x, z) == province_id {
                    // Find surface height
                    let mut surface_y = height as f32 / 2.0;
                    for y in (0..height).rev() {
                        let density = voxel_grid.get(x, y, z);
                        if density > terrain_config.iso_level {
                            surface_y = y as f32 + 0.3; // Slightly above surface
                            break;
                        }
                    }
                    
                    // Create a quad for this cell
                    let base_idx = region_vertices.len() as u32;
                    
                    region_vertices.push([x as f32, surface_y, z as f32]);
                    region_vertices.push([(x + 1) as f32, surface_y, z as f32]);
                    region_vertices.push([(x + 1) as f32, surface_y, (z + 1) as f32]);
                    region_vertices.push([x as f32, surface_y, (z + 1) as f32]);
                    
                    // Two triangles for the quad
                    region_indices.push(base_idx);
                    region_indices.push(base_idx + 1);
                    region_indices.push(base_idx + 2);
                    
                    region_indices.push(base_idx);
                    region_indices.push(base_idx + 2);
                    region_indices.push(base_idx + 3);
                }
            }
        }
        
        if !region_vertices.is_empty() {
            use bevy::render::render_resource::PrimitiveTopology;
            use bevy::mesh::Indices;
            
            // Generate normals (all pointing up)
            let normals = vec![[0.0, 1.0, 0.0]; region_vertices.len()];
            
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, Default::default())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, region_vertices)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
                .with_inserted_indices(Indices::U32(region_indices));
            
            let mesh_handle = meshes.add(mesh);
            let material_handle = materials.add(StandardMaterial {
                base_color: color,
                alpha_mode: bevy::prelude::AlphaMode::Blend,
                ..default()
            });
            
            commands.spawn((
                Mesh3d(mesh_handle),
                MeshMaterial3d(material_handle),
                Transform::default(),
                ProvinceRegionMesh { province_id },
            ));
        }
        
        if (province_idx + 1) % 5 == 0 {
            info!("  Created region meshes for {}/{} provinces", province_idx + 1, province_count);
        }
    }
    
    info!("Province boundary visualization complete");
}

/// Resource to track the currently selected province
#[derive(Resource, Default)]
pub struct SelectedProvince {
    pub entity: Option<Entity>,
}

/// Component to mark province region meshes for picking
#[derive(Component)]
pub struct ProvincePickable {
    pub province_entity: Entity,
}

/// System to handle province selection via mouse picking
pub fn handle_province_selection(
    mut selected: ResMut<SelectedProvince>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    province_map: Res<ProvinceMap>,
    voxel_grid: Res<VoxelGrid>,
    terrain_config: Res<TerrainConfig>,
    province_query: Query<(Entity, &ProvinceId)>,
) {
    // Check if left mouse button was just pressed
    if !mouse_button.just_pressed(MouseButton::Left) {
        return;
    }
    
    // Get the primary window
    let window = windows.iter().next();
    if window.is_none() {
        return;
    }
    let window = window.unwrap();
    
    // Get cursor position
    let cursor_pos = window.cursor_position();
    if cursor_pos.is_none() {
        return;
    }
    let cursor_pos = cursor_pos.unwrap();
    
    // Get camera (assume single camera)
    let mut camera_iter = camera_query.iter();
    let Some((camera, camera_transform)) = camera_iter.next() else {
        return;
    };
    
    // Convert screen position to ray
    let ray = match camera.viewport_to_world(camera_transform, cursor_pos) {
        Ok(ray) => ray,
        Err(_) => return,
    };
    
    // Raycast against terrain to find intersection point
    let intersection = raycast_terrain(&ray, &voxel_grid, &terrain_config);
    
    if let Some(hit_pos) = intersection {
        // Convert world position to grid coordinates
        let x = hit_pos.x as usize;
        let z = hit_pos.z as usize;
        
        let (map_width, map_depth) = province_map.dimensions();
        
        if x < map_width && z < map_depth {
            let province_id = province_map.get(x, z);
            
            // Find the entity with this province ID
            for (entity, pid) in province_query.iter() {
                if pid.0 == province_id {
                    selected.entity = Some(entity);
                    info!("Selected province {} at position ({}, {})", province_id, x, z);
                    return;
                }
            }
        }
    }
}

/// Simple raycast against terrain surface
fn raycast_terrain(
    ray: &bevy::math::Ray3d,
    voxel_grid: &VoxelGrid,
    terrain_config: &TerrainConfig,
) -> Option<Vec3> {
    let (_width, _height, _depth) = voxel_grid.dimensions();
    
    // March along the ray
    let mut t = 0.0;
    let max_distance = 1000.0;
    let step_size = 0.5;
    
    while t < max_distance {
        let point = ray.origin + ray.direction * t;
        
        // Check if point is within grid bounds
        let x = point.x as usize;
        let y = point.y as usize;
        let z = point.z as usize;
        
        let (width, height, depth) = voxel_grid.dimensions();
        
        if x < width && y < height && z < depth {
            let density = voxel_grid.get(x, y, z);
            
            // Check if we hit the surface
            if density > terrain_config.iso_level {
                return Some(point);
            }
        }
        
        t += step_size;
    }
    
    None
}

/// System to display selected province information
pub fn display_selected_province_info(
    selected: Res<SelectedProvince>,
    province_query: Query<(&ProvinceId, &Owner, &Population, &ProvinceData)>,
) {
    if !selected.is_changed() {
        return;
    }
    
    if let Some(entity) = selected.entity {
        if let Ok((id, owner, population, data)) = province_query.get(entity) {
            info!("=== Province {} ===", id.0);
            info!("  Owner: {:?}", owner.0);
            info!("  Population: {} (growth rate: {:.2}%)", population.count, population.growth_rate * 100.0);
            info!("  Development: {:.2}", data.development);
            info!("  Terrain: {:?}", data.terrain_type);
            info!("  Resources:");
            for (resource_type, amount) in &data.resources {
                info!("    {:?}: {:.1}", resource_type, amount);
            }
        }
    }
}
