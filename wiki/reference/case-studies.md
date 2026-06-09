status: reference
scope: research
last_reviewed: 2026-06-09
cluster: H

# 참고 구현 사례 연구

도시/대규모 시뮬레이션을 만든 실물 구현들을 "아키텍처 / 시뮬레이션 / 렌더 / 경제 / 우리에게 주는 교훈" 다섯 축으로 정리한 사례집이다. 우리(`citybuilder-rust`)의 하이브리드 런타임(World + class-inbox PacketRuntime + ECS식 PhysicsSystem), 결정론적 tick, RenderSnapshot 경계, ledger-first 경제 도메인 결정과 직접 대비한다.

## 한 줄 요약

가장 직접적인 선례는 **Citybound + Kay**(typed actor id, class inbox, "actor는 World 직접 접근 불가")이며, 우리는 이 구조를 계승하되 Kay의 `process_all_messages` 다중 wave 메시지 연쇄는 버리고 "tick당 1 cycle, 새 패킷은 다음 tick 큐 대기"로 단순화한다. 결정론은 Factorio(deterministic lockstep / replay / desync 진단)와 OpenTTD가 검증된 모범이고, agent-based 자원 흐름은 GlassBox, 렌더-시뮬 분리의 함정은 Cities: Skylines 2가, 깊은 시뮬의 성능 천장은 Dwarf Fortress가, Rust 구체 코드는 A/B Street·Veloren이 보여준다.

## 우리 프로젝트와의 접점

- **하이브리드 런타임**: Kay actor model(격리된 actor + 메시지)을 계승 → class-inbox PacketRuntime. 단 Kay의 무한 wave 연쇄 대신 1 tick = 1 cycle로 메시지 전파를 경계 짓는다(아래 Citybound 표 참조).
- **결정론적 tick**: Factorio/OpenTTD의 deterministic lockstep + replay/desync 진단 패턴이 우리의 "결정론적 tick" 목표의 황금 표준. save/replay와 reproducible bug report가 부산물로 따라온다.
- **RenderSnapshot 경계**: GlassBox의 "보이는 것 = 시뮬레이션 1:1" 원칙은 매력적이지만, CS2가 보여준 함정(시뮬은 빠른데 렌더가 GPU-bound로 무너짐)은 우리가 snapshot 경계를 두고 렌더 비용을 시뮬에서 분리한 결정을 정당화한다.
- **ledger-first 경제**: Citybound의 가구/사업체별 실시간 inventory + 거래 상대 탐색, GlassBox의 rate 기반 자원 흐름, OpenTTD의 cargo income 계산이 ledger 모델의 참고 좌표.

## 사례별 정리

### Citybound + Kay

(Anselm Eickhoff, AGPL-3.0, Rust ~84%. 우리의 1차 선례.)

- **아키텍처 — Kay actor framework**: actor는 "a tiny computer"로 내부 state를 캡슐화하고 **오직 메시지로만** 통신한다. 허용 연산은 (1) 들어온 메시지에 반응, (2) 자기 state 변경, (3) 메시지 전송, (4) 새 actor 생성, (5) 자기 종료뿐. actor는 공유 world state에 접근하지 않는다 — 우리의 "actor는 World 직접 접근 못함"의 직접 원천. 핵심 추상은 `ActorSystem`(전체 오케스트레이터), `World`("limited access to an ActorSystem" — 핸들러 안에서 다른 actor를 식별하고 메시지를 보낼 때만 사용), `Swarm`(같은 종류 actor 저장/배치), `TypedID`(RawID를 감싸 컴파일 타임에 특정 actor 종류/trait를 가리킴 → 우리의 typed id). actor와 메시지는 heap이 아니라 전용 bucketing/cache-locality 스토리지에 담겨 ECS식 Struct-of-Arrays 이점을 노린다. 도로 한 구간(road stretch)이 actor이고, "time passed!" 메시지를 받으면 자기 위 차들을 물리/심리 모델로 전진시킨다. 차가 구간 끝에 도달하면 "new car arrived!" 메시지 **안에 car 엔티티를 담아** 다음 구간에 넘긴다(받는 쪽이 도로가 아니라 garage여도 투명). 중간 계산용 scratch memory는 update 후 완전히 wiped.
- **시뮬레이션**: microscopic — 모든 trip을 개별 시뮬레이션(초기 프로토타입 40만 대 실시간 주장, 검증 필요). 거시 규칙(top-down)이 아니라 개체 상호작용에서 emergent.
- **렌더**: Kay를 WASM으로 컴파일해 브라우저에서 actor node를 돌리고, 렌더 관련 정보를 직렬화해 React UI로 넘김(Rust-WASM-JS 브릿지). 즉 시뮬과 UI가 메시지 경계로 분리 — 우리 snapshot 경계와 같은 정신.
- **경제**: 모든 household(가구/사업체)를 개별 시뮬레이션하고 실시간 자원 inventory 유지. 가격·품질·운송 접근성에 따라 거래 상대를 찾는 행위에서 경제 패턴이 emergent → 우리 ledger-first 경제의 사상적 원천.
- **개발 히스토리/중단 배경**: 초기(2013~)엔 JavaScript + WebGL + node-webkit으로 시작(고수준 동적 언어 선호, 성능 trade-off 인지)했다가 이후 **Rust + Kay로 재작성**. 1인 오픈소스 + 커뮤니티 펀딩(Patreon → GitHub Sponsors). 가시적 릴리스/활동은 사실상 2020년 전후로 멈췄고(GitHub commit은 2023 초까지 산발), 저자는 이후 **Garden Computing, Inc.**를 창업해 분산 데이터베이스(Jazz / "classic-jazz") 작업으로 이동. 공식 "postmortem" 문서는 확인되지 않음(검증 필요) — 정황상 1인 프로젝트의 지속가능성 + 야심 대비 범위 과대가 핵심 요인으로 보이며, 저자 본인이 2018 Patreon에서 당시 개발 방식이 "isn't entirely sustainable for me just yet"라고 언급한 바 있다(검증 필요: 정확 인용/맥락).

**우리가 계승 / 탈피한 지점 대비**

| 항목 | Citybound / Kay | citybuilder-rust |
|---|---|---|
| actor 식별 | `TypedID`(컴파일 타임 typed id) | typed id 계승 |
| actor↔world | actor는 World 직접 접근 불가, 메시지만 | 계승 (class-inbox) |
| inbox 모델 | class/Swarm 단위 메시지 처리 | class-inbox PacketRuntime 계승 |
| 메시지 전파 | `process_all_messages` — 한 step에서 새 메시지가 또 처리되는 다중 wave 연쇄(최대 ~1000 wave) | **탈피**: tick당 1 cycle. 한 cycle에서 생성된 패킷은 처리하지 않고 **다음 tick 큐에서 대기** |
| 결정성 보장 | 메시지 순서/단일 스레드 기반(공식 결정론 문서 미확인, 검증 필요) | 결정론적 tick을 1급 목표로 명시 |
| 렌더 분리 | WASM 노드 → 직렬화 → JS/React | RenderSnapshot 경계 → Bevy viewer |
| 언어/런타임 | Rust + 자체 actor runtime(Kay) | Rust + 하이브리드(World + PacketRuntime + ECS식 PhysicsSystem) |

> 핵심 교훈: Kay의 표현력은 강력하지만 무제한 wave 메시지 연쇄는 (a) 한 step의 비용을 비결정적으로 키우고 (b) 디버깅/결정론 보장을 어렵게 한다. 우리는 "1 tick = 1 cycle, 새 패킷은 다음 tick"으로 인과 지연(1 tick)을 명시적으로 받아들여 결정론과 비용 상한을 산다. 또 Kay의 알려진 약점 — "Can't deal with messages to dead actors (undefined, often very confusing behaviour)" — 은 우리도 반드시 dead/stale id 메시지 정책을 명시해야 한다는 경고.

### SimCity 2013 GlassBox

- **아키텍처/시뮬레이션**: agent-based. 기본 빌딩 블록은 **Units**(생산/소비 시설), **Maps**(grass/water 같은 지면 레이어), **Paths/Ways**(도로 그래프), **Resources**(rate로 흐르는 자원), **Rules**(unit가 자원을 변환하는 규칙), **Agents**(자원을 운반하며 path를 따라 unit 사이를 이동하는 개체). 자원은 rate 기반으로 unit에서 생산되고, agent가 도로를 따라 다른 unit으로 운반·소비한다. "tens of thousands" 규모 agent 목표.
- **핵심 원칙**: "What you see is always a 1:1 representation of what the simulation is doing." 상점 문소리는 Sim 입장, 금전등록기 소리는 구매, 발전소 연기는 대기 오염, 석탄 더미 크기는 현재 재고 — 모든 가시 요소가 실제 시뮬 상태. 거시 규칙이 아니라 bottom-up 개체 행동에서 교통 정체·경제 흐름이 emergent.
- **렌더/경제**: 위 1:1 원칙 때문에 렌더가 곧 시뮬의 시각화. 자원 흐름(생산률·운반·소비)이 경제 그 자체.
- **우리 교훈**: rate 기반 자원 흐름 + agent 운반은 ledger 경제와 microtraffic의 단순하고 검증된 모델. 단 1:1 원칙을 곧이곧대로 따르면 렌더와 시뮬이 강결합된다 → 우리는 GlassBox의 자원-흐름 사상은 취하되, "보이는 것 = 시뮬"의 강결합은 RenderSnapshot으로 끊는다(CS2의 실패를 예방). 참고로 오픈소스 재구현 **OpenGlassBox**(C++)가 Map/Unit/Agent/Resource/Rule + Dijkstra 경로 모델을 실제 코드로 보여준다.

### Cities: Skylines

(특히 CS2의 기술 분석이 우리에게 가장 교훈적.)

- **아키텍처(CS2)**: Unity 2022.3.7 + DOTS(ECS + Burst). 시뮬(시민/교통/pathfinding)은 멀티코어를 잘 활용해 **CPU 성능은 우수** — water/particle/skeletal animation 컴퓨트셰이더가 프레임당 ~1.5ms.
- **핵심 함정 — 렌더가 병목**: city builder인데도 **GPU-bound**. 프레임당 1억 2천만 input vertices / 3천 6백만 rasterized triangles. 캐릭터 모델 ~56K vertex에 LOD 부재, 안 보이는 치아까지 풀디테일 래스터화("literally not affecting a single pixel is just wasteful"). 커스텀 렌더러는 frustum culling만 있고 occlusion culling 없음, distance culling도 약함. cascaded shadow map이 프레임타임의 ~50%(~40ms), draw call 6705 중 4828.
- **근본 원인**: Unity DOTS의 공식 Entities Graphics가 production-ready가 아니어서 Colossal Order가 BatchRendererGroup/virtual texturing/스키닝 glue를 자체 구현해야 했고, 그 glue가 미성숙한 채 출시. "took a gamble on Unity's new and shiny tech."
- **우리 교훈**: (1) 시뮬이 빨라도 **렌더 경계와 LOD/culling을 안 두면 전체가 무너진다** → RenderSnapshot으로 렌더 비용을 시뮬에서 격리하고, 2.5D/3D 확장 시 LOD/culling을 1급 설계 항목으로. (2) "남이 만든 미성숙 ECS/렌더 통합에 베팅"의 위험 — 우리는 Bevy를 쓰되 시뮬은 자체 결정론 코어로 분리해 의존 위험을 가둔다.

### Factorio

(deterministic 시뮬의 황금 표준. 공식 Friday Facts dev blog 근거.)

- **update model / 멀티플레이**: **Deterministic lockstep** — 상태가 아니라 입력만 네트워크로 보냄. "all of the players need to simulate every single tick of the game identically." 아주 작은 차이라도 desync.
- **결정론의 부산물**: replay(재생), reproducible bug report, 테스트 재현이 전부 결정론에서 따라온다 — "replays would not be possible if the results changed each time, and tests and bug reports are perfectly reproducible from the initial conditions."
- **진단 도구**: desync 시 server/client 상태를 비교한 desync-report zip 자동 생성. "Heavy mode"는 매 tick마다 save/load해 tick 전후 state 차이를 찾아내는 결정론 검증 모드.
- **현실 인정**: "Unfortunately making a fully deterministic game is not easy" — 부동소수점/순서/해시맵 순회 등 비결정 소스 제거가 끝없는 작업.
- **우리 교훈**: 우리의 "결정론적 tick"은 단지 멀티플레이용이 아니라 **save/replay·재현 가능한 버그·골든 테스트의 토대**다. Factorio식 desync-report / "매 tick save·load 비교" 모드를 우리 결정론 회귀 테스트로 이식할 가치가 큼. HashMap 순회·부동소수점·시간 의존을 결정성 경계 안에서 통제해야 함을 명심.

### OpenTTD / Transport Tycoon

- **아키텍처/오픈소스**: Transport Tycoon Deluxe(1995, Chris Sawyer)의 오픈소스 재구현, GPL-2.0, C++. `src/economy.cpp` 등 경제 모듈이 명확히 분리.
- **결정론**: 게임플레이가 결정론적 tick 기반이어서 deterministic lockstep 멀티플레이와 replay가 가능(Factorio와 같은 계열, 공식 문서로 확정 인용은 검증 필요).
- **경제/물류**: cargo를 station acceptance rectangle 안의 (Manhattan 거리상) 가장 가까운 industry에 배달. `GetTransportedGoodsIncome()`, `DeliverGoodsToIndustry()` 등 함수로 운송 거리/시간 기반 수익 계산.
- **우리 교훈**: 거리·시간 기반 cargo 수익 계산과 명확히 분리된 economy 모듈 구조는 ledger 경제 + 운송 도메인을 코드로 어떻게 가를지의 구체적 레퍼런스. 오래된 결정론 코드베이스가 수십 년 유지·멀티플레이·replay를 버틴 산 증거.

### Dwarf Fortress

- **시뮬 깊이**: 물 흐름/압력, 온도, 모든 생명체의 상세 생리, 정서·생각까지 시뮬레이션 — 도시류 중 가장 깊은 agent/world 시뮬.
- **성능 트레이드오프**: 주로 **단일 스레드** — CPU 단일코어 클럭과 메모리 대역폭/지연에 묶임. 악명 높은 "FPS death"는 핵심적으로 **모든 creature 쌍의 line-of-sight 검사**(동굴 깊은 곳 개체까지 전부)에서 옴. 큰 fort에서 처리 시간의 60% 이상이 unit의 turn 처리이며, 그중 pathfinding은 10% 미만. 20년치 코드를 멀티스레드로 재작성하는 비용 때문에 "최적화는 하되 멀티스레드는 어렵다"는 입장.
- **우리 교훈**: 깊이는 매혹적이지만 **O(N²) 상호작용(전수 가시성/이웃 검사)이 시뮬을 죽인다.** 우리는 처음부터 공간 인덱싱/관심 영역(spatial partition)으로 상호작용을 국소화하고, agent의 per-tick 비용을 예산화해야 한다. 또 단일 스레드 결정론 코어를 택하더라도 "전수 검사"를 구조적으로 금지하는 설계 규율이 필요.

### Rust/Bevy 오픈소스 사례

- **A/B Street** (`a-b-street/abstreet`, Rust, Apache-2.0): 교통 계획·시뮬. **discrete-event simulation**으로 전환(원래 흔한 discrete-time을 버림) — discrete-time은 freeflow 차량이 매 timestep 불필요한 검사를 하느라 "fundamentally slow". 대신 미래 시각에 예약된 이벤트의 **하나의 거대한 priority queue**를 쓰고, 변화 없는 구간은 건너뛴다(5초 동안 변화 없으면 50 timestep 계산 대신 다음 이벤트로 점프). 차량은 `Crossing`/`Queued`/`WaitingToAdvance` 상태머신 + follower가 lane 통과를 인지한 뒤에야 선두 전환하는 "laggy head"로 충돌 방지. 가속/감속 즉각, 차선변경은 교차로에서만 등 단순화 수용. 시뮬은 mechanics 층과 TripManager/TransitSimState 같은 상위 층으로 분리.
- **Veloren** (`veloren/veloren`, Rust): 멀티플레이 voxel RPG. **SPECS ECS**(Struct-of-Arrays로 캐시 일관성), 모듈식 crate 구조(`common`/`network`/`world`/`client`/`server`/`voxygen`). headless client/server 라이브러리 + 권위 서버(authoritative state, event injection, plugin) — 시뮬 코어와 프론트엔드(렌더)를 라이브러리 경계로 분리. bevy가 아니라 자체 엔진이지만 "코어 라이브러리 + 교체 가능한 렌더 프론트엔드" 패턴이 우리와 같다.
- **우리 교훈**: (1) A/B Street의 discrete-event vs discrete-time 선택은 우리에게 직접 질문을 던진다 — 우리는 결정론을 위해 **fixed-tick(discrete-time)**을 고른 셈이지만, 한산한 개체가 매 tick 도는 낭비는 A/B Street식 "다음 이벤트로 점프"나 sleep/관심도 분류로 완화 가능(단 결정론을 깨지 않는 범위에서). (2) Veloren의 "headless 코어 + 교체 가능 렌더 프론트엔드"는 우리 RenderSnapshot 경계의 정당화. (3) "laggy head" 같은 결정론적 충돌·점유 모델은 microtraffic에 바로 참고.

## 교차 교훈 (우리 코드에 주는 시사점)

1. **메시지 전파에 명시적 경계를 둬라.** Kay의 무제한 wave는 표현력은 좋지만 비용·결정성을 흐린다. 우리의 "tick당 1 cycle, 새 패킷은 다음 tick"은 인과 지연 1 tick을 비용으로 결정론과 상한을 산다 — 이 trade-off를 문서·테스트로 못 박을 것.
2. **결정론은 멀티플레이만의 것이 아니다.** Factorio/OpenTTD가 보여주듯 결정론은 save/replay·재현 버그·골든 테스트의 토대. desync-report·"매 tick save/load 비교" 같은 결정론 회귀 장치를 초기부터.
3. **렌더를 시뮬에서 격리하라.** GlassBox의 1:1은 매력적이나 CS2가 그 강결합(미성숙 렌더 glue)에서 GPU-bound로 무너졌다. RenderSnapshot 경계 + LOD/culling을 2.5D/3D 확장의 1급 항목으로.
4. **O(N²) 상호작용을 구조적으로 금지하라.** Dwarf Fortress의 FPS death는 전수 가시성 검사에서 왔다. spatial partition/관심 영역으로 상호작용을 국소화하고 agent당 tick 비용을 예산화.
5. **dead/stale id 정책을 명시하라.** Kay의 알려진 약점(죽은 actor로 가는 메시지의 undefined 동작)을 우리는 typed id + class inbox 단계에서 정책으로 처리.
6. **한산한 개체의 낭비 update를 줄여라(결정론 깨지 않게).** A/B Street의 discrete-event 점프 아이디어를, fixed-tick을 유지하면서도 "관심도/sleep 분류"로 부분 차용.
7. **경제는 거리·시간을 명시적으로 가격에 넣어라.** GlassBox의 rate-흐름, OpenTTD의 운송 거리/시간 기반 income, Citybound의 가격·품질·접근성 기반 거래 상대 탐색이 ledger-first 경제의 구체 레퍼런스.

## 대표 원천

(제목 — 한 줄 설명 — URL)

- Citybound — 프로젝트 공식 페이지(microscopic economy/traffic, Kay, WASM 브릿지) — https://aeplay.org/citybound
- Citybound DevBlog: "Background: An Architecture for Millions of Things" — Kay actor 모델·메시지·격리·cache locality의 1차 설명 — https://aeplay.org/citybound-devblog/an-architecture-for-millions-of-things
- Kay API 문서 (rustdoc) — `ActorSystem`/`World`/`Swarm`/`TypedID`, "actors can only mutate their own state", dead-actor 메시지 약점 — https://citybound.github.io/citybound/kay/index.html
- Citybound GitHub repo — 소스(Rust ~84%), AGPL-3.0, 모듈 구조, 유지 상태 — https://github.com/citybound/citybound
- Anselm Eickhoff RustFest 강연: "Type-safe & high-perf distributed actor systems with Rust" — Kay 설계 발표 — https://www.youtube.com/watch?v=qr9GTTST_Dk
- Andrew Willmott — "Inside GlassBox" (GDC 2012 talk, 슬라이드 PDF 링크) — GlassBox 시뮬 아키텍처 1차 원천 — https://www.andrewwillmott.com/talks/inside-glassbox
- SimCity Wiki: Glassbox Simulation Engine — Units/Maps/Agents/Rules/Resources 모델 정리(2차) — https://simcity-archive.fandom.com/wiki/Glassbox_Simulation_Engine
- OpenGlassBox (GitHub, Lecrapouille) — GlassBox 엔진 오픈소스 재구현, Map/Unit/Agent/Resource/Rule 코드 — https://github.com/Lecrapouille/OpenGlassBox
- "Why Cities: Skylines 2 performs poorly" (paavohtl) — DOTS/ECS·렌더 병목·LOD/culling 심층 분석 — https://blog.paavo.me/cities-skylines-2-performance/
- Factorio FFF #188 "Bug, Bug, Desync" — deterministic lockstep·desync·replay·Heavy mode — https://factorio.com/blog/post/fff-188
- Factorio FFF #47 "CRC fun" — 결정론 검증/CRC 관련(보강용) — https://www.factorio.com/blog/post/fff-47
- OpenTTD GitHub repo — 오픈소스 구조, economy 모듈 — https://github.com/OpenTTD/OpenTTD
- OpenTTD `src/economy.cpp` — cargo income/배달 로직 실제 코드 — https://github.com/OpenTTD/OpenTTD/blob/master/src/economy.cpp
- A/B Street docs: Discrete event simulation — discrete-time→discrete-event 전환·event queue·결정성 — https://a-b-street.github.io/docs/tech/trafficsim/discrete_event/index.html
- A/B Street GitHub org — Rust 교통 시뮬 코드 — https://github.com/a-b-street
- Dwarf Fortress Wiki: Maximizing framerate — FPS death·단일스레드·시뮬 비용 분포 — https://dwarffortresswiki.org/index.php/Maximizing_framerate
- Veloren GitLab repo — Rust SPECS ECS·모듈 crate·headless 코어/렌더 분리 — https://gitlab.com/veloren/veloren

## 미해결 · 검증 필요

- **Citybound 중단의 1차 자료**: 공식 postmortem 글의 존재 여부 불명. 2018 Patreon "지속가능하지 않다" 류 발언의 정확 인용·맥락, 그리고 활동 종료 시점(2020 전후 추정)을 dev blog/Patreon 원문으로 확정 필요.
- **Kay의 `process_all_messages` 1000-wave 수치**: 프로젝트 맥락에 명시된 "최대 ~1000 wave" 상한의 1차 근거(소스/강연)를 직접 확인 필요. 현재는 맥락 기반 기술.
- **Citybound/OpenTTD 결정론의 공식 명시**: Kay·OpenTTD가 결정론을 공식 문서로 어떻게 보장·정의하는지(메시지 순서, 부동소수점 처리) 1차 근거 미확인.
- **GlassBox 정량 수치**: agent 상한("tens of thousands")과 tick rate 등은 2차 출처 기반. GDC 슬라이드 PDF 원문(andrewwillmott.com) 직접 대조 권장.
- **Cities: Skylines 1의 교통 AI/한계**: 본 문서는 CS2 분석에 집중. CS1의 단일 경로 선택(차선 무시) 교통 AI 한계는 별도 1차 확인 필요.
