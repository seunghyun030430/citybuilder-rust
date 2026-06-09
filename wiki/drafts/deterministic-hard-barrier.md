status: draft
scope: runtime
last_reviewed: 2026-06-09

# Deterministic Hard Barrier (TrafficReservation)

`wiki/decisions/002-native-message-contract.md`(soft/hard 계약 결정)와 `wiki/drafts/message-runtime.md`(soft/hard 구분 분석) 위에 쌓는 심화 설계다. `wiki/reference/`의 A(runtime-model)·B(messaging-causality)·E(agent-traffic-sim)·G(spatial-performance)가 모두 이 한 지점으로 수렴했다 — `reference/index.md`의 "수렴 1".

목표: 같은 conflict resource(교차로 노드 등)를 노리는 여러 예약 요청을, **한 tick의 barrier 안에서 결정론적으로 정확히 하나만 승인**하는 메커니즘을 우리 런타임에 추가한다. `TrafficReservation`이 첫 hard barrier 사례다.

핵심 원칙:

> hard 메시지는 한 tick 안에서 collect → 결정론적 정렬 → arbitrate → Command를 **단일 패스**로 닫는다. 이것은 soft 메시지의 "새 패킷은 다음 tick 큐에 남긴다" 규칙과 **별개의 처리 계약**이다.

## 1. 문제 — 현재 코드가 hard barrier에 부족한 점

코드 사실(2026-06-09 기준):

- `packet/src/lib.rs` `PacketHandlerRuntime::process_due`는 due 패킷을 `self.packets.swap_remove(index)`로 꺼내 처리한다. 즉 **처리 순서가 `Vec` 레이아웃에 의존**한다. 같은 입력 vec이면 재현되지만, 순서가 "삽입 순서도 우선순위 순서도 아닌" swap_remove 백필 순서라 의미가 없다. hard barrier에는 부적합.
- `Packet` 에 `priority: Priority{Background,Normal,Urgent}` 필드가 있으나 **정렬에 전혀 쓰이지 않는다**. 현재는 장식 필드.
- 핸들러는 `for handler in &mut self.handlers`로 **등록 순서**로 시도되고, 첫 `Some` 반환이 이긴다. 자원 경합 중재 개념이 없다.
- `city-sim-core/src/engine.rs` `tick_with_trace`의 순서는 `observe → process_due(soft) → decide(per person) → commit → advance_tick`이다. `commit`은 단일 decide 패스 결과를 곧장 `World`에 반영한다. **경합 자원을 한 batch로 모아 판정하는 단계가 없다.**
- `process_due`는 핸들러가 emit한 패킷을 `emitted_after_cycle`에 모아 cycle 종료 후 큐에 append한다(= 다음 tick까지 대기). 이 "1 cycle/tick" 규칙은 soft에는 옳지만, hard의 "요청→판정→Command를 같은 tick에 닫아야 한다"와 충돌한다.
- `domain/mobility/mod.rs`의 `MapPosition{x,z: i32}`는 정수라 좋지만 `distance_to`는 `f32 sqrt`를 쓴다. 정렬 키에 float이 새어들면 결정론이 깨진다(아래 2.2).

결론: 현재 런타임은 soft 정보 흐름엔 충분하나, hard barrier에 필요한 (1) 결정론적 전순서, (2) 자원 점유 불변식, (3) tick 내 단일패스 arbitration 단계가 전부 없다.

## 2. 연구 기반 (요약)

상세·원천은 `reference/agent-traffic-sim.md`, `reference/messaging-causality.md`. 여기서는 설계에 직접 쓰는 결론만.

### 2.1 예약형 교차로 제어를 최소 모델로 환원

Dresner & Stone의 AIM(JAIR 2008)은 교차로를 `n×n` space-time tile 격자로 나누고, intersection manager가 차량 궤적을 내부 시뮬레이션해 "두 차량이 같은 tile을 같은 시각에 점유하면 거부"한다. 여러 차량이 같은 tile을 동시에 원하면 **먼저 요청한 차량에 reservation(FCFS)**.

서베이(arXiv:2006.13133)는 reservation system을 4종으로 분류한다: **intersection-based**(교차로에 한 번에 1대만), tile-based(Dresner-Stone), conflict-point-based, vehicle-based.

우리의 "한 conflict resource를 한 tick에 한 점유자"는 가장 단순한 **intersection-based = tile 수 n=1 특수화**다. 버릴 것: tile 격자, 궤적 시뮬레이션, 차량 물리 필드 15개, time/static buffer, Change-Request/counter-offer/Emergency-Stop, 메시지 손실 처리(단일 프로세스라 유실 없음). 유지할 것: **"Confirm 없으면 진입 금지" 불변식**, Request/Confirm/Reject/Done 최소 4종, 결정론적 경합 해소, Done에 의한 해제. `(resource_id, tick)` 키로 설계해 두면 후에 conflict-point/tile 모델로 무중단 확장 가능.

### 2.2 결정론적 전순서 (동시 이벤트 tie-break)

DES에서 같은 timestamp 이벤트(simultaneous events)는 순서 관계가 없어, 처리 순서가 future event list 자료구조 레이아웃에 좌우된다 → 비결정. 표준 해법은 **복합 키로 전순서(total order) 부여**: `(timestamp, priority, sequence-number)`를 lexicographic 비교, 같은 (time,priority)는 stable(FIFO). 병렬 DES(ROSS, arXiv:2105.00069)는 virtual time을 "임의 길이 tie-break 시리즈" 벡터로 확장해 순차 실행과 동일 결과를 보장한다(tie-break를 끄면 재현성이 깨짐을 실험으로 확인).

정렬 키 설계 3원칙: **전순서**(임의 두 요청에 `<` 결정), **외부 입력 비의존**(스레드 스케줄·메모리 레이아웃·실행 시점 무관), **재현 가능**(같은 초기상태+입력 → 같은 trace).

비결정 함정 목록(키에서 반드시 배제):

- **float** 비교/연산 — 컴파일러/아키텍처/SSE·x87/FMA 차이로 머신 간 재현 불가.
- **HashMap 순회 순서** — Rust `HashMap`은 SipHash random seed라 순회 순서가 실행마다 다름. 정렬된 `Vec`/`BTreeMap` 사용.
- **`Vec::swap_remove` 레이아웃 의존** — 현재 우리 문제.
- **포인터 주소 / 객체 identity / allocation 순서** — ASLR·할당자 상태 의존.
- **스레드 도착 순서** — 병렬로 모으면 비결정. barrier에서 결정적 키로 재정렬 필요.
- **wall-clock 시간** — simulated tick만 사용.

### 2.3 conservative barrier ↔ 우리 `deliver_at`

Chandy-Misra-Bryant conservative 동기화의 규칙: "더 작은 timestamp 이벤트를 앞으로 만나지 않는다고 확신할 때만 처리"(causality 보존). **"한 tick의 모든 요청을 다 모은 뒤 처리"**가 바로 이 보수적 안전성의 인스턴스다. 같은 `deliver_at` tick으로 도착할 모든 reservation 요청이 도착했음을 보장한 후에야 arbitration을 시작해야, "나중에 같은/이른 timestamp 요청이 와서 승자가 바뀌는" 비결정을 막는다. 우리 `Packet.deliver_at`은 "그 tick에 안전하게 처리 가능"의 경계로 해석할 수 있다. (이 대응의 엄밀성은 deliver_at 의미론 확정 후 검증 필요.)

### 2.4 공정성 / 기아 방지

- **FCFS** 자체는 starvation이 없다(누구나 결국 차례가 옴). 하지만 비대칭 교통에서 side road 만성 지연, platoon 단절(Levin–Boyles 역설: 신호등보다 나쁠 수 있음), 포화 시 성능 저하가 문헌으로 확증됨(`reference/agent-traffic-sim.md`).
- **priority + tie-break**는 starvation 위험을 들여온다: 항상 더 높은 우선순위 요청이 있으면 낮은 우선순위가 영원히 못 들어감("high-priority가 같은 cell 영구 선점"). 우리가 명시적으로 우려한 시나리오.
- **aging**(표준 해법): 대기 tick 수에 따라 effective priority를 정수 가산 → 오래 막힌 요청이 결국 추월. 결정론 유지하며 starvation 차단.
- **stride scheduling**(Waldspurger): `stride=상수/tickets`, pass 카운터 최소인 요청자 선택 후 stride 가산. **무작위 없이 결정적 비례 공정성** — lottery(무작위)와 달리 우리 결정론 목표와 양립. 자원 점유 비율 제어가 필요할 때.
- **bakery/ticket**(Lamport): `(ticket#, process_id)` lexicographic 키가 FIFO + bounded waiting + no starvation을 동시 보장. → "안정 id tie-break"가 공정성과 결정성을 함께 주는 정석.

## 3. 설계 — tick 안의 hard barrier sub-phase

### 3.1 핵심 통찰

soft와 hard는 **처리 계약이 다르다.**

- soft: 핸들러가 만든 새 패킷은 `emitted_after_cycle`로 다음 tick 큐에 남는다(1 cycle/tick). 인과 사슬에 의도된 1 tick 지연을 받아들인다.
- hard: 자원 경합 arbitration은 **그 자체가 한 phase**다. 이번 tick에 due인 요청을 고정 batch로 모아, 결정론적 정렬 후 단일 패스로 grant/reject를 정해 `Command`를 만든다. emit→재핸들 루프에 의존하지 않는다.

따라서 hard barrier는 `process_due`의 emit 규칙을 우회하는 **전용 phase**다. 단, barrier가 그 tick에 새로 만든 요청(예: 거절돼 재시도하는 Request)은 **다음 tick의 barrier**로 미룬다 → "같은 barrier에 재진입하지 않는다"(message-runtime.md 테스트 기준 #2)와 1 cycle/tick을 동시에 만족.

### 3.2 tick order에서의 위치

현재: `observe → process_due(soft) → decide → commit → advance`.

제안(추가 phase는 **굵게**):

```text
observe
process_due(soft packets)          # navigation 등 정보 메시지
decide(per actor)                  # actor가 ReservationRequest(hard)와 soft action을 낸다
**reservation_barrier**            # 이번 tick due Request를 collect→sort→arbitrate→Command/Reject
commit(commands)                   # granted reservation + 일반 action을 World에 반영
advance_tick
```

`reservation_barrier`는 `decide`가 낸 hard 요청 + 큐에 남아 있던 due hard 요청을 함께 본다. soft는 종전대로 `process_due`가 처리. (PhysicsSystem이 들어오면 barrier는 commit 직전, body batch update 직전에 위치 — `reference/runtime-model.md` 시사점과 정합.)

### 3.3 payload / 자원 모델

`packets.rs`의 `SimulationPacket`에 hard lane을 추가한다(decision 002의 "한 크레이트 안에서 계약 분리").

```rust
// 최소 4종. Cancel/ChangeRequest는 후순위.
pub enum TrafficPacket {
    Reserve(ReservationRequest),     // driver -> barrier (hard)
    ReservationConfirmed(ReservationGrant),  // barrier -> driver (soft 알림 가능)
    ReservationRejected(ReservationReject),  // barrier -> driver (soft 알림 가능)
    Release(ReservationDone),        // driver -> barrier, 자원 해제
}

pub struct ReservationRequest {
    pub requester: PersonId,         // 후에 VehicleId
    pub resource: RoadNodeId,        // conflict resource. 후에 (resource, slot)로 일반화
    pub want_tick: Tick,             // 점유를 원하는 tick (정수, float 금지)
    pub priority: Priority,          // 기존 enum을 정수로 매핑해 실제 사용
    pub first_request_tick: Tick,    // aging용. 최초 요청 tick (재시도해도 유지)
}
```

자원 점유 상태(World 또는 barrier 소유): 최소 모델은 `RoadNodeId -> Option<occupied_window>`. 1차 구현은 "이 tick에 점유됨"의 단일 슬롯, Release(또는 다음 tick)에 해제. 키를 `(resource_id, tick)`로 두어 후에 다중 슬롯/tile로 확장.

`SimulationPacket::Traffic(TrafficPacket)` 변형을 추가하고, hard 여부는 변형으로 판별하거나(초기) 명시적 `DeliveryContract`로 표시(message-runtime.md 후보).

### 3.4 결정론적 정렬 키

전부 정수. float·HashMap 순회·swap_remove·포인터 금지.

**키 A — 최소 결정성 (1차 구현):**

```text
sort_key = (want_tick asc, priority desc(정수), requester_id asc)
```

- `requester` 가 자원당 tick당 1요청이면 `requester_id`가 bakery식 안정 tie-break로 충분(별도 seq 불필요).
- 완전 결정적·전순서. 단 **starvation 위험**(high-priority 영구 선점)을 문서로 남긴다.

**키 B — aging 결합 (권장 기본값, 2차):**

```text
effective_priority = base_priority(정수) + AGE_FACTOR * (current_tick - first_request_tick)
sort_key = (want_tick asc, effective_priority desc, requester_id asc)
```

- 결정성 유지(전 항 정수) + aging으로 starvation 차단. `AGE_FACTOR`와 재시도 시 `first_request_tick` 리셋 정책은 튜닝/결정 대상.

**키 C — stride (선택, 점유 비율 제어가 필요할 때):** 요청자/클래스별 `pass` 카운터, `(want_tick, pass asc, requester_id)`. 무작위 없는 비례 공정성. 상태 직렬화 비용 있어, 비율 제어가 실제 필요할 때만.

정렬 키 계산은 **정책 함수로 분리**(`fn reservation_key(req, now) -> impl Ord`)해 A→B→C를 driver 로직 변경 없이 교체. AIM의 "policy switching이 driver agent와 무관"과 동일.

### 3.5 알고리즘 스케치

```rust
// 한 tick의 reservation_barrier (pseudo-Rust)
fn reservation_barrier(world: &mut World, now: Tick, due: Vec<ReservationRequest>)
    -> Vec<Command>
{
    // 1. 자원별로 그룹화 — BTreeMap으로 결정적 순회 (HashMap 금지)
    let mut by_resource: BTreeMap<RoadNodeId, Vec<ReservationRequest>> = BTreeMap::new();
    for req in due { by_resource.entry(req.resource).or_default().push(req); }

    let mut commands = Vec::new();
    let mut notifications = Vec::new(); // soft Confirm/Reject

    // 2. 자원 순회(키 순서가 결정적). 각 그룹 내 stable sort.
    for (resource, mut group) in by_resource {
        group.sort_by_key(|r| reservation_key(r, now)); // 키 A 또는 B
        // 3. 슬롯이 비었으면 첫 요청만 grant, 나머지 reject
        if world.is_free(resource, want_window) {
            let winner = &group[0];
            world.reserve(resource, winner, want_window);  // 점유 불변식
            commands.push(Command::Proceed(winner.requester, resource));
            notifications.push(confirm(winner));
            for loser in &group[1..] { notifications.push(reject(loser)); }
        } else {
            for r in &group { notifications.push(reject(r)); }
        }
    }
    // 4. soft 알림은 다음 tick 큐로 (1 cycle/tick). 새 재시도 Request도 다음 barrier로.
    enqueue_soft(notifications);
    commands
}
```

- 같은 자원의 두 요청 → `group[0]`만 grant. 키가 결정적이므로 **항상 같은 승자**.
- `BTreeMap`/`sort_by_key`로 순회·정렬 모두 결정적.
- grant는 즉시 `Command`(같은 tick commit). reject/confirm 알림과 재시도 Request는 soft lane으로 다음 tick.

### 3.6 soft 1-cycle 모델과의 공존

- soft 패킷: `process_due` 종전 동작 유지(emit → 다음 tick).
- hard 요청: `reservation_barrier`가 이번 tick due batch를 단일 패스 처리. barrier가 만든 알림/재시도는 다음 tick.
- 따라서 두 lane은 같은 `packet` 크레이트·같은 trace를 공유하되 처리 계약만 다르다(decision 002).

## 4. 최소 테스트 계획

message-runtime.md의 기준을 구체 테스트로:

1. **결정론적 승자**: 같은 tick·같은 `resource`에 요청 두 개 → 항상 같은 requester가 grant, 다른 하나는 reject. 요청을 vec에 넣는 순서를 뒤집어도 결과 동일(swap_remove/삽입순서 비의존 검증).
2. **점유 불변식**: 한 tick에 한 자원은 grant가 정확히 1개. 임의 N 요청에 대해 `granted.count(resource)==1`.
3. **barrier 재진입 금지**: barrier가 만든 재시도 Request는 같은 tick barrier에 다시 들어가지 않고 다음 tick에 처리된다.
4. **soft stale 판단 유지**: 늦게 도착한 navigation 응답을 agent가 `source_observed_at`으로 stale 판단 가능(기존 동작 회귀 없음).
5. **trace 분리**: trace에 soft queue와 hard barrier batch(요청/grant/reject)가 구분 기록된다.
6. **starvation(키 B)**: high-priority 요청자가 매 tick 같은 자원을 요청해도, aging으로 막힌 low-priority 요청이 유한 tick 안에 결국 grant된다.
7. **(미래) 병렬 동일성**: 요청 수집을 병렬화해도 single-thread 결과와 grant 집합이 bit-identical. 결정적 키 정렬이 이를 보장.

## 5. 구현 순서 (점진)

1. `Priority`를 정수로 매핑하는 `fn rank(&self)->u8` 추가(키에서 실제 사용).
2. `TrafficPacket`/`ReservationRequest` 등 payload 추가, `SimulationPacket::Traffic` 변형.
3. `reservation_key`(키 A) 정책 함수 + `BTreeMap` 그룹화 + stable sort arbitration.
4. World에 최소 점유 상태(`reserved: BTreeMap<RoadNodeId, ...>`)와 `is_free`/`reserve`/`release`.
5. engine tick에 `reservation_barrier` phase 삽입(decide 후, commit 전).
6. 테스트 1~5 작성. 통과 후 키 B(aging) + 테스트 6.
7. trace adapter에 hard barrier batch 이벤트 분리.

## 6. 결정으로 승격할 쟁점 (decision 004 후보)

- hard barrier phase의 tick 내 정확한 위치(decide 후/commit 전 vs PhysicsSystem 직전)와 soft `process_due`와의 경계.
- 정렬 키 정책 기본값(A vs B). starvation을 1차부터 막을지.
- **float vs fixed-point**: `want_tick`을 정수로 두면 키는 안전하나, 도착시각 추정·거리(`distance_to`의 f32 sqrt)가 키에 새어들지 않게 하는 경계. replay/lockstep을 목표로 삼는지(A·runtime-model와 공유 쟁점).
- 자원 일반화 시점: 노드 1개 → `(resource, slot)`/tile.

## 7. 미해결 · 검증 필요

- `deliver_at` ↔ conservative lookahead 대응의 엄밀성(deliver_at 의미론 확정 필요).
- 우리는 fixed-tick(discrete-time)인데, 한산한 자원까지 매 tick 요청을 모으는 비용 — A/B Street식 "이벤트 점프"를 결정론 깨지 않고 부분 적용할 수 있는지(`reference/case-studies.md`).
- 재시도 Request의 `first_request_tick` 리셋/유지 정책(aging 공정성에 직결).
- `PersonId` 기반 requester를 후에 `VehicleId`로 옮길 때 키 안정성 영향.
- ROSS(arXiv:2105.00069)의 정확한 tie-break 벡터 구성은 원문 본문 확인 필요(요약 수준).

## 대표 원천

- A Multiagent Approach to Autonomous Intersection Management (Dresner & Stone, JAIR 2008) — tile reservation, FCFS, 메시지 집합 — https://www.cs.utexas.edu/~aim/papers/JAIR08-dresner.pdf
- Autonomous Intersection Management: A Survey (IEEE MITS / arXiv:2006.13133) — reservation 4분류, FCFS 한계 — https://arxiv.org/pdf/2006.13133
- Batch Reservations in AIM (AAMAS 2011, Shahidi et al.) — side-road starvation을 batch 재정렬로 완화 — https://www.cs.utexas.edu/~chiu/papers/Shahidi11Batch.pdf
- Unbiased Deterministic Total Ordering of Parallel Simulations with Simultaneous Events (arXiv:2105.00069) — lexicographic tie-break 벡터로 재현성 — https://arxiv.org/abs/2105.00069
- Lottery and Stride Scheduling (Waldspurger, MIT TR-667) — 결정적 비례 공정성(stride) vs 무작위(lottery) — https://www.waldspurger.org/carl/papers/phd-mit-tr667.pdf
- Bakery Algorithm (Lamport) — `(ticket#, id)` 키로 FIFO·no starvation — https://www.geeksforgeeks.org/dsa/bakery-algorithm-in-process-synchronization/
- Starvation and Aging in Operating Systems — priority starvation과 aging 해법 — https://www.geeksforgeeks.org/operating-systems/starvation-and-aging-in-operating-systems/
- Floating Point Determinism (Gaffer On Games) — float 비결정 원인과 회피 — https://gafferongames.com/post/floating_point_determinism/

## 관련 문서

- `wiki/decisions/002-native-message-contract.md` — soft/hard 계약 결정.
- `wiki/drafts/message-runtime.md` — soft/hard 구분 분석, 테스트 기준 원형.
- `wiki/reference/messaging-causality.md` (B), `reference/agent-traffic-sim.md` (E) — 연구 원천.
- `wiki/reference/runtime-model.md` (A) — float/fixed-point, tick 내 phase 순서 공유 쟁점.
- `wiki/current/native-simulation-engine-terms.md` — hard/soft packet, Command, CommitSystem 용어.
