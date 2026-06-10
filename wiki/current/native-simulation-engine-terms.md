# Native Simulation Engine Terms

status: current
scope: runtime
last_reviewed: 2026-06-08

3D 기반 네이티브 시뮬레이션 코어의 최소 개념 모델이다.

핵심 원칙:

> 물리 상태는 ECS식 시스템이 일괄 갱신하고, actor 상호작용은 class inbox에 들어간 패킷을 한 cycle씩 처리한다.

## Core Flow

```mermaid
flowchart TD
  SimulationRuntime["SimulationRuntime<br/>owns world + runtimes"]
  World["World<br/>persistent source of truth"]
  PacketRuntime["PacketRuntime<br/>one-cycle packet processor"]
  Physics["PhysicsSystem<br/>ECS batch update"]
  Trace["Trace<br/>observable record"]
  Entity["Entity<br/>stable id"]
  Body["Body<br/>physical state"]
  Renderable["Renderable<br/>visual data"]
  Network["Network<br/>graph data"]
  Actor["Actor<br/>addressable state"]
  ActorClass["ActorClass<br/>actor type runtime"]
  ActorStore["ActorStore<br/>actor instances"]
  Handler["Handler<br/>packet behavior"]
  Packet["Packet<br/>transport envelope"]
  PacketQueue["PacketQueue<br/>due time + barrier"]
  ClassInboxes["ClassInboxMap<br/>class -> queued packets"]
  Dispatch["Dispatch<br/>target -> class/system"]
  Commit["CommitSystem<br/>validate actions"]
  Command["Command<br/>approved execution"]
  ChangeEvent["ChangeEvent<br/>world delta"]
  SubscriptionRegistry["SubscriptionRegistry<br/>topic -> subscribers"]

  SimulationRuntime --> World
  SimulationRuntime --> PacketRuntime
  SimulationRuntime --> Physics
  SimulationRuntime --> Trace
  World --> Entity
  World --> ActorClass
  Entity --> Body
  Entity --> Renderable
  Entity --> Network
  Entity --> Actor
  Actor --> ActorClass
  ActorClass --> ActorStore
  ActorClass --> Handler
  PacketRuntime --> PacketQueue
  PacketRuntime --> ClassInboxes
  PacketQueue --> PacketRuntime --> Dispatch
  Dispatch --> ClassInboxes
  Dispatch --> Commit
  ClassInboxes --> Handler
  ActorStore --> Handler
  Handler --> Packet --> PacketQueue
  Commit --> Command --> Physics
  World --> Physics --> Body
  Physics --> World
  Physics --> ChangeEvent --> SubscriptionRegistry --> PacketQueue
  PacketRuntime --> Trace
  Commit --> Trace
  Physics --> Trace
```

## Terms

| Term | Meaning |
| --- | --- |
| `SimulationRuntime` | `World`, `PacketRuntime`, 물리/서비스 시스템, `Trace`를 묶고 tick 순서를 진행하는 최상위 실행 환경이다. |
| `Entity` | 세계 안의 안정적인 식별자. 사람, 차량, 건물, 앱, 서비스, 도로 조각을 가리킨다. |
| `Body` | 물리 상태. 위치, 회전, 속도, 가속도, 이동 제약을 가진다. |
| `Renderable` | 렌더러가 그릴 수 있는 표현 데이터. 메시, 머티리얼, 레벨 오브 디테일, 표시 상태를 가진다. |
| `Actor` | 주소를 가지고 패킷을 받을 수 있는 상태 단위. 시민, 네비게이션 앱, 시장 앱, 건물도 actor가 될 수 있다. |
| `ActorClass` | 같은 actor 타입의 등록 정보. `ActorStore`와 `Handler`를 가진다. 큐는 직접 소유하지 않는다. |
| `Inbox` | actor별 큐가 아니라 actor class별 큐다. `PacketRuntime`이 소유하고, 패킷 안의 target id로 실제 actor instance를 찾는다. |
| `ActorStore` | 같은 actor class의 실제 actor state들을 저장한다. |
| `Handler` | 패킷과 actor state를 읽고 actor state를 갱신하거나 새 패킷을 만든다. `Body`는 직접 바꾸지 않는다. |
| `Packet` | actor와 system 사이를 오가는 운송 봉투. payload, source, target, created_at, deliver_at, priority를 가진다. |
| `PacketQueue` | 아직 처리되지 않은 패킷을 보관한다. 새로 생성된 패킷은 다음 cycle/tick까지 여기에 남는다. |
| `PacketRuntime` | `PacketQueue`와 class별 inbox를 소유한다. due 패킷을 actor class나 system으로 dispatch하고, class inbox의 현재분만 한 번 drain하는 실행기다. |
| `ActionRequest` | `Packet` payload 중 하나. actor가 세계 변경을 요청하지만 아직 승인되지 않은 상태다. |
| `Command` | `CommitSystem`이 검증한 실행 입력. 물리나 서비스 시스템이 실제로 적용할 수 있다. |
| `World` | 영속 원천 상태(source of truth). 엔티티, 컴포넌트, actor class/store, 인덱스, 시간 상태를 가진다. |
| `Network` | 도로, 보행망, 전력망, 상하수도처럼 여러 entity의 연결 관계를 담는 그래프/인덱스다. |
| `System` | 같은 종류의 데이터를 일괄 처리하는 실행 계층. 물리, 배송, 검증, 서비스 처리가 여기에 속한다. |
| `ChangeEvent` | 시스템이 세계를 바꾼 뒤 발행하는 작은 변화 기록. 전체 복사가 아니라 주제와 바뀐 id만 가진다. |
| `SubscriptionRegistry` | 주제별 구독자를 관리하고 `ChangeEvent`를 패킷으로 바꿔 구독자에게 보낸다. |
| `Application` | actor의 한 종류. 세계 변화를 구독하고 지도, 네비게이션, 시장, 배달앱 같은 가공 정보를 다시 패킷으로 보낸다. |
| `Brain` | 시민 actor 내부의 판단 상태. 욕구, 의도(`Intent`), 개인 기억을 가진다. |
| `Intent` | 시민이 왜 행동하려는지 나타내는 지속 상태. 직접 실행 명령이 아니다. |
| `Trace` | 패킷 흐름, 큐, 시스템 처리, 상태 변화를 사람이 볼 수 있게 기록한 자료다. |

## Entity Shapes

`Object`라는 별도 핵심 타입을 두지 않는다. 도시 안의 사물, 앱, 도로, 시민은 모두 `Entity`이고, 필요한 성질을 조합한다.

| Example | Shape |
| --- | --- |
| 조형물 | `Entity + Body + Renderable` |
| 나무 | `Entity + Body + Renderable` |
| 시민 | `Entity + Body + Renderable + Actor` |
| 건물 | `Entity + Body + Renderable + Actor` |
| 네비게이션 앱 | `Entity + Actor` |
| 시장 앱 | `Entity + Actor` |
| 도로 구간 | `Entity + Body + Renderable + NetworkEdge` |
| 전력망 노드 | `Entity + Body + Renderable + NetworkNode` |

## Tick Order

```mermaid
sequenceDiagram
  participant Tick as Tick
  participant Queue as PacketQueue
  participant Runtime as PacketRuntime
  participant Class as ActorClass
  participant Commit as CommitSystem
  participant Physics as PhysicsSystem
  participant Sub as SubscriptionRegistry
  participant Trace as Trace

  Tick->>Queue: drain due packets once
  Queue->>Runtime: fixed due packet batch
  Runtime->>Class: dispatch actor packets into class inbox
  Runtime->>Commit: dispatch action packets due now
  Runtime->>Class: drain each class inbox once
  Class->>Queue: enqueue handler-emitted packets for later
  Commit->>Physics: emit commands
  Tick->>Physics: batch update bodies
  Physics->>Sub: publish change events
  Sub->>Queue: enqueue subscriber packets for later
  Tick->>Trace: record queues and summaries
```

## Rules

- `PacketRuntime`은 tick마다 한 cycle만 돈다.
- `World`는 영속 상태를 소유하고, `PacketRuntime`은 패킷 큐와 class inbox 같은 처리 상태만 소유한다.
- `PacketRuntime`은 cycle 동안 `World`를 빌려 target id를 해석하고 handler를 실행한다.
- 한 cycle은 시작 시점에 due인 패킷과 각 class inbox의 현재 길이만 처리한다.
- handler가 새로 만든 패킷은 같은 cycle에서 다시 전파하지 않고 `PacketQueue`에 남긴다.
- `Inbox`는 actor별이 아니라 actor class별이다.
- 패킷은 target id를 가지고, handler 실행 시 target id로 `ActorStore`의 actor instance를 찾는다.
- `Actor`와 `Application`은 `World` 전체를 직접 스캔하지 않는다.
- `Handler`는 actor state와 패킷만 다루고 `Body`를 직접 바꾸지 않는다.
- `Body`는 `PhysicsSystem`만 바꾼다.
- `ActionRequest`는 반드시 `CommitSystem`을 거쳐 `Command`가 된다.
- `Command`만 물리/서비스 시스템의 실행 입력이 될 수 있다.
- `ChangeEvent`는 시스템이 세계를 바꾼 뒤 발행한다.
- `Hard packet`은 결정론적 barrier를 지켜야 한다. 예: 교차로 예약, 차선 병합 승인.
- `Soft packet`은 지연되거나 낡을 수 있다. 예: 네비게이션 응답, 가격 알림, 배달앱 제안.
- `Trace`는 관측만 하며 시뮬레이션 결과에 영향을 주지 않는다.

## Current Navigation Contract

현재 `NavigationApp`은 `Application` actor 성격의 soft service다.

- `Person`/`Player`는 `NavigationQuery` packet을 보낸다.
- `PacketRuntime`은 `NavigationApp` handler로 dispatch한다.
- `NavigationApp`은 생성 시점의 `NavigationMap` snapshot만 읽고, handler 안에서 `World` 전체를 직접 스캔하지 않는다.
- 응답은 `NavigationPacket`이고, 지도 polyline용 `path`와 lane-aware 실행 계획인 `RoutePlan`을 함께 싣는다.
- `RoutePlan.node_ids`는 통과할 road node 순서다.
- `RoutePlan.exit_lanes`는 각 node hop에서 선택한 outgoing lane index다. 길이는 `node_ids.len() - 1`이다.
- `RoutePlan.initial_lane_index`는 첫 edge 진입 lane이다.
- `RoutePlan.cost_seconds`는 lane graph Dijkstra 비용이다. 현재는 edge travel time, turn penalty, lane-change penalty를 합산한다.

현재 lane routing은 JS prototype의 lane 기반 Dijkstra를 native core로 옮긴 최소형이다.

- `RoadEdge`는 도로의 렌더/형상 source of truth다.
- `RoadEdge.movement_graphs`는 도로가 소유한 이동 그래프 조각이다. 현재 기본 그래프는 `MovementMode::Vehicle`이다.
- `VehicleLaneGraph`는 `RoadEdge.movement_graphs`에서 vehicle lane profile만 뽑아 만든 navigation application snapshot이다.
- `MovementEdge`는 generic graph connection이고, 이동 방식별 세부 값은 `MovementEdgeProfile`에 들어간다.
- `VehicleLaneProfile.lanes_per_direction`을 lane state 공간으로 사용한다.
- `VehicleLaneProfile.lane_turns`로 방향별/차선별 허용 회전을 명시할 수 있다.
- 명시 규칙이 없으면 기본 규칙을 쓴다: 1차선은 좌/직/우, 다차선의 0번 lane은 좌/직, 마지막 lane은 우/직, 중간 lane은 직진이다.
- `VehicleLaneProfile.allow_uturn`이 true일 때만 U-turn을 허용한다.
- 같은 incoming edge 안에서 lane을 바꾸는 state transition은 lane 차이당 0.75초 비용을 가진다.
- 순수 graph algorithm은 `graph::Graph` trait에 둔다. `Graph` 구현체는 `neighbors(state)`만 제공하고, `dijkstra`/`astar`는 graph layer의 기본 메서드로 실행한다.
- `VehicleLaneGraph`는 `Graph<State = LaneRouteSearchState>`를 구현한다. 따라서 lane graph는 이웃 생성 규칙만 알고, Dijkstra/A* 루프는 알지 않는다.

아직 traffic-aware cache, one-way semantics, roundabout 전용 규칙, 예약 기반 hard packet은 없다. 이들은 lane route plan 위에 얹을 다음 계층이다.

## Kay Difference

Kay는 `process_all_messages()` 안에서 `single_message_cycle()`을 최대 1000번 반복해 메시지 연쇄를 계속 밀어낸다.

우리는 Kay의 `typed id`, `class inbox`, `handler`, `world를 직접 보지 못하는 제약`은 가져오되, 1000 wave 방식은 버린다.

```text
Kay:
Class Inbox -> handler -> new message -> next wave
up to 1000 waves per process_all_messages()

Ours:
Class Inbox -> handler -> new packet
one cycle per tick; new packets remain queued
Physical Body -> PhysicsSystem batch update
```
