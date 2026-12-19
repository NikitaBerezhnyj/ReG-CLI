use chrono::{Datelike, Utc};
use clap::{Parser, Subcommand};
use inquire::Text;
use inquire::{Confirm, MultiSelect, Select};
use rust_embed::RustEmbed;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(RustEmbed)]
#[folder = "templates/"]
struct Asset;

const CONFIG_FILE: &str = "reg-config.toml";
const LICENSES: &[&str] = &["MIT", "Apache-2.0", "GPL-3.0", "BSD-3-Clause", "Unlicense"];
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
    ("ci", "ci/release.yml", ".github/workflows/release.yml"),
];
const PLACEHOLDER_YEAR: &str = "<YEAR>";
const PLACEHOLDER_AUTHOR: &str = "<AUTHOR>";
const PLACEHOLDER_PROJECT: &str = "<PROJECT_NAME>";

#[derive(Debug, Default, Deserialize, Serialize)]
struct ConfigFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    project_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    license: Option<String>,
}

struct Session {
    config: ConfigFile,
    dirty: bool,
}

impl Session {
    fn load() -> Self {
        let config = fs::read_to_string(CONFIG_FILE)
            .ok()
            .and_then(|content| toml::from_str(&content).ok())
            .unwrap_or_default();
        Session {
            config,
            dirty: false,
        }
    }

    fn author(&mut self) -> io::Result<String> {
        resolve(&mut self.config.author, &mut self.dirty, || {
            ask("Enter author name:")
        })
    }

    fn project(&mut self) -> io::Result<String> {
        resolve(&mut self.config.project_name, &mut self.dirty, || {
            ask("Enter project name:")
        })
    }

    fn license(&mut self, requested: Option<&str>) -> io::Result<String> {
        match requested {
            Some(license) => Ok(license.to_string()),
            None => resolve(&mut self.config.license, &mut self.dirty, prompt_license),
        }
    }
}

fn resolve(
    slot: &mut Option<String>,
    dirty: &mut bool,
    prompt: impl FnOnce() -> io::Result<String>,
) -> io::Result<String> {
    if slot.is_none() {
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
    long_about = "CLI tool to quickly create project repositories with standard files and templates.\nYou can initialize a project or add individual files. All commands are interactive and guided.",
    after_help = "Example usage:\n  reg-cli init --github\n  reg-cli add readme\n  reg-cli add license --license MIT"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    #[arg(
        long,
        global = true,
        help = "Save the entered answers to reg-config.toml without asking"
    )]
    save_config: bool,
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
        about = "Add a single file to your project",
        long_about = "Add individual files like README, LICENSE, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, or GitHub templates."
    )]
    Add {
        #[arg(value_parser = ["readme", "contribution", "code-of-conduct", "security", "license", "github", "ci", "config"], required = false)]
        file: Option<String>,
        #[arg(
            long,
            help = "Specify license type (MIT, Apache-2.0, GPL-3.0, BSD-3-Clause, Unlicense)"
        )]
        license: Option<String>,
    },
}

fn main() -> io::Result<()> {
    let Cli {
        command,
        save_config,
    } = Cli::parse();
    let current_dir: PathBuf = std::env::current_dir().expect("Failed to get current directory");
    let mut session = Session::load();

    match command {
        Commands::Init { github } => {
            for f in INIT_FILES {
                add_file(&current_dir, &mut session, f, None)?;
            }
            if github {
                add_file(&current_dir, &mut session, "github", None)?;
            }
        }
        Commands::Add { file, license } => match file.as_deref() {
            Some("config") => return add_config(),
            Some(file) => add_file(&current_dir, &mut session, file, license.as_deref())?,
            None => interactive_add(&current_dir, &mut session)?,
        },
    }
    offer_to_save(&session, save_config)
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
        || Confirm::new(&format!(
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

fn add_file(
    target_dir: &Path,
    session: &mut Session,
    file_type: &str,
    license: Option<&str>,
) -> io::Result<()> {
    if file_type == "license" {
        let license = session.license(license)?;
        let template = format!("licenses/{}", license);
        if Asset::get(&template).is_none() {
            println!("No template for license {}, skipping LICENSE", license);
            return Ok(());
        }
        let author = session.author()?;
        let year = Utc::now().year().to_string();
        let content = get_embedded_file(&template)?;
        return write_with_placeholders(
            &target_dir.join("LICENSE"),
            &content,
            &[(PLACEHOLDER_YEAR, &year), (PLACEHOLDER_AUTHOR, &author)],
        );
    }

    if file_type == "github" {
        let project = session.project()?;
        return copy_github_templates(
            &target_dir.join(".github"),
            &[(PLACEHOLDER_PROJECT, &project)],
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
    )
}

fn write_with_placeholders(
    dst_path: &Path,
    content: &str,
    vars: &[(&str, &str)],
) -> io::Result<()> {
    if dst_path.exists() {
        let options: Vec<&str> = vec!["Overwrite", "Skip"];
        let choice: &str = Select::new(
            &format!(
                "File {} already exists. What would you like to do?",
                dst_path.display()
            ),
            options,
        )
        .prompt()
        .unwrap();
        if choice == "Skip" {
            println!("Skipped: {}", dst_path.display());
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

fn copy_github_templates(dst: &Path, vars: &[(&str, &str)]) -> io::Result<()> {
    for file_path in Asset::iter() {
        let path_str = file_path.as_ref();

        if let Some(relative_path) = path_str.strip_prefix(".github/") {
            let content = get_embedded_file(path_str)?;
            write_with_placeholders(&dst.join(relative_path), &content, vars)?;
        }
    }
    Ok(())
}

fn add_config() -> io::Result<()> {
    let config = ConfigFile {
        author: Some(ask("Enter author name:")?),
        project_name: Some(ask("Enter project name:")?),
        license: Some(prompt_license()?),
    };
    save_config(&config)
}

fn interactive_add(target_dir: &Path, session: &mut Session) -> io::Result<()> {
    let options: Vec<&str> = vec![
        "readme",
        "contribution",
        "code-of-conduct",
        "security",
        "license",
        "github",
        "ci",
    ];
    let choices: Vec<&str> = MultiSelect::new("Select files to add:", options)
        .prompt()
        .unwrap_or_default();

    for choice in choices {
        add_file(target_dir, session, choice, None)?;
    }
    Ok(())
}
