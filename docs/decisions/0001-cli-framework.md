# ADR 0001: Choice of CLI Framework

## Status

Accepted

## Context

We need to build a command-line interface for the Repo Guardian tool. The CLI needs to:

- Parse command-line arguments and subcommands
- Provide helpful usage information
- Support future extensibility with additional commands
- Be maintainable and well-documented

## Options Considered

1. **Manual argument parsing** - Using `std::env::args()`
2. **Clap** - Popular Rust CLI framework with derive macros
3. **StructOpt** - Predecessor to Clap (now merged)

## Decision

We choose **Clap v4** with derive macros for the following reasons:

### Pros:

- Mature, well-maintained crate with excellent documentation
- Derive macros provide declarative, type-safe CLI definition
- Automatic help generation and error handling
- Built-in support for subcommands, which we need
- Great integration with Rust's type system
- Active community and ecosystem

### Cons:

- Adds dependency overhead
- Learning curve for derive macro syntax
- Overkill for very simple CLIs

## Implementation Details

- Use `clap = { version = "4.4", features = ["derive"] }`
- Define CLI structure using derive macros
- Implement subcommands for `init` and `log` functionality

## Consequences

**Positive:**

**Positive:**

- Faster development of CLI interface
- Consistent, professional user experience
- Easy to add new commands in the future
- Automatic documentation generation
- Type-safe argument parsing

**Negative:**

- Additional compile time
- Learning curve for team members unfamiliar with Clap
- Binary size increase (though minimal for our use case)

## Implementation Results

Successfully implemented:

- Main CLI structure with subcommands
- `init` command with optional path parameter
- `log` command placeholder
- Automatic help generation
- Version information

## Alternatives Rejected

- Manual parsing: Too much boilerplate code
- StructOpt: Superseded by Clap v4

## Date

2025-11-13
