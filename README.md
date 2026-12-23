# ReG-CLI

**ReG-CLI** (Repository Generator) is a command-line tool for quickly bootstrapping project repositories with essential documentation files and best practices.

## Overview

ReG-CLI automates the creation of standard project documentation, saving you time and ensuring consistency across your projects. Instead of manually creating README, LICENSE, CONTRIBUTING, and other essential files for each new project, ReG-CLI generates them instantly with customizable templates and placeholders that are automatically filled with your project information.

The tool only asks for what the selected files need (for example, `README` needs just the project name, `LICENSE` needs the license and the author). No configuration file is created unless you ask for one.

## Features

- **Quick Project Initialization** — Generate all essential documentation files with a single command
- **Optional Configuration** — Can save your author name, project name, and license to `reg-config.toml` on request
- **Multiple License Support** — Choose from MIT, Apache-2.0, GPL-3.0, BSD-3-Clause, or Unlicense
- **GitHub Templates** — Optional `.github` directory with issue and PR templates
- **Selective File Addition** — Add individual files when needed without recreating everything
- **Interactive Prompts** — User-friendly CLI interface with automatic overwrite protection
- **Template Placeholders** — Automatically replaces `<AUTHOR>`, `<PROJECT_NAME>`, and `<YEAR>` in templates

## Technologies Used

- **Rust** — Fast, reliable, and memory-safe systems programming language
- **Clap** — Command-line argument parser with derive macros
- **Inquire** — Interactive CLI prompts for user input
- **Serde & TOML** — Configuration file serialization and deserialization
- **Chrono** — Date and time handling for automatic year insertion

## Getting Started

To get started with ReG-CLI, follow these steps:

1. **Clone the repository:**

   ```bash
   git clone https://github.com/NikitaBerezhnyj/ReG-CLI.git
   cd ReG-CLI
   ```

2. **Build the project:**

   ```bash
   cargo build --release
   ```

3. **Install the binary (optional):**

   ```bash
   cargo install --path .
   ```

## Usage

After installing the project, you can perform the following actions:

1. **Create a configuration file** (optional). After any `init`/`add` command the tool also offers to save your answers; the `--save-config` flag saves them without asking:

   ```bash
   reg-cli add config
   ```

   You will be prompted to enter:
   - Author name
   - Project name
   - Preferred license

2. **Initialize a new project** with standard files:

   ```bash
   reg-cli init
   ```

   To also include GitHub templates:

   ```bash
   reg-cli init --github
   ```

3. **Add files** to an existing project:
   - Add a single file directly:

     ```bash
     reg-cli add readme
     reg-cli add license
     reg-cli add contribution
     reg-cli add code-of-conduct
     reg-cli add security
     reg-cli add github
     reg-cli add ci --release
     reg-cli add ci --pages
     ```

     > `reg-cli add ci` asks which workflow to create; `--release` and `--pages` answer it without a prompt (both may be given).
     >
     > `reg-cli add ci --release` creates `.github/workflows/release.yml`, a standard release pipeline (`version` → `build` → `release`) with `<PLACEHOLDER>` slots for the version command, toolchain setup, build command and matrix targets. Fill them in for your stack.
     >
     > `reg-cli add ci --pages` creates `.github/workflows/pages.yml`, which publishes `website/` to GitHub Pages: with a `package.json` it runs `npm ci && npm run build` and publishes `website/dist` (Astro), without one it publishes the folder as is. Change `SITE_DIR` / `BUILD_DIR` (and `on.paths`) for another layout, and set **Settings → Pages → Source** to **GitHub Actions** once.
     >
     > Several files can be given at once: `reg-cli add readme license security`.
     >
     > For the license, you can immediately specify its type:
     >
     > ```bash
     > reg-cli add license --license MIT
     > ```
     >
     > `Unlicense` means "no license": the tool reports it and creates no `LICENSE` file.

   - Add multiple files at once (via an interactive menu):

     ```bash
     reg-cli add
     ```

     An interactive **MultiSelect** will appear, allowing you to choose several files at once.

4. **Update the configuration** at any time:

   ```bash
   reg-cli add config
   ```

5. **Run without prompts** (scripts and AI agents). Every answer has a flag, and the tool never prompts when `--non-interactive` is set or stdin is not a terminal:

   ```bash
   reg-cli init --github --author "Name" --project-name "App" --license MIT --force
   reg-cli add readme security --project-name "App"
   reg-cli add config --author "Name" --project-name "App" --license MIT
   ```

   - `init` does not fail when a value is missing: it skips the file that needs it and says why (for example `Skipped license: missing --author …`), then continues with the rest.
   - Values are taken from flags first, then from `reg-config.toml`. If one is still missing, `add` fails and names the flag to pass.
   - Existing files are skipped unless you pass `--force`; `--skip-existing` makes the skip explicit.
   - `--save-config` writes the flag values to `reg-config.toml`.

## License & Community Guidelines

- [License](LICENSE) — project license.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project.
- [Security Policy](SECURITY.md) — reporting security issues.
