mod ui;

use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use city_sim_core::{
    PersonId, RenderId, RenderLocation, RenderPlaceKind, RenderPoint, RenderSnapshot, RoadEdgeId,
    RoadNodeId, SimulationEngine, World,
};
use std::collections::{HashMap, HashSet};
use ui::{UiScreen, UiState};

const SIM_STEP_SECONDS: f32 = 0.75;
const MAP_SCALE: f32 = 0.64;
const ROAD_WIDTH_SCALE: f32 = 1.35;
const ROAD_MARKING_WIDTH: f32 = 0.55;
const ROAD_MARKING_INSET: f32 = 11.0;
const WORLD_BACKGROUND_SIZE: f32 = 2400.0;
const WORLD_GRID_SPACING: f32 = 64.0;
const CAMERA_MIN_SCALE: f32 = 0.35;
const CAMERA_MAX_SCALE: f32 = 3.5;
const CAMERA_ZOOM_PER_LINE: f32 = 0.14;
const CAMERA_ZOOM_PER_PIXEL: f32 = 0.0012;
const HUD_POINTER_GUARD_PX: f32 = 92.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "City Builder Bevy 2D".to_owned(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<bevy::input_focus::InputFocus>()
        .insert_resource(ClearColor(terrain_base_color()))
        .insert_resource(SimulationState::new())
        .insert_resource(PresentationEntities::default())
        .insert_resource(CameraControlState::default())
        .insert_resource(UiState::default())
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                ui::keyboard_shortcuts,
                ui::menu_button_interactions,
                camera_mouse_pan,
                camera_mouse_zoom,
                advance_simulation,
                sync_snapshot,
                ui::rebuild_ui,
                ui::update_live_status_text,
            ),
        )
        .run();
}

#[derive(Resource)]
struct SimulationState {
    engine: SimulationEngine,
    accumulator: f32,
}

impl SimulationState {
    fn new() -> Self {
        Self {
            engine: SimulationEngine::new(World::tiny_commute_city()),
            accumulator: 0.0,
        }
    }

    fn reset_city(&mut self) {
        self.engine = SimulationEngine::new(World::tiny_commute_city());
        self.accumulator = 0.0;
    }

    fn snapshot(&self) -> RenderSnapshot {
        self.engine.render_snapshot()
    }
}

#[derive(Resource, Default)]
struct PresentationEntities {
    by_scene_id: HashMap<SceneObjectId, Entity>,
}

#[derive(Resource)]
struct RoadRenderAssets {
    circle: Handle<Mesh>,
    body: Handle<ColorMaterial>,
    carriageway: Handle<ColorMaterial>,
    signal: Handle<ColorMaterial>,
}

#[derive(Resource)]
pub(crate) struct CameraControlState {
    pub(crate) zoom_percent: u16,
}

impl Default for CameraControlState {
    fn default() -> Self {
        Self { zoom_percent: 100 }
    }
}

#[derive(Component)]
struct PresentationObject {
    scene_id: SceneObjectId,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum SceneObjectId {
    TerrainBase,
    TerrainGridVertical(i32),
    TerrainGridHorizontal(i32),
    TerrainPark(usize),
    Render(RenderId),
    RoadBody(RoadEdgeId, usize),
    RoadCarriageway(RoadEdgeId, usize),
    RoadMarking(RoadEdgeId, usize),
    RoadBodyJoin(RoadEdgeId, usize),
    RoadCarriagewayJoin(RoadEdgeId, usize),
    RoadJunctionBody(RoadNodeId),
    RoadJunctionCarriageway(RoadNodeId),
    TrafficSignal(RoadNodeId),
}

fn setup(
    mut commands: Commands,
    mut font_assets: ResMut<Assets<Font>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let ui_fonts = ui::load_ui_fonts(&mut font_assets);
    commands.spawn(Camera2d);
    spawn_world_background(&mut commands);
    commands.insert_resource(ui_fonts);
    commands.insert_resource(RoadRenderAssets {
        circle: meshes.add(Circle::new(1.0)),
        body: materials.add(ColorMaterial::from_color(road_body_color())),
        carriageway: materials.add(ColorMaterial::from_color(carriageway_color())),
        signal: materials.add(ColorMaterial::from_color(signal_color())),
    });
}

fn camera_mouse_pan(
    ui: Res<UiState>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mut motion_reader: MessageReader<MouseMotion>,
    mut camera: Query<(&mut Transform, &Projection), With<Camera2d>>,
) {
    let mut delta = Vec2::ZERO;
    for motion in motion_reader.read() {
        delta += motion.delta;
    }

    if delta == Vec2::ZERO || !matches!(ui.screen, UiScreen::Playing | UiScreen::PauseMenu) {
        return;
    }

    let is_secondary_drag =
        mouse_buttons.pressed(MouseButton::Middle) || mouse_buttons.pressed(MouseButton::Right);
    let is_primary_map_drag =
        mouse_buttons.pressed(MouseButton::Left) && !pointer_is_in_hud(&primary_window);
    if !is_secondary_drag && !is_primary_map_drag {
        return;
    }

    let Ok((mut transform, projection)) = camera.single_mut() else {
        return;
    };
    let Projection::Orthographic(projection) = projection else {
        return;
    };

    transform.translation.x -= delta.x * projection.scale;
    transform.translation.y += delta.y * projection.scale;
}

fn pointer_is_in_hud(primary_window: &Query<&Window, With<PrimaryWindow>>) -> bool {
    let Ok(window) = primary_window.single() else {
        return false;
    };
    let Some(cursor_position) = window.cursor_position() else {
        return false;
    };
    cursor_position.y >= window.height() - HUD_POINTER_GUARD_PX
}

fn camera_mouse_zoom(
    ui: Res<UiState>,
    primary_window: Query<&Window, With<PrimaryWindow>>,
    mut wheel_reader: MessageReader<MouseWheel>,
    mut camera: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
    mut camera_state: ResMut<CameraControlState>,
) {
    if !matches!(ui.screen, UiScreen::Playing | UiScreen::PauseMenu) {
        return;
    }

    let mut scroll = 0.0;
    for event in wheel_reader.read() {
        let unit_scale = match event.unit {
            MouseScrollUnit::Line => CAMERA_ZOOM_PER_LINE,
            MouseScrollUnit::Pixel => CAMERA_ZOOM_PER_PIXEL,
        };
        scroll += event.y * unit_scale;
    }

    if scroll.abs() <= f32::EPSILON {
        return;
    }

    let Ok(window) = primary_window.single() else {
        return;
    };
    let Some(cursor_position) = window.cursor_position() else {
        return;
    };
    let window_size = window.size();
    if window_size.x <= 0.0 || window_size.y <= 0.0 {
        return;
    }

    let Ok((mut transform, mut projection)) = camera.single_mut() else {
        return;
    };
    let Projection::Orthographic(projection) = projection.as_mut() else {
        return;
    };

    let before_scale = projection.scale;
    let after_scale =
        (before_scale * (1.0 - scroll).max(0.2)).clamp(CAMERA_MIN_SCALE, CAMERA_MAX_SCALE);
    if (after_scale - before_scale).abs() <= f32::EPSILON {
        return;
    }

    let cursor_offset = cursor_position - window_size * 0.5;
    let cursor_world = screen_offset_to_world(cursor_offset, before_scale, transform.translation);
    projection.scale = after_scale;
    camera_state.zoom_percent = camera_zoom_percent(after_scale);
    let new_cursor_world_offset = Vec2::new(
        cursor_offset.x * after_scale,
        -cursor_offset.y * after_scale,
    );
    transform.translation.x = cursor_world.x - new_cursor_world_offset.x;
    transform.translation.y = cursor_world.y - new_cursor_world_offset.y;
}

fn screen_offset_to_world(screen_offset: Vec2, scale: f32, camera_translation: Vec3) -> Vec2 {
    Vec2::new(
        camera_translation.x + screen_offset.x * scale,
        camera_translation.y - screen_offset.y * scale,
    )
}

fn camera_zoom_percent(scale: f32) -> u16 {
    (100.0 / scale).round().clamp(1.0, 999.0) as u16
}

fn spawn_world_background(commands: &mut Commands) {
    commands.spawn((
        Sprite::from_color(terrain_base_color(), Vec2::ONE),
        Transform::from_xyz(0.0, 0.0, -10.0).with_scale(Vec3::new(
            WORLD_BACKGROUND_SIZE,
            WORLD_BACKGROUND_SIZE,
            1.0,
        )),
        PresentationObject {
            scene_id: SceneObjectId::TerrainBase,
        },
    ));

    let half = WORLD_BACKGROUND_SIZE * 0.5;
    let count = (half / WORLD_GRID_SPACING).ceil() as i32;
    for index in -count..=count {
        let position = index as f32 * WORLD_GRID_SPACING;
        commands.spawn((
            Sprite::from_color(grid_line_color(), Vec2::ONE),
            Transform::from_xyz(position, 0.0, -9.0).with_scale(Vec3::new(
                1.0,
                WORLD_BACKGROUND_SIZE,
                1.0,
            )),
            PresentationObject {
                scene_id: SceneObjectId::TerrainGridVertical(index),
            },
        ));
        commands.spawn((
            Sprite::from_color(grid_line_color(), Vec2::ONE),
            Transform::from_xyz(0.0, position, -9.0).with_scale(Vec3::new(
                WORLD_BACKGROUND_SIZE,
                1.0,
                1.0,
            )),
            PresentationObject {
                scene_id: SceneObjectId::TerrainGridHorizontal(index),
            },
        ));
    }

    for (index, position, scale, color) in [
        (
            0,
            Vec2::new(-260.0, -190.0),
            Vec2::new(180.0, 120.0),
            Color::srgba(0.22, 0.48, 0.32, 0.48),
        ),
        (
            1,
            Vec2::new(245.0, 145.0),
            Vec2::new(220.0, 150.0),
            Color::srgba(0.2, 0.44, 0.29, 0.42),
        ),
        (
            2,
            Vec2::new(0.0, -45.0),
            Vec2::new(150.0, 110.0),
            Color::srgba(0.27, 0.5, 0.34, 0.36),
        ),
    ] {
        commands.spawn((
            Sprite::from_color(color, Vec2::ONE),
            Transform::from_xyz(position.x, position.y, -8.0)
                .with_scale(Vec3::new(scale.x, scale.y, 1.0)),
            PresentationObject {
                scene_id: SceneObjectId::TerrainPark(index),
            },
        ));
    }
}

fn advance_simulation(time: Res<Time>, ui: Res<UiState>, mut state: ResMut<SimulationState>) {
    if !matches!(ui.screen, UiScreen::Playing) {
        return;
    }

    state.accumulator += time.delta_secs() * f32::from(ui.speed_scale);
    while state.accumulator >= SIM_STEP_SECONDS {
        state.engine.tick();
        state.accumulator -= SIM_STEP_SECONDS;
    }
}

fn sync_snapshot(
    mut commands: Commands,
    mut map: ResMut<PresentationEntities>,
    road_assets: Res<RoadRenderAssets>,
    state: Res<SimulationState>,
    mut objects: Query<(&mut Transform, &mut Sprite), With<PresentationObject>>,
    mut mesh_objects: Query<&mut Transform, (With<PresentationObject>, Without<Sprite>)>,
    object_ids: Query<(Entity, &PresentationObject)>,
) {
    let snapshot = state.snapshot();
    let mut seen = HashSet::new();
    mark_static_background_seen(&mut seen);

    sync_roads(
        &mut commands,
        &mut map,
        &road_assets,
        &mut objects,
        &mut mesh_objects,
        &snapshot,
        &mut seen,
    );

    for place in &snapshot.places {
        let scene_id = SceneObjectId::Render(place.id);
        let position = map_point(place.position);
        let color = match place.kind {
            RenderPlaceKind::Home => Color::srgb(0.24, 0.46, 0.8),
            RenderPlaceKind::Work => Color::srgb(0.79, 0.61, 0.27),
        };
        let transform =
            Transform::from_xyz(position.x, position.y, 2.0).with_scale(Vec3::new(34.0, 34.0, 1.0));
        sync_sprite(
            &mut commands,
            &mut map,
            &mut objects,
            scene_id,
            transform,
            color,
        );
        seen.insert(scene_id);
    }

    for person in &snapshot.persons {
        let scene_id = SceneObjectId::Render(person.id);
        let position = person_position(&snapshot, person.person_id, state.accumulator);
        let transform =
            Transform::from_xyz(position.x, position.y, 5.0).with_scale(Vec3::new(14.0, 14.0, 1.0));
        sync_sprite(
            &mut commands,
            &mut map,
            &mut objects,
            scene_id,
            transform,
            Color::srgb(0.9, 0.25, 0.23),
        );
        seen.insert(scene_id);
    }

    for (entity, object) in &object_ids {
        if !seen.contains(&object.scene_id) {
            commands.entity(entity).despawn();
            map.by_scene_id.remove(&object.scene_id);
        }
    }
}

fn mark_static_background_seen(seen: &mut HashSet<SceneObjectId>) {
    seen.insert(SceneObjectId::TerrainBase);
    let half = WORLD_BACKGROUND_SIZE * 0.5;
    let count = (half / WORLD_GRID_SPACING).ceil() as i32;
    for index in -count..=count {
        seen.insert(SceneObjectId::TerrainGridVertical(index));
        seen.insert(SceneObjectId::TerrainGridHorizontal(index));
    }
    for index in 0..3 {
        seen.insert(SceneObjectId::TerrainPark(index));
    }
}

fn sync_sprite(
    commands: &mut Commands,
    map: &mut PresentationEntities,
    objects: &mut Query<(&mut Transform, &mut Sprite), With<PresentationObject>>,
    scene_id: SceneObjectId,
    transform: Transform,
    color: Color,
) {
    if let Some(entity) = map.by_scene_id.get(&scene_id).copied() {
        if let Ok((mut current_transform, mut sprite)) = objects.get_mut(entity) {
            *current_transform = transform;
            sprite.color = color;
            return;
        }
    }

    let entity = commands
        .spawn((
            Sprite::from_color(color, Vec2::ONE),
            transform,
            PresentationObject { scene_id },
        ))
        .id();
    map.by_scene_id.insert(scene_id, entity);
}

fn sync_roads(
    commands: &mut Commands,
    map: &mut PresentationEntities,
    road_assets: &RoadRenderAssets,
    objects: &mut Query<(&mut Transform, &mut Sprite), With<PresentationObject>>,
    mesh_objects: &mut Query<&mut Transform, (With<PresentationObject>, Without<Sprite>)>,
    snapshot: &RenderSnapshot,
    seen: &mut HashSet<SceneObjectId>,
) {
    let mut junction_widths: HashMap<RoadNodeId, (f32, f32)> = HashMap::new();
    for edge in &snapshot.road_edges {
        for node in [edge.from, edge.to] {
            let entry = junction_widths.entry(node).or_default();
            entry.0 = entry.0.max(edge.road_width_m * ROAD_WIDTH_SCALE);
            entry.1 = entry.1.max(edge.carriageway_width_m * ROAD_WIDTH_SCALE);
        }

        for (index, segment) in edge.path.windows(2).enumerate() {
            let from = map_point(segment[0]);
            let to = map_point(segment[1]);
            if from.distance_squared(to) <= f32::EPSILON {
                continue;
            }

            let body_id = SceneObjectId::RoadBody(edge.edge_id, index);
            sync_road_segment(
                commands,
                map,
                objects,
                body_id,
                from,
                to,
                edge.road_width_m * ROAD_WIDTH_SCALE,
                0.5,
                road_body_color(),
            );
            seen.insert(body_id);

            let carriageway_id = SceneObjectId::RoadCarriageway(edge.edge_id, index);
            sync_road_segment(
                commands,
                map,
                objects,
                carriageway_id,
                from,
                to,
                edge.carriageway_width_m * ROAD_WIDTH_SCALE,
                0.7,
                carriageway_color(),
            );
            seen.insert(carriageway_id);

            let marking_id = SceneObjectId::RoadMarking(edge.edge_id, index);
            if let Some((mark_from, mark_to)) = inset_segment(from, to, ROAD_MARKING_INSET) {
                sync_road_segment(
                    commands,
                    map,
                    objects,
                    marking_id,
                    mark_from,
                    mark_to,
                    ROAD_MARKING_WIDTH,
                    0.9,
                    Color::srgba(0.98, 0.8, 0.16, 0.58),
                );
                seen.insert(marking_id);
            }
        }

        for (point_index, point) in edge.path.iter().copied().enumerate() {
            let position = map_point(point);
            let body_id = SceneObjectId::RoadBodyJoin(edge.edge_id, point_index);
            sync_circle(
                commands,
                map,
                road_assets,
                mesh_objects,
                body_id,
                position,
                edge.road_width_m * ROAD_WIDTH_SCALE * 0.5,
                0.6,
                RoadCircleMaterial::Body,
            );
            seen.insert(body_id);

            let carriageway_id = SceneObjectId::RoadCarriagewayJoin(edge.edge_id, point_index);
            sync_circle(
                commands,
                map,
                road_assets,
                mesh_objects,
                carriageway_id,
                position,
                edge.carriageway_width_m * ROAD_WIDTH_SCALE * 0.5,
                0.8,
                RoadCircleMaterial::Carriageway,
            );
            seen.insert(carriageway_id);
        }
    }

    for node in &snapshot.road_nodes {
        let position = map_point(node.position);
        let (road_width, carriageway_width) = junction_widths
            .get(&node.node_id)
            .copied()
            .unwrap_or((13.0, 7.0));

        let body_id = SceneObjectId::RoadJunctionBody(node.node_id);
        sync_circle(
            commands,
            map,
            road_assets,
            mesh_objects,
            body_id,
            position,
            road_width * 0.58,
            0.65,
            RoadCircleMaterial::Body,
        );
        seen.insert(body_id);

        let carriageway_id = SceneObjectId::RoadJunctionCarriageway(node.node_id);
        sync_circle(
            commands,
            map,
            road_assets,
            mesh_objects,
            carriageway_id,
            position,
            carriageway_width * 0.6,
            0.85,
            RoadCircleMaterial::Carriageway,
        );
        seen.insert(carriageway_id);

        if node.has_signal {
            let signal_id = SceneObjectId::TrafficSignal(node.node_id);
            sync_circle(
                commands,
                map,
                road_assets,
                mesh_objects,
                signal_id,
                position + Vec2::new(road_width * 0.26, -road_width * 0.26),
                2.5,
                1.35,
                RoadCircleMaterial::Signal,
            );
            seen.insert(signal_id);
        }
    }
}

#[derive(Debug, Copy, Clone)]
enum RoadCircleMaterial {
    Body,
    Carriageway,
    Signal,
}

fn sync_circle(
    commands: &mut Commands,
    map: &mut PresentationEntities,
    road_assets: &RoadRenderAssets,
    mesh_objects: &mut Query<&mut Transform, (With<PresentationObject>, Without<Sprite>)>,
    scene_id: SceneObjectId,
    position: Vec2,
    radius: f32,
    z: f32,
    material: RoadCircleMaterial,
) {
    let transform =
        Transform::from_xyz(position.x, position.y, z).with_scale(Vec3::splat(radius.max(0.5)));
    if let Some(entity) = map.by_scene_id.get(&scene_id).copied() {
        if let Ok(mut current_transform) = mesh_objects.get_mut(entity) {
            *current_transform = transform;
            return;
        }
    }

    let material = match material {
        RoadCircleMaterial::Body => road_assets.body.clone(),
        RoadCircleMaterial::Carriageway => road_assets.carriageway.clone(),
        RoadCircleMaterial::Signal => road_assets.signal.clone(),
    };
    let entity = commands
        .spawn((
            Mesh2d(road_assets.circle.clone()),
            MeshMaterial2d(material),
            transform,
            PresentationObject { scene_id },
        ))
        .id();
    map.by_scene_id.insert(scene_id, entity);
}

fn sync_road_segment(
    commands: &mut Commands,
    map: &mut PresentationEntities,
    objects: &mut Query<(&mut Transform, &mut Sprite), With<PresentationObject>>,
    scene_id: SceneObjectId,
    from: Vec2,
    to: Vec2,
    width: f32,
    z: f32,
    color: Color,
) {
    let delta = to - from;
    let midpoint = from + delta * 0.5;
    let length = delta.length().max(1.0);
    let angle = delta.y.atan2(delta.x);
    sync_sprite(
        commands,
        map,
        objects,
        scene_id,
        Transform::from_xyz(midpoint.x, midpoint.y, z)
            .with_rotation(Quat::from_rotation_z(angle))
            .with_scale(Vec3::new(length, width.max(1.0), 1.0)),
        color,
    );
}

fn inset_segment(from: Vec2, to: Vec2, inset: f32) -> Option<(Vec2, Vec2)> {
    let delta = to - from;
    let length = delta.length();
    if length <= inset * 2.0 {
        return None;
    }
    let direction = delta / length;
    Some((from + direction * inset, to - direction * inset))
}

fn person_position(snapshot: &RenderSnapshot, person_id: PersonId, accumulator: f32) -> Vec2 {
    let Some(person) = snapshot
        .persons
        .iter()
        .find(|person| person.person_id == person_id)
    else {
        return Vec2::ZERO;
    };

    match &person.location {
        RenderLocation::AtPlace(place) => snapshot
            .places
            .iter()
            .find(|candidate| candidate.place_id == *place)
            .map(|place| map_point(place.position))
            .unwrap_or(Vec2::ZERO),
        RenderLocation::OnTrip { path, .. } => sample_path(path, accumulator),
    }
}

fn sample_path(path: &[RenderPoint], accumulator: f32) -> Vec2 {
    if path.is_empty() {
        return Vec2::ZERO;
    }
    if path.len() == 1 {
        return map_point(path[0]);
    }
    let points: Vec<Vec2> = path.iter().copied().map(map_point).collect();
    let segment_lengths: Vec<f32> = points
        .windows(2)
        .map(|segment| segment[0].distance(segment[1]))
        .collect();
    let total_length: f32 = segment_lengths.iter().sum();
    if total_length <= f32::EPSILON {
        return points[0];
    }
    let progress = ((accumulator * 2.8).sin() + 1.0) * 0.5;
    let target = total_length * progress;
    let mut traveled = 0.0;
    for (index, length) in segment_lengths.iter().copied().enumerate() {
        if traveled + length >= target {
            let t = ((target - traveled) / length).clamp(0.0, 1.0);
            return points[index].lerp(points[index + 1], t);
        }
        traveled += length;
    }
    points[points.len() - 1]
}

fn map_point(point: RenderPoint) -> Vec2 {
    Vec2::new(point.x as f32 * MAP_SCALE, -(point.z as f32) * MAP_SCALE)
}

fn road_body_color() -> Color {
    Color::srgb(0.74, 0.72, 0.64)
}

fn carriageway_color() -> Color {
    Color::srgb(0.18, 0.22, 0.25)
}

fn signal_color() -> Color {
    Color::srgb(0.93, 0.27, 0.24)
}

fn terrain_base_color() -> Color {
    Color::srgb(0.16, 0.34, 0.23)
}

fn grid_line_color() -> Color {
    Color::srgba(0.42, 0.58, 0.45, 0.18)
}
