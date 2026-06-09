status: reference
scope: research
last_reviewed: 2026-06-09
cluster: G

# 공간 자료구조 & 성능/병렬성

## 한 줄 요약

대규모 도시에서 actor가 `World`를 직접 스캔하지 않고 빠르게 공간/연결 쿼리를 하려면 적절한 공간 인덱스(grid/spatial hash, tree류)와 CSR류 그래프 표현이 필요하고, 이를 병렬화하더라도 **결정론을 깨지 않는 것이 최우선 제약**이라 reduction 순서·부동소수점 비결합성·스케줄 비결정성을 통제해야 한다(많은 결정론 우선 엔진은 fixed-point integer math를 택한다).

## 우리 프로젝트와의 접점

- **World cross-domain index**: actor가 `World` 전체를 선형 스캔하지 않는다는 원칙은 결국 "공간 인덱스 + 패킷 경유 질의"로 받쳐야 한다. 어떤 인덱스(uniform grid / spatial hash / tree)를 쓸지, 그 인덱스를 `World`가 영속 상태로 소유하고 tick마다 어떻게 갱신할지가 직접 설계 결정이다.
- **Network 그래프**: 도로/보행망/전력/상하수도는 여러 entity의 연결을 담는 그래프다. 정적 스냅샷에 강한 CSR과, 도로 건설/철거로 자주 바뀌는 동적 갱신 사이의 트레이드오프가 핵심.
- **결정론적 tick**: 재현성·replay·향후 멀티플레이가 핵심 제약이므로, 병렬화(rayon 등)를 도입하더라도 결과가 thread 수/스케줄에 의존하면 안 된다. 이 문서의 "결정론적 병렬성"·"FP vs fixed-point" 절이 가장 직접적인 접점이다.
- **시간 분할(amortized work)**: 시민/물류 갱신, 경로탐색, 인덱스 재구축을 한 tick에 몰지 않고 여러 tick에 나누는 frame budgeting이 대규모 도시의 비용 평탄화 수단이다. 단, "나누는 방식 자체"도 결정론적이어야 한다.

## 핵심 개념

- **공간 인덱스의 목적별 분류**:
  - *range query*(영역 안 entity), *nearest neighbor / kNN*(가장 가까운 것), *collision broad phase*(잠재 충돌쌍 추리기). 구조마다 잘하는 쿼리가 다르다.
- **uniform grid / spatial hashing**: 공간을 고정 크기 셀로 나누고 좌표를 해시해 셀에 entity를 넣는다. 구조가 단순하고 삽입·삭제·재인덱싱이 싸서 *동적·빈번 갱신*에 강하다. 단, 셀 접근의 메모리 연산이 많아 상수 비용이 높고, entity 크기가 제각각이거나 분포가 치우치면 비효율적이다(같은 크기 객체에 특히 잘 맞음). 〔검증 필요: 우리 도시처럼 분포가 군집적일 때의 셀 크기 튜닝〕
- **quadtree**: 데이터에 적응적으로 사분면 재귀 분할. 밀도가 가변적인 영역에 좋고, *빠르게 바뀌는 데이터*에서 일반적으로 유리하다는 평가가 있다.
- **R-tree / R\*-tree**: 자식 노드의 공간 영역이 겹칠 수 있고 삽입/삭제 시 균형을 유지. *range query와 NN/kNN*에 강하다(특히 kNN에서 quadtree보다 빠른 경향). 삽입 시 어느 사각형을 넓힐지 선택·분할·재균형이 필요해 구조가 복잡하다.
- **k-d tree**: 축 정렬 평면으로 공간을 이분 분할(BSP의 변형). 정적 포인트 집합의 NN에 강하지만 동적 갱신에 약하다.
- **BVH(bounding volume hierarchy)**: *객체*를 겹칠 수 있는 경계 볼륨 계층으로 묶는다(공간 분할이 아니라 원시객체 분할). 빌드가 k-d tree보다 빠르고 수치적으로 더 견고(반올림에 의한 누락 적음). ray tracing의 사실상 표준이며 collision broad phase·근접 쿼리에도 쓰인다.
- **broad phase vs narrow phase**: 충돌은 보통 거친 broad phase(공간 인덱스로 잠재 쌍 추리기) → 정밀 narrow phase(쌍별 정확 검사) 2단계로 한다. 공간 인덱스는 broad phase를 선형 비용에 가깝게 만든다.
- **CSR(compressed sparse row)**: 그래프를 `edge array`(정점 순으로 정렬된 인접 정점들) + `index array`(각 정점의 첫 edge 위치)로 표현. 압축적이고 공간 지역성이 좋아 순회·조회가 빠르다. 단, edge 삽입/삭제가 두 배열의 재구성을 요구해 *동적 그래프에 부적합*하다.
- **adjacency list**: 정점마다 인접 리스트. 갱신이 쉽지만 순회 시 지역성이 CSR보다 떨어진다.
- **동적 그래프 변형**: PCSR(packed CSR), CSR++, GraphTango 등은 CSR의 읽기 성능과 adjacency list의 갱신 용이성을 절충하려는 구조다(PCSR은 삽입/업데이트가 CSR/AL보다 약 3~4배 빠르다고 보고).
- **SoA vs AoS**: AoS는 entity별 필드를 한 struct에 묶고, SoA는 같은 타입의 필드를 별도 연속 배열에 둔다. SoA는 한 종류 컴포넌트만 순회할 때 cache 적중률이 높고 SIMD 자동 벡터화에 유리하다(동일 워크로드에서 5~20배 보고도 있음 — 워크로드 의존, 〔검증 필요〕).
- **ECS archetype**: 같은 컴포넌트 조합을 가진 entity를 한 archetype에 모아 저장. entity의 모든 컴포넌트를 함께 접근할 때 지역성이 좋지만, 한 컴포넌트만 순회하는 시스템에는 cache를 낭비하고 SIMD가 어려워질 수 있다.
- **부동소수점 비결합성**: `(a+b)+c != a+(b+c)`가 흔하다. 합산 순서가 바뀌면 결과 비트가 달라지므로, 병렬 reduction이 비결정적이 되는 근본 원인이다.
- **FP determinism의 깨짐 요인**: compiler/fast-math, x87 vs SSE 차이, AMD vs Intel의 transcendental(sin/cos/tan) 차이, 외부 DLL/드라이버가 FPU rounding/precision 모드를 바꾸는 것 등. 같은 compiler + 같은 instruction set + 같은 빌드 설정이면 결정론을 만들 수 있지만, cross-platform 비트 동일성은 strict IEEE 모드(성능·병렬성 희생)를 요구한다.
- **fixed-point integer math**: 결정론 우선 lockstep 엔진들이 흔히 택하는 대안. 모든 계산을 정수로 해 플랫폼·컴파일러 차이를 제거한다. 단, 서드파티 라이브러리(물리, 경로탐색)를 그대로 쓰기 어렵다는 비용이 있다.
- **frame budgeting / amortized work**: 한 tick에 모든 갱신을 강제하지 않고, 시간 예산(예: 수 ms) 안에서 작업을 여러 frame/tick에 분산. 경로탐색은 time-slice해 중간 상태를 저장하고 다음 tick에 재개하거나, 요청을 배치(예: tick당 N건)로 처리한다.

## 주요 기법 / 알고리즘 / 패턴

- **목적에 맞는 인덱스 선택**:
  - 동적이고 균일 크기 entity의 근접/충돌: uniform grid / spatial hash.
  - 군집·가변 밀도, kNN/range 중심: quadtree 또는 R-tree.
  - 정적 포인트 NN: k-d tree.
  - 객체 묶음 기반 broad phase·근접: BVH.
- **broad/narrow phase 분리**: 공간 인덱스로 후보를 줄이고 정밀 검사를 최소화.
- **CSR + 동적 갱신 전략**: 자주 안 바뀌는 부분은 CSR로 두고, 변경은 (a) 일정 주기마다 CSR 재구축(amortize), 또는 (b) PCSR/CSR++ 같은 동적 변형으로 in-place 갱신. 도로망처럼 *읽기 다수 + 가끔 변경*이면 "build once, query many + 배치 재구축"이 단순하고 결정론적이다.
- **결정론적 병렬 reduction**: 합산을 순서 무관하게 만들거나(reproducible summation: binned/superaccumulator 등), 더 흔히는 *합산 순서를 고정*한다(예: index 순서대로 부분합을 정해진 트리로 합치기). 실무에서는 "순서 고정"이 효율적이고 단순하다.
- **결정론을 유지하는 병렬화 패턴**:
  - 같은 tick 내 시스템을 읽기/쓰기 충돌 없는 단계로 나누고, 각 단계 안에서만 병렬화(double buffering: 이번 tick은 read-only 스냅샷에서 읽고 다음 상태에 쓴다).
  - 병렬 결과를 *결정론적 순서*로 다시 모은다(par_iter로 계산 → entity id/grid cell 순으로 정렬·적용). rayon의 parallel iterator는 "순차 결과와 동일"을 보장하지만, 부수효과(채널 전송, 디스크 쓰기)의 *발생 순서*는 보장하지 않으므로 쓰기는 반드시 결정론적 순서로 재정렬해 적용.
  - command/action을 모았다가 정렬된 순서로 commit(우리 `ActionRequest -> CommitSystem` 흐름과 자연스럽게 맞음).
- **rayon 사용 모델**: `.iter()` → `.par_iter()`로 데이터 병렬화. 콜백은 `Send + Sync + Fn` 요구. 공유 가변 상태는 scoped thread/`join`/`scope`로 안전하게 다룬다. data-race freedom은 타입으로 보장되지만 *결정론*은 보장하지 않는다(별개 문제).
- **frame budgeting**: 시간 예산 기반 time-slicing(경로탐색을 중단·재개), 요청 배치 처리, "freshness를 바쁜 장면에서 유연하게" 두는 설계.
- **공간 인덱스 갱신 amortize**: 인덱스 전면 재구축을 매 tick 대신 N tick마다, 또는 변경된 셀만 incremental update.

## 대표 원천

- Glenn Fiedler, "Floating Point Determinism" — FP 결정론이 언제 가능/불가능한지, fast-math·SSE/x87·transcendental·FPU 모드가 깨는 지점과 cross-platform 시 strict IEEE의 비용 — https://gafferongames.com/post/floating_point_determinism/
- Glenn Fiedler, "Deterministic Lockstep" — 입력만 동기화하는 lockstep과 결정론적 시뮬레이션의 게임 맥락 — https://gafferongames.com/post/deterministic_lockstep/
- Gamasutra/Game Developer, "Cross platform RTS synchronization and floating point indeterminism" — RTS의 cross-platform 동기화에서 FP 비결정성 실무 대응 — https://www.gamedeveloper.com/programming/cross-platform-rts-synchronization-and-floating-point-indeterminism
- "Deterministic Physics in TS: Why I Wrote a Fixed-Point Engine" — 결정론을 위해 fixed-point 엔진을 직접 만든 동기와 트레이드오프 — https://dev.to/shaisrc/deterministic-physics-in-ts-why-i-wrote-a-fixed-point-engine-4b0l
- Demmel & Nguyen 외, "Parallel Reproducible Summation" — 합산 순서와 무관하게 재현 가능한 부동소수점 병렬 합산(binned accumulator) — https://aspire.eecs.berkeley.edu/wp/wp-content/uploads/2014/07/Parallel-Reproducible-Summation.pdf
- "Algorithms for Efficient Reproducible Floating Point Summation" (ACM TOMS) — reproducible summation의 정식 알고리즘 — https://dl.acm.org/doi/pdf/10.1145/3389360
- "Impacts of floating-point non-associativity on reproducibility for HPC and deep learning" — 비결합성이 재현성에 주는 영향 정리 — https://arxiv.org/html/2408.05148v3
- Wheatman & Xu, "Packed Compressed Sparse Row: A Dynamic Graph Representation" — CSR 기반 동적 그래프(PCSR) — https://itshelenxu.github.io/files/papers/pcsr.pdf
- Kelly, "Compressed Sparse Row Format for Representing Graphs" (USENIX ;login:) — CSR 포맷의 직관적 설명 — https://www.usenix.org/system/files/login/articles/login_winter20_16_kelly.pdf
- "Broad Phase Collision Detection Using Spatial Partitioning" (Build New Games) — uniform grid/spatial hash broad phase 구현 가이드 — http://buildnewgames.com/broad-phase-collision-detection/
- Andy Korth, "Collision Detection and Spatial Indexes" — grid/spatial hash의 insert/remove/query/reindex와 상수 비용 논의 — https://kortham.net/posts/collision-detect-and-spatial-indexes/
- pbrt, "Bounding Volume Hierarchies" — BVH 구조와 빌드/순회(권위 있는 렌더링 교재) — https://pbr-book.org/3ed-2018/Primitives_and_Intersection_Acceleration/Bounding_Volume_Hierarchies
- "An evaluation of Kd-Trees vs BVH acceleration structures in modern CPU architectures" — k-d tree vs BVH 빌드/순회 트레이드오프 평가 — https://www.scielo.sa.cr/scielo.php?script=sci_arttext&pid=S0379-39822023000200086
- Niko Matsakis, "Rayon: data parallelism in Rust" — rayon 설계 의도와 par_iter 모델 — https://smallcultfollowing.com/babysteps/blog/2015/12/18/rayon-data-parallelism-in-rust/
- rayon docs.rs — par_iter API와 data-race freedom 보장 — https://docs.rs/rayon/latest/rayon/
- Red Hat Developer, "How Rust makes Rayon's data parallelism magical" — Send/Sync가 어떻게 병렬 안전을 타입으로 강제하는지 — https://developers.redhat.com/blog/2021/04/30/how-rust-makes-rayons-data-parallelism-magical
- rstar (R\*-tree for Rust) — n차원 R\*-tree 공간 인덱스 crate — https://docs.rs/rstar/ , repo https://github.com/georust/rstar
- petgraph — Rust 그래프 자료구조/알고리즘 crate — https://crates.io/crates/petgraph
- Havok, "Asynchronous Navigation Processing: Stable AI Pathfinding" — 시간 예산 기반 navigation 작업 분산(frame budgeting) — https://www.havok.com/blog/asynchronous-navigation-processing/
- "Data-Oriented Design for Games: Complete ECS Architecture Guide" — SoA/AoS·archetype 메모리 레이아웃 개관 — https://generalistprogrammer.com/tutorials/data-oriented-design-games-complete-architecture-guide

## 우리 코드에 주는 시사점

- **인덱스 1차 선택은 uniform grid / spatial hash**. 도시는 entity가 자주 움직이고(시민/차량) 삽입·삭제·재인덱싱이 빈번하므로, 구조가 단순하고 동적 갱신이 싼 grid가 첫 후보다. NN/range가 중요해지면 부분적으로 quadtree/R-tree(`rstar`)를 검토. 인덱스는 `World`가 영속 상태로 소유하고, commit 단계 이후 결정론적으로 갱신한다. 〔검증 필요: 셀 크기, 그리고 차량처럼 셀보다 큰 객체 처리〕
- **"actor가 World를 스캔하지 않는다"는 곧 인덱스 계약**이다. actor는 위치 기반 질의(이 셀/반경 안의 X)를 패킷으로 보내고, 인덱스가 답한다. 인덱스 질의 결과의 *순서*도 결정론적이어야 하므로(예: entity id 오름차순) 반환을 정렬한다.
- **Network 그래프는 CSR + 배치 재구축**이 출발점으로 단순하고 결정론적이다. 도로망은 읽기(경로탐색)가 많고 변경(건설/철거)은 가끔이므로, 변경을 모아 tick 경계에서 CSR을 재빌드한다. 변경 빈도가 높아지면 PCSR류를 검토. petgraph는 프로토타이핑엔 좋지만 결정론·레이아웃 통제가 필요하면 자체 CSR을 둘 가치가 있다.
- **병렬화는 "단계 분리 + 결정론적 commit"으로**. 같은 tick 안에서 read-only 스냅샷을 병렬로 읽어 `ActionRequest`/`Command`를 만들고(rayon `par_iter`), 그 명령들을 *고정 순서*(entity id, 그 다음 명령 종류 등)로 정렬해 `CommitSystem`에서 순차 적용한다. 우리의 `ActionRequest -> CommitSystem -> Command` 흐름은 이 패턴과 잘 맞는다.
- **합산/집계는 순서 고정**. 전력/수도 수급, 인구 통계 같은 reduction은 병렬로 부분합을 내더라도 *결정된 트리/index 순서*로 합쳐야 한다. fixed-point integer로 두면 합산 순서 자체가 결과에 영향이 없어(정수 합은 결합적) 결정론 부담이 크게 준다.
- **fixed-point을 진지하게 고려**. 결정론이 핵심 제약이고 향후 멀티플레이/replay를 노린다면, 위치·속도 등 시뮬레이션 상태를 f32/f64 대신 fixed-point integer로 두는 선택이 cross-platform 재현성 위험을 근본적으로 줄인다. 렌더용 f32 변환은 snapshot builder에서만 한다. 〔검증 필요: 코어 전반 도입 비용 vs 단계적 도입〕
- **frame budgeting을 tick 결정론 안에서**. 경로탐색·인덱스 재구축을 여러 tick에 분산할 때, "어떤 작업을 이번 tick에 처리하는가"의 선택 기준이 결정론적이어야 한다(예: 요청 id 순, 라운드로빈). 시간(ms) 기준 컷오프는 비결정적이므로 코어 시뮬레이션에는 부적합하고, *작업 건수/우선순위* 기준으로 나눈다.

## 미해결 · 검증 필요

- 우리 entity 분포(군집적, 도로 따라 분포)에서 uniform grid의 셀 크기와, 셀보다 큰 객체(차량 대열, 건물)의 다중 셀 등록 처리 방법. 〔검증 필요〕
- rayon 도입 시 thread pool 크기/스케줄이 결과에 *절대* 영향 없음을 어떻게 테스트로 강제할지(같은 입력에 대해 1-thread vs N-thread 결과 비트 동일성 회귀 테스트). 〔검증 필요〕
- fixed-point 전면 도입 vs 부분 도입의 경계: 어디까지 정수로, 어디서 렌더용 float로 변환할지. 삼각함수/제곱근 등 초월함수를 fixed-point에서 어떻게 결정론적으로 제공할지(LUT, CORDIC). 〔검증 필요〕
- Network가 여러 종류(도로/보행/전력/상하수도)일 때 단일 CSR로 통합할지 망별 분리 인덱스로 둘지, cross-domain index와의 관계. 〔검증 필요〕
- SoA/ECS(예: 향후 bevy ECS나 자체 SoA) 도입이 결정론적 iteration 순서를 보장하는지(archetype 이동 시 순서 변동 가능성). 〔검증 필요〕
- reproducible summation(binned accumulator)을 도입할 가치가 있는 지점이 실제로 있는지, 아니면 fixed-point + 순서 고정으로 충분한지. 〔검증 필요〕
