# Tabbi · Windows 10 et 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **Français** · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi est un pilote libre et indépendant pour tablettes graphiques, écrit en Rust. Vous préférez une petite zone pour osu! et toute la surface de la tablette pour dessiner ? Enregistrez deux profils et passez de l’un à l’autre depuis la zone de notification de Windows.

## Télécharger Tabbi · Windows x64 · Beta

**[Programme d’installation recommandé (1.0.1-beta.1)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · [Portable ZIP (.NET 10 x64)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [Notes de version](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)

[Tablettes](../../COMPATIBILITY.md) · [Extensions OTD testées](../../PLUGIN_COMPATIBILITY.md) · [Confidentialité](../../PRIVACY.md)

## Trouver ses réglages

- **osu!** Le profil Competitive démarre sans filtre. Si vous activez ce mode sur un profil existant, la zone, les boutons et les filtres restent inchangés. L’aperçu se rafraîchit moins souvent et le pilote continue de traiter chaque rapport du stylet.
- **Dessin** Choisissez Draw pour Windows Ink. Si un léger contact donne un trait trop épais, ajustez la courbe de pression. Ink nécessite Windows 10 version 1809 ou ultérieure et une application compatible.
- **Deux écrans** Associez le stylet à l’écran de dessin. Respectez les proportions de l’écran pour que les cercles restent ronds.

## Installation et premier démarrage

**Setup** installe Tabbi pour votre compte et crée un raccourci. Avec **Portable**, décompressez tout le ZIP dans un dossier accessible en écriture. **Portable Net10** est plus léger si [.NET 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) est déjà installé sur le système. Les autres éditions incluent .NET. L’interface nécessite [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Les exécutables ne portent pas de signature Authenticode. Vérifiez les empreintes SHA-256 avant de les lancer.

1. Fermez les autres pilotes de la même tablette. Branchez-la et lancez **Tabbi.exe** sans droits administrateur.
2. Sélectionnez l’écran et le profil. Vérifiez la pointe et les boutons. Activez la sortie, appliquez les réglages et testez les coins de la zone.
3. Fermez la fenêtre. L’icône dans la zone de notification permet de suspendre la sortie et de changer de profil. Les paramètres proposent les canaux Stable et Beta.

## Depuis OpenTabletDriver

Importez une copie de vos réglages puis vérifiez la correspondance des zones. Les DLL d’origine se trouvent dans **Filtres → OTD · .NET 10 → Extensions**. Elles disposent de vos droits Windows. N’autorisez que les sources fiables. Le lissage peut réduire les tremblements et ajouter de la latence. La présence au catalogue OTD ne vaut pas approbation par osu!.

La base contient 361 définitions de tablettes. Nous avons chargé 62 versions d’extensions pour OTD 0.6.8.1 et testé certaines fonctions de 45 d’entre elles en mémoire. Les essais sur tablette physique et sous Windows 11 restent à faire.

Tabbi est indépendant de l’équipe OpenTabletDriver. [Limites](../../FEATURE_PARITY.md) · [LGPL-3.0-only](../../LICENSE) · [Licences tierces](../../THIRD_PARTY_NOTICES.md) · [Compilation](../../CONTRIBUTING.md) · [Signaler un problème](https://github.com/xsytys/Tabbi/issues)
