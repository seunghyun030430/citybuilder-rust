mod hud;
mod icons;
mod menu;
mod style;

use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use city_sim_core::{PlaceId, RenderIntent, RenderLocation, RenderPlaceKind, RenderSnapshot};

use crate::{CameraControlState, SelectedObject, SimulationState};
use hud::spawn_game_hud;
use menu::{
    spawn_main_menu, spawn_main_menu_modal, spawn_pause_menu, spawn_settings_modal, ModalKind,
};
use style::{border_focus, button_background, button_border, hover_background};

type MenuButtonInteractionQuery<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Interaction,
        &'static MenuButton,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
        &'static mut Button,
    ),
    Changed<Interaction>,
>;

const SIM_STEP_SECONDS: f32 = 0.75;
const SIM_MINUTES_PER_TICK: u64 = 1;
const SIM_MINUTES_PER_DAY: u64 = 24 * 60;

#[derive(Resource)]
pub(crate) struct UiState {
    pub(crate) screen: UiScreen,
    dirty: bool,
    settings_camera_inertia: bool,
    settings_city_sound: bool,
    show_road_graph_overlay: bool,
    pub(crate) speed_scale: u8,
    active_tool: ToolCategory,
    active_panel: ToolPanel,
    panel_open: bool,
}

impl UiState {
    fn set_screen(&mut self, screen: UiScreen) {
        if self.screen != screen {
            self.screen = screen;
            self.dirty = true;
        }
    }

    pub(crate) fn road_graph_overlay_enabled(&self) -> bool {
        self.show_road_graph_overlay
    }
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            screen: UiScreen::Playing,
            dirty: true,
            settings_camera_inertia: true,
            settings_city_sound: false,
            show_road_graph_overlay: true,
            speed_scale: 1,
            active_tool: ToolCategory::Inspect,
            active_panel: ToolPanel::Search,
            panel_open: false,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum UiScreen {
    MainMenu,
    NewCity,
    LoadCity,
    Settings,
    Playing,
    PauseMenu,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum MenuAction {
    Continue,
    NewCity,
    LoadCity,
    Settings,
    CloseModal,
    CreateCity,
    PauseMenu,
    Resume,
    MainMenu,
    ResetCity,
    ToggleCameraInertia,
    ToggleCitySound,
    ToggleRoadGraphOverlay,
    RequestPlayerRoute,
    CycleSpeed,
    SelectRoads,
    SelectZones,
    SelectPlaces,
    SelectPower,
    SelectWater,
    SelectSewage,
    SelectWaste,
    SelectMedical,
    SelectBulldoze,
    OpenSearchPanel,
    OpenRoutePanel,
    OpenStatsPanel,
    OpenPerformancePanel,
    OpenPowerPanel,
    OpenWaterPanel,
    OpenSewagePanel,
    OpenWastePanel,
    OpenOverlaysPanel,
    OpenSettingsPanel,
    ClearSelection,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum ButtonTone {
    Primary,
    Normal,
    Danger,
    Disabled,
    Selected,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum MenuIcon {
    Play,
    Pause,
    Plus,
    Load,
    Settings,
    Back,
    Check,
    Upload,
    Resume,
    Save,
    Export,
    Home,
    Reset,
    Menu,
    Close,
    Roads,
    Zones,
    Places,
    Power,
    Water,
    Sewage,
    Waste,
    Medical,
    Search,
    Route,
    Stats,
    Performance,
    Overlays,
    Zoom,
    People,
    Walk,
    Wait,
    Work,
    Clock,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum ToolCategory {
    Inspect,
    Roads,
    Zones,
    Places,
    Power,
    Water,
    Sewage,
    Waste,
    Medical,
    Bulldoze,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum ToolPanel {
    Search,
    Route,
    Stats,
    Performance,
    Power,
    Water,
    Sewage,
    Waste,
    Overlays,
    Settings,
}

#[derive(Component)]
pub(crate) struct UiRoot;

#[derive(Component)]
pub(crate) struct LiveStatusText {
    kind: LiveStatusKind,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum LiveStatusKind {
    Clock,
    Date,
    Population,
    Walking,
    Waiting,
    Riding,
    Working,
    Arrived,
    Performance,
    Zoom,
    PlayerRoute,
}

#[derive(Component)]
pub(crate) struct MenuButton {
    action: MenuAction,
    tone: ButtonTone,
}

#[derive(Resource, Default)]
pub(crate) struct UiFonts {
    primary: Option<Handle<Font>>,
}

pub(crate) fn load_ui_fonts(font_assets: &mut Assets<Font>) -> UiFonts {
    let font_paths = [
        "/System/Library/Fonts/AppleSDGothicNeo.ttc",
        "/System/Library/Fonts/Supplemental/AppleGothic.ttf",
    ];

    for path in font_paths {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = Font::try_from_bytes(bytes) {
                return UiFonts {
                    primary: Some(font_assets.add(font)),
                };
            }
        }
    }

    UiFonts::default()
}

pub(crate) fn keyboard_shortcuts(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<UiState>,
    mut sim: ResMut<SimulationState>,
) {
    if keyboard.just_pressed(KeyCode::Enter) && matches!(ui.screen, UiScreen::MainMenu) {
        sim.reset_city();
        ui.set_screen(UiScreen::Playing);
    }

    if keyboard.just_pressed(KeyCode::Escape) {
        match ui.screen {
            UiScreen::Playing => ui.set_screen(UiScreen::PauseMenu),
            UiScreen::PauseMenu => ui.set_screen(UiScreen::Playing),
            UiScreen::NewCity | UiScreen::LoadCity | UiScreen::Settings => {
                ui.set_screen(UiScreen::MainMenu)
            }
            UiScreen::MainMenu => {}
        }
    }

    if keyboard.just_pressed(KeyCode::Space) {
        match ui.screen {
            UiScreen::Playing => ui.set_screen(UiScreen::PauseMenu),
            UiScreen::PauseMenu => ui.set_screen(UiScreen::Playing),
            _ => {}
        }
    }
}

pub(crate) fn menu_button_interactions(
    mut input_focus: ResMut<InputFocus>,
    mut ui: ResMut<UiState>,
    mut sim: ResMut<SimulationState>,
    mut selected: ResMut<SelectedObject>,
    mut buttons: MenuButtonInteractionQuery,
) {
    for (entity, interaction, menu_button, mut background, mut border, mut button) in &mut buttons {
        match *interaction {
            Interaction::Pressed => {
                input_focus.set(entity);
                apply_menu_action(menu_button.action, &mut ui, &mut sim, &mut selected);
                button.set_changed();
            }
            Interaction::Hovered => {
                input_focus.set(entity);
                *background = hover_background(menu_button.tone).into();
                *border = BorderColor::all(border_focus());
                button.set_changed();
            }
            Interaction::None => {
                input_focus.clear();
                *background = button_background(menu_button.tone).into();
                *border = BorderColor::all(button_border(menu_button.tone));
            }
        }
    }
}

fn apply_menu_action(
    action: MenuAction,
    ui: &mut UiState,
    sim: &mut SimulationState,
    selected: &mut SelectedObject,
) {
    match action {
        MenuAction::Continue | MenuAction::CreateCity => {
            sim.reset_city();
            selected.set(None);
            ui.set_screen(UiScreen::Playing);
        }
        MenuAction::NewCity => ui.set_screen(UiScreen::NewCity),
        MenuAction::LoadCity => ui.set_screen(UiScreen::LoadCity),
        MenuAction::Settings => ui.set_screen(UiScreen::Settings),
        MenuAction::CloseModal | MenuAction::MainMenu => ui.set_screen(UiScreen::MainMenu),
        MenuAction::PauseMenu => ui.set_screen(UiScreen::PauseMenu),
        MenuAction::Resume => ui.set_screen(UiScreen::Playing),
        MenuAction::ResetCity => {
            sim.reset_city();
            selected.set(None);
            ui.set_screen(UiScreen::Playing);
        }
        MenuAction::ClearSelection => {
            selected.set(None);
            ui.dirty = true;
        }
        MenuAction::ToggleCameraInertia => {
            ui.settings_camera_inertia = !ui.settings_camera_inertia;
            ui.dirty = true;
        }
        MenuAction::ToggleCitySound => {
            ui.settings_city_sound = !ui.settings_city_sound;
            ui.dirty = true;
        }
        MenuAction::ToggleRoadGraphOverlay => {
            ui.show_road_graph_overlay = !ui.show_road_graph_overlay;
            ui.dirty = true;
        }
        MenuAction::RequestPlayerRoute => {
            sim.request_player_navigation(PlaceId(0), PlaceId(1));
            ui.dirty = true;
        }
        MenuAction::CycleSpeed => {
            ui.speed_scale = match ui.speed_scale {
                1 => 2,
                2 => 4,
                _ => 1,
            };
            ui.dirty = true;
        }
        MenuAction::SelectRoads => set_tool_category(ui, ToolCategory::Roads),
        MenuAction::SelectZones => set_tool_category(ui, ToolCategory::Zones),
        MenuAction::SelectPlaces => set_tool_category(ui, ToolCategory::Places),
        MenuAction::SelectPower => set_tool_category(ui, ToolCategory::Power),
        MenuAction::SelectWater => set_tool_category(ui, ToolCategory::Water),
        MenuAction::SelectSewage => set_tool_category(ui, ToolCategory::Sewage),
        MenuAction::SelectWaste => set_tool_category(ui, ToolCategory::Waste),
        MenuAction::SelectMedical => set_tool_category(ui, ToolCategory::Medical),
        MenuAction::SelectBulldoze => set_tool_category(ui, ToolCategory::Bulldoze),
        MenuAction::OpenSearchPanel => set_tool_panel(ui, ToolPanel::Search),
        MenuAction::OpenRoutePanel => set_tool_panel(ui, ToolPanel::Route),
        MenuAction::OpenStatsPanel => set_tool_panel(ui, ToolPanel::Stats),
        MenuAction::OpenPerformancePanel => set_tool_panel(ui, ToolPanel::Performance),
        MenuAction::OpenPowerPanel => set_tool_panel(ui, ToolPanel::Power),
        MenuAction::OpenWaterPanel => set_tool_panel(ui, ToolPanel::Water),
        MenuAction::OpenSewagePanel => set_tool_panel(ui, ToolPanel::Sewage),
        MenuAction::OpenWastePanel => set_tool_panel(ui, ToolPanel::Waste),
        MenuAction::OpenOverlaysPanel => set_tool_panel(ui, ToolPanel::Overlays),
        MenuAction::OpenSettingsPanel => set_tool_panel(ui, ToolPanel::Settings),
    }
}

fn set_tool_category(ui: &mut UiState, category: ToolCategory) {
    ui.active_tool = if ui.active_tool == category {
        ToolCategory::Inspect
    } else {
        category
    };
    ui.dirty = true;
}

fn set_tool_panel(ui: &mut UiState, panel: ToolPanel) {
    if ui.panel_open && ui.active_panel == panel {
        ui.panel_open = false;
    } else {
        ui.active_panel = panel;
        ui.panel_open = true;
    }
    ui.dirty = true;
}

pub(crate) fn rebuild_ui(
    mut commands: Commands,
    mut ui: ResMut<UiState>,
    fonts: Res<UiFonts>,
    roots: Query<Entity, With<UiRoot>>,
    sim: Res<SimulationState>,
    camera_state: Res<CameraControlState>,
    selected: Res<SelectedObject>,
) {
    if !ui.dirty && !selected.is_changed() {
        return;
    }

    for root in &roots {
        commands
            .entity(root)
            .despawn_related::<Children>()
            .despawn();
    }

    let snapshot = sim.snapshot();
    match ui.screen {
        UiScreen::MainMenu => spawn_main_menu(&mut commands, &fonts),
        UiScreen::NewCity => spawn_main_menu_modal(&mut commands, &fonts, ModalKind::NewCity),
        UiScreen::LoadCity => spawn_main_menu_modal(&mut commands, &fonts, ModalKind::LoadCity),
        UiScreen::Settings => spawn_settings_modal(&mut commands, &fonts, &ui),
        UiScreen::Playing => spawn_game_hud(
            &mut commands,
            &fonts,
            &snapshot,
            &ui,
            &camera_state,
            &selected,
            false,
        ),
        UiScreen::PauseMenu => {
            spawn_game_hud(
                &mut commands,
                &fonts,
                &snapshot,
                &ui,
                &camera_state,
                &selected,
                true,
            );
            spawn_pause_menu(&mut commands, &fonts);
        }
    }

    ui.dirty = false;
}

pub(crate) fn update_live_status_text(
    ui: Res<UiState>,
    sim: Res<SimulationState>,
    camera_state: Res<CameraControlState>,
    mut texts: Query<(&LiveStatusText, &mut Text)>,
) {
    if !matches!(ui.screen, UiScreen::Playing | UiScreen::PauseMenu) {
        return;
    }

    let snapshot = sim.snapshot();
    let metrics = hud_metrics(&snapshot);
    for (live, mut text) in &mut texts {
        text.0 = if live.kind == LiveStatusKind::Zoom {
            format!("{}", camera_state.zoom_percent)
        } else {
            live_status_text(
                live.kind,
                &snapshot,
                &metrics,
                matches!(ui.screen, UiScreen::PauseMenu),
            )
        };
    }
}

pub(super) fn spawn_text(
    parent: &mut ChildSpawnerCommands<'_>,
    fonts: &UiFonts,
    text: &str,
    size: f32,
    color: Color,
) {
    parent.spawn((
        Text::new(text),
        TextFont {
            font: fonts.primary.clone().unwrap_or_default(),
            font_size: size,
            ..default()
        },
        TextColor(color),
    ));
}

pub(super) fn root_node() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(0),
        right: percent(0),
        top: percent(0),
        bottom: percent(0),
        display: Display::Flex,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

pub(super) struct HudMetrics {
    population: usize,
    walking: usize,
    waiting: usize,
    riding: usize,
    working: usize,
    arrived: usize,
}

pub(super) fn hud_metrics(snapshot: &RenderSnapshot) -> HudMetrics {
    let working = snapshot
        .persons
        .iter()
        .filter(|person| {
            let RenderLocation::AtPlace(place_id) = &person.location else {
                return false;
            };
            snapshot
                .places
                .iter()
                .any(|place| place.place_id == *place_id && place.kind == RenderPlaceKind::Work)
        })
        .count();
    HudMetrics {
        population: snapshot.persons.len(),
        walking: snapshot
            .persons
            .iter()
            .filter(|person| matches!(&person.location, RenderLocation::OnTrip { .. }))
            .count(),
        waiting: snapshot
            .persons
            .iter()
            .filter(|person| matches!(person.intent, RenderIntent::WaitingForNavigation { .. }))
            .count(),
        riding: 0,
        working,
        arrived: snapshot
            .persons
            .iter()
            .filter(|person| matches!(person.intent, RenderIntent::Idle))
            .count(),
    }
}

pub(super) fn live_status_text(
    kind: LiveStatusKind,
    snapshot: &RenderSnapshot,
    metrics: &HudMetrics,
    paused: bool,
) -> String {
    match kind {
        LiveStatusKind::Clock => format_clock(snapshot.tick),
        LiveStatusKind::PlayerRoute => player_route_text(snapshot),
        LiveStatusKind::Date => {
            let phase = if paused {
                "PAUSED"
            } else {
                life_phase_label(snapshot.tick)
            };
            format!("Day {} · {}", simulation_day(snapshot.tick), phase)
        }
        LiveStatusKind::Population => {
            format!("{} ({}) +0/h", metrics.population, metrics.population)
        }
        LiveStatusKind::Walking => metrics.walking.to_string(),
        LiveStatusKind::Waiting => metrics.waiting.to_string(),
        LiveStatusKind::Riding => metrics.riding.to_string(),
        LiveStatusKind::Working => metrics.working.to_string(),
        LiveStatusKind::Arrived => metrics.arrived.to_string(),
        LiveStatusKind::Performance => format!(
            "{}%  {:.1}ms  60 fps",
            (snapshot.queues.pending_queries + snapshot.queues.pending_responses).min(99),
            SIM_STEP_SECONDS * 1000.0 / f32::from(8_u8)
        ),
        LiveStatusKind::Zoom => "100".to_owned(),
    }
}

fn player_route_text(snapshot: &RenderSnapshot) -> String {
    let Some(player) = snapshot.players.first() else {
        return "Player actor 없음".to_owned();
    };
    let Some(response) = player.navigation_responses.last() else {
        if snapshot.queues.pending_queries > 0 || snapshot.queues.pending_responses > 0 {
            return "길찾기 응답 대기 중".to_owned();
        }
        return "아직 요청 없음".to_owned();
    };

    format!(
        "{} -> {} / ETA {}s / confidence {}%",
        place_name(snapshot, response.origin),
        place_name(snapshot, response.destination),
        response.estimated_seconds,
        response.confidence_percent
    )
}

fn place_name(snapshot: &RenderSnapshot, id: PlaceId) -> &str {
    snapshot
        .places
        .iter()
        .find(|place| place.place_id == id)
        .map(|place| place.name.as_str())
        .unwrap_or("?")
}

fn format_clock(tick: u64) -> String {
    let minutes = simulation_minutes(tick) % SIM_MINUTES_PER_DAY;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn life_phase_label(tick: u64) -> &'static str {
    let minutes = simulation_minutes(tick) % SIM_MINUTES_PER_DAY;
    match minutes / 60 {
        6..=9 => "아침 출근",
        10..=16 => "업무",
        17..=20 => "저녁 이동",
        _ => "생활",
    }
}

fn simulation_minutes(tick: u64) -> u64 {
    tick * SIM_MINUTES_PER_TICK
}

fn simulation_day(tick: u64) -> u64 {
    simulation_minutes(tick) / SIM_MINUTES_PER_DAY + 1
}

pub(super) fn tool_panel_title(panel: ToolPanel) -> &'static str {
    match panel {
        ToolPanel::Search => "검색",
        ToolPanel::Route => "길찾기",
        ToolPanel::Stats => "통계",
        ToolPanel::Performance => "성능",
        ToolPanel::Power => "전력 상세",
        ToolPanel::Water => "상수 상세",
        ToolPanel::Sewage => "하수 상세",
        ToolPanel::Waste => "폐기물 상세",
        ToolPanel::Overlays => "오버레이",
        ToolPanel::Settings => "설정",
    }
}

pub(super) fn tool_panel_summary(panel: ToolPanel) -> &'static str {
    match panel {
        ToolPanel::Search => "객체 검색과 포커스 이동 패널 자리입니다.",
        ToolPanel::Route => "출발지와 도착지 기반 경로 찾기 패널 자리입니다.",
        ToolPanel::Stats => "인구, 장소, 직업 분포 통계가 들어올 영역입니다.",
        ToolPanel::Performance => "시뮬레이션 처리량과 렌더링 지표를 표시합니다.",
        ToolPanel::Power => "전력망과 공급 상태 요약 패널 자리입니다.",
        ToolPanel::Water => "상수도 공급 상태 요약 패널 자리입니다.",
        ToolPanel::Sewage => "하수 처리 상태 요약 패널 자리입니다.",
        ToolPanel::Waste => "폐기물 수거와 처리 상태 요약 패널 자리입니다.",
        ToolPanel::Overlays => "도로망, 보행망, 교통량처럼 지도 위에 얹는 진단 레이어입니다.",
        ToolPanel::Settings => "UI와 카메라 설정을 붙일 영역입니다.",
    }
}

pub(super) fn tool_panel_icon(panel: ToolPanel) -> MenuIcon {
    match panel {
        ToolPanel::Search => MenuIcon::Search,
        ToolPanel::Route => MenuIcon::Route,
        ToolPanel::Stats => MenuIcon::Stats,
        ToolPanel::Performance => MenuIcon::Performance,
        ToolPanel::Power => MenuIcon::Power,
        ToolPanel::Water => MenuIcon::Water,
        ToolPanel::Sewage => MenuIcon::Sewage,
        ToolPanel::Waste => MenuIcon::Waste,
        ToolPanel::Overlays => MenuIcon::Overlays,
        ToolPanel::Settings => MenuIcon::Settings,
    }
}
