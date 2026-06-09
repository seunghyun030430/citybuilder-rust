status: reference
scope: research
last_reviewed: 2026-06-09

# Reference Index

외부 리서치 원천 모음이다. 도시 경영게임 아키텍처/로직/논문/알고리즘, 2D Bevy 사례, ECS 패턴을 광역으로 조사해 우리 설계 압력점에 매핑했다.

이 섹션의 성격:

- `current/`와 달리 **외부 지식**이다. 우리 코드의 현재 사실이 아니라, 설계 결정을 위한 참고다.
- 정보 우선순위에서 `drafts/` 아래에 둔다. 확정 지시로 읽지 않는다.
- survey 수준이다. 각 문서의 "미해결 · 검증 필요"가 다음 라운드 후보다.
- 채택할 결론은 `current/`(원천) 또는 `decisions/`(결정 기록)로 승격한다.

조사 방식: 2026-06-09, 클러스터별 병렬 web survey(각 6~14회 검색). 각 문서 끝에 "우리 코드에 주는 시사점" 포함.

## 클러스터 문서

| ID | 문서 | 다루는 것 | 직접 닿는 우리 지점 |
| --- | --- | --- | --- |
| A | [runtime-model.md](runtime-model.md) | Actor model + ECS 하이브리드, fixed timestep/accumulator, 결정론/lockstep, float 비결정성 | `SimulationRuntime` tick order, `PacketRuntime` 1-cycle, Kay 대비 |
| B | [messaging-causality.md](messaging-causality.md) | PDES(conservative/optimistic), Lamport/causal ordering, command pattern, event sourcing/CQRS, pub/sub | hard/soft 패킷 barrier 계약, `ChangeEvent`/`SubscriptionRegistry`, `CommitSystem`→`Command` |
| C | [ecs-bevy.md](ecs-bevy.md) | data-oriented ECS, Bevy 스토리지/스케줄/States/change detection, 0.18 변화 | `bevy-city-viewer` system 구성, Resource/Component 경계, `PresentationEntities` |
| D | [rendering-snapshot-scaling.md](rendering-snapshot-scaling.md) | sim↔render 디커플링, dirty region/culling, sprite batching/instancing, 2.5D 기법, picking | `sync_snapshot` 전체 순회 약점, `RenderSnapshot` 경계, 2.5D/3D 확장 |
| E | [agent-traffic-sim.md](agent-traffic-sim.md) | GlassBox/Skylines 에이전트, 대규모 pathfinding, 교통류 모델, 교차로 예약 | `Person`/`Brain`/`Intent`, navigation query/response, `Trip`, `TrafficReservation` |
| F | [economy-ledger-modeling.md](economy-ledger-modeling.md) | double-entry/immutable ledger, ABM 경제, 생산·물류 체인, RCI 수요, 과세표준 | `economic-entity-foundation.md`, `Account`/`Ledger`/`LedgerReason`, tax-ready summary |
| G | [spatial-performance.md](spatial-performance.md) | 공간 인덱싱, 도로망 그래프 표현, 결정론적 병렬성, fixed-point math | `World` cross-domain index, `Network` 그래프, 결정론 유지 병렬화 |
| H | [case-studies.md](case-studies.md) | Citybound/Kay, GlassBox, Cities:Skylines, Factorio, OpenTTD, Dwarf Fortress, A/B Street·Veloren | 전 클러스터 가로지르는 실물 레퍼런스, 특히 Citybound 정밀 대비 |

## 다음에 깊게 팔 후보 (각 문서 "검증 필요"에서 수집)

여러 클러스터가 같은 곳으로 수렴한다. 수렴 강한 순:

### 수렴 1 — 결정론적 hard barrier (A·B·E·G, hot.md 다음 과제와 직결)

- 한 tick 안에서 hard barrier를 닫는 sub-phase 설계: 요청 batch → 결정론적 정렬 → 판정 → `Command`. (현재 1-cycle 모델과 가장 충돌하는 지점, A)
- 결정론적 tie-break key 구성: `(resource_key, priority, requester_id)`로 충분한지 vs 인과 부모 유도값까지 필요한지를 `TrafficReservation` 충돌 시나리오로 검증. (B)
- `TrafficReservation` 알고리즘: AIM(Dresner & Stone)의 space-time cell을 단순화한 결정론 FCFS 우선순위 + starvation 방지. (E)
- 결정론적 병렬 commit 패턴: `ActionRequest`→`CommitSystem` 명령 정렬 키, 1-thread vs N-thread 비트 동일성 회귀 테스트. (G)

### 수렴 2 — float vs fixed-point 결정 (A·G)

- replay/lockstep을 실제 목표로 삼는지에 따라 시뮬레이션 코어 상태 타입 정책이 갈림. (A)
- fixed-point 전면/부분 도입 경계와 초월함수 처리(LUT/CORDIC). 별도 decision 문서 가치. (G)

### 수렴 3 — snapshot diff 채널 (C·D)

- core가 tick별 `added/changed/removed` id set(또는 per-object version)을 내보내는 diff 채널 설계. 전체 순회 sync 제거의 핵심이며 현재 API에 없음. (D)
- `advance_simulation`→`sync_snapshot` 명시 순서와 한 프레임 지연 허용 여부, 도메인측 dirty-tracking. (C)
- prev/cur 두 벌 snapshot + alpha 보간으로 viewer-only 차량 loop animation을 sim 보간으로 대체. (D)

### 단일 클러스터 후보

- 시장 가격 결정 방식 decision: 고정가 vs Victoria식 1-pass snapshot market vs tâtonnement, conservation 위반을 귀속 원칙과 양립시키는 법. (F)
- transfer-기반 transaction → multi-leg(entry-list) double-entry 진화 여부, profit의 cash-basis vs accrual-basis(receivable/payable). (F)
- 결정론적 microscopic 이동: Nagel-Schreckenberg(p=0) 변형 + `RouteProgress` 적분 + macroscopic↔microscopic LOD 전환. (E)
- 동적 라우팅 선택: 정적 도로망 CH vs 혼잡 동적 갱신용 HPA*/Customizable CH, congestion-aware oscillation 억제(노후 허용 + 히스테리시스). (E)
- `Network` 인덱스 통합 vs 분리: 도로/보행/전력/상하수도를 단일 CSR로 묶을지 망별로 둘지, 공간 인덱스와 그래프 인덱스 경계. (G)
- `UiScreen`을 Bevy `States`로 승격 + `in_state` run condition 마이그레이션. (C)

## 알려진 한계 · 검증 필요

- Bevy 0.18의 정확한 API 시그니처(`Projection` enum, `viewport_to_world_2d` 반환형 등)는 버전 변동이 커서 문서 내 "검증 필요"로 표시. 실제 사용 전 docs.rs 대조 필요.
- GlassBox GDC 슬라이드 PDF 직링크(`andrewwillmott.com/.../InsideGlassBox.pdf`)는 404. 발표 페이지 경유 또는 OpenGlassBox로 교차 확인.
- Citybound 개발 중단의 1차 자료(공식 postmortem, Patreon/devblog 원문)와 Kay의 "최대 1000 wave" 수치 1차 근거는 정황 기반 — 직접 대조 필요.
- 경제 클러스터에서 날짜가 미래로 표기된 일부 arXiv 항목은 신뢰도 낮아 제외함.
