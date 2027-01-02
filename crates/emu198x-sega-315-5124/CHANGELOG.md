# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.5](https://github.com/emu198x/sega-315-5124/compare/emu198x-sega-315-5124-v0.1.4...emu198x-sega-315-5124-v0.1.5) - 2027-01-02

### Fixed

- scroll 224-line pictures through all 32 rows of the name table

## [0.1.4](https://github.com/emu198x/sega-315-5124/compare/emu198x-sega-315-5124-v0.1.3...emu198x-sega-315-5124-v0.1.4) - 2026-12-29

### Performance

- draw a line in stretches instead of a dot at a time

## [0.1.3](https://github.com/emu198x/sega-315-5124/compare/emu198x-sega-315-5124-v0.1.2...emu198x-sega-315-5124-v0.1.3) - 2026-12-23

### Fixed

- show border colour changes as the beam reaches them

## [0.1.2](https://github.com/emu198x/sega-315-5124/compare/emu198x-sega-315-5124-v0.1.1...emu198x-sega-315-5124-v0.1.2) - 2026-12-16

### Fixed

- draw background colour zero from its tile's palette

## [0.1.1] - 2026-11-30

### Changed

- Released from its own repository, [emu198x/sega-315-5124](https://github.com/emu198x/sega-315-5124), with its history. No change to the code.

## 0.1.0

### Added

- First release under the `emu198x-sega-315-5124` name. Until now the crate was
  `sega-vdp`, versioned with the Emu198x suite and unpublished; the entries below are from that name.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/sega-vdp-v0.2.0) - 2026-06-04

### Added

- *(borders)* sega-vdp — canonical TV-visible frame with border
- *(sega-vdp)* port donor Sega VDP (315-5124/5246) chip crate

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
- clear remaining workspace clippy issues
