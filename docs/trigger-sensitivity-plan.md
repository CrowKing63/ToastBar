# 트리거 민감도(5단계) 계획

Status: 구현 완료 (U1~U5) — 수동 검증 통과, v0.6.4로 릴리스 (cargo test 38/38 통과, clippy 신규 경고 없음)
Date: 2026-12-06 (v4 — 구현 완료 갱신)
Scope: 오버레이 "표시 조건"을 5단계 민감도로 묶는 설정 기능

## 0. 확정된 구조 (사용자 결정 반영)

1. **제스처 선택은 기존대로 별도 설정으로 유지** — 드래그/더블클릭·트리플/롱프레스/키보드
   선택 4개 토글은 사용자가 따로 고르는 축. 민감도는 제스처를 켜고 끄지 않는다.
2. **민감도는 조건만 결정** — "제스처가 발생했을 때 어떤 조건에서 오버레이를 띄울 것인가".
3. **현재 동작 = 중간 단계(L3)** — L3는 현행 게이트를 그대로 재현해 업그레이드 시
   기존 사용자 체감 무변화. 그 아래는 더 엄격(팝업 최소화), 위는 더 과감(최다 표시).
4. **커스텀 핫키는 민감도 게이트 면제** (F6) — 명시적 의도 = 최대 신뢰.
   핫키는 shell 제외만 유지하고 C1~C5를 무시한다.

## 1. 조사: Windows 텍스트 감지 앱들

### 1.1 감지 신호 4 카테고리

**① 선택 이벤트 추정 (PopClip 계열) — SnipDo, KeyShift, AIHelper, Quicker**
- Windows에는 "텍스트가 선택됐는지" 묻는 공식 API가 없다. Quicker 문서는 추정
  휴리스틱을 명시: (a) mouse-up 후 커서가 텍스트 모드(I-beam), (b) 누르기 전 커서가
  텍스트 모드, (c) DoubleClick 간격 < 500ms, (d) mouse-down 후 15px 이상 이동.
- 알려진 실패 사례: 커서가 변하지 않는 자체 드로잉 텍스트 컨트롤, 원격 데스크톱,
  게임 → Quicker는 "always show"(상시 표시) 폴백 모드 제공.
- SnipDo: "텍스트를 선택하면 곧바로 팝업" — 선택 이벤트 → 커서 근처 바.
- 교훈: 단일 진실 소스가 없는 약신호들의 조합. Orbital의 커서+제스처 게이트가 바로
  이 패턴. 민감도 = 표시 전에 받아들일 약신호의 개수/강도.

**② 화면 OCR — PowerToys Text Extractor, Windows 11 Click to Do**
- Text Extractor: Win+Shift+T → 영역 드래그 → OCR(Windows.Media.Ocr) → 텍스트/복사.
  완전 수동 활성화, 자동 트리거 없음.
- Click to Do: 스크린샷 + OCR로 화면의 "텍스트 엔티티" 감지. 액션이 감지 타입에 따라
  달라짐(이메일 주소 → 메일 보내기/회의 예약). "스마트" 액션(요약/재작성)에는
  **최소 10단어 선택 + MS 계정** 요구 — 콘텐츠량 게이트의 선례.
- 교훈: 명시적 활성화 모델은 unwanted popup이 0이지만 사용자 행동을 요구한다.
  10단어 게이트 = 선택 certainty 게이트의 선례.

**③ 클립보드 이벤트 — CopyQ, Ditto, ClipboardFusion**
- CopyQ: "Automatic" 명령이 클립보드 변경 시 발동. 콘텐츠 포맷/정규식 필터로 조건부 실행.
- ClipboardFusion: 클립보드 변경 + 시스템 이벤트(창 포커스 등) 트리거, 텍스트 변환.
- 교훈: "복사된 텍스트 → 바"는 기존 게이트 체인과 별개의 **신호 소스**.
  → F3 결정: 보류(§4). 미래 별도 기능 후보로만 기록.

**④ UI Automation 텍스트 패턴 — Orbital 현재 방식, 접근성 도구**
- focused 또는 point element에 UIA TextPattern/selection 적용, control type +
  writable 휴리스틱으로 판정.
- 강점: 구조적, OCR 불필요, 표준 Win32/WinForms/WPF에서 동작.
- 약점: ①과 동일한 실패 사례(자체 드로잉 UI, 원격 데스크톱, 게임, 브라우저 일부
  콘텐츠는 아무것도 노출하지 않음).
- 교훈: ①의 커서/제스처 휴리스틱과 결합해야 커버리지가 나온다.

### 1.2 민감도 설계에의 시사점

- 모든 앱이 약신호 조합으로 판정한다. 민감도는 "표시 전에 몇 개의/얼마 약한 신호를
  ACCEPT할 것인가"의 한 축으로 정리된다.
- 명시적 활성화(Text Extractor, Click to Do) ≈ 최소 민감도(L1).
- 선택 바 계열 기본값 ≈ 현재 Orbital(L3). Quicker "always show" ≈ 최대 포용(L5).
- 클립보드 트리거(CopyQ)는 신규 신호 소스이므로 기존 조건 게이트에 섞지 않고
  별도 포크로 분리한다 → 보류 확정.

## 2. 현재 Orbital 트리거 파이프라인 (게이트 지도 — 코드 정독 기준)

이벤트 흐름: hooks.rs(전역 후킹 → 이벤트 생성) → main.rs `handle_trigger`(조건 판정 →
오버레이). **hooks.rs에는 콘텐츠 판문이 없다** — 제외는 shell hwnd/클라이언트 영역뿐이고,
나머지 모든 조건 판정은 main.rs/triggers.rs에 있다.

### 2.1 hooks.rs — 이벤트 생성 (민감도와 무관, 유지)

- 더블/트리플 클릭: 시스템 더블클릭 시간·박스(SM_CX/CYDOUBLECLK) 내 링크 체이닝.
  3연속 → TripleClick.
- 드래그: mouse-down 후 8px 이상 이동 + mouse-up → DragSelection.
- 롱프레스: `spawn_long_press_check` 타이머 → LongPress.
- 키보드 선택: Shift+화살표 체이닝, Ctrl+A → key-up 시 KeyboardSelection.
- Ctrl+C/X/V → ClipboardShortcut(오버레이 dismiss 전용), Escape/우클릭 → dismiss.
- 시스템 shell hwnd(is_system_shell_hwnd)·비클라이언트 영역은 이벤트 자체를 안 만듦.

### 2.2 main.rs handle_trigger — 조건 게이트 (현행 코드 기준)

| # | 게이트 | 위치 | 현재 동작 (L3) |
|---|--------|------|----------------|
| G0 | 제스처별 on/off | main.rs:414-427 | drag/dbl+triple/longpress/keyboard 4개 bool. CustomHotkey는 항상 통과. **별도 설정으로 유지** |
| — | debounce 80ms / dismiss 후 150ms 억제 | main.rs:431,438 | 상수 (전 레벨 동일, F5: 변경 없음) |
| C1 | 커서 형태 | main.rs:442-457, 346-372 | **모든 이벤트(핫키 포함)** — 커서가 I-beam 또는 arrow여야 통과. hand/resize/etc 차단 |
| — | 200ms settle + UIA capture | main.rs:459-466 | capture 실패 → abort |
| C2 | point 타겟 | main.rs:483-494, 374-394 | **모든 이벤트(핫키 포함)** — 커서 아래가 text-like UIA 타겟: Edit/ComboBox/Document/Text → 통과, Pane → selection/pattern 있을 때, 기타 → writable/selection/pattern/부모 Edit·Document |
| C3 | classify (윈도우/컨트롤 판정) | triggers.rs:105-200 | 아래 §2.3 |
| C4 | 액션 가시성 | actions.rs:57-74, main.rs:548-559 | LLM 액션은 API key 필요, selection-required는 has_text 필요, write 액션(Paste/Cut/Replace/SimulateKey)은 is_editable 필요. **보이는 액션 0개 → 오버레이 안 뜸** |

※ 현행 코드는 핫키도 C1~C5를 통과하지만, **F6 결정에 따라 구현 후에는 제스처
이벤트에만 C1~C5가 적용되고 핫키는 면제된다** (§3, §5 U3).

### 2.3 classify 판정 (triggers.rs:105-200)

- 제외 클래스(shell) → Unsupported: root Shell_TrayWnd/Progman/WorkerW,
  control SHELLDLL_DefView/SysListView32/DirectUIHWND/NamespaceTreeControl.
- focused element이 허용 타입(Edit/Document/ComboBox/Text/Pane, 또는
  Other+writable+pattern)이고 point가 그 범위 안(또는 키보드 이벤트):
  writable → **InputField**, 아니면 verified → **OutsideSelection**, 아니면 Unsupported.
- point 컨트롤: Edit/ComboBox → InputField, Document(writable) → InputField,
  Pane+selection/pattern → InputField, 부모 Edit → InputField,
  부모 Group+Text → outside_or_unsupported.
- 브라우저 클래스(Chrome_WidgetWin*, MozillaWindowClass, CoreWindow,
  ApplicationFrameWindow) → verified 선택 있으면 OutsideSelection(읽기전용 액션으로
  표시), 없으면 Unsupported.
- clipboard-fallback 에디터(Notepad++/EmEditor 클래스) → InputField.
  ※ main.rs:527이 process_name=""을 넘겨 프로세스명 목록은 dead code
  (클래스명 매칭만 살아있음). 기존 quirk — 고칠지는 별도 결정.
- 나머지 → Unsupported → 오버레이 안 뜸.

정리: 현재(L3) 제스처에서 오버레이가 뜨려면
**제스처 토글 on + 커서 I-beam/arrow + 포인트가 text-like 타겟 + classify가
InputField 또는 (verified 선택 있는) OutsideSelection + 최소 1개 액션 가시.**

## 3. 5단계 민감도 모델 (조건만, 제스처와 직교)

설계 원칙: 레벨 = "텍스트 관련 근거로 받아들일 것의 범위".
L3는 현행 그대로. 아래로 갈수록 근거 요구 ↑, 위로 갈수록 근거 요구 ↓.
**이 모델은 제스처 트리거 이벤트에만 적용된다** — 핫키는 면제(§0-4).

| 조건 차원 | L1 최소 | L2 엄격 | **L3 표준(현재)** | L4 관대 | L5 최대 |
|---|---|---|---|---|---|
| C1 커서 | I-beam만 | I-beam/arrow | I-beam/arrow | text-like 타겟 위면 아무 커서 | 검사 안 함 |
| C2 point 타겟 | 필수 | 필수 | 필수 | 필수, 실패 시 focused에 텍스트 있으면 통과 | 요구 안 함 (focused 텍스트면 충분) |
| C3 윈도우 클래스 | shell+browser+에디터 제외 | shell+browser 제외 | shell만 제외 | shell만 제외 | shell만 제외 |
| C4 컨트롤 타입 | editable(InputField)만 | editable만 | editable + 읽기전용(OutsideSelection) | 타입 제한 없음 | 제한 없음 |
| C5 선택 검증 | verified 비어있지 않은 선택 필수 | verified 필수 | InputField는 무검증 표시, browser/outside는 verified 필수 | 최선 캡처(텍스트 잡히면 표시) | 검증 요구 없음 |

레벨 이름 (F4 확정): **최소 / 엄격 / 표준 / 관대 / 최대**
(영문: Minimum / Strict / Standard / Relaxed / Maximum).
UI: 이름 + 한 줄 설명 + 상세(무엇이 제외/완화되는지) 펼침.

레벨별 한 줄 설명:

- **L1 최소** — "편집할 때만 떠라": I-beam 커서 + editable 필드 + 선택 확인 +
  시스템/브라우저/에디터 전부 제외. 예상치 못한 팝업 0에 수렴.
- **L2 엄격** — L1에서 arrow 커서 허용, clipboard 에디터(Notepad++ 등) 허용.
  브라우저는 여전히 제외.
- **L3 표준(기본)** — **현재 동작 그대로.** 업그레이드 무감지.
- **L4 관대** — 현재 + 커서 완화(커서 안 변하는 앱 대응, Quicker 실패 사례) +
  focused 폴백 + 선택 미검증도 최선 캡처로 표시 + 컨트롤 타입 제한 없음.
- **L5 최대** — L4 + point 요구 제거(포커스된 텍스트만 있어도) + 제한 최소화.

시스템 shell 클래스(작업표시줄/시스템 대화상자)는 **전 레벨 + 핫키에서 제외** 유지.

**커스텀 핫키 경로 (F6 확정: exempt)** — 민감도와 무관하게:
- shell 제외만 적용 (시스템 대화상자/작업표시줄에서는 여전히 미표시).
- C1~C5 무시: 커서 형태·포인트 타겟·윈도우/컨트롤 판정·선택 검증 모두 생략.
- UIA capture는 성공해야 함 (실패하면 기존대로 abort — 텍스트가 없으니 할 일이 없음).
- C4(액션 가시성)는 유지: 보이는 액션이 0개면 오버레이 미표시.
  (C4는 "텍스트 감지 조건"이 아니라 "보여줄 게 있나"의 guard라 면제 범위 밖으로 해석 —
  구현 시 재확인.)
- ⚠️ 현행 대비 **행동 변경**: 지금은 핫키도 C1~C4 게이트를 통과하지만, 구현 후에는
  버튼 위·미검증 타겟에서도 핫키가 뜬다. 의도된 변경(명시적 의도 = 최대 신뢰).

비고 — 제스처의 C5 뉘앙스: 현재 InputField는 선택 미검증이어도 뜨고(액션 목록이
필터될 뿐), 브라우저/읽기전용은 verified 선택이 있어야 뜬다. L1/L2는 이걸
"모든 표시에 verified 선택 필수"로 조여 빈 필드에서 팝업이 안 뜨게 한다.

타이밍 (F5 확정): debounce 80ms / settle 200ms / dismiss 억제 150ms는
**전 레벨 상수 유지** — 민감도에 포함하지 않는다.

## 4. 설계 포크 — 전원 결정 완료

**F1. 제스처 토글 vs 레벨 전담 → 결정: 토글은 별도 유지, 민감도는 조건만.**

**F2. L3 = 현행 완전 일치? → 결정: 예.** (업그레이드 무감지)

**F3. L5 클립보드-복사 트리거 → 결정: 보류.**
신규 신호 소스(클립보드 모니터, 기존 Ctrl+C dismiss와의 dedup, 모든 복사에 대한
오탐)라 범위에서 제외. 미래 별도 기능 후보로만 기록.

**F4. 레벨 이름 → 결정: 최소 / 엄격 / 표준 / 관대 / 최대**
(Minimum / Strict / Standard / Relaxed / Maximum).

**F5. 타이밍을 민감도에 포함? → 결정: 아니오.** 상수 유지.

**F6. 커스텀 핫키 면제 → 결정: 예 (exempt).**
핫키는 shell 제외 + capture 성공만 요구, C1~C5 무시, C4(액션 가시성) 유지.
현행 대비 행동 변경 있음(§3 참고).

## 5. 구현 단위 (작업은 나중에 — 사용자가 지시)

- **U1 config**: `trigger_sensitivity: u8`(1..=5, serde default 3, 로드 시 clamp).
  레거시 config.json 무수정 마이그레이션. 테스트: default, 레거시 파일, 범위 밖 값.
- **U2 triggers.rs**: `ConditionPolicy`(레벨 → C1~C5 정책) + `classify`가 정책을
  인자로 받도록. 제외 목록/허용 타입/검증 요구를 정책화. 테스트: 레벨×클래스×
  선택상태 매트릭스.
- **U3 main.rs**: C1 커서·C2 point 게이트가 정책을 읽도록. handle_trigger에서
  1회 policy 생성 후 전달. **핫키 분기 추가**: CustomHotkey는 policy 게이트를
  우회(shell 제외 + capture만), C4는 유지. 테스트: 레벨별 커서/포인트 게이트 +
  핫키 면제(버튼 위·미검증 타겟에서 핫키 표시).
- **U4 settings.rs + i18n**: 5단계 선택 UI(세그먼트/라디오) + ko/en 설명.
  레이아웃은 사용자가 직접 확인(컨벤션).
- hooks.rs는 **변경 없음** — 제스처 축은 손대지 않으므로.
- **U5 docs**: README/설정 문서 + 웹사이트 카피(레포 컨벤션 영문).
  (클립보드 트리거 문서화 불필요 — 보류.)

검증: cargo test + cargo clippy. 레벨별 트리거 동작은 수동 데스크톱 검증
(scripts/verify-trigger.ps1 패턴). 설정 UI 레이아웃은 사용자 주도.
**수동 검증 전 커밋 금지** (사용자 컨벤션).

## 6. 열린 질문 (구현 착수 시 재확인)

- L4/L5 "타입 제한 없음"은 UIA가 텍스트/선택/패턴을 노출하는 모든 컨트롤로
  확장한다는 뜻 — 브라우저 내부 콘텐츠는 여전히 UIA가 아무것도 안 주므로
  커버리지 한계가 남는다(OCR이 따로 대응할 문제, 이번 범위 밖). → 확인됨, 범위 유지.
- process_name="" quirk(§2.3)를 이번 기회에 고칠지. → 미해결 (별도 결정).
  main.rs의 classify 호출부(process_name="")는 그대로 유지 — 클래스명 매칭만 동작.
- 핫키 면제 시 capture는 성공하되 선택이 전혀 없는 경우(예: 버튼 위) 바에
  어떤 액션이 남는지 — C4 필터 결과 확인 필요. → **답 확정**: normalize가
  모든 액션에 requires_selection을 강제하므로 선택 없는 핫키 capture는
  C4에서 전 액션 필터 → 보이는 액션 0개 → 오버레이 미표시(main.rs bail).
  테스트: tests/trigger_sensitivity.rs `hotkey_without_selection_leaves_no_visible_actions`.
