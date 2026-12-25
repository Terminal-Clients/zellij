# SBOM и ответ для ИБ (INFOSEC-30776)

Форк `Terminal-Clients/zellij`, ветка `main`, эталонный коммит: **`9b263ab`**.

| Файл | Содержимое |
|---|---|
| `sbom/cyclonedx-zellij-9b263ab.json` | CycloneDX 1.6 JSON, 654 компонента, 654 узла зависимостей |
| `sbom/direct-dependencies.md` | Прямые объявления из `Cargo.toml` (воркспейс + члены + `example/distribution`): 259 runtime, 294 всего (runtime/dev/build) |
| `sbom/generate.py` | Воспроизводимый генератор SBOM из `cargo metadata --locked` |

Старый манифест `sbom/cyclonedx-zellij-22d567f.json` удалён: он был собран до устранения уязвимостей и содержал 22 находки из повторного SCA-отчёта от 24.12.26.

## Назначение и условия эксплуатации (для ответа ИБ)

`zellij` — терминальный мультиплексор для рабочих мест разработчиков, эксплуатируется локально в контуре разработки (без серверного развёртывания в продакшене). Обрабатывает терминальный вывод и ввод, пользовательскую конфигурацию в формате KDL, состояние сессий и историю панелей на локальном диске. Сетевой доступ: локальный IPC (UNIX-сокет / именованная pipe) между клиентом и сервером; опционально — встроенный web-сервер и `remote-attach` по TLS/WSS только при явном включении пользователем. Встроенные WASM-плагины поставляются внутри бинарника; загрузка плагинов из внешних источников не требуется. Эталонная сборка: коммит `9b263ab`, `cargo 1.95.0` (см. `rust-toolchain.toml`).

## Воспроизведение

```sh
python3 sbom/generate.py 9b263ab sbom/cyclonedx-zellij-9b263ab.json
```

Генератор использует `cargo metadata --format-version 1 --locked` (переменная `CARGO` задаёт путь к `cargo`, по умолчанию `cargo` из `PATH`). Корневой `Cargo.lock` покрывает все пакеты из `example/distribution/Cargo.lock` (последний синхронизирован и является подмножеством), поэтому одного BOM достаточно для обоих манифестов.

Альтернативная команда `syft` (на NTFS-монтированиях syft 1.58 зависает при обходе каталога, поэтому для этого коммита применён генератор выше):

```sh
syft dir:. -o cyclonedx-json@1.6=sbom/cyclonedx-zellij-<sha>.json \
  --source-name zellij --source-version <sha> \
  --exclude './.git/**' --exclude './target/**' --exclude './node_modules/**' --exclude './sbom/**'
```

Валидация: `python-jsonschema 4.26.0` по официальной схеме `bom-1.6.schema.json` — **0 ошибок**, висячих ссылок нет.

## Почему сканер может падать на репозитории

В репозитории два Rust lock-файла: `Cargo.lock` (формат версии 4) и `example/distribution/Cargo.lock`, а также вендорённое дерево `zellij-utils/src/vendored/termwiz`. Сканер, ожидающий ровно один lock-файл или пытающийся резолвить вендорённые исходники, может завершиться ошибкой. Рекомендация для ИБ: сканировать приложенный CycloneDX-файл (или `direct-dependencies.md` для проверки прямых зависимостей) вместо обхода репозитория.

## Текущие находки

**0 уязвимостей, 0 исключений.** Проверка всех 633 реестровых пакетов из обоих lock-файлов по базе OSV/RustSec (с проверкой попадания версии в `SEMVER`-диапазон advisory) не дала ни одного истинного срабатывания. Все 22 находки повторного SCA-отчёта от 24.12.26 (`report_cyclonedx-zellij-22d567f_default.pdf`) устранены обновлением версий, заменой заброшенных крейтов (`ansi_term → nu-ansi-term`, `humantime → awhile`, `log4rs/chrono → flexi_logger/jiff`, `crossbeam → crossbeam-channel`) или удалением цепочек зависимостей (`instant`, `pin-utils`, `ttf-parser`, `derivative`, `rustls-pemfile`, `atty`) без исключений и игнор-листов.

Соседние задачи INFOSEC-30776: [Terminal-Clients/fresh#35](https://github.com/Terminal-Clients/fresh/issues/35), [Terminal-Clients/yazi#5](https://github.com/Terminal-Clients/yazi/issues/5).
