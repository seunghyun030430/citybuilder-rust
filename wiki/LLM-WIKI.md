# LLM Wiki 운영 규칙

이 위키는 Rust 네이티브 코어의 원천 문서다. 정식 문서, 숙성 중인 분석, 결정 기록, 현재 작업 맥락을 모두 이 아래에서 관리한다.

## 역할 분리

- `wiki/current/`: 숙성된 원천 문서. 새 작업이 기준으로 삼는 문서다.
- `wiki/drafts/`: 임시 분석, 가설, 결정 전 비교, 다음 실험.
- `wiki/decisions/`: 확정 또는 준확정 결정 기록.
- `wiki/reference/`: 외부 리서치 원천(논문/강연/타 구현/프레임워크 문서). 우리 코드의 사실이 아니라 설계 결정용 참고다.
- `wiki/archive/`: 오래되었거나 대체된 문서.
- crate README/source: 구현 사실과 실행 방법.

`docs/` 디렉터리는 쓰지 않는다. 안정된 결론은 `wiki/current/`로 승격한다.

## 세션 시작 순서

1. `wiki/index.md`
2. `wiki/hot.md`
3. 관련 `wiki/current/*`
4. 관련 `wiki/decisions/*`
5. 관련 `wiki/drafts/*`
6. 관련 crate source

## 정보 우선순위

충돌이 있을 때는 이 순서를 따른다.

1. 코드와 테스트가 현재 구현 사실이다.
2. `wiki/current/`가 설계 원천이다.
3. `wiki/decisions/`는 왜 그렇게 정했는지 설명한다.
4. `wiki/hot.md`는 현재 집중점이다. 원천 문서를 덮어쓰지 않는다.
5. `wiki/drafts/`는 가설과 분석이다. 확정 지시로 읽지 않는다.
6. `wiki/reference/`는 외부 지식이다. 우리 구현 사실보다 우선하지 않고, 채택된 결론만 `current/`·`decisions/`로 승격한다.

코드와 `wiki/current/`가 다르면 둘 중 하나를 조용히 맞춘 척하지 말고, 현재 구현 간극으로 기록한다.

## 작성 원칙

- 현재 사실, 설계 압력, 결정/가설, 다음 실험을 구분한다.
- 확정되지 않은 내용은 `현재 가설` 또는 `검증 필요`로 표시한다.
- 오래된 분석은 현재 지시처럼 보이지 않게 `archive/`로 보낸다.
- 코드 식별자와 파일 경로는 원문 그대로 쓰고, 설명은 한국어로 쓴다.

## 승격 규칙

- 런타임 용어가 안정되면 `wiki/current/native-simulation-engine-terms.md`로 승격한다.
- 반복 가능한 설계 지식은 `wiki/current/` 문서로 승격한다.
- 반복 가능한 작업 절차가 되면 `AGENTS.md` 또는 crate README로 승격한다.
- 구현 작업으로 확정되면 관련 crate README TODO나 별도 추적 문서에 체크리스트로 남긴다.

## 문서 상태

문서 상단에 필요하면 다음 상태를 적는다.

```text
status: current | draft | decision | archived
scope: runtime | packet | viewer | trace | migration
last_reviewed: YYYY-MM-DD
```
