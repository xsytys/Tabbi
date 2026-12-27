# Tabbi · Windows 10 및 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · **한국어** · [Tiếng Việt](README.vi.md)

Tabbi는 Rust로 개발한 오픈 소스 펜 태블릿 드라이버입니다. osu!를 할 때는 작은 영역만 쓰고 그림을 그릴 때는 태블릿 전체를 쓰고 싶다면 두 설정을 프로필로 저장하세요. Windows 알림 영역에서 바로 전환할 수 있습니다.

## Tabbi 다운로드 · Windows x64 · Beta

**[권장 설치 프로그램 (1.0.1-beta.1)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · [Portable ZIP (.NET 10 x64)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [릴리스 노트](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)

[태블릿 지원 현황](../../COMPATIBILITY.md) · [OTD 플러그인 테스트 결과](../../PLUGIN_COMPATIBILITY.md) · [개인정보 보호](../../PRIVACY.md)

## 용도에 맞게 설정하기

- **osu!** 처음에는 필터가 꺼져 있는 Competitive 프로필을 사용해 보세요. 기존 프로필에서 경쟁 모드를 켜면 영역과 버튼, 필터 설정이 그대로 유지됩니다. 미리 보기 갱신 빈도만 줄이고 펜이 보내는 보고서는 매번 처리합니다.
- **그림 그리기** Windows Ink를 사용하려면 Draw를 선택하세요. 살짝 눌러도 선이 너무 굵게 나오면 필압 곡선을 조절해 보세요. Ink는 Windows 10 버전 1809 이상과 호환 앱이 필요합니다.
- **듀얼 모니터** 그림을 그리는 화면에만 펜을 연결할 수 있습니다. 작업 영역과 화면의 가로세로 비율을 맞추면 원이 타원으로 찌그러지지 않습니다.

## 다운로드와 첫 실행

**Setup**은 현재 사용자 계정에 설치하고 바로 가기를 만듭니다. **Portable**은 쓰기 가능한 폴더에 ZIP 전체를 풀어 사용하세요. 용량이 작은 **Portable Net10**은 시스템에 설치된 [.NET 10 x64 런타임](https://dotnet.microsoft.com/download/dotnet/10.0)을 사용합니다. 다른 두 버전에는 .NET이 포함되어 있습니다. 화면 표시에는 [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/)가 필요합니다. EXE 파일에는 Authenticode 서명이 없으므로 실행 전에 SHA-256 값을 확인하세요.

1. 같은 태블릿을 제어하는 다른 드라이버를 종료하고 태블릿을 연결하세요. 일반 사용자 권한으로 **Tabbi.exe**를 실행하세요.
2. 모니터와 프로필을 선택한 후 펜촉과 버튼을 확인하세요. 출력을 켜고 설정을 적용한 다음 작업 영역의 네 모서리를 테스트하세요.
3. 창을 닫아도 알림 영역에서 출력을 일시 정지하거나 프로필을 바꿀 수 있습니다. 설정에서 Stable 또는 Beta 업데이트 채널을 선택하세요.

## OpenTabletDriver에서 옮기기

설정 사본을 가져온 뒤 매핑을 확인하세요. **필터 → OTD · .NET 10 → 플러그인**에서 원본 DLL을 찾을 수 있습니다. 플러그인은 사용자와 동일한 Windows 권한으로 실행되므로 신뢰할 수 있는 것만 허용하세요. 평활화 필터는 떨림을 줄이지만 지연이 늘어날 수 있습니다. OTD 목록에 있다는 사실이 osu!의 승인을 의미하지는 않습니다.

태블릿 정의 361개가 포함되어 있습니다. OTD 0.6.8.1용 플러그인을 버전별로 62개 불러왔고 그중 45개는 일부 기능을 메모리에서 테스트했습니다. 실제 태블릿과 Windows 11에서의 동작은 추가 검증이 필요합니다.

Tabbi는 OpenTabletDriver 팀과 독립된 프로젝트입니다. [제한 사항](../../FEATURE_PARITY.md) · [LGPL-3.0-only](../../LICENSE) · [타사 라이선스](../../THIRD_PARTY_NOTICES.md) · [빌드 방법](../../CONTRIBUTING.md) · [버그 신고](https://github.com/xsytys/Tabbi/issues)
