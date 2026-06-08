use bevy::prelude::*;
use city_sim_core::{
    PersonId, PlaceId, RenderId, RenderIntent, RenderLocation, RenderPlaceKind, RenderSnapshot,
    SimulationEngine, World,
};
use std::collections::{HashMap, HashSet};

const SIM_STEP_SECONDS: f32 = 0.75;
const PLACE_SPACING: f32 = 140.0;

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
        .insert_resource(SimulationState::new())
        .insert_resource(PresentationEntities::default())
        .add_systems(Startup, setup)
        .add_systems(Update, (toggle_pause, advance_simulation, sync_snapshot))
        .run();
}

#[derive(Resource)]
struct SimulationState {
    engine: SimulationEngine,
    paused: bool,
    accumulator: f32,
}

impl SimulationState {
    fn new() -> Self {
        Self {
            engine: SimulationEngine::new(World::tiny_commute_city()),
            paused: false,
            accumulator: 0.0,
        }
    }

    fn snapshot(&self) -> RenderSnapshot {
        self.engine.render_snapshot()
    }
}

#[derive(Resource, Default)]
struct PresentationEntities {
    by_render_id: HashMap<RenderId, Entity>,
}

#[derive(Component)]
struct PresentationObject {
    render_id: RenderId,
}

#[derive(Component)]
struct RoadLine;

#[derive(Component)]
struct StatusText;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.spawn((
        Sprite::from_color(Color::srgb(0.15, 0.17, 0.2), Vec2::ONE),
        Transform::from_xyz(0.0, 0.0, 0.0),
        RoadLine,
    ));
    commands.spawn((
        Text::new("CITY BUILDER BEVY 2D"),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(Color::srgb(0.9, 0.94, 0.96)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(16.0),
            top: Val::Px(12.0),
            ..default()
        },
        StatusText,
    ));
}

fn toggle_pause(keyboard: Res<ButtonInput<KeyCode>>, mut state: ResMut<SimulationState>) {
    if keyboard.just_pressed(KeyCode::Space) {
        state.paused = !state.paused;
    }
}

fn advance_simulation(time: Res<Time>, mut state: ResMut<SimulationState>) {
    if state.paused {
        return;
    }

    state.accumulator += time.delta_secs();
    while state.accumulator >= SIM_STEP_SECONDS {
        state.engine.tick();
        state.accumulator -= SIM_STEP_SECONDS;
    }
}

fn sync_snapshot(
    mut commands: Commands,
    mut map: ResMut<PresentationEntities>,
    state: Res<SimulationState>,
    mut objects: Query<(&mut Transform, &mut Sprite), With<PresentationObject>>,
    object_ids: Query<(Entity, &PresentationObject)>,
    mut roads: Query<(&mut Transform, &mut Sprite), (With<RoadLine>, Without<PresentationObject>)>,
    mut status_text: Query<&mut Text, With<StatusText>>,
) {
    let snapshot = state.snapshot();
    let mut seen = HashSet::new();

    sync_road(&snapshot, &mut roads);

    for place in &snapshot.places {
        let render_id = place.id;
        let position = place_position(&snapshot, place.place_id);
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
            render_id,
            transform,
            color,
        );
        seen.insert(render_id);
    }

    for person in &snapshot.persons {
        let render_id = person.id;
        let position = person_position(&snapshot, person.person_id, state.accumulator);
        let transform =
            Transform::from_xyz(position.x, position.y, 5.0).with_scale(Vec3::new(14.0, 14.0, 1.0));
        sync_sprite(
            &mut commands,
            &mut map,
            &mut objects,
            render_id,
            transform,
            Color::srgb(0.9, 0.25, 0.23),
        );
        seen.insert(render_id);
    }

    for (entity, object) in &object_ids {
        if !seen.contains(&object.render_id) {
            commands.entity(entity).despawn();
            map.by_render_id.remove(&object.render_id);
        }
    }

    if let Ok(mut text) = status_text.single_mut() {
        let run_state = if state.paused { "PAUSED" } else { "RUNNING" };
        let intent = snapshot
            .persons
            .first()
            .map(|person| intent_label(&person.intent))
            .unwrap_or_else(|| "NO PERSON".to_owned());
        text.0 = format!(
            "CITY BUILDER BEVY 2D   TICK {}   {}   {}   Q:{} R:{}",
            snapshot.tick,
            run_state,
            intent,
            snapshot.queues.pending_queries,
            snapshot.queues.pending_responses
        );
    }
}

fn sync_sprite(
    commands: &mut Commands,
    map: &mut PresentationEntities,
    objects: &mut Query<(&mut Transform, &mut Sprite), With<PresentationObject>>,
    render_id: RenderId,
    transform: Transform,
    color: Color,
) {
    if let Some(entity) = map.by_render_id.get(&render_id).copied() {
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
            PresentationObject { render_id },
        ))
        .id();
    map.by_render_id.insert(render_id, entity);
}

fn sync_road(
    snapshot: &RenderSnapshot,
    roads: &mut Query<(&mut Transform, &mut Sprite), (With<RoadLine>, Without<PresentationObject>)>,
) {
    if snapshot.places.len() < 2 {
        return;
    }
    let first = place_position(snapshot, snapshot.places[0].place_id);
    let last = place_position(
        snapshot,
        snapshot.places[snapshot.places.len() - 1].place_id,
    );
    let delta = last - first;
    let midpoint = first + delta * 0.5;
    let length = delta.length().max(1.0);
    let angle = delta.y.atan2(delta.x);

    if let Ok((mut transform, mut sprite)) = roads.single_mut() {
        *transform = Transform::from_xyz(midpoint.x, midpoint.y, 1.0)
            .with_rotation(Quat::from_rotation_z(angle))
            .with_scale(Vec3::new(length, 18.0, 1.0));
        sprite.color = Color::srgb(0.16, 0.18, 0.2);
    }
}

fn place_position(snapshot: &RenderSnapshot, place_id: PlaceId) -> Vec2 {
    let count = snapshot.places.len().max(1);
    let start = -((count - 1) as f32 * PLACE_SPACING) * 0.5;
    let index = snapshot
        .places
        .iter()
        .position(|place| place.place_id == place_id)
        .unwrap_or(place_id.0);
    Vec2::new(start + index as f32 * PLACE_SPACING, 0.0)
}

fn person_position(snapshot: &RenderSnapshot, person_id: PersonId, accumulator: f32) -> Vec2 {
    let Some(person) = snapshot
        .persons
        .iter()
        .find(|person| person.person_id == person_id)
    else {
        return Vec2::ZERO;
    };

    match person.location {
        RenderLocation::AtPlace(place) => place_position(snapshot, place),
        RenderLocation::OnTrip { from, to } => {
            let origin = place_position(snapshot, from);
            let destination = place_position(snapshot, to);
            let progress = ((accumulator * 2.8).sin() + 1.0) * 0.5;
            origin.lerp(destination, progress)
        }
    }
}

fn intent_label(intent: &RenderIntent) -> String {
    match intent {
        RenderIntent::Idle => "IDLE".to_owned(),
        RenderIntent::WaitingForNavigation { destination } => {
            format!("WAITING NAV TO {}", destination.0)
        }
        RenderIntent::Commuting {
            destination,
            eta_seconds,
        } => format!("COMMUTING TO {} ETA {}S", destination.0, eta_seconds),
    }
}
