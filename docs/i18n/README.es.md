# Tabbi · Windows 10 y 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · **Español** · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi es un controlador independiente y de código abierto para tabletas gráficas, escrito en Rust. Si juegas a osu! en una zona pequeña y dibujas con toda la tableta, guarda un perfil para cada tarea. Puedes cambiar de perfil desde la bandeja del sistema.

## Descargar Tabbi · Windows x64 · Beta

**[Instalador recomendado (1.0.1-beta.1)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · [Portable ZIP (.NET 10 x64)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [Notas de la versión](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)

[Tabletas compatibles](../../COMPATIBILITY.md) · [Pruebas de complementos OTD](../../PLUGIN_COMPATIBILITY.md) · [Privacidad](../../PRIVACY.md)

## Ajusta la tableta a tu forma de trabajar

- **osu!** El perfil Competitive empieza sin filtros. Si activas el modo en un perfil existente, conservas el área, los botones y los filtros. La vista previa se actualiza con menos frecuencia y el controlador sigue procesando cada informe del lápiz.
- **Dibujo** Elige Draw para usar Windows Ink. Si el trazo es demasiado grueso al rozar la tableta, ajusta la curva de presión. Ink requiere Windows 10 versión 1809 o posterior y una aplicación compatible.
- **Dos monitores** Asigna el lápiz a la pantalla de dibujo. Mantén la proporción entre el área y la pantalla para que los círculos salgan redondos.

## Instalación y primeros pasos

**Setup** instala Tabbi para tu usuario y crea un acceso directo. Con **Portable**, extrae todo el ZIP en una carpeta con permiso de escritura. **Portable Net10** ocupa menos si ya tienes [.NET 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) instalado en el sistema. Las demás ediciones incluyen .NET. La interfaz necesita [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Los ejecutables no tienen firma Authenticode. Comprueba los valores SHA-256 antes de abrirlos.

1. Cierra los demás controladores de la misma tableta. Conéctala e inicia **Tabbi.exe** sin permisos de administrador.
2. Selecciona la pantalla y el perfil. Revisa la punta y los botones. Activa la salida, aplica los cambios y prueba las esquinas del área.
3. Al cerrar la ventana, el icono permanece en la bandeja para pausar la salida o cambiar de perfil. En Ajustes puedes elegir el canal Stable o Beta.

## Si vienes de OpenTabletDriver

Importa una copia de tu configuración y revisa la asignación. En **Filtros → OTD · .NET 10 → Complementos** encontrarás las DLL originales. Se ejecutan con tus permisos de Windows. Autoriza solo fuentes de confianza. El suavizado puede reducir el temblor y añadir latencia. Estar en el catálogo OTD no implica la aprobación de osu!.

La base incluye 361 definiciones de tabletas. Se cargaron 62 versiones de complementos para OTD 0.6.8.1 y se probaron funciones concretas de 45 en memoria. Faltan pruebas con tabletas físicas y Windows 11.

Tabbi es independiente del equipo de OpenTabletDriver. [Limitaciones](../../FEATURE_PARITY.md) · [LGPL-3.0-only](../../LICENSE) · [Licencias de terceros](../../THIRD_PARTY_NOTICES.md) · [Compilación](../../CONTRIBUTING.md) · [Informar de un error](https://github.com/xsytys/Tabbi/issues)
