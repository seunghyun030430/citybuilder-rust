status: reference
scope: research
last_reviewed: 2026-06-09
cluster: E

# 시민·교통 에이전트 시뮬레이션

## 한 줄 요약

city-builder의 시민/교통은 (1) 개체별 의사결정(utility/need-based agent), (2) 대규모 경로탐색(계층/사전계산 + 혼잡 반영 라우팅), (3) 도로 위 미시적 이동·차선·교차로 조정의 세 층으로 나뉘며, 우리 코드의 `Person`/`PersonBrain`/`PersonIntent`(결정), navigation 앱 query/response(경로, soft), 미래 `RouteProgress`(이동), `TrafficReservation`(교차로 조정, hard barrier)에 그대로 대응한다.

## 우리 프로젝트와의 접점

- **`Person`을 "이동하는 actor"로 좁힌 설계**는 SimCity 2013 GlassBox의 *agent* 개념과 거의 일치한다. GlassBox에서 agent는 "resource를 unit에서 unit으로 옮기는 mobile thing"이고, **rule을 실행하지 않는다**(가볍게 유지해서 1만+ 동시 운용). 우리도 가구/직장/세금 같은 무거운 상태를 `Person`에서 떼어내 별도 도메인으로 옮긴 방향과 같은 압력이다. (검증 필요: GlassBox가 가구/세금 상태를 어디에 뒀는지는 공개 슬라이드 수준에선 unit/global로 추정.)
- **`PersonBrain` + `PersonIntent`**(욕구/지속 의도, 실행 명령 아님)는 The Sims의 *motive/utility AI*에 대응한다. The Sims는 motive(hunger, energy 등)를 점수화하고, 환경 객체가 "promise"하는 효용을 motive 가중치로 곱해 가장 효용 높은 행동을 고른다. 우리 `Intent`가 "왜 행동하는지의 지속 상태"라는 정의는 utility AI의 *need curve*와 잘 맞는다.
- **navigation 앱 query/response(soft packet, 지연/노후 허용)**는 Cities: Skylines / SimCity의 경로탐색이 "에이전트마다 매 tick 즉시 계산"이 아니라 비동기·캐시·간헐 재계산이라는 점과 부합한다. 라우팅은 비싸므로 사전계산·캐시·계층화가 정석이고, 응답 지연을 견디는 모델이 자연스럽다.
- **현재 `Trip`(`Location::OnTrip { from, to }`)과 미래 `RouteProgress`**: 지금 core엔 commute progress/arrival가 없고 viewer-only animation이다. 도입 시 선택지는 (a) macroscopic(이동을 ETA/진행률 스칼라로) vs (b) microscopic(차량별 위치/속도, car-following). 결정론적 tick + 1만 agent 목표를 보면 기본은 macroscopic 진행률, 혼잡 구간만 선택적 microscopic이 합리적이다(검증 필요).
- **`TrafficReservation`(hard barrier 첫 최소 테스트)**: 학술적 직접 선례가 reservation-based intersection management (AIM, Dresner & Stone 2004). 교차로를 space-time cell 격자로 보고, 진입 예약을 Intersection Manager가 FCFS로 수락/거절하는 구조 — 우리의 "결정론적 barrier에서 교차로 예약을 승인/거절"과 1:1로 대응한다.
- **차선 병합 승인**도 같은 hard packet 계열: Cities: Skylines의 차선 분배/끼어들기, microscopic 모델의 lane-changing(MOBIL류) 결정이 누가 누구에게 양보하는지의 조정 문제이고, 결정론을 위해선 barrier에서 한 번에 해소해야 한다.
- **`RoadNode.has_signal`, `RoadEdge.lanes_per_direction`, `speed_limit_kph`, `RoadKind::Roundabout`**: 이미 신호/차선수/속도제한/로터리 구분을 자료구조에 갖고 있어, 라우팅 edge cost(시간 = 길이/속도, 혼잡 가중)와 교차로 정책(신호 vs reservation)을 붙일 자리가 마련돼 있다.

## 핵심 개념

- **agent-based(bottom-up) 시뮬레이션**: 도시 동역학(혼잡, 경제 흐름)을 top-down 규칙이 아니라 개별 agent 상호작용에서 *창발*시킨다. GlassBox 모토 "everything you see is the simulation"(렌더는 시뮬레이션의 가시화이지 별도 ambiance가 아니다)이 대표. 우리의 snapshot 렌더 경계와 철학적으로 같다.
- **세 층 분리**:
  1. *decision* (목적지/행동 선택): utility/need-based, goal-oriented.
  2. *route planning* (목적지까지 경로): graph shortest-path, 사전계산·계층·캐시.
  3. *motion/flow* (도로 위 실제 이동): microscopic(car-following, lane change) vs macroscopic(밀도/유량).
- **microscopic vs macroscopic 교통류**: microscopic은 차량 하나하나의 위치·속도를 적분(IDM, NaSch). macroscopic은 도로 구간의 밀도·유량·평균속도만 추적(연속체/유체 모델). 게임은 보통 "보이는 차는 microscopic-ish, 보이지 않는 흐름은 macroscopic"로 LOD를 섞는다(검증 필요, 게임별 내부).
- **shortest vs fastest route**: Cities: Skylines(1)은 *최단 거리*를 골라 비현실적 정체를 만든 것으로 알려졌고, Cities: Skylines II는 time/comfort/money/behavior 4축 *비용 모델*로 옮겼다. edge cost를 무엇으로 두느냐가 교통 패턴의 질을 좌우한다.
- **congestion-aware routing**: edge cost에 현재 혼잡(점유/대기)을 반영하면 경로가 분산되지만, 모두가 동시에 같은 우회로로 몰리는 진동(oscillation)이 생긴다. 갱신 주기·노후 허용·히스테리시스가 필요 — 우리 soft packet의 "지연/노후 허용"과 정확히 맞물린다.
- **reservation vs signal 교차로**: 신호는 시간 분할(고정/감응), reservation은 공간-시간 cell 예약(autonomous). reservation은 저교통량에서 신호 대비 지연을 크게 줄이지만, 모든 진입자가 예약 요청을 한다는 가정이 필요.

## 주요 기법 / 알고리즘 / 패턴

- **GlassBox 4-요소 모델**: Resources / Units / Maps / Rules. agent는 unit↔unit으로 resource를 나르는 mobile carrier로, rule을 돌리지 않아 대량(1만+) 운용 가능. paths는 way/node 그래프.
- **A\*** : 기본 그래프 최단경로. 도로 그래프(node/edge)에 직접 적용 가능하나 대규모·다수 쿼리엔 비용이 큼.
- **HPA\* (Hierarchical Path-Finding A\*)** (Botea, Müller, Schaeffer 2004): 맵을 cluster로 분할하고 cluster 간 entrance/abstract edge를 사전계산해 상위 그래프에서 탐색 → near-optimal, 저수준 탐색 대비 지수적 절감. 경로가 길수록 이득. 우리 도로망이 커지면 RoadNode를 지역 cluster로 묶는 자연스러운 후보.
- **Contraction Hierarchies (CH)** (Geisberger, Sanders, Schultes, Delling 2008): 노드 importance 순으로 *contraction*하며 shortcut을 추가해 계층 생성, 쿼리는 Dijkstra 대비 수 자릿수 빠르고 *정확*. 정적 도로망 + 다수 query에 강력(Google Maps류). 단점: 전처리 비용, edge cost 변할 때(혼잡 동적) 재전처리/Customizable CH 필요.
- **Flow fields / vector fields** (Emerson, Supreme Commander 2; Game AI Pro): 목적지 하나에 대해 격자 전체의 방향 벡터장을 한 번 계산 → 각 agent는 자기 cell의 벡터만 읽어 이동. "다수 unit → 단일 목표"에 최적, 경로 충돌 재계산 폭발을 회피. city-builder의 "같은 상업지구로 가는 다수 시민"에 부분 적용 후보(검증 필요).
- **path caching / 사전계산**: 동일 origin-destination 쌍 재사용, 주기적 invalidation. soft 응답 + 노후 허용과 결합하면 query 비용을 평탄화.
- **Intelligent Driver Model (IDM)** (Treiber, Hennecke, Helbing 2000): time-continuous car-following. 입력 = 자기 속도, 선행차와의 gap, 상대속도 → 출력 = 가속도. free flow~완전 정체를 하나의 식으로. lane-changing은 보통 **MOBIL**과 조합.
- **Nagel-Schreckenberg (NaSch)** : 확률적 cellular automaton. 도로를 cell로 나누고 정수 속도. 규칙 R1 가속 → R2 감속(앞차 gap) → R3 확률 p로 랜덤 감속 → R4 이동. 매우 가볍고 결정론적 변형(p=0) 가능 → tick 기반 결정론 코어와 궁합이 좋음. 정체파 창발 재현.
- **lane-changing 모델**: discretionary(더 빠른 차선) + mandatory(병합/회전 대비). 게임(C:S)에선 빈 차선 분배·추월·사고 회피 휴리스틱으로 단순화.
- **Autonomous Intersection Management (AIM / reservation)** (Dresner & Stone 2004): 교차로를 space-time cell 격자로, agent가 진입 예약을 Intersection Manager에 요청, FCFS 등 정책으로 수락/거절. 충돌 없는 결정론적 통과 보장 → 우리 `TrafficReservation` hard barrier의 직접 알고리즘 선례.
- **utility / need-based AI** (Graham, Game AI Pro; The Sims): need마다 시간에 따라 변하는 곡선과 점수, 후보 행동의 효용을 점수화해 최고를 선택(또는 상위 bucket에서 weighted random). `PersonBrain`이 home/work/욕구를 보고 `PersonIntent`를 고르는 자리에 정확히 대응.
- **goal-oriented behavior (GOAP 등)**: utility의 대안/보완으로, 목표에서 역방향 행동열을 계획. city-builder 시민엔 보통 과하지만 향후 복합 일과(쇼핑→귀가) 표현 시 고려.

## 대표 원천

- Andrew Willmott, "Inside GlassBox" (GDC 2012) — SimCity 2013 시뮬레이션 엔진 발표 원본(슬라이드 링크 페이지). agent=resource carrier, units/maps/rules. — https://www.andrewwillmott.com/talks/inside-glassbox
- Gamasutra/Game Developer, "GDC 2012: Breaking down SimCity's Glassbox engine" — Resources/Units/Maps/Rules와 agent의 역할을 요약한 권위 있는 정리. — https://www.gamedeveloper.com/design/gdc-2012-breaking-down-em-simcity-em-s-glassbox-engine
- Lecrapouille, OpenGlassBox (GitHub) — GDC 2012 슬라이드 기반 GlassBox 재구현(오픈소스). 자료구조 참고용. — https://github.com/Lecrapouille/OpenGlassBox
- Colossal Order, "Development Diary #2: Traffic AI" (Cities: Skylines) — node/segment/lane 표현, 차선 분배·추월·로터리 양보 로직 설명. — https://colossalorder.fi/?p=1597
- Paradox Interactive, "Cities: Skylines II Feature Highlight #2: Traffic AI" — time/comfort/money/behavior 4축 pathfinding cost 모델, 동적 재라우팅. — https://www.paradoxinteractive.com/games/cities-skylines-ii/features/traffic-ai
- Game Developer, "How Traffic Works in Cities: Skylines" — 최단(거리) 경로 선택과 그 부작용 등 게임 교통의 실제 동작 해설. — https://www.gamedeveloper.com/design/how-traffic-works-in-cities-skylines
- Botea, Müller, Schaeffer, "Near Optimal Hierarchical Path-Finding (HPA\*)", J. Game Development 1 (2004) — cluster 분할 + abstract graph 사전계산. — https://citeseerx.ist.psu.edu/document?doi=b0f0432ba69e4d730b93a75e3d19c8e9d811efac
- Geisberger, Sanders, Schultes, Delling, "Contraction Hierarchies: Faster and Simpler Hierarchical Routing in Road Networks" (WEA 2008) — node contraction + shortcut으로 정확·고속 라우팅. — https://link.springer.com/chapter/10.1007/978-3-540-68552-4_24
- Elijah Emerson, "Crowd Pathfinding and Steering Using Flow Field Tiles" (Game AI Pro, ch.23) — Supreme Commander 2의 flow field tile 군중 경로탐색. — https://www.gameaipro.com/GameAIPro/GameAIPro_Chapter23_Crowd_Pathfinding_and_Steering_Using_Flow_Field_Tiles.pdf
- Treiber, Hennecke, Helbing, "Intelligent Driver Model" (Wikipedia 정리 + 저자 인터랙티브 데모) — car-following 미시 모델 식과 동작. — https://en.wikipedia.org/wiki/Intelligent_driver_model , https://mtreiber.de/MicroApplet/IDM.html
- Nagel & Schreckenberg 모델 — 확률적 CA 교통 모델(해석 결과 포함 논문). — https://arxiv.org/abs/cond-mat/9902170 (revisited), https://arxiv.org/abs/cond-mat/9511037 (analytical)
- Dresner & Stone, "Multiagent Traffic Management: A Reservation-Based Intersection Control Mechanism" (AAMAS 2004) / "A Multiagent Approach to Autonomous Intersection Management" (JAIR 2008) — reservation 기반 교차로 제어 원전. — https://www.cs.utexas.edu/~pstone/Papers/bib2html/b2hd-AAMAS04.html
- David "Rez" Graham, "An Introduction to Utility Theory" (Game AI Pro, ch.9) — utility/need-based 의사결정 정석. — https://www.gameaipro.com/GameAIPro/GameAIPro_Chapter09_An_Introduction_to_Utility_Theory.pdf
- Mark Brown (GMTK), "The Genius AI Behind The Sims" — motive 점수 × 객체 promise 효용으로 행동 선택하는 need-based AI 해설. — https://gmtk.substack.com/p/the-genius-ai-behind-the-sims

## 우리 코드에 주는 시사점

- **`PersonBrain::decide`는 utility/need-based로 키운다**: 현재 (intent, location) 매칭형에서, 욕구 점수 + 후보 목적지 효용 점수로 일반화하면 The Sims식 창발이 가능. `PersonIntent`는 "선택된 need 결과"의 지속 상태로 유지(실행 명령과 분리하는 현 방침 유지).
- **navigation 앱을 라우팅 알고리즘 교체점으로 캡슐화**: 초기엔 A* on RoadNode/RoadEdge, 도로망이 커지면 HPA\*(cluster) → 정적·다수 query면 CH로 단계적 교체. query/response가 이미 soft packet이라 알고리즘 교체·캐시·노후 응답이 계약에 자연스럽게 들어간다. edge cost = 길이/`speed_limit_kph` 기반 시간 + 혼잡 가중.
- **`RouteProgress` 도입은 macroscopic 우선**: 결정론적 tick + 대량 agent 목표상, 기본은 구간별 진행률/ETA 적분(현 `PersonIntent::Commuting { eta_seconds }` 확장). 보이는/혼잡 구간만 microscopic(IDM 또는 결정론 NaSch, p=0)으로 LOD 승격. viewer animation을 core 진행률에서 파생시켜 "렌더=시뮬레이션 가시화"(GlassBox 철학)로 정렬.
- **`TrafficReservation`은 AIM의 단순화 버전으로 시작**: 교차로(특히 `has_signal`이 아닌 무신호/로터리)를 단일 자원으로 보고, 같은 tick의 모든 진입 요청을 hard barrier에서 결정론 순서(예: PersonId/도착 tick FCFS)로 수락/거절. space-time cell 격자는 나중에. 첫 최소 테스트는 "두 agent가 같은 교차로를 같은 tick에 요청 → 하나만 승인, 다른 하나 대기"로 결정론을 검증.
- **차선 병합 승인도 같은 hard 패턴**: edge 내 차선 점유를 자원으로, 병합 요청을 barrier에서 결정. discretionary lane-change는 soft(휴리스틱), mandatory merge는 hard로 분리하면 우리 soft/hard packet 분류와 일치.
- **congestion-aware routing의 진동 위험**: 혼잡 반영 edge cost를 넣을 때 모두가 동시에 우회로로 몰리는 oscillation을 경계. soft 응답의 노후 허용 + 갱신 주기 분산 + 히스테리시스를 설계 자산으로 활용.

## 미해결 · 검증 필요

- GlassBox에서 가구/직장/세금 같은 "무거운 상태"가 unit인지 global인지, agent와 정확히 어떻게 분리됐는지는 공개 슬라이드 수준에서만 추정. PDF 슬라이드 원본 직접 확인 필요(현재 슬라이드 직링크는 404, 페이지 경유 필요).
- Cities: Skylines(1·2)의 라우팅이 A* 변형인지, 사전계산/CH류를 쓰는지, 경로 캐시 정책은 무엇인지 — 공식 dev diary는 휴리스틱만 서술하고 알고리즘 식별자는 미공개(검증 필요, 일부는 모드/리버스 엔지니어링 자료에 의존).
- 우리 목표 규모(1만+? 결정론 tick 길이)에서 microscopic IDM/NaSch를 어디까지 동시에 돌릴 수 있는지 성능 예산 미측정. macroscopic↔microscopic LOD 전환 기준 미정.
- `TrafficReservation`의 결정론 우선순위 규칙(FCFS by 도착 tick vs PersonId vs priority)과 기아(starvation) 방지책 미설계.
- congestion 신호(점유/대기)를 어떤 자료구조로 노출해 라우팅 edge cost에 먹일지, 갱신 주기와 결정론 보장 방법 미정.
- flow field가 city-builder의 도로(차선/방향 제약이 강한 그래프)에 적합한지 vs 오픈 격자 군중에만 적합한지 — 도로 위주 모델에선 그래프 라우팅이 우세할 가능성(검증 필요).
