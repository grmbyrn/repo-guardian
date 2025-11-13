# Engineering Process Documentation

## Overview

This document outlines the engineering processes and practices followed in the Repo Guardian project.

## Decision Making Process

### Architectural Decision Records (ADRs)

We use ADRs to document significant architectural decisions. Each ADR follows this structure:

- **Title**: Brief description of the decision
- **Context**: Background and problem statement
- **Decision**: The choice made and reasoning
- **Consequences**: Expected positive and negative outcomes
- **Status**: Proposed, Accepted, Deprecated, or Superseded

ADRs are stored in `docs/decisions/` with sequential numbering (e.g., `0001-cli-framework.md`).

## Progress Tracking

### Daily Logs

Daily progress is tracked in `docs/progress/` using date-based filenames (e.g., `2025-11-12.md`).

Each log entry should include:

- What was accomplished
- Challenges encountered
- Next steps planned
- Key decisions made

## Code Quality Standards

- Follow Rust best practices and conventions
- Run `cargo fmt` before committing
- Ensure `cargo check` and `cargo test` pass
- Write meaningful commit messages

## Commit Message Convention

- `feat:` - New features
- `fix:` - Bug fixes
- `docs:` - Documentation updates
- `chore:` - Maintenance tasks
- `refactor:` - Code refactoring

## Testing Strategy

- Unit tests for core functionality
- Integration tests for CLI commands
- Use `assert_cmd` for CLI testing

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Tag release with version number
4. Build and test release candidate
