# SmartGit

## What is SmartGit?

SmartGit is an open-source command-line interface (CLI) built in Rust that connects your local Git environment with powerful AI providers. It bridges the gap between your repository and models like OpenAI or local Ollama instances.

Our vision is to provide a seamless, lightning-fast, and privacy-respecting API that allows developers to bring artificial intelligence directly into their terminal workflows.

## 🚀 Development Roadmap

SmartGit is currently under active development. Our roadmap includes:

- **Phase 1 (Current):** Read `git diff` and automatically generate insightful, conventional commit messages using your preferred AI provider.
- **Phase 2 & Beyond:** Advanced features such as intelligent code review (`review`), complex diff summarization (`summarize`), and more.

## Features

- ⚡ **Blazing Fast:** Built with Rust for maximum performance and memory safety.
- 🧠 **Bring Your Own AI:** Support for external API providers (e.g., OpenAI) or local, privacy-first models via Ollama.
- 🛠️ **Seamless Git Integration:** Works directly within your existing Git repositories.

## Installation

SmartGit is currently in active development and has not been published to `crates.io` yet. To use it, you will need to build it from the source.

### Prerequisites

- [Rust and Cargo](https://rustup.rs/) installed on your machine.

### Build from source

1. Clone the repository:

   ```bash
   git clone https://github.com/your-username/smartgit.git
   cd smartgit
   ```

2. Build the project for release:

   ```bash
   cargo build --release
   ```

3. (Optional) Add the binary to your system's PATH to use `smartgit` globally:

   ```bash
   export PATH=$PATH:$(pwd)/target/release
   ```

## Configuration

SmartGit splits its configuration into two parts to keep your sensitive data secure:

### 1. General Settings (`src/settings.rs`)

General configurations, such as selecting the default AI provider (e.g., `openai` or `ollama`) and API endpoint URLs, are handled within the source code. If you need to change the default behavior, you can edit the `src/settings.rs` file before compiling the project.

### 2. Sensitive Data (`.config`)

For sensitive information like API keys, SmartGit reads from a local `.config` file located in the root of the project directory.

Create a `.config` file and add your credentials:

```
# Example .config file
OPENAI_API_KEY=your_openai_api_key_here
```

> **Note:** Make sure `.config` is added to your `.gitignore` so you don't accidentally commit your API keys!

## Basic Usage

Once built and configured, you can start using SmartGit to supercharge your workflow.

For the current Phase 1 MVP (Commit generation):

```bash
# 1. Stage your changes
git add .

# 2. Run SmartGit to read the diff and generate a commit message
smartgit commit
```

> If you haven't added the binary to your PATH, use `cargo run -- commit` from the project root instead.

## Contributing

We are thrilled that you are interested in contributing to SmartGit! Whether it's fixing bugs, adding new AI providers, or helping us reach our next roadmap milestones, all contributions are welcome.

Please read our [CONTRIBUTING.md](./CONTRIBUTING.md) to learn about our development process, how to propose bugfixes and improvements, and how to build and test your changes.

## License

SmartGit is licensed under the [Apache License 3.0](./LICENSE).
