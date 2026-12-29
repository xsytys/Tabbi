![Tabbi](../images/banner.svg)

# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · **한국어** · [Tiếng Việt](README.vi.md)

Tabbi는 Windows용 오픈 소스 펜 태블릿 드라이버입니다. osu!를 할 때는 작은 영역만 쓰고 그림을 그릴 때는 태블릿 전체를 쓸 수 있습니다. 각 프로필을 앱에 연결하면 앱을 전환할 때 프로필도 자동으로 바뀝니다.

**[설치 프로그램 다운로드 · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[사용 설명서 (EN)](../GUIDE.md) · [Русский](../GUIDE.ru.md) · [설정 예시 (EN)](../guide/HOWTO.md) · [문제 해결 (EN)](../guide/TROUBLESHOOTING.md)

## 어떤 파일을 받으면 되나요?

- [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) · 현재 계정에 설치하며 .NET이 포함되어 있습니다.
- [Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · 파일을 저장할 수 있는 폴더에 ZIP 전체를 압축 해제하세요. .NET이 포함되어 있습니다.
- [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0)이 이미 설치되어 있다면 이 작은 파일을 받으세요.

설정 창을 열려면 [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/)가 필요합니다. Windows Ink는 Windows 10 버전 1809 이상에서 사용할 수 있습니다. 실행 파일에는 Authenticode 서명이 없습니다. 실행 전에 받은 파일의 SHA-256을 [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)의 [SHA256SUMS.txt](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt)와 대조하세요.

## 처음 실행하기

1. 알림 영역에서 같은 태블릿을 제어하는 다른 프로그램을 종료하세요. 태블릿을 연결하고 `Tabbi.exe`를 엽니다.
2. 설정 마법사에서 Desktop과 화면 하나를 선택하세요. 모델명을 확인하고 ‘펜 및 버튼’에서 펜의 수치가 바뀌는지 살펴보세요.
3. ‘개요’에서 ‘펜 입력 사용’을 선택하고 ‘적용’을 누릅니다. 화면 네 모서리에 커서가 닿는지 확인하세요.
4. ‘프로필’에서 ‘복제’를 누르고 사본에 이름을 붙이세요. 창을 닫은 뒤에도 알림 영역 아이콘으로 입력을 일시 정지하거나 ‘종료’를 선택할 수 있습니다.

![태블릿이 연결되지 않은 개요 화면](../images/home-en.png)

*영어 화면 예시에서 드라이버는 실행 중입니다. 태블릿 연결 여부는 창 위쪽에서 확인할 수 있습니다.*

## 용도에 맞게 조정하기

**osu!** 게임 프로필은 절대 좌표 모드로 시작하며 필터는 꺼져 있습니다. 너비를 100 mm에서 70 mm로 줄이면 손을 덜 움직여도 화면 끝에 닿습니다. 목표를 자주 지나친다면 영역을 조금 넓혀 보세요. Competitive Mode는 미리 보기 갱신 빈도를 줄이고 기존 필터 설정은 유지합니다.

**그림 그리기.** Draw를 선택하고 그림 앱에서도 Windows Ink를 켜세요. 펜을 살짝 눌러도 선이 두꺼우면 필압 곡선의 첫 번째 조절점을 낮춰 보세요.

**모니터 두 대.** ‘매핑’에서 캔버스가 있는 화면만 선택하거나 두 화면을 모두 사용하세요. 원을 그려 가로세로 비율을 확인할 수 있습니다. ‘상대’ 모드에서는 마우스처럼 펜을 들었다가 다른 곳에 놓고 계속 움직일 수 있습니다. ‘설정’에서 표시 언어 열 가지 중 하나를 선택하세요.

Rust로 작성한 드라이버가 펜 데이터를 읽어 좌표를 계산합니다. ‘진단’에서 보정 필터를 켰을 때와 껐을 때의 궤적을 비교하세요. 데이터 수신 빈도와 처리 시간만으로는 CPU 사용률이나 화면에 선이 나타날 때까지의 지연을 알 수 없습니다.

[필터](../guide/FILTERS.md) · [측정 결과](../PERFORMANCE.md) · [CLI](../CLI.md)

## OpenTabletDriver에서 옮기기

양쪽 설정을 먼저 백업하세요. ‘프로필’에서 OTD의 `settings.json` 사본을 가져오고 미리 보기를 확인하세요. 확정하면 프로필이 교체되고 입력이 일시 정지됩니다. 원본 DLL은 ‘필터 → OTD · .NET 10 → 플러그인’에서 별도로 설치합니다.

> [!WARNING]
> DLL은 사용자 계정과 같은 권한으로 실행됩니다. 신뢰할 수 있는 코드만 허용하세요. 카탈로그에 있어도 osu!가 승인한 것은 아닙니다.

Tabbi는 OTD 팀과 독립된 프로젝트로 OTD의 태블릿 정의를 사용합니다. 총 361개가 등록되어 있습니다. beta.2에서는 682개 데이터 해석 사례를 OTD 0.6.8.1과 비교했습니다. 불러온 플러그인 버전 62개 중 45개에서 개별 기능을 테스트했습니다. 실제 태블릿과 Windows 11에서의 검증은 아직 남아 있습니다.

[태블릿 목록](../../COMPATIBILITY.md) · [DLL 설치](../guide/PLUGINS.md) · [플러그인 테스트 결과](../../PLUGIN_COMPATIBILITY.md) · [알려진 제한 사항](../../FEATURE_PARITY.md)

## 자주 묻는 질문

**커서가 움직이지 않나요?** 펜 입력과 선택한 화면을 확인하세요. 펜 수치도 그대로라면 다른 USB 포트를 사용해 보세요.

**Stable에서 404가 표시되나요?** 현재는 Beta만 배포합니다. ‘설정 → 업데이트’에서 Beta를 선택하고 ‘적용’과 ‘확인’을 차례로 누르세요. [beta.2](../../CHANGELOG.md)는 아직 배포되지 않았습니다.

**설정은 어디에 있나요?** 설치 버전은 `%LOCALAPPDATA%\Tabbi`, 포터블 버전은 `data` 폴더를 사용합니다. 복사하기 전에 Tabbi를 종료하세요. 프로필 기록에서 이전 설정으로 돌아갈 수 있습니다.

**어떻게 삭제하나요?** 자동 시작을 사용 중이라면 끄고 Tabbi를 종료하세요. 설치 버전은 Windows 설정에서 제거하세요. 포터블 버전은 데이터를 다른 곳에 백업한 뒤 압축을 푼 폴더를 삭제하세요.

문제를 신고할 때 모델명과 버전, 재현 순서를 적어 주세요. 파일을 공유하기 전에 내용을 확인하세요.

[문제 신고](https://github.com/xsytys/Tabbi/issues) · [개인정보 처리](../../PRIVACY.md) · [빌드 방법](../../CONTRIBUTING.md) · [구조](../../ARCHITECTURE.md)

[OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) · [기여자](../../CREDITS.md) · [LGPL-3.0-only](../../LICENSE) · [NOTICE](../../NOTICE.md) · [Third-party licenses](../../THIRD_PARTY_NOTICES.md)
