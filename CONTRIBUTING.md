# Contributing to SmartGit

First off, thank you for considering contributing to SmartGit! It's people like you that make open-source tools great.

This document outlines the process and standards for contributing to the project.

## 🛠️ Local Development Setup

To get your local environment ready for development, follow these steps:

1. **Prerequisites:** Ensure you have the latest stable version of [Rust and Cargo](https://rustup.rs/) installed.

2. **Clone the repo:**

   ```bash
   git clone https://github.com/your-username/smartgit.git
   cd smartgit
   ```

3. **Configuration:**
   - Create a `.config` file in the root directory for your sensitive API keys (e.g., `OPENAI_API_KEY=your_key_here`). This file is ignored by Git.
   - If you need to tweak core behaviors or endpoints for local testing, check out `src/settings.rs`.

## 🦀 Rust Coding Standards

To maintain a high quality and readable codebase, we strictly follow the standard Rust conventions. Before submitting any code, ensure you run the following tools:

1. **Formatting:** We use `rustfmt`. Run this command to format your code:

   ```bash
   cargo fmt
   ```

2. **Linting:** We use `clippy` to catch common mistakes and improve Rust code. Your code must compile without clippy warnings:

   ```bash
   cargo clippy -- -D warnings
   ```

3. **Testing:** Ensure all existing tests pass and write new tests for your features or bug fixes:

   ```bash
   cargo test
   ```

## 🔄 Pull Request Process

1. Fork the repository and create your branch from `main`.
2. Use a descriptive branch name (e.g., `feature/add-anthropic-provider` or `fix/diff-parsing-bug`).
3. Make your changes, ensuring you follow the coding standards mentioned above.
4. Update the `README.md` or documentation if your changes add or modify features.
5. Create a Pull Request (PR) against the `main` branch. Provide a clear and detailed description of what you changed and why.

## 🐞 Reporting Bugs

If you find a bug, please open an issue on GitHub. Include as much information as possible:

- Your OS and Rust version.
- The exact steps to reproduce the issue.
- The expected behavior vs. the actual behavior.
- If applicable, the error logs or panic backtraces (run with `RUST_BACKTRACE=1`).

Thanks again for your interest in improving SmartGit!
