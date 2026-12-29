![Tabbi](../images/banner.svg)

# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · **日本語** · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi は Windows 用のオープンソースのペンタブレットドライバーです。osu! では手元の狭い範囲を使い、絵を描くときは全面を使えます。プロファイルをアプリに関連付けておけば、アプリに合わせて自動で切り替えられます。

**[インストーラーをダウンロード · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[使い方 (EN)](../GUIDE.md) · [Русский](../GUIDE.ru.md) · [設定例 (EN)](../guide/HOWTO.md) · [トラブル対処 (EN)](../guide/TROUBLESHOOTING.md)

## どのファイルを選ぶか

- [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) · 現在のユーザー用にインストールします。.NET が付属します。
- [Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · 書き込み可能なフォルダーに ZIP 全体を展開します。.NET が付属します。
- [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) が導入済みの場合に使える小容量版です。

設定画面には [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) が必要です。Windows Ink は Windows 10 バージョン 1809 以降で利用できます。実行ファイルに Authenticode 署名はありません。起動前にダウンロードしたファイルの SHA-256 を [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1) の [SHA256SUMS.txt](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt) と照合してください。

## 初めて使うとき

1. 同じタブレットを使うほかのドライバーを通知領域から終了します。タブレットを接続し、`Tabbi.exe` を開きます。
2. ウィザードで Desktop と画面を一つ選びます。機種名と「ペンとボタン」の数値を確認します。
3. 「概要」で「ペン入力を有効化」にチェックを入れ、「適用」を押します。画面の四隅までカーソルが届くか試してください。
4. 「プロファイル」で「複製」を押し、コピーに名前を付けます。ウィンドウを閉じた後も通知領域から入力の一時停止や「終了」ができます。

![タブレット未接続時の概要画面](../images/home-en.png)

*英語表示の例です。ドライバーは起動しています。タブレットの接続状態は画面上部で確認できます。*

## 用途に合わせた調整

**osu!** ゲーム用プロファイルの初期設定は絶対座標で、フィルターはオフです。幅を 100 mm から 70 mm に狭めると、短い動きで画面の端まで届きます。目標を通り過ぎる場合は少し広げてみてください。Competitive Mode はプレビューの更新頻度を下げ、設定済みのフィルターはそのまま残します。

**イラスト。** Draw を選び、作画アプリでも Windows Ink を有効にします。軽く描いても線が太い場合は、筆圧カーブの最初の調整点を下げます。

**モニターが二台ある場合。** 「マッピング」でキャンバスのある画面だけを選ぶか、両方を使います。円を描いて縦横比を確認してください。「相対」モードならマウスのようにペンを持ち上げて置き直せます。「設定」で表示言語を 10 言語から選べます。

Rust 製のドライバーがペンのデータを読み、座標を計算します。「診断」で平滑化の有無による軌跡の違いを比べられます。受信頻度と処理時間だけでは、CPU 使用率や線が表示されるまでの遅延は分かりません。

[フィルター](../guide/FILTERS.md) · [測定結果](../PERFORMANCE.md) · [CLI](../CLI.md)

## OpenTabletDriver からの移行

両方の設定をバックアップします。「プロファイル」で OTD の `settings.json` のコピーをインポートし、プレビューを確認してください。確定するとプロファイルが置き換わり、入力が一時停止します。元の DLL は「フィルター → OTD · .NET 10 → プラグイン」から別途導入します。

> [!WARNING]
> DLL はユーザーと同じ権限で動作します。信頼できるコードだけを許可してください。カタログへの掲載は osu! による承認を意味しません。

Tabbi は OTD チームから独立したプロジェクトで、OTD の機種定義を利用しています。登録は 361 件です。beta.2 では 682 件の解析結果を OTD 0.6.8.1 と比較しました。読み込めたプラグイン 62 バージョンのうち、45 件で個別の機能を試しました。実機と Windows 11 での確認はこれからです。

[対応機種の一覧](../../COMPATIBILITY.md) · [DLL の導入](../guide/PLUGINS.md) · [プラグインのテスト結果](../../PLUGIN_COMPATIBILITY.md) · [既知の制限](../../FEATURE_PARITY.md)

## よくある質問

**カーソルが動かないときは？** ペン入力と選択中の画面を確認します。ペンの数値も変化しなければ別の USB ポートを試してください。

**Stable で 404 が出るのはなぜ？** 現在の公開版は Beta のみです。「設定 → 更新」で Beta を選び、「適用」「確認」の順に押します。[beta.2](../../CHANGELOG.md) はまだ公開されていません。

**設定の保存先は？** インストール版は `%LOCALAPPDATA%\Tabbi`、ポータブル版は `data` フォルダーです。コピーの前に Tabbi を終了してください。プロファイルの履歴から以前の設定に戻せます。

**削除するには？** 自動起動を有効にしていれば解除し、Tabbi を終了します。インストール版は Windows の設定からアンインストールします。ポータブル版はデータを別の場所に保存してから展開先のフォルダーを削除します。

不具合の報告には機種名、バージョン、再現手順を添えてください。ファイルを共有する前に内容を確認してください。

[不具合の報告](https://github.com/xsytys/Tabbi/issues) · [プライバシー](../../PRIVACY.md) · [ビルド手順](../../CONTRIBUTING.md) · [設計](../../ARCHITECTURE.md)

[OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) · [謝辞](../../CREDITS.md) · [LGPL-3.0-only](../../LICENSE) · [NOTICE](../../NOTICE.md) · [Third-party licenses](../../THIRD_PARTY_NOTICES.md)
