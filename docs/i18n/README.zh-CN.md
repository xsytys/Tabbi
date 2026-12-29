![Tabbi](../images/banner.svg)

# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · **简体中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi 是一款适用于 Windows 的开源数位板驱动。玩 osu! 时可以只用板面的一小块区域，画画时再用整块板面。把两套设置保存为配置文件并关联到对应的应用，切换应用时就能自动切换配置。

**[下载安装程序 · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[使用指南 (EN)](../GUIDE.md) · [Русский](../GUIDE.ru.md) · [设置示例 (EN)](../guide/HOWTO.md) · [故障排查 (EN)](../guide/TROUBLESHOOTING.md)

## 选择下载版本

- [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) · 为当前用户安装，已包含 .NET。
- [Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · 将整个压缩包解压到有写入权限的文件夹，已包含 .NET。
- [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · 体积较小，适合已安装 [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) 的电脑。

设置窗口需要 [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/)。使用 Windows Ink 需要 Windows 10 1809 或更高版本。可执行文件没有 Authenticode 签名。运行前请对照 [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1) 的 [SHA256SUMS.txt](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt) 核对下载文件的 SHA-256。

## 第一次使用

1. 从系统托盘退出其他控制同一块数位板的程序。连接数位板，打开 `Tabbi.exe`。
2. 在向导中选择 Desktop 和一个屏幕。确认型号，在“笔和按键”中查看笔的读数。
3. 在“概览”勾选“启用笔输入”，点击“应用”。移动笔，试试光标能否到达屏幕四角。
4. 在“配置文件”点击“复制”，给副本取名。关闭窗口后仍可通过托盘图标暂停输入或选择“退出”。

![未连接数位板时的概览页](../images/home-en.png)

*这张英文界面截图中，驱动已启动。数位板是否连接要看窗口上方的设备信息。*

## 按用途调整设置

**osu!** 游戏配置默认使用绝对模式，未启用滤镜。将区域宽度从 100 毫米缩到 70 毫米，手移动更短的距离就能横跨屏幕。如果经常滑过目标，可以把区域调宽一些。Competitive Mode 会降低预览刷新频率，保留已经设置的滤镜。

**绘画。** 选择 Draw，并在绘画软件中启用 Windows Ink。轻轻落笔时线条仍然太粗，就把压力曲线的第一个调节点往下移。

**双屏。** 在“映射”中选画布所在的屏幕，也可以让板面覆盖整个桌面。画个圆，看看长宽比例是否合适。在“相对”模式下，可以像用鼠标那样抬笔换个位置继续移动。“设置”里有十种界面语言可选。

Rust 驱动读取笔的数据并计算坐标。在“诊断”里对比开启和关闭平滑后的轨迹。数据到达频率和单次处理时间无法直接反映 CPU 占用率或落笔到显示的延迟。

[滤镜](../guide/FILTERS.md) · [性能测量](../PERFORMANCE.md) · [CLI](../CLI.md)

## 从 OpenTabletDriver 迁移

先备份两边的设置。在“配置文件”中导入 OTD 的 `settings.json` 副本，查看预览。确认后会替换现有配置并暂停输入。原版 DLL 需在“滤镜 → OTD · .NET 10 → 插件”中单独安装。

> [!WARNING]
> DLL 拥有当前用户的权限。请只授权可信的代码。插件被目录收录并不代表 osu! 认可其用途。

Tabbi 独立于 OTD 团队，使用了该项目的数位板定义。数据库共收录 361 条定义。beta.2 的软件测试将 682 个解析用例与 OTD 0.6.8.1 进行了对比。成功加载的 62 个插件版本中，有 45 个测试了具体功能。实体数位板和 Windows 11 仍待验证。

[数位板列表](../../COMPATIBILITY.md) · [安装 DLL](../guide/PLUGINS.md) · [插件测试结果](../../PLUGIN_COMPATIBILITY.md) · [已知限制](../../FEATURE_PARITY.md)

## 常见问题

**光标不动？** 检查笔输入开关和当前屏幕。如果笔的读数也没有变化，试试其他 USB 接口。

**Stable 提示 404？** 目前只发布了 Beta 版本。在“设置 → 更新”中选择 Beta，依次点击“应用”和“检查”。[beta.2](../../CHANGELOG.md) 尚未发布。

**设置保存在哪？** 安装版使用 `%LOCALAPPDATA%\Tabbi`，便携版使用 `data` 文件夹。复制前先退出 Tabbi。也可以从配置历史记录恢复之前的设置。

**如何卸载？** 如果开启了登录时自启动，先将其关闭，再退出 Tabbi。安装版可从 Windows 设置中卸载。便携版请先把数据备份到别处，再删除解压后的文件夹。

反馈问题时请提供型号、版本和复现步骤。分享导出文件前请检查其中的个人信息。

[反馈问题](https://github.com/xsytys/Tabbi/issues) · [隐私](../../PRIVACY.md) · [编译方法](../../CONTRIBUTING.md) · [架构](../../ARCHITECTURE.md)

[OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) · [致谢](../../CREDITS.md) · [LGPL-3.0-only](../../LICENSE) · [NOTICE](../../NOTICE.md) · [Third-party licenses](../../THIRD_PARTY_NOTICES.md)
