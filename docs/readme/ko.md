<h1 align="center">Folio</h1>

<p align="center">Unreal Engine 또는 Unity 게임 안에 무엇이 있는지 살펴보세요. 텍스처, 모델, 머티리얼, 데이터를 보고 필요한 것을 꺼낼 수 있습니다.</p>

<p align="center">
  <a href="../../LICENSE"><img src="https://img.shields.io/badge/licence-MIT-d9c08a?labelColor=161920" alt="라이선스: MIT"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-d9c08a?labelColor=161920" alt="Windows 10 및 11">
  <img src="https://img.shields.io/badge/Linux-x86__64-d9c08a?labelColor=161920" alt="Linux">
  <img src="https://img.shields.io/badge/Unreal%20Engine-4%20%7C%205-d9c08a?labelColor=161920" alt="Unreal Engine 4 및 5">
  <img src="https://img.shields.io/badge/Unity-2019%2B-d9c08a?labelColor=161920" alt="Unity 2019 이상">
</p>

<p align="center">
  <a href="../../README.md">English</a> ·
  <a href="zh-CN.md">简体中文</a> ·
  한국어 ·
  <a href="ja.md">日本語</a> ·
  <a href="de.md">Deutsch</a> ·
  <a href="fr.md">Français</a> ·
  <a href="es.md">Español</a> ·
  <a href="uk.md">Українська</a>
</p>

![Folio에서 돌려 볼 수 있는 유약 바른 병과 그 병이 있는 폴더](../images/ko/model.webp)

- 게임의 모든 파일을 폴더별로, 수십만 개라도 섬네일과 함께 둘러봅니다.
- 입력하는 즉시 어떤 파일이든 찾습니다.
- 텍스처를 입힌 모델을 돌려 보고 애니메이션을 재생하며 머티리얼, 데이터 테이블, 속성을 읽습니다.
- 파일, 폴더 또는 게임 전체를 이미지와 `.glb`와 `.json`으로, 또는 원본 파일 그대로 추출합니다.
- 패치가 어떤 파일을 바꿨는지, 바뀌기 전에는 어땠는지 확인합니다.

Folio는 읽기만 합니다. 게임을 절대 변경하지 않으며 네트워크도 절대 사용하지 않습니다.

## 시작하기

1. [최신 릴리스](https://github.com/tonewright/folio/releases/latest)에서 Folio를 내려받아 압축을 풉니다. Windows용은 `Folio-*-windows.zip`, Linux용은 `Folio-*-linux.tar.gz`입니다.
2. 게임을 종료합니다. Folio는 실행 중인 게임을 읽지 않습니다.
3. `Folio.exe`(Linux에서는 `folio`)를 실행하고 게임을 선택합니다. 목록에 없으면 [추가](#게임-추가하기)합니다.
4. 왼쪽에서 폴더를 선택한 다음 파일을 선택합니다.

> [!NOTE]
> Folio는 서명되어 있지 않아서 처음 실행할 때 Windows에서 경고가 나올 수 있습니다. 이때 할 일은 릴리스 페이지에 있습니다(영어).

Folio는 시작할 때 마지막으로 연 게임을 엽니다. 다른 게임은 오른쪽 위에서 선택합니다.

Windows에서는 [WebView2](https://developer.microsoft.com/microsoft-edge/webview2)가 필요하며, Windows 11에는 이미 들어 있습니다. Linux에서는 [WebKitGTK 4.1](https://webkitgtk.org)이 필요합니다. 패키지는 Debian 12 이상과 Ubuntu 22.04 이상에서 `libwebkit2gtk-4.1-0`, Fedora에서 `webkit2gtk4.1`, Arch에서 `webkit2gtk-4.1`입니다.

## 둘러보기

![폴더의 파일과 섬네일](../images/ko/browse.webp)

**폴더**는 게임이 실제로 불러오는 파일을 보여 줍니다. **아카이브**는 패치로 바뀐 파일까지 포함해 각 아카이브에 든 것을 보여 줍니다. 게임을 하기 전에 거기에서 **아카이브 닫기**를 선택하세요.

| 파일 | 볼 수 있는 것 |
| :--- | :--- |
| 텍스처 | 너비 4096픽셀까지의 이미지. 전체 또는 채널별로 |
| 모델 | 돌려 볼 수 있는 형태. 텍스처, 단색, 와이어프레임 또는 노멀로 |
| 애니메이션 | 맞는 모델에서 재생됩니다. 모델의 애니메이션을 보려면 모델 아래에서 **애니메이션 찾기**를 선택하세요. |
| 머티리얼 | 텍스처, 색, 숫자, 스위치와 부모 머티리얼 |
| 데이터 테이블 | 필터링할 수 있는 행 |
| 그 밖의 에셋 | 검색할 수 있는 속성과 사용하는 파일 |
| 텍스트 또는 이미지 | 파일 전체. 32 MB까지의 텍스트와 `.png` 같은 이미지 |
| 모든 파일 | 파일의 바이트 |

금색 이름을 선택하면 그 이름이 가리키는 파일이 열립니다.

<table>
  <tr>
    <td width="50%"><img src="../images/ko/material.webp" alt="머티리얼과 그 텍스처, 색, 숫자"></td>
    <td width="50%"><img src="../images/ko/table.webp" alt="행에서 텍스처로 이어지는 데이터 테이블"></td>
  </tr>
</table>

| 하려는 일 | 방법 |
| :--- | :--- |
| 모든 위치에서 파일 찾기 | 바로 입력하고 **Enter**로 첫 결과 열기 |
| 파일, 게임, 화면을 한꺼번에 검색 | **Ctrl+K** |
| 열린 파일에서 찾기 | **Ctrl+F** |
| 다음 또는 이전 파일 열기 | **↓** 및 **↑** |
| 뒤로 및 앞으로 이동 | **Alt+←** 및 **Alt+→** |
| 모델 돌리기, 옮기기, 확대하기 | 드래그, **Shift** 누른 채 드래그, 또는 스크롤 |
| 여러 파일 선택 | **Ctrl** 또는 **Shift** 누른 채 클릭, 또는 **Ctrl+A** |
| 패널 폭 조절하기 | 옆의 선을 드래그합니다. 선을 두 번 클릭하면 원래대로 돌아갑니다. |
| 검색, 선택 또는 파일에서 나가기 | **Escape** |

## 파일 추출하기

![대기열에 있는 파일과 폴더, 그리고 저장 위치](../images/ko/queue.webp)

1. 파일, 폴더 또는 아카이브를 마우스 오른쪽 버튼으로 클릭합니다. 먼저 여러 파일을 선택해도 됩니다.
2. **추출**을 선택하거나, 더 모으려면 **대기열에 추가**를 선택합니다. 대기열은 왼쪽 가장자리의 세 번째 버튼입니다.
3. 저장 위치와 형식을 고른 다음 **추출**을 선택합니다. 그동안 계속 둘러볼 수 있습니다.

| 형식 | 얻는 것 |
| :--- | :--- |
| **바로 사용 가능** | 텍스처는 `.png` 또는 `.dds`, 모델은 본과 색상 텍스처가 포함된 `.glb`, 나머지는 `.json` |
| **원본 파일** | 변경하지 않은 게임의 파일 |

파일은 게임에서의 폴더 구조를 유지하며, 선택한 폴더에 있는 같은 이름의 파일을 바꿉니다. 소리, 애니메이션, 표정 형태는 변환되지 않습니다. 변환할 수 없는 파일은 원본으로 저장되고 Folio가 그 이유를 알려 줍니다.

## 플러그인

![텍스처 옆에 열린 플러그인 패널과 해시](../images/ko/plugin.webp)

플러그인은 열린 파일 옆에 패널을 추가합니다. 첫 번째 플러그인인 [해시](../../plugins/hashes)는 모드가 텍스처나 모델을 가리킬 때 쓰는 해시를 보여 줍니다. [최신 릴리스](https://github.com/tonewright/folio/releases/latest)에서 내려받을 수 있습니다.

1. `.folioplugin` 파일을 Folio 창에 끌어다 놓거나, **설정**에서 **플러그인 추가**를 선택합니다.
2. 플러그인이 읽을 수 있는 것을 확인한 다음 **플러그인 추가**를 선택합니다.
3. 파일을 열고 오른쪽 위의 **플러그인**에서 플러그인을 선택합니다. 패널은 한 번에 하나만 표시됩니다.

플러그인은 허용한 것만 읽습니다. 인터넷에 연결하거나 파일을 바꾸거나 키를 볼 수 없습니다. 누가 만들었는지는 Folio가 확인하지 않습니다.

JavaScript 몇 줄로 [직접 만들 수도](../PLUGINS.md) 있습니다(영어).

## 게임 추가하기

Wuthering Waves(명조), Neverness to Everness, Silver Palace, Zenless Zone Zero(젠레스 존 제로)는 Steam, Epic Games, Kuro 런처가 알려 주는 위치와 각 드라이브 최상위의 `Games` 폴더에서 Folio가 알아서 찾습니다. 다른 게임은 **게임 추가**를 선택하세요.

| 설정 | 입력할 내용 |
| :--- | :--- |
| **아카이브 폴더** | 게임의 `.pak` 또는 `.utoc` 파일이 있는 폴더. 보통 `Content\Paks`입니다. Unity 게임은 이름이 `_Data`로 끝나는 폴더입니다. 안에 있는 폴더도 읽습니다. |
| **엔진 프리셋** | Unreal Engine 게임은 명조이거나 파일이 열리지 않는 경우가 아니면 첫 번째 항목을 그대로 두세요. Unity 게임은 **Unity 2019 이상**을 선택하세요. |
| **AES 키 파일** | 파일이 암호화된 경우 필요한 게임의 키. |
| **속성 매핑** | 해당 게임 버전에 맞는 `.usmap` 파일. 대부분의 Unreal Engine 5 게임에 필요합니다. |
| **키 파일** | Unity 전용: 젠레스 존 제로처럼 아카이브를 뒤섞는 게임의 변환 표를 16진수로 적은 `.txt` 파일. |
| **타입 구조** | Unity 전용: 각 타입의 필드를 적은 `.txt` 파일. 이 정보가 빠진 일부 게임에만 필요합니다. |
| **게임 프로세스** | 게임의 `.exe` 이름. Folio가 게임이 실행 중인지 알 수 있게 합니다. |

명조는 `Client\Content`와 `Client\Saved\Resources` 두 폴더를 이 순서로 추가하세요. 두 번째 폴더에는 게임의 업데이트가 있습니다.

### 키

Folio에는 키가 들어 있지 않으며 내려받지도 않습니다. 직접 준비한 파일을 지정하세요.

- `.json`: FModel이 읽는 형식.
- `.txt` 또는 `.keys`: 한 줄에 하나씩, 16진수 64자리 키.

Folio는 파일의 위치만 기억하고 내용은 절대 저장하지 않습니다.

## 문제가 있을 때

| 보이는 것 | 해결 방법 |
| :--- | :--- |
| 아카이브 옆에 **잠김** 표시 | 키가 필요합니다. 게임이 업데이트되면 새 키 파일을 구한 다음 게임을 다시 여세요. |
| 게임을 종료하라는 안내 | 게임이 실행되는 동안에는 아무것도 읽지 않습니다. 방금 종료했다면 잠시 기다리세요. |
| 모델이나 속성이 열리지 않음 | 해당 게임 버전의 **속성 매핑**을 추가하거나 다른 **엔진 프리셋**을 사용해 보세요. |
| 모델이 설치되어 있지 않음 | 게임이 아직 이 부분을 내려받지 않았습니다. |
| 모델이 창백하거나 밋밋해 보임 | Folio는 모델의 색상 텍스처를 보여 주며, 게임이 더하는 효과는 보여 주지 않습니다. |
| 새로 나왔거나 많이 변형된 게임 | Folio가 읽지 못하는 자체 형식일 수 있습니다. [알려 주세요](https://github.com/tonewright/folio/issues/new/choose). |
| 그 밖의 문제가 생긴다 | **세부 정보**와 **세부 정보 복사**를 차례로 선택한 뒤 [알려 주세요](https://github.com/tonewright/folio/issues/new/choose). |

## 언어

Folio는 영어, 중국어, 한국어, 일본어, 독일어, 프랑스어, 스페인어, 우크라이나어를 지원합니다. **설정**에서 언어를 선택하세요. 아직 원어민이 번역을 검토하지 않았으므로 [수정 제안](../../CONTRIBUTING.md#translate)을 환영합니다.

## 참여하기

[CONTRIBUTING](../../CONTRIBUTING.md)에는 Folio를 빌드하고 수정하는 방법, [ARCHITECTURE](../ARCHITECTURE.md)에는 구조, [CHANGELOG](../../CHANGELOG.md)에는 바뀐 점이 있습니다. 모두가 [행동 강령](https://github.com/tonewright/.github/blob/main/CODE_OF_CONDUCT.md)을 따릅니다. 이 문서들은 영어로 되어 있습니다.

## 라이선스

Folio 자체 코드는 [MIT 라이선스](../../LICENSE)를 따릅니다. 빌드한 Folio에는 GPL-3.0-or-later 라이브러리가 들어 있으므로 배포할 때는 GPL을 따릅니다. 자세한 내용은 [NOTICES](../../NOTICES.md)에 있습니다.

Unreal Engine은 Epic Games의 상표이고 Unity는 Unity Technologies의 상표입니다. Folio는 두 회사나 Folio가 읽는 게임의 스튜디오와 아무 관련이 없습니다. 열 권리가 있는 파일에만 사용하세요.
