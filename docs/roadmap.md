# SmartGit Development Roadmap

Welcome to the SmartGit roadmap! This document outlines our vision for the project and the features we plan to implement.

Since SmartGit is an open-source project, this roadmap is a living document. Priorities may shift based on community feedback, new AI model releases, and contributor bandwidth.

## 🎯 Phase 1: The MVP (Current Phase)

**Goal:** Establish the core architecture and provide immediate value by automating commit message generation.

- [x] **Project Setup:** Initialize Rust project, CLI framework, and basic structure.
- [x] **Configuration System:** Implement `src/settings.rs` for defaults and `.config` for sensitive API keys.
- [ ] **Git Integration:** Read and parse `git diff` accurately.
- [ ] **AI Providers Integration:**
  - [ ] OpenAI API support.
  - [ ] Ollama support for local, privacy-first models.
- [ ] **Feature: `smartgit commit`:**
  - Send the diff to the AI provider.
  - Generate a standardized (Conventional Commits) message.
  - Automatically commit the staged changes with the generated message.

## 🚀 Phase 2: Expanding Capabilities

**Goal:** Move beyond commits and help developers understand and improve their code before merging.

- [ ] **Feature: `smartgit review`:**
  - Analyze staged changes to detect potential bugs, security vulnerabilities, or code smells.
  - Provide constructive feedback directly in the terminal.
- [ ] **Feature: `smartgit summarize`:**
  - Generate a high-level summary of a branch or a series of commits (perfect for creating Pull Request descriptions).
- [ ] **Context Management:** Better token handling and chunking for massive Git diffs that exceed AI context windows.
- [ ] **Interactive Mode:** Allow the user to accept, reject, or regenerate the AI's suggestions before applying them.

## 🧠 Phase 3: Customization and Ecosystem

**Goal:** Make SmartGit highly adaptable to different team workflows and integrate more AI options.

- [ ] **Prompt Customization:** Allow users to define custom prompts for their specific repository rules (e.g., "Always mention Jira ticket numbers").
- [ ] **Additional AI Providers:** Support for Anthropic (Claude), Google Gemini, etc.
- [ ] **Git Hooks Integration:** Provide an easy way to run SmartGit automatically via `prepare-commit-msg` or `pre-commit` hooks.

## 📦 Phase 4: Distribution and Polish

**Goal:** Make SmartGit incredibly easy to install and use for anyone, anywhere.

- [ ] **Publish to `crates.io`:** Allow installation via `cargo install smartgit`.
- [ ] **Cross-Platform Binaries:** Setup GitHub Actions to build and release binaries for macOS, Linux, and Windows.
- [ ] **Package Managers:** Add SmartGit to Homebrew (macOS) and Scoop/Winget (Windows).
- [ ] **Extensive Documentation:** Launch a dedicated documentation website with advanced configuration guides.

## Want to Help?

We are actively looking for contributors! If you see a feature on this roadmap that you'd like to build, please check out our [CONTRIBUTING.md](./CONTRIBUTING.md) and open an issue or a Pull Request. Let's build the future of terminal-based Git workflows together.
