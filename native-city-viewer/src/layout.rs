use city_sim_core::{RenderLocation, RenderPoint, RenderSnapshot};

const MAP_SCALE: f32 = 0.64;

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
    let place_positions = snapshot
        .places
        .iter()
        .map(|place| render_point(place.position))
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
    match &citizen.location {
        RenderLocation::AtPlace(place) => layout.place_positions[place.0],
        RenderLocation::OnTrip { path, .. } => sample_path(path, elapsed_secs),
    }
}

pub fn render_point(point: RenderPoint) -> Vec2 {
    Vec2::new(point.x as f32 * MAP_SCALE, -(point.z as f32) * MAP_SCALE)
}

fn sample_path(path: &[RenderPoint], elapsed_secs: f32) -> Vec2 {
    if path.is_empty() {
        return Vec2::new(0.0, 0.0);
    }
    if path.len() == 1 {
        return render_point(path[0]);
    }
    let points: Vec<Vec2> = path.iter().copied().map(render_point).collect();
    let segment_lengths: Vec<f32> = points
        .windows(2)
        .map(|segment| {
            let dx = segment[1].x - segment[0].x;
            let dy = segment[1].y - segment[0].y;
            (dx * dx + dy * dy).sqrt()
        })
        .collect();
    let total_length: f32 = segment_lengths.iter().sum();
    if total_length <= f32::EPSILON {
        return points[0];
    }

    let progress = ((elapsed_secs * 0.35).sin() + 1.0) * 0.5;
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
