status: reference
scope: research
last_reviewed: 2026-06-09
cluster: F

# 경제·사회 모델링 & 원장(ledger)

## 한 줄 요약

소프트웨어 double-entry ledger는 "balance를 저장하지 않고 immutable transaction에서 도출한다"는 원칙으로 우리 ledger-first 설계와 정확히 일치하며, 게임 경제(Victoria 3, SimCity RCI, Anno/Factorio, MMO sink/faucet)와 학술적 ACE/microsimulation은 "행동은 단순화하고 회계 귀속은 정확하게"라는 우리 원칙을 검증하거나 반례를 제공한다.

## 우리 프로젝트와의 접점

`economic-entity-foundation` 설계의 핵심 가정들이 외부 권위 원천과 어떻게 맞물리는지:

- **ledger-first / balance 도출**: Modern Treasury "Accounting for Developers" 계열 글은 우리 Phase 2 결정(cash balance는 ledger 적용 결과로만 변함, profit은 저장값이 아니라 summary로 계산)과 동일한 결론에 독립적으로 도달한다. 이건 우리만의 직관이 아니라 fintech 업계 표준 패턴이라는 점이 확인됨.
- **LedgerReason 분류 → tax-ready summary**: 우리 `LedgerReason`(Wage/Rent/ConsumerPurchase/...)으로 나중에 과세표준을 집계하려는 설계는, tax-benefit microsimulation(EUROMOD/UKMOD)에서 "fiscal unit 확정 → income concept(earnings/tax-base) 집계 → rate/band 적용"으로 분리하는 구조와 직접 대응한다. 우리 `TaxFilingUnit` = 그들의 fiscal/tax unit.
- **Household/Company/Lease/Employment 돈 흐름**: Citybound의 household 단위 시뮬레이션과 economy/land_use/transport/planning 도메인 분리는 우리가 참고한 원본이며, 본 조사에서 그 설계 의도(household가 resource inventory를 들고 micro-economic goal로 행동)를 재확인했다.
- **결정론적 경제 tick + market clearing 회피**: Victoria 3가 full equilibrium(tâtonnement) 대신 "snapshot 후 부족분을 생성/소멸시키는 open economy"를 택한 이유(100,000+ iteration에서 liquidity trap/economic collapse 회피)는, 우리가 결정론적 tick에서 시장 청산 알고리즘을 도입할지 결정할 때 핵심 trade-off 자료다.

## 핵심 개념

### Double-entry / immutable append-only ledger

- **Account**: 추적하고 싶은 "분리된 가치 풀(segregated pool of value)". balance를 직접 mutate하지 않는다.
- **Transaction / Entry**: transaction은 account balance에 영향을 주는 atomic event이며 최소 2개의 entry(자금 출처 source / 사용처 use)를 가진다. 각 entry는 transaction과 account를 참조한다.
- **Debit / Credit normal**:
  - debit normal = assets, expenses (debit으로 증가).
  - credit normal = liabilities, equity, revenue (credit으로 증가).
- **불변 규칙**: ledger는 append-only. 오류는 덮어쓰지 않고 **보정 transaction(correcting/reversing entry)**으로 고친다. 덮어쓰기는 audit trail을 파괴하므로 금지.
- **balance 도출**: balance = 누적 entry의 합. 캐싱하더라도 transaction이 source of truth.
- **무결성 등식**: 전체 credit normal 잔액 합 = 전체 debit normal 잔액 합 → "돈이 생성/소멸되지 않았다"를 보장.
- **idempotency / concurrency**: 중복 transaction 방지를 위한 idempotency key, 동시 쓰기 충돌은 optimistic locking(version 비교)으로 제어 — 우리 deterministic single-queue tick에서는 동시성 문제가 약하지만, idempotency(같은 packet 재처리 방지) 개념은 직접 적용 가능. (우리 맥락에서의 적용은 검증 필요)

### Agent-based computational economics (ACE)

- 경제를 자율 상호작용 agent의 진화 시스템으로 보는 bottom-up "culture-dish" 접근. 초기 조건에서 출발해 agent가 반복 상호작용/학습하며 거시 패턴이 emergent하게 나온다.
- 우리 Person/Household/Company의 micro 행동에서 도시 경제가 emergent하게 나오는 모델은 ACE 계열. 단, ACE의 핵심 난제는 **재현성/검증(empirical validation)**과 **non-convergence** — 결정론적 tick은 재현성 문제를 구조적으로 해결한다.

### 게임 경제 모델

- **Victoria 3 (open economy)**: 생산/소비가 실제 재고 가용성과 무관하게 supply/demand를 만들고, 단일 national market에 buy/sell order로 pooling. 가격은 order 불균형으로 결정(base price의 25%~175% 범위로 변동). buy/sell이 안 맞으면 차액(과 그에 대응하는 화폐 가치)을 시뮬레이션이 생성/소멸시킨다 — 명시적으로 conservation을 깬다. pop은 base/market price를 보지 않고 wealth/size/weight로 소비량 결정.
- **SimCity RCI**: Residential/Commercial/Industrial 수요의 순환 피드백. 일자리(C/I)가 주거 수요를 만들고, 거주민/부가 상업 수요를 만든다. 추상적 demand index 모델(개별 화폐 흐름이 아니라 desire 지표).
- **Anno / Factorio (생산 체인)**: building 내부에 input/output 저장소. input이 차야 생산 시작, output이 차면 정지. logistics(cart/train)가 병목. raw → semi-finished → finished의 lead time과 물류가 핵심 재미.
- **money sink / faucet 밸런싱**: faucet(quest reward, loot)은 화폐 주입, sink(repair, fee, auction cut 5~15%)는 회수. 불균형 시 hyperinflation. 경제 건강은 stock(총량)만이 아니라 velocity(유통 속도). 누진세/diminishing returns로 wealth 불평등 억제.

### 시장 청산(market clearing)

- **tâtonnement (Walras)**: Walrasian auctioneer가 가격을 announce → agent가 수요 공개 → 초과수요면 가격↑, 초과공급이면 가격↓ → 청산까지 반복.
- **수렴 조건**: weak gross substitutes(WGS) 가정 하에 수렴 보장. Leontief 효용(완전 보완재)에서는 Scarf의 반례로 수렴 실패 가능.
- 게임에서 full tâtonnement은 비용이 크고 발산 위험이 있어, Victoria 3처럼 1-pass snapshot으로 우회하는 게 일반적.

### 미시 시뮬레이션 / 과세표준 집계

- tax-benefit MSM(EUROMOD 등)은 (1) fiscal unit(individual/family/household) 확정 → (2) aggregate income concept(earnings, total benefits, tax-base) 정의 → (3) rate/band/threshold 적용 순서로 모듈화. 우리 Phase 6 "TaxSummary는 ledger를 바꾸지 않는 관측용"과 동형.

## 주요 기법 / 알고리즘 / 패턴

- **Event-sourcing 스타일 ledger**: state(balance) = fold(transaction log). 우리 `LedgerTransaction{from,to,amount,reason,tick}`가 그대로 event log. balance/profit은 reduce로 계산.
- **Correcting entry over mutation**: 잘못된 transaction을 지우지 않고 reversal transaction 추가. 결정론적 replay/디버깅과 trace 관측에 유리.
- **Idempotency key**: 같은 논리적 이벤트(예: 동일 tick의 같은 PayRentDue)가 두 번 적용되지 않도록 키로 가드. 우리 packet 재처리 규칙(같은 cycle 재처리 금지)과 결합 가능.
- **Two-sided posting enforcement at app layer**: "sum(debit) == sum(credit)" 불변식을 commit 전에 검증. 우리 `systems::ledger::apply_transaction`이 이 검증 지점.
- **Demand index (SimCity)**: 화폐를 안 옮기고 추상 지표로 수요를 표현. 우리는 반대로 ledger-first(실제 돈 이동)지만, 개발/zoning hook의 "어디에 무엇을 지을지" 신호로는 RCI식 index가 보조적으로 유용할 수 있음.
- **Snapshot market (Victoria 3)**: tick마다 aggregate supply/demand로 가격 1회 산정 → 거래를 화폐 조정으로 즉시 결제, 재고 미보유. conservation을 의도적으로 깨서 안정성 확보.
- **Substitution baskets**: 한 need 안에서 대체재(Grain↔Fruit) 비중을 market share/weight로 결정해 flip-flop 회피.
- **Tâtonnement / auction iteration**: 가격을 반복 조정해 청산. WGS면 수렴, 보완재 강하면 발산 — 결정론적 tick에서 채택 시 수렴/반복 횟수 상한 설계 필요.
- **Money sink/faucet ledger 분류**: faucet/sink를 LedgerReason의 from/to가 "외부(world/null)"인지로 구분하면, conservation 위반(돈 생성/소멸)을 명시적으로 추적 가능.

## 대표 원천

- Modern Treasury — "Accounting for Developers, Part I" — 개발자 관점의 double-entry 핵심(account=가치 풀, balance는 transaction 합으로 도출, debit/credit normal). — https://www.moderntreasury.com/journal/accounting-for-developers-part-i
- Modern Treasury — "How to Scale a Ledger, Part V: Immutability and Double-Entry" — ledger 확장성의 두 축으로 immutability와 double-entry를 설명. — https://www.moderntreasury.com/journal/how-to-scale-a-ledger-part-v
- Modern Treasury — "Enforcing Immutability in your Double-Entry Ledger" — append-only/보정 entry 원칙. — https://www.moderntreasury.com/journal/enforcing-immutability-in-your-double-entry-ledger
- Modern Treasury — "Designing the Ledgers API with Concurrency Control" — optimistic locking과 idempotency로 동시 쓰기 제어. — https://www.moderntreasury.com/journal/designing-ledgers-with-optimistic-locking
- Griffin — "Building an immutable bank" — 은행 코어를 immutable ledger로 짓는 실무 설계 글. — https://griffin.com/blog/the-immutable-bank
- "On Double-Entry Bookkeeping: The Mathematical Treatment" (arXiv 1407.1898) — 복식부기의 군론적/수학적 정식화(균형 등식의 근거). — https://arxiv.org/pdf/1407.1898
- L. Tesfatsion — "Agent-Based Computational Economics" surveys (Iowa State) — ACE의 정의/연구영역/검증 이슈 정리. — https://faculty.sites.iastate.edu/tesfatsi/archive/tesfatsi/surveys.htm
- Tesfatsion — "Agent-Based Computational Economics: Growing Economies From the Bottom Up" (Artificial Life) — bottom-up 경제 시뮬레이션 입문 논문. — https://dl.acm.org/doi/10.1162/106454602753694765
- Game Developer — "Deep Dive: Modeling the global economy in Victoria 3" — open economy/snapshot market/equilibrium 회피 trade-off를 리드 디자이너가 설명. — https://www.gamedeveloper.com/design/deep-dive-modeling-the-global-economy-in-victoria-3
- Victoria 3 Wiki — "Market" / "Needs" — pop이 wealth/weight로 소비를 정하고 가격은 buy/sell order 불균형(25~175%)으로 정해지는 메커니즘. — https://vic3.paradoxwikis.com/Market , https://vic3.paradoxwikis.com/Needs
- StrategyWiki — "SimCity 4 / Zoning and Demand" — RCI 수요의 순환 피드백 설명. — https://strategywiki.org/wiki/SimCity_4/Zoning_and_Demand
- Anno 1800 Wiki — "Production chains" — input/output 저장소·logistics 기반 생산 체인. — https://anno1800.fandom.com/wiki/Production_chains
- Wikipedia — "Gold sink" — money sink/faucet과 인플레이션 통제 개념. — https://en.wikipedia.org/wiki/Gold_sink
- Machinations.io — "What is game economy inflation..." — faucet/sink 균형과 인플레이션 예측/통제. — https://machinations.io/articles/what-is-game-economy-inflation-how-to-foresee-it-and-how-to-overcome-it-in-your-game-design
- "The WALRAS Algorithm: A Convergent Distributed Implementation of General Equilibrium" — 분산 tâtonnement식 시장 청산 알고리즘. — https://dl.acm.org/doi/abs/10.1023/A:1008654125853
- "Fast-Converging Tatonnement Algorithms..." — tâtonnement 수렴 속도/조건 분석. — https://scispace.com/pdf/fast-converging-tatonnement-algorithms-for-one-time-and-1od0runt98.pdf
- International Journal of Microsimulation — "Towards a multi-purpose framework for tax-benefit microsimulation: Lessons from EUROMOD" — fiscal unit/tax-base/rate-band 모듈 분리 설계. — https://microsimulation.pub/articles/00016
- Anselm Eickhoff — "Citybound" — household 단위 micro 시뮬레이션과 도메인 분리(원본 참고 대상). — https://aeplay.org/citybound

## 우리 코드에 주는 시사점

- **balance 비저장 원칙 재확인**: `Account`에 mutable balance를 캐싱하더라도 source of truth는 `LedgerTransaction` 합이어야 한다. 캐시는 fold 결과의 memo일 뿐, 직접 set 금지. profit/소득도 동일하게 summary로 도출 — 이미 Phase 5/6 설계가 이 방향이며 외부 표준과 일치.
- **보정은 reversal로**: 결정론적 replay와 trace 관측을 위해, 잘못 적용된 transaction은 삭제/수정하지 말고 reversal transaction을 append. `LedgerReason`에 향후 `Correction`/`Reversal` 추가를 고려(검증 필요).
- **two-sided 불변식을 system 경계에서 검증**: `systems::ledger::apply_transaction`이 commit 전에 from/to/amount 일관성과 (도입 시) sum(debit)==sum(credit)을 assert. 도메인 객체(Lease/Household)는 절대 직접 balance를 바꾸지 않는다는 기존 규칙과 정합.
- **conservation 위반의 명시화**: 게임에서 돈을 생성/소멸시켜야 할 때(초기 자본 주입 OwnerContribution, 또는 Victoria식 차액 처리)는 반드시 from/to 한쪽을 "외부 entity(world sink/faucet)"로 두어 ledger에 기록 → 사라진 돈을 audit 가능. 우리 `OwnerContribution`이 이미 faucet 성격. money sink용 reason(예: `ExternalSink`)도 분류 후보(검증 필요).
- **idempotency를 packet 재처리 규칙과 결합**: "같은 cycle 재처리 금지"에 더해, 경제 packet에 (entity, due_tick, reason) 기반 idempotency 가드를 두면 중복 임금/임대료 지급을 구조적으로 방지.
- **시장 청산은 도입을 미루고 snapshot부터**: 초기에는 tâtonnement 같은 반복 청산을 피하고, Victoria식 1-pass snapshot(또는 단순 고정가 거래)로 시작. 결정론을 깨지 않으려면 반복 알고리즘 도입 시 iteration 상한과 tie-break 규칙을 명시해야 함.
- **tax-ready summary = MSM의 income-concept 집계**: `TaxSummary`를 만들 때 EUROMOD식 분리를 따른다 — (1) fiscal unit = `TaxFilingUnit`, (2) income concept = LedgerReason별 집계(wage income, rental income, business revenue - deductible expense), (3) rate/band는 Phase 7까지 미적용. summary는 ledger를 절대 수정하지 않는다(Phase 6 완료 기준과 일치).
- **RCI식 demand index는 보조 신호로만**: 실제 돈 흐름은 ledger-first로 두되, `development`/zoning hook에서 "어디에 무엇을 지을지"를 정할 때는 SimCity식 추상 demand index를 별도 관측값으로 둘 수 있다(ledger와 분리).

## 미해결 · 검증 필요

- **결정론적 tick에서 시장 가격을 어떻게 정할 것인가**: 고정가 → snapshot(Victoria식) → tâtonnement 중 어디까지 갈지. snapshot이 conservation을 의도적으로 깨는 것이 우리 "돈의 귀속이 뒤틀리지 않아야 한다" 원칙과 충돌하는지 검토 필요. (우리는 차액을 외부 entity로 기록하면 양립 가능하다고 보지만 검증 필요)
- **balance 캐시 vs 매 tick 재계산 성능**: transaction log 전체 fold는 도시 규모가 커지면 비쌈. 스냅샷 balance + 증분 적용(running balance)과 결정론/replay 정합성을 어떻게 유지할지. (검증 필요)
- **idempotency key의 구체 형태**: 우리 single-queue 결정론 모델에서 정말 필요한지, 아니면 packet 스케줄링만으로 충분한지. (검증 필요)
- **profit 정의의 회계적 정합**: "ledger summary로 profit 계산"이 cash-basis인지 accrual-basis인지. rent/wage가 due되는 시점과 지급 시점이 다르면 accrual 개념(receivable/payable)이 필요해질 수 있음. 초기에는 cash-basis로 충분한지 결정 필요.
- **생산 체인의 깊이**: Anno/Factorio식 다단계 생산(raw→semi→finished)을 ResourceCategory로 얼마나 깊게 모델링할지, 아니면 Victoria식 추상 good pool로 갈지. 물류(이동 시간/병목)를 경제 tick에 포함할지 mobility 도메인과의 경계 재검토 필요.
- **double-entry를 우리 transaction에 그대로 적용할지**: 현재 `LedgerTransaction{from,to,amount}`는 사실상 단일 전이(transfer)로, 정식 double-entry의 다중 entry보다 단순하다. tax/depreciation/dividend가 들어오면 multi-leg transaction(여러 entry)이 필요해질 수 있어, 자료구조를 transfer-기반에서 entry-list 기반으로 진화시킬지 결정 필요.
