![Tabbi](../images/banner.svg)

# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · **Español** · [Français](README.fr.md) · [Português (Brasil)](README.pt-BR.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi es un controlador de código abierto para tabletas gráficas en Windows. Puedes usar una zona pequeña para osu! y toda la superficie para dibujar. Guarda un perfil para cada tarea y deja que Tabbi cambie de perfil al pasar de una aplicación a otra.

**[Descargar el instalador · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Guía (EN)](../GUIDE.md) · [Русский](../GUIDE.ru.md) · [Ejemplos (EN)](../guide/HOWTO.md) · [Solución de problemas (EN)](../guide/TROUBLESHOOTING.md)

## Qué archivo elegir

- [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) · Se instala para tu cuenta e incluye .NET.
- [Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · Extrae todo el ZIP en una carpeta donde puedas guardar archivos. Incluye .NET.
- [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · Descarga más pequeña si ya tienes [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0).

La interfaz necesita [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Windows Ink requiere Windows 10 versión 1809 o posterior. Los ejecutables no tienen firma Authenticode. Antes de abrirlos, compara el SHA-256 del archivo descargado con [SHA256SUMS.txt](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt) de [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1).

## Primeros pasos

1. Cierra desde la bandeja del sistema los demás programas que controlan la tableta. Conéctala y abre `Tabbi.exe`.
2. En el asistente elige Desktop y una pantalla. Comprueba el modelo y mira las lecturas en Lápiz y botones.
3. En Resumen marca «Activar entrada de lápiz». Pulsa «Aplicar» y comprueba que llegas a las cuatro esquinas.
4. En Perfiles pulsa «Duplicar» y pon nombre a la copia. Al cerrar la ventana puedes pausar la entrada o elegir «Salir» desde la bandeja.

![Pantalla de resumen sin tableta conectada](../images/home-en.png)

*En este ejemplo en inglés el controlador está en marcha. El panel superior indica si ha detectado una tableta.*

## Ajustes para cada uso

**osu!** El perfil de juego empieza en modo absoluto y sin filtros. Al pasar de 100 a 70 mm de ancho, recorres la pantalla con menos movimiento. Si sueles pasarte del objetivo, amplía el área. Competitive Mode actualiza la vista previa con menos frecuencia y conserva tus filtros.

**Dibujo.** Elige Draw y activa Windows Ink también en el editor. Si los trazos suaves salen gruesos, baja el primer punto de la curva de presión.

**Dos pantallas.** En Área de trabajo elige la del lienzo o usa las dos para el escritorio. Dibuja un círculo para comprobar las proporciones. En modo Relativo puedes levantar el lápiz y recolocarlo como un ratón. En Ajustes tienes diez idiomas.

El controlador en Rust lee los datos del lápiz y calcula la posición. En Diagnóstico compara el recorrido con y sin suavizado. La frecuencia de llegada y el tiempo de cálculo no miden el uso de CPU ni la demora hasta ver el trazo.

[Filtros](../guide/FILTERS.md) · [Mediciones](../PERFORMANCE.md) · [CLI](../CLI.md)

## Pasar de OpenTabletDriver a Tabbi

Guarda una copia de ambas configuraciones. En Perfiles importa una copia de `settings.json` de OTD. Revisa la vista previa. Al confirmar, se sustituyen los perfiles y se pausa la entrada. Instala las DLL originales en Filtros → OTD · .NET 10 → Complementos.

> [!WARNING]
> Una DLL tiene los permisos de tu cuenta. Autoriza solo código de confianza. Figurar en el catálogo no implica que osu! apruebe su uso.

Tabbi es independiente del equipo de OTD y usa sus definiciones de tabletas. Hay 361 en la base. Para beta.2 se compararon 682 casos de lectura con OTD 0.6.8.1. Se cargaron 62 versiones de complementos y se probaron funciones concretas en 45. Faltan pruebas con tabletas físicas y en Windows 11.

[Tabletas](../../COMPATIBILITY.md) · [Instalar DLL](../guide/PLUGINS.md) · [Pruebas de complementos](../../PLUGIN_COMPATIBILITY.md) · [Limitaciones](../../FEATURE_PARITY.md)

## Preguntas frecuentes

**¿El cursor no se mueve?** Revisa la entrada y la pantalla activa. Si tampoco cambian las lecturas del lápiz, prueba otro puerto USB.

**¿Error 404 en Stable?** Solo hay versiones Beta. En Ajustes → Actualizaciones elige Beta y pulsa «Aplicar» y «Comprobar». [beta.2](../../CHANGELOG.md) aún no se ha publicado.

**¿Dónde se guardan los ajustes?** Setup usa `%LOCALAPPDATA%\Tabbi` y Portable usa la carpeta `data`. Cierra Tabbi antes de copiarla. Puedes recuperar una revisión desde Perfiles.

**¿Cómo lo desinstalo?** Desactiva el inicio automático si lo usas y sal de Tabbi. Desinstala la versión Setup desde Windows. Para Portable, guarda tus datos en otro lugar antes de borrar la carpeta extraída.

Al informar de un error, indica el modelo, la versión y los pasos para reproducirlo. Revisa los archivos antes de compartirlos.

[Informar de un error](https://github.com/xsytys/Tabbi/issues) · [Privacidad](../../PRIVACY.md) · [Compilar](../../CONTRIBUTING.md) · [Arquitectura](../../ARCHITECTURE.md)

[OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) · [Créditos](../../CREDITS.md) · [LGPL-3.0-only](../../LICENSE) · [NOTICE](../../NOTICE.md) · [Third-party licenses](../../THIRD_PARTY_NOTICES.md)
