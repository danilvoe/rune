# AURORA_PLAN (fork) — план и контекст форка Rune для ОС Аврора

Файл ведётся для передачи контекста и задач между сессиями. Перед работой
прочитай:

1. `../AGENTS.md` (корень проекта порта OpenCode на Аврору);
2. `../opencode/AGENTS.md` и `../opencode/packages/desktop/AGENTS.md`;
3. `AGENTS.md` этого форка (правила Rune);
4. `../opencode/AURORA_PLAN.md`, `AURORA_HISTORY.md`, `AURORA_FORK.md`,
   `docs/aurora-mvp.md`.

## 1. Что это за репозиторий и текущее состояние

- Каталог: `rune-aurora/` — локальный клон форка
  [`danilvoe/rune`](https://github.com/danilvoe/rune.git) рядом с
  `opencode/` (вне git-репозитория `opencode`).
- Исходная база форка: `e0f37acc7267c784780ba8839719d49ec5fa2c67` (совпадает с пином
  `anomalyco/rune` в `opencode/packages/desktop/Cargo.toml`, который не меняется).
  **Синхронизация F8 (2026-12-21):** `upstream/dev` = `cec2f02444` (+1043 коммита
  от `e0f37acc7267`), merge в `aurora` — `dd132fe741`; аврорский diff поверх
  `upstream/dev` — 62 файла, +3777/−179.
- Рабочая ветка форка: **`aurora`** (база `e0f37acc7267` от `anomalyco/rune`,
  ветка создана и запушена в форк `danilvoe/rune` 2026-12-19). Коммиты
  ветки: `98b49f21` (wl_shell), `61754083` (F2/F3), `62276728` (AURORA_PLAN),
  `032693b8` (замечания ревью), `ce0e208a`, `be25c1fe`, `fffcd2ed`,
  `884a8069`, `79bcdb16` (F4: окно/масштаб/qt_surface_extension на Авроре),
  `baca8d1e` (F5: Maliit IME через peer-D-Bus на Авроре), `dd132fe741`
  (F8: merge `upstream/dev` `cec2f02444`), `40ebe2d543`/`3ffeb932d9`
  (safe area выреза камеры), `2ce10f6b44` (Maliit hide/tap),
  `f3b348d6b6` (`OpenURI` каталогов через
  `aurora-ru.omp.filemanager:openDirectory?...`), `974933c79f`/`615a9196e5`
  (Maliit keyboard inset), `1902e4a27c` (`OwnedBuffer` без `Option` на
  32-битном ARM) и последующие docs-коммиты (HEAD ветки — обновления
  плана/заметок). `origin`
  перенастроен на `https://github.com/danilvoe/rune.git`; форк использует
  `opencode/aurora/Cargo.toml` и config-патч `packaging/aurora/build.sh`
  (актуально закреплена ревизия
  `1902e4a27c03eada3798282dd78f4b902d76a6d8`
  ветки `aurora` — F8 + safe area + Maliit hide/tap + keyboard inset +
  32-bit `OwnedBuffer`, см. `../opencode/AURORA_FORK.md`).
  Текущий прогресс: F1–F5 закрыты в объёме host + Emulator x86_64 (F4:
  геометрия/масштаб окна, qt_surface_extension, меню/ввод; clipboard —
  частично, см. F4; F5: Maliit IME, клавиатура/ввод/Backspace/скрытие по
  фокусу); дополнительно 2026-12-19 в opencode-слое для эмулятора x86_64
  закрыты `Permissions=Internet;UserDirs`, XDG-пути песочницы и встроенный
  `opencode-cli` 2.6.3 (локальный сервер, `/api/plugin` 200, данные
  сохраняются); F6: armv7hl-реальный desktop собран 2026-12-20 (остаются
  MVK-T2101 Device, полный armv7hl RPM заблокирован `rune-staging` после F8,
  внешний сервер/сессия; SSH-плагин и `OpenURI` каталога закрыты в opencode
  Release 2 и форке `f3b348d6b6` 2026-12-21); F7 (гигиена) и
  **F8 (синхронизация с `upstream/dev` `cec2f02444`, merge `dd132fe741`,
  2026-12-21; Compiled + Tested host)** закрыты;
  нецелевые платформы (Windows/macOS/обычный
  Linux/wasm/мобильные) в объём порта не входят — цель только ОС Аврора
  (`../AGENTS.md` §1); prompt-текст композера opencode исправлен в UI opencode
  (`session-view` `editor_frame`, `.grow(0.0)` → только `grow(1.0)` при
  `held`; форк Rune не менялся). 2026-12-20 (продолжение, Emulator x86_64):
  подтверждена внешняя вставка буфера обмена (постоянный
  `wl_data_source`-probe → `Edit → Вставить` → `external-paste-42`),
  воспроизведён реальный `NativeSurface` (переходный `render_tier=None`,
  `--renderer gpu --scene browser` с широким layout), измерены CPU/память и
  `wl_shm`-слоты (desktop `VmRSS` 149 836 кБ / `Pss` 138 070 кБ, CLI
  270 516 кБ / 262 883 кБ, простой ≈0,1 %/0,6 %, memfd `rune-frame` 13 500 кБ,
  заняты 2 из 3 слотов), проверено второе окно на `wl_shell` (`File → Новое
  окно`, полноэкранное в том же процессе). 2026-12-20 (продолжение 2,
  Emulator x86_64): реальный `Effect` воспроизведён в release-сборке
  opencode-desktop с compile-time `OPENCODE_OFFICE_ENGINE_SOURCE`/`TRUST` и
  реальным office-engine `0.5.1-11` (`Only` → `cpu_first.degraded_paint` без
  `needs_gpu`; `Auto/gpu` → `notes.cpu_first.needs_gpu=Effect`, элемент
  `office-page-0`); код форка Rune не менялся.
- Назначение форка: платформенные/политические отличия Rune для ОС Аврора
  (оконный слой, CPU-политика деградации, при необходимости IME/платформа),
  чтобы **не менять основной код opencode** и сохранять чистоту merge
  `dev` → `avrora`. Все отличия фиксируются в
  `../opencode/AURORA_FORK.md`.
- Кто использует: MVP-крейт `../opencode/aurora` (git-зависимость от форка
  `https://github.com/danilvoe/rune.git`, ветка `aurora`, закреплённая ревизия `dd132fe741b78304c1f6a14ef9cd975c38f4609d`,
  фичи `cpu-boot`, `text-full`, `embedded-sans`); реальный `opencode-desktop`
  через config-патч `[patch."https://github.com/anomalyco/rune"]` в
  `../opencode/packaging/aurora/build.sh` (x86_64, тот же форк/`rev`, без правки
  манифестов `packages/desktop`). Упаковка и запуск на эмуляторе —
  `../opencode/packaging/aurora/README.md`.

### Уже сделано (2026-12-18)

- Аддитивный Wayland fallback `wl_shell` + `qt_surface_extension` для
  композиторов без `xdg_wm_base` (Lipstick/QtWayland на Авроре):
  - `tools/gen-wayland-protocols.mjs`: `wl_shell*` больше не в `SKIP_CORE`
    (бакет `shell`), добавлены бакет `qt` и `surface-extension.xml`;
  - сгенерированы `crates/rune-wayland/src/proto/{shell.rs,qt.rs,mod.rs}`
    (31 протокол / 97 интерфейсов: 8 core/40, 23 extended/57);
  - `rune-wayland/src/lib.rs` (реэкспорты `wl_shell*` в `protocol`, модуль
    `qt::surface_extension::client`), `tests.rs` (счётчики 97/40);
  - `rune-window`: опциональный bind `wl_shell`/`qt_surface_extension`
    (`unix/wayland/state.rs`); `create_window` выбирает xdg при наличии
    `xdg_wm_base`, иначе `wl_shell_surface` (`set_title`, `set_class`,
    `set_fullscreen`/`set_maximized`/`set_toplevel`, до `commit`,
    `initial_configure_done = true`), создаёт `qt_extended_surface` только
    для wl_shell;
  - `dispatch.rs`: `Ping`→`pong`, `Configure`→размер/`Resized`, Qt
    `Close`→`CloseRequested`, `OnscreenVisibility`→`Focused` (0/3 — не
    фокус, 1/2/4/5 — фокус);
  - `window/state.rs`, `window/mod.rs`: `xdg_surface`/`xdg_toplevel` стали
    `Option`; wl_shell-ветки методов (title, maximized/fullscreen,
    drag_move/drag_resize, decorations=false, minimize/window-menu no-op,
    `set_wayland_parent`→false, `wayland_wm_state`→None), уничтожение
    прокси через `destroy_object`;
  - `platform/wayland.rs`, `frame_callback_tests.rs` — только под
    `Option`-поля, ожидания xdg-тестов не менялись;
  - `changelog/unreleased/2026-12-18-wl-shell-fallback.md`.
- Проверки (Compiled + Tested, host):
  - `cargo check -p rune-wayland` — OK;
  - `cargo check -p rune-window --features wayland,wayland-dlopen` — OK;
  - `cargo check --tests -p rune-window --features wayland,wayland-dlopen` — OK;
  - `cargo test -p rune-wayland` — 16 passed (и 16 с `wayland-core`);
  - `cargo test -p rune-window --lib --features wayland,wayland-dlopen` —
    112 passed.
- Проверено на эмуляторе AuroraOS-5.2.0.180 (x86_64): MVP-окно открылось,
  `Taps: 0→2`, логи `RUNE_AURORA_MVP_TAP`, запуск с иконки; процесс без
  Vulkan/EGL (`VmRSS` ≈ 39 МБ). Подробности —
  `../opencode/AURORA_HISTORY.md`, `../opencode/docs/aurora-mvp.md`.
- Проверено на реальном устройстве MVK-T2101 (Aurora 5.1.6.110, armv7hl,
  ядро aarch64, glibc 2.38): MVP собран cross-ом (`opencode/aurora/Cross.toml`
  + `Dockerfile.armv7hl`, Ubuntu 22.04 + GCC 12, glibc 2.35), подписан
  developer-сертификатом, установлен через APM; окно открывается через
  RuntimeManager (firejail) и прямым запуском, три касания через
  `/dev/input/event3` дают `RUNE_AURORA_MVP_TAP 1/2/3`, `VmRSS` ≈ 30 МБ,
  Vulkan/EGL/GLES не загружаются. MCP `aurora-docs` в этой сессии был
  недоступен (`Сессия не найдена или истекла`); факты — с устройства/SSH.

### Уже сделано (2026-12-19)

- **Собран и запущен реальный `opencode-desktop` (x86_64) на эмуляторе
  AuroraOS-5.2.0.180** (уровень Emulator; устройство не проверялось):
  `../opencode/packaging/aurora/build.sh` для x86_64 собирает
  `packages/desktop` (`release-quick`, тулчейн 1.99.1), подключая этот форк
  config-патчем Cargo в `.aurora-build/` (19 прямых git-зависимостей Rune +
  `lockfile-path` на копию `Cargo.lock`). Итоговая сборка с git-пином
  форка — 5 мин 56 с; бинарник 286 058 920 байт (x86_64
  ELF PIE, `GLIBC max 2.35`, `NEEDED` только `libgcc_s`/`libm`/`libc`/
  `ld-linux`, `main` экспортирован), RPM 100 123 611 байт, sha256
  `892cde654b0b5e96ae0c7e3b25495c2e2dd544de6708c98b4ba797cf41e90987`,
  (с `Permissions=Internet`), подписан test regular, `rpm-validator -p regular` OK (warning пустой
  rpath). Установка `installed: true, verified: true`; запуск через
  `audb app launch` и с иконки Home открывает окно без `RUNE_CPU_FIRST`;
  первый запуск после `Permissions=Internet` показал диалог разрешений
  («Интернет», «Уведомления»), после «Разрешить» окно открылось; в картах
  только `libwayland-client.so.0.23.1`, `libxkbcommon.so.0.0.0` и системные
  библиотеки (нет `libvulkan`/`libEGL`/`libGLES`), `VmRSS` ≈ 143 580 кБ,
  `VmSize` ≈ 1 576 384 кБ, 17 потоков; в journal нет `rune: no GPU`/`needs the GPU`. Live-режим без CLI показывает «Сервер
  OpenCode не найден»; sidecar пишет `GET /api/plugin ... Operation not
  supported (os error 95)`.
- **NeedsGpu-скан (до F2/F3):** 367 сцен из `--list-scenes` прогнаны на
  эмуляторе с `RUNE_CPU_FIRST=only RUNE_GPU_LOG=1 --renderer cpu --fixture ...
  --launch-trace` (2 воркера; 197 имён без `/` + 144 стори с `/` с
  санитизированными именами; 367 логов, 221 trace-JSON): 0 `needs the GPU`,
  0 `panic`, 0 `no GPU`; 0 марок
  `cpu_first.needs_gpu`/`cpu_first.degraded_paint`, notes пусты. Статически
  потенциальные триггеры (в сценах не проявились): `Effect` (Office
  pages/sheets и egg), `ElementShader` (плагины `ui.shader`), `SlugText`
  (Slug-сглаживание), `NativeSurface` (browser-pane уже на CPU-пикселях в
  software-tier); `LayerMask`/`LinearBlend` не используются.
- **F2 (сделано, Compiled + Tested host; коммит `61754083` в ветке `aurora`):**
  `crates/rune-host/src/window/cpu_first.rs`: в `needs_gpu_policy`, ветка
  `Waiting | Building`, для `CpuFirst::Only` все `degradable` причины кроме
  `NativeSurface` (`Effect`, `ElementShader`, `LayerMask`, `LinearBlend`,
  косметика) → `PaintDegraded + StayOnCpu` на первом кадре и mid-session при
  `Policy::Automatic` и `Pinned`; `NativeSurface` и недеградируемые
  (`SlugText`, `OutlineGlyph`, `UnknownKind`, `Target`) эскалируют;
  `Auto`/`Gpu`/`Off`/`SoftwareDeferred`/`Failed`/`HandingOver` не менялись.
  Реальные триггеры в UI на эмуляторе не воспроизводились.
- **F3 (сделано, Compiled + Tested host; коммит `61754083` в ветке `aurora`):** выбран
  runtime-детект по `/etc/os-release`: `aurora_os_release()` (чистый парсер
  `ID=auroraos`, кавычки/пробелы, комментарии игнорируются),
  `running_on_aurora()` (`OnceLock` + чтение `/etc/os-release`, только
  `cfg(target_os = "linux")`, иначе false),
  `resolve_with_aurora`/`resolve_effective`: при незаданном `RUNE_CPU_FIRST`
  и `CpuFirst::Auto` на Авроре → `Only`; любой заданный env/иной режим/
  обычный Linux без изменений; `effective()` использует это.
- **По ревью F2/F3:** `crates/rune-host/src/render/warm.rs` `start_for`
  использует `resolve_effective`, чтобы на Авроре `Auto` + пустой env не
  запускал спекулятивный GPU-prewarm (на эмуляторе до исправления было
  `rune: no GPU...` без env, после — исчезло);
  `crates/rune-host/src/window/cpu_first/feature_warn.rs` учитывает
  Aurora-дефолт для `warn_missing_cpu_boot`;
  `crates/rune/src/window/dispatch_env_tests.rs` сделан независимым от ОС
  хоста; `crates/rune/src/window/win32/handover_tests.rs` обновлён под F2
  (Windows-only, не компилировался/не запускался — нецелевая платформа, вне
  объёма порта, см. `../AGENTS.md` §1; проверен rustfmt-парсингом);
  `crates/rune/src/window/cpu_first_tests.rs` обновлены/добавлены тесты;
  новый changelog `changelog/unreleased/2026-12-19-aurora-cpu-only.md`.
- **Проверки F2/F3 (host):** `cargo test -p rune --lib
  window::cpu_first::tests` — 27 passed; `cargo test -p rune --lib
  window::dispatch_env_tests` — 7 passed, 1 ignored (child-тест
  `effective_env_child` прошёл); `cargo check -p rune-host` — OK
  (существующие предупреждения); `cargo clippy -p rune-host --lib` — новых
  замечаний в затронутых файлах нет; `bash scripts/file-size.sh` — errors 0
  (`cpu_first.rs` 799 строк, `cpu_first_tests.rs` 997).
- **После F2/F3 на эмуляторе:** финальный RPM переустановлен (`installed:
  true, verified: true`), запуск без `RUNE_CPU_FIRST` через `audb` и с
  иконки открывает окно без `rune: no GPU`/`needs the GPU`; прямой запуск с
  `--fixture ... --scene session --launch-trace` и `RUNE_GPU_LOG=1` рисует
  сцену без ошибок, marks только `cpu.side`/`frame.first.cpu`, notes пусты.
- **MCP `aurora-docs`:** в начале сессии работал (`get_doc_versions`,
  `search`, `get_document` для `desktop_requirements`), затем истёк
  (`Сессия не найдена или истекла`): список `Permissions` для `.desktop`
  реального `opencode-desktop` позже сверен (MCP восстановился): добавлено `Permissions=Internet`; доступ к файлам/`UserDirs` — отдельная задача opencode-части.
  Устройство в сессии 2026-12-19 не проверялось; на тот момент armv7hl-реальный
  desktop не собирался (был MVP-крейт); он собран 2026-12-20 (F6, см. ниже). Подробности —
  `../opencode/docs/aurora-desktop.md`, `../opencode/AURORA_HISTORY.md`.
- **F4 (сделано 2026-12-19, Compiled + Tested host; Emulator x86_64; коммит
  `79bcdb16`):** на эмуляторе AuroraOS-5.2.0.180 подтверждено probe-клиентом:
  `wl_output` 720×1600 `scale=1`, `set_toplevel` без configure, а
  `set_fullscreen`/`set_maximized` дают `configure(720,1600)`; `qt_extended_surface`
  `update_generic_property("STATUSBAR_VISIBLE", QVariant(false) [0,0,0,1,0,0])`
  скрывает системный статусбар, `set_content_orientation_mask(1)` принимается.
  В форке: `rune-core::env::{aurora_os_release,running_on_aurora}` (общий
  детект; `rune-host::window::cpu_first` делегирует), `rune-host`
  `text_scale` на Linux для Авроры возвращает `2.0` без portal/GSettings
  (`RUNE_TEXT_SCALE`/test overrides выше приоритетом), `rune-window` wl_shell
  на Авроре ставит начальный размер окна по наибольшему `wl_output`
  (transform/scale учтены, обычное окно остаётся `Toplevel`), а перед первым
  `wl_surface.commit()` шлёт portrait-orientation и
  `STATUSBAR_VISIBLE=false`. Новые тесты: `rune-window` 118 passed (включая 5
  Aurora-тестов), `cargo test -p rune --lib platform::text_scale` 14 passed,
  `window::cpu_first::tests` 27 passed, `scripts/file-size.sh` errors 0.
  На эмуляторе (реальный `opencode-desktop`, новый RPM): окно занимает весь
  экран 720×1600, UI 2× (layout 360×800 pt, узкая раскладка), статусбара-оверлея
  нет; в WAYLAND_DEBUG — `set_toplevel`, `set_content_orientation_mask(1)`,
  `update_generic_property("STATUSBAR_VISIBLE", array[6])`, буфер 720×1600;
  тач доставляется (`wl_touch`), in-window меню открывается; запуск через
  RuntimeManager и с иконки Home работает; `VmRSS` ≈ 144 892 кБ, 15 потоков,
  Vulkan/EGL/GLES не загружены. Ограничения: на 360 pt третий текст кнопки в
  диалоге «Сервер OpenCode не найден» выходит за край диалога (UI opencode, не
  Rune); реальный copy/paste в UI не проверен (probe подтвердил `set_selection`
  + запрос data source композитором, чтение требует фокуса); устройство
  5.1.6/armv7hl/TrustPhone не проверялось; если композитор когда-то отдаст
  `wl_output.scale>=2`, 2× text scale и scale окна перемножатся — пересмотреть.
  Подробности — `../opencode/AURORA_HISTORY.md`, `../opencode/docs/aurora-desktop.md`.

### Уже сделано (2026-12-20)

- **Slug на CPU-only Авроры (коммит `c9cb91c9`):**
  `rune-text::note_outlines_unavailable()` выставляет `OUTLINES=2`;
  `rune-host/src/window/linux/cpu_frame.rs` вызывает её для терминального
  CPU-only окна (`CpuFirst::Only` или `GpuJob::Failed`), а
  `rune-host/src/window/linux/handover.rs` — при обоих переходах
  `GpuJob::Failed` в `fail_gpu` (включая неудачный фоновый handover). На
  Авроре `FontSmoothing::Slug.support()` теперь `No` (остальные outline-режимы
  — `Fallback`), и opencode при `--text-renderer slug`/настройке Settings
  фоллбэкает на `WindfoilChromium` вместо `NeedsGpu::SlugText` и
  `give_up_surface`. Проверено на эмуляторе: в stderr
  `text rendering: slug draws as WindfoilChromium: Slug draws on the GPU...`,
  в trace `frame.first.presented`/`frame.first.cpu`, notes пусты; GPU-путь и
  `rune-cpu-boot` не менялись. Ограничение: `OUTLINES` процесс-глобальный.
- **Aurora `OpenURI` интенты (коммит `8059394c`; каталоги —
  `f3b348d6b6`, 2026-12-21):**
  `rune-shell/src/aurora_intent.rs` (+ тесты) вызывает
  `ru.omp.RuntimeManager.Intents1.InvokeIntent` (`sa{sv}a{sv}`,
  `requestData["uri"]`, ответ не декодируется); `open_path/freedesktop.rs`
  на Linux+Aurora до XDG portal вызывает `OpenURI`; с `f3b348d6b6` для
  каталогов (включая `Reveal` файла → родительский каталог) URI —
  `aurora-ru.omp.filemanager:openDirectory?<percent-encoded absolute path>`
  (штатный обработчик `OpenURI` файлового менеджера Авроры), открытие файла
  остаётся `file://`; `open_url.rs` вызывает интент асинхронно
  (`portal::spawn`), обычный Linux/другие платформы не меняются.
  В opencode `harness-log::reveal` на Linux+Авроре переведён на
  `rune::reveal_path`. На эмуляторе `Export logs`/кнопка тоста доходят до
  RuntimeManager (`InvokeIntent "OpenURI"`), `Permission denied` от `xdg-open`
  исчез; на TrustPhone T1 `Export logs` открывает `~/Downloads` в
  `ru.omp.filemanager` (2026-12-21, §5q `../opencode/docs/aurora-desktop.md`);
  схема не описана в `aurora-docs` (подтверждена QML/устройством).
  Источник по интенту: `aurora-docs` 5.2.0 `standard_intents` (2026-12-20).
- **Проверки на эмуляторе (2026-12-20, первая часть):** copy/paste в UI
  приложения через меню (Maliit видит скопированное, вставка своих данных
  работает); live-диалог no-server на 360 pt без переполнения
  (`.flex_wrap()`); реальный `ElementShader` временным плагином (`Only`:
  `cpu_first.degraded_paint`; `auto`: `needs_gpu` note `ElementShader`);
  реальный `SlugText` воспроизведён и исправлен. Внешнее чтение буфера
  обмена и `Effect`/`NativeSurface` на момент этой части не были
  подтверждены/воспроизведены — уточнено в продолжении ниже: внешняя
  вставка подтверждена, `NativeSurface` воспроизведён, `Effect` воспроизведён
  2026-12-20 в release-сборке с office-engine `0.5.1-11`.
- **Changelog:** `changelog/unreleased/2026-12-20-aurora-cpu-only-slug-fallback.md`,
  `2026-12-20-aurora-openuri-intents.md`,
  `2026-12-21-aurora-open-directory-uri.md`.
- **Проверки на эмуляторе (продолжение, 2026-12-20; код форка/порта не
  менялся):** внешний буфер обмена подтверждён постоянным
  `wl_data_source`-probe (`text/plain;charset=utf-8` и др.,
  `set_selection(..., 0)` принимается QtWayland; после `Edit → Вставить`
  probe получил `send`, в композере `external-paste-42`); `NativeSurface`
  воспроизведён при `--renderer gpu --scene browser --zoom 0.5` +
  `RUNE_TEXT_SCALE=1` (`the first frame needs the GPU (NativeSurface,
  element ".../browser-surface")`, trace notes `cpu_first.needs_gpu=NativeSurface`,
  mark `cpu_first.needs_gpu`, `gpu.window.failed`, затем CPU-кадр ≈264 мс); в
  штатном CPU-only `NativeSurface` намеренно обходится (`cpu_pixels_mode=true`
  → `pixels_fit`); `Effect` воспроизведён отдельной release-сборкой с
  office-engine `0.5.1-11` (`Only`: `degraded_paint` без `needs_gpu`;
  `Auto/gpu`: `needs_gpu=Effect`, `office-page-0`); измерены
  CPU/память/`wl_shm` (см. план порта, §5f `docs/aurora-desktop.md`);
  проверено второе окно `File → Новое окно` (полноэкранное окно в том же
  процессе, свой `memfd:rune-frame`, без transient-родителя `wl_shell`).
- **Проверки host:** `cargo test -p rune-shell --lib` — 36 passed;
  `cargo check -p rune-shell`/`--no-default-features --features dbus`,
  `cargo check -p rune-host`, `cargo check -p rune-text` (`text-full`,
  `lite-api`, `text-system-core`) — OK; `cargo test -p rune --lib open_path`
  — 31 passed, `open_url` — 77 passed; clippy новых замечаний нет;
  `scripts/file-size.sh`/`folder-shape.sh` — errors 0.

## 2. Правила работы с форком (чтобы не ломать merge и desktop)

- Патч аддитивный: при наличии `xdg_wm_base` поведение desktop Wayland
  остаётся прежним; аврорские изменения по возможности не меняют поведение
  других платформ/сценариев.
- Деградация эффектов и CPU-специфика — **в форке Rune**
  (`rune-paint`, `rune-cpu-boot`, `rune-host`, `rune-window`), а не в UI-коде
  opencode. В main opencode — только продуктовые решения (скрыть/отключить
  ненужное на CPU) через тонкий Aurora-профиль/фичу или отдельный крейт,
  если без этого не обойтись.
- Не менять `opencode/packages/desktop` без необходимости; если правка
  неизбежна — минимальная, за feature/cfg, записанная в `AURORA_FORK.md`.
- Соблюдать `AGENTS.md` Rune: файлы < 800 строк, тесты в sibling
  `tests.rs`/`*_tests.rs`, changelog для изменений поведения/сборки,
  `#![forbid(unsafe_code)]` где принято, не ослаблять существующие тесты,
  не добавлять зависимости без обоснования, регенерировать протоколы
  генератором (не руками), не печатать секреты/личные пути.
- Проверки — `cargo check`/`cargo test` по затронутым крейтам из корня
  форка; тяжёлые/полные сборки — только по задаче. Эмулятор/устройство —
  по явному согласованию уровня проверки (AGENTS §7).
- В конце сессии: обновить этот файл (статусы/решения), при значимых
  результатах — `../opencode/AURORA_HISTORY.md`; не полагаться на историю
  чата.

### Синхронизация с апстримом и границы форка (обновлено 2026-12-21, F8)

- **Модель:** тонкий живой форк от `anomalyco/rune` (ветка `aurora`), а не
  отвязанный «полноценный» mainline. Обоснование: апстрим очень активен;
  на 2026-12-21 `upstream/dev` = `cec2f02444…` (+1043 коммита от базы
  `e0f37acc…` за ~3 суток). После F8 аврорский diff поверх апстрима — 62 файла,
  +3777/−179 (почти всё — отдельные модули `aurora*.rs`, `maliit/`,
  `aurora_intent.rs`), отвязанный форк не убирает конфликты, а откладывает и
  удорожает их.
- **Remotes:** `origin` = `https://github.com/danilvoe/rune.git` (форк,
  ветка `aurora`), `upstream` = `https://github.com/anomalyco/rune.git`
  (добавлен локально 2026-12-21; при необходимости `git remote add upstream …`).
  База синхронизации (`upstream/dev` `cec2f02444`), merge-коммит `aurora`
  (`dd132fe741`) и закреплённая ревизия фиксируются ниже и в
  `../opencode/AURORA_FORK.md`.
- **Порядок и заморозка:** синхронизацию не смешивать с функциональными
  правками. Сначала закрываются активные задачи форка/порта (F6, F7) и
  результаты проверок фиксируются на текущей базе; затем F8 выполняется
  отдельным этапом (merge `upstream/dev` + конфликтные адаптации + проверки
  + отдельный бамп пина/доков), во время которого в `aurora` и `opencode`
  действует заморозка функциональных правок. Вся новая работа после F8 —
  уже на синхронизированной базе. Исключение (пересмотр порядка): если до
  закрытия F6/F7 предстоят крупные правки горячих файлов Wayland
  (`rune-window/src/unix/wayland/*`) или пауза затягивается — F8 делается
  раньше, потому что отложенный merge дорожает.
- **Ритуал при бампе пина Rune в `opencode` (и минимум раз в месяц):**
  1. `git -C rune-aurora fetch upstream && git -C rune-aurora merge upstream/dev`
     на ветке `aurora`; историю `aurora` не переписывать force-push'ем.
  2. Конфликты решать в пользу апстрима, сохраняя аврорское поведение под
     `running_on_aurora()`/`cfg` и не меняя обычный Linux/desktop.
     Известные горячие точки: `crates/rune-window/Cargo.toml`,
     `crates/rune-window/src/unix/wayland/{event_loop,state}.rs`; на
     2026-12-20 из 16 upstream-коммитов по `rune-window` пересекались только
     эти 3 файла.
  3. Новый аврорский код — в отдельные модули (`aurora*.rs`, `maliit/`,
     `aurora_intent.rs`), правки upstream-файлов — только минимальные точки
     интеграции. Продуктовые решения (скрыть/отключить фичи) — в аврорском
     слое `opencode`, не здесь.
  4. Проверки host: `cargo check`/`cargo test` затронутых крейтов
     (минимум `rune-wayland`, `rune-window` с `wayland,wayland-dlopen`,
     `rune-host`, `rune-shell`, `rune-dbus`), `bash scripts/file-size.sh`,
     `git diff` без секретов/личных путей; changelog в `changelog/unreleased/`.
  5. Запушить `origin aurora`; обновить базу/дату синхронизации в этом файле
     и `../opencode/AURORA_FORK.md`.
  6. Синхронно обновить `rev` пина в `../opencode/aurora/Cargo.toml`,
     `../opencode/aurora/Cargo.lock` и `../opencode/packaging/aurora/build.sh`
     (проверить `grep -rn <старый rev>` — не должно остаться); манифесты
     `packages/desktop` не трогать, пин `anomalyco/rune` в них прежний.
  7. Тяжёлая сборка RPM/эмулятор/устройство — только по явной задаче
     оператора (уровень проверки называть честно).

## 3. Задачи (backlog)

- [x] **F1. Закрепить форк — выполнено 2026-12-19.** Форк
      `https://github.com/danilvoe/rune.git`, ветка `aurora` (запушена; закреплённая
      ревизия `ce0e208a5208ce1375e5fcc551b8bf42ffc414cd`). В `../opencode/aurora/Cargo.toml` локальный path
      заменён на git-зависимость форка с `rev`; в
      `packaging/aurora/build.sh` config-патч для `opencode-desktop`
      ссылается на тот же форк/`rev` (пины `packages/desktop` не меняются);
      `AURORA_FORK.md` обновлён.
- [x] **F2. Политика CPU-деградации эффектов — сделано 2026-12-19.**
      Сначала на полной сборке `opencode-desktop` на эмуляторе включить
      `RUNE_GPU_LOG=1`/смотреть марки `cpu_first.needs_gpu` и собрать
      фактический список причин `NeedsGpu` в UI (выполнено: 367 сцен, 0
      `NeedsGpu`; статические кандидаты — `Effect`, `ElementShader`,
      `SlugText`, `NativeSurface`, `LayerMask`/`LinearBlend`). Затем в форке
      (локально для CPU-only/Авроры, не меняя GPU-путь):
      - `Effect` (слоты `AppCompositor`: egg/office; кастомный Compositor):
        деградировать через `El::effect_fallback`/пустой слот под CPU-only
        или отключить egg/office фичи в Aurora-сборке (продуктовое решение);
      - `ElementShader` (плагин `plugin_host/services/shaders.rs`): без
        шейдера или отключение плагина/фичи;
      - `NativeSurface` (browser/office/preview): пустой слот/заглушка на
        CPU либо отключение панелей/фич на Авроре;
      - `LayerMask`/`LinearBlend` — проверить, встречаются ли в UI; при
        необходимости деградировать;
      - `SlugText`/`OutlineGlyph` — жёсткие блокеры: проверить, возникают ли
        (дефолт `text-full` — Windfoil); при необходимости fallback на
        Windfoil/`Off` под CPU-only;
      - уже деградируют автоматически: `LayerBlur`, `LayerMotionBlur`,
        `ScrollFadeBlur`, `LayerDropShadow`, `TurnedLayer`, вложенный
        `BackdropBlur`; верхнеуровневый `backdrop_blur` CPU умеет.
      Механизм: `crates/rune-paint/src/needs_gpu.rs`
      (`is_degradable`/`is_cosmetic_modifier`), политика
      `crates/rune-host/src/window/cpu_first.rs`
      (`needs_gpu_policy`, `StayOnCpu`/`EscalateAllowSoftware`),
      `crates/rune-cpu-boot`. Решения — с оглядкой на `rune-host/cpu_first_tests.rs`
      и `rune`/`rune-window` тесты; не ломать desktop `Auto`/GPU-режим.
      **Main opencode для этого не править** (только продуктовые отключения
      через Aurora-профиль при необходимости).
      **Статус 2026-12-19:** в `cpu_first.rs` для `CpuFirst::Only` в
      `Waiting | Building` все `degradable` причины кроме `NativeSurface`
      (`Effect`, `ElementShader`, `LayerMask`, `LinearBlend`, косметика) →
      `PaintDegraded + StayOnCpu` на первом кадре и mid-session при
      `Policy::Automatic`/`Pinned`; `NativeSurface` и недеградируемые
      (`SlugText`, `OutlineGlyph`, `UnknownKind`, `Target`) эскалируют;
      `Auto`/`Gpu`/`Off`/`SoftwareDeferred`/`Failed`/`HandingOver` не
      менялись. Проверено unit-тестами (`window::cpu_first::tests` — 27
      passed) и на эмуляторе после F3; реальные триггеры
      `Effect`/`ElementShader`/`SlugText` в UI не воспроизводились.
      Зафиксировано коммитом `61754083` в ветке `aurora` форка.
- [x] **F3. Включение CPU-only на Авроре без правок opencode — сделано
      2026-12-19 (Compiled + Tested host; коммит `61754083` в ветке `aurora`).** Выбран
      runtime-детект по `/etc/os-release` в форке: `aurora_os_release()` —
      чистый парсер `/etc/os-release` (`ID=auroraos`, кавычки/пробелы,
      комментарии игнорируются); `running_on_aurora()` — `OnceLock` + чтение
      `/etc/os-release`, только `cfg(target_os = "linux")`, иначе false;
      `resolve_with_aurora`/`resolve_effective`: при незаданном
      `RUNE_CPU_FIRST` и `CpuFirst::Auto` на Авроре → `Only`; любой заданный
      env/иной режим/обычный Linux без изменений; `effective()` использует
      это. Дополнительно `crates/rune-host/src/render/warm.rs` `start_for`
      использует `resolve_effective` (на Авроре `Auto`+пустой env не запускает
      спекулятивный GPU-prewarm), `feature_warn.rs` учитывает Aurora-дефолт.
      Проверки: `window::dispatch_env_tests` — 7 passed, 1 ignored (child
      прошёл), `cargo check -p rune-host` OK, `clippy` без новых замечаний,
      `file-size.sh` errors 0. На эмуляторе запуск без `RUNE_CPU_FIRST`
      работает без `rune: no GPU`/`needs the GPU`; обычный Linux не затронут
      (тесты независимы от ОС хоста). Windows-only `win32/handover_tests.rs`
      не компилировался/не запускался — нецелевая платформа, вне объёма порта
      (`../AGENTS.md` §1). Зафиксировано в `../opencode/AURORA_FORK.md`.
- [x] **F4. Окно/масштаб `wl_shell` на эмуляторе — сделано 2026-12-19
      (Compiled + Tested host; Emulator x86_64; коммит `79bcdb16`).**
      - размер/масштаб окна: `wl_output` на эмуляторе 720×1600 `scale=1`;
        `set_toplevel` не шлёт configure, `set_fullscreen`/`set_maximized`
        дают `configure(720,1600)`. В форке Aurora+wl_shell: начальный размер
        окна = логический размер наибольшего `wl_output` (transform/scale
        учтены), режим `Toplevel` для обычного окна сохранён; UI-масштаб 2×
        через `rune-host` `text_scale` на Авроре (без portal/GSettings;
        `RUNE_TEXT_SCALE` переопределяет). На эмуляторе реальный
        `opencode-desktop` занимает весь экран 720×1600, layout 360×800 pt.
      - меню/попапы: `xdg-popup`/transient на wl_shell нет; opencode рисует
        меню/попапы in-window (`on_popup_menu`/`PopupHost` fallback) —
        проверено на эмуляторе (меню «OpenCode/Файл/...» открывается).
      - `qt_surface_extension`: на эмуляторе подтверждено
        `update_generic_property("STATUSBAR_VISIBLE", QVariant(false))`
        (скрывает overlay) и `set_content_orientation_mask(PortraitOrientation)`;
        форк шлёт оба запроса перед первым commit. `BACKGROUND_VISIBLE` и
        `set_window_flags` не отправляются (не проверялись).
      - ввод/буфер: тач (`wl_touch`) и клавиатурный фокус (`wl_keyboard.enter`)
        на эмуляторе работают; probe подтвердил `wl_data_device.set_selection`
        и запрос data source композитором, но чтение буфера требует фокуса
        клиента — copy/paste в UI opencode ещё не проверен.
      - остаётся: проверка на устройстве 5.1.6/armv7hl/TrustPhone (другой
        `theme_pixel_ratio`/высота статусбара), copy/paste в UI, возможный
        overflow кнопок в узком диалоге opencode (не Rune), `wl_shell`
        transient/вторые окна (сейчас все окна на Авроре во весь экран).
- [x] **F5. Maliit IME (экранная клавиатура) — сделано 2026-12-19
      (Compiled + Tested host; Emulator x86_64; коммит `baca8d1e`,
      запушен в `origin/aurora`).**
      - `zwp_text_input_v3` на Авроре нет; реализован peer-D-Bus мост:
        `rune-dbus::Connection::connect_peer_address` (SASL `EXTERNAL` +
        `NEGOTIATE_UNIX_FD` без `Hello`), `rune-window` с optional
        `rune-dbus` в фиче `wayland-full`, модуль
        `unix/wayland/maliit/{mod.rs,machine.rs,client.rs,tests.rs}`:
        ленивый поток `rune-maliit-ime`, подключение к `org.maliit.server`
        (или `$XDG_RUNTIME_DIR/maliit-server/dbus-socket`), экспорт
        `/com/meego/inputmethod/inputcontext`, вызовы
        `activateContext`/`updateWidgetInformation`/`showInputMethod`/
        `hideInputMethod`/`reset`, приём `commitString`/`updatePreedit`/
        `keyEvent`/остальных callback'ов; явная машина состояний
        (`Inactive`/`Active`, `PreeditState`/`PanelState`), reconnect 500 мс,
        `Disabled` при обрыве/выходе воркера; интеграция в
        `state.rs`/`event_loop.rs` через `extra_fd` `poll(2)` только на
        Авроре при отсутствии v3 text-input manager (обычный Wayland/xdg
        не меняется).
      - Проверки host: `rune-window` 129 passed, `rune-dbus` 36 passed,
        `cargo check` (wayland-core/wayland/без фич/x11) OK, clippy без новых
        замечаний, `file-size.sh`/`folder-shape.sh` errors 0; changelog
        `2026-12-19-aurora-maliit-ime.md`, `2026-12-19-rune-dbus-peer-connect.md`.
      - Эмулятор x86_64: клавиатура появляется при фокусе поля и скрывается
        при уходе фокуса/открытии меню; `audb text "abc"` визуально вставляет
        текст в поиске проектов, Backspace приходит как `KeyboardInput` и
        удаляет символ; в draft-композере модель обновляется, но сам текст
        prompt-поля не отрисовывался — причина оказалась в UI opencode
        (`.grow(0.0)` сжимал scroll-viewport `editor`), исправлено
        отдельно 2026-12-19 в `session-view/composer/view.rs` (не Maliit и не
        форк Rune). В opencode-слое обновлён пин форка на `baca8d1e…`.
      - Остаётся: проверка на MVK-T2101 (5.1.6, armv7hl) и других песочницах;
        на TrustPhone T1 (5.2.2, aarch64) Maliit проверен 2026-12-20 (показ/
        скрытие по фокусу, ввод, Backspace, поток `rune-maliit-ime`, см.
        `../opencode/docs/aurora-desktop.md` §5h); preedit/замена диапазонов
        Maliit и `activationLostEvent` на устройстве отдельно не
        воспроизводились; prompt-текст композера opencode исправлен в UI
        (Emulator x86_64 и T1).
      - 2026-12-21 (коммит `2ce10f6b44`, запушен; пин
        `2ce10f6b44…`, Release 3): скрытие жестом (`imInitiatedHide`)
        больше не отменяется рутинными `Sync` — в `machine.rs` показ при
        `Hidden` только по `reset`/смене `purpose`, cursor-only `Sync` даёт
        `UpdateWidget(focus_changed=false)` без `Show`; `state.rs` всегда
        доставляет `Sync(None)` при пустой цели (деактивация `Active/Hidden`
        при потере фокуса); на Авроре тап/клик по редактируемому полю
        выставляет `edit.field_tap` (вкл. указатель/мышь), хост потребляет его
        и при `PlatformIme::Disabled` + `is_enabled()` форсирует `reset`
        (`set_ime_allowed(false→true)` → Maliit `reset`+`Show`); чистая
        политика `aurora_tap_reopens_keyboard`; не-Аврора не затронута.
        Проверено: `rune-window` 149 passed, `host_app_input
        host_events::ime` 29 passed, check/clippy/file-size/folder-shape OK,
        независимое ревью 2 раунда; RPM x86_64/aarch64 Release 3
        собраны/подписаны/провалидированы; Emulator x86_64 и Device T1:
        композер и «Поиск сессий» — свайп скрывает и клавиатура остаётся
        скрытой, тап по полю возвращает её, ввод/фокус работают
        (`../opencode/docs/aurora-desktop.md` §5o).
- [ ] **F6. Платформы и проверки (целевая платформа — только ОС Аврора,
      `../AGENTS.md` §1; нецелевые платформы — Windows/macOS/обычный
      Linux/wasm/мобильные — вне объёма порта, их сборка/поломка не блокер):**
      `armv7hl` (MVK-T2101, Aurora 5.1.6) проверен для MVP на уровне Device:
      cross `opencode/aurora/Dockerfile.armv7hl` (Ubuntu 22.04/GCC 12,
      glibc 2.35 ≤ 2.38), RSS ≈ 30 МБ, окно/ввод работают. **2026-12-20
      реальный `opencode-desktop` для armv7hl собран** (`build.sh armv7hl`,
      `Cross.toml`, `Dockerfile.armv7hl`, образ `opencode-aurora-armv7hl`,
      `terminal/build.rs` → `arm-linux-gnueabihf.2.31`; в форке `6a3472cc`
      `rune-media-surface` arm32 `fd_len`/`dev_ino`; RPM без `opencode-cli`,
      т.к. Bun CLI для armv7hl не собирается); Device-проверка на MVK-T2101
      не выполнялась — устройство MVK-T2101 было недоступно по сети.
      `aarch64` (TrustPhone T1, Aurora 5.2.2.140) собран и проверен на уровне
      Device 2026-12-20: тулчейн 1.99.1 + rustup-target, cross-образ Ubuntu
      22.04/GCC 12 (glibc 2.35 ≤ 2.38), без sysroot Platform SDK (Rune dlopen
      Wayland/xkb); проверены F4/F5, локальный сервер `opencode-cli`
      linux-arm64, CPU-only рендер (нет libvulkan/EGL/GLES в картах),
      память/`wl_shm` (3 слота `rune-frame`, desktop Pss ≈145 МБ, CLI VmRSS
      278–480 МБ), clipboard, `Export logs`; выявлены noexec/IMA на `$HOME`
      (правка `cli.rs`: bundled CLI напрямую из `/opt/app`) и ошибка `OpenURI`
      каталога (`inode/directory`). На эмуляторе 2026-12-20 проверены
      `ElementShader`/`SlugText`/`NativeSurface`, `Effect` с office-engine
      `0.5.1-11`, CPU/память/`wl_shm`, внешний буфер обмена и второе окно
      `wl_shell`; по внешнему серверу закрыты TLS через OS root store,
      DNS/имя хоста (`/etc/hosts`), pairing QR-плагин (эмулятор; §5j).
      **Остаётся:** MVK-T2101/5.1.6/armv7hl Device (полный armv7hl RPM
      заблокирован `rune-staging/src/owned.rs:27` после F8; `ssh` для
      armv7hl собран/проверен); `OpenURI`/reveal каталога на T1 закрыт
      2026-12-21 (`f3b348d6b6`, `openDirectory`; выделить файл `OpenURI` не
      умеет); SSH-плагин в песочнице закрыт 2026-12-21 (встроенный OpenSSH
      `ssh`, проверено до Askpass-диалогов; полный вход/туннель/bootstrap и
      `~/.ssh` в песочнице — ограничения); создание сессии на внешнем
      сервере с провайдером; UI-мелочи. Windows-only тест — нецелевая
      платформа, вне объёма порта.
- [x] **F7. Гигиена форка/апстрима (закрыто 2026-12-20):** при добавлении кода — changelog в
      `changelog/unreleased/`, обновление комментариев/счётчиков, прогон
      `cargo check`/`cargo test` затронутых крейтов, проверка
      `scripts/file-size.sh`/`scripts/folder-shape.sh` при необходимости,
      `git diff` без личных путей/секретов.
- [x] **F8. Синхронизация форка с актуальным upstream (закрыто 2026-12-21;
      Compiled + Tested host).** `git fetch upstream`, merge `upstream/dev`
      (`cec2f02444`, +1043 коммита от `e0f37acc…`) в `aurora` —
      merge-коммит `dd132fe741` (запушен в `origin/aurora`). Конфликты
      (7 файлов): `rune-host` `ime.rs` (upstream
      `rt.focused_ime_is_secure()`, сохранены `secure_password`/Aurora
      secure-IME), `cpu_first.rs` (принята новая политика upstream
      `Only + Policy::Automatic`: degradable non-`NativeSurface` →
      `PaintDegraded`, hard/`NativeSurface` → `GpuUnavailable`; она перекрывает
      прежнюю F2-правку на Авроре, где дефолт `Auto -> Only` при
      `Policy::Automatic`; Aurora-хелперы `resolve_with_aurora`/
      `resolve_effective`/`aurora_os_release` сохранены), `cpu_first_tests.rs`
      и `win32/handover_tests.rs` (upstream-версии), `src/window/mod.rs`
      (upstream-shim; Aurora-тесты смонтированы в
      `tests/facade_shim/window_cpu_first.rs`), `unix/wayland/event_loop.rs`
      и `state.rs` (Maliit перенесён на `WaylandEventLoopCore::poll_once(state)`
      и `sync_dirty_window_state_into`; перенос `impl WaylandWindow` в
      `window/mod.rs` выполнен как в upstream с Option-адаптациями).
      Проверки host: `cargo check` `rune-host`, `rune-window`
      (`wayland,wayland-dlopen` и `wayland-core`), `rune-wayland`, `rune-shell`
      (вкл. `--no-default-features`), `rune-dbus`, `rune --lib`;
      `cargo test -p rune-wayland` 16 passed, `rune-window --lib` 144 passed,
      `rune-dbus` 36 passed, `rune-shell` 49 passed (+ `aurora_intent` 5),
      `rune --test host_app_input host_events::ime` 28 passed,
      `rune --test window_core cpu_first` 39 passed, `aurora_tests` 4 passed,
      `missing_cpu_boot` 3 passed, `dispatch_env` 7 passed/1 ignored,
      `platform_desktop text_scale` 18 passed; `scripts/file-size.sh` errors 0;
      независимое ревью — без содержательных находок (blocker со staged
      `facade_shim` и minor с переносом `impl WaylandWindow` закрыты).
      Оговорка: полный `window_core` на upstream содержит 1 пре-существующий
      провал (`apply_unix_app_id_sets_winit_name_with_window_precedence_and_process_fallback`,
      ждёт старый Debug-формат `general:` вместо `general_name:`; файл
      побайтно совпадает с `upstream/dev` и не входит в аврорский diff).
      Пин в `opencode` обновлён на `dd132fe741…`; RPM/эмулятор/устройство не
      пересобирались (уровень Compiled + Tested host).
- [x] **F9. Secure-IME на Авроре (закрыто 2026-12-20; Compiled + Tested host,
      Emulator x86_64, Device TrustPhone T1).**
      Ранее при фокусе `SecretInput`/secure-поля `rune-host`
      (`crates/rune-host/src/input/host_events/ime.rs`,
      `ImeState::step_input`) отключал IME
      (`want_enabled = input.area.is_some() && !input.secure_focus &&
      input.focused`), поэтому Maliit-мост
      (`crates/rune-window/src/unix/wayland/state.rs:414,464`,
      `st.has_focus() && st.ime_allowed`) скрывал клавиатуру и не получал
      цель; на Авроре без аппаратной клавиатуры пароль в диалоге
      «Добавить сервер»/«Редактировать сервер» ввести было нельзя.
      Реализовано: `crates/rune-host/src/input/host_events/ime/aurora_secure.rs`
      (новый) — `aurora_secure_ime_policy(on_aurora, secure_single_line)` и
      `aurora_secure_ime_enabled` (focused editable single-line secure),
      `intercept_secure_commit`; `ImeStepInput.secure_password` разрешает IME
      на Авроре с `ImePurpose::Password` и `cursor_area=None` (без публикации
      cursor area/окружающего текста/preedit); `ime_core_with_aurora` в
      `ime/events.rs` перехватывает непустой `Ime::Commit` для такого поля и
      вызывает `RuntimeCore::commit_secure_text` (`Key::Text` +
      `InputCause::ImeCommit`; cfg `commit_secure_text` в
      `crates/rune-runtime/src/runtime/input/keys/focused.rs` расширен на
      `target_os = "linux"`). `Preedit`, пустой `Commit`, `Select`, multiline
      secure поля и обычный Linux/Windows/macOS/wasm/Android/iOS не менялись.
      Тесты: `host_events/ime_linux_tests.rs` (шаг `ImeSync` с паролем,
      подавление cursor area даже при `area: Some`, порядок `ime_ops`,
      normal→secure→normal, `clear()`, secure single-line commit →
      `ImeCommit`, пустой commit/не-Aurora preedit игнорируются, multiline не
      перехватывается, обычное поле на Aurora идёт обычным путём),
      `host_events_ime_tests.rs` (чистая политика), `ime_win32_tests.rs`
      (`secure_password: false`); в `rune-window` —
      `unix/wayland/state.rs` не передаёт stale `ime_cursor_area` в
      `MaliitTarget` для Password, `maliit/machine.rs` не публикует
      `cursorRectangle` для Password, тест
      `password_target_never_publishes_cursor_rectangle`; changelog
      `changelog/unreleased/2026-12-20-aurora-secure-ime.md`.
      Проверки host: `cargo test -p rune --lib input::host_events::ime` —
      28 passed, `secure_text` — 23 passed, `cargo test -p rune-window --lib
      --features wayland,wayland-dlopen` — 130 passed, `cargo check` rune-host/
      rune-runtime и `rune-window --features wayland-core` OK, clippy без новых
      замечаний в изменённых файлах, `file-size`/`folder-shape` errors 0,
      `git diff --check` чисто.
      Независимое ревью: найдены 2 major (Linux-gate теста Aurora-коммита;
      cursor area не подавлялся в `step_input`/stale в Maliit) и 2 minor
      (недостающие тесты ветвей; `!on_aurora` short-circuit) — исправлены;
      повторное ревью подтвердило закрытие (плюс исправлено minor про
      состояние `clear()` в тесте; см. `opencode/AURORA_HISTORY.md`).
      Коммит `b23ef826c80ad33bf7a29b7e3de8ce95368c19f2` запушен в
      `origin/aurora`, пин поднят в `opencode/aurora/Cargo.toml`,
      `opencode/aurora/Cargo.lock`, `opencode/packaging/aurora/build.sh`.
      RPM x86_64 (`cb480edc…`) и aarch64 (`c5ab83ae…`) собраны, подписаны
      test regular, `rpm-validator -p regular` OK; на эмуляторе
      AuroraOS-5.2.0.180 и TrustPhone T1 (5.2.2.140) в поле «Пароль»
      клавиатура остаётся видимой, `audb text "secret123"` → 9 bullets,
      Backspace → 8 bullets (подробности — `../opencode/AURORA_HISTORY.md`,
      `../opencode/packaging/aurora/README.md`). На хосте обычный Linux
      (`running_on_aurora()` = false); Aurora-ветка покрыта тестами с явным
      `on_aurora=true`. Открыто: MVK-T2101/5.1.6/armv7hl и удобство
      позиционирования клавиатуры без cursor rectangle на 5.1.6.

### Замечания ревью 2026-12-19 (зафиксированы)

- Исправлено: prewarm GPU на Авроре (`warm.rs` → `resolve_effective`, на эмуляторе исчезло `rune: no GPU...`); `warn_missing_cpu_boot` учитывает Aurora-дефолт; `dispatch_env_tests` не зависит от ОС хоста; относительный `AURORA_DESKTOP_TARGET_DIR` нормализован.
- Закрыто 2026-12-20 (Compiled + Tested host): `cpu_first_tests.rs` — Aurora-тесты вынесены в `cpu_first_aurora_tests.rs` (939/1000 строк); стилистическая заметка к `trim_matches` исправлена; `cfg_attr` в `rune-core/src/env.rs` починил `wasm_target_tests`. Реальные триггеры `Effect`/`ElementShader`/`SlugText` проверены на эмуляторе 2026-12-20; `Permissions=Internet` сверен с `aurora-docs` 5.2.0; доступ к файлам/`UserDirs` — отдельная задача opencode-части. Windows-only `win32/handover_tests.rs` не компилировался — нецелевая платформа, вне объёма порта (`../AGENTS.md` §1).

## 4. Полезные команды и факты окружения

- Генерация Wayland-протоколов (XML-корни):
  ```sh
  cd rune-aurora
  node tools/gen-wayland-protocols.mjs \
    /usr/share/wayland \
    ~/.cargo/registry/src/index.crates.io-*/wayland-protocols-0.32.13/protocols \
    ~/.cargo/registry/src/index.crates.io-*/wayland-protocols-wlr-0.3.12/wlr-protocols \
    ~/.cargo/registry/src/index.crates.io-*/wayland-protocols-plasma-0.3.12/plasma-wayland-protocols/src/protocols
  ```
- Тулчейн Rune/opencode: Rust `1.99.1` (установлен; `rust-toolchain.toml`
  в форке/`opencode/packages/desktop`).
- Сборка/запуск MVP на эмуляторе:
  `../opencode/packaging/aurora/build.sh armv7hl` (для armv7hl) или
  `AURORA_INSTALL=1 AURORA_RUN=1 ./build.sh` (x86_64), лог —
  `audb --device emulator logs -n 200` (на 5.2.0.180 нет
  `journalctl --namespace=apps`, это с 5.2.1).
- Сборка реального `opencode-desktop` (x86_64, эмулятор) через
  `../opencode/packaging/aurora/build.sh x86_64`: config-патч Cargo и копия
  `Cargo.lock` создаются в `../opencode/packaging/aurora/.aurora-build/`
  (в git не коммитятся; `packages/desktop/Cargo.toml`/`Cargo.lock` не
  меняются). При нехватке места/нужен внешний target:
  `AURORA_DESKTOP_TARGET_DIR=<каталог> AURORA_BUILD_JOBS=8 ./build.sh x86_64`;
  при холодном кэше `crates/terminal/build.rs` скачивает Zig 0.17/Ghostty
  (кэш `~/.cache/seer/ghostty-vt`). Артефакт —
  `<target>/release-quick/opencode-desktop`, затем `bin/x86_64/ru.lifeteo.opencode`.
- Обновление форка/проверки (host):
  `cargo test -p rune --lib window::cpu_first::tests`,
  `cargo test -p rune --lib window::dispatch_env_tests`,
  `cargo check -p rune-host`, `cargo clippy -p rune-host --lib`,
  `bash scripts/file-size.sh`. Windows-only
  `crates/rune/src/window/win32/handover_tests.rs` на Linux не компилируется и
  не требуется (нецелевая платформа, вне объёма порта). Для armv7hl:
  `cargo check -p rune-media-surface --target armv7-unknown-linux-gnueabihf`.
- Важные факты по Авроре (проверять через `aurora-docs`, версия 5.2.0):
  композитор Lipstick/QtWayland без `xdg_wm_base`, есть `wl_shell` v1;
  Vulkan API с 5.2 (но на 5.1 нет; на эмуляторе/устройстве наличие ICD не
  проверено); Rune Linux GPU = прямой Vulkan (`gles` no-op), CPU-путь —
  `CpuFirst::Only`/`cpu-boot` + `wl_shm`.

## 5. Журнал решений и вопросов (дополнять по мере работы)

| Дата | Решение/вопрос | Статус |
|---|---|---|
| 2026-12-18 | Оконный слой Авроры: аддитивный fallback `wl_shell` + `qt_surface_extension`, xdg остаётся приоритетным. | сделано, проверено на эмуляторе x86_64 |
| 2026-12-18 | CPU-режим MVP: `CpuFirst::Only` + `cpu-boot/text-full/embedded-sans`, без Vulkan. | сделано, проверено на эмуляторе |
| 2026-12-18 | Деградацию эффектов делать в форке Rune, не в main opencode; продуктовые отключения — через Aurora-профиль. | принято, задача F2 |
| 2026-12-18 | Нужно ли включать `CpuFirst::Only` по умолчанию на Авроре в самом Rune (по `/etc/os-release`) или через launcher/env? | решено 2026-12-19 (F3): runtime-детект по `/etc/os-release`; сделано и проверено на host + эмуляторе x86_64 |
| 2026-12-18 | Нужно ли отключать browser/office/egg на Авроре или делать CPU-заглушки? | решено 2026-12-19 (F2): деградируемые причины кроме `NativeSurface` → `PaintDegraded + StayOnCpu`; `NativeSurface`/`SlugText`/`OutlineGlyph` эскалируют; реальные триггеры в UI не воспроизводились |
| 2026-12-18 | MVP (wl_shell + CPU) проверен на реальном устройстве MVK-T2101 (Aurora 5.1.6.110, armv7hl): окно, ввод (touchscreen), без Vulkan/EGL, RSS ≈ 30 МБ. | проверено (Device) |
| 2026-12-18 | Штатный образ cross 0.2.5 (Ubuntu 16.04, glibc 2.23) не линкует Rune (`gettid`/`memfd_create`); нужен образ Ubuntu 22.04/GCC 12 (glibc 2.35). | записано в `opencode/aurora/Dockerfile.armv7hl` |
| 2026-12-18 | MCP `aurora-docs` в сессии недоступен («Сессия не найдена или истекла»); новые решения по документации Авроры не принимались. | блокер на проверку/повтор |
| 2026-12-19 | F2: в `needs_gpu_policy` для `CpuFirst::Only` все `degradable` причины кроме `NativeSurface` (`Effect`, `ElementShader`, `LayerMask`, `LinearBlend`, косметика) → `PaintDegraded + StayOnCpu` на первом кадре и mid-session при `Automatic`/`Pinned`; `NativeSurface` и `SlugText`/`OutlineGlyph`/`UnknownKind`/`Target` эскалируют; `Auto`/`Gpu`/`Off`/`SoftwareDeferred`/`Failed`/`HandingOver` не менялись. | сделано (Compiled + Tested host; в форке, ветка `aurora`, `61754083`); реальные триггеры в UI не воспроизводились |
| 2026-12-19 | F3: выбран runtime-детект Авроры по `/etc/os-release` (`ID=auroraos`, `OnceLock`, только `cfg(target_os = "linux")`); при незаданном `RUNE_CPU_FIRST` и `CpuFirst::Auto` → `Only`, обычный Linux/заданный env без изменений. | сделано (Compiled + Tested host; в форке, ветка `aurora`, `61754083`); проверено на эмуляторе x86_64 |
| 2026-12-19 | Prewarm: `crates/rune-host/src/render/warm.rs` `start_for` использует `resolve_effective`, чтобы на Авроре `Auto`+пустой env не запускал спекулятивный GPU-prewarm (до фикса `rune: no GPU...` без env, после — пропало); `feature_warn.rs` учитывает Aurora-дефолт. | сделано; проверено на эмуляторе x86_64 |
| 2026-12-19 | Windows-only `crates/rune/src/window/win32/handover_tests.rs` обновлён под F2. | не компилировался/не запускался (только rustfmt-парсинг); нецелевая платформа — вне объёма порта (`../AGENTS.md` §1) |
| 2026-12-19 | NeedsGpu-скан 367 сцен на эмуляторе до F2/F3: 0 `needs the GPU`/`panic`/`no GPU`, 0 марок `cpu_first.needs_gpu`/`degraded_paint`; базовый UI на CPU идёт без блокеров. | выполнено (Emulator x86_64) |
| 2026-12-19 | Реальный `opencode-desktop` (x86_64) с этим форком (config-патч в `.aurora-build/`) собран, подписан, установлен и запущен на эмуляторе AuroraOS-5.2.0.180 (без `RUNE_CPU_FIRST`, без Vulkan/EGL/GLES, `VmRSS` ≈ 143 580 кБ, 17 потоков; с `Permissions=Internet` первый запуск — диалог разрешений, после «Разрешить» окно открылось). | проверено (Emulator x86_64); устройство не проверялось |
| 2026-12-19 | MCP `aurora-docs` работал с перерывами, затем восстановился; для `.desktop` сверено и добавлено `Permissions=Internet`; доступ к файлам/`UserDirs` не заявлялся; локальный сервер/`opencode-cli` в пакет не входит (sidecar: `GET /api/plugin ... Operation not supported (os error 95)`). | сеть проверена; файлы/CLI — следующая задача для opencode-части (не форка) |
| 2026-12-19 | F4: на эмуляторе 5.2.0.180 `wl_output` 720×1600 scale 1, `set_toplevel` без configure, `set_fullscreen`/`set_maximized` → configure 720×1600; `STATUSBAR_VISIBLE=false` (`[0,0,0,1,0,0]`) скрывает статусбар, `set_content_orientation_mask(1)` принимается; в форке Aurora+wl_shell окно получает размер монитора, 2× UI через `text_scale` (2.0, без portal/GSettings), portrait+`STATUSBAR_VISIBLE=false` перед первым commit. | сделано (Compiled + Tested host, коммит `79bcdb16`; проверено на эмуляторе x86_64); устройство/5.1.6 не проверялось |
| 2026-12-19 | F4-ограничения: на layout 360 pt в live-диалоге opencode «Сервер OpenCode не найден» текст третьей кнопки выходит за край (UI opencode); copy/paste в UI не проверен; второй/дочерние окна на wl_shell тоже открываются во весь экран; если `wl_output.scale>=2`, 2× text scale и scale окна перемножатся. | зафиксировано; устройство и UI opencode — отдельно |
| 2026-12-19 | M1+ emulator x86_64 (без изменений форка Rune): `Permissions=Internet;UserDirs`, локальный детект Авроры в opencode `dirs.rs` с XDG-корнями в whitelisted `~/.local/share|.config|.cache/ru.lifeteo/opencode` (+ state) и пробросом sidecar, `opencode-cli` 2.6.3 в `/usr/libexec/ru.lifeteo.opencode/` + версия в `/usr/share/...`; на эмуляторе `/api/plugin` 200, проект в `~/Documents` создаётся, данные переживают перезапуск; `cargo check` с апстрим-пином — OK, `guardrails` 14/14. | сделано (Emulator x86_64 + host); устройство не проверялось; Bun CLI только x86_64 |
| 2026-12-19 | F5: Maliit IME через peer-D-Bus (`org.maliit.server` → `/com/meego/inputmethod/inputcontext`), `rune-dbus::Connection::connect_peer_address`, `rune-window` мост с явной машиной состояний и pollable wake-каналами; на эмуляторе клавиатура/ввод/Backspace/скрытие по фокусу работают, `audb text "abc"` в поиске проектов отображается; пин opencode обновлён на `baca8d1e…`. | сделано (Compiled + Tested host; Emulator x86_64; коммит `baca8d1e` в ветке `aurora`, запушен); устройство/5.1.6 не проверялось; prompt draft-композера opencode не отрисовывался — исправлено 2026-12-19 в UI opencode (`session-view` `editor_frame`, не форк Rune) |
| 2026-12-20 | CPU-only Slug: `note_outlines_unavailable()` для терминального CPU-only окна (`CpuFirst::Only`/`GpuJob::Failed`, включая `fail_gpu`), `FontSmoothing::Slug.support()` → `No`, opencode фоллбэкает на `WindfoilChromium`; реальный `SlugText` воспроизведён на эмуляторе (`--text-renderer slug`). | сделано (Compiled + Tested host; Emulator x86_64; коммит `c9cb91c9` в ветке `aurora`) |
| 2026-12-20 | Aurora `OpenURI`: `rune-shell::aurora_intent` (`InvokeIntent`, `sa{sv}a{sv}`) для `open_path`/`reveal_path`/`open_url`, opencode `harness-log::reveal` → `rune::reveal_path`; обычный Linux не меняется. | сделано (Compiled + Tested host; Emulator x86_64: вызов доходит до RuntimeManager, но в образе нет intentresolver/файлового менеджера → `Operation failed`); коммит `8059394c` в ветке `aurora`; требуется проверка на устройстве |
| 2026-12-20 | Реальные NeedsGpu-триггеры: `ElementShader` проверен временным плагином (`Only`: `degraded_paint`; `auto`: `needs_gpu=ElementShader`); `NativeSurface` воспроизведён в переходном `render_tier=None` (`--renderer gpu --scene browser --zoom 0.5` + `RUNE_TEXT_SCALE=1`): `notes.cpu_first.needs_gpu=NativeSurface`, mark, `gpu.window.failed`, затем CPU-кадр; в CPU-only обходится `cpu_pixels_mode=true`; `Effect` в штатной release x86_64 недостижим (egg `ON_GPU` только на GPU-пути, office `--office-check`: lazy engine not installed). | `ElementShader`/`NativeSurface` проверено (Emulator); `Effect` воспроизведён 2026-12-20 в сборке с office-engine (см. строку ниже) |
| 2026-12-20 (продолжение) | Внешняя вставка буфера обмена через `wl_data_source`-probe подтверждена (`Edit → Вставить`, `external-paste-42`, probe получил `send`); CPU/память/`wl_shm` измерены (desktop `VmRSS` 149 836 кБ / `Pss` 138 070 кБ, CLI 270 516/262 883 кБ, простой ≈0,1 %/0,6 %, memfd `rune-frame` 13 500 кБ, заняты 2/3 слота); второе окно `File → Новое окно` — полноэкранное в том же процессе (два memfd), без transient-родителя `wl_shell`. | выполнено (Emulator x86_64, 2026-12-20; код не менялся) |
| 2026-12-20 (продолжение 2) | Реальный `Effect` в release x86_64: сборка `opencode-desktop` с `OPENCODE_OFFICE_ENGINE_SOURCE` (dev-feed) и `TRUST=sha256:cefb5008…04617`, реальный office-engine `0.5.1-11` установлен приложением; UI открыл `demo.docx` (1 страница), `Only` → `cpu_first.degraded_paint` без `needs_gpu`, `Auto/gpu` → `notes.cpu_first.needs_gpu=Effect` (`office-page-0`), `gpu.window.failed`/три попытки. | проверено (Emulator x86_64 + сборка/RPM/валидатор; код форка не менялся); `Effect` закрыт, открыты F6 (устройства/Windows/OpenURI на файловом менеджере) и F7 |
| 2026-12-20 | Модель форка Rune: тонкий **живой** форк от `anomalyco/rune` (ветка `aurora`) с синхронизацией `upstream/dev` при каждом бампе пина Rune в `opencode` (и минимум раз в месяц); отвязанный «полноценный» mainline отклонён — апстрим движется очень быстро (+673 коммита от базы `e0f37acc` за ~2 суток), а наш дифф невелик (19 коммитов, 49 файлов), т. е. отложенная синхронизация только дороже. Ритуал — §2, правило — корневой `AGENTS.md` §2.10, задача F8. | принято 2026-12-20; F8 открыта |
| 2026-12-20 (техдолги) | `cpu_first_tests.rs` 997 → 939 строк: Aurora-тесты вынесены в `cpu_first_aurora_tests.rs`; `trim_matches` упрощён в `rune-core/src/env.rs`; `cfg_attr` у `aurora_os_release` заменён на `not(target_os = "linux")` (починил `wasm_target_tests`). | сделано (Compiled + Tested host: `window::cpu_first::` 35 passed, `rune-core` 406 passed/1 ignored, `file-size` errors 0); Windows-only `handover_tests.rs` — нецелевая платформа, вне объёма порта |
| 2026-12-20 (F9) | Aurora secure-IME: `aurora_secure.rs` + `ImeStepInput.secure_password` + `ime_core_with_aurora` + `commit_secure_text` на Linux; focused editable single-line secure поля получают `ImePurpose::Password` без cursor area/текста/preedit (курсор подавляется и в `step_input`, и в Maliit/`state_information` для Password), непустой `Ime::Commit` идёт как `Key::Text` + `InputCause::ImeCommit`; остальные платформы/multiline без изменений. | закрыто 2026-12-20 (Compiled + Tested host: `input::host_events::ime` 28 passed, `secure_text` 23 passed, `rune-window` 130 passed, clippy без новых замечаний, ревью-замечания закрыты; Emulator x86_64 + Device T1: 9 bullets/8 bullets Backspace; коммит `b23ef826`, запушен, пин поднят; RPM x86_64/aarch64 OK); MVK-T2101/5.1.6 не проверялся |
| 2026-12-20 (F6) | Целевая платформа порта — только ОС Аврора (нецелевые платформы и Windows-тест вне объёма, `../AGENTS.md` §1). armv7hl: `rune-media-surface` `fd_len`/`dev_ino` приведены к `i64`/`u64` для 32-битного ARM (коммит `6a3472cc`, запушен; пин поднят на `6a3472cc…`); реальный `opencode-desktop` для armv7hl собран через `packaging/aurora/Dockerfile.armv7hl` + `Cross.toml` + `terminal/build.rs` (RPM без CLI, ELF32/GLIBC 2.35/без `libatomic`/`main`, test regular, валидатор OK); TLS через OS root store + `/etc/hosts`, pairing QR (эмулятор) и отказ самоподписанного TLS (T1) проверены. | сделано 2026-12-20 (Compiled host/armv7 + RPM, Emulator, Device T1); MVK-T2101 был недоступен по сети — остаётся Device-проверка; SSH-плагин/OpenURI каталога/создание сессии с провайдером открыты |
| 2026-12-21 (F8) | Синхронизация форка: `upstream/dev` `cec2f02444` (+1043 коммита от `e0f37acc…`) влит в `aurora` merge-коммитом `dd132fe741`; 7 конфликтов разрешены в пользу upstream с сохранением Aurora F2–F5/F9/OpenURI/armv7hl (новая upstream-политика `Only + Automatic` перекрывает прежнюю F2-локу; `focused_ime_is_secure` + Aurora `secure_password`; Maliit на `sync_dirty_window_state_into`/`poll_once(state)`; `impl WaylandWindow` в `window/mod.rs` как в upstream). | закрыто 2026-12-21 (Compiled + Tested host: check `rune-host`/`rune-window` (wayland,wayland-dlopen/wayland-core)/`rune-wayland`/`rune-shell`/`rune-dbus`/`rune`; тесты 16/144/36/49+5/28/39+4/3/7+1i/18 passed; `file-size` errors 0; независимое ревью OK; 1 пре-существующий upstream-провал `window_core` вне diff); пин `opencode` → `dd132fe741…`; RPM/эмулятор/устройство не пересобирались |
| 2026-12-21 (safe area) | Вырез камеры: `crates/rune-host/src/platform/aurora_safe_area.rs` (+тесты) читает dconf `/desktop/sailfish/silica/cutout_area/{height,width,x,y}` через dlopen `libdconf`/`libglib`/`libgobject` (библиотеки в `OnceLock`), печатает дамп `RUNE_AURORA_SAFE_AREA`, создаёт read-through symlink `$XDG_CONFIG_HOME/dconf/user` при переопределённом приложением `XDG_CONFIG_HOME`; `preload()` до первого кадра (`window/host/init.rs`) и `sync(rt, scale)` в `sync_chrome_with_wm_state` (`window/chrome.rs`) → `set_safe_area([top,0,0,0])`, `top=max(height+y,0)/window_scale`; обычный Linux/нецелевые платформы no-op. | появилось 2026-12-21 (Compiled + Tested host: 4 passed, `cargo check --all-features` OK, `file-size` errors 0, независимое ревью 2 раунда — major `dlclose` и minor исправлены; Emulator x86_64 + Device T1/Aurora 5.2.2.140: `height=80` → `safe_area top=80`, «≡» и меню ниже выреза, symlink dconf из песочницы; коммиты `40ebe2d543`/`3ffeb932d9` запушены, пин поднят; RPM x86_64/aarch64 собраны/подписаны/провалидированы); MVK-T2101/5.1.6/armv7hl не проверялся |
| 2026-12-21 (Maliit hide/tap) | Скрытие жестом `imInitiatedHide` остаётся скрытым: `machine.rs` при `Hidden` показывает панель только по `reset`/смене `purpose`, cursor-only `Sync` → `UpdateWidget(focus_changed=false)` без `Show`; `state.rs` `maliit_sync_needed` всегда шлёт `Sync(None)` при пустой цели; на Авроре тап/клик по редактируемому полю ставит `edit.field_tap` (вкл. мышь), `ime_sync_step_inner` потребляет на Авроре и при `PlatformIme::Disabled`+`is_enabled()` форсирует `reset` → `set_ime_allowed(false→true)` → `reset`/`Show`; чистая `aurora_tap_reopens_keyboard`; не-Аврора не затронута. | появилось 2026-12-21 (Compiled + Tested host: `rune-window` 149 passed, `host_app_input host_events::ime` 29 passed, clippy/check/file-size/folder-shape OK; независимое ревью 2 раунда, major по `state.rs` и minor по тесту политики исправлены; Emulator x86_64 + Device T1/Aurora 5.2.2.140: композер и «Поиск сессий» — hide жестом устойчив, тап возвращает клавиатуру; коммит `2ce10f6b44` запушен, пин поднят, RPM x86_64/aarch64 Release 3 собраны/подписаны/провалидированы); MVK-T2101/5.1.6/armv7hl не проверялся |
| 2026-12-21 (Maliit keyboard inset) | `updateInputMethodArea` Maliit → `keyboard_inset`: `maliit/{client,machine}.rs` декодируют `(x,y,w,h)` в `InputEvent::Area`/`Effect::KeyboardArea` только при `Active`+`Shown`, дедуп и сброс на `Hide`/деактивации/обрыве/смене цели; `state.rs`/`window/state.rs` применяют `Some` только при совпадении `maliit_target`+`has_focus`+`ime_allowed`, `None` — всегда, смерть воркера чистит все окна, `Disabled` старого окна не затирает новую цель, сброс в `remove_seat_focus`/`set_qt_visibility`; `keyboard_inset_from_area` понимает окно `y>0` (эмулятор: `(0,1129,720,471)`) и height-only `(0,0,w,h)` (T1 5.2.2: `(0,0,720,536)`); `Window::ime_keyboard_inset`; `rune-host/src/window/linux/aurora_keyboard.rs` + `about_to_wait_in_turn` → `RuntimeCore::animate_keyboard_inset(0.18 c, EaseOut)` с dirty/caret-follow/снэп при Reduce Motion; коммиты форка `974933c79f`, `615a9196e5`; `1902e4a27c` — `OwnedBuffer` `#[repr(transparent)]` без `Option` на native (`Option`/`Drop` только `wasm32`), снят блокер `size_of` armv7hl после F8. | появилось 2026-12-21 (Compiled + Tested host: `rune-window` 161 passed, `wayland-core`/`rune-host` check OK, clippy `rune-window` OK, `file-size`/`folder-shape` errors 0, opencode `cargo check`/`guardrails` 14/14; независимое ревью 2 раунда + дельта height-only OK; Emulator x86_64 + Device T1: композер/текст над клавиатурой, скрытие/повторный показ; RPM `2.6.6-8` x86_64/aarch64/armv7hl собраны/подписаны/провалидированы; пин `opencode` → `1902e4a27c…`; MVK-T2101/5.1.6 не проверялся) |
