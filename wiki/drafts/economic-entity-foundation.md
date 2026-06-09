# Economic Entity Foundation

status: draft
scope: simulation domain
last_reviewed: 2026-06-08

세금은 경제 위에 얹히는 레이어다. 세금 없이도 임금, 임대료, 소비, 생산, 파산이 돌아야 하고, 나중에 세금을 추가했을 때 돈의 귀속과 과세표준이 뒤틀리지 않아야 한다.

핵심 원칙:

> 행동은 단순화하고, 회계 귀속은 정확하게 둔다.

## Target Shape

```text
Person
  실제로 이동하고 일하는 개인.

HouseholdMember
  Person이 Household 안에서 가지는 경제적 역할.

Household
  생활, 소비, 주거, 공유 예산의 단위.

TaxFilingUnit
  개인소득세를 나중에 얹기 위한 신고 단위.
  초기에는 Household마다 하나로 만들어도 된다.

Company
  고용, 생산, 매출, 비용, 이익의 단위.

Government
  서비스 운영자이자 미래 세금 수취자.

Building / BuildingUnit
  소유 가능한 물리 자산과 임대 가능한 공간.

Lease
  tenant가 unit을 쓰고 landlord에게 rent를 내는 계약.

Account / Ledger
  모든 돈 이동의 원천 기록.
```

## Domain Module Boundaries

Citybound는 `economy`, `land_use`, `transport`, `planning` 같은 도메인 모듈을 먼저 나누고, 각 도메인 안에서 actor와 message를 등록한다. 이 방향은 가져오되, Kay codegen과 trait-object식 household 계층은 그대로 옮기지 않는다.

현재 구현 방향:

- `city-sim-core`는 `SimulationPacket` 하나를 단일 packet queue에 태운다.
- 도메인별 동작은 `SimulationPacketHandler`에 수동 등록한다.
- actor/domain object는 직접 `Packet<SimulationPacket>`을 만들 수 있다.
- actor/domain object는 packet을 queue에 넣거나 `World`를 직접 바꾸지 않는다.
- 자동 message 변환, macro, codegen은 아직 도입하지 않는다.
- handler가 만든 새 packet은 같은 cycle에서 바로 재처리하지 않고 다음 due cycle까지 queue에 남긴다.

예:

```text
SimulationPacket::NavigationQuery
  -> NavigationSystem
  -> SimulationPacket::NavigationPacket
  -> ApplicationMailboxSystem

future SimulationPacket::Economy(PayRentDue)
  -> RentSystem
  -> Ledger transaction
```

현재 actor message factory:

```text
Person::ask_navigation(...)
  -> SimulationPacket::NavigationQuery

Lease::pay_rent_due(...)
  -> SimulationPacket::Economy(PayRentDue)

Employment::pay_wage_due(...)
  -> SimulationPacket::Economy(PayWageDue)
```

우리 쪽 기본 모듈 경계:

```text
city-sim-core/src/
  world.rs
    World root, id allocation, cross-domain indexes.

  domain/
    population/
      Person, Household, HouseholdMember, TaxFilingUnit.

    economy/
      EconomicEntityId, Account, Ledger, Company, Employment,
      market/resource summaries, future tax-ready summaries.

    land_use/
      Place, Building, BuildingUnit, Lease, zoning/development hooks.

    mobility/
      Location, roads, trips, navigation-facing domain types.

    government/
      Government, budgets, city services, future TaxPolicy.

  systems/
    ledger.rs
      Validated money movement.

    rent.rs
      Lease-based periodic rent transfer.

    payroll.rs
      Company -> household/person wage transfer.

    production.rs
      Company resource conversion and sales.

    development.rs
      Building/unit creation and occupancy changes.

  applications/
    navigation, market info, future city service apps.

  packets/
    domain packet payloads and routing ids.
```

`World`는 모든 영속 상태를 소유하지만, 도메인 규칙을 직접 구현하지 않는다. 예를 들어 `World`가 `pay_rent()`를 직접 알면 안 되고, `rent` system이 `Lease`, `Account`, `Ledger`를 읽고 검증된 transaction을 만든다.

## Responsibility Rules

### `population`

책임:

- 사람이 누구인지 표현한다.
- 누가 어느 household에 속하는지 표현한다.
- 가구의 생활 단위와 신고 단위의 연결을 보존한다.

포함:

- `Person`
- `Household`
- `HouseholdMember`
- `TaxFilingUnit`

미포함:

- 임금 지급 규칙.
- 회사 이익 계산.
- 건물 임대료 계산.
- 세금 산정.

### `economy`

책임:

- 돈의 주체와 돈 이동 기록을 표현한다.
- 회사가 고용, 매출, 비용, 이익을 가질 수 있게 한다.
- 세금 없이도 taxable summary를 만들 수 있는 ledger category를 보존한다.

포함:

- `EconomicEntityId`
- `Account`
- `LedgerTransaction`
- `LedgerReason`
- `Company`
- `Employment`
- `ResourceCategory`

미포함:

- 건물의 물리 위치.
- 도로/이동 경로.
- 구체 세율과 납부 로직.

### `land_use`

책임:

- 토지와 건물의 사용 가능성을 표현한다.
- 건물 소유자와 임대 가능한 unit을 표현한다.
- `Lease`로 tenant와 landlord 관계를 명시한다.

포함:

- `Place`
- `Building`
- `BuildingUnit`
- `Lease`
- `ZoneKind`

미포함:

- tenant의 돈이 충분한지 판단하는 ledger 적용.
- 회사 생산 로직.
- 시민 이동 로직.

### `mobility`

책임:

- 시민과 물류가 어디에 있고 어떻게 이동하는지 표현한다.
- 길찾기, trip, road network의 입력을 제공한다.

포함:

- `Location`
- `RoadNode`
- `RoadEdge`
- `Trip`
- navigation query/response domain types

미포함:

- 사람이 왜 이동하려는지에 대한 경제 의사결정.
- rent, wage, tax 계산.

### `government`

책임:

- 도시 서비스, 예산, 정책 주체를 표현한다.
- 미래 세금 정책과 수취 계좌의 위치가 된다.

포함:

- `Government`
- `ServiceBudget`
- future `TaxPolicy`
- future `TaxAuthority`

미포함:

- 과세표준 원천 계산.
- 개인/회사/건물 원천 상태.

## Cross-Domain Dependency Direction

도메인끼리 무작정 서로 참조하지 않는다. id 참조는 허용하고, 규칙 실행은 system이 담당한다.

```text
population -> economy ids
  Household has AccountId.
  HouseholdMember references EmploymentId.

economy -> population ids
  Employment references PersonId or HouseholdMemberId.

land_use -> economy ids
  Building.owner is EconomicEntityId.
  Lease.tenant and Lease.landlord are EconomicEntityId.

mobility -> land_use ids
  Location can point to PlaceId or BuildingUnitId.

government -> economy ids
  Government has revenue AccountId.

systems -> all needed domain ids
  Systems are where cross-domain rules live.
```

허용하지 않을 것:

- `Company`가 직접 `Building`을 변경한다.
- `Household`가 직접 `Ledger` balance를 변경한다.
- `Person` brain이 `World.companies`나 `World.buildings`를 스캔한다.
- `Lease`가 스스로 돈을 이동시킨다.

## Non-Goals For The Foundation

초기 경제 기반에서는 아래를 구현하지 않는다.

- 개인소득세, 법인세, 재산세 산정.
- 세율 UI.
- 공제, 세액공제, 감가상각, 배당, 이자.
- 실제 신고서 또는 납부 기한 모델.
- 복잡한 회사 형태별 세법.

다만 타입 이름과 돈 흐름은 이 기능들이 나중에 올라올 수 있게 둔다.

## Phase 0 - Separate People From Economy

목표: 현재 `Person` 중심 출퇴근 스파이크에서 `Person`을 이동 actor로 좁히고, 가구/직장/세금 상태를 별도 도메인으로 빼낼 준비를 한다.

TODO:

- [x] `Person`은 이동, 위치, 의도, 앱 mailbox만 소유하도록 경계를 정한다.
- [ ] `home`과 `work`를 `Person`의 직접 필드에서 장기적으로 제거할 migration note를 남긴다.
- [x] 렌더링 snapshot은 `RenderPerson` 이름을 유지한다.

완료 기준:

- `Person`은 "움직이는 개인 actor"이고, 가구/직장/세금 상태는 직접 소유하지 않는다는 경계가 문서와 코드에서 드러난다.

## Phase 1 - Household And Membership

목표: 개인과 가구를 분리하고, 세금 없이도 생활 단위를 표현한다.

TODO:

- [x] `HouseholdId`와 `Household`를 추가한다.
- [x] `HouseholdMember`를 추가하고 `PersonId`를 참조하게 한다.
- [x] `Household`는 `members`, `account`, `home_lease`만 최소 필드로 시작한다.
- [ ] 현재 `Person.home`은 임시 compatibility로 두되, 새 로직은 `Household.home_lease`를 우선 보게 한다.
- [ ] 한 household에 여러 person이 있어도 deterministic tick 결과가 고정되는 테스트를 만든다.

완료 기준:

- "누가 이동하는가"는 `Person`, "누가 같이 사는가"는 `Household`, "그 관계 안의 역할"은 `HouseholdMember`로 분리된다.

## Phase 2 - Accounts And Ledger

목표: 돈 이동을 먼저 정확하게 기록한다. 이 단계가 세금보다 우선이다.

TODO:

- [x] `AccountId`와 `Account`를 추가한다.
- [x] `LedgerTransaction`을 추가한다.
- [x] 모든 transaction에 `from`, `to`, `amount`, `reason`, `tick`을 기록한다.
- [x] cash balance는 ledger 적용 결과로만 바뀌게 한다.
- [x] `LedgerReason`은 세금 없이 시작하되, 미래 과세표준을 만들 수 있게 분류한다.

초기 reason 후보:

```rust
pub enum LedgerReason {
    Wage,
    Rent,
    ConsumerPurchase,
    BusinessPurchase,
    OperatingExpense,
    OwnerContribution,
}
```

완료 기준:

- 임금, 임대료, 소비 지출을 모두 같은 ledger 경계로 기록할 수 있다.
- 돈이 사라지는 경우와 다른 주체에게 이동하는 경우가 명확히 구분된다.

## Phase 3 - Economic Entities

목표: 계약과 계좌의 주체를 일반화한다.

TODO:

- [x] `EconomicEntityId`를 추가한다.
- [ ] `Household`, `Company`, `Government`를 economic entity로 다룰 수 있게 한다.
- [x] `LegalEntity`와 `AccountHolder` trait을 추가한다.
- [x] `Person`은 기본적으로 `EconomicEntity`에 넣지 않는다.
- [ ] 시스템은 구체 타입 대신 `EconomicEntityId`와 account lookup을 사용하게 한다.

초기 trait 형태:

```rust
pub trait LegalEntity {
    fn entity_id(&self) -> EconomicEntityId;
    fn legal_name(&self) -> &str;
}

pub trait AccountHolder: LegalEntity {
    fn account_id(&self) -> AccountId;
}
```

완료 기준:

- `Household -> Company`, `Company -> Household`, `Company -> Government` 같은 돈 이동을 같은 방식으로 표현할 수 있다.

## Phase 4 - Buildings, Units, And Leases

목표: rent를 money sink가 아니라 계약 기반 cash flow로 만든다.

TODO:

- [ ] `Building.owner: EconomicEntityId`를 추가한다.
- [ ] `BuildingUnit`을 추가한다.
- [ ] `Lease`를 추가한다.
- [ ] 주거 lease와 사업 lease를 같은 구조로 표현한다.
- [ ] rent payment system은 `Lease.tenant`에서 `Lease.landlord`로 돈을 이동시킨다.
- [ ] tenant에게는 `Rent` expense, landlord에게는 rental income이 될 수 있게 ledger reason을 보존한다.

완료 기준:

- 회사가 건물 unit을 빌리고, 건물 소유자가 임대료를 받는 흐름이 세금 없이도 동작한다.
- 나중에 재산세를 얹을 때 payer는 `Building.owner`로 찾을 수 있다.

## Phase 5 - Companies And Employment

목표: 회사가 임금을 지급하고 생산/비용/수익을 가진다.

TODO:

- [ ] `CompanyId`와 `Company`를 추가한다.
- [ ] `Employment`를 추가해 `Person` 또는 `HouseholdMember`와 `Company`를 연결한다.
- [ ] wage payment를 ledger transaction으로 처리한다.
- [ ] 회사의 최소 비용은 `wage`, `rent`, `business_purchase`로 둔다.
- [ ] 회사의 최소 수입은 `consumer_purchase` 또는 `business_sale`로 둔다.
- [ ] profit은 별도 저장값보다 ledger summary로 계산한다.

완료 기준:

- 회사는 매출이 높아도 임금과 임대료 때문에 적자가 될 수 있다.
- 고용 상태가 가구 소득과 주거 지불능력에 영향을 준다.

## Phase 6 - Tax-Ready Summaries

목표: 세금은 아직 걷지 않지만, 과세표준을 계산할 수 있는 summary를 만든다.

TODO:

- [ ] `TaxFilingUnit` 타입을 추가한다.
- [ ] 초기에는 `Household`마다 하나의 `TaxFilingUnit`을 만든다.
- [ ] 개인 과세표준 후보: wage income + rental income.
- [ ] 회사 과세표준 후보: business revenue - deductible business expenses.
- [ ] 재산세 과세표준 후보: building assessed value.
- [ ] `TaxSummary`는 관측/디버그용으로만 만들고 ledger를 바꾸지 않는다.

완료 기준:

- 세금 납부 transaction 없이도 "지금 세금을 얹으면 얼마가 base가 되는지"를 추적할 수 있다.
- trace나 debug UI에서 household/company/building 기준 경제 상태를 볼 수 있다.

## Phase 7 - Tax Layer

목표: 기반 경제가 안정된 뒤 세금을 별도 시스템으로 얹는다.

TODO:

- [ ] `TaxPolicy`를 추가한다.
- [ ] `TaxLiability`를 추가한다.
- [ ] personal income tax는 `TaxFilingUnit` 기준으로 계산한다.
- [ ] corporate income tax는 `Company`의 profit summary 기준으로 계산한다.
- [ ] property tax는 `Building.owner`와 `assessed_value` 기준으로 계산한다.
- [ ] tax payment는 정부 account로 들어가는 ledger transaction으로 처리한다.

완료 기준:

- 세금을 꺼도 임금/임대료/소비/회사 운영은 계속 동작한다.
- 세금을 켜면 기존 ledger summary에서 liability가 만들어지고, 납부 transaction만 추가된다.

## Implementation Order

추천 작업 순서:

1. `domain/`과 `systems/` shell module을 만든다.
2. 현재 `world.rs` 타입을 `population`, `land_use`, `mobility`로 옮길 순서를 정한다.
3. 문서와 이름 정리: `Person`을 이동 actor로 두는 경계 확정.
4. `Household`와 `HouseholdMember` 추가.
5. `Account`와 `LedgerTransaction` 추가.
6. `EconomicEntityId`, `LegalEntity`, `AccountHolder` 추가.
7. `Building.owner`, `BuildingUnit`, `Lease` 추가.
8. rent payment tick 테스트 추가.
9. `Company`, `Employment`, wage payment 추가.
10. company profit summary 테스트 추가.
11. `TaxFilingUnit`과 tax-ready summary 추가.
12. 세금 시스템은 별도 decision record 이후 구현.

## Refactor Steps For Current Spike

현재 `city-sim-core`는 작은 commute spike라 `world.rs`가 여러 도메인을 같이 들고 있다. 한 번에 큰 이동을 하지 말고 아래 순서로 쪼갠다.

### Step A - Empty Modules

TODO:

- [x] `src/domain/mod.rs`를 추가한다.
- [x] `src/domain/population/mod.rs`를 추가한다.
- [x] `src/domain/economy/mod.rs`를 추가한다.
- [x] `src/domain/land_use/mod.rs`를 추가한다.
- [x] `src/domain/mobility/mod.rs`를 추가한다.
- [x] `src/domain/government/mod.rs`를 추가한다.
- [x] `src/systems/mod.rs`를 추가한다.

완료 기준:

- public API는 깨지지 않고, 기존 테스트가 그대로 통과한다.

### Step B - Move Mobility And Land Use Types

TODO:

- [x] `MapPosition`, `Location`, `RoadNode`, `RoadEdge`를 `domain/mobility`로 옮긴다.
- [x] `Place`, `PlaceKind`를 `domain/land_use`로 옮긴다.
- [x] `world.rs`는 re-export 또는 `use`만 하게 줄인다.

완료 기준:

- 기존 commute simulation 결과가 바뀌지 않는다.
- render snapshot은 새 module path를 사용하되 external API는 유지한다.

### Step C - Move Person To Population

TODO:

- [x] `PersonId`, `Person`, `PersonIntent`를 population module로 옮긴다.
- [x] 내부 이름은 `PersonId`, `Person`, `PersonIntent`를 유지한다.
- [x] 외부 viewer 호환을 위해 `RenderPerson` API를 유지한다.

완료 기준:

- `Person`은 이동 actor이고 경제 주체가 아니라는 경계가 코드에서 보인다.

### Step D - Add Economy Foundation Without Behavior Change

TODO:

- [x] `Account`, `LedgerTransaction`, `LedgerReason`을 추가한다.
- [x] `Household`, `HouseholdMember`를 추가한다.
- [x] `World::tiny_commute_city()`가 household/account를 같이 만든다.
- [x] 아직 rent/wage를 발생시키지 않는다.

완료 기준:

- 기존 commute behavior는 동일하다.
- snapshot/debug에서 person이 household에 연결되어 있음을 확인할 수 있다.

### Step E - Add First Economic System

TODO:

- [x] 가장 작은 `systems::ledger::apply_transaction`을 만든다.
- [x] 테스트에서 household account 간 transfer를 검증한다.
- [ ] 그 다음 `systems::rent` 또는 `systems::payroll` 중 하나만 추가한다.

완료 기준:

- 경제 시스템은 `World` 상태를 바꾸지만, domain object method가 직접 cross-domain mutation을 하지 않는다.

## Design Checks

각 단계마다 아래 질문을 통과해야 한다.

- 이 기능은 세금 없이도 의미가 있는가?
- 돈 이동의 양쪽 주체가 모두 명시되어 있는가?
- 비용과 소득의 ledger reason이 나중에 과세표준으로 집계 가능한가?
- actor/application logic이 `World` 전체를 직접 스캔하지 않아도 되는가?
- trace로 돈 이동과 계약 변경을 관측할 수 있는가?
