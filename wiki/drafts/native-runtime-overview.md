# Native Runtime Overview

이 문서는 `native/` Rust workspace의 설계 분석 시작점이다.

## 현재 역할

이 workspace는 현재 게임 런타임이 아니라 미래 네이티브 시뮬레이션 코어의 실험장이다.

workspace 구성:

- `city-sim-core`: 작은 도시 시뮬레이션 스파이크.
- `bevy-city-viewer`: `RenderSnapshot`을 소비하는 Bevy viewer/app.
- `packet`: 패킷 런타임 기초.
- `sim-trace-core`: 도메인 비의존 trace 모델.
- `time`: tick/time 기초 타입.

## 현재 구현

`city-sim-core`는 다음 흐름을 검증한다.

1. `Observer`가 `World`를 관측한다.
2. `ApplicationSystem`이 due query를 처리한다.
3. due response가 agent mailbox로 전달된다.
4. `PersonBrain`이 perception frame과 mailbox를 보고 action을 만든다.
5. `commit`이 `World`를 변경한다.
6. `sim-trace-core`가 흐름을 기록한다.

## 목표 모델

목표 모델은 [native-simulation-engine-terms.md](../current/native-simulation-engine-terms.md)를 따른다.

핵심 방향:

- `World`는 source of truth다.
- `PacketRuntime`은 처리 상태를 소유한다.
- actor는 class inbox를 통해 메시지를 받는다.
- handler는 `Body`를 직접 바꾸지 않는다.
- 세계 변경은 `ActionRequest` -> `CommitSystem` -> `Command` -> system 순서로 간다.
- physics는 batch system으로 `Body`를 갱신한다.
- trace는 시뮬레이션 결과에 영향이 없다.

## 현재 간극

- `ActorClass`와 class inbox가 아직 코드에 없다.
- `Body`, `Renderable`, `Network` 컴포넌트 모델이 없다.
- `PhysicsSystem`과 `CommitSystem`이 별도 계층으로 분리되지 않았다.
- 현재 `packet`은 앱 질의/응답에 가까운 형태라, 교통 예약 같은 barrier 메시지 모델은 아직 없다.

## 다음 분석 주제

- 하나의 메시지 기반 런타임 안에서 지연 가능한 정보 메시지와 결정론적 barrier 메시지의 계약을 어떻게 표현할지.
- class inbox를 generic하게 만들지, domain별 runtime wrapper로 감쌀지.
- `World` 내부 store를 Vec 기반 typed id로 유지할지, 세대형 id로 확장할지.
- 뷰어가 읽을 snapshot builder를 core에 둘지 별도 adapter crate에 둘지.
