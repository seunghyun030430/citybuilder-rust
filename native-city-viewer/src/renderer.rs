use crate::font::draw_text;
use crate::layout::{person_position, render_point, CityLayout, Vec2};
use crate::simulation::SIM_STEP_SECONDS;
use city_sim_core::{PlaceId, RenderIntent, RenderLocation, RenderPlaceKind, RenderSnapshot};
use std::cmp::{max, min};
use winit::dpi::PhysicalPosition;

#[derive(Debug, Copy, Clone)]
pub struct Camera {
    center: Vec2,
    scale: f32,
}

impl Camera {
    pub fn new(center: Vec2, scale: f32) -> Self {
        Self { center, scale }
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        self.center.x -= dx / self.scale;
        self.center.y -= dy / self.scale;
    }

    pub fn zoom(&mut self, amount: f32, cursor: PhysicalPosition<f64>) {
        let before = self.screen_to_world(cursor.x as f32, cursor.y as f32, 1280.0, 720.0);
        self.scale = (self.scale * (1.0 + amount * 0.12)).clamp(1.2, 18.0);
        let after = self.screen_to_world(cursor.x as f32, cursor.y as f32, 1280.0, 720.0);
        self.center.x += before.x - after.x;
        self.center.y += before.y - after.y;
    }

    fn world_to_screen(&self, point: Vec2, width: f32, height: f32) -> (i32, i32) {
        (
            ((point.x - self.center.x) * self.scale + width * 0.5).round() as i32,
            ((point.y - self.center.y) * self.scale + height * 0.5).round() as i32,
        )
    }

    fn screen_to_world(&self, x: f32, y: f32, width: f32, height: f32) -> Vec2 {
        Vec2::new(
            (x - width * 0.5) / self.scale + self.center.x,
            (y - height * 0.5) / self.scale + self.center.y,
        )
    }
}

pub fn render_city(
    pixels: &mut [u32],
    width: usize,
    height: usize,
    snapshot: &RenderSnapshot,
    paused: bool,
    layout: &CityLayout,
    camera: &Camera,
    elapsed_secs: f32,
) {
    let width = width.min(pixels.len());
    let height = height.min(pixels.len() / width.max(1));
    let mut frame = Frame {
        pixels,
        width,
        height,
    };
    frame.clear(rgb(26, 62, 42));
    draw_grid(&mut frame, camera);
    draw_roads(&mut frame, snapshot, camera);
    draw_places(&mut frame, snapshot, layout, camera);
    draw_people(&mut frame, snapshot, layout, camera, elapsed_secs);
    draw_hud(&mut frame, snapshot, paused);
}

fn draw_grid(frame: &mut Frame<'_>, camera: &Camera) {
    let spacing = 20.0;
    let top_left = camera.screen_to_world(0.0, 0.0, frame.width as f32, frame.height as f32);
    let bottom_right = camera.screen_to_world(
        frame.width as f32,
        frame.height as f32,
        frame.width as f32,
        frame.height as f32,
    );
    let start_x = (top_left.x / spacing).floor() as i32 - 1;
    let end_x = (bottom_right.x / spacing).ceil() as i32 + 1;
    let start_y = (top_left.y / spacing).floor() as i32 - 1;
    let end_y = (bottom_right.y / spacing).ceil() as i32 + 1;
    let color = rgb(36, 82, 56);

    for x in start_x..=end_x {
        let world_x = x as f32 * spacing;
        let (sx, _) = camera.world_to_screen(
            Vec2::new(world_x, 0.0),
            frame.width as f32,
            frame.height as f32,
        );
        frame.line(sx, 0, sx, frame.height as i32, color, 1);
    }
    for y in start_y..=end_y {
        let world_y = y as f32 * spacing;
        let (_, sy) = camera.world_to_screen(
            Vec2::new(0.0, world_y),
            frame.width as f32,
            frame.height as f32,
        );
        frame.line(0, sy, frame.width as i32, sy, color, 1);
    }
}

fn draw_roads(frame: &mut Frame<'_>, snapshot: &RenderSnapshot, camera: &Camera) {
    for edge in &snapshot.road_edges {
        for segment in edge.path.windows(2) {
            let from = render_point(segment[0]);
            let to = render_point(segment[1]);
            let (x0, y0) = camera.world_to_screen(from, frame.width as f32, frame.height as f32);
            let (x1, y1) = camera.world_to_screen(to, frame.width as f32, frame.height as f32);
            frame.line(
                x0,
                y0,
                x1,
                y1,
                rgb(189, 183, 166),
                (edge.road_width_m * 1.2).round() as i32,
            );
            frame.line(
                x0,
                y0,
                x1,
                y1,
                rgb(47, 55, 64),
                (edge.carriageway_width_m * 1.2).round() as i32,
            );
            frame.line(x0, y0, x1, y1, rgb(250, 204, 21), 1);
        }
    }

    for node in &snapshot.road_nodes {
        let position = render_point(node.position);
        let (x, y) = camera.world_to_screen(position, frame.width as f32, frame.height as f32);
        frame.circle(
            x,
            y,
            if node.has_signal { 5 } else { 3 },
            if node.has_signal {
                rgb(237, 68, 61)
            } else {
                rgb(171, 166, 148)
            },
        );
    }
}

fn draw_places(
    frame: &mut Frame<'_>,
    snapshot: &RenderSnapshot,
    layout: &CityLayout,
    camera: &Camera,
) {
    for place in &snapshot.places {
        let position = layout.place_positions[place.place_id.0];
        let (x, y) = camera.world_to_screen(position, frame.width as f32, frame.height as f32);
        let color = match place.kind {
            RenderPlaceKind::Home => rgb(62, 117, 203),
            RenderPlaceKind::Work => rgb(202, 156, 68),
        };
        frame.rect(x - 18, y - 18, 36, 36, rgb(16, 24, 30));
        frame.rect(x - 15, y - 15, 30, 30, color);
        draw_text(
            frame,
            x - 22,
            y + 24,
            &place.name.to_uppercase(),
            rgb(224, 232, 238),
            1,
        );
    }
}

fn draw_people(
    frame: &mut Frame<'_>,
    snapshot: &RenderSnapshot,
    layout: &CityLayout,
    camera: &Camera,
    elapsed_secs: f32,
) {
    for person in &snapshot.persons {
        if let RenderLocation::OnTrip { path, .. } = &person.location {
            for segment in path.windows(2) {
                let start = render_point(segment[0]);
                let end = render_point(segment[1]);
                let (x0, y0) =
                    camera.world_to_screen(start, frame.width as f32, frame.height as f32);
                let (x1, y1) = camera.world_to_screen(end, frame.width as f32, frame.height as f32);
                frame.line(x0, y0, x1, y1, rgb(57, 183, 232), 4);
            }
        }

        let position = person_position(snapshot, layout, person.person_id.0, elapsed_secs);
        let (x, y) = camera.world_to_screen(position, frame.width as f32, frame.height as f32);
        frame.circle(x, y, 9, rgb(18, 24, 30));
        frame.circle(x, y, 6, rgb(225, 64, 58));
    }
}

fn draw_hud(frame: &mut Frame<'_>, snapshot: &RenderSnapshot, paused: bool) {
    frame.rect(0, 0, frame.width as i32, 42, rgb(12, 15, 18));
    frame.rect(14, 58, 310, 142, rgb(12, 15, 18));
    frame.rect(
        0,
        frame.height as i32 - 42,
        frame.width as i32,
        42,
        rgb(12, 15, 18),
    );

    let state = if paused { "PAUSED" } else { "RUNNING" };
    let status = format!(
        "CITY BUILDER NATIVE 2D   TICK {}   STEP {:.2}S   {}",
        snapshot.tick, SIM_STEP_SECONDS, state
    );
    draw_text(frame, 16, 14, &status, rgb(230, 236, 242), 2);

    draw_text(frame, 28, 74, "SELECTION", rgb(116, 178, 234), 2);
    if let Some(person) = snapshot.persons.first() {
        draw_text(
            frame,
            28,
            104,
            &format!("PERSON {}", person.name.to_uppercase()),
            rgb(230, 236, 242),
            2,
        );
        draw_text(
            frame,
            28,
            128,
            &intent_label(&person.intent),
            rgb(190, 202, 212),
            1,
        );
        draw_text(
            frame,
            28,
            146,
            &format!(
                "{} -> {}",
                place_name(snapshot, person.home).to_uppercase(),
                place_name(snapshot, person.work).to_uppercase()
            ),
            rgb(190, 202, 212),
            1,
        );
    }

    let event_text = snapshot
        .last_event
        .as_ref()
        .map(|event| format!("[{}] {}", event.tick, event.text.to_uppercase()))
        .unwrap_or_else(|| "NO EVENTS YET".to_owned());
    draw_text(
        frame,
        16,
        frame.height as i32 - 28,
        &event_text,
        rgb(218, 226, 232),
        1,
    );

    let queue_text = format!(
        "PEOPLE {}  PLACES {}  QUERIES {}  RESPONSES {}",
        snapshot.persons.len(),
        snapshot.places.len(),
        snapshot.queues.pending_queries,
        snapshot.queues.pending_responses
    );
    draw_text(
        frame,
        frame.width as i32 - 360,
        frame.height as i32 - 28,
        &queue_text,
        rgb(160, 174, 184),
        1,
    );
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

fn place_name(snapshot: &RenderSnapshot, id: PlaceId) -> &str {
    snapshot
        .places
        .iter()
        .find(|place| place.place_id == id)
        .map(|place| place.name.as_str())
        .unwrap_or("?")
}

pub struct Frame<'a> {
    pixels: &'a mut [u32],
    width: usize,
    height: usize,
}

impl Frame<'_> {
    fn clear(&mut self, color: u32) {
        self.pixels.fill(color);
    }

    pub fn rect(&mut self, x: i32, y: i32, width: i32, height: i32, color: u32) {
        if width <= 0 || height <= 0 {
            return;
        }
        let x0 = min(self.width as i32, max(0, x)) as usize;
        let y0 = min(self.height as i32, max(0, y)) as usize;
        let x1 = min(self.width as i32, max(0, x.saturating_add(width))) as usize;
        let y1 = min(self.height as i32, max(0, y.saturating_add(height))) as usize;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        for py in y0..y1 {
            let row = py * self.width;
            for px in x0..x1 {
                if let Some(pixel) = self.pixels.get_mut(row + px) {
                    *pixel = color;
                }
            }
        }
    }

    fn circle(&mut self, cx: i32, cy: i32, radius: i32, color: u32) {
        let radius_sq = radius * radius;
        for y in (cy - radius)..=(cy + radius) {
            for x in (cx - radius)..=(cx + radius) {
                let dx = x - cx;
                let dy = y - cy;
                if dx * dx + dy * dy <= radius_sq {
                    self.set_pixel(x, y, color);
                }
            }
        }
    }

    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: u32, thickness: i32) {
        let dx = x1 - x0;
        let dy = y1 - y0;
        let steps = dx.abs().max(dy.abs()).max(1);
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let x = (x0 as f32 + dx as f32 * t).round() as i32;
            let y = (y0 as f32 + dy as f32 * t).round() as i32;
            if thickness <= 1 {
                self.set_pixel(x, y, color);
            } else {
                self.circle(x, y, thickness / 2, color);
            }
        }
    }

    pub fn set_pixel(&mut self, x: i32, y: i32, color: u32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        if let Some(pixel) = self.pixels.get_mut(y as usize * self.width + x as usize) {
            *pixel = color;
        }
    }
}

pub const fn rgb(red: u32, green: u32, blue: u32) -> u32 {
    blue | (green << 8) | (red << 16)
}
