![Tabbi](../images/banner.svg)

# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · **Deutsch** · [Español](README.es.md) · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi ist ein freier Grafiktablett-Treiber für Windows. Du kannst für osu! einen kleinen Ausschnitt und zum Zeichnen die ganze Fläche nutzen. Verknüpfe beide Profile mit den passenden Anwendungen, damit Tabbi beim Wechsel der Anwendung umschalten kann.

**[Setup herunterladen · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Handbuch (EN)](../GUIDE.md) · [Русский](../GUIDE.ru.md) · [Beispiele (EN)](../guide/HOWTO.md) · [Fehlersuche (EN)](../guide/TROUBLESHOOTING.md)

## Welches Paket passt?

- [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) · Für dein Benutzerkonto. .NET ist enthalten.
- [Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · Entpacke alle Dateien in einen beschreibbaren Ordner. .NET ist dabei.
- [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · Kleinerer Download, wenn [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) schon installiert ist.

Das Fenster benötigt [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Für Windows Ink brauchst du mindestens Windows 10 Version 1809. Die EXE-Dateien haben keine Authenticode-Signatur. Vergleiche vor dem Start den SHA-256-Wert mit [SHA256SUMS.txt](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt) aus [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1).

## Erster Start

1. Beende andere Programme für dasselbe Tablett auch im Infobereich. Schließe das Tablett an und öffne `Tabbi.exe`.
2. Wähle im Assistenten Desktop und einen Bildschirm. Prüfe Modell und Stiftwerte unter „Stift & Tasten“.
3. Setze in der Übersicht den Haken bei „Stifteingabe aktivieren“. Klicke auf „Anwenden“ und fahre alle vier Ecken ab.
4. Wähle unter Profile „Duplizieren“ und benenne die Kopie. Nach dem Schließen des Fensters kannst du im Infobereich pausieren oder „Beenden“ wählen.

![Übersicht in Tabbi ohne angeschlossenes Tablett](../images/home-en.png)

*Die englische Testansicht zeigt den laufenden Treiber. Ob ein Tablett erkannt wurde, steht oben im Fenster.*

## Fläche und Stift anpassen

**osu!** Das Spielprofil startet mit absoluter Zuordnung ohne Filter. Bei 70 statt 100 mm Breite bewegst du die Hand kürzer. Schießt du oft über das Ziel hinaus, probiere eine größere Fläche. Competitive Mode aktualisiert die Vorschau seltener. Deine Filter bleiben erhalten.

**Zeichnen.** Wähle Draw und Windows Ink auch im Zeichenprogramm. Werden leichte Striche zu dick, senke den ersten Punkt der Druckkurve.

**Zwei Bildschirme.** Wähle unter Zuordnung einen Bildschirm für die Leinwand oder beide für den Desktop. Prüfe mit einem Kreis, ob das Seitenverhältnis stimmt. Im Modus „Relativ“ kannst du den Stift wie eine Maus umsetzen. In den Einstellungen stehen zehn Sprachen zur Wahl.

Der Rust-Treiber liest Stiftmeldungen und berechnet die Position. Vergleiche die Bewegung in der Diagnose mit und ohne Glättung. Empfangsrate und Rechenzeit sagen wenig über CPU-Last und sichtbare Verzögerung aus.

[Filter](../guide/FILTERS.md) · [Messungen](../PERFORMANCE.md) · [CLI](../CLI.md)

## Von OpenTabletDriver wechseln

Sichere beide Konfigurationen. Importiere unter Profile eine Kopie der OTD-Datei `settings.json`. Prüfe die Vorschau. Die Übernahme ersetzt die Profile und pausiert die Eingabe. Originale DLLs installierst du unter Filter → OTD · .NET 10 → Plugins.

> [!WARNING]
> Eine DLL läuft mit deinen Benutzerrechten. Erlaube nur vertrauenswürdigen Code. Ein Katalogeintrag bedeutet keine Freigabe durch osu!.

Tabbi ist unabhängig vom OTD-Team und nutzt dessen Tablettdaten. Es gibt 361 Definitionen. Für beta.2 wurden 682 Parserfälle mit OTD 0.6.8.1 verglichen. 62 Plugin-Versionen ließen sich laden, bei 45 wurden einzelne Funktionen geprüft. Tests mit echten Tabletts und unter Windows 11 stehen aus.

[Tabletts](../../COMPATIBILITY.md) · [DLLs einrichten](../guide/PLUGINS.md) · [Plugin-Tests](../../PLUGIN_COMPATIBILITY.md) · [Einschränkungen](../../FEATURE_PARITY.md)

## Häufige Fragen

**Der Zeiger steht still?** Prüfe zuerst die Eingabe und den aktiven Bildschirm. Wenn sich auch die Stiftwerte nicht ändern, versuche einen anderen USB-Anschluss.

**404 bei Stable?** Bisher gibt es nur Beta. Unter Einstellungen → Updates kannst du Beta wählen, dann „Anwenden“ und „Prüfen“. [beta.2](../../CHANGELOG.md) ist noch nicht veröffentlicht.

**Wo sind die Einstellungen?** Setup nutzt `%LOCALAPPDATA%\Tabbi`, Portable den Ordner `data`. Beende Tabbi vor dem Kopieren. Im Profilverlauf kannst du frühere Stände laden.

**Tabbi entfernen?** Schalte den Start bei der Anmeldung aus, falls er aktiv ist, und beende Tabbi. Deinstalliere Setup über die Windows-Einstellungen. Sichere bei Portable zuerst die Daten und entferne dann den entpackten Ordner.

Gib bei Fehlern Modell, Version und die Schritte zum Nachstellen an. Prüfe exportierte Daten vor dem Teilen.

[Fehler melden](https://github.com/xsytys/Tabbi/issues) · [Datenschutz](../../PRIVACY.md) · [Selbst bauen](../../CONTRIBUTING.md) · [Architektur](../../ARCHITECTURE.md)

[OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) · [Mitwirkende](../../CREDITS.md) · [LGPL-3.0-only](../../LICENSE) · [NOTICE](../../NOTICE.md) · [Third-party licenses](../../THIRD_PARTY_NOTICES.md)
