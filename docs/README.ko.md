<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">쇼츠와 롱폼 영상을 위한 자동화 스튜디오.</h3>

<p align="center">VidPilot은 소스를 스스로 '바로 게시할 수 있는 완성작'으로 바꿉니다: 분석하고, 하이라이트를 고르고, 자르고, 자막을 달고, 스타일을 입히고, 내보냅니다 — 게시용 제목·설명·키워드까지 붙여서. Rust 엔진 하나, 앱은 둘: <b>Windows</b>와 <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=%EB%B9%8C%EB%93%9C&labelColor=000000" alt="빌드 상태" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/%EB%9D%BC%EC%9D%B4%EC%84%A0%EC%8A%A4-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="라이선스: AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/%ED%94%8C%EB%9E%AB%ED%8F%BC-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="플랫폼: Windows 및 Android" />
</p>

> **다른 언어:** 27개 언어 목록은 [영어 버전](../README.md)에 있습니다.

## VidPilot의 목적

- **Shorts·Reels·TikTok — 긴 소스에서 자동 제작.** 엔진이 소스를 직접 봅니다: 발화를 전사하고, 가장 강한 순간을 찾고, 자동 리프레이밍으로 모든 얼굴을 프레임 안에 두고, 멈춤과 군더더기 표현을 자르며, 곡의 비트에 맞춰 편집할 수도 있습니다.
- **롱폼 영상, 자동으로 완성.** 같은 한 줄기 흐름이 완성본을 만들어 냅니다: 컷, 자막, 룩, 내보내기 — 최대 4K 60.
- **완성 영상마다 게시 준비 패키지.** 생성된 제목·설명·키워드가 완성 파일과 함께 나갑니다.

> [!NOTE]
> **프로젝트의 현재 위치:** 이 모든 것의 밑바탕이 되는 엔진과 분석 파이프라인은 이미 자리를 잡았습니다(*상태* 참조). 원클릭 오케스트레이션과 게시 메타데이터 자동 생성은 활발히 개발 중입니다 — 그것이 이 프로젝트의 로드맵이며, 여기의 모든 변경이 향하는 방향입니다.

## 하이라이트

- 🚫 **워터마크 없음. 계정 없음. 업로드 없음.** 소스는 절대 디스크를 떠나지 않습니다: AI까지 전부 여러분의 머신에서 오프라인으로 동작합니다.
- 🤖 **스스로 편집하는 엔진.** 순간을 찾고, 인물을 추적·프레이밍하고, 멈춤과 군더더기를 잘라내고, 비트를 따라가며 — 클릭 한 번으로 이 모든 것을 완성 영상으로 엮습니다(두 앱 모두 개발 중).
- 💬 **자동 자막.** 당신이 말하는 언어로, 스타일을 입혀 타임라인에 올라가며, 단어 단위 하이라이트까지.
- 🗣️ **텍스트 음성 변환과 보이스 클로닝** 로컬에서. 음성 분리와 클리닝으로 소음 속에서 목소리를 꺼내기도.
- 🧍 **배경 제거, 크로마 키, 마스크** — 인물과 사물을 기기 위에서 잘라 냅니다.
- ✨ **100개 이상의 이펙트·필터·전환, 25개 사운드 이펙트**, 커브 편집기가 달린 키프레임, 속도 램프와 속도 커브.
- ✂️ **프레임 단위 정밀 컷:** 멀티트랙, 다중 타임라인, 리플, 마그네틱 타임라인, 편집마다 실행 취소.
- 📤 **내보내기:** H.264, HEVC, AV1 — 머신 자체 인코더로, 최대 4K 60 10비트.
- 🤝 **처음부터 끝까지 스크립트 가능:** 내장 MCP 서버(`concat --mcp`, [docs/MCP.md](MCP.md))로 Claude 등 AI 에이전트가 프로젝트를 직접 편집합니다. JSON-RPC API와 CLI도 함께.

## 상태

| 완료 | 진행 중 |
| --- | --- |
| Rust 엔진 하나, 출시 앱 둘(Windows, Android) — 풀 에디터 + 자동 분석 파이프라인(전사, 순간, 인물/리프레임, 비트, 멈춤, 군더더기) | 두 UI 모두에서 원클릭 제작 흐름 |
| 자동화 접점: MCP 서버, JSON-RPC API, CLI, 프로젝트 템플릿 | 제목·설명·키워드 자동 생성 |
| 27개 언어, 로컬 우선, 오프라인 AI 모델 | 게시 패키지 / 업로드 지원 |

## 소스에서 빌드

Rust 1.95 이상(`src/Cargo.toml`의 `rust-version` 참조), FFmpeg 7+ 개발 라이브러리, cmake, C++ 컴파일러가 필요합니다.

```sh
cd src
cargo run -p concat          # 앱 창
cargo test                    # 테스트 모음
```

Android용: 엔진은 `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh`, `scripts/android-libs.sh`로 크로스 빌드한 뒤 `android-native/build-rust.sh`와 `./gradlew assembleRelease` — `android-native/README.md` 참조.

UI에 표시되는 텍스트를 바꿨다면 저장소 루트에서 `python3 scripts/locales.py`를 실행하세요. 자세한 내용: [CONTRIBUTING.md](../CONTRIBUTING.md).

## AI 에이전트와 스크립트를 위해

VidPilot은 에이전트가 다루도록 만들어졌습니다: 내장 MCP 서버(`concat --mcp` — 한 줄로 설정, [docs/MCP.md](MCP.md)), 같은 API를 JSON-RPC로 제공, 그리고 `concat-cli`가 헤드리스로 엔진을 몹니다. 저장소 루트의 `AGENTS.md`는 이 저장소에서 일하는 모든 에이전트에 대한 구속력 있는 컨텍스트입니다.

## 크레딧과 라이선스

- VidPilot은 **[AGPL-3.0-or-later](../LICENSE)** 자유 소프트웨어입니다.
- [jub0t](https://github.com/jub0t)의 자유·오픈소스 영상 편집기 **[Concat](https://github.com/jub0t/Concat)** 위에 세워졌습니다 — VidPilot은 그 포크로, 자체 이름과 마크로 배포됩니다([TRADEMARK.md](../TRADEMARK.md) 참조). Concat이라는 이름과 로고는 Concat 프로젝트에 속합니다.
- VidPilot이라는 이름과 마크는 이 프로젝트의 것입니다: 파일럿 셰브론 위를 나는 재생 삼각형 — `assets/brand/vidpilot-mark.svg`.
