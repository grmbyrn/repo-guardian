# Repo Guardian

A professional CLI tool for tracking engineering process documentation and decision records.

## Overview

Repo Guardian helps engineering teams maintain consistent documentation practices by providing commands to:

- Initialize project documentation structure
- Generate daily progress logs
- Create and manage Architectural Decision Records (ADRs)
- Track project milestones and engineering processes

## Installation

```bash
cargo install --path .
```

## Usage

### Initialize project documentation

```bash
repo-guardian init
```

### Create daily progress log

```bash
repo-guardian log
```

## Project Structure

```
docs/
├── decisions/          # Architectural Decision Records
├── progress/          # Daily progress logs
└── engineering-process.md
```

## Development

Built with:

- Rust 🦀
- Clap (CLI framework)
- Chrono (date/time handling)

## License

MIT License
