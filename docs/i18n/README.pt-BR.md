![Tabbi](../images/banner.svg)

# Tabbi · Windows 10 / 11 x64

[English](../../README.md) · [Русский](../../README.ru.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md) · **Português (Brasil)** · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Tiếng Việt](README.vi.md)

O Tabbi é um driver de código aberto para mesas digitalizadoras no Windows. Você pode usar uma área pequena no osu! e a superfície inteira para desenhar. Salve um perfil para cada tarefa e configure o Tabbi para trocar de perfil ao mudar de aplicativo.

**[Baixar o instalador · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[Guia (EN)](../GUIDE.md) · [Русский](../GUIDE.ru.md) · [Exemplos (EN)](../guide/HOWTO.md) · [Solução de problemas (EN)](../guide/TROUBLESHOOTING.md)

## Qual arquivo baixar

- [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) · Instala o Tabbi na sua conta e já inclui o .NET.
- [Portable ZIP](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) · Extraia todo o ZIP em uma pasta onde você possa salvar arquivos. Inclui o .NET.
- [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) · Arquivo menor para quem já tem o [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0).

A interface usa o [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). O Windows Ink precisa do Windows 10 versão 1809 ou posterior. Os executáveis não têm assinatura Authenticode. Antes de abrir, confira o SHA-256 do arquivo baixado na lista [SHA256SUMS.txt](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt) da [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1).

## Primeiro uso

1. Feche os outros programas da mesa pela bandeja do sistema. Conecte a mesa e abra `Tabbi.exe`.
2. No assistente, selecione Desktop e uma tela. Confira o modelo e as leituras em Caneta e botões.
3. Em Visão geral, marque “Ativar a caneta”. Clique em “Aplicar” e tente alcançar os quatro cantos da tela.
4. Em Perfis, clique em “Duplicar” e dê um nome à cópia. Mesmo com a janela fechada, você pode pausar a entrada ou escolher “Sair” pelo ícone ao lado do relógio.

![Visão geral sem mesa conectada](../images/home-en.png)

*Neste exemplo em inglês, o driver está em execução. O painel superior mostra se o Tabbi detectou uma mesa.*

## Como ajustar a mesa

**osu!** O perfil de jogo começa no modo absoluto e sem filtros. Ao reduzir a largura de 100 para 70 mm, você percorre a tela com um movimento menor. Se costuma passar do alvo, aumente a área. O Competitive Mode atualiza a prévia com menos frequência e mantém seus filtros.

**Desenho.** Selecione Draw e ative o Windows Ink também no editor. Se o traço ficar grosso mesmo com pouca força, abaixe o primeiro ponto da curva de pressão.

**Duas telas.** Em Mapeamento, escolha a tela de desenho ou as duas para a área de trabalho. Desenhe um círculo para conferir a proporção. No modo Relativo você pode levantar e reposicionar a caneta como um mouse. Em Configurações há dez idiomas disponíveis.

O driver em Rust lê os dados da caneta e calcula a posição. Em Diagnóstico, compare o traçado com e sem suavização. A frequência de chegada e o tempo de processamento não medem o uso da CPU nem a demora até o traço aparecer.

[Filtros](../guide/FILTERS.md) · [Medições](../PERFORMANCE.md) · [CLI](../CLI.md)

## Migrar do OpenTabletDriver

Faça uma cópia das duas configurações. Em Perfis, importe uma cópia do `settings.json` do OTD. Confira a prévia. Ao confirmar, o Tabbi substitui os perfis e pausa a entrada. Instale as DLLs originais em Filtros → OTD · .NET 10 → Plugins.

> [!WARNING]
> Uma DLL tem as permissões da sua conta. Autorize apenas código de confiança. Estar no catálogo não significa que o osu! aprovou o plugin.

O Tabbi é independente da equipe do OTD e usa as definições de mesa do projeto. A base tem 361 definições. Para a beta.2, foram comparados 682 casos de leitura com o OTD 0.6.8.1. Das 62 versões de plugins carregadas, 45 tiveram funções específicas testadas. Ainda faltam testes com mesas físicas e no Windows 11.

[Mesas digitalizadoras](../../COMPATIBILITY.md) · [Instalar DLLs](../guide/PLUGINS.md) · [Testes de plugins](../../PLUGIN_COMPATIBILITY.md) · [Limitações](../../FEATURE_PARITY.md)

## Perguntas frequentes

**O cursor não se mexe?** Confira se a caneta está ativa e se a tela está correta. Se as leituras também não mudarem, teste outra porta USB.

**Erro 404 no canal Stable?** Por enquanto só há versões Beta. Em Configurações → Atualizações, escolha Beta e clique em “Aplicar” e “Verificar”. A [beta.2](../../CHANGELOG.md) ainda não foi publicada.

**Onde ficam as configurações?** O Setup usa `%LOCALAPPDATA%\Tabbi` e o Portable usa a pasta `data`. Saia do Tabbi antes de copiar a pasta. O histórico dos perfis permite voltar a uma configuração anterior.

**Como remover o Tabbi?** Desative o início automático se estiver em uso e saia do Tabbi. Remova a versão instalada pelas configurações do Windows. No Portable, faça uma cópia dos dados em outro local antes de excluir a pasta extraída.

Ao relatar um erro, informe o modelo, a versão e os passos para reproduzi-lo. Revise os arquivos antes de compartilhar.

[Relatar um erro](https://github.com/xsytys/Tabbi/issues) · [Privacidade](../../PRIVACY.md) · [Compilar](../../CONTRIBUTING.md) · [Arquitetura](../../ARCHITECTURE.md)

[OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) · [Créditos](../../CREDITS.md) · [LGPL-3.0-only](../../LICENSE) · [NOTICE](../../NOTICE.md) · [Third-party licenses](../../THIRD_PARTY_NOTICES.md)
