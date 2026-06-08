use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::MenuIcon;

pub(super) fn spawn_icon(
    parent: &mut ChildSpawnerCommands<'_>,
    icon: MenuIcon,
    color: Color,
    size: f32,
) {
    parent
        .spawn(Node {
            width: px(size),
            height: px(size),
            position_type: PositionType::Relative,
            flex_shrink: 0.0,
            ..default()
        })
        .with_children(|root| match icon {
            MenuIcon::Play => {
                spawn_icon_piece(root, 5.0, 3.0, 3.0, 2.0, color, size);
                spawn_icon_piece(root, 5.0, 5.0, 7.0, 2.0, color, size);
                spawn_icon_piece(root, 5.0, 7.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 5.0, 9.0, 7.0, 2.0, color, size);
                spawn_icon_piece(root, 5.0, 11.0, 3.0, 2.0, color, size);
            }
            MenuIcon::Pause => {
                spawn_icon_piece(root, 5.0, 4.0, 3.0, 10.0, color, size);
                spawn_icon_piece(root, 10.0, 4.0, 3.0, 10.0, color, size);
            }
            MenuIcon::Plus => {
                spawn_icon_piece(root, 4.0, 8.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 8.0, 4.0, 2.0, 10.0, color, size);
            }
            MenuIcon::Load => {
                spawn_icon_piece(root, 3.0, 6.0, 6.0, 2.0, color, size);
                spawn_icon_piece(root, 3.0, 8.0, 12.0, 7.0, color, size);
                spawn_icon_piece(root, 11.0, 7.0, 4.0, 1.0, color, size);
            }
            MenuIcon::Settings => {
                spawn_icon_piece(root, 3.0, 4.0, 12.0, 1.5, color, size);
                spawn_icon_piece(root, 5.0, 3.0, 3.0, 3.0, color, size);
                spawn_icon_piece(root, 3.0, 8.0, 12.0, 1.5, color, size);
                spawn_icon_piece(root, 11.0, 7.0, 3.0, 3.0, color, size);
                spawn_icon_piece(root, 3.0, 12.0, 12.0, 1.5, color, size);
                spawn_icon_piece(root, 7.0, 11.0, 3.0, 3.0, color, size);
            }
            MenuIcon::Back | MenuIcon::Resume => {
                spawn_icon_piece(root, 4.0, 8.0, 11.0, 2.0, color, size);
                spawn_icon_piece(root, 4.0, 6.0, 4.0, 2.0, color, size);
                spawn_icon_piece(root, 4.0, 10.0, 4.0, 2.0, color, size);
            }
            MenuIcon::Check => {
                spawn_icon_piece(root, 4.0, 9.0, 4.0, 2.0, color, size);
                spawn_icon_piece(root, 7.0, 11.0, 2.0, 2.0, color, size);
                spawn_icon_piece(root, 9.0, 7.0, 5.0, 2.0, color, size);
            }
            MenuIcon::Upload => {
                spawn_icon_piece(root, 4.0, 13.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 8.0, 5.0, 2.0, 8.0, color, size);
                spawn_icon_piece(root, 6.0, 5.0, 6.0, 2.0, color, size);
            }
            MenuIcon::Save => {
                spawn_icon_piece(root, 4.0, 3.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 4.0, 3.0, 2.0, 12.0, color, size);
                spawn_icon_piece(root, 12.0, 3.0, 2.0, 12.0, color, size);
                spawn_icon_piece(root, 4.0, 13.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 7.0, 6.0, 5.0, 2.0, color, size);
                spawn_icon_piece(root, 7.0, 10.0, 5.0, 2.0, color, size);
            }
            MenuIcon::Export => {
                spawn_icon_piece(root, 4.0, 13.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 8.0, 4.0, 2.0, 8.0, color, size);
                spawn_icon_piece(root, 6.0, 10.0, 6.0, 2.0, color, size);
            }
            MenuIcon::Home => {
                spawn_icon_piece(root, 5.0, 9.0, 8.0, 6.0, color, size);
                spawn_icon_piece(root, 4.0, 7.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 6.0, 5.0, 6.0, 2.0, color, size);
            }
            MenuIcon::Reset => {
                spawn_icon_piece(root, 4.0, 4.0, 8.0, 2.0, color, size);
                spawn_icon_piece(root, 4.0, 4.0, 2.0, 7.0, color, size);
                spawn_icon_piece(root, 6.0, 12.0, 8.0, 2.0, color, size);
                spawn_icon_piece(root, 12.0, 7.0, 2.0, 7.0, color, size);
                spawn_icon_piece(root, 10.0, 2.0, 2.0, 4.0, color, size);
            }
            MenuIcon::Menu => {
                spawn_icon_piece(root, 4.0, 5.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 4.0, 8.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 4.0, 11.0, 10.0, 2.0, color, size);
            }
            MenuIcon::Roads => {
                spawn_icon_piece(root, 7.0, 3.0, 4.0, 12.0, color, size);
                spawn_icon_piece(root, 8.5, 4.0, 1.0, 2.0, icon_gap(), size);
                spawn_icon_piece(root, 8.5, 8.0, 1.0, 2.0, icon_gap(), size);
                spawn_icon_piece(root, 8.5, 12.0, 1.0, 2.0, icon_gap(), size);
            }
            MenuIcon::Zones => {
                for x in [3.0, 8.0, 13.0] {
                    spawn_icon_piece(root, x, 3.0, 1.0, 12.0, color, size);
                }
                for y in [3.0, 8.0, 13.0] {
                    spawn_icon_piece(root, 3.0, y, 12.0, 1.0, color, size);
                }
            }
            MenuIcon::Places => {
                spawn_icon_piece(root, 4.0, 7.0, 10.0, 8.0, color, size);
                spawn_icon_piece(root, 6.0, 4.0, 6.0, 3.0, color, size);
                spawn_icon_piece(root, 6.0, 9.0, 2.0, 2.0, icon_gap(), size);
                spawn_icon_piece(root, 10.0, 9.0, 2.0, 2.0, icon_gap(), size);
            }
            MenuIcon::Power => {
                spawn_icon_piece(root, 8.0, 3.0, 4.0, 5.0, color, size);
                spawn_icon_piece(root, 6.0, 8.0, 5.0, 3.0, color, size);
                spawn_icon_piece(root, 7.0, 11.0, 3.0, 4.0, color, size);
            }
            MenuIcon::Water | MenuIcon::Sewage => {
                spawn_icon_piece(root, 7.0, 3.0, 4.0, 4.0, color, size);
                spawn_icon_piece(root, 5.0, 7.0, 8.0, 5.0, color, size);
                spawn_icon_piece(root, 6.0, 13.0, 6.0, 2.0, color, size);
                if matches!(icon, MenuIcon::Sewage) {
                    spawn_icon_piece(root, 4.0, 5.0, 10.0, 1.0, color, size);
                }
            }
            MenuIcon::Waste => {
                spawn_icon_piece(root, 5.0, 6.0, 8.0, 9.0, color, size);
                spawn_icon_piece(root, 4.0, 4.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 7.0, 3.0, 4.0, 1.0, color, size);
            }
            MenuIcon::Medical => {
                spawn_icon_piece(root, 4.0, 8.0, 10.0, 2.0, color, size);
                spawn_icon_piece(root, 8.0, 4.0, 2.0, 10.0, color, size);
                spawn_icon_piece(root, 3.0, 12.0, 12.0, 3.0, color, size);
            }
            MenuIcon::Search => {
                spawn_icon_piece(root, 5.0, 5.0, 7.0, 2.0, color, size);
                spawn_icon_piece(root, 5.0, 5.0, 2.0, 7.0, color, size);
                spawn_icon_piece(root, 10.0, 5.0, 2.0, 7.0, color, size);
                spawn_icon_piece(root, 5.0, 10.0, 7.0, 2.0, color, size);
                spawn_icon_piece(root, 11.0, 11.0, 4.0, 2.0, color, size);
            }
            MenuIcon::Route => {
                spawn_icon_piece(root, 4.0, 4.0, 4.0, 4.0, color, size);
                spawn_icon_piece(root, 10.0, 10.0, 4.0, 4.0, color, size);
                spawn_icon_piece(root, 7.0, 8.0, 5.0, 2.0, color, size);
            }
            MenuIcon::Stats => {
                spawn_icon_piece(root, 4.0, 10.0, 2.0, 5.0, color, size);
                spawn_icon_piece(root, 8.0, 7.0, 2.0, 8.0, color, size);
                spawn_icon_piece(root, 12.0, 4.0, 2.0, 11.0, color, size);
            }
            MenuIcon::Performance => {
                spawn_icon_piece(root, 3.0, 10.0, 3.0, 5.0, color, size);
                spawn_icon_piece(root, 7.0, 6.0, 3.0, 9.0, color, size);
                spawn_icon_piece(root, 11.0, 3.0, 3.0, 12.0, color, size);
            }
            MenuIcon::Overlays => {
                spawn_icon_piece(root, 5.0, 4.0, 9.0, 2.0, color, size);
                spawn_icon_piece(root, 4.0, 7.0, 9.0, 2.0, color, size);
                spawn_icon_piece(root, 3.0, 10.0, 9.0, 2.0, color, size);
                spawn_icon_piece(root, 2.0, 13.0, 9.0, 2.0, color, size);
            }
            MenuIcon::Zoom => {
                spawn_icon_piece(root, 5.0, 5.0, 6.0, 2.0, color, size);
                spawn_icon_piece(root, 5.0, 5.0, 2.0, 6.0, color, size);
                spawn_icon_piece(root, 9.0, 5.0, 2.0, 6.0, color, size);
                spawn_icon_piece(root, 5.0, 9.0, 6.0, 2.0, color, size);
                spawn_icon_piece(root, 11.0, 11.0, 4.0, 2.0, color, size);
            }
            MenuIcon::People => {
                spawn_icon_piece(root, 4.0, 5.0, 4.0, 4.0, color, size);
                spawn_icon_piece(root, 10.0, 5.0, 4.0, 4.0, color, size);
                spawn_icon_piece(root, 3.0, 10.0, 12.0, 4.0, color, size);
            }
            MenuIcon::Walk => {
                spawn_icon_piece(root, 8.0, 3.0, 3.0, 3.0, color, size);
                spawn_icon_piece(root, 8.0, 7.0, 2.0, 5.0, color, size);
                spawn_icon_piece(root, 5.0, 12.0, 5.0, 2.0, color, size);
                spawn_icon_piece(root, 10.0, 12.0, 4.0, 2.0, color, size);
            }
            MenuIcon::Wait | MenuIcon::Clock => {
                spawn_icon_piece(root, 5.0, 4.0, 8.0, 2.0, color, size);
                spawn_icon_piece(root, 5.0, 12.0, 8.0, 2.0, color, size);
                spawn_icon_piece(root, 8.0, 6.0, 2.0, 6.0, color, size);
                if matches!(icon, MenuIcon::Clock) {
                    spawn_icon_piece(root, 10.0, 9.0, 3.0, 1.5, color, size);
                }
            }
            MenuIcon::Work => {
                spawn_icon_piece(root, 4.0, 7.0, 10.0, 7.0, color, size);
                spawn_icon_piece(root, 7.0, 4.0, 4.0, 3.0, color, size);
                spawn_icon_piece(root, 8.0, 9.0, 2.0, 2.0, icon_gap(), size);
            }
            MenuIcon::Close => {
                spawn_icon_piece(root, 5.0, 5.0, 2.0, 2.0, color, size);
                spawn_icon_piece(root, 11.0, 5.0, 2.0, 2.0, color, size);
                spawn_icon_piece(root, 8.0, 8.0, 2.0, 2.0, color, size);
                spawn_icon_piece(root, 5.0, 11.0, 2.0, 2.0, color, size);
                spawn_icon_piece(root, 11.0, 11.0, 2.0, 2.0, color, size);
            }
        });
}

pub(super) fn spawn_icon_piece(
    parent: &mut ChildSpawnerCommands<'_>,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    color: Color,
    icon_size: f32,
) {
    let scale = icon_size / 18.0;
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(left * scale),
            top: px(top * scale),
            width: px(width * scale),
            height: px(height * scale),
            border_radius: BorderRadius::all(px((height * scale * 0.5).min(2.0))),
            ..default()
        },
        BackgroundColor(color),
    ));
}

fn icon_gap() -> Color {
    Color::srgb(0.07, 0.1, 0.16)
}
