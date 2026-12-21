# Changelog

## Unreleased

### Added

- Add launcher search/launch/recent/pinned CLI (2026-12-07, `e201fc1`)

### Changed

- make Config::from_file read real TOML instead of returning defaults (2026-12-08, `4ca3686`)
- app_launcher: return real epoch time from get_time (2026-12-08, `68d8005`)
- actually spawn apps in launch_app (2026-12-07, `368eac1`)
- clippy fixes; honor Config.enabled in Service::start (2026-12-07, `a52a4cb`)
- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `b834a50`)
