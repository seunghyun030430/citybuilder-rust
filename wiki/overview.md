# Native Project Overview

`citybuilder-rust`는 미래 네이티브 city-builder simulation core를 검증하는 Rust workspace다.

현재 목표는 TypeScript 구현을 즉시 포팅하는 것이 아니라, 장기 런타임 모델을 작게 검증하는 것이다.

## 현재 구현

- `city-sim-core`: tiny commute city, person brain, app query/response, commit, trace.
- `bevy-city-viewer`: `RenderSnapshot`을 소비하는 Bevy 2D viewer/app.
- `packet`: generic packet runtime 기초.
- `sim-trace-core`: domain-agnostic trace event와 queue snapshot.
- `native-city-viewer`: winit + softbuffer 기반 학습용 2D viewer.
- 장기 renderer 방향: Bevy 2D viewer/app이 `city-sim-core`의 `RenderSnapshot`을 소비하고, 이후 같은 경계로 2.5D/3D 표현을 확장한다.
- Bevy viewer 구현 지식은 [current/bevy-viewer-knowledge.md](current/bevy-viewer-knowledge.md)에 축적한다.
- `time`: tick primitive.

## JS 프로젝트와의 관계

`../citybuilder`는 현재 브라우저 기반 게임 프로토타입이다. 이 Rust 프로젝트는 그 구현을 참고하지만, 파일 구조나 런타임에 직접 의존하지 않는다.

도메인 migration을 시작할 때는 JS 코드를 읽고, native 쪽에는 Rust에 맞는 `World`, packet/message runtime, trace, snapshot builder를 새로 설계한다.
