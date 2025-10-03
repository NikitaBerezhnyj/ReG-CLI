# ReG

Repository has [ukrainian :ukraine:](#reg-ukraine) and [english :uk:](#reg-uk) localization.

## ReG :ukraine:

**ReG** (Repository Generator) — це інструмент командного рядка для швидкого створення репозиторіїв проектів з необхідними файлами документації та найкращими практиками.

### Огляд

ReG автоматизує створення стандартної документації проекту, заощаджуючи ваш час та забезпечуючи послідовність у всіх ваших проектах. Замість того, щоб вручну створювати README, LICENSE, CONTRIBUTING та інші важливі файли для кожного нового проєкту, ReG генерує їх миттєво з настроюваними шаблонами та заповнюваними автоматично полями з інформацією про ваш проект.

Інструмент підтримує локальний конфігураційний файл для збереження ваших налаштувань, що усуває повторний ввід даних у кількох проєктах.

### Функції

- **Швидка ініціалізація проекту** — створення всіх необхідних файлів документації однією командою
- **Інтелектуальна конфігурація** — зберігає ім'я автора, назву проекту та ліцензію, щоб уникнути повторного вводу
- **Підтримка кількох ліцензій** — вибір між MIT, Apache-2.0, GPL-3.0, BSD-3-Clause або Unlicense
- **Шаблони GitHub** — додатковий каталог `.github` з шаблонами issues та PR
- **Вибіркове додавання файлів** — додавайте окремі файли без повторного створення всього
- **Інтерактивні запити** — зручний CLI з автоматичним захистом від перезапису
- **Шаблонні заповнювачі** — автоматична заміна `<AUTHOR>`, `<PROJECT_NAME>` та `<YEAR>` у шаблонах

### Використані технології

- **Rust** — швидка, надійна та безпечна мова системного програмування
- **Clap** — парсер аргументів командного рядка з derive-макросами
- **Inquire** — інтерактивні CLI запити для введення даних
- **Serde & TOML** — серіалізація та десеріалізація конфігураційних файлів
- **Chrono** — робота з датою та часом для автоматичного вставлення року

### Початок роботи

Щоб почати працювати з ReG, виконайте наступні кроки:

1. **Клонуйте репозиторій:**

   ```bash
   git clone https://github.com/NikitaBerezhnyj/ReG.git
   cd ReG
   ```

2. **Зберіть проект:**

   ```bash
   cargo build --release
   ```

3. **Встановіть бінарний файл (опційно):**

   ```bash
   cargo install --path .
   ```

### Використання

Після встановлення проекту ви можете:

1. **Створити конфігураційний файл** (перше налаштування):

   ```bash
   reg add config
   ```

   Вас попросять ввести:

   - Ім'я автора
   - Назву проекту
   - Бажану ліцензію

2. **Ініціалізувати новий проект** з усіма стандартними файлами:

   ```bash
   reg init
   ```

   Додати шаблони GitHub:

   ```bash
   reg init --github
   ```

3. **Додати окремі файли** до існуючого проекту:

   ```bash
   reg add readme
   reg add license
   reg add contribution
   reg add code-of-conduct
   reg add security
   reg add github
   ```

4. **Оновити конфігурацію** у будь-який час:

   ```bash
   reg add config
   ```

Інструмент автоматично використовує збережену конфігурацію для наступних операцій, запитуючи лише відсутню інформацію.

### Ліцензія та правила спільноти

- [License](LICENSE) — ліцензія проекту
- [Code of Conduct](CODE_OF_CONDUCT.md) — очікувана поведінка учасників
- [Contributing Guide](CONTRIBUTING.md) — як допомогти проекту
- [Security Policy](SECURITY.md) — повідомлення про проблеми безпеки

---

## ReG :uk:

**ReG** (Repository Generator) is a command-line tool for quickly bootstrapping project repositories with essential documentation files and best practices.

### Overview

ReG automates the creation of standard project documentation, saving you time and ensuring consistency across your projects. Instead of manually creating README, LICENSE, CONTRIBUTING, and other essential files for each new project, ReG generates them instantly with customizable templates and placeholders that are automatically filled with your project information.

The tool maintains a local configuration file to remember your preferences, eliminating repetitive data entry across multiple projects.

### Features

- **Quick Project Initialization** — Generate all essential documentation files with a single command
- **Smart Configuration** — Saves your author name, project name, and license preference to avoid repetitive input
- **Multiple License Support** — Choose from MIT, Apache-2.0, GPL-3.0, BSD-3-Clause, or Unlicense
- **GitHub Templates** — Optional `.github` directory with issue and PR templates
- **Selective File Addition** — Add individual files when needed without recreating everything
- **Interactive Prompts** — User-friendly CLI interface with automatic overwrite protection
- **Template Placeholders** — Automatically replaces `<AUTHOR>`, `<PROJECT_NAME>`, and `<YEAR>` in templates

### Technologies Used

- **Rust** — Fast, reliable, and memory-safe systems programming language
- **Clap** — Command-line argument parser with derive macros
- **Inquire** — Interactive CLI prompts for user input
- **Serde & TOML** — Configuration file serialization and deserialization
- **Chrono** — Date and time handling for automatic year insertion

### Getting Started

To get started with ReG, follow these steps:

1. **Clone the repository:**

   ```bash
   git clone https://github.com/NikitaBerezhnyj/ReG.git
   cd ReG
   ```

2. **Build the project:**

   ```bash
   cargo build --release
   ```

3. **Install the binary (optional):**

   ```bash
   cargo install --path .
   ```

### Usage

Once the project is installed, you can:

1. **Create a configuration file** (first-time setup):

   ```bash
   reg add config
   ```

   This will prompt you for:

   - Author name
   - Project name
   - Preferred license

2. **Initialize a new project** with all standard files:

   ```bash
   reg init
   ```

   Add GitHub templates:

   ```bash
   reg init --github
   ```

3. **Add individual files** to an existing project:

   ```bash
   reg add readme
   reg add license
   reg add contribution
   reg add code-of-conduct
   reg add security
   reg add github
   ```

4. **Update configuration** at any time:
   ```bash
   reg add config
   ```

The tool will automatically use your saved configuration for subsequent operations, only prompting for missing information.

### License & Community Guidelines

- [License](LICENSE) — project license.
- [Code of Conduct](CODE_OF_CONDUCT.md) — expected behavior for contributors.
- [Contributing Guide](CONTRIBUTING.md) — how to help the project.
- [Security Policy](SECURITY.md) — reporting security issues.
