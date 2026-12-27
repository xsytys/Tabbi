# Tabbi · Windows 10 e 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · **Português (Brasil)** · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

Tabbi é um driver independente e de código aberto para mesas digitalizadoras, escrito em Rust. Se você joga osu! em uma área pequena e usa a mesa inteira para desenhar, salve um perfil para cada atividade. Dá para alternar entre eles pelo ícone na bandeja do Windows.

## Baixar o Tabbi · Windows x64 · Beta

**[Instalador recomendado (1.0.1-beta.1)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · [Portable ZIP (.NET 10 x64)](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · [Notas da versão](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1)

[Mesas digitalizadoras](../../COMPATIBILITY.md) · [Plugins do OTD testados](../../PLUGIN_COMPATIBILITY.md) · [Privacidade](../../PRIVACY.md)

## Ajustes para o dia a dia

- **osu!** O perfil Competitive começa sem filtros. Se você ativar o modo em um perfil existente, a área, os botões e os filtros continuam como estavam. A prévia é atualizada com menos frequência e o driver continua processando cada relatório da caneta.
- **Desenho** Escolha Draw para usar o Windows Ink. Se o traço ficar grosso com um toque leve, ajuste a curva de pressão. O Ink exige Windows 10 versão 1809 ou posterior e um aplicativo compatível.
- **Dois monitores** Associe a caneta à tela de desenho. Mantenha a proporção da tela para que os círculos não virem elipses.

## Instalação e primeiro uso

**Setup** instala o Tabbi para sua conta e cria um atalho. Na versão **Portable**, extraia o ZIP inteiro em uma pasta com permissão de gravação. **Portable Net10** é menor e usa o [.NET 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0) já instalado no sistema. As outras versões incluem o .NET. A interface precisa do [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). Os arquivos EXE não têm assinatura Authenticode. Confira os valores SHA-256 antes de executar.

1. Feche os outros drivers da mesma mesa. Conecte a mesa e abra **Tabbi.exe** sem privilégios de administrador.
2. Escolha o monitor e o perfil. Confira a ponta da caneta e os botões. Ative a saída, aplique as mudanças e teste os cantos da área.
3. Ao fechar a janela, use o ícone da bandeja para pausar a saída ou trocar de perfil. Nas configurações, escolha o canal Stable ou Beta.

## Para quem usa o OpenTabletDriver

Importe uma cópia das configurações e confira o mapeamento. As DLLs originais ficam em **Filtros → OTD · .NET 10 → Plugins**. Elas usam suas permissões do Windows. Autorize apenas fontes confiáveis. A suavização pode reduzir a tremulação e aumentar a latência. Estar no catálogo do OTD não significa que o osu! aprovou o plugin.

A base tem 361 definições de mesas. Carregamos 62 versões de plugins para OTD 0.6.8.1 e testamos funções específicas de 45 delas em memória. Ainda faltam testes com mesas físicas e no Windows 11.

O Tabbi é independente da equipe do OpenTabletDriver. [Limitações](../../FEATURE_PARITY.md) · [LGPL-3.0-only](../../LICENSE) · [Licenças de terceiros](../../THIRD_PARTY_NOTICES.md) · [Compilação](../../CONTRIBUTING.md) · [Relatar um erro](https://github.com/xsytys/Tabbi/issues)
