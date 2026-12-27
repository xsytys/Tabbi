# Совместимость плагинов Tabbi 1.0.1-beta.2 с Windows x64

[Каталог OTD](https://github.com/OpenTabletDriver/Plugin-Repository/tree/b3cb6adb6e3451a42cea86f1e3497a3bd5520065) · [OTD 0.6.8.1](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/f3927ac11146cb7dd5c3b43277d5d1e33e36f6d6) · Windows 10 x64, сборка 19045.

**Полная совместимость пока не доказана.** Из 105 записей по 59 названиям оригинальный PluginMetadata.IsSupportedBy принял 62 версии 50 расширений. Для всех 62 сверены SHA-256, установка из исходного ZIP в тестовое хранилище, повторное открытие, загрузка 103 управляемых сборок и разрешение их ссылок. Сопоставлены списки 200 классов и 596 доступных для записи свойств с отдельным чтением метаданных. Это не проверка каждого значения, нативной библиотеки или аппаратной функции.

[Зафиксированные версии и SHA-256](ui/official.json) · [Классы, параметры и результаты](docs/plugin-results.json) · [Стенд](tests/managed/Comparisons.cs).

## Методика и границы

Эталон использует DesktopPluginContext из официальной Windows-сборки, PluginSettingStore и OutputMode с приёмником в памяти. Tabbi загружает те же байты в отдельный контекст сборок. Обе стороны получают одинаковую геометрию и модель пера. Проверяются позиции и давление либо последовательности обращений к приёмнику клавиш. Переходы без наблюдаемого эффекта не считаются совпадением. Обычная серия состоит из 256 точек, серия с двумя независимыми таймерами из 32. Время, случайные числа и планировщики не синхронизированы. Полный клиент OTD, osu!, реальные указатели, драйверы вывода и автозагрузка в опыте не задействованы.

На 45 версиях вызваны 158 классов. В 119 случаях зафиксировано совпадение всех сравниваемых результатов с наблюдаемым выходом, в том числе 115 без асинхронного таймера. Прохождение сигнала без изменений не доказывает полезное действие фильтра. У 17 версий проверена только установка и загрузка. Проверка не означает разрешения для osu!.

Для повтора в PowerShell 7 выполните в корне проекта

~~~powershell
. ./dev.ps1
./scripts/host.ps1
dotnet restore tests/managed --locked-mode
dotnet run --no-restore -c Release --project tests/managed -- --matrix --compare
dotnet run --no-build -c Release --project tests/managed -- --original
~~~

Результат записывается в build/parity/matrix.json. Доступ к сети требуется только для отсутствующих в кэше пакетов. Список для запуска кода закреплён по хешам в tests/managed/filters.json. Он не предоставляет доверия рабочему профилю. Режим производительности не меняет доступность DLL.

## Версии в диапазоне эталона

Каждая строка прошла установку и загрузку управляемых зависимостей. В колонке «Совпало» указано число классов с совпадающими данными во всей серии. Оценка ограничена проверенными каналами.

| Плагин | Версия | DLL | Классы | Поля | Вызвано | Совпало | Результат и ограничения |
|---|---|---:|---:|---:|---:|---:|---|
| [AbstractQbit's Radial Follow Smoothing](https://github.com/AbstractQbit/AbstractOTDPlugins) | 0.3.0.0 | 1 | 2 | 10 | 2 | 1 | Есть расхождения синхронных результатов. |
| [Adryzz's Custom Filter](https://github.com/Kuuuube/CustomFilter) | 2.3.0.0 | 7 | 1 | 6 | 1 | 1 | Наблюдалась передача данных, эффект отдельно не подтверждён. |
| [BetterCalibrator](https://github.com/TheBlueOompaLoompa/BetterCalibrator) | 0.3.0 | 1 | 1 | 1 | 1 | 1 | Проверена сетка 1×1 с ненулевой поправкой. Внешний calibrator.exe не устанавливался и не запускался. |
| [BezierInterpolator](https://github.com/AbstractQbit/AbstractOTDPlugins) | 0.3.1.0 | 1 | 1 | 3 | 1 | 0 | Независимые таймеры, частота и фаза не подтверждены. |
| [Chatter Generator](https://github.com/Kuuuube/Chatter_Generator) | 0.2.2.0 | 1 | 2 | 3 | 2 | 1 | Независимые таймеры, частота и фаза не подтверждены. Есть расхождения синхронных результатов. |
| [Circular Area](https://github.com/Kuuuube/Circular_Area) | 3.2.1.0 | 1 | 53 | 47 | 53 | 53 | Выход изменился на тестовых данных. |
| [Cycle Keybind](https://github.com/Ashesh3/OTDCycleBind) | 0.1.0.0 | 1 | 1 | 1 | 1 | 1 | Наблюдалась передача данных, эффект отдельно не подтверждён. |
| [DevocubFilters](https://github.com/OpenTabletDriver/TabletDriverFilters) | 0.3.1.0 | 1 | 1 | 11 | 1 | 1 | Независимые таймеры, частота и фаза не подтверждены. |
| [DragThreshold](https://github.com/rinormaloku/DragThreshold) | 1.6.0 | 1 | 1 | 1 | 1 | 1 | Выход изменился на тестовых данных. |
| [DualActionBinds](https://github.com/Kuuuube/DualActionBinds) | 1.1.2 | 1 | 1 | 2 | 1 | 1 | Наблюдалась передача данных, эффект отдельно не подтверждён. |
| [Enhanced Output Modes](https://github.com/Mrcubix/OTD.EnhancedOutputMode) | 1.2.1 | 4 | 9 | 13 | 0 | 0 | Touch, VMulti и Ink требуют драйвера вывода, сенсорных отчётов и системных событий. |
| [Erase Button](https://github.com/clarence112/OTD-Eraser-Button-Plugin) | 1.0.0 | 1 | 1 | 0 | 1 | 1 | Позиция и давление совпали. Состояние ластика в приложении не проверено. |
| [Flip Axes](https://github.com/Kuuuube/Flip_Axes) | 0.0.4.0 | 1 | 2 | 4 | 2 | 2 | Выход изменился на тестовых данных. |
| [HawkuFilters](https://github.com/OpenTabletDriver/TabletDriverFilters) | 0.3.1.0 | 1 | 2 | 4 | 2 | 1 | Независимые таймеры, частота и фаза не подтверждены. |
| [Hover Distance Limiter](https://github.com/Kuuuube/Hover_Distance_Limiter) | 0.1.5.0 | 1 | 1 | 7 | 1 | 1 | Наблюдалась передача данных, эффект отдельно не подтверждён. |
| [Hover Distance Limiter](https://github.com/Kuuuube/Hover_Distance_Limiter) | 0.1.3.0 | 1 | 1 | 7 | 1 | 1 | Наблюдалась передача данных, эффект отдельно не подтверждён. |
| [jaaakb's ScuffedInter-Extrapolator](https://github.com/asrfggafgsdf/scuffed-interp-extrap) | 1.1.1 | 1 | 1 | 6 | 1 | 0 | Независимые таймеры, частота и фаза не подтверждены. |
| [Kuuube's CHATTER EXTERMINATOR](https://github.com/Kuuuube/Kuuube-s-CHATTER-EXTERMINATOR) | 1.1.1.0 | 1 | 2 | 2 | 2 | 2 | Выход изменился на тестовых данных. |
| [LED Sandbox](https://github.com/Mrcubix/OTD.LEDSandbox) | 1.0.5 | 4 | 1 | 7 | 0 | 0 | Для LED нужны физический HID и запись на устройство. Найдена libSkiaSharp win-x64, её нативный вызов не проверен. |
| [MabletMapping](https://github.com/shmkle/MabletMapping) | 1.2.1 | 1 | 1 | 5 | 1 | 1 | Выход изменился на тестовых данных. |
| [MeL](https://github.com/X9VoiD/VoiDPlugins) | 0.4.1 | 3 | 2 | 8 | 2 | 0 | Независимые таймеры, частота и фаза не подтверждены. Есть расхождения синхронных результатов. |
| [MeL](https://github.com/X9VoiD/VoiDPlugins) | 0.3.2.2 | 3 | 2 | 8 | 2 | 1 | Независимые таймеры, частота и фаза не подтверждены. Есть расхождения синхронных результатов. |
| [Monitor Toggle](https://github.com/Kuuuube/Monitor_Toggle) | 0.1.0.0 | 1 | 3 | 7 | 3 | 1 | Привязки вызваны. Не проверено фактическое переключение дисплея. |
| [moonlight suite](https://github.com/cfm-miku-en/moonlight-suite/tree/main) | 2.1.0.0 | 1 | 12 | 62 | 12 | 4 | Независимые таймеры, частота и фаза не подтверждены. Есть расхождения синхронных результатов. |
| [MouseUtils](https://github.com/SelenianRanger/MouseUtils) | 1.0.1.0 | 1 | 4 | 12 | 4 | 2 | Два фильтра и переходы привязок. Изменения системной мыши не измерялись. |
| [nzbasic's Hand Speed Viewer](https://github.com/nzbasic/Hand-Speed) | 1.4.1 | 3 | 1 | 24 | 0 | 0 | Для просмотра скорости нужны локальный HTTP-сервер и клиент. Сетевой сервис не запускался. |
| [nzbasic's Hand Speed Viewer](https://github.com/nzbasic/Hand-Speed) | 1.4.0 | 3 | 1 | 24 | 0 | 0 | Для просмотра скорости нужны локальный HTTP-сервер и клиент. Сетевой сервис не запускался. |
| [OnTake's Frenet-Serret Frame Predictor](https://github.com/make-42/otd-frenet-serret-frame-predictor) | 1.1.0 | 1 | 1 | 12 | 1 | 0 | Независимые таймеры, частота и фаза не подтверждены. |
| [OpenKneeboard OTD-IPC](https://github.com/OpenKneeboard/OTD-IPC) | 2.0.0.97 | 1 | 1 | 0 | 0 | 0 | Нет подключённого клиента OpenKneeboard. Внешний канал IPC не открывался. |
| [Precision Control](https://github.com/X9VoiD/VoiDPlugins) | 0.4.1 | 1 | 2 | 2 | 2 | 1 | Вызваны Press и Release. Не измерено совместное действие привязки и фильтра. |
| [Precision Control](https://github.com/X9VoiD/VoiDPlugins) | 0.3.2.2 | 1 | 2 | 2 | 2 | 1 | Вызваны Press и Release. Не измерено совместное действие привязки и фильтра. |
| [PSSA](https://github.com/jamesbt365/PSSA) | 0.2 | 1 | 1 | 6 | 1 | 1 | Выход изменился на тестовых данных. |
| [Reconstructor](https://github.com/X9VoiD/VoiDPlugins) | 0.4.1 | 2 | 1 | 1 | 1 | 1 | Выход изменился на тестовых данных. |
| [Reconstructor](https://github.com/X9VoiD/VoiDPlugins) | 0.3.2.2 | 2 | 1 | 1 | 1 | 1 | Выход изменился на тестовых данных. |
| [Relative Mode Area](https://github.com/Mrcubix/RelativeModeArea/) | 1.0.3 | 2 | 1 | 4 | 1 | 0 | Обе цепочки подавили все 256 точек. Работа внутри области не подтверждена. |
| [Rotation Tools](https://github.com/Kuuuube/rotation_tools) | 0.0.1.0 | 1 | 1 | 3 | 1 | 1 | Наблюдалась передача данных, эффект отдельно не подтверждён. |
| [ScriptRunner](https://github.com/Kuuuube/VoiDPlugins) | 0.5.0 | 1 | 1 | 1 | 0 | 0 | Нажатие вызывает Process.Start для пользовательской команды. Не запускались внешние команды из DLL. |
| [Scroll Bindings](https://github.com/Mrcubix/Scroll-Bindings/) | 1.2.1 | 3 | 4 | 17 | 0 | 0 | Привязки вызывают системную прокрутку. Системные события в тестах запрещены. |
| [sin(cursor)](https://github.com/AbstractQbit/AbstractOTDPlugins) | 0.1.0.0 | 1 | 1 | 4 | 1 | 0 | Есть расхождения синхронных результатов. |
| [Slimy Scylla](https://github.com/Kuuuube/Slimy_Scylla) | 0.1.8.0 | 1 | 15 | 52 | 15 | 10 | У четырёх классов обе цепочки выдали NaN или бесконечность при первом определении масштаба. Тест остановлен для каждого из них. Есть расхождения синхронных результатов. |
| [Slimy Scylla](https://github.com/Kuuuube/Slimy_Scylla) | 0.1.6.0 | 1 | 15 | 65 | 15 | 13 | Есть расхождения синхронных результатов. |
| [Spectral Reconstructor](https://github.com/Vestaia/Spectral-Reconstructor) | 1.1.5.0 | 1 | 1 | 9 | 1 | 1 | Независимые таймеры, частота и фаза не подтверждены. |
| [SpringInterpolator](https://github.com/imkunet/SpringInterpolator) | 0.2.0 | 1 | 1 | 4 | 1 | 0 | Независимые таймеры, частота и фаза не подтверждены. |
| [Stroke Snapping](https://github.com/nahkd123/StrokeSnapping) | 1.1.0.0 | 1 | 3 | 9 | 3 | 1 | Обычные переходы проверены без ввода в ОС. Для проверки Undo нужна история штрихов. |
| [Tablet Area Randomizer](https://github.com/Kuuuube/Tablet_Area_Randomizer) | 0.3.2.0 | 1 | 1 | 9 | 1 | 0 | Есть расхождения синхронных результатов. |
| [Tablet Calibration](https://github.com/Kuuuube/Tablet_Calibration) | 0.0.4.0 | 1 | 2 | 14 | 2 | 2 | Выход изменился на тестовых данных. |
| [Tablet Debounce](https://github.com/Kuuuube/Tablet_Debounce) | 0.1.2.0 | 1 | 1 | 3 | 1 | 1 | Наблюдалась передача данных, эффект отдельно не подтверждён. |
| [Tablet Debounce](https://github.com/Kuuuube/Tablet_Debounce) | 0.1.1.0 | 1 | 1 | 4 | 1 | 1 | Выход изменился на тестовых данных. |
| [Temporal Resampler](https://github.com/shmkle/TemporalResampler) | 1.5.1 | 1 | 1 | 7 | 1 | 0 | Независимые таймеры, частота и фаза не подтверждены. |
| [Temporal Resampler](https://github.com/shmkle/TemporalResampler) | 1.0.1 | 1 | 1 | 4 | 1 | 0 | Независимые таймеры, частота и фаза не подтверждены. |
| [The Saturn Collection](https://github.com/shreddism/TheSaturnCollection) | 1.2.2.0 | 2 | 9 | 56 | 6 | 5 | Фильтры испытаны отдельно. CustomResetAbsoluteMode требует отдельного указателя и связанной привязки. Независимые таймеры, частота и фаза не подтверждены. |
| [Tilt Calibration](https://github.com/Vineyo/Tilt-Calibration) | 2.0.1 | 1 | 2 | 5 | 1 | 1 | Фильтр проверен с отдельным файлом коэффициентов. Тренировка по физической калибровке не проверялась. |
| [Touch Gestures Installer](https://github.com/Mrcubix/Touch-Gestures/) | 1.0.2 | 1 | 1 | 1 | 0 | 0 | Установщик меняет компоненты обработки жестов. На рабочей машине установка не запускалась. |
| [TouchEmu](https://github.com/X9VoiD/VoiDPlugins) | 0.4.1 | 2 | 1 | 0 | 0 | 0 | Выход в VMulti и системные касания. Нужен изолированный стенд ввода. |
| [TouchEmu](https://github.com/X9VoiD/VoiDPlugins) | 0.3.2.2 | 2 | 1 | 0 | 0 | 0 | Выход в VMulti и системные касания. Нужен изолированный стенд ввода. |
| [VMultiMode](https://github.com/Kuuuube/VoiDPlugins) | 0.5.5 | 3 | 3 | 1 | 0 | 0 | Нет тестового VMulti и разрешения менять системные драйверы. |
| [VMultiMode](https://github.com/Kuuuube/VoiDPlugins) | 0.5.2 | 3 | 3 | 1 | 0 | 0 | Нет тестового VMulti и разрешения менять системные драйверы. |
| [Windows Ink](https://github.com/Kuuuube/VoiDPlugins) | 0.5.5 | 3 | 3 | 5 | 0 | 0 | Требуются VMulti и проверка событий пера в Ink-приложении. |
| [Windows Ink](https://github.com/Kuuuube/VoiDPlugins) | 0.5.2 | 3 | 3 | 5 | 0 | 0 | Требуются VMulti и проверка событий пера в Ink-приложении. |
| [Windows Pen Pointer](https://github.com/Kuuuube/VoiDPlugins) | 0.5.6 | 3 | 1 | 0 | 0 | 0 | Выход использует Windows Synthetic Pointer. Тестовые системные события запрещены. |
| [Windows Pen Pointer](https://github.com/Kuuuube/VoiDPlugins) | 0.5.2 | 2 | 1 | 0 | 0 | 0 | Выход использует Windows Synthetic Pointer. Тестовые системные события запрещены. |
| [Wireless Kit Addon](https://github.com/Mrcubix/WirelessKitAddon) | 1.0.5 | 3 | 3 | 4 | 0 | 0 | Нужны физический беспроводной комплект, собственный парсер и внешний демон. |

## Остальные версии каталога

Для каждой записи ниже эталонная проверка OTD 0.6.8.1 вернула false. Версии видны в поиске, установка через кнопку каталога недоступна. Проверка запуска для них не заявляется.

| Плагин | Версия | Минимальная версия OTD | Верхняя граница |
|---|---|---|---|
| AbstractQbit's Radial Follow Smoothing | 0.1.3.0 | 0.5.0.0 | — |
| Additional Keys | 1.0.0 | 0.5.3.1 | — |
| Additional Keys | 1.0.0 | 0.6.0.3 | 0.6.8.0 |
| AudioToggle | 0.5.1 | 0.5.2.3 | — |
| BetterCalibrator | 0.2.0 | 0.6.5.1 | 0.6.5.1 |
| BezierInterpolator | 0.2.1.1 | 0.5.0.0 | — |
| Circular Area | 3.1.0.0 | 0.6.0.0 | 0.6.0.4 |
| Circular Area | 1.3.2.0 | 0.5.1.0 | — |
| DevocubFilters | 0.2.0.0 | 0.5.0.0 | — |
| Enhanced Output Modes | 1.2.1 | 0.5.3.3 | — |
| Flip Axes | 0.0.2.0 | 0.6.0.0 | 0.6.0.4 |
| Gess1t's Area Randomizer | 1.1.2 | 0.5.2.0 | — |
| Gess1t's Proxy API | 1.0.1 | 0.5.2.0 | — |
| HawkuFilters | 0.2.0.0 | 0.5.0.0 | — |
| Hover Distance Limiter | 0.1.2.0 | 0.6.0.0 | 0.6.3.0 |
| Kuuube's CHATTER EXTERMINATOR | 0.3.0.0 | 0.5.0.0 | — |
| LED Sandbox | 1.0.5 | 0.5.3.3 | — |
| MeL | 0.2.2.2 | 0.5.0.0 | — |
| Monitor Toggle | 0.0.2.0 | 0.6.1.0 | 0.6.2.0 |
| OemKill | 0.2.2.2 | 0.5.0.0 | — |
| OTD.Backport | 1.0.6 | 0.5.2.0 | — |
| Precision Control | 0.2.2.2 | 0.5.0.0 | — |
| Preset Bindings | 1.2.0 | 0.6.0.3 | 0.6.5.1 |
| Reconstructor | 0.2.2.2 | 0.5.0.0 | — |
| ScriptRunner | 0.4.1 | 0.6.1.0 | 0.6.5.1 |
| ScriptRunner | 0.3.2.2 | 0.6.0.4 | 0.6.0.4 |
| ScriptRunner | 0.2.2.2 | 0.5.0.0 | — |
| Scroll Bindings | 1.1.0 | 0.5.3.3 | — |
| SpringInterpolator | 0.0.1 | 0.5.3.1 | — |
| Tablet Area Randomizer | 0.2.1.0 | 0.6.0.0 | 0.6.0.4 |
| Tablet Area Randomizer | 0.1.1.0 | 0.5.1.0 | — |
| Touch Gestures Installer | 1.0.2 | 0.5.3.3 | — |
| TouchEmu | 0.2.2.2 | 0.5.0.0 | — |
| UX Remote | 1.0.2 | 0.5.3.3 | — |
| UX Remote | 1.0.2 | 0.6.4.0 | 0.6.5.1 |
| VMultiMode | 0.4.1 | 0.6.1.0 | 0.6.5.1 |
| VMultiMode | 0.3.2.2 | 0.6.0.4 | 0.6.0.4 |
| VMultiMode | 0.2.2.2 | 0.5.0.0 | — |
| Wheel Addon | 1.0.7 | 0.5.3.3 | — |
| Windows Ink | 0.4.2 | 0.6.1.0 | 0.6.5.1 |
| Windows Ink | 0.3.2.2 | 0.6.0.4 | 0.6.0.4 |
| Windows Ink | 0.2.2.2 | 0.5.0.0 | — |
| Wireless Kit Addon | 1.0.5 | 0.5.3.3 | — |
