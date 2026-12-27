# Tabbi · Windows 10 und 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · **Deutsch** · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi ist ein unabhängiger, in Rust geschriebener Open-Source-Treiber für Grafiktabletts. Für osu! reicht dir eine kleine Fläche, beim Zeichnen möchtest du das ganze Tablett nutzen? Speichere beide Einstellungen als Profile und wechsle über das Symbol im Infobereich.

## Tabbi herunterladen · Windows x64 · Beta

**[Empfohlenes Installationsprogramm (1.0.1-beta.1)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · [Portable ZIP (.NET 10 x64)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [Versionshinweise](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)

[Tabletts](../../COMPATIBILITY.md) · [Getestete OTD-Plugins](../../PLUGIN_COMPATIBILITY.md) · [Datenschutz](../../PRIVACY.md)

## So findest du die passenden Einstellungen

- **osu!** Das Profil Competitive startet ohne Filter. Schaltest du den Modus in einem vorhandenen Profil ein, bleiben Fläche, Tasten und Filter erhalten. Die Vorschau wird seltener aktualisiert. Der Treiber verarbeitet weiterhin jede Stiftmeldung.
- **Zeichnen** Wähle Draw für Windows Ink. Ist der Strich schon bei leichtem Druck zu dick, passe die Druckkurve an. Ink setzt Windows 10 ab Version 1809 und eine kompatible Zeichenanwendung voraus.
- **Zwei Bildschirme** Ordne den Stift dem Bildschirm zu, auf dem du zeichnest. Mit dem passenden Seitenverhältnis bleiben Kreise rund.

## Installation und erster Start

**Setup** installiert Tabbi für dein Benutzerkonto und legt eine Verknüpfung an. Bei **Portable** entpackst du das gesamte ZIP in einen beschreibbaren Ordner. **Portable Net10** ist kleiner und setzt eine systemweite Installation von [.NET 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) voraus. Die anderen Pakete enthalten .NET. Die Oberfläche benötigt [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Die EXE-Dateien haben keine Authenticode-Signatur. Vergleiche vor dem Start die SHA-256-Prüfsummen.

1. Beende andere Treiber für dasselbe Tablett. Verbinde es und starte **Tabbi.exe** ohne Administratorrechte.
2. Wähle Bildschirm und Profil. Prüfe die Stiftspitze und die Tasten. Aktiviere die Ausgabe, übernimm die Änderungen und teste die Ecken der Fläche.
3. Schließe das Fenster. Im Infobereich kannst du die Ausgabe anhalten oder das Profil wechseln. Unter Einstellungen findest du die Update-Kanäle Stable und Beta.

## Wechsel von OpenTabletDriver

Importiere eine Kopie deiner Einstellungen und prüfe die Zuordnung. Unter **Filter → OTD · .NET 10 → Plugins** findest du Original-DLLs. Sie laufen mit deinen Windows-Rechten. Vertraue nur bekannten Quellen. Glättung kann Zittern verringern und die Eingabe verzögern. Der OTD-Katalog ist keine Freigabe durch osu!.

Tabbi enthält 361 Tablettdefinitionen. Für OTD 0.6.8.1 wurden 62 Plugin-Versionen geladen, bei 45 wurden einzelne Funktionen im Speicher getestet. Tests mit echten Tabletts und Windows 11 stehen noch aus.

Tabbi ist unabhängig vom OpenTabletDriver-Team. [Grenzen](../../FEATURE_PARITY.md) · [LGPL-3.0-only](../../LICENSE) · [Drittanbieter](../../THIRD_PARTY_NOTICES.md) · [Selbst kompilieren](../../CONTRIBUTING.md) · [Fehler melden](https://github.com/xsytys/Tabbi/issues)
