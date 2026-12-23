use chrono::{Datelike, Utc};
use clap::builder::PossibleValuesParser;
use clap::{Args, Parser, Subcommand};
use inquire::Text;
use inquire::{Confirm, MultiSelect, Select};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, IsTerminal};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(RustEmbed)]
#[folder = "templates/"]
struct Asset;

const CONFIG_FILE: &str = "reg-config.toml";
const LICENSES: [&str; 5] = ["MIT", "Apache-2.0", "GPL-3.0", "BSD-3-Clause", "Unlicense"];
const NO_LICENSE: &str = "Unlicense";
const INIT_FILES: &[&str] = &[
    "readme",
    "contribution",
    "code-of-conduct",
    "security",
    "license",
];
const FILES: &[(&str, &str, &str)] = &[
    ("readme", "README.md", "README.md"),
    ("contribution", "CONTRIBUTING.md", "CONTRIBUTING.md"),
    (
        "code-of-conduct",
        "CODE_OF_CONDUCT.md",
        "CODE_OF_CONDUCT.md",
    ),
    ("security", "SECURITY.md", "SECURITY.md"),
    ("release", "ci/release.yml", ".github/workflows/release.yml"),
    ("pages", "ci/pages.yml", ".github/workflows/pages.yml"),
];
const CI_WORKFLOWS: [&str; 2] = ["release", "pages"];
const ADD_FILES: [&str; 7] = [
    "readme",
    "contribution",
    "code-of-conduct",
    "security",
    "license",
    "github",
    "ci",
];
const PLACEHOLDER_YEAR: &str = "<YEAR>";
const PLACEHOLDER_AUTHOR: &str = "<AUTHOR>";
const PLACEHOLDER_PROJECT: &str = "<PROJECT_NAME>";

#[derive(Debug, Default, Clone, Deserialize, Serialize, Args)]
struct ConfigFile {
    #[arg(long, global = true, help = "Author name (used in LICENSE)")]
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    #[arg(
        long,
        global = true,
        help = "Project name (used in README, .github templates)"
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    project_name: Option<String>,
    #[arg(
        long,
        global = true,
        value_parser = PossibleValuesParser::new(LICENSES),
        help = "License type; Unlicense means no LICENSE file is created"
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    license: Option<String>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Conflict {
    Ask,
    Overwrite,
    Skip,
}

struct Session {
    config: ConfigFile,
    dirty: bool,
    interactive: bool,
    conflict: Conflict,
}

impl Session {
    fn new(file: ConfigFile, flags: ConfigFile, interactive: bool, conflict: Conflict) -> Self {
        let mut config = file;
        let mut dirty = false;
        for (slot, flag) in [
            (&mut config.author, flags.author),
            (&mut config.project_name, flags.project_name),
            (&mut config.license, flags.license),
        ] {
            if flag.is_some() && *slot != flag {
                *slot = flag;
                dirty = true;
            }
        }
        Session {
            config,
            dirty,
            interactive,
            conflict,
        }
    }

    fn author(&mut self) -> io::Result<String> {
        resolve(
            &mut self.config.author,
            &mut self.dirty,
            self.interactive,
            "--author",
            || ask("Enter author name:"),
        )
    }

    fn project(&mut self) -> io::Result<String> {
        resolve(
            &mut self.config.project_name,
            &mut self.dirty,
            self.interactive,
            "--project-name",
            || ask("Enter project name:"),
        )
    }

    fn license(&mut self) -> io::Result<String> {
        resolve(
            &mut self.config.license,
            &mut self.dirty,
            self.interactive,
            "--license",
            prompt_license,
        )
    }
}

fn resolve(
    slot: &mut Option<String>,
    dirty: &mut bool,
    interactive: bool,
    flag: &str,
    prompt: impl FnOnce() -> io::Result<String>,
) -> io::Result<String> {
    if slot.is_none() {
        if !interactive {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("missing {flag} (pass it as a flag or set it in {CONFIG_FILE})"),
            ));
        }
        *slot = Some(prompt()?);
        *dirty = true;
    }
    Ok(slot.clone().unwrap())
}

#[derive(Parser)]
#[command(
    name = "reg-cli",
    version,
    about = "Project boilerplate generator",
    long_about = "CLI tool to quickly create project repositories with standard files and templates.\nMissing values are asked interactively, or pass them as flags (--author, --project-name, --license) to run without prompts.",
    after_help = "Example usage:\n  reg-cli init --github\n  reg-cli add readme\n  reg-cli add license --license MIT --author Name\n\nFor scripts and agents (never prompts, fails if a value is missing):\n  reg-cli init --non-interactive --author Name --project-name App --license MIT --force"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    #[command(flatten)]
    config: ConfigFile,
    #[arg(
        long,
        global = true,
        help = "Save the entered answers to reg-config.toml without asking"
    )]
    save_config: bool,
    #[arg(
        long,
        global = true,
        conflicts_with = "skip_existing",
        help = "Overwrite existing files without asking"
    )]
    force: bool,
    #[arg(long, global = true, help = "Skip existing files without asking")]
    skip_existing: bool,
    #[arg(
        long,
        global = true,
        help = "Never prompt; fail if a required value is missing (implied when stdin is not a terminal)"
    )]
    non_interactive: bool,
}

#[derive(Subcommand)]
enum Commands {
    #[command(
        about = "Initialize a new project with standard files",
        long_about = "Creates README, LICENSE, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, and optionally GitHub templates."
    )]
    Init {
        #[arg(long, help = "Include GitHub templates (.github folder)")]
        github: bool,
    },
    #[command(
        about = "Add one or more files to your project",
        long_about = "Add files like README, LICENSE, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, GitHub templates, CI workflows (ci --release, ci --pages), or write reg-config.toml (config). Without arguments an interactive menu is shown."
    )]
    Add {
        #[arg(value_parser = PossibleValuesParser::new(ADD_FILES.into_iter().chain(["config"])), num_args = 0..)]
        files: Vec<String>,
        #[arg(long, help = "With ci: add the release pipeline (release.yml)")]
        release: bool,
        #[arg(long, help = "With ci: add the GitHub Pages deploy (pages.yml)")]
        pages: bool,
    },
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<()> {
    let cli = Cli::parse();
    let interactive = !cli.non_interactive && io::stdin().is_terminal();
    let conflict = if cli.force {
        Conflict::Overwrite
    } else if cli.skip_existing || !interactive {
        Conflict::Skip
    } else {
        Conflict::Ask
    };
    let current_dir: PathBuf = std::env::current_dir()?;
    let mut session = Session::new(
        read_config_file(),
        cli.config.clone(),
        interactive,
        conflict,
    );

    match cli.command {
        Commands::Init { github } => {
            let files = INIT_FILES.iter().copied().chain(github.then_some("github"));
            for file in files {
                if let Err(error) = add_file(&current_dir, &mut session, file) {
                    if error.kind() != io::ErrorKind::InvalidInput {
                        return Err(error);
                    }
                    println!("Skipped {file}: {error}");
                }
            }
        }
        Commands::Add {
            files,
            release,
            pages,
        } => {
            if (release || pages) && !files.iter().any(|file| file == "ci") {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "--release and --pages only apply to `reg-cli add ci`",
                ));
            }
            if files.is_empty() {
                interactive_add(&current_dir, &mut session)?;
            }
            for file in &files {
                match file.as_str() {
                    "config" => add_config(&mut session, &cli.config)?,
                    "ci" => add_ci(&current_dir, &mut session, release, pages)?,
                    _ => add_file(&current_dir, &mut session, file)?,
                }
            }
        }
    }
    offer_to_save(&session, cli.save_config)
}

fn read_config_file() -> ConfigFile {
    fs::read_to_string(CONFIG_FILE)
        .ok()
        .and_then(|content| toml::from_str(&content).ok())
        .unwrap_or_default()
}

fn ask(question: &str) -> io::Result<String> {
    Text::new(question).prompt().map_err(io::Error::other)
}

fn prompt_license() -> io::Result<String> {
    Select::new("Choose a license:", LICENSES.to_vec())
        .prompt()
        .map(str::to_string)
        .map_err(io::Error::other)
}

fn save_config(config: &ConfigFile) -> io::Result<()> {
    let content = toml::to_string(config).map_err(io::Error::other)?;
    fs::write(CONFIG_FILE, content)?;
    println!("Config saved to {}", CONFIG_FILE);
    Ok(())
}

fn offer_to_save(session: &Session, force: bool) -> io::Result<()> {
    if !session.dirty {
        return Ok(());
    }
    let save = force
        || session.interactive
            && Confirm::new(&format!(
                "Save these answers to {} for next time?",
                CONFIG_FILE
            ))
            .with_default(false)
            .prompt()
            .map_err(io::Error::other)?;
    if save {
        save_config(&session.config)?;
    }
    Ok(())
}

fn get_embedded_file(path: &str) -> io::Result<String> {
    Asset::get(path)
        .and_then(|file| String::from_utf8(file.data.to_vec()).ok())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                format!("Template file not found: {}", path),
            )
        })
}

fn add_file(target_dir: &Path, session: &mut Session, file_type: &str) -> io::Result<()> {
    let conflict = session.conflict;
    if file_type == "license" {
        let license = session.license()?;
        if license == NO_LICENSE {
            println!("License {license} selected: no LICENSE file created");
            return Ok(());
        }
        let author = session.author()?;
        let year = Utc::now().year().to_string();
        let content = get_embedded_file(&format!("licenses/{license}"))?;
        return write_with_placeholders(
            &target_dir.join("LICENSE"),
            &content,
            &[(PLACEHOLDER_YEAR, &year), (PLACEHOLDER_AUTHOR, &author)],
            conflict,
        );
    }

    if file_type == "github" {
        let project = session.project()?;
        return copy_github_templates(
            &target_dir.join(".github"),
            &[(PLACEHOLDER_PROJECT, &project)],
            conflict,
        );
    }
    let (_, template, dst) = FILES
        .iter()
        .find(|(name, _, _)| *name == file_type)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Unknown file type"))?;
    let content = get_embedded_file(template)?;
    let project = if content.contains(PLACEHOLDER_PROJECT) {
        session.project()?
    } else {
        String::new()
    };
    write_with_placeholders(
        &target_dir.join(dst),
        &content,
        &[(PLACEHOLDER_PROJECT, &project)],
        conflict,
    )
}

fn write_with_placeholders(
    dst_path: &Path,
    content: &str,
    vars: &[(&str, &str)],
    conflict: Conflict,
) -> io::Result<()> {
    if dst_path.exists() {
        let overwrite = match conflict {
            Conflict::Overwrite => true,
            Conflict::Skip => false,
            Conflict::Ask => {
                Select::new(
                    &format!(
                        "File {} already exists. What would you like to do?",
                        dst_path.display()
                    ),
                    vec!["Overwrite", "Skip"],
                )
                .prompt()
                .map_err(io::Error::other)?
                    == "Overwrite"
            }
        };
        if !overwrite {
            println!(
                "Skipped (already exists, use --force to overwrite): {}",
                dst_path.display()
            );
            return Ok(());
        }
    }

    let content = vars.iter().fold(content.to_string(), |text, (key, value)| {
        text.replace(key, value)
    });

    if let Some(parent) = dst_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(dst_path, content)?;
    println!("Created: {}", dst_path.display());
    Ok(())
}

fn copy_github_templates(dst: &Path, vars: &[(&str, &str)], conflict: Conflict) -> io::Result<()> {
    for file_path in Asset::iter() {
        let path_str = file_path.as_ref();

        if let Some(relative_path) = path_str.strip_prefix(".github/") {
            let content = get_embedded_file(path_str)?;
            write_with_placeholders(&dst.join(relative_path), &content, vars, conflict)?;
        }
    }
    Ok(())
}

fn add_config(session: &mut Session, flags: &ConfigFile) -> io::Result<()> {
    session.config = flags.clone();
    session.author()?;
    session.project()?;
    session.license()?;
    save_config(&session.config)?;
    session.dirty = false;
    Ok(())
}

fn interactive_add(target_dir: &Path, session: &mut Session) -> io::Result<()> {
    if !session.interactive {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "no files given: run `reg-cli add <file>...` ({}, config)",
                ADD_FILES.join(", ")
            ),
        ));
    }
    let choices: Vec<&str> = MultiSelect::new("Select files to add:", ADD_FILES.to_vec())
        .prompt()
        .unwrap_or_default();

    for choice in choices {
        if choice == "ci" {
            add_ci(target_dir, session, false, false)?;
        } else {
            add_file(target_dir, session, choice)?;
        }
    }
    Ok(())
}

fn add_ci(target_dir: &Path, session: &mut Session, release: bool, pages: bool) -> io::Result<()> {
    let mut chosen: Vec<&str> = CI_WORKFLOWS
        .into_iter()
        .zip([release, pages])
        .filter_map(|(name, wanted)| wanted.then_some(name))
        .collect();
    if chosen.is_empty() {
        if !session.interactive {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "missing --release or --pages for `reg-cli add ci`",
            ));
        }
        chosen = MultiSelect::new("Select CI workflows:", CI_WORKFLOWS.to_vec())
            .prompt()
            .map_err(io::Error::other)?;
    }
    for workflow in chosen {
        add_file(target_dir, session, workflow)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flags(author: Option<&str>) -> ConfigFile {
        ConfigFile {
            author: author.map(str::to_string),
            ..Default::default()
        }
    }

    #[test]
    fn flag_overrides_file_and_marks_dirty() {
        let session = Session::new(
            flags(Some("file")),
            flags(Some("flag")),
            false,
            Conflict::Skip,
        );
        assert_eq!(session.config.author.as_deref(), Some("flag"));
        assert!(session.dirty);
    }

    #[test]
    fn same_flag_value_is_not_dirty() {
        let session = Session::new(flags(Some("a")), flags(Some("a")), false, Conflict::Skip);
        assert!(!session.dirty);
    }

    #[test]
    fn missing_value_without_prompts_fails_and_names_the_flag() {
        let mut session = Session::new(flags(None), flags(None), false, Conflict::Skip);
        let error = session.author().unwrap_err().to_string();
        assert!(error.contains("--author"), "{error}");
    }

    #[test]
    fn ci_without_a_workflow_flag_fails_without_prompts() {
        let mut session = Session::new(flags(None), flags(None), false, Conflict::Skip);
        let error = add_ci(Path::new("."), &mut session, false, false)
            .unwrap_err()
            .to_string();
        assert!(error.contains("--pages"), "{error}");
    }
}
