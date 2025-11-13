# Repo Guardian 🛡️

A professional CLI tool for tracking engineering process documentation and decision records.

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## 🎯 Overview

Repo Guardian helps engineering teams maintain consistent documentation practices by providing commands to:

- **Initialize** project documentation structure with best practices
- **Track** daily progress with timestamped logs
- **Generate** Architectural Decision Records (ADRs)
- **Maintain** engineering process documentation

Built with modern Rust practices, Repo Guardian demonstrates professional CLI development with clean architecture and comprehensive documentation.

## 🚀 Quick Start

### Installation

```bash
# Clone the repository
git clone <repo-url>
cd repo-guardian

# Install using Cargo
cargo install --path .

# Or run directly with cargo
cargo run -- --help
```

### Basic Usage

```bash
# Initialize documentation structure in current directory
repo-guardian init

# Initialize in specific directory
repo-guardian init --path ./my-project

# Create a daily log entry
repo-guardian log

# Create a log entry with message
repo-guardian log --message "Completed feature X implementation"
repo-guardian log -m "Fixed critical bug in authentication"
```

## 📖 Commands

### `init` - Initialize Project Documentation

Creates a standardized documentation structure for your project.

```bash
repo-guardian init [OPTIONS]

OPTIONS:
    -p, --path <PATH>    Target directory (defaults to current directory)
    -h, --help          Print help information
```

**Creates:**

```
docs/
├── decisions/          # Architectural Decision Records
├── progress/          # Daily progress logs
└── README.md          # Documentation overview
```

### `log` - Daily Progress Tracking

Generate timestamped entries in daily log files.

```bash
repo-guardian log [OPTIONS]

OPTIONS:
    -m, --message <MESSAGE>    Optional message for the log entry
    -h, --help                Print help information
```

**Output Location:** `logs/YYYY-MM-DD.md`

**Example Output:**

```markdown
# Daily Log - 2025-11-12

## [14:30:15] Entry

Implemented the log command with chrono integration

## [15:45:22] Entry

Fixed issue with file handling in init command
```

## 🏗️ Project Structure

```
repo-guardian/
├── src/
│   ├── main.rs              # CLI entry point and command logic
│   └── commands/            # Future modular command structure
├── docs/
│   ├── decisions/           # Architectural Decision Records
│   │   └── 0001-cli-framework.md
│   ├── progress/            # Development progress logs
│   │   └── 2025-11-12.md
│   └── engineering-process.md
├── logs/                    # Generated daily logs (gitignored)
├── ROADMAP.md              # Project roadmap and future plans
└── README.md               # This file
```

## 🛠️ Development

### Prerequisites

- Rust 1.70+
- Cargo (comes with Rust)

### Building

```bash
# Build the project
cargo build

# Build for release
cargo build --release

# Run tests
cargo test

# Format code
cargo fmt

# Check for issues
cargo check
cargo clippy
```

### Dependencies

- **[clap](https://docs.rs/clap/)** `4.4` - CLI framework with derive macros
- **[chrono](https://docs.rs/chrono/)** `0.4` - Date and time handling
- **[anyhow](https://docs.rs/anyhow/)** `1.0` - Error handling
- **[serde](https://docs.rs/serde/)** `1.0` - Serialization (future use)

## 📋 Engineering Process

This project follows documented engineering practices:

- **ADRs**: Architectural decisions tracked in `docs/decisions/`
- **Progress Logs**: Daily development progress in `docs/progress/`
- **Commit Conventions**: `feat:`, `fix:`, `docs:`, `chore:`, `refactor:`
- **Code Quality**: Formatted with `cargo fmt`, checked with `cargo check`

See [`docs/engineering-process.md`](docs/engineering-process.md) for detailed process documentation.

## 🎯 Key Features

### ✅ Implemented

- Modern CLI with Clap framework
- Project documentation structure generation
- Daily progress logging with timestamps
- Comprehensive error handling
- Professional documentation

### 🔄 Planned (See [ROADMAP.md](ROADMAP.md))

- ADR management commands
- Enhanced logging with categories/tags
- Template system for documents
- Team collaboration features

## 📊 Project Metrics

- **Language**: 100% Rust 🦀
- **Lines of Code**: ~120 (main implementation)
- **Commands**: 2 (init, log)
- **Documentation Files**: 6 comprehensive docs
- **Dependencies**: Minimal, well-maintained crates

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Follow the engineering process documented in `docs/engineering-process.md`
4. Commit changes with conventional messages
5. Push to the branch (`git push origin feature/amazing-feature`)
6. Open a Pull Request

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgments

- Built as a demonstration project for Nautilus
- Inspired by modern engineering documentation practices
- Thanks to the Rust community for excellent tooling

---

**Built with ❤️ and Rust** | [Roadmap](ROADMAP.md) | [Engineering Process](docs/engineering-process.md)
