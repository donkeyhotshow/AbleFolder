# Changelog

Все значимые изменения этого репозитория будут документироваться в этом файле.

Формат вдохновлён [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

- TBD

## [2026-03-11] Consolidation Milestone

### Added

- Задокументирован переход от Ableton Hub и AbleFolder (ablet) к SetCrate в `MIGRATION.md`.
- Добавлены ADR-001–ADR-007 в `docs/adr/` с ключевыми архитектурными решениями:
  - SetCrate как единый продукт,
  - объём ALS‑парсера и схема БД,
  - дизайн VST‑registry и audio-sidecar,
  - политика по опасным file‑мутаторам и Smart Collections / Wrapped.
- Оформлены результаты Этапов 3–4 консолидации в `CONSOLIDATION/stage3_results.md` и `stage4_results.md`.

### Changed

- Ableton Hub и ablet переведены в статус ARCHIVED (добавлены `ARCHIVED.md` и обновлены `README.md` в донорских репозиториях).

