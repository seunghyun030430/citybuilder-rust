status: reference
scope: research
last_reviewed: 2026-06-09
cluster: D

# 렌더링 스케일링 & 스냅샷 동기화 (2D→2.5D→3D)

## 한 줄 요약

`RenderSnapshot`(plain Rust data) 경계를 sim↔render 디커플링 지점으로 유지한 채, 매 프레임 전체 순회하던 `sync_snapshot`을 incremental diff + spatial partition + visibility culling으로 줄이고, 같은 snapshot 위에 2.5D(isometric/billboard/depth sort) → 3D 표현을 얹는 확장 전략을 다룬다.

## 우리 프로젝트와의 접점

- 현재 경계: `city-sim-core`는 Bevy 비의존, `RenderSnapshot::from_world`가 sim 상태를 plain data로 떨어뜨리고(`render_snapshot.rs`), `bevy-city-viewer`의 `sync_snapshot`이 이를 entity/`Transform`/`Sprite`/`Mesh2d`로 변환한다(`bevy-city-viewer/src/main.rs:373`).
- 이 sim↔render 분리는 업계 표준인 "simulation produces state, renderer consumes snapshots" 패턴과 정확히 일치한다. 즉 우리 경계는 이미 옳고, 부족한 건 (1) 동기화 효율 (2) 보간 (3) 표현 차원 확장이다.
- 현재 약점(이미 문서화됨): `sync_snapshot`은 매 프레임 `seen: HashSet<SceneObjectId>` 기반으로 roads/places/persons 전체를 순회·생성·갱신하고 없어진 dynamic entity를 despawn한다. snapshot이 작을 때는 충분하나, 도시 규모가 커지면 O(전체 object) 순회가 프레임 비용을 지배한다.
- 현재 road는 rotated `Sprite`(차도/중앙선) + `Mesh2d(Circle)`(join/cap/signal) 조합, 사람/차량 marker도 sprite/circle 조합. 이들은 같은 material/mesh를 공유하므로 Bevy의 automatic batching 대상이지만, z-ordering과 material handle 분산 방식에 따라 batch가 깨질 수 있다(아래 batching 절).
- cursor-중심 zoom은 현재 `screen_offset_to_world` 직접 계산(no rotation, full window viewport 가정)이며, 향후 `Camera::viewport_to_world_2d`로 교체 예정 — 이 함수는 현재 0.18에서 표준 picking API다.
- 장기 방향: 같은 `RenderSnapshot` 경계를 유지하며 2D → 2.5D → 3D. snapshot이 좌표/종류/상태만 담는 plain data이므로, 표현 차원 변경은 viewer 쪽 변환 규칙만 바꾸면 된다는 점이 핵심 레버리지다.

## 핵심 개념

- **sim↔render 디커플링**: simulation은 고정 timestep으로 상태를 "생산"하고, renderer는 가변 framerate로 상태를 "소비"한다. 둘의 rate를 분리해야 60Hz/144Hz/가변 framerate에서도 sim이 일정 속도로 돈다. 우리 `RenderSnapshot`이 바로 이 소비 단위다.
- **double/triple buffering + snapshot diff**: 이전 snapshot과 현재 snapshot 두 벌을 들고 있으면 (1) interpolation, (2) 변경분만 적용하는 diff가 가능하다. 그래픽스의 front/back buffer swap과 같은 아이디어를 sim 상태에 적용한 것.
- **interpolation (alpha blending)**: 고정 timestep에서 남는 accumulator 시간 때문에 생기는 stutter를, 이전·현재 상태를 `alpha = accumulator / dt`로 선형 보간해 메운다. 핵심식: `state = current * alpha + previous * (1 - alpha)`. 차량/사람 위치처럼 연속 좌표에 특히 유효.
- **dirty region / incremental scene update**: 매 프레임 전체를 다시 만들지 않고, "바뀐 것"만 생성/갱신/삭제한다. 우리 `seen` HashSet은 이미 diff의 원시 형태지만, "snapshot을 매번 전부 순회"하는 비용이 남아 있다. 변경 set을 sim 쪽에서 알려주면 순회 자체를 없앨 수 있다(검증 필요: core가 dirty id를 내보내는 API 추가).
- **공간 분할(spatial partition)**: quadtree(2D) / grid / chunk로 world를 나눠, object를 영역 단위로 묶는다. dense한 도심은 잘게, 빈 곳은 크게 나눠지는 quadtree가 분포 적응적. 목적은 "지금 화면에 안 보이는 영역 전체를 한 번에 제외".
- **visibility culling**: frustum/viewport 밖 object는 draw call을 안 낸다. Bevy는 `Visibility`(유저 의도) + computed visibility(culling 결과)를 분리하고, frustum culling을 parallel query로 돌린다(1000+ entity에서 코어 수에 비례해 빨라짐). `NoFrustumCulling`으로 opt-out 가능.
- **sprite batching / GPU instancing**: 같은 pipeline/material/mesh를 공유하는 sprite를 한 draw call로 묶는다. Bevy는 0.12부터 automatic batching & instancing을 제공(GPU-driven 방향). draw call 수를 줄여 대량 2D entity를 감당.
- **LOD (level of detail)**: zoom-out 시 디테일을 줄인다. 2D에선 멀리/축소된 chunk를 단순화하거나(개별 건물 → 단색 block), 작은 marker를 생략. Bevy 표준 LOD 시스템은 약함 — 보통 `RenderLayers`/visibility/거리 기반 직접 구현(검증 필요).
- **2.5D 기법**: isometric/dimetric projection(보통 2:1 픽셀비), sprite stacking, billboard(카메라를 향하는 평면 sprite), depth sorting(painter's algorithm, `mapX + mapY` 류 키로 back-to-front). 진짜 3D 없이 입체감을 낸다.
- **pixel-perfect 2D camera**: texture filtering을 `Nearest`로, scaling을 정수배(`ScalingMode`)로 맞춰 픽셀 뭉개짐을 막는다. art 스타일이 픽셀아트일 때만 강하게 필요.
- **picking / input routing**: `Camera::viewport_to_world_2d(global_transform, cursor)`로 cursor를 world 좌표로 변환. zoom-to-cursor, 건물 배치, 선택 모두 이 한 함수로 견고해진다.

## 주요 기법 / 알고리즘 / 패턴

- **고정 timestep + accumulator + interpolation**
  - sim: `while accumulator >= dt { step(); accumulator -= dt; }`, render: `alpha = accumulator / dt`로 prev↔cur 보간.
  - 우리 적용: 두 RenderSnapshot(prev/cur)을 들고 viewer가 `lerp(prev.pos, cur.pos, alpha)`. 현재 차량 progress가 viewer-only loop animation이므로, core가 prev/cur snapshot을 내주면 animation을 sim 상태에 정직하게 묶을 수 있다.
- **incremental diff sync**
  - 이상적: core가 tick마다 `added / changed / removed` id set을 산출 → viewer는 그 set만 처리. 전체 순회 제거.
  - 중간 단계: snapshot에 generation/version을 붙여 바뀐 object만 갱신(per-object dirty flag).
- **spatial partition + chunk visibility**
  - world를 고정 크기 chunk(또는 quadtree)로 나눠 object를 chunk에 배정. 카메라 viewport와 겹치는 chunk만 entity로 spawn(streaming), 나머지는 despawn하거나 visibility off.
  - tiled/city 맵에선 grid chunk가 단순·예측가능. 분포가 매우 불균등하면 quadtree.
- **frustum/viewport culling (Bevy 내장)**
  - mesh/sprite에 bounding volume → frustum 교차 안 하면 draw call 생략. Bevy가 이미 자동 수행. 우리는 entity 수 자체를 chunk streaming으로 줄여 cull 비용도 낮추는 게 더 효과적.
- **automatic batching 친화 설계**
  - 같은 material handle 재사용(우리 `RoadRenderAssets`가 이미 circle mesh/material handle 공유 — 좋은 방향).
  - Transparent2d phase는 z-depth back-to-front 정렬 때문에 batch가 깨질 수 있음. 가능하면 opaque/alpha-mask phase로(불투명 sprite) 두고, z를 텍스처/머티리얼 단위로 grouping해 batch coherence 유지.
- **2.5D depth sort**
  - isometric에서 그릴 순서 = `mapX + mapY` 합(또는 isoY) 기준 정렬. Bevy 2D에선 sprite의 z(translation.z 또는 layer)에 이 정렬키를 매핑하면 painter's algorithm이 자동 적용된다.
- **2D→3D 마이그레이션 시나리오**
  - snapshot은 그대로(좌표·종류·상태). viewer만 `Camera2d`→`Camera3d`, `Sprite`→`Mesh3d`+`StandardMaterial`로 변환 규칙 교체. 2.5D는 그 중간 단계(2D 카메라 + isometric 변환 + depth sort).
- **picking 통합**
  - `viewport_to_world_2d`로 cursor→world 통일. custom viewport(minimap/multi-camera) 시 cursor에서 `logical_viewport_rect().min`을 빼는 보정 필요(알려진 함정).

## 대표 원천

- Fix Your Timestep! (Gaffer On Games) — 고정 timestep + accumulator + prev/cur 상태 alpha 보간의 정전적 레퍼런스 — https://gafferongames.com/post/fix_your_timestep/
- Spatial Partition (Game Programming Patterns) — grid/quadtree로 영역 단위 reject의 패턴 정의 — https://gameprogrammingpatterns.com/spatial-partition.html
- Bevy 2D Rendering and Sprites (DeepWiki) — 2D 파이프라인의 extract/prepare/queue, Opaque2d/AlphaMask2d/Transparent2d phase와 binning vs sorting, batch가 깨지는 조건 — https://deepwiki.com/bevyengine/bevy/5.9-2d-rendering-and-sprites
- Bevy 0.12 release notes — Automatic Batching and Instancing 도입, GPU-driven 렌더 방향 — https://bevy.org/news/bevy-0-12/
- Bevy Frustum Culling PR #2861 / Parallel Frustum Culling PR #4489 — `Visibility` vs computed visibility 분리, parallel cull이 1000+ entity에서 코어 비례 가속 — https://github.com/bevyengine/bevy/pull/2861 , https://github.com/bevyengine/bevy/pull/4489
- Bevy 공식 예제: 2D Viewport To World — `Camera::viewport_to_world_2d(camera_transform, cursor)` 현행 사용법(0.18 계열) — https://bevy.org/examples/2d-rendering/2d-viewport-to-world/
- Bevy `viewport_to_world_2d` viewport 위치 함정 Issue #16200 — custom viewport에서 `logical_viewport_rect().min` 보정 필요 — https://github.com/bevyengine/bevy/issues/16200
- Isometric video game graphics (Wikipedia) — 대부분 진짜 isometric이 아니라 dimetric/2:1, 병렬투영의 장점(크기 불변) — https://en.wikipedia.org/wiki/Isometric_video_game_graphics
- 2.5D (Wikipedia) — sprite stacking/billboard/parallax 등 2.5D 기법 개관 — https://en.wikipedia.org/wiki/2.5D
- Isometric depth sorting 토론 (mazebert / shaunlebron IsometricBlocks) — painter's algorithm과 `mapX+mapY` 정렬키 — https://shaunlebron.github.io/IsometricBlocks/
- Bevy Cheat Book: 2D Camera Setup — `ScalingMode`(FixedVertical/AutoMax), pixel-perfect는 `Nearest` filtering — https://bevy-cheatbook.github.io/2d/camera.html
- Bevy Cheat Book: Convert cursor to world (cursor2world) — picking 기본 패턴(버전 주의: 페이지가 0.13 기준, 0.18은 위 공식 예제 참조) — https://bevy-cheatbook.github.io/cookbook/cursor2world.html
- Accelerating Urban Scenes Visualization Using a Quadtree Decomposition of Urban Blocks — 도시 블록을 quadtree로 분해해 view culling 가속하는 사례(BqR-Tree) — https://www.academia.edu/22638892/Accelerating_Urban_Scenes_Visualization_Using_a_Quadtree_Decomposition_of_Urban_Blocks

## 우리 코드에 주는 시사점

1. 전체 순회 sync는 두 축으로 줄인다. (a) **공간**: chunk/quadtree로 viewport 겹치는 영역만 entity 유지(streaming spawn/despawn), (b) **시간**: core가 tick별 `added/changed/removed` id set 또는 per-object version을 내보내 `sync_snapshot`이 변경분만 만지게 한다. 현재 `seen: HashSet` 패턴은 이 diff의 자연스러운 진화 출발점.
2. RenderSnapshot에 **prev/cur 두 벌 + tick 간격 + alpha** 개념을 도입하면, 현재 viewer-only인 차량 loop animation을 sim 상태 보간으로 대체할 수 있다. core에 `Vehicle`/`Trip`/`RouteProgress`가 생기기 전에도, 위치만 prev/cur 보간하면 부드러워진다.
3. batching을 깨지 않게: 같은 종류 marker는 material/mesh handle을 계속 공유(`RoadRenderAssets` 방향 유지)하고, z 배치를 종류 단위로 묶어 Transparent2d 정렬로 batch가 파편화되는 걸 줄인다. 가능하면 불투명 sprite로 두어 opaque/alpha-mask phase의 binning 이점을 본다.
4. cursor-to-world 직접 계산(`screen_offset_to_world`)을 `Camera::viewport_to_world_2d`로 교체하면, zoom-to-cursor·건물 배치·선택·minimap·multi-camera가 한 경로로 통일된다. custom viewport 도입 시 `logical_viewport_rect().min` 보정을 잊지 말 것.
5. 2.5D는 큰 재작성 없이 갈 수 있다. snapshot은 그대로 두고 viewer 변환만 isometric 좌표 변환 + `mapX+mapY` 기반 z(depth) 정렬로 바꾼다. 이 단계에서 painter's algorithm을 Bevy z-ordering에 매핑하는 규칙을 한 번 정의해 두면 3D 전환 시에도 정렬 개념이 재사용된다.
6. 3D 전환 시에도 `RenderSnapshot` 경계는 불변이라는 게 설계 핵심 강점이다. viewer 쪽 `Sprite`→`Mesh3d`+`StandardMaterial`, `Camera2d`→`Camera3d` 교체만으로 sim 코드 변경 없이 차원 확장이 가능하도록 snapshot이 표현 중립적(좌표·종류·상태만)이어야 한다 — 현재 설계가 이 조건을 대체로 만족하는지 점검 가치 있음.

## 미해결 · 검증 필요

- core가 dirty/변경 id set을 산출해 viewer에 전달하는 API의 존재/설계 여부 — 현재는 매 프레임 full snapshot만 있는 것으로 보임. diff 채널 추가 필요(검증 필요).
- Bevy 0.18에서 2D LOD/거리기반 detail 감축의 표준 메커니즘 — 내장 LOD는 약하고 보통 직접 구현으로 보임. 우리 chunk 단위 단순화(building→block) 정책 설계 필요(검증 필요).
- Bevy 0.18 정확한 API 명칭/시그니처(`OrthographicProjection`이 `Projection` enum 안인지, `viewport_to_world_2d` 반환형이 `Result`인지) — 버전 간 변동 큼. 공식 0.18 docs/migration guide로 핀 고정 필요(검증 필요).
- 우리 marker 구성(shadow/body/head 등 entity 다수)이 automatic batching에서 실제로 몇 draw call로 떨어지는지 — 측정 안 됨. `RenderDiagnosticsPlugin`/sprite 수 대비 draw call 프로파일 필요(검증 필요).
- chunk streaming과 interpolation의 상호작용 — chunk 경계를 넘는 entity의 spawn/despawn 시 보간 prev 상태 부재로 튐 발생 가능. 경계 처리 정책 미정(검증 필요).
- quadtree vs uniform grid chunk 중 우리 도시 규모/분포에 맞는 선택 — 결정 근거 미확보. 초기엔 uniform grid가 단순·예측가능하다는 가설(검증 필요).
