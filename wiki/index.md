# LLM Wiki Index

Rust 네이티브 코어의 원천 문서 위키다.

## 먼저 읽기

1. [hot.md](hot.md) - 현재 집중점.
2. [overview.md](overview.md) - 프로젝트 전체 합성.
3. [current/native-simulation-engine-terms.md](current/native-simulation-engine-terms.md) - 현재 설계 원천.

## 정보 우선순위

1. 코드와 테스트: 현재 구현 사실.
2. `wiki/current/`: 설계 원천.
3. `wiki/decisions/`: 결정 이유와 대안.
4. `wiki/hot.md`: 현재 작업 맥락.
5. `wiki/drafts/`: 임시 분석과 가설.
6. `wiki/reference/`: 외부 리서치. 우리 코드 사실이 아닌 설계 참고.

## Current

- [native-simulation-engine-terms.md](current/native-simulation-engine-terms.md)
- [bevy-viewer-knowledge.md](current/bevy-viewer-knowledge.md)

## Drafts

- [native-runtime-overview.md](drafts/native-runtime-overview.md)
- [message-runtime.md](drafts/message-runtime.md)
- [deterministic-hard-barrier.md](drafts/deterministic-hard-barrier.md)
- [economic-entity-foundation.md](drafts/economic-entity-foundation.md)

## Reference

외부 리서치 원천. 우리 코드의 현재 사실이 아니라 설계 결정용 참고다. 섹션 진입점: [reference/index.md](reference/index.md).

- [runtime-model.md](reference/runtime-model.md) - A. Actor+ECS 하이브리드, fixed timestep, 결정론
- [messaging-causality.md](reference/messaging-causality.md) - B. PDES, 인과 순서, event sourcing/CQRS, pub/sub
- [ecs-bevy.md](reference/ecs-bevy.md) - C. ECS 패턴 & Bevy 0.18 심화
- [rendering-snapshot-scaling.md](reference/rendering-snapshot-scaling.md) - D. 렌더 스케일링 & snapshot 동기화 (2D→2.5D→3D)
- [agent-traffic-sim.md](reference/agent-traffic-sim.md) - E. 시민·교통 에이전트 시뮬레이션
- [economy-ledger-modeling.md](reference/economy-ledger-modeling.md) - F. 경제·사회 모델링 & 원장(ledger)
- [spatial-performance.md](reference/spatial-performance.md) - G. 공간 자료구조 & 성능/병렬성
- [case-studies.md](reference/case-studies.md) - H. 참고 구현 사례 (Citybound/Kay, GlassBox, CS2, Factorio, OpenTTD, Dwarf Fortress, A/B Street·Veloren)

## Decisions

- [002 - Native Message Contract](decisions/002-native-message-contract.md)
- [003 - Native Renderer Direction](decisions/003-native-renderer-direction.md)
