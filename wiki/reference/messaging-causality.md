status: reference
scope: research
last_reviewed: 2026-06-09
cluster: B

# 메시지/인과 순서 & 이벤트 기반 아키텍처

## 한 줄 요약

메시지 기반 시뮬레이션에서 "언제 메시지를 처리해도 안전한가"는 50년 가까이 PDES(Parallel/Distributed Discrete Event Simulation)가 다뤄온 문제이고, 그 답은 두 갈래다. 하나는 인과를 절대 깨지 않고 안전이 보장될 때까지 기다리는 **conservative(barrier/lookahead)** 방식, 다른 하나는 일단 진행하고 인과가 깨지면 되감는 **optimistic(Time Warp/rollback)** 방식이다. 우리 프로젝트의 hard packet은 conservative barrier에, soft packet은 "stale 허용 + 재요청" 모델에 정확히 대응하며, ChangeEvent/SubscriptionRegistry와 ActionRequest→Command 흐름은 각각 pub/sub와 event sourcing/CQRS 계보 위에 있다.

## 우리 프로젝트와의 접점

- **hard packet = conservative barrier.** `TrafficReservation`처럼 인과 무결성이 걸린 메시지는 "현재 tick에 due인 요청을 고정 batch로 모아 결정론적으로 정렬·판정한다"는 우리 계약(`wiki/drafts/message-runtime.md`)을 가진다. 이는 PDES의 시간 단계 barrier(timestep마다 모든 LP가 도착할 때까지 기다린 뒤 진행)와 "안전이 보장된 것만 처리"하는 LBTS 개념과 같은 구조다.
- **soft packet = stale 허용 메시지.** navigation 응답·가격 알림·배달앱 제안은 늦거나 낡아도 세계가 깨지지 않으며, 수신 actor가 `source_observed_at` 등으로 stale 여부를 판단해 무시·재요청한다. 이는 어떤 PDES 동기화 프로토콜에도 묶이지 않는, 의도적으로 인과 보장을 포기한 정보 채널이다.
- **ChangeEvent → SubscriptionRegistry = publish/subscribe.** 시스템이 World를 바꾼 뒤 주제+바뀐 id만 담은 작은 이벤트를 발행하고, 구독 application에 패킷으로 전달하는 흐름은 EIP의 Publish-Subscribe Channel 그대로다. 발행자가 구독자를 모른다는 decoupling이 핵심 이득이다.
- **ActionRequest → CommitSystem → Command = command pattern + write-side 검증.** 요청을 객체로 캡슐화해 큐에 싣고, 검증을 통과한 것만 실행 입력(Command)으로 승격하는 구조는 GoF Command pattern과 CQRS의 command(write) 모델 분리에 대응한다.
- **결정론적 tick = deterministic lockstep / DES tie-breaking.** tick당 1 cycle, 새 패킷은 다음 tick까지 큐 잔류라는 규칙은 게임 lockstep의 "고정 timestep + 동일 입력 순서"와, DES의 "동시 이벤트 총순서(total ordering)" 문제와 직결된다. 같은 resource를 노리는 두 예약 요청이 항상 같은 쪽으로 판정되려면 결정론적 tie-break key가 필요하다.

## 핵심 개념

- **DES / PDES.** Discrete Event Simulation은 상태 변화를 timestamp 붙은 이벤트로 표현하고 이벤트 순서대로 처리한다. 병렬/분산(PDES)에서는 시뮬레이션을 여러 Logical Process(LP)로 나누고, LP들이 메시지로 통신한다. 우리의 actor/system + packet 구조가 이 LP/message 모델의 한 형태다.
- **Local causality constraint.** PDES의 정확성 기준: 각 LP가 자기 이벤트를 timestamp 비감소(non-decreasing) 순서로 처리하면 순차 실행과 동일한 결과가 나온다. 우리 hard barrier가 "정렬 후 판정"을 요구하는 이유가 이것이다.
- **Conservative vs optimistic synchronization.** conservative는 인과를 절대 어기지 않고 안전할 때만 처리(대기 발생), optimistic은 일단 처리하고 위반 시 rollback. 우리는 hard packet에 대해 사실상 conservative를 선택했고, optimistic은 도입하지 않는다(검증 필요: 향후 rollback 비용 분석 전까지).
- **Lookahead.** "이 LP가 앞으로 보낼 메시지의 최소 timestamp는 현재시각+L 이상"이라는 하한. lookahead가 클수록 더 멀리 안전하게 진행 가능 → conservative 병렬성의 성능 핵심. 우리 모델의 `deliver_at`(미래 tick 예약)이 lookahead 역할의 단초가 될 수 있다(검증 필요).
- **LBTS(Lower Bound on Timestamp).** 한 LP에 미래에 도착할 수 있는 이벤트의 timestamp 하한. 이보다 작거나 같은 timestamp 이벤트는 "안전하게 처리 가능". time-stepped(barrier) 변형에서는 timestep 경계가 곧 LBTS 역할을 한다 — 이것이 우리 hard barrier의 이론적 근거다.
- **Logical clock & happened-before(→).** Lamport의 happened-before 관계: (1) 같은 프로세스 내 순차 이벤트, (2) send → 그 receive, (3) 추이적(transitive). a→b이면 logical clock C(a)<C(b). 동시(concurrent) 이벤트는 임의 tie-break(예: 프로세스 id)로 총순서를 만든다. 우리의 결정론적 tie-break key 설계가 바로 이 "concurrent 이벤트 총순서" 문제다.
- **Vector clock.** Lamport clock은 인과를 보존하지만 "동시인지 인과인지"를 역으로 판별하지 못한다. 그게 필요하면 vector clock을 쓴다. 우리는 단일 tick + 결정론적 key로 충분할 가능성이 높아 vector clock은 당장 불필요해 보인다(검증 필요).
- **Event sourcing & CQRS.** event sourcing은 상태를 "발생한 이벤트의 append-only 로그"로 저장하고 현재 상태를 그 로그의 fold로 본다. CQRS는 write(command) 모델과 read(query) 모델을 분리한다(용어는 Greg Young, 정리는 Martin Fowler). 우리의 Account/Ledger(원천 기록)와 ActionRequest→Command 분리가 이 계보다.
- **Publish/Subscribe.** 발행자와 구독자를 채널로 분리. 발행자는 구독자를 모르고, 구독자는 자유롭게 가입/탈퇴. 우리의 ChangeEvent topic → SubscriptionRegistry가 정확히 이 패턴.
- **Deterministic lockstep.** 게임 네트워킹 기법: 상태 대신 입력만 교환하고, 모든 머신이 같은 고정 timestep과 같은 규칙·같은 순서로 시뮬레이션해 bit 단위 동일 결과를 얻는다. 비결정성 원인은 부동소수점 차이와 비결정적 반복(iteration) 순서.

## 주요 기법 / 알고리즘 / 패턴

- **Chandy-Misra-Bryant(CMB) null message algorithm.** conservative PDES의 고전. 각 LP는 다른 LP마다 입력 큐를 갖고, 이벤트를 timestamp 비감소 순서로 생성한다. 보낼 실제 이벤트가 없어도 "내 시각+lookahead 이전엔 더 보낼 게 없다"는 null message를 주기적으로 보내 deadlock을 피하고 상대가 안전하게 진행하게 한다. 단점: null message 폭증 → 이후 grouping, status retrieval 등 변형으로 완화.
- **Time Warp(optimistic).** Jefferson의 virtual time 패러다임. LP는 안전 보장 없이 낙관적으로 진행하다, timestamp가 과거인 메시지(straggler)를 받으면 그 시점으로 **rollback**한다. rollback은 상태 복원과, 잘못 보낸 메시지를 취소하는 **anti-message**로 이뤄진다. 메모리 회수와 commit을 위해 GVT가 필요.
- **GVT(Global Virtual Time).** 시스템 전체의 미처리/전송중 이벤트 timestamp의 최솟값. GVT 이하는 더 이상 rollback될 수 없으므로 "확정(commit)"되고, 그 이전 상태 스냅샷/로그는 회수(fossil collection) 가능. optimistic 시스템의 메모리 관리 핵심.
- **Time-stepped / barrier synchronization.** 시간을 고정 step으로 나누고, 모든 LP가 step을 끝낼 때까지 barrier에서 대기한 뒤 다음 step으로 진행. conservative의 단순한 형태이며, 우리 hard barrier 모델과 가장 직접 대응. "due batch 수집 → 정렬 → 판정 → 다음 tick"이 곧 step barrier.
- **Deterministic total ordering / tie-breaking.** 동시(같은 timestamp) 이벤트의 결과가 처리 순서에 의존하므로, 재현 가능성을 위해 결정론적 총순서가 필요. 단순히는 (timestamp, LP id, sequence) 같은 튜플로 정렬. 최신 연구(arXiv:2105.00069)는 인과 부모 이벤트에서 유도한 가변 길이 tie-break 값 열로 "편향 없는" 총순서를 만든다.
- **Command pattern(GoF).** "요청을 객체로 캡슐화해 클라이언트를 다양한 요청으로 매개변수화하고, 요청을 큐잉/로깅하고, undo를 지원한다." invoker는 receiver를 모른 채 command를 실행 → 우리 ActionRequest/Command와 정확히 같은 구조이며 undo/redo 여지도 같이 따라온다.
- **CQRS + Event Sourcing 조합.** write 측은 command를 받아 검증 후 이벤트를 append, read 측은 이벤트를 투영(projection)해 조회용 뷰를 만든다. Fowler는 "대부분 시스템엔 위험한 복잡성"이며 특정 bounded context에만 쓰라고 경고. 우리는 ledger/회계 귀속에만 부분 적용하는 게 합리적(검증 필요).
- **Publish-Subscribe Channel(EIP).** 한 이벤트를 모든 구독자에게 복제 전달. decoupling은 event 시맨틱이 아니라 채널 구조에서 나온다는 점이 중요(Hohpe). 우리 ChangeEvent를 "topic + 바뀐 id만"으로 최소화한 설계가 이 정신에 부합.

## 대표 원천

- Leslie Lamport, "Time, Clocks, and the Ordering of Events in a Distributed System" (CACM 1978) — happened-before 관계와 logical clock의 원전. 메시지 기반 인과 순서의 기초. — https://www.microsoft.com/en-us/research/uploads/prod/2016/12/Time-Clocks-and-the-Ordering-of-Events-in-a-Distributed-System.pdf (대안: https://dl.acm.org/doi/10.1145/359545.359563)
- Lamport 1978 강의용 사본(CMU) — 원문 PDF 접근 경로. — https://www.cs.cmu.edu/afs/cs/academic/class/15712-f08/www/lectures/Lamport78lecture.pdf
- David Jefferson, "Virtual Time II: Storage Management in Distributed Simulation" — Time Warp의 메모리 관리(GVT, fossil collection, anti-message) 정리. — https://alessandropellegrini.it/theses/timewarp3.pdf
- Jefferson & Barnes, "Virtual Time III: Unification of Conservative and Optimistic Synchronization" — conservative와 optimistic을 한 틀로 통합. 우리가 hard/soft를 한 런타임에 두려는 방향과 닿음. — http://simulation.su/uploads/files/default/2017-jefferson-barnes.pdf
- "FNM: An Enhanced Null-Message Algorithm for Parallel Simulation" (ACM) — CMB null message 알고리즘과 그 개선 계열의 대표. — https://dl.acm.org/doi/pdf/10.1145/2735630
- "Unbiased Deterministic Total Ordering of Parallel Simulations with Simultaneous Events" (arXiv:2105.00069) — 동시 이벤트의 결정론적·편향 없는 총순서(tie-breaking) 최신 정리. 우리 결정론적 판정 key 설계에 직접 참고. — https://arxiv.org/abs/2105.00069
- Martin Fowler, "CQRS" (bliki) — command/query 모델 분리, event sourcing/event collaboration과의 관계, 과용 경고. — https://martinfowler.com/bliki/CQRS.html
- Microsoft Azure Architecture Center, "Event Sourcing Pattern" — append-only 이벤트 로그로 상태를 표현하는 패턴의 실무 정리. 우리 Ledger 설계 참고. — https://learn.microsoft.com/en-us/azure/architecture/patterns/event-sourcing
- Gregor Hohpe, "Event-driven = Loosely coupled? Not so fast!" (Enterprise Integration Patterns) — decoupling이 event 시맨틱이 아니라 Publish-Subscribe Channel 구조에서 나온다는 핵심 논점. — https://www.enterpriseintegrationpatterns.com/ramblings/eventdriven_coupling.html
- Glenn Fiedler, "Deterministic Lockstep" (Gaffer On Games) — 고정 timestep + 입력만 교환 + 동일 처리 순서로 bit 단위 재현. 비결정성 원인(부동소수점, 비결정적 반복 순서)과 frame 번호 부착. — https://gafferongames.com/post/deterministic_lockstep/
- "Command Pattern" (GoF, behavioral) — 요청을 객체로 캡슐화·큐잉·undo. ActionRequest/Command의 원형. — https://www.gofpattern.com/behavioral/patterns/command-pattern.php

## 우리 코드에 주는 시사점

- **hard barrier는 "time-stepped barrier"로 최소 모델링하라.** tick 시작 시 due hard packet을 고정 batch로 떼어내고(현재 길이만), `(resource_key, priority, requester_id)` 같은 결정론적 정렬 후 판정 → 승인분만 Command 생성. 이것이 LBTS=tick 경계인 conservative 동기화의 가장 단순한 구현이며, 별도 null message/GVT 없이도 단일 노드 결정론을 보장한다. (`wiki/drafts/message-runtime.md`의 테스트 기준과 일치.)
- **tie-break key를 명시적 타입으로 못박아라.** "같은 resource를 노린 두 요청은 항상 같은 쪽이 승인"되려면 정렬 key가 입력 순서·HashMap iteration 순서에 의존하면 안 된다. 결정론적 lockstep의 비결정성 원인 1순위가 "비결정적 반복 순서"이므로, barrier 판정에서 `BTreeMap`/명시적 sort key를 쓰고 `HashMap` iteration을 판정 경로에서 배제하라.
- **soft packet에 stale 판단 메타데이터를 payload 계약으로 넣어라.** `source_observed_at`(또는 관측 tick) 같은 필드를 soft 응답에 표준으로 두면 수신 actor가 PDES 보장 없이도 안전하게 무시/재요청할 수 있다. soft는 어떤 동기화 프로토콜에도 묶이지 않는다는 점을 코드 주석/타입으로 분명히.
- **`DeliveryContract { Soft, HardBarrier }`를 payload 수준 enum으로 두는 1안이 합리적.** 크레이트 분리(2안)보다 공통 trace를 유지하기 좋다(decision 002와 일치). 단, hard는 별도 lane(due batch 수집 → 정렬 → 판정)으로 흘러야 하므로 enum만으로 끝나지 않고 PacketRuntime 내부 처리 경로 분기가 따라온다.
- **handler가 만든 새 hard message의 "다음 tick 잔류" 규칙은 곧 barrier 재진입 금지다.** 현재 cycle batch에 다시 들어오지 않게 하는 것이 결정론과 deadlock 회피의 핵심. 이미 `PacketQueue` 규칙으로 표현돼 있으므로, hard lane에서도 "이번 batch는 시작 시점 due분으로 동결"을 깨지 말 것.
- **ChangeEvent/SubscriptionRegistry는 pub/sub로 두되 decoupling을 채널에서 얻어라.** 발행자가 구독자를 직접 모르고 topic+id만 흘리는 현 설계를 유지. 단 ChangeEvent도 다음 tick에 패킷으로 전달되므로(즉시 재전파 X), 구독자는 항상 "한 tick 지연된 뷰"를 본다는 사실을 application 설계에 반영해야 한다(eventual consistency).
- **Ledger는 event sourcing을 부분 적용할 후보, 전면 CQRS는 보류.** Fowler/Azure 가이드대로 회계 귀속(돈 이동)처럼 감사·재현이 중요한 bounded context에만 append-only 이벤트 로그를 쓰고, 시뮬레이션 전체를 event-sourced로 만들지 말 것.
- **Trace는 관측 전용 = optimistic이 아님을 유지.** Trace가 결과에 영향을 주면 안 된다는 규칙은 "rollback/재실행 없는 단일 패스" 모델을 전제로 한다. 향후 Time Warp식 rollback을 검토한다면 Trace의 위치와 GVT-유사 commit 경계부터 재설계해야 한다.

## 미해결 · 검증 필요

- **lookahead를 우리 모델에서 무엇으로 볼 것인가.** `deliver_at`(미래 tick 예약)이 conservative lookahead 역할을 할 수 있는지, 그리고 그것이 향후 멀티스레드/멀티 region 분할 시 안전 진행 폭을 넓혀줄지는 검증 필요. 현재 단일 노드 단일 cycle에선 lookahead 개념이 사실상 tick 경계로 흡수된다(추정).
- **단일 노드에서 optimistic(Time Warp)이 필요한 순간이 오는가.** hard barrier가 대부분의 인과를 처리한다면 rollback/anti-message/GVT의 복잡성은 불필요할 가능성이 높다. 다만 region 병렬화나 대규모 동시 예약에서 barrier 대기 비용이 커지면 재검토 대상(decision 002의 "되돌릴 조건"과 연결). — 의견/검증 필요.
- **결정론적 tie-break key의 정확한 구성.** `(resource_key, priority, requester_id)`로 충분한지, 아니면 arXiv:2105.00069식 "인과 부모 유도 tie-break 값 열"까지 필요한지는 실제 충돌 시나리오로 테스트해 결정해야 한다. priority가 같고 id 충돌이 없도록 entity id 안정성을 먼저 보장해야 함.
- **soft packet 재요청 폭주 제어.** stale 무시 + 재요청 모델은 최악의 경우 같은 정보를 매 tick 다시 묻는 폭주를 부를 수 있다. 재요청 backoff/구독 전환 정책이 필요한지 검증 필요(EIP의 pub/sub로 전환하면 완화 가능).
- **vector clock 불필요 가정의 확인.** 단일 tick + 결정론적 key로 인과 순서가 충분히 표현된다는 가정은 멀티 region이 생기기 전까지만 유효할 수 있다. 분산되면 happened-before의 "동시/인과 구분"이 필요해질 수 있음 — 추정, 검증 필요.
- **부동소수점 결정성.** Physics/Body 갱신이 f32/f64를 쓰면 lockstep 문헌이 경고하는 부동소수점 비결정성이 재현성을 깰 수 있다. 단일 바이너리에선 보통 문제없지만, 멀티 플랫폼 재현(리플레이 공유 등)을 목표한다면 별도 조사 필요.
