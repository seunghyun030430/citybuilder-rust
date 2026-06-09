status: reference
scope: research
last_reviewed: 2026-06-09
cluster: C

# ECS 패턴 & Bevy 심화

## 한 줄 요약

Bevy는 archetype(Table) 저장을 기본으로 하는 data-oriented ECS이며, 시스템의 데이터 접근 시그니처를 분석해 충돌이 없는 시스템을 자동 병렬 실행한다. 우리 viewer처럼 "시뮬레이션 도메인 상태는 ECS 밖(Resource)에 두고 ECS는 presentation/input/UI만 관리"하는 설계는 ECS 원칙 위반이 아니라 합리적 경계 선택이다. (사실/일반 개념 + Bevy 0.18 기준 버전 사실 혼재 — 아래에서 구분 표시)

## 우리 프로젝트와의 접점

- **현재 viewer 시스템 구성** (`bevy-city-viewer/src/main.rs`): `Startup`에 `setup`(Camera2d, 배경, font, `RoadRenderAssets` 구성), `Update`에 `ui::keyboard_shortcuts`, `ui::menu_button_interactions`, `camera_mouse_pan`, `camera_mouse_zoom`, `advance_simulation`, `sync_snapshot`, `ui::rebuild_ui`, `ui::update_live_status_text`가 튜플로 등록되어 있다.
- **Resource/Component 경계 원칙**: 시뮬레이션 도메인 상태(`SimulationEngine`, `World`)는 `SimulationState`라는 **Resource** 안에 통째로 들어가 있고, Bevy `Component`로 분해되지 않는다. ECS가 관리하는 것은 presentation cache(`PresentationEntities`), 입력/카메라 상태(`CameraControlState`), UI 상태(`UiState`)뿐이다. 이는 "core(city-sim-core)는 Bevy 의존이 없다 + 결정론적 tick"이라는 프로젝트 원칙과 정합적이다 (의견: 이 경계는 잘 잡혀 있다).
- **presentation cache 패턴**: `PresentationEntities { by_scene_id: HashMap<SceneObjectId, Entity> }`가 안정적 도메인 키(`SceneObjectId`)를 Bevy `Entity`로 매핑한다. `sync_snapshot`은 매 프레임 `RenderSnapshot`을 받아 (a) 존재하는 엔티티는 `Transform`/`Sprite.color` 갱신, (b) 없으면 `commands.spawn`, (c) 이번 프레임에 `seen` 집합에 없는 엔티티는 `despawn`한다. 이것은 immediate-mode UI의 reconciliation을 retained-mode ECS 위에 직접 구현한 형태다.
- **입력 API**: `MessageReader<MouseMotion>`, `MessageReader<MouseWheel>`, `Res<ButtonInput<MouseButton>>`를 사용 — Bevy 0.17의 Event→Message 분리 이후 입력 버퍼는 "message"로 읽는 것이 맞다 (아래 0.18 버전 사실 참조).
- **향후 확장**: stateful UI(메뉴/일시정지/플레이 전환)와 picking(엔티티 선택)으로 가면 Bevy `States`/`SubStates`, run conditions, observer(`Event`/`Trigger`) 도입을 검토할 지점이 생긴다. 현재 viewer는 화면 전환을 `UiState.screen`(`UiScreen::Playing | PauseMenu`) 필드 + `matches!` 가드로 수동 처리하고 있어, `in_state` run condition으로 대체 가능한 후보다.

## 핵심 개념

### Data-oriented design & ECS

- ECS는 Entity(ID) + Component(plain data) + System(로직)으로 데이터와 로직을 분리한다. component를 메모리상 인접하게 배치(SoA-ish)해 cache locality와 일괄 순회 성능을 노린다 (일반 개념).
- Bevy의 핵심 선택: component는 "그냥 Rust 타입"이며, system은 "그냥 Rust 함수"다. system 파라미터 타입이 곧 데이터 접근 명세가 된다.

### ECS 스토리지: archetype(Table) vs sparse-set

- **Archetype**: 정확히 동일한 component 집합을 가진 엔티티들의 그룹. `(Transform, Sprite)`와 `(Transform, Sprite, Material)`은 서로 다른 archetype.
- **Table storage (Bevy 기본)**: dense column 배치로 **순회(iteration) 빠름**. 단, 엔티티에 component를 추가/제거하면 다른 table로 데이터 전체를 복사해 이동해야 하므로 **add/remove 느림**. 여러 archetype이 같은 table을 공유할 수 있다(sparse component만 다른 경우).
- **SparseSet storage**: entity→index sparse 매핑. **add/remove 빠름**, 대신 **순회 느림**. 결정적 장점은 table 메모리 레이아웃을 건드리지 않아 **archetype fragmentation을 유발하지 않는다**는 것 — 자주 토글되는 marker나 소수 엔티티에만 붙는 "임시 효과" component에 적합.
- API: `#[derive(Component)] #[component(storage = "SparseSet")] struct Foo;` (기본은 Table). 권장: 추측하지 말고 벤치마크 후 결정.
- 참고: Bevy 측에서 "sparse-set 저장을 아예 제거할지" 논의가 있었다(Discussion #19164) — 즉 sparse-set은 niche 최적화이며 대부분의 component는 Table이 정답 (검증 필요: 제거 여부 결론은 미확정).

### System scheduling / 자동 병렬화 / 데이터 접근 충돌

- 스케줄러는 각 system의 파라미터 시그니처에서 어떤 데이터에 어떤 접근(`&` 공유 / `&mut` 배타)을 하는지 추론하고, **서로 충돌하지 않는(같은 데이터를 동시에 mutable 접근하지 않는) system을 자동으로 여러 스레드에 병렬 배치**한다.
- **Ambiguity**: 같은 데이터를 충돌적으로 만지는데 둘 사이 순서 제약이 없으면 실행 순서가 비결정적 → 버그 원인. 명시적 순서가 필요하면 `.before()` / `.after()` / `.chain()`으로 제약을 건다.
- **System set**: system들을 묶어 공통 순서·run condition·label을 부여하는 단위(`SystemSet`). 세분화된(granular) system은 병렬성과 가독성에 유리.

### Run conditions & States / SubStates / ComputedStates

- **Run condition**: system이 실행될지를 매 프레임 평가하는 boolean. 대표 `in_state::<S>(x)`, `state_changed::<S>`, 임의 closure. `.run_if(cond)`로 부착.
- **States** (`States` 트레잇): `NextState<S>` resource를 세팅해야만 바뀌는 기본 상태. 전이 시 `OnExit(old)` → `OnTransition { from, to }` → `OnEnter(new)` 스케줄이 순서대로 실행.
- **SubStates**: 부모 상태가 특정 값일 때만 존재하는 자식 상태. 부모가 조건을 벗어나면 World에서 제거됨.
- **ComputedStates**: 다른 상태에서 순수 함수로 파생되는 읽기 전용 상태(예: 여러 메뉴 종류를 묶은 `InAMenu`).

### Change detection: `Changed<T>` / `Added<T>` / `DetectChanges`

- Bevy는 component/resource마다 added/changed **tick**(타임스탬프)을 기록한다. system은 "내가 마지막으로 돈 이후 변경"만 본다.
- 쿼리 필터: `Added<T>`(해당 component가 새로 추가된 엔티티), `Changed<T>`(추가됐거나 mutable dereference된 엔티티).
- `DetectChanges` 트레잇: `is_added()`, `is_changed()`, `last_changed()`, `added()` 제공(`Res`/`ResMut` 등). `ResMut`/`Mut<T>`를 `&mut`로 deref하면 실제 값이 안 바뀌어도 changed로 마킹됨(주의). 정확 비교 후에만 마킹하려면 `set_if_neq`(from `DetectChangesMut`).
- events와 달리 run condition/state로 가끔만 도는 system도 변경을 놓치지 않는다.

### Resource vs Component vs Event(Message) 경계

- **Component**: 엔티티에 붙는 데이터. "여러 개 있을 수 있다 / ECS 쿼리·system으로 다루고 싶다"면 component.
- **Resource**: 타입당 전역 단일 인스턴스. 설정/전역 상태/외부(non-Bevy) 핸들 보관에 적합. 타입당 1개 제약 — 여러 개 필요하면 component로 가야 함(대표 anti-pattern: "여러 개여야 할 것을 resource로").
- **Event vs Message (Bevy 0.17+ 분리, 아래 버전 사실 참조)**: "buffered, write→read"는 **Message**(`MessageWriter`/`MessageReader`/`Messages<M>`). "triggered & observed"는 **Event**(observer + `Trigger`). 한 타입이 둘 다 derive할 수도 있음.

### Plugin 구조

- `Plugin` 트레잇의 `build(&self, app: &mut App)`에서 system/resource/event 등록. 가장 단순한 형태는 `&mut App`을 받는 함수 플러그인.
- 관련 plugin 묶음은 `PluginGroup` + `PluginGroupBuilder`로 그룹화(`DefaultPlugins`가 대표). 상태별/서브시스템별로 plugin을 쪼개 모듈화하는 것이 권장.

### 대표 ECS anti-patterns

- 여러 개여야 하는 데이터를 Resource 하나로 표현.
- ambiguity 방치(순서 의존 로직에 순서 제약 미부여).
- 불필요하게 모든 것을 SparseSet으로(또는 반대로 빈번 토글 marker를 Table로).
- `ResMut`/`Mut` 무의미 deref로 change detection 오탐 유발.
- 거대한 god-system(병렬성·가독성 저하) — granular system으로 분리 권장.

## 주요 기법 / 알고리즘 / 패턴

- **자동 병렬 스케줄링**: 접근 충돌 그래프 기반으로 비충돌 system 병렬 실행, 충돌 또는 명시 순서는 직렬화.
- **Reconciliation(presentation cache)**: 외부 도메인 상태 스냅샷을 안정 키 → `Entity` 매핑으로 spawn/update/despawn diff. (우리 `sync_snapshot`가 이 패턴.)
- **State machine 기반 시스템 게이팅**: `States` + `in_state` run condition + `OnEnter`/`OnExit` 스케줄로 화면/모드 전환을 선언적으로.
- **Change-detection 기반 반응형 시스템**: `Changed<T>`/`Added<T>` 쿼리 또는 `is_changed()`로 "바뀐 것만" 처리해 불필요 작업 절감.
- **Observer/Event 패턴**: 즉시 반응이 필요한 1회성 사건(picking 클릭, 엔티티 spawn 훅 등)은 buffered Message가 아니라 observer(`Event` + `Trigger`)로.
- **SparseSet 선택 기준**: 빈번 add/remove 또는 소수 엔티티 marker → SparseSet, 그 외 → Table(기본). 벤치마크 우선.

## 대표 원천

- Bevy 0.18 release notes — 0.18 신규 기능/변경 개요 — https://bevy.org/news/bevy-0-18/
- Migration Guide: 0.17 to 0.18 — immutable EntityEvent(`SetEntityEventTarget` 분리), same-state 전이 시에도 transition 발생(`set_if_neq`로 회피), change_detection 모듈로 `Tick`/`ComponentTicks` 등 이동, 입력 소스 feature-gate(`mouse`/`keyboard`/…) — https://bevy.org/learn/migration-guides/0-17-to-0-18/
- Migration Guide: 0.16 to 0.17 — Event 재구조화: `EventReader/Writer`→`MessageReader/Writer`, `Events<E>`→`Messages<M>`, "buffered=Message / observed=Event" 분리 — https://bevy.org/learn/migration-guides/0-16-to-0-17/
- Event Rearchitecture PR #20731 (cart) — Event/Message 분리 설계 의도 원문 — https://github.com/bevyengine/bevy/pull/20731
- Unofficial Bevy Cheat Book: Component Storage (Table/Sparse-Set) — 저장 방식 트레이드오프와 `#[component(storage = "SparseSet")]` — https://bevy-cheatbook.github.io/patterns/component-storage.html
- Unofficial Bevy Cheat Book: Change Detection — `Changed<T>`/`Added<T>`/`DetectChanges` 실전 — https://bevy-cheatbook.github.io/programming/change-detection.html
- Unofficial Bevy Cheat Book: System Order of Execution — ambiguity·명시 순서·자동 병렬화 — https://bevy-cheatbook.github.io/programming/system-order.html
- Unofficial Bevy Cheat Book: States — States/SubStates/ComputedStates와 전이 스케줄 — https://bevy-cheatbook.github.io/programming/states.html
- Unofficial Bevy Cheat Book: Plugins — Plugin/PluginGroup 구조 — https://bevy-cheatbook.github.io/programming/plugins.html
- docs.rs `bevy::state` — States/SubStates/ComputedStates, `in_state`/`OnEnter`/`OnExit` API — https://docs.rs/bevy/latest/bevy/state/index.html
- docs.rs `DetectChanges` 트레잇 — `is_added`/`is_changed`/`last_changed` 시그니처 — https://docs.rs/bevy/latest/bevy/prelude/trait.DetectChanges.html
- DeepWiki: Archetypes and Storage — Table/SparseSet 내부 구조 해설(비공식, 코드 기반) — https://deepwiki.com/bevyengine/bevy/2.7-archetypes-and-storage

## 우리 코드에 주는 시사점

1. **현재 Resource 경계는 유지가 정답**: `SimulationState`(도메인) vs `PresentationEntities`/`CameraControlState`/`UiState`(presentation)의 분리는 core의 Bevy-무의존·결정론 원칙과 맞다. 도메인 데이터를 component로 흩뿌리면 결정론 tick과 충돌하기 쉬움 (의견).
2. **화면 전환을 `States`로 승격 검토**: 지금은 `UiState.screen` + `matches!(..., Playing | PauseMenu)` 가드를 여러 system이 중복 보유한다(`camera_mouse_pan`/`camera_mouse_zoom`/`advance_simulation`). `UiScreen`을 `States`로 만들고 `.run_if(in_state(UiScreen::Playing))` 등으로 바꾸면 가드 중복 제거 + 선언적 게이팅이 가능 (검증 필요: 마우스 가드가 Playing/PauseMenu 두 상태를 함께 허용하므로 `ComputedState`나 `in_state(a).or(in_state(b))` 조합 필요).
3. **`Update` 튜플 순서 ambiguity 점검**: `advance_simulation`(write `SimulationState`) → `sync_snapshot`(read `SimulationState`)는 같은 resource를 읽고/쓰므로 자동 직렬화되지만 순서가 보장되진 않는다. snapshot이 항상 최신 tick을 반영하려면 `advance_simulation.before(sync_snapshot)` 또는 `(advance_simulation, sync_snapshot).chain()`을 명시하는 게 안전 (검증 필요: 한 프레임 지연 허용 여부에 따라 무해할 수도 있음).
4. **picking/stateful UI는 observer(Event) 후보**: 향후 엔티티 선택·클릭은 매 프레임 폴링보다 observer(`Event`+`Trigger`)가 자연스럽다. 단 0.18에서 EntityEvent가 immutable로 바뀐 점을 설계 시 반영.
5. **`sync_snapshot`의 매 프레임 full-diff 비용**: 모든 `RenderSnapshot` 요소를 매 프레임 spawn/update/despawn 검사한다. 도시 규모가 커지면 (a) 변경분만 diff하는 dirty-tracking, (b) 도로/지형처럼 정적인 것은 별도 처리(이미 `mark_static_background_seen`로 일부 분리됨)로 최적화 여지. ECS change detection은 여기선 도메인 상태가 ECS 밖이라 직접 적용 불가 — 도메인 측 dirty flag가 필요 (의견).
6. **storage 튜닝은 아직 불필요**: presentation 엔티티는 spawn 후 주로 update만 되므로 Table 기본이 적합. picking marker처럼 빈번 토글 component가 생기면 그때 SparseSet 검토.

## 미해결 · 검증 필요

- **MouseMotion/MouseWheel의 정확한 trait**: 0.17+에서 `MessageReader`로 읽는 것은 확인됨(우리 코드도 그렇게 사용 중). 다만 해당 타입이 `Message`만 구현하는지 `Event`도 겸하는지는 공식 docs로 미확정 → docs.rs `bevy::input::mouse`로 최종 확인 권장 (검증 필요).
- **0.18에서 입력 feature-gate 영향**: 0.18은 `bevy_input` 소스를 feature(`mouse` 등)로 분리. `bevy = "0.18.1"` 기본 feature에 mouse가 포함되는지(=현재 viewer가 추가 feature 없이 동작하는 이유) 확인 필요 (검증 필요).
- **SparseSet 저장 제거 논의 결론**: Discussion #19164의 최종 방향(유지/제거/대체)은 미확정.
- **same-state 전이 동작 변경의 실무 영향**: 0.18에서 같은 상태로 set해도 `OnEnter`/`OnExit`가 다시 도는 변경이 우리가 States를 도입할 경우 의도치 않은 재실행을 유발할 수 있음 → 도입 시 `set_if_neq` 필요 여부 검토.
- **자동 병렬화 실효 이득**: viewer system 수가 적고 대부분 `SimulationState`/`UiState`를 공유 접근하므로 실제 병렬화 이득은 제한적일 가능성 (검증 필요: 프로파일 전 단정 금지).
