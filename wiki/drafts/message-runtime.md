# Native Message Runtime Analysis

## 문제

네이티브 코어는 Kay에서 영감을 받은 메시지/actor 기반 모델을 지향한다. 모든 시스템과 agent 상호작용을 직접 함수 호출 대신 패킷 흐름으로 관측하고 제어하려는 방향이다.

다만 현재 프로젝트의 목표 tick 모델은 Kay의 `process_all_messages()`처럼 한 번에 최대 1000 wave를 밀어내는 방식이 아니다. `wiki/current/native-simulation-engine-terms.md`는 tick마다 한 cycle만 처리하고, 새 패킷은 다음 cycle까지 큐에 남기는 모델을 제안한다.

그래서 메시지 기반을 유지하면서도 각 메시지의 처리 계약을 명확히 해야 한다.

## 용어 정리

여기서 soft/hard는 서로 다른 아키텍처가 아니라 메시지 계약의 차이다.

| 계약 | 의미 | 예 |
| --- | --- | --- |
| soft message | 늦거나 낡아도 agent가 무시하거나 재요청할 수 있는 정보성 메시지 | 네비게이션 응답, 가격 알림, 앱 추천 |
| hard message | 같은 barrier 안에서 수집, 정렬, 판정되어야 하는 인과 메시지 | 교차로 예약, 차선 병합 승인, 충돌 회피 권한 |

둘 다 `packet` 크레이트가 다루는 메시지 흐름 안에 둘 수 있다. 차이는 큐가 보장해야 하는 처리 순서와 barrier다.

## 왜 계약을 나누는가

네비게이션 응답은 한 tick 늦어도 세계가 깨지지 않는다. 응답이 오래되면 agent가 `source_observed_at` 또는 목적지를 보고 무시하면 된다.

반면 교차로 예약은 늦거나 처리 순서가 흔들리면 두 차량이 같은 공간을 동시에 승인받을 수 있다. 이 메시지는 "due인 요청을 고정 batch로 모은 뒤, 결정론적 정렬과 판정을 거쳐 command를 만든다"는 계약이 필요하다.

따라서 "소프트 패킷과 하드 메시지를 분리한다"는 말은 패킷 기반을 버리는 것이 아니다. 하나의 메시지 기반 시스템 안에서 메시지별 causal guarantee를 명시하자는 뜻이다.

## 현재 코드와의 차이

`packet/src/lib.rs`의 현재 `PacketRuntime`은 다음 구조다.

- 단일 packet queue
- `RoutedPacket::target_class()` 기반 actor class dispatch
- due packet 1-cycle 처리
- handler가 emit한 packet은 같은 cycle에 재진입하지 않고 다음 cycle queue에 남김

이 구조는 soft actor/application message에는 맞지만, hard barrier에는 아직 부족하다.

필요한 추가 개념:

- due hard messages를 tick 시작 시 고정 batch로 분리.
- 같은 resource를 노리는 요청을 deterministic key로 정렬.
- 승인/거절 결과를 `Command` 또는 결과 메시지로 생성.
- handler가 cycle 안에서 만든 새 hard message는 같은 barrier에 재진입하지 않음.

## 설계 후보

첫 구현은 크레이트를 쪼개기보다 `packet` 안에 처리 lane을 추가하는 쪽이 낫다.

```text
PacketRuntime
  soft routed packets
  hard inboxes/barrier batches
```

또는 payload 수준에서 계약을 명시한다.

```rust
enum DeliveryContract {
    Soft,
    HardBarrier,
}
```

중요한 점은 이름보다 테스트다.

## 테스트 기준

- 같은 tick에 같은 resource 예약 요청 두 개가 들어오면 항상 같은 요청이 승인된다.
- handler가 만든 새 hard message는 현재 barrier에 다시 들어오지 않는다.
- soft response가 늦게 도착해도 agent는 stale 여부를 판단할 수 있다.
- trace에는 soft queue와 hard barrier batch가 구분되어 기록된다.

## 다음 실험

작은 `TrafficReservation` payload를 추가한다.

1. 두 person 또는 vehicle이 같은 `traffic_cell`을 예약 요청한다.
2. barrier가 requester id와 priority로 결정론적 판정을 한다.
3. 승인된 요청만 `Command`로 바뀐다.
4. trace가 요청 batch, 승인, 거절을 기록한다.

이 실험의 심화 설계(연구 원천 + 결정론적 정렬 키 + tick 내 phase + 구현 순서 + 테스트)는 `wiki/drafts/deterministic-hard-barrier.md`에 있다.
