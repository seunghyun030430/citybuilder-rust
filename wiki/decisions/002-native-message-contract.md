# 002 - Native Message Contract

## 결정

네이티브 런타임은 메시지/패킷 기반을 유지한다. 다만 메시지 payload마다 처리 보장 계약을 명시한다.

초기 구분:

- soft message: 지연 가능하고 stale 여부를 수신자가 판단할 수 있는 정보 메시지.
- hard barrier message: 같은 tick barrier에서 고정 batch로 수집, 정렬, 판정되어야 하는 인과 메시지.

## 배경

`packet` 크레이트는 Kay식 actor/message 방향을 실험하기 위해 만들어졌다. 이 방향은 유지한다.

다만 이 프로젝트의 목표 tick order는 Kay처럼 메시지 연쇄를 한 처리 안에서 끝까지 밀어내는 방식이 아니라, tick마다 한 cycle만 처리하는 방식이다. 교차로 예약이나 차선 병합 승인처럼 세계의 물리적 무결성과 연결된 메시지는 앱 응답과 같은 큐 규칙만으로는 부족하다.

## 대안

1. 모든 메시지를 같은 query/response queue로 처리한다.
   - 단순하지만 교통 예약의 결정론적 barrier를 표현하기 어렵다.
2. soft와 hard를 별도 크레이트로 나눈다.
   - 경계는 선명하지만 "모든 상호작용은 메시지 기반"이라는 실험의 중심이 흩어진다.
3. 하나의 `packet` 크레이트 안에서 처리 계약을 나눈다.
   - 현재 선택. 공통 trace와 typed packet 흐름은 유지하면서 barrier 처리를 추가할 수 있다.

## 영향

- `packet`은 계속 중심 크레이트로 남는다.
- 다음 구현은 soft queue와 hard barrier batch를 trace에서 구분할 수 있어야 한다.
- `city-sim-core`의 traffic reservation 실험은 hard barrier message의 첫 사례가 된다.

## 되돌릴 조건

hard barrier가 실제 교통/물리 시스템에서 거의 쓰이지 않거나, 별도 스케줄러가 훨씬 단순하다는 근거가 나오면 이 결정을 재검토한다.
