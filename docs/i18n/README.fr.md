![Tabbi](../images/banner.svg)

# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **Français** · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi est un pilote libre pour tablettes graphiques sous Windows. Vous pouvez réserver une petite zone à osu! et dessiner sur toute la surface. Enregistrez un profil pour chaque usage et laissez Tabbi passer de l’un à l’autre quand vous changez d’application.

**[Télécharger le programme d’installation · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Guide (EN)](../GUIDE.md) · [Русский](../GUIDE.ru.md) · [Exemples (EN)](../guide/HOWTO.md) · [Dépannage (EN)](../guide/TROUBLESHOOTING.md)

## Choisir une version

- [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) · Installation pour votre compte, avec .NET.
- [Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · Décompressez toute l’archive dans un dossier où vous pouvez écrire. .NET est inclus.
- [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · Archive plus légère si [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) est déjà installé.

L’interface utilise [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Windows Ink nécessite Windows 10 version 1809 ou ultérieure. Les exécutables n’ont pas de signature Authenticode. Avant de les ouvrir, comparez le SHA-256 du téléchargement avec [SHA256SUMS.txt](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt) de la [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1).

## Premier démarrage

1. Quittez les autres logiciels de la tablette depuis la zone de notification. Branchez la tablette et ouvrez `Tabbi.exe`.
2. Dans l’assistant, choisissez Desktop et un écran. Vérifiez le modèle puis les valeurs dans Stylet et boutons.
3. Dans Accueil, cochez « Activer le stylet ». Cliquez sur « Appliquer » et essayez d’atteindre les quatre coins.
4. Dans Profils, cliquez sur « Dupliquer » et nommez la copie. Après la fermeture de la fenêtre, l’icône près de l’horloge permet de suspendre la saisie ou de choisir « Quitter ».

![Écran d’accueil sans tablette connectée](../images/home-en.png)

*Dans cet exemple en anglais, le pilote est lancé. Le panneau du haut indique si Tabbi a détecté une tablette.*

## Adapter la tablette à chaque usage

**osu!** Le profil de jeu démarre en mode absolu sans filtre. En passant de 100 à 70 mm de large, la main parcourt moins de distance. Si vous dépassez souvent la cible, agrandissez la zone. Competitive Mode espace les mises à jour de l’aperçu et conserve vos filtres.

**Dessin.** Choisissez Draw et activez aussi Windows Ink dans le logiciel de dessin. Si un trait léger est trop épais, abaissez le premier point de la courbe de pression.

**Deux écrans.** Dans Zone de travail, choisissez l’écran de dessin ou les deux pour le bureau. Tracez un cercle pour vérifier les proportions. En mode Relatif, vous pouvez soulever et repositionner le stylet comme une souris. Dix langues sont disponibles dans Paramètres.

Le pilote écrit en Rust lit les données du stylet et calcule sa position. Dans Diagnostic, comparez le tracé avec et sans lissage. La fréquence de réception et le temps de calcul ne mesurent ni la charge du processeur ni le délai d’affichage du trait.

[Filtres](../guide/FILTERS.md) · [Mesures](../PERFORMANCE.md) · [CLI](../CLI.md)

## Passer d’OpenTabletDriver à Tabbi

Sauvegardez les deux configurations. Dans Profils, importez une copie du fichier `settings.json` d’OTD. Lisez l’aperçu. La confirmation remplace les profils et suspend la saisie. Installez les DLL d’origine dans Filtres → OTD · .NET 10 → Extensions.

> [!WARNING]
> Une DLL dispose des droits de votre compte. N’autorisez que du code de confiance. La présence d’une extension au catalogue ne vaut pas approbation par osu!.

Tabbi est indépendant de l’équipe d’OTD et utilise ses définitions de tablettes. La base en compte 361. Pour la beta.2, 682 cas de lecture ont été comparés à OTD 0.6.8.1. Sur 62 versions d’extensions chargées, 45 ont fait l’objet de tests de fonctions précises. Les essais sur tablette physique et sous Windows 11 restent à faire.

[Tablettes](../../COMPATIBILITY.md) · [Installer une DLL](../guide/PLUGINS.md) · [Tests des extensions](../../PLUGIN_COMPATIBILITY.md) · [Limites](../../FEATURE_PARITY.md)

## Questions fréquentes

**Le pointeur reste immobile ?** Vérifiez l’activation du stylet et l’écran choisi. Si les valeurs du stylet restent fixes, essayez un autre port USB.

**Erreur 404 sur Stable ?** Seul le canal Beta propose des versions. Dans Paramètres → Mises à jour, sélectionnez Beta, puis « Appliquer » et « Vérifier ». La [beta.2](../../CHANGELOG.md) n’est pas encore publiée.

**Où sont mes réglages ?** Setup utilise `%LOCALAPPDATA%\Tabbi` et Portable le dossier `data`. Quittez Tabbi avant de copier le dossier. L’historique des profils permet de rétablir un état antérieur.

**Comment désinstaller Tabbi ?** Désactivez le lancement automatique si nécessaire et quittez Tabbi. Pour la version installée, utilisez les paramètres de Windows. Pour Portable, sauvegardez vos données ailleurs avant de supprimer le dossier extrait.

Pour signaler un problème, précisez le modèle, la version et les étapes pour le reproduire. Relisez les fichiers avant de les partager.

[Signaler un problème](https://github.com/xsytys/Tabbi/issues) · [Confidentialité](../../PRIVACY.md) · [Compiler](../../CONTRIBUTING.md) · [Architecture](../../ARCHITECTURE.md)

[OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) · [Crédits](../../CREDITS.md) · [LGPL-3.0-only](../../LICENSE) · [NOTICE](../../NOTICE.md) · [Third-party licenses](../../THIRD_PARTY_NOTICES.md)
