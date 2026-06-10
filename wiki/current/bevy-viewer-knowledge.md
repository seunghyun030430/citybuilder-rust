status: current
scope: viewer
last_reviewed: 2026-06-08

# Bevy Viewer Knowledge

이 문서는 `bevy-city-viewer`에 이미 쓰인 Bevy 기능과, 앞으로 같은 패턴으로 확장할 때 지켜야 할 지식을 정리한다.

## 적용 범위

- `bevy-city-viewer`는 장기 운영 viewer/app이다.
- `city-sim-core`는 Bevy 타입에 의존하지 않는다.
- `RenderSnapshot`은 plain Rust data boundary다.
- Bevy 쪽 코드는 snapshot을 `Entity`, `Transform`, `Sprite`, `Mesh2d`, `ColorMaterial`, UI node, camera state로 변환한다.
- 학습용 `native-city-viewer`는 제거했다. viewer 실험은 `bevy-city-viewer`에 집중한다.

## App/System 구조

현재 Bevy app은 `main.rs`에서 `DefaultPlugins`, window 설정, resource, startup/update systems를 등록한다.

- `Startup`
  - `setup`: `Camera2d`, world background, UI fonts, road render assets를 만든다.
- `Update`
  - `ui::keyboard_shortcuts`
  - `ui::menu_button_interactions`
  - `camera_mouse_pan`
  - `camera_mouse_zoom`
  - `advance_simulation`
  - `sync_snapshot`
  - `ui::rebuild_ui`
  - `ui::update_live_status_text`

Bevy system은 함수 인자로 필요한 ECS data를 선언한다. 예를 들어 `Res<UiState>`, `ResMut<SimulationState>`, `Query<...>`, `MessageReader<MouseWheel>`처럼 쓴다.

## Resource와 Component 경계

현재 viewer의 주요 resource/component 역할은 다음과 같다.

- `SimulationState`: viewer가 가진 `SimulationEngine`과 tick accumulator. 장기적으로도 source of truth는 core의 `World`다.
- `PresentationEntities`: `SceneObjectId -> Entity` mapping. snapshot diff/sync에서 기존 entity를 재사용하기 위한 presentation cache다.
- `RoadRenderAssets`: 반복 사용되는 circle mesh와 road/person/vehicle material handle을 저장한다.
- `CameraControlState`: UI에 표시할 camera zoom percent 같은 presentation state를 저장한다.
- `UiState`: 현재 screen, speed, active tool/panel 같은 UI state를 저장한다.
- `PresentationObject`: Bevy entity가 어떤 scene object를 표현하는지 추적한다.
- `UiRoot`, `MenuButton`, `LiveStatusText`: UI tree rebuild와 interaction/status text update를 위한 marker/component다.

Simulation domain state를 Bevy component로 옮기지 않는다. Bevy ECS는 presentation state와 input/UI state를 관리한다.

## RenderSnapshot 동기화

`sync_snapshot`은 매 프레임 `SimulationState::snapshot()`을 읽고 viewer entity를 snapshot에 맞춘다.

현재 패턴:

1. `seen: HashSet<SceneObjectId>`를 만든다.
2. static background id를 seen에 넣어 cleanup 대상에서 제외한다.
3. roads, places, persons 순서로 entity를 생성/갱신한다.
4. snapshot에 더 이상 없는 dynamic presentation entity는 despawn한다.

`SceneObjectId`는 core id와 viewer-only id를 함께 포괄한다.

- core-backed: `Render(RenderId)`, `RoadBody(RoadEdgeId, usize)`, `TrafficSignal(RoadNodeId)`
- viewer-only static: `TerrainBase`, `TerrainGridVertical(i32)`, `TerrainPark(usize)`

이 방식은 small snapshot에는 단순하고 충분하다. 도시 규모가 커지면 dirty region, spatial partition, asset instancing, chunk visibility를 검토한다.

## 2D 카메라 기본

현재 viewer는 `Camera2d` 하나를 사용한다.

- 카메라 이동: `Transform.translation`
- 카메라 줌: `OrthographicProjection.scale`
- 카메라 회전: 현재 사용하지 않음

2D orthographic zoom은 `Transform.scale`이 아니라 `OrthographicProjection.scale`을 바꾼다.

이유:

- `Transform.translation`은 카메라 위치 이동이다.
- `OrthographicProjection.scale`은 카메라가 보는 world area의 scale이다.
- Bevy 문서도 orthographic zoom은 `OrthographicProjection::scale` 변경을 권장한다.
- `Transform.scale`은 카메라 entity 자체의 transform scale이라 projection zoom 의미와 섞인다.

주의:

- `OrthographicProjection.scale`이 작아지면 화면상 확대다.
- `OrthographicProjection.scale`이 커지면 화면상 축소다.
- pan 이동량은 현재 scale에 비례해야 같은 손맛을 유지한다.

현재 pan 핵심식:

```rust
transform.translation.x -= delta.x * projection.scale;
transform.translation.y += delta.y * projection.scale;
```

Bevy window cursor 좌표는 화면 위쪽이 작은 `y`, 아래쪽이 큰 `y`다. World Y와 화면 Y 방향이 반대라 `translation.y`는 `delta.y`를 더한다.

## 마우스 입력

현재 viewer는 Bevy 0.18의 message/input API를 사용한다.

- `MessageReader<MouseMotion>`: 이번 프레임의 마우스 이동 event를 읽는다.
- `MessageReader<MouseWheel>`: 이번 프레임의 wheel event를 읽는다.
- `Res<ButtonInput<MouseButton>>`: 현재 눌린 mouse button state를 읽는다.
- `Query<&Window, With<PrimaryWindow>>`: primary window와 cursor position을 읽는다.

현재 gesture:

- left click: map object selection. 가까운 `Person`, `Place`, `RoadNode`, `RoadSegment`를 `SelectedObject` resource에 저장하고 status modal을 띄운다.
- left drag: map pan. 단, 하단 HUD 영역 위에서는 막는다.
- right/middle drag: map pan. UI guard 없이 camera navigation shortcut으로 유지한다.
- wheel: cursor 기준 zoom.

`HUD_POINTER_GUARD_PX`는 임시 UI guard다. 장기적으로는 UI hover/focus/picking 기반으로 world input을 차단해야 한다.
선택 status modal도 임시 screen-space guard로 world click을 막는다.

## Cursor 중심 줌

Wheel zoom은 단순히 projection scale만 바꾸면 화면 중심 기준으로 확대/축소된다. Map/editor류에서는 커서 아래 world point가 유지되는 zoom-to-cursor가 더 자연스럽다.

현재 구현은 다음 순서다.

1. zoom 전 scale을 `before_scale`로 저장한다.
2. cursor screen offset을 window center 기준으로 구한다.
3. zoom 전 cursor 아래 world coordinate를 계산한다.
4. `projection.scale`을 새 값으로 바꾼다.
5. 새 scale에서 같은 cursor 위치가 같은 world coordinate를 보도록 camera translation을 보정한다.

현재 helper `screen_offset_to_world`는 단순 2D camera, no rotation, full primary window viewport를 가정한다.

장기적으로 camera rotation, viewport, minimap, multi-camera가 생기면 Bevy의 `Camera::viewport_to_world_2d` 기반으로 바꾸는 것이 더 견고하다.

## UI

현재 UI는 Bevy UI node tree를 명령형으로 재생성한다.

- `UiState.dirty == true`일 때 `ui::rebuild_ui`가 기존 `UiRoot`를 despawn하고 새 tree를 만든다.
- `SelectedObject` resource가 바뀌어도 `ui::rebuild_ui`가 HUD를 재생성한다. 선택된 객체의 상태 모달은 snapshot만 읽고, `World`를 직접 보지 않는다.
- `UiState.show_road_graph_overlay`는 Overlays panel의 road graph toggle 상태다. 기본값은 켜짐이다.
- Route panel의 `Home -> Office` 버튼은 viewer가 직접 `NavigationMap`을 읽지 않고 `Player` actor를 통해 `NavigationApp`에 packet을 보낸다. 응답은 path와 lane-aware `RoutePlan`을 포함한 `NavigationPacket`으로 `Player` navigation mailbox에 들어오고, HUD/route overlay는 `RenderSnapshot.players`만 읽는다.
- 수시로 바뀌는 값은 `LiveStatusText` component를 붙여 `ui::update_live_status_text`에서 text만 갱신한다.
- zoom chip은 `CameraControlState.zoom_percent`를 표시한다.

현재 font는 system font bytes를 직접 읽어 `Assets<Font>`에 추가한다.

```rust
Font::try_from_bytes(bytes)
font_assets.add(font)
```

장기적으로 배포 대상이 macOS 밖으로 넓어지면 bundled font asset으로 바꾼다.

## Road Rendering

현재 road는 snapshot의 `road_edges`와 `road_nodes`를 Bevy primitive 조합으로 그린다.

- road segment body: rotated `Sprite`
- carriageway: 더 좁은 rotated `Sprite`
- center marking: 얇은 rotated `Sprite`
- join/cap/junction: `Mesh2d(Circle::new(1.0))` + `MeshMaterial2d<ColorMaterial>`
- traffic signal: small circle mesh
- road graph overlay: snapshot의 road edge center path 위에 dashed line, 양방향 chevron, node marker를 얹는다. core에서 `RoadEdge`는 `MovementGraph`를 소유하지만, viewer는 아직 lane connection overlay를 그리지 않고 center graph만 표시한다.
- player route overlay: `Player`가 받은 마지막 navigation response의 path를 지도 위에 밝은 route line과 endpoint marker로 그린다.

이 구조는 빠른 prototype에는 충분하지만, 브라우저 버전 품질을 맞추려면 다음 개선이 필요하다.

- dashed/solid lane marking을 segment 단위 반복 sprite/mesh로 분리
- 교차로 polygon mesh
- crosswalk, stop line, turn marker
- debug node/signal 표시와 production road art 분리
- road chunk/visibility 관리

## People and Vehicle Rendering

현재 core에는 독립 `Vehicle` domain entity가 없다. 따라서 `bevy-city-viewer`는 `RenderPerson`의 위치 상태를 보고 사람/차량 presentation을 나눈다.

- `RenderLocation::AtPlace`: 건물 옆 citizen marker로 렌더링한다.
- `RenderLocation::OnTrip`: 도로 path 위 vehicle marker로 렌더링한다.
- `RenderIntent`는 사람 marker의 body color에만 사용한다.
- 실제 simulation source of truth는 여전히 `Person.location`과 `Person.intent`다.

현재 사람 marker는 shadow circle, body sprite, head circle로 구성한다. 차량 marker는 shadow/body/cabin sprite와 wheel/headlight circle로 구성한다.

차량 회전은 path sample의 segment direction에서 계산한다.

```rust
let angle = direction.y.atan2(direction.x);
Transform::from_xyz(x, y, z).with_rotation(Quat::from_rotation_z(angle))
```

차량의 wheel/headlight 위치는 local vehicle coordinate를 world coordinate로 바꿔 배치한다. 이 패턴은 차선 마커, crosswalk, turn arrow에도 재사용할 수 있다.

주의:

- 현재 vehicle progress는 `RenderLocation::OnTrip { started_at, eta_seconds }`를 기반으로 viewer가 path를 샘플링한다.
- 나중에 `Vehicle`, `Trip`, `RouteProgress`가 core에 생기면 viewer-side path sampling은 해당 snapshot field를 따르게 바꾼다.
- 사람이 차를 타고 있을 때 별도 pedestrian entity는 그리지 않는다. 필요하면 passenger/selection overlay로 분리한다.

## 현재 약점과 다음 개선

- `With<Camera2d>` query는 camera가 하나일 때만 안전하다. 다음에는 `MainMapCamera` marker component를 붙인다.
- UI guard가 pixel 상수다. 다음에는 UI hover/focus/picking 기반 input routing을 만든다.
- left drag pan은 도로/건물 배치와 충돌할 수 있다. `ToolCategory::Inspect`에서만 left drag pan을 허용하는 방향이 좋다.
- cursor-to-world 계산은 직접 계산이다. 다음에는 `Camera::viewport_to_world_2d`로 바꾼다.
- UI rebuild는 단순하지만 tree 전체를 다시 만든다. UI가 커지면 stateful widget 단위 update로 나눈다.
- snapshot sync는 전체 순회다. 도시가 커지면 chunk/diff/visibility 기준으로 줄인다.
- 차량 animation은 viewer-only다. 실제 arrival/traffic simulation과 연결되지 않았다.

## 참고 링크

- Bevy `OrthographicProjection`: https://docs.rs/bevy/latest/bevy/prelude/struct.OrthographicProjection.html
- Bevy `ScalingMode`: https://docs.rs/bevy/latest/bevy/camera/enum.ScalingMode.html
- Bevy `MessageReader`: https://docs.rs/bevy/latest/bevy/prelude/struct.MessageReader.html
- Bevy official `Projection Zoom` example: https://bevy.org/examples/camera/projection-zoom/
- Bevy official `Pan Camera` example: https://bevy.org/examples/camera/pan-camera-controller/
