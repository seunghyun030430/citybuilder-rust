status: reference
scope: research
last_reviewed: 2026-06-09
cluster: A

# 시뮬레이션 런타임 모델 (Actor + ECS 하이브리드, 결정론)

## 한 줄 요약

actor model(메시지 격리)과 ECS(데이터 지향 일괄 갱신)는 상호 배타가 아니라 한 런타임 안에서 lane을 나눠 결합할 수 있고, 결정론은 (1) fixed timestep 으로 시뮬레이션과 렌더를 분리하고 (2) 메시지/시스템 실행 순서를 고정하며 (3) float 비결정성 원천을 피하는 세 축으로 확보한다.

## 우리 프로젝트와의 접점

- `SimulationEngine::tick_with_trace`(`city-sim-core/src/engine.rs`)는 한 tick에서 `observe -> process_due(packets) -> agent decide -> commit -> advance_tick`을 고정 순서로 실행한다. 이는 아래 "game loop / tick scheduling"에서 권장하는 "update 단계는 결정론적이어야 한다"는 원칙과 정확히 맞물린다.
- `PacketHandlerRuntime::process_due`(`packet/src/lib.rs`)는 due 패킷만 한 번씩 처리하고, 핸들러가 emit한 패킷은 `emitted_after_cycle`로 모아 큐 끝에 다시 넣는다. 즉 **같은 cycle 안에서 재전파하지 않는다.** 이것이 우리가 Kay의 `process_all_messages`(recursion depth 1000-wave)를 의도적으로 버린 지점이다.
- Kay에서 계승한 제약 ("actor는 World를 직접 스캔하지 못하고 class inbox 메시지로만 상호작용")은 우리 `PacketHandler::handle`이 `&mut Context`(= `&mut World` + `&Observation`)를 받되, agent 결정은 `PersonBrain::build_frame`이 만든 관측 frame을 통해서만 이뤄지는 구조에 대응한다.
- 우리는 "물리/배치 갱신은 시스템이 일괄(batch)로, actor 상호작용은 class inbox 패킷을 한 cycle씩"이라는 하이브리드를 목표로 한다. 이는 아래 ECS+actor 결합 사례와 Bevy `FixedUpdate` 스케줄의 선례에 닿아 있다.

## 핵심 개념

**Actor model (Hewitt, 1973).** actor는 계산의 보편 원시(primitive)다. 메시지를 받으면 actor는 동시적으로 (a) 다른 actor에게 메시지를 보내고, (b) 새 actor를 만들고, (c) 다음 메시지를 처리할 방식을 designate한다. actor는 메시지로만 통신하고 서로 격리된다 — 핵심은 "shared mutable state 없이 비동기 메시지 전달"이다. 우리 packet 흐름의 이론적 뿌리.

**ECS (Entity-Component-System).** entity = id, component = 데이터, system = 같은 component 집합을 가진 entity들을 일괄 순회/갱신하는 함수. 데이터 지향(SoA, cache-locality)과 일괄 처리가 강점. 물리/위치 갱신처럼 "모두를 같은 규칙으로" 도는 작업에 적합.

**ECS와 actor의 결합.** 둘은 직교한다. actor는 "누가 누구에게 무엇을 인과적으로 요청하는가"(상호작용 그래프), ECS는 "같은 종류의 상태를 어떻게 효율적으로 일괄 갱신하는가"(데이터 레이아웃). 실무 결합은 보통 "ECS 위에 message bus/pub-sub를 얹어 system 간/entity 간 통신을 한다" 형태다. Kay 자체가 actor state와 message queue를 연속 메모리 청크(chunky/InstanceStore)에 두는 **데이터 지향 actor**라는 점에서 이미 하이브리드다(검증: Kay README/docs).

**Fixed timestep & accumulator (Gaffer, "Fix Your Timestep!").** 4단계로 정리됨: (1) fixed dt, (2) variable dt — 물리가 framerate 의존이 되어 불안정/비결정, (3) semi-fixed — 큰 frame time을 fixed 증분으로 쪼갬, (4) free physics = constant dt + accumulator + interpolation. 권장안은 (4): 매 프레임 elapsed time을 accumulator에 더하고, `accumulator >= dt`인 동안 고정 dt로 물리를 step, 남은 시간으로 `alpha = accumulator / dt` 보간하여 렌더. 이로써 시뮬레이션이 하드웨어 성능과 분리되고 재현 가능해진다.

**Spiral of death.** 한 step 시뮬레이션 비용 > 시뮬레이션하는 시간이면 따라잡기 위해 step이 늘고, 그것이 또 늦어져 무한히 뒤처진다. 방어: 한 프레임당 max frame time / max step 수를 clamp(예: `frameTime = min(frameTime, 0.25)`).

**결정론 (determinism) / lockstep.** 결정론 = 같은 초기 상태 + 같은 입력 -> bit-level 동일 결과(매 프레임 전체 상태의 checksum이 일치할 정도). lockstep networking은 각 노드가 같은 입력만 교환하고 시뮬레이션을 동시에 굴려 상태 동기화 — 네트워크 사용량이 유닛 수가 아니라 플레이어/입력 수에만 비례. 결정론이 깨지면 desync.

**Float 비결정성 원천.** IEEE 754 자체는 기본 연산을 규정하지만, (a) FMA(`a*b+c`를 1회 rounding) vs MUL+ADD(2회 rounding)을 컴파일러가 선택, (b) float 덧셈 비결합성(reduction/병렬 합산 순서가 결과를 바꿈), (c) transcendental 함수(sin/cos/tan)의 플랫폼별 구현 차, (d) x86 AVX vs ARM NEON 등 ISA 차이가 비결정을 만든다. 회피: cross-platform 결정론이 필요하면 fixed-point/정수 산술 사용(컴파일러가 정수는 마음대로 재배열 못함), 또는 단일 플랫폼/단일 빌드로 한정하고 연산 순서를 고정.

## 주요 기법 / 알고리즘 / 패턴

- **고정 순서의 turn(phase) 분리.** Kay는 `process_all_messages`를 main loop에서 부르되, 서로 다른 "top-level command"를 사이에 넣어 UI/simulation/rendering을 분리된 turn으로, 매 루프마다 **고정 순서**로 돌린다(검증: kay::ActorSystem docs). 우리 tick의 `observe -> packets -> decide -> commit` 고정 순서가 동일한 발상.
- **accumulator 루프 (의사코드).**
  ```text
  while accumulator >= DT:
      previous_state = current_state
      integrate(current_state, t, DT)
      t += DT
      accumulator -= DT
  alpha = accumulator / DT
  render(lerp(previous_state, current_state, alpha))
  ```
- **frame time clamp**로 spiral of death 방어.
- **메시지 계약 분리 (우리 고유).** hard packet(결정론 barrier 필요: 교차로 예약, 차선 병합) vs soft packet(지연/노후 허용: navigation 응답, 가격 알림). hard는 due 요청을 고정 batch로 모아 deterministic key로 정렬 후 판정 -> Command. soft는 stale 판단을 수신자에게 위임. (참조: `wiki/drafts/message-runtime.md`, `wiki/decisions/002`)
- **render boundary로서의 snapshot.** simulation core는 렌더 엔진 의존 없이 plain 상태(`RenderSnapshot`)를 내보내고, viewer가 보간/변환. accumulator 보간이 viewer 쪽에서 일어날 자리.
- **Bevy `FixedUpdate` 스케줄(선례).** Bevy는 누적 `overstep / timestep` 만큼 `FixedUpdate`를 한 프레임에 0/1/N회 실행. 단, "system 실행 순서는 기본적으로 비결정"이며 결정론이 필요하면 명시적 ordering(또는 single-thread/Simple executor)을 걸어야 한다 — 우리가 system 단계를 추가할 때 직결되는 함정.
- **Rust actor 프레임워크 패턴.** Actix(빠른 로컬 메시징, bounded mailbox, tell/ask), Bastion(Erlang식 supervision, 진입장벽 높음), Kameo/Ractor(로컬+분산 균형, supervision 내장). 우리는 프레임워크 채택보다 packet 크레이트로 동등 개념(typed payload, inbox, handler)을 직접 구현 중. supervision/restart 개념은 우리 결정론 모델과 충돌하므로 차용 시 주의(검증 필요).

## 대표 원천

- Actor Model of Computation (Carl Hewitt) — actor model의 정의와 수학적 기반 (1973 원논문의 현대 정리) — https://arxiv.org/abs/1008.1459
- Actor model — Wikipedia — 메시지 전달/격리/동시성 정의 요약 — https://en.wikipedia.org/wiki/Actor_model
- Fix Your Timestep! (Glenn Fiedler, Gaffer On Games) — fixed timestep + accumulator + interpolation, spiral of death — https://gafferongames.com/post/fix_your_timestep/
- Deterministic Lockstep (Glenn Fiedler) — 결정론 정의(bit-level checksum), lockstep 동기화 모델 — https://gafferongames.com/post/deterministic_lockstep/
- Cross platform RTS synchronization and floating point indeterminism (Game Developer) — float 비결정 원천과 fixed-point 회피 — https://www.gamedeveloper.com/programming/cross-platform-rts-synchronization-and-floating-point-indeterminism
- Floating-Point Determinism (Bruce Dawson, Random ASCII) — FMA/reordering/transcendental로 인한 비결정 상세 — https://randomascii.wordpress.com/2013/07/16/floating-point-determinism/
- kay — GitHub (Anselm Eickhoff) — typed actor id, class inbox, 데이터 지향 메모리, "actor는 World를 직접 스캔 못함" — https://github.com/aeplay/kay
- kay::ActorSystem — docs — `process_all_messages`가 recursion depth 1000까지 처리, 고정 순서 turn 분리 — https://citybound.github.io/citybound/kay/struct.ActorSystem.html
- Bevy Cheat Book: Fixed Timestep — `FixedUpdate`가 프레임당 0/1/N회 실행, 64Hz 기본 — https://bevy-cheatbook.github.io/fundamentals/fixed-timestep.html
- Bevy Cheat Book: Schedules — system 기본 순서 비결정, 명시적 ordering 필요 — https://bevy-cheatbook.github.io/programming/schedules.html
- Comparing Rust Actor Libraries (Ari Seyhun) — Actix/Coerce/Kameo/Ractor/Xtra 비교(mailbox, supervision, 분산) — https://tqwewe.com/blog/comparing-rust-actor-libraries/

## 우리 코드에 주는 시사점

1. **현재 tick 순서를 결정론 계약으로 못박을 가치가 있다.** `engine.rs`의 `observe -> process_due -> decide -> commit -> advance_tick`은 이미 좋은 고정 순서다. 향후 PhysicsSystem(ECS식 batch 갱신)을 끼울 때 그 위치(commit 후 batch step)를 명시 문서화하고, system 내부 순회 순서까지 결정론으로 두어야 한다(Bevy 교훈: 기본 system 순서는 비결정).
2. **1000-wave 폐기는 옳지만 "다음 tick 지연"의 의미를 추적 가능하게 하라.** `process_due`가 emit한 패킷을 다음 tick으로 미루는 것은 인과 사슬에 의도된 한 tick 지연을 넣는다. soft packet엔 무해하나, hard barrier(예약)에는 "due batch -> 정렬 -> 판정 -> Command"가 같은 tick 안에서 닫혀야 desync가 안 난다. 즉 hard는 cycle 내 1-pass barrier, soft는 cross-tick lane으로 운영하는 게 정합적이다.
3. **결정론을 위해 float 사용을 의식적으로 제한.** 위치/속도가 `f32`(예: `RenderSnapshot`의 position)인 한, 단일 플랫폼 단일 빌드 안에서는 충분할 수 있으나, 향후 replay/lockstep/멀티플레이를 노린다면 시뮬레이션 코어 상태는 fixed-point/정수 또는 연산 순서 고정이 필요(검증 필요).
4. **accumulator + interpolation은 viewer 경계에 둔다.** core는 fixed-dt tick만 내보내고, `RenderSnapshot` 보간(이전/현재 상태 + alpha)은 bevy-city-viewer가 맡는 분담이 가장 깔끔하다. 현재 snapshot 경계가 그 분담에 이미 부합.
5. **Rust actor 프레임워크는 차용보다 개념 참조.** Actix/Kameo의 supervision/restart는 "장애 시 상태 재생성"을 전제하는데, 이는 결정론적 재현과 충돌할 수 있다. packet 크레이트의 직접 구현 노선을 유지하되, mailbox/typed payload 네이밍 정도만 참고.

## 미해결 · 검증 필요

- **hard barrier의 cycle-내 처리.** 현재 `process_due`는 모든 due 패킷을 1-pass로 처리하지만 emit는 다음 tick으로 미룬다. 교차로 예약 같은 hard 흐름이 "요청 -> 판정 -> Command"를 같은 tick에 닫으려면 별도 lane 또는 barrier sub-phase가 필요. 설계 미정 (참조: `wiki/drafts/message-runtime.md`).
- **PhysicsSystem의 정확한 삽입 지점/순서.** "물리는 시스템이 일괄 갱신"을 tick 어디에 넣을지(commit 후? observe 전?), 그리고 system 간 결정론적 순서를 어떻게 강제할지 미확정.
- **float vs fixed-point 결정.** 우리가 cross-platform/lockstep 결정론을 실제 목표로 삼는지가 아직 명시 안 됨. 단일 빌드 결정론으로 충분하면 f32 유지 가능. 목표 확정 필요(검증 필요).
- **Kay의 1000-wave를 버린 대가.** 한 tick에 한 cycle만 처리하면 긴 인과 사슬(A가 B를 호출하고 B가 C를 호출…)이 여러 tick에 걸쳐 펼쳐진다. 이로 인한 지연이 게임플레이상 허용 가능한지, 어떤 상호작용이 "즉시 닫혀야" 하는지의 목록이 필요.
- **Bastion/Kameo supervision 개념의 적용 여부.** 결정론 시뮬레이션에서 actor restart가 의미가 있는지, 있다면 어떻게 결정론과 양립시킬지 미검토.
