# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.1](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.3.0...v0.3.1) - 2026-12-19

### Miscellaneous

- *(deps)* onboard Renovate ([#129](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/129))
- configure Renovate ([#123](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/123))
- enable clippy pedantic/nursery/cargo lints and missing_docs ([#120](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/120))

### Ci

- heavy tier and release gate ([#131](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/131))
- move CI onto the shared ci-workflows blocks ([#130](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/130))
- stop branch-push runs that duplicate PR and queue runs ([#128](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/128))
- run CodeQL weekly only ([#127](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/127))
- run CI in the merge queue
- move the CLA check to CLA Assistant ([#125](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/125))

## [0.3.0](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.2.3...v0.3.0) - 2026-07-17

### Bug Fixes

- *(ci)* treat conformu issues as warnings, not errors ([#107](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/107))

### Features

- relicense to MPL-2.0 and require CLA ([#117](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/117))

### Miscellaneous

- exclude shell and tooling scaffolding from language stats
- add pre-commit config ([#115](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/115))
- pin GitHub Actions to commit SHAs
- pin GitHub Actions to commit SHAs
- pin GitHub Actions to commit SHAs
- add CODEOWNERS for CI security
- add pre-commit config with Rust hooks ([#110](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/110))

### Performance

- *(ci)* use nextest and clippy --all-targets ([#114](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/114))
- *(ci)* replace rust-cache with sccache ([#113](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/113))

### Refactoring

- migrate AlpacaError to thiserror derive ([#109](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/109))

### Testing

- add insta for snapshot testing of Alpaca protocol responses ([#111](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/111))

### Ci

- restore newlines in release workflow so it parses again ([#118](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/118))
- bump shared release workflow to App-token version ([#116](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/116))

## [0.2.3](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.2.2...v0.2.3) - 2026-03-29

### Bug Fixes

- *(ci)* restore dependabot config with grouping

### Ci

- add minor+patch grouping to dependabot

## [0.2.2](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.2.1...v0.2.2) - 2026-03-29

### Miscellaneous

- *(deps)* bump dorny/paths-filter from 3 to 4 in the github-actions group ([#103](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/103))

## [0.2.1](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.2.0...v0.2.1) - 2026-03-29

### Ci

- skip semver-check when no Rust code changes ([#101](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/101))
- add dependabot config and patch auto-merge ([#99](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/99))

## [0.2.0](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.1.4...v0.2.0) - 2026-03-29

### Features

- *(ci)* add id-token permission for trusted publishing ([#96](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/96))

### Miscellaneous

- add .gitattributes for linguist-generated patterns ([#98](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/98))
- *(ci)* cache ConformU, parallelize jobs, reusable release workflow ([#93](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/93))

## [0.1.4](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.1.3...v0.1.4) - 2026-03-28

### Performance

- *(ci)* per-device ConformU settings, telescope split, reduced timeouts ([#92](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/92))

## [0.1.2](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.1.1...v0.1.2) - 2026-03-28

### Refactoring

- macros, DeviceStateBuilder, clippy cleanup ([#87](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/87))

## [0.1.1](https://github.com/nightwatch-astro/ascom-alpaca-core/compare/v0.1.0...v0.1.1) - 2026-03-28

### Bug Fixes

- *(ci)* conformu-filter fetch base ref before diff ([#76](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/76))

### Miscellaneous

- *(ci)* bump amannn/action-semantic-pull-request from 5 to 6 ([#81](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/81))
- *(ci)* bump actions/cache from 4 to 5 ([#86](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/86))
- *(ci)* bump actions/setup-node from 4 to 6 ([#85](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/85))
- *(ci)* bump actions/upload-artifact from 4 to 7 ([#83](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/83))
- *(ci)* bump actions/create-github-app-token from 2 to 3 ([#80](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/80))
- *(ci)* bump actions/checkout from 4 to 6 ([#82](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/82))

### Performance

- *(ci)* remove Cargo.toml and examples from ConformU shared patterns ([#84](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/84))
- *(ci)* rust-cache, semver-checks as CI job with official action ([#78](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/78))

## [0.1.0](https://github.com/nightwatch-astro/ascom-alpaca-core/releases/tag/v0.1.0) - 2026-03-28

### Bug Fixes

- *(ci)* remove pre_release_hook, use cargo add in README instead of pinned version ([#74](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/74))
- *(ci)* release-plz config — semver_check, dependencies_update, features_always_increment_minor, pr_labels, pre_release_hook under [[package]] ([#73](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/73))
- *(ci)* use app token for release-please ([#72](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/72))
- *(ci)* add contents:write and pull-requests:write permissions for release-please ([#69](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/69))

### Features

- [**breaking**] ConformU V4 compliance, docs, CI, release-please ([#67](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/67))

### Miscellaneous

- scaffold crate — Cargo.toml, dual license, CI

### Performance

- *(ci)* fast checks on every push, ConformU only on PRs, cancel duplicates ([#70](https://github.com/nightwatch-astro/ascom-alpaca-core/pull/70))
