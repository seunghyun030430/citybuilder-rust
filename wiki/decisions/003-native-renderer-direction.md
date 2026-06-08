# 003 - Native Renderer Direction

## 결정

장기 운영 렌더러는 `Bevy 2D`부터 시작하고, 이후 같은 snapshot 경계를 유지한 채 `2.5D`와 `3D` 표현으로 확장한다.

`native-city-viewer`의 `winit + softbuffer` 구현은 학습용 2D viewer와 빠른 디버그 표시로 유지한다. 장기 게임 화면은 `city-sim-core`가 만든 `RenderSnapshot`을 Bevy 쪽 viewer/app이 소비하는 구조로 만든다.

`city-sim-core`는 Bevy에 직접 의존하지 않는다. core는 plain Rust data snapshot을 내보내고, Bevy adapter가 이를 entity, transform, sprite, mesh, material, camera, UI로 변환한다.

## 배경

현재 `native-city-viewer`는 `SimulationEngine`과 `World`를 직접 읽고 software pixel buffer에 그린다. 이 방식은 작고 명확하지만, 장기 city-builder 화면에 필요한 카메라, asset, 2D/3D 전환, debug overlay, UI, renderer extension을 직접 만들어야 한다.

프로젝트의 목표 모델은 3D 기반 네이티브 시뮬레이션 코어다. 따라서 장기 렌더러는 2D 학습 viewer보다 asset과 scene 표현이 쉬운 게임 엔진 계층이 필요하다.

## 대안

1. `winit + softbuffer`를 계속 확장한다.
   - 단순하고 현재 코드와 가깝지만, 장기 렌더링 인프라를 직접 만들어야 한다.
2. `pixels`로 옮긴다.
   - pixel framebuffer 실험에는 좋지만, 장기 3D/asset/UI 방향에는 좁다.
3. raw `wgpu` renderer를 만든다.
   - 제어력은 가장 크지만, 지금 단계에서는 renderer 인프라 구현이 simulation core 실험을 잡아먹는다.
4. `Bevy 2D` viewer/app을 만든 뒤 `2.5D`와 `3D`로 확장한다.
   - 현재 선택. Bevy의 renderer, scene, asset, camera, UI를 활용하되 simulation source of truth는 `city-sim-core`에 둔다.

## 영향

- 다음 viewer 작업은 `RenderSnapshot`을 소비하는 Bevy 2D app을 만든다.
- `native-city-viewer`가 `SimulationEngine`을 직접 읽는 구조는 점진적으로 snapshot 소비 구조로 바꾼다.
- Bevy 작업은 새 crate로 시작하거나 기존 viewer와 나란히 둔다. softbuffer viewer는 제거하지 않는다.
- Bevy ECS는 presentation state를 관리한다. simulation state의 원천은 `World`다.
- `RenderSnapshot`에는 Bevy 타입을 넣지 않는다. 좌표/회전/스케일은 core-owned POD 형태로 유지하고, Bevy adapter에서 `Transform`으로 바꾼다.

## 되돌릴 조건

Bevy version churn이 작업 속도를 크게 막거나, 필요한 city-builder 표현에 Bevy renderer보다 raw `wgpu`가 명확히 단순하다는 근거가 생기면 재검토한다.
