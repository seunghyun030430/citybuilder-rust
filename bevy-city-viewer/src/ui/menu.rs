use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

use super::icons::spawn_icon;
use super::style::*;
use super::{
    root_node, spawn_text, ButtonTone, MenuAction, MenuButton, MenuIcon, UiFonts, UiRoot, UiState,
};

pub(super) fn spawn_main_menu(commands: &mut Commands, fonts: &UiFonts) {
    commands
        .spawn((
            root_node(),
            BackgroundColor(Color::srgb(0.06, 0.13, 0.19)),
            UiRoot,
        ))
        .with_children(|root| {
            spawn_menu_background(root);
            spawn_center_panel(root, 420.0, |panel| {
                spawn_text(panel, fonts, "City Builder 2D", 44.0, text_primary());
                spawn_text(panel, fonts, "NATIVE SIMULATION", 11.0, text_label());
                spawn_action_stack(
                    panel,
                    fonts,
                    &[
                        (
                            MenuIcon::Play,
                            "이어하기",
                            MenuAction::Continue,
                            ButtonTone::Primary,
                        ),
                        (
                            MenuIcon::Plus,
                            "새 게임",
                            MenuAction::NewCity,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Load,
                            "불러오기",
                            MenuAction::LoadCity,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Settings,
                            "설정",
                            MenuAction::Settings,
                            ButtonTone::Normal,
                        ),
                    ],
                );
            });
        });
}

#[derive(Debug, Copy, Clone)]
pub(super) enum ModalKind {
    NewCity,
    LoadCity,
}

pub(super) fn spawn_main_menu_modal(commands: &mut Commands, fonts: &UiFonts, kind: ModalKind) {
    commands
        .spawn((
            root_node(),
            BackgroundColor(Color::srgb(0.06, 0.13, 0.19)),
            UiRoot,
        ))
        .with_children(|root| {
            spawn_menu_background(root);
            spawn_center_panel(root, 420.0, |panel| {
                spawn_text(panel, fonts, "City Builder 2D", 44.0, text_primary());
                spawn_text(panel, fonts, "NATIVE SIMULATION", 11.0, text_label());
                spawn_action_stack(
                    panel,
                    fonts,
                    &[
                        (
                            MenuIcon::Play,
                            "이어하기",
                            MenuAction::Continue,
                            ButtonTone::Primary,
                        ),
                        (
                            MenuIcon::Plus,
                            "새 게임",
                            MenuAction::NewCity,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Load,
                            "불러오기",
                            MenuAction::LoadCity,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Settings,
                            "설정",
                            MenuAction::Settings,
                            ButtonTone::Normal,
                        ),
                    ],
                );
            });
            spawn_modal_backdrop(root, |modal| match kind {
                ModalKind::NewCity => spawn_new_city_modal_content(modal, fonts),
                ModalKind::LoadCity => spawn_load_city_modal_content(modal, fonts),
            });
        });
}

pub(super) fn spawn_settings_modal(commands: &mut Commands, fonts: &UiFonts, ui: &UiState) {
    commands
        .spawn((
            root_node(),
            BackgroundColor(Color::srgb(0.06, 0.13, 0.19)),
            UiRoot,
        ))
        .with_children(|root| {
            spawn_menu_background(root);
            spawn_center_panel(root, 420.0, |panel| {
                spawn_text(panel, fonts, "City Builder 2D", 44.0, text_primary());
                spawn_text(panel, fonts, "NATIVE SIMULATION", 11.0, text_label());
                spawn_action_stack(
                    panel,
                    fonts,
                    &[
                        (
                            MenuIcon::Play,
                            "이어하기",
                            MenuAction::Continue,
                            ButtonTone::Primary,
                        ),
                        (
                            MenuIcon::Plus,
                            "새 게임",
                            MenuAction::NewCity,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Load,
                            "불러오기",
                            MenuAction::LoadCity,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Settings,
                            "설정",
                            MenuAction::Settings,
                            ButtonTone::Normal,
                        ),
                    ],
                );
            });
            spawn_modal_backdrop(root, |modal| {
                spawn_modal_header(modal, fonts, "환경 설정", "설정");
                spawn_toggle_row(
                    modal,
                    fonts,
                    "카메라 관성",
                    ui.settings_camera_inertia,
                    MenuAction::ToggleCameraInertia,
                );
                spawn_toggle_row(
                    modal,
                    fonts,
                    "도시 소리",
                    ui.settings_city_sound,
                    MenuAction::ToggleCitySound,
                );
            });
        });
}

fn spawn_menu_background(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(0),
            right: percent(0),
            top: percent(0),
            bottom: percent(0),
            ..default()
        },
        BackgroundColor(Color::srgb(0.06, 0.13, 0.19)),
    ))
    .with_children(|background| {
        background
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(120),
                    height: percent(120),
                    left: percent(-10),
                    top: percent(-10),
                    display: Display::Grid,
                    grid_template_columns: RepeatedGridTrack::flex(8, 1.0),
                    grid_template_rows: RepeatedGridTrack::flex(5, 1.0),
                    row_gap: px(8),
                    column_gap: px(8),
                    padding: UiRect::all(px(18)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.19, 0.34, 0.26, 0.82)),
            ))
            .with_children(|map| {
                for index in 0..40 {
                    let is_road = index % 5 == 2 || index / 8 == 2 || index == 30;
                    map.spawn((
                        Node {
                            min_width: px(24),
                            min_height: px(24),
                            ..default()
                        },
                        BackgroundColor(if is_road {
                            Color::srgba(0.88, 0.93, 0.86, 0.72)
                        } else if index % 7 == 0 {
                            Color::srgba(0.23, 0.45, 0.53, 0.72)
                        } else {
                            Color::srgba(0.25, 0.44, 0.32, 0.74)
                        }),
                    ));
                }
            });
        background.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(0),
                right: percent(0),
                top: percent(0),
                bottom: percent(0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.05, 0.08, 0.62)),
        ));
    });
}

fn spawn_center_panel(
    root: &mut ChildSpawnerCommands<'_>,
    width: f32,
    build: impl FnOnce(&mut ChildSpawnerCommands<'_>),
) {
    root.spawn((
        Node {
            width: px(width),
            max_width: percent(92),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(14),
            padding: UiRect::all(px(24)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(panel_bg()),
        BorderColor::all(border_strong()),
    ))
    .with_children(build);
}

fn spawn_action_stack(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    actions: &[(MenuIcon, &str, MenuAction, ButtonTone)],
) {
    parent
        .spawn(Node {
            width: px(320),
            max_width: percent(100),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            row_gap: px(9),
            margin: UiRect::top(px(8)),
            ..default()
        })
        .with_children(|stack| {
            for &(icon, label, action, tone) in actions {
                spawn_menu_button(stack, fonts, icon, label, action, tone);
            }
        });
}

fn spawn_new_city_modal_content(modal: &mut ChildSpawnerCommands<'_>, fonts: &UiFonts) {
    spawn_modal_header(modal, fonts, "새 도시", "새 게임");
    modal
        .spawn(Node {
            width: percent(100),
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::flex(3, 1.0),
            column_gap: px(6),
            ..default()
        })
        .with_children(|steps| {
            for index in 0..3 {
                steps.spawn((
                    Node {
                        height: px(4),
                        border_radius: BorderRadius::all(px(2)),
                        ..default()
                    },
                    BackgroundColor(if index == 0 {
                        accent()
                    } else {
                        Color::srgba(0.51, 0.67, 0.78, 0.25)
                    }),
                ));
            }
        });
    modal
        .spawn(Node {
            width: percent(100),
            display: Display::Grid,
            grid_template_columns: RepeatedGridTrack::flex(2, 1.0),
            row_gap: px(10),
            column_gap: px(10),
            ..default()
        })
        .with_children(|grid| {
            spawn_map_card(
                grid,
                fonts,
                "평야",
                "남쪽 관문에서 넓게 확장하기 좋은 균형형 맵.",
                "추천",
                true,
            );
            spawn_map_card(
                grid,
                fonts,
                "해안",
                "남쪽 해안선을 따라 작게 시작해 내륙으로 확장.",
                "보통",
                false,
            );
            spawn_map_card(
                grid,
                fonts,
                "구릉",
                "좁은 통로와 중심 분지로 도시 형태가 제한됨.",
                "어려움",
                false,
            );
            spawn_map_card(
                grid,
                fonts,
                "튜토리얼 시드",
                "처음부터 움직이는 시민을 볼 수 있는 기본 도시.",
                "안내형",
                false,
            );
        });
    modal
        .spawn(Node {
            width: percent(100),
            min_height: px(42),
            display: Display::Flex,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::horizontal(px(12)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(7)),
            ..default()
        })
        .insert((BackgroundColor(card_bg()), BorderColor::all(border_soft())))
        .with_children(|summary| {
            spawn_text(summary, fonts, "평야", 12.0, text_label());
            spawn_text(summary, fonts, "새빛시", 14.0, text_primary());
        });
    modal
        .spawn(Node {
            width: percent(100),
            display: Display::Flex,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(10),
            ..default()
        })
        .with_children(|actions| {
            spawn_modal_button(
                actions,
                fonts,
                MenuIcon::Back,
                "이전",
                MenuAction::CloseModal,
                ButtonTone::Disabled,
            );
            spawn_modal_button(
                actions,
                fonts,
                MenuIcon::Check,
                "도시 만들기",
                MenuAction::CreateCity,
                ButtonTone::Primary,
            );
        });
}

fn spawn_load_city_modal_content(modal: &mut ChildSpawnerCommands<'_>, fonts: &UiFonts) {
    spawn_modal_header(modal, fonts, "도시 불러오기", "불러오기");
    spawn_modal_button(
        modal,
        fonts,
        MenuIcon::Upload,
        "저장 파일 가져오기",
        MenuAction::CloseModal,
        ButtonTone::Normal,
    );
    modal
        .spawn((
            Node {
                width: percent(100),
                min_height: px(94),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                padding: UiRect::all(px(16)),
                ..default()
            },
            BackgroundColor(card_bg()),
            BorderColor::all(border_soft()),
        ))
        .with_children(|empty| {
            spawn_text(
                empty,
                fonts,
                "저장된 도시가 없습니다.",
                13.0,
                text_secondary(),
            );
        });
}

fn spawn_modal_header(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    kicker: &str,
    title: &str,
) {
    parent
        .spawn(Node {
            width: percent(100),
            display: Display::Flex,
            align_items: AlignItems::Start,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(16),
            ..default()
        })
        .with_children(|header| {
            header
                .spawn(Node {
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                })
                .with_children(|copy| {
                    spawn_text(copy, fonts, kicker, 11.0, text_label());
                    spawn_text(copy, fonts, title, 24.0, text_primary());
                });
            spawn_square_button(header, fonts, MenuIcon::Close, MenuAction::CloseModal);
        });
}

fn spawn_modal_backdrop(
    root: &mut ChildSpawnerCommands<'_>,
    build: impl FnOnce(&mut ChildSpawnerCommands<'_>),
) {
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(0),
            right: percent(0),
            top: percent(0),
            bottom: percent(0),
            display: Display::Flex,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(20)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.04, 0.07, 0.68)),
    ))
    .with_children(|backdrop| {
        backdrop
            .spawn((
                Node {
                    width: px(720),
                    max_width: percent(92),
                    max_height: percent(92),
                    display: Display::Flex,
                    flex_direction: FlexDirection::Column,
                    row_gap: px(16),
                    padding: UiRect::all(px(18)),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(8)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.09, 0.13, 0.96)),
                BorderColor::all(border_strong()),
            ))
            .with_children(build);
    });
}

pub(super) fn spawn_pause_menu(commands: &mut Commands, fonts: &UiFonts) {
    commands
        .spawn((
            root_node(),
            BackgroundColor(Color::srgba(0.02, 0.04, 0.07, 0.58)),
            UiRoot,
        ))
        .with_children(|root| {
            spawn_center_panel(root, 360.0, |panel| {
                spawn_text(panel, fonts, "일시정지", 11.0, text_label());
                spawn_text(panel, fonts, "게임 메뉴", 22.0, text_primary());
                spawn_action_stack(
                    panel,
                    fonts,
                    &[
                        (
                            MenuIcon::Resume,
                            "돌아가기",
                            MenuAction::Resume,
                            ButtonTone::Primary,
                        ),
                        (
                            MenuIcon::Save,
                            "게임 저장",
                            MenuAction::Resume,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Export,
                            "저장 파일 내보내기",
                            MenuAction::Resume,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Home,
                            "메인 메뉴로",
                            MenuAction::MainMenu,
                            ButtonTone::Normal,
                        ),
                        (
                            MenuIcon::Reset,
                            "초기화",
                            MenuAction::ResetCity,
                            ButtonTone::Danger,
                        ),
                    ],
                );
                spawn_text(
                    panel,
                    fonts,
                    "저장 기능은 native storage 설계 후 연결됩니다.",
                    12.0,
                    success(),
                );
            });
        });
}

fn spawn_menu_button(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    icon: MenuIcon,
    label: &str,
    action: MenuAction,
    tone: ButtonTone,
) {
    parent
        .spawn((
            Button,
            Node {
                width: percent(100),
                min_height: px(46),
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::px(24.0), GridTrack::flex(1.0)],
                align_items: AlignItems::Center,
                column_gap: px(10),
                padding: UiRect::horizontal(px(14)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BackgroundColor(button_background(tone)),
            BorderColor::all(button_border(tone)),
            MenuButton { action, tone },
        ))
        .with_children(|button| {
            spawn_icon(button, icon, button_text_color(tone), 22.0);
            spawn_text(button, fonts, label, 15.0, button_text_color(tone));
        });
}

fn spawn_modal_button(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    icon: MenuIcon,
    label: &str,
    action: MenuAction,
    tone: ButtonTone,
) {
    parent
        .spawn((
            Button,
            Node {
                min_width: px(118),
                min_height: px(40),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(8),
                padding: UiRect::horizontal(px(14)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BackgroundColor(button_background(tone)),
            BorderColor::all(button_border(tone)),
            MenuButton { action, tone },
        ))
        .with_children(|button| {
            spawn_icon(button, icon, button_text_color(tone), 18.0);
            spawn_text(button, fonts, label, 13.0, button_text_color(tone));
        });
}

fn spawn_square_button(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    icon: MenuIcon,
    action: MenuAction,
) {
    let _ = fonts;
    parent
        .spawn((
            Button,
            Node {
                width: px(34),
                height: px(34),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BackgroundColor(button_background(ButtonTone::Normal)),
            BorderColor::all(button_border(ButtonTone::Normal)),
            MenuButton {
                action,
                tone: ButtonTone::Normal,
            },
        ))
        .with_children(|button| {
            spawn_icon(button, icon, text_secondary(), 18.0);
        });
}

fn spawn_toggle_row(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    label: &str,
    checked: bool,
    action: MenuAction,
) {
    parent
        .spawn((
            Button,
            Node {
                width: percent(100),
                min_height: px(44),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::horizontal(px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BackgroundColor(card_bg()),
            BorderColor::all(border_soft()),
            MenuButton {
                action,
                tone: if checked {
                    ButtonTone::Selected
                } else {
                    ButtonTone::Normal
                },
            },
        ))
        .with_children(|row| {
            spawn_text(row, fonts, label, 14.0, text_primary());
            spawn_text(
                row,
                fonts,
                if checked { "켜짐" } else { "꺼짐" },
                13.0,
                if checked { accent() } else { text_label() },
            );
        });
}

fn spawn_map_card(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    name: &str,
    summary: &str,
    difficulty: &str,
    selected: bool,
) {
    parent
        .spawn((
            Node {
                min_height: px(94),
                display: Display::Grid,
                grid_template_columns: vec![GridTrack::px(92.0), GridTrack::flex(1.0)],
                column_gap: px(12),
                padding: UiRect::all(px(10)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(7)),
                ..default()
            },
            BackgroundColor(if selected { hover_bg() } else { card_bg() }),
            BorderColor::all(if selected {
                border_focus()
            } else {
                border_soft()
            }),
        ))
        .with_children(|card| {
            card.spawn((
                Node {
                    min_height: px(72),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(6)),
                    ..default()
                },
                BackgroundColor(if selected {
                    Color::srgb(0.29, 0.45, 0.31)
                } else {
                    Color::srgb(0.25, 0.42, 0.29)
                }),
                BorderColor::all(Color::srgba(0.88, 0.93, 0.86, 0.22)),
            ));
            card.spawn(Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: px(4),
                ..default()
            })
            .with_children(|copy| {
                spawn_text(copy, fonts, name, 15.0, text_primary());
                spawn_text(copy, fonts, summary, 12.0, text_secondary());
                spawn_text(copy, fonts, difficulty, 11.0, Color::srgb(0.53, 0.81, 0.9));
            });
        });
}
