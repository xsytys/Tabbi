# Tabbi · Windows 10 和 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · **简体中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi 是一款用 Rust 编写的独立开源数位板驱动。如果你玩 osu! 时只用一小块区域，画画时又想用整块板面，可以分别保存两套配置，直接从 Windows 系统托盘切换。

## 下载 Tabbi · Windows x64 · Beta

**[推荐安装程序 (1.0.1-beta.1)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · [Portable ZIP (.NET 10 x64)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [发行说明](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)

[数位板支持情况](../../COMPATIBILITY.md) · [OTD 插件测试结果](../../PLUGIN_COMPATIBILITY.md) · [隐私](../../PRIVACY.md)

## 按用途调整设置

- **玩 osu!** 时，可以先试试 Competitive 预设。它默认关闭所有滤镜。在已有配置中开启竞技模式，会保留原来的区域、按键和滤镜。预览刷新频率会降低，驱动仍会处理数位笔上报的每一份数据。
- **画画** 时，选择 Draw 使用 Windows Ink。如果轻轻一碰就画出很粗的线条，可以调整压感曲线。Ink 需要 Windows 10 1809 或更高版本以及支持它的绘图软件。
- **用两台显示器** 时，可以只把笔映射到画画用的那块屏幕。让工作区域和屏幕保持相同的宽高比，画出的圆就不会变成椭圆。

## 下载与首次使用

**Setup** 会为当前用户安装程序并创建快捷方式。使用 **Portable** 时，请将整个 ZIP 解压到可写入的文件夹。**Portable Net10** 体积更小，需要系统已安装 [.NET 10 x64 运行时](https://dotnet.microsoft.com/download/dotnet/10.0)。另外两个版本自带 .NET。界面需要 [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/)。EXE 文件未使用 Authenticode 签名，请在运行前核对发布页上的 SHA-256 校验值。

1. 关闭正在控制同一块数位板的其他驱动。连接数位板，用普通用户权限启动 **Tabbi.exe**。
2. 选择显示器和配置，检查笔尖和按键。启用输出并应用设置，再用笔测试工作区域的四个角。
3. 关闭窗口后，托盘图标会保留。你可以从这里暂停输出或切换配置。在设置中可选择 Stable 或 Beta 更新通道。

## 从 OpenTabletDriver 迁移

导入一份设置副本，启用输出前先检查映射。在 **滤镜 → OTD · .NET 10 → 插件** 中可以找到原版 DLL。插件拥有与你相同的 Windows 权限，请只授权可信来源。平滑滤镜可以减少抖动，也可能增加延迟。收录在 OTD 目录中并不代表获得了 osu! 官方认可。

数据库包含 361 个数位板配置。针对 OTD 0.6.8.1，已测试加载 62 个插件版本，其中 45 个版本还做了部分功能的内存测试。实际数位板和 Windows 11 上的表现仍需验证。

Tabbi 独立于 OpenTabletDriver 团队开发。[已知限制](../../FEATURE_PARITY.md) · [LGPL-3.0-only](../../LICENSE) · [第三方许可](../../THIRD_PARTY_NOTICES.md) · [从源码构建](../../CONTRIBUTING.md) · [报告问题](https://github.com/xsytys/Tabbi/issues)
