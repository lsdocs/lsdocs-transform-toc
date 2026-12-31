# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0](https://github.com/lsdocs/lsdocs-transform-toc/compare/lsdocs-transform-toc/v0.1.0...lsdocs-transform-toc/v0.2.0) - 2026-12-31

### Added

- list the nodes that ask for it ([#25](https://github.com/lsdocs/lsdocs-transform-toc/pull/25))
- list the sections inside custom nodes ([#23](https://github.com/lsdocs/lsdocs-transform-toc/pull/23))
- the lsdocs-transform-toc executable ([#18](https://github.com/lsdocs/lsdocs-transform-toc/pull/18))
- [**breaking**] new stage names ([#17](https://github.com/lsdocs/lsdocs-transform-toc/pull/17))

### Fixed

- a README for the PyPI package ([#20](https://github.com/lsdocs/lsdocs-transform-toc/pull/20))

### Other

- bump lsdocs-plugin-sdk (protocol 0.10.0) ([#24](https://github.com/lsdocs/lsdocs-transform-toc/pull/24))
- bump lsdocs-plugin-sdk (protocol 0.9.0) ([#22](https://github.com/lsdocs/lsdocs-transform-toc/pull/22))
- declare hooks ([#14](https://github.com/lsdocs/lsdocs-transform-toc/pull/14))

## [0.1.0](https://github.com/lsdocs/lsdocs-transform-toc/releases/tag/lsdocs-transform-toc/v0.1.0) - 2026-11-22

### Added

- release automation ([#4](https://github.com/lsdocs/lsdocs-transform-toc/pull/4))
- *(transform-toc)* the toc as page data
- *(host)* plugin settings in .config/ (Phase 13)
- *(host)* result dependencies and site/parse (Phase 12a)
- content-hash build cache (Phase 7b)
- adopt the shared document shape in plugins (Phase 6d-3 to 6d-5)
- add site navigation and a sitemap (Phase 6b)
- check links, fill cross-references and add backlinks (Phase 6a)
- add plugin SDK, host pipeline and CLI (Phase 3)

### Fixed

- settings of the wrong kind are errors; stale options wording

### Other

- plugin settings in .config/
- *(protocol)* rename pipeline methods (Phase 13)
- deny unwrap, expect and panic outside tests
- License lsdocs under Apache-2.0 OR MIT
- Scaffold the lsdocs workspace (roadmap Phase 0)
