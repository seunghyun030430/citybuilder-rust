# Hot Notes

## 현재 집중점

- 이 프로젝트는 JS 프로토타입에서 분리된 독립 Rust workspace다.
- JS 프로젝트는 현재 게임의 참고 구현이고, 새 native 작업은 여기서만 한다.
- `city-sim-core`는 아직 작은 스파이크다. 앱 질의/응답 패킷, 지연 응답, 에이전트 판단, 커밋, trace가 있다.
- `wiki/current/native-simulation-engine-terms.md`의 목표인 `ActorClass`, class inbox, `Body`, `PhysicsSystem`, `Command`, `ChangeEvent`는 아직 대부분 개념 단계다.
- 다음 설계 쟁점은 메시지 기반 런타임 안에서 지연 가능한 정보 메시지와 결정론적 barrier가 필요한 인과 메시지의 계약을 어떻게 표현할지다.
- 장기 운영 렌더러는 `Bevy 2D`부터 시작하고, 같은 snapshot 경계로 `2.5D`/`3D`까지 확장한다. `native-city-viewer`의 `winit + softbuffer`는 학습용 네이티브 2D 뷰어와 빠른 디버그 표시로 유지한다.

## 다음 후보

- 세금 없이도 동작하는 경제주체 기반을 `wiki/drafts/economic-entity-foundation.md` 순서대로 검증한다.
- `city-sim-core`의 임시 study map은 4x4 grid road network다. `NavigationSystem`은 `World` helper를 직접 호출하지 않고 생성 시점의 `NavigationMap` snapshot으로 응답한다.
- `TrafficReservation`으로 hard barrier message의 최소 테스트를 만든다.
- `ApplicationSystem` 중심인 현재 `PacketRuntime`을 class inbox 목표 모델과 어떻게 이어갈지 분석한다.
- `bevy-city-viewer`에 camera pan/zoom, selection overlay, snapshot diff 정책을 다듬는다.

## 참고 자료

- 외부 리서치는 `wiki/reference/`(진입점 [reference/index.md](reference/index.md))에 8개 클러스터로 정리됨.
- 현재 다음 과제(hard/soft barrier 계약, `TrafficReservation`)는 리서치가 A·B·E·G로 수렴한 1순위 deep-dive 주제다. reference/index.md "수렴 1" 참고.
- 그 심화 설계가 [drafts/deterministic-hard-barrier.md](drafts/deterministic-hard-barrier.md)에 정리됨 — 현재 코드 간극(process_due의 swap_remove·미사용 Priority), tick 내 barrier phase, 결정론적 정렬 키 A/B, 구현 순서, 테스트, decision 004 후보까지.
