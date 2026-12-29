# Tabbi · Интерфейс / Interface

## Русский

[Загрузка и первый запуск](../README.ru.md) · [Руководство](GUIDE.ru.md) · [Примеры](guide/HOWTO.ru.md) · [Решение проблем](guide/TROUBLESHOOTING.ru.md)

<a id="управление-и-диагностика-040"></a>
<a id="фильтры-и-область-030"></a>
<a id="новые-инструменты-020"></a>

| Что хотите сделать | Куда перейти |
| --- | --- |
| Включить перо или приостановить ввод | [Обзор](GUIDE.ru.md#overview) |
| Перенести размер в мм или выбрать монитор | [Рабочая область](GUIDE.ru.md#map) |
| Изменить нажим или назначить клавишу | [Перо и кнопки](GUIDE.ru.md#pen) |
| Сравнить сглаживание и подавление дрожания | [Справочник фильтров](guide/FILTERS.ru.md) |
| Запустить оригинальную DLL | [Плагины OTD](PLUGINS.md) |
| Сохранить настройки для игры и редактора | [Профили](GUIDE.ru.md#profiles) |
| Проверить отчёты планшета и сохранить замер | [Диагностика](GUIDE.ru.md#diagnose) |
| Сменить язык, тему или канал обновлений | [Настройки](GUIDE.ru.md#preferences) |

## English

[Download and first run](../README.md) · [Guide](GUIDE.md) · [Examples](guide/HOWTO.md) · [Troubleshooting](guide/TROUBLESHOOTING.md)

| What would you like to do? | Where to go |
| --- | --- |
| Enable or pause pen input | [Overview](GUIDE.md#overview) |
| Copy an area in mm or select a monitor | [Mapping](GUIDE.md#map) |
| Adjust pressure or assign a key | [Pen & buttons](GUIDE.md#pen) |
| Compare smoothing and jitter reduction | [Filter reference](guide/FILTERS.md) |
| Run an original DLL | [OTD plugins](guide/PLUGINS.md) |
| Save different settings for gaming and drawing | [Profiles](GUIDE.md#profiles) |
| Check tablet reports and export a measurement | [Diagnostics](GUIDE.md#diagnose) |
| Change language, theme or update channel | [Settings](GUIDE.md#preferences) |

[OpenTabletDriver FAQ](https://opentabletdriver.net/Wiki/FAQ/General) · [Privacy](../PRIVACY.md)

## Development

The Rust host embeds the local interface and ten dictionaries. A content security policy restricts remote resources. Driver errors can include the original diagnostic text.

Run `node ui/test.cjs` to check translation keys, syntax and bundle size. With Edge and Playwright installed, run `node ui/test.cjs --browser`. The browser suite simulates the WebView2 host. It checks setup, profiles, save conflicts, mapping, calibration, bindings, filter order, escaped device data and localized layouts. Native dialogs, tray behavior and physical pen input need separate checks. [Build instructions](../CONTRIBUTING.md)
