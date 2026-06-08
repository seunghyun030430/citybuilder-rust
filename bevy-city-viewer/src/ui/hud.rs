use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use city_sim_core::RenderSnapshot;

use super::icons::spawn_icon;
use super::style::*;
use super::{
    hud_metrics, live_status_text, root_node, spawn_text, tool_panel_icon, tool_panel_summary,
    tool_panel_title, ButtonTone, HudMetrics, LiveStatusKind, LiveStatusText, MenuAction,
    MenuButton, MenuIcon, ToolCategory, ToolPanel, UiFonts, UiRoot, UiState,
};
use crate::CameraControlState;

pub(super) fn spawn_game_hud(
    commands: &mut Commands,
    fonts: &UiFonts,
    snapshot: &RenderSnapshot,
    ui: &UiState,
    camera_state: &CameraControlState,
    paused: bool,
) {
    commands
        .spawn((root_node(), BackgroundColor(Color::NONE), UiRoot))
        .with_children(|root| {
            spawn_category_shelf(root, fonts, ui, camera_state);
            spawn_status_bar(root, fonts, snapshot, ui, paused);
            spawn_performance_readout(root, fonts, snapshot);
            if ui.panel_open {
                spawn_tool_panel_preview(root, fonts, ui.active_panel);
            }
        });
}

fn spawn_category_shelf(
    root: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    ui: &UiState,
    camera_state: &CameraControlState,
) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(0),
            right: percent(0),
            bottom: px(42),
            min_height: px(38),
            display: Display::Flex,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(7),
            padding: UiRect::axes(px(8), px(4)),
            border: UiRect::vertical(px(1)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.07, 0.1, 0.16, 0.88)),
        BorderColor::all(Color::srgba(0.58, 0.65, 0.75, 0.18)),
    ))
    .with_children(|shelf| {
        shelf
            .spawn(Node {
                display: Display::Flex,
                align_items: AlignItems::Center,
                column_gap: px(4),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|categories| {
                for (category, icon, label, action) in [
                    (
                        ToolCategory::Roads,
                        MenuIcon::Roads,
                        "도로",
                        MenuAction::SelectRoads,
                    ),
                    (
                        ToolCategory::Zones,
                        MenuIcon::Zones,
                        "구역",
                        MenuAction::SelectZones,
                    ),
                    (
                        ToolCategory::Places,
                        MenuIcon::Places,
                        "건물",
                        MenuAction::SelectPlaces,
                    ),
                    (
                        ToolCategory::Power,
                        MenuIcon::Power,
                        "전력",
                        MenuAction::SelectPower,
                    ),
                    (
                        ToolCategory::Water,
                        MenuIcon::Water,
                        "상수도",
                        MenuAction::SelectWater,
                    ),
                    (
                        ToolCategory::Sewage,
                        MenuIcon::Sewage,
                        "하수도",
                        MenuAction::SelectSewage,
                    ),
                    (
                        ToolCategory::Waste,
                        MenuIcon::Waste,
                        "폐기물",
                        MenuAction::SelectWaste,
                    ),
                    (
                        ToolCategory::Medical,
                        MenuIcon::Medical,
                        "의료",
                        MenuAction::SelectMedical,
                    ),
                    (
                        ToolCategory::Bulldoze,
                        MenuIcon::Reset,
                        "삭제",
                        MenuAction::SelectBulldoze,
                    ),
                ] {
                    spawn_category_button(
                        categories,
                        fonts,
                        icon,
                        label,
                        action,
                        ui.active_tool == category,
                        category == ToolCategory::Bulldoze,
                    );
                }
            });

        shelf
            .spawn(Node {
                display: Display::Flex,
                align_items: AlignItems::Center,
                column_gap: px(6),
                margin: UiRect::left(px(8)),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|tools| {
                spawn_round_tool_button(
                    tools,
                    MenuIcon::Menu,
                    MenuAction::PauseMenu,
                    false,
                    ButtonTone::Normal,
                );
                for (panel, icon, action) in [
                    (
                        ToolPanel::Search,
                        MenuIcon::Search,
                        MenuAction::OpenSearchPanel,
                    ),
                    (
                        ToolPanel::Route,
                        MenuIcon::Route,
                        MenuAction::OpenRoutePanel,
                    ),
                    (
                        ToolPanel::Stats,
                        MenuIcon::Stats,
                        MenuAction::OpenStatsPanel,
                    ),
                    (
                        ToolPanel::Performance,
                        MenuIcon::Performance,
                        MenuAction::OpenPerformancePanel,
                    ),
                    (
                        ToolPanel::Power,
                        MenuIcon::Power,
                        MenuAction::OpenPowerPanel,
                    ),
                    (
                        ToolPanel::Water,
                        MenuIcon::Water,
                        MenuAction::OpenWaterPanel,
                    ),
                    (
                        ToolPanel::Sewage,
                        MenuIcon::Sewage,
                        MenuAction::OpenSewagePanel,
                    ),
                    (
                        ToolPanel::Waste,
                        MenuIcon::Waste,
                        MenuAction::OpenWastePanel,
                    ),
                    (
                        ToolPanel::Overlays,
                        MenuIcon::Overlays,
                        MenuAction::OpenOverlaysPanel,
                    ),
                    (
                        ToolPanel::Settings,
                        MenuIcon::Settings,
                        MenuAction::OpenSettingsPanel,
                    ),
                ] {
                    spawn_round_tool_button(
                        tools,
                        icon,
                        action,
                        ui.panel_open && ui.active_panel == panel,
                        ButtonTone::Normal,
                    );
                }
                spawn_zoom_chip(tools, fonts, camera_state);
            });
    });
}

fn spawn_status_bar(
    root: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    snapshot: &RenderSnapshot,
    ui: &UiState,
    paused: bool,
) {
    let metrics = hud_metrics(snapshot);
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(0),
            right: percent(0),
            bottom: percent(0),
            min_height: px(42),
            display: Display::Grid,
            grid_template_columns: vec![GridTrack::px(390.0), GridTrack::flex(1.0)],
            align_items: AlignItems::Center,
            column_gap: px(6),
            padding: UiRect::all(px(4)),
            border: UiRect::top(px(1)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.07, 0.1, 0.16, 0.96)),
        BorderColor::all(Color::srgba(0.06, 0.09, 0.16, 0.9)),
    ))
    .with_children(|bar| {
        bar.spawn(Node {
            width: percent(100),
            min_width: px(0),
            display: Display::Grid,
            grid_template_columns: vec![
                GridTrack::px(32.0),
                GridTrack::px(48.0),
                GridTrack::flex(1.0),
                GridTrack::px(54.0),
            ],
            align_items: AlignItems::Center,
            column_gap: px(5),
            ..default()
        })
        .with_children(|time| {
            spawn_status_icon_button(
                time,
                if paused {
                    MenuIcon::Play
                } else {
                    MenuIcon::Pause
                },
                if paused {
                    MenuAction::Resume
                } else {
                    MenuAction::PauseMenu
                },
            );
            spawn_speed_button(time, fonts, ui.speed_scale);
            spawn_time_readout(time, fonts, snapshot, &metrics, paused);
            spawn_rci_bars(time);
        });

        bar.spawn(Node {
            min_width: px(0),
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::flex(6, 1.0),
            column_gap: px(6),
            ..default()
        })
        .with_children(|summary| {
            spawn_compact_metric(
                summary,
                fonts,
                MenuIcon::People,
                LiveStatusKind::Population,
                live_status_text(LiveStatusKind::Population, snapshot, &metrics, paused),
            );
            spawn_compact_metric(
                summary,
                fonts,
                MenuIcon::Walk,
                LiveStatusKind::Walking,
                live_status_text(LiveStatusKind::Walking, snapshot, &metrics, paused),
            );
            spawn_compact_metric(
                summary,
                fonts,
                MenuIcon::Wait,
                LiveStatusKind::Waiting,
                live_status_text(LiveStatusKind::Waiting, snapshot, &metrics, paused),
            );
            spawn_compact_metric(
                summary,
                fonts,
                MenuIcon::Route,
                LiveStatusKind::Riding,
                live_status_text(LiveStatusKind::Riding, snapshot, &metrics, paused),
            );
            spawn_compact_metric(
                summary,
                fonts,
                MenuIcon::Work,
                LiveStatusKind::Working,
                live_status_text(LiveStatusKind::Working, snapshot, &metrics, paused),
            );
            spawn_compact_metric(
                summary,
                fonts,
                MenuIcon::Check,
                LiveStatusKind::Arrived,
                live_status_text(LiveStatusKind::Arrived, snapshot, &metrics, paused),
            );
        });
    });
}

fn spawn_performance_readout(
    root: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    snapshot: &RenderSnapshot,
) {
    let metrics = hud_metrics(snapshot);
    root.spawn(Node {
        position_type: PositionType::Absolute,
        top: px(10),
        right: px(12),
        display: Display::Flex,
        align_items: AlignItems::Center,
        column_gap: px(8),
        ..default()
    })
    .with_children(|readout| {
        readout.spawn((
            Text::new(live_status_text(
                LiveStatusKind::Performance,
                snapshot,
                &metrics,
                false,
            )),
            TextFont {
                font: fonts.primary.clone().unwrap_or_default(),
                font_size: 10.0,
                ..default()
            },
            TextColor(Color::srgba(1.0, 1.0, 1.0, 0.92)),
            LiveStatusText {
                kind: LiveStatusKind::Performance,
            },
        ));
    });
}

fn spawn_category_button(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    icon: MenuIcon,
    label: &str,
    action: MenuAction,
    active: bool,
    danger_tone: bool,
) {
    let tone = if active {
        ButtonTone::Selected
    } else if danger_tone {
        ButtonTone::Danger
    } else {
        ButtonTone::Normal
    };
    parent
        .spawn((
            Button,
            Node {
                min_height: px(28),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(5),
                padding: UiRect::horizontal(px(9)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(6)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(if active {
                Color::srgb(0.08, 0.48, 0.95)
            } else {
                Color::srgba(0.0, 0.0, 0.0, 0.0)
            }),
            BorderColor::all(if active {
                Color::srgba(0.08, 0.48, 0.95, 0.7)
            } else {
                Color::srgba(0.0, 0.0, 0.0, 0.0)
            }),
            MenuButton { action, tone },
        ))
        .with_children(|button| {
            spawn_icon(button, icon, button_text_color(tone), 16.0);
            spawn_text(button, fonts, label, 11.0, button_text_color(tone));
        });
}

fn spawn_round_tool_button(
    parent: &mut ChildSpawnerCommands<'_>,
    icon: MenuIcon,
    action: MenuAction,
    active: bool,
    tone: ButtonTone,
) {
    let tone = if active { ButtonTone::Selected } else { tone };
    parent
        .spawn((
            Button,
            Node {
                width: px(28),
                height: px(28),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(if active {
                accent()
            } else {
                Color::srgba(0.06, 0.09, 0.16, 0.18)
            }),
            BorderColor::all(if active {
                Color::srgba(0.31, 0.76, 1.0, 0.7)
            } else {
                Color::srgba(0.58, 0.65, 0.75, 0.24)
            }),
            MenuButton { action, tone },
        ))
        .with_children(|button| {
            spawn_icon(button, icon, button_text_color(tone), 17.0);
        });
}

fn spawn_status_icon_button(
    parent: &mut ChildSpawnerCommands<'_>,
    icon: MenuIcon,
    action: MenuAction,
) {
    parent
        .spawn((
            Button,
            Node {
                width: px(32),
                height: px(30),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.16, 0.22)),
            BorderColor::all(Color::srgba(0.58, 0.65, 0.75, 0.25)),
            MenuButton {
                action,
                tone: ButtonTone::Normal,
            },
        ))
        .with_children(|button| {
            spawn_icon(button, icon, accent(), 17.0);
        });
}

fn spawn_speed_button(parent: &mut ChildSpawnerCommands<'_>, fonts: &UiFonts, speed_scale: u8) {
    parent
        .spawn((
            Button,
            Node {
                width: px(48),
                height: px(30),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.75, 0.95, 0.39)),
            BorderColor::all(Color::srgb(0.52, 0.8, 0.09)),
            MenuButton {
                action: MenuAction::CycleSpeed,
                tone: ButtonTone::Primary,
            },
        ))
        .with_children(|button| {
            spawn_text(
                button,
                fonts,
                &format!("{}x", speed_scale),
                12.0,
                Color::srgb(0.08, 0.13, 0.2),
            );
        });
}

fn spawn_time_readout(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    snapshot: &RenderSnapshot,
    metrics: &HudMetrics,
    paused: bool,
) {
    parent
        .spawn(Node {
            min_width: px(0),
            display: Display::Grid,
            grid_template_columns: vec![GridTrack::px(18.0), GridTrack::flex(1.0)],
            align_items: AlignItems::Center,
            column_gap: px(5),
            padding: UiRect::horizontal(px(7)),
            ..default()
        })
        .with_children(|readout| {
            spawn_icon(readout, MenuIcon::Clock, text_label(), 15.0);
            readout
                .spawn(Node {
                    min_width: px(0),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(1),
                    ..default()
                })
                .with_children(|copy| {
                    copy.spawn((
                        Text::new(live_status_text(
                            LiveStatusKind::Clock,
                            snapshot,
                            metrics,
                            paused,
                        )),
                        TextFont {
                            font: fonts.primary.clone().unwrap_or_default(),
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(text_primary()),
                        LiveStatusText {
                            kind: LiveStatusKind::Clock,
                        },
                    ));
                    copy.spawn((
                        Text::new(live_status_text(
                            LiveStatusKind::Date,
                            snapshot,
                            metrics,
                            paused,
                        )),
                        TextFont {
                            font: fonts.primary.clone().unwrap_or_default(),
                            font_size: 10.0,
                            ..default()
                        },
                        TextColor(text_label()),
                        LiveStatusText {
                            kind: LiveStatusKind::Date,
                        },
                    ));
                });
        });
}

fn spawn_rci_bars(parent: &mut ChildSpawnerCommands<'_>) {
    parent
        .spawn(Node {
            min_width: px(54),
            min_height: px(30),
            display: Display::Flex,
            align_items: AlignItems::End,
            justify_content: JustifyContent::Center,
            column_gap: px(4),
            padding: UiRect::horizontal(px(2)),
            ..default()
        })
        .with_children(|bars| {
            for (fill, color, label_color) in [
                (
                    0.72,
                    Color::srgb(0.42, 0.85, 0.48),
                    Color::srgb(0.42, 0.85, 0.48),
                ),
                (
                    0.44,
                    Color::srgb(0.4, 0.68, 1.0),
                    Color::srgb(0.4, 0.68, 1.0),
                ),
                (
                    0.31,
                    Color::srgb(0.95, 0.71, 0.33),
                    Color::srgb(0.95, 0.71, 0.33),
                ),
            ] {
                bars.spawn(Node {
                    width: px(10),
                    height: px(26),
                    display: Display::Flex,
                    align_items: AlignItems::End,
                    border_radius: BorderRadius::all(px(2)),
                    overflow: Overflow::clip(),
                    ..default()
                })
                .insert(BackgroundColor(Color::srgba(0.58, 0.65, 0.75, 0.18)))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            width: percent(100),
                            height: px(26.0 * fill),
                            border_radius: BorderRadius::all(px(2)),
                            ..default()
                        },
                        BackgroundColor(color),
                    ));
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(4),
                            top: px(2),
                            width: px(2),
                            height: px(2),
                            ..default()
                        },
                        BackgroundColor(label_color),
                    ));
                });
            }
        });
}

fn spawn_compact_metric(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    icon: MenuIcon,
    kind: LiveStatusKind,
    value: String,
) {
    parent
        .spawn((
            Node {
                min_width: px(0),
                min_height: px(30),
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::px(18.0), GridTrack::flex(1.0)],
                align_items: AlignItems::Center,
                column_gap: px(5),
                padding: UiRect::axes(px(7), px(5)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.12, 0.16, 0.22)),
            BorderColor::all(Color::srgba(0.58, 0.65, 0.75, 0.25)),
        ))
        .with_children(|metric| {
            spawn_icon(metric, icon, text_label(), 15.0);
            metric.spawn((
                Text::new(value),
                TextFont {
                    font: fonts.primary.clone().unwrap_or_default(),
                    font_size: 13.0,
                    ..default()
                },
                TextColor(text_primary()),
                LiveStatusText { kind },
            ));
        });
}

fn spawn_zoom_chip(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    camera_state: &CameraControlState,
) {
    parent
        .spawn((
            Node {
                width: px(48),
                height: px(28),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(4),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(14)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.09, 0.16, 0.18)),
            BorderColor::all(Color::srgba(0.58, 0.65, 0.75, 0.24)),
        ))
        .with_children(|chip| {
            spawn_icon(chip, MenuIcon::Zoom, text_secondary(), 14.0);
            chip.spawn((
                Text::new(format!("{}", camera_state.zoom_percent)),
                TextFont {
                    font: fonts.primary.clone().unwrap_or_default(),
                    font_size: 10.0,
                    ..default()
                },
                TextColor(text_secondary()),
                LiveStatusText {
                    kind: LiveStatusKind::Zoom,
                },
            ));
        });
}

fn spawn_tool_panel_preview(
    root: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    panel: ToolPanel,
) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: px(14),
            bottom: px(88),
            width: px(330),
            max_width: percent(86),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            padding: UiRect::all(px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.09, 0.13, 0.94)),
        BorderColor::all(border_strong()),
    ))
    .with_children(|panel_node| {
        panel_node
            .spawn(Node {
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(8),
                ..default()
            })
            .with_children(|header| {
                spawn_text(header, fonts, tool_panel_title(panel), 14.0, text_primary());
                spawn_icon(header, tool_panel_icon(panel), text_label(), 16.0);
            });
        spawn_text(
            panel_node,
            fonts,
            tool_panel_summary(panel),
            12.0,
            text_secondary(),
        );
    });
}
