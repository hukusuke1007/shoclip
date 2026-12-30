<p align="center"><img src="../../apps/desktop/app-icon.svg" width="112" alt=""></p>

<h1 align="center">ShoClip</h1>

<p align="center">AI 에이전트를 위한 클립 도구</p>

<p align="center"><a href="https://shoclip.pages.dev/ko/"><b>shoclip.pages.dev</b></a></p>

<p align="center">
  <a href="https://github.com/hukusuke1007/shoclip/releases/latest"><img src="https://img.shields.io/github/v/release/hukusuke1007/shoclip?label=release" alt="latest release"></a>
  <a href="https://github.com/hukusuke1007/shoclip/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/hukusuke1007/shoclip/ci.yml?branch=main&label=CI" alt="CI"></a>
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/license-MIT-green" alt="license: MIT"></a>
  <a href="#설치"><img src="https://img.shields.io/badge/macOS-14%2B-blue" alt="macOS: 14 or later"></a>
  <a href="#설치"><img src="https://img.shields.io/badge/Ubuntu-26.04%2B-blue" alt="Ubuntu: 26.04 or later"></a>
</p>

<p align="center">
  <a href="#에이전트-연결"><img src="https://img.shields.io/badge/Codex-MCP-blueviolet" alt="Codex: MCP"></a>
  <a href="#에이전트-연결"><img src="https://img.shields.io/badge/Claude_Code-MCP-blueviolet" alt="Claude Code: MCP"></a>
  <a href="#에이전트-연결"><img src="https://img.shields.io/badge/Antigravity-MCP-blueviolet" alt="Antigravity: MCP"></a>
  <a href="#에이전트-연결"><img src="https://img.shields.io/badge/Grok_Build-MCP-blueviolet" alt="Grok Build: MCP"></a>
  <a href="#에이전트-연결"><img src="https://img.shields.io/badge/OpenCode-MCP-blueviolet" alt="OpenCode: MCP"></a>
</p>

<p align="center">
  <a href="../../README.md">English</a> |
  <a href="README.ja.md">日本語</a> |
  <a href="README.zh-Hans.md">简体中文</a> |
  <a href="README.zh-Hant.md">繁體中文</a> |
  한국어 |
  <a href="README.es.md">Español</a> |
  <a href="README.fr.md">Français</a> |
  <a href="README.it.md">Italiano</a> |
  <a href="README.pt.md">Português</a>
</p>

---

## 화면에서 일어나는 일을 에이전트에게 보여 주세요

화면의 원하는 영역을 드래그해 이미지나 비디오로 만들고, 그대로 에이전트에 전달하세요. MCP로 연결하면 에이전트가 직접 화면을 캡처할 수도 있습니다.

<p align="center"><img src="../images/story.ko.webp" width="720" alt="차트를 이미지와 비디오로 캡처해 에이전트에 드래그하면, 에이전트가 차트를 파란색으로 바꾸고 직접 캡처해 확인함"></p>

ShoClip은 메뉴 막대에 상주하는 macOS·Ubuntu용 무료 데스크탑 앱입니다. 터미널에서 쓰는 `shoclip` 명령어도 있습니다. 계정이 필요 없고, ShoClip이 캡처한 것을 어딘가로 보내는 일도 없습니다.

- **[Mac용 다운로드](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)** (Apple Silicon, macOS 14 이상)
- **[Linux용 다운로드](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb)** (Ubuntu 26.04 이상, x64)

arm64용과 다른 설치 방법은 [설치](#설치)를 참고하세요.

## 할 수 있는 일

### 캡처해서 바로 전달

<img src="../images/paste.ko.webp" width="552" alt="캡처한 이미지를 ⌘V로 에이전트의 입력란에 붙여넣음">

- ⇧⌘1을 누르고 드래그하면 이미지를, ⇧⌘2를 누르고 드래그하면 비디오를 캡처합니다. 녹화는 손을 떼면 시작되고, ‘중단’을 누르면 끝납니다.
- 에이전트의 입력란에 ⌘V로 붙여넣거나, 게가 들고 있는 캡처를 드래그하세요. 파일은 데스크탑에도 남으며, 다른 폴더로 바꿀 수 있습니다.
- 비디오를 볼 수 없는 에이전트라면 [MCP로 연결](#에이전트-연결)한 뒤 “방금 캡처한 것을 봐 줘”라고 부탁하세요. 화면이 바뀐 순간들이 이미지로 전달됩니다.
- 같은 캡처를 Slack이나 GitHub Pull Request에 붙여넣어 다른 사람에게 보여 줄 수도 있습니다.

### 에이전트도 직접 캡처합니다

<img src="../images/ask.ko.webp" width="552" alt="에이전트가 화면을 캡처해 어긋난 버튼을 찾아 고침">

[MCP로 연결](#에이전트-연결)하면 만든 것이 의도대로 보이는지 에이전트가 직접 캡처하고 녹화해서 확인합니다. “시뮬레이터를 캡처해서 여백을 확인해 줘”처럼 부탁하세요. 녹화 중에는 빨간 테두리와 중단 버튼이 표시되며, 직접 중단할 수 있습니다.

### 작동했다는 증거를 비디오로

<img src="../images/proof.ko.webp" width="552" alt="터미널에서 테스트가 실행되는 동안 ShoClip이 윈도우를 녹화하고 after.mp4가 만들어짐">

에이전트가 “작동합니다”라고 하면 직접 눈으로 확인하세요. `shoclip` 명령어는 테스트 같은 명령어가 실행되는 동안만 녹화해 MP4로 남기고, 그 명령어의 종료 코드를 반환합니다.

```sh
shoclip record --window "MyApp" -o after.mp4 -- pnpm test:e2e
```

Ubuntu에서는 `--window` 대신 `--region 0,0,640,720`처럼 영역을 지정하세요.

### 여러 개를 동시에

녹화하면서 다음 녹화를 시작하거나 이미지를 캡처할 수 있습니다. 녹화마다 중단 버튼이 있고, 캡처한 것은 나란히 표시됩니다. 녹화 중에 영역을 옮기거나 크기를 바꿀 수도 있습니다.

## 에이전트 연결

‘설정’ > ‘에이전트’에서 사용하는 에이전트를 선택하고 ‘터미널에서 실행’을 누르세요. 명령어를 직접 실행해도 됩니다.

```sh
app=/Applications/ShoClip.app/Contents/MacOS/shoclip    # Ubuntu: /usr/bin/shoclip

codex mcp add shoclip -- $app mcp                       # Codex
claude mcp add --scope user shoclip -- $app mcp         # Claude Code
agy mcp add shoclip -- $app mcp                         # Antigravity
grok mcp add --scope user shoclip -- $app mcp           # Grok Build
opencode mcp add --global shoclip -- $app mcp           # OpenCode
```

다른 에이전트에는 위의 전체 경로를 붙인 `shoclip mcp`를 stdio 서버로 등록하세요.

에이전트의 캡처는 처음에 켜져 있습니다. 켜져 있는 동안에는 같은 컴퓨터의 다른 프로그램도 ShoClip을 통해 캡처할 수 있습니다. ‘설정’ > ‘에이전트’에서 끌 수 있습니다.

## 설치

### macOS

Apple Silicon Mac과 macOS 14 이상이 필요합니다. [ShoClip.dmg](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip.dmg)를 다운로드해 열고 ShoClip을 ‘응용 프로그램’으로 드래그하세요. 처음 캡처할 때 macOS가 화면 기록 권한을 요청합니다.

`shoclip` 명령어를 쓰려면 링크를 만드세요.

```sh
mkdir -p ~/.local/bin && ln -s /Applications/ShoClip.app/Contents/MacOS/shoclip ~/.local/bin/shoclip
```

### Ubuntu

표준 데스크탑을 쓰는 Ubuntu 26.04 이상이 필요합니다. [x64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-x64.deb) 또는 [arm64](https://github.com/hukusuke1007/shoclip/releases/latest/download/ShoClip-linux-arm64.deb) 패키지를 다운로드해 apt로 설치하세요. `shoclip` 명령어도 함께 설치됩니다.

```sh
sudo apt install ./ShoClip-linux-*.deb
```

### 명령어로 설치

```sh
curl -fsSL https://raw.githubusercontent.com/hukusuke1007/shoclip/main/install.sh | sh
```

macOS와 Ubuntu 모두 다음 한 줄로 앱과 `shoclip` 명령어가 설치됩니다. 다시 실행하면 업데이트됩니다.

새 버전이 나오면 ShoClip이 자동으로 찾습니다. 업데이트는 ShoClip 메뉴에서 할 수 있습니다.

### 소스에서 빌드

[Rust](https://rustup.rs), [Node.js](https://nodejs.org) 24, [pnpm](https://pnpm.io)이 필요합니다. Mac에서는 Xcode 명령어 라인 도구도 필요합니다.

```sh
git clone https://github.com/hukusuke1007/shoclip.git && cd shoclip

# macOS
pnpm install && pnpm run app

# Ubuntu
scripts/ci-linux.sh && pnpm install && pnpm --filter desktop tauri build --bundles deb
```

## 단축키

| | Mac | Ubuntu |
| --- | --- | --- |
| 이미지 캡처 | ⇧⌘1 | Ctrl+Shift+1 |
| 비디오 녹화 | ⇧⌘2 | Ctrl+Shift+2 |
| 영역 선택 취소 | Esc | Esc |
| 캡처한 것 닫기 | Esc | Esc |
| 녹화한 비디오 재생, 일시 정지 | Space | Space |
| 캡처한 것을 휴지통으로 이동 | ⇧⌘⌫ | 버튼 사용 |

Ubuntu에서는 캡처한 것 위로 포인터를 옮긴 뒤 Esc나 스페이스를 누르세요. 단축키는 설정에서 바꿀 수 있습니다. 자세한 사용법은 [가이드(영어)](../GUIDE.md)에 있습니다.

## 개인정보 보호

캡처한 것과 설정은 사용자의 컴퓨터에 남습니다. ShoClip은 업데이트를 위해서만 통신합니다. 시작할 때와 1시간마다 GitHub에 새 버전이 있는지 확인하고, 요청할 때 다운로드합니다. 자동 확인은 설정에서 끌 수 있습니다. 에이전트에 전달한 것은 그 에이전트가 사용하는 AI 서비스로 전송됩니다. 자세한 내용은 [개인정보 처리방침(영어)](https://shoclip.pages.dev/privacy)을 참고하세요.

## 알려진 제한

- 소리와 카메라 녹화, 편집은 할 수 없습니다.
- GIF는 1분에서 멈춥니다. 설정에서 10분까지 늘릴 수 있습니다. MP4는 처음에 제한이 없습니다.
- Ubuntu용 비디오는 MP4(VP9)뿐입니다. X처럼 H.264를 요구하는 서비스에는 변환한 뒤 게시하세요.
- Ubuntu에서 에이전트와 `shoclip` 명령어는 디스플레이나 그 일부만 캡처할 수 있고, 윈도우는 지정할 수 없습니다.
- Ubuntu용은 arm64 가상 머신에서 테스트했으며, x64 PC에서는 아직 테스트하지 않았습니다.

## 기여하기

준비 방법, 검사, 설계 문서는 [CONTRIBUTING.md](../../CONTRIBUTING.md)에 있습니다(일본어).

## 라이선스

[MIT](../../LICENSE). 사용한 라이브러리의 라이선스는 앱의 ‘설정’ > ‘앱 정보’에서 볼 수 있습니다.

ShoClip은 비공식 프로젝트이며 Anthropic, OpenAI, Google, xAI, OpenCode와 제휴하거나 승인을 받지 않았습니다. 제품 이름과 로고는 각 소유자의 것입니다.
