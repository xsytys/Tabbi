# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · **日本語** · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi は Rust で開発したオープンソースのペンタブレット用ドライバーです。osu! では手元の狭い範囲だけを使い、絵を描くときはタブレット全体を使いたい場合、それぞれの設定をプロファイルに保存して Windows の通知領域から切り替えられます。

## Tabbi をダウンロード · Windows x64 · Beta

**[推奨インストーラー (1.0.1-beta.1)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · [Portable ZIP (.NET 10 x64)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [リリースノート](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)

[タブレットの対応状況](../../COMPATIBILITY.md) · [OTD プラグインのテスト結果](../../PLUGIN_COMPATIBILITY.md) · [プライバシー](../../PRIVACY.md)

## 用途に合わせる

- **osu!** では、まずフィルターがすべてオフの Competitive プリセットを試せます。今のプロファイルで競技モードをオンにしても、操作範囲、ボタン、フィルターの設定は変わりません。プレビューの更新頻度を下げても、ペンのレポートは毎回処理します。
- **イラスト制作** には Windows Ink を使う Draw が便利です。軽く触れただけで線が太くなる場合は筆圧カーブを調整してください。Ink には Windows 10 バージョン 1809 以降と対応アプリが必要です。
- **モニターが 2 台ある場合** は、描画に使う画面だけを割り当てられます。操作範囲の縦横比を画面に合わせると、円が楕円にゆがむのを防げます。

## ダウンロードと初期設定

**Setup** は現在のユーザー用にインストールし、ショートカットを作成します。**Portable** は ZIP 全体を書き込み可能なフォルダーに展開してください。軽量版の **Portable Net10** にはシステムにインストール済みの [.NET 10 x64 ランタイム](https://dotnet.microsoft.com/download/dotnet/10.0) が必要です。ほかの 2 種類には .NET が含まれます。画面表示には [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) を使います。EXE に Authenticode 署名はありません。起動前に SHA-256 を照合してください。

1. 同じタブレットを制御するほかのドライバーを終了し、タブレットを接続します。通常のユーザー権限で **Tabbi.exe** を起動します。
2. モニターとプロファイルを選び、ペン先とボタンを確認します。出力を有効にして設定を適用し、操作範囲の四隅を試してください。
3. ウィンドウを閉じた後も通知領域から出力の一時停止やプロファイルの変更ができます。更新チャネルは設定で Stable または Beta を選べます。

## OpenTabletDriver からの移行

設定のコピーを読み込み、出力前に割り当てを確認してください。元の DLL は **フィルター → OTD · .NET 10 → プラグイン** から選べます。ユーザーと同じ Windows 権限で動作するため、信頼できるものだけを許可してください。平滑化は手ぶれを抑える一方、遅延が増えることがあります。OTD への掲載は osu! 公式の承認を意味しません。

361 件のタブレット定義を収録しています。OTD 0.6.8.1 向けプラグインをバージョン別に 62 件読み込み、うち 45 件で一部の機能をメモリ上で試験しました。実機と Windows 11 での動作は未検証です。

Tabbi は OpenTabletDriver チームとは独立したプロジェクトです。[制限事項](../../FEATURE_PARITY.md) · [LGPL-3.0-only](../../LICENSE) · [第三者ライセンス](../../THIRD_PARTY_NOTICES.md) · [ビルド手順](../../CONTRIBUTING.md) · [不具合の報告](https://github.com/xsytys/Tabbi/issues)
