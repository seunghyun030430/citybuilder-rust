use city_sim_core::{RenderLocation, RenderSnapshot};

const PLACE_SPACING: f32 = 140.0;

#[derive(Debug, Copy, Clone)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn lerp(self, target: Self, progress: f32) -> Self {
        Self {
            x: self.x + (target.x - self.x) * progress,
            y: self.y + (target.y - self.y) * progress,
        }
    }
}

pub struct CityLayout {
    pub place_positions: Vec<Vec2>,
}

pub fn build_layout(snapshot: &RenderSnapshot) -> CityLayout {
    let count = snapshot.places.len().max(1);
    let start = -((count - 1) as f32 * PLACE_SPACING) * 0.5;
    let place_positions = snapshot
        .places
        .iter()
        .enumerate()
        .map(|(index, _)| Vec2::new(start + index as f32 * PLACE_SPACING, 0.0))
        .collect();

    CityLayout { place_positions }
}

pub fn person_position(
    snapshot: &RenderSnapshot,
    layout: &CityLayout,
    person_id: usize,
    elapsed_secs: f32,
) -> Vec2 {
    let citizen = &snapshot.persons[person_id];
    match citizen.location {
        RenderLocation::AtPlace(place) => layout.place_positions[place.0],
        RenderLocation::OnTrip { from, to } => {
            let origin = layout.place_positions[from.0];
            let destination = layout.place_positions[to.0];
            let progress = ((elapsed_secs * 0.35).sin() + 1.0) * 0.5;
            origin.lerp(destination, progress)
        }
    }
}
