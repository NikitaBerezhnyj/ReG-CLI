use chrono::{Datelike, Utc};
use clap::{Parser, Subcommand};
use inquire::Select;
use inquire::Text;
use serde::{Deserialize, Serialize};
use std::fs;
use std::fs::DirEntry;
use std::io;
use std::path::{Path, PathBuf};

const CONFIG_FILE: &str = "reg-config.toml";
const TEMPLATES_DIR: &str = "templates";
const LICENSES: &[&str] = &["MIT", "Apache-2.0", "GPL-3.0", "BSD-3-Clause", "Unlicense"];
const INIT_FILES: &[&str] = &[
    "readme",
    "contribution",
    "code-of-conduct",
    "security",
    "license",
];

const PLACEHOLDER_YEAR: &str = "<YEAR>";
const PLACEHOLDER_AUTHOR: &str = "<AUTHOR>";
const PLACEHOLDER_PROJECT: &str = "<PROJECT_NAME>";

#[derive(Debug, Clone)]
struct UserInfo {
    author: String,
    project: String,
    year: i32,
}

#[derive(Debug, Deserialize, Serialize)]
struct ConfigFile {
    author: Option<String>,
    project_name: Option<String>,
    license: Option<String>,
}

#[derive(Parser)]
#[command(
    name = "reg",
    version = "1.0",
    about = "Project boilerplate generator",
    long_about = "CLI tool to quickly create project repositories with standard files and templates.\nYou can initialize a project or add individual files. All commands are interactive and guided.",
    after_help = "Example usage:\n  reg init --github\n  reg add readme\n  reg add license --license MIT"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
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
        #[arg(value_parser = ["readme", "contribution", "code-of-conduct", "security", "license", "github", "config"], required = false)]
        file: Option<String>,
        #[arg(
            long,
            help = "Specify license type (MIT, Apache-2.0, GPL-3.0, BSD-3-Clause, Unlicense)"
        )]
        license: Option<String>,
    },
}

fn main() -> io::Result<()> {
    let cli: Cli = Cli::parse();
    let current_dir: PathBuf = std::env::current_dir().expect("Failed to get current directory");

    match cli.command {
        Commands::Init { github } => {
            let config: ConfigFile = load_or_create_config()?;
            let info: UserInfo = UserInfo {
                author: config.author.expect("Author must be set"),
                project: config.project_name.expect("Project name must be set"),
                year: Utc::now().year(),
            };
            let license: String = config.license.expect("License must be set");

            init_project(&current_dir, &info, &license, github)?;
        }
        Commands::Add { file, license } => {
            let config: ConfigFile = load_or_create_config()?;
            let info: UserInfo = UserInfo {
                author: config.author.clone().expect("Author must be set"),
                project: config
                    .project_name
                    .clone()
                    .expect("Project name must be set"),
                year: Utc::now().year(),
            };

            if let Some(file) = file {
                if file == "config" {
                    add_config()?;
                } else {
                    let lic: String = if file == "license" {
                        license
                            .or(config.license.clone())
                            .unwrap_or_else(prompt_license)
                    } else {
                        String::new()
                    };

                    add_file(
                        &current_dir,
                        &info,
                        &file,
                        if lic.is_empty() { None } else { Some(&lic) },
                    )?;
                }
            } else {
                interactive_add(&current_dir, &info, &config)?;
            }
        }
    }
    Ok(())
}

fn load_or_create_config() -> io::Result<ConfigFile> {
    let config_path = Path::new(CONFIG_FILE);

    if config_path.exists() {
        if let Ok(content) = fs::read_to_string(config_path) {
            if let Ok(cfg) = toml::from_str::<ConfigFile>(&content) {
                if cfg.author.is_some() && cfg.project_name.is_some() && cfg.license.is_some() {
                    println!("Loaded config from {}", CONFIG_FILE);
                    return Ok(cfg);
                }
            }
        }
        println!("Config file exists but is incomplete. Please provide missing information:");
    }

    create_new_config()
}

fn create_new_config() -> io::Result<ConfigFile> {
    let author: String = Text::new("Enter author name:")
        .prompt()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    let project: String = Text::new("Enter project name:")
        .prompt()
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    let license: String = prompt_license();

    let config: ConfigFile = ConfigFile {
        author: Some(author),
        project_name: Some(project),
        license: Some(license),
    };

    save_config(&config)?;

    Ok(config)
}

fn save_config(config: &ConfigFile) -> io::Result<()> {
    let config_content: String = format!(
        "author = \"{}\"\nproject_name = \"{}\"\nlicense = \"{}\"\n",
        config.author.as_ref().unwrap(),
        config.project_name.as_ref().unwrap(),
        config.license.as_ref().unwrap()
    );
    fs::write(CONFIG_FILE, config_content)?;
    println!("Config saved to {}", CONFIG_FILE);
    Ok(())
}

fn prompt_license() -> String {
    Select::new("Choose a license:", LICENSES.to_vec())
        .prompt()
        .expect("Failed to select license")
        .to_string()
}

fn init_project(target_dir: &Path, info: &UserInfo, license: &str, github: bool) -> io::Result<()> {
    for f in INIT_FILES {
        add_file(target_dir, info, f, Some(license))?;
    }

    if github {
        add_file(target_dir, info, "github", None)?;
    }

    Ok(())
}

fn add_file(
    target_dir: &Path,
    info: &UserInfo,
    file_type: &str,
    license: Option<&str>,
) -> io::Result<()> {
    let templates_dir: &Path = Path::new(TEMPLATES_DIR);

    let (src_path, dst_path) = match file_type {
        "readme" => (
            templates_dir.join("README.md"),
            target_dir.join("README.md"),
        ),
        "contribution" => (
            templates_dir.join("CONTRIBUTING.md"),
            target_dir.join("CONTRIBUTING.md"),
        ),
        "code-of-conduct" => (
            templates_dir.join("CODE_OF_CONDUCT.md"),
            target_dir.join("CODE_OF_CONDUCT.md"),
        ),
        "security" => (
            templates_dir.join("SECURITY.md"),
            target_dir.join("SECURITY.md"),
        ),
        "license" => {
            let lic: &str = license.expect("License type must be provided for 'license'");
            (
                templates_dir.join("licenses").join(lic),
                target_dir.join("LICENSE"),
            )
        }
        "github" => {
            let github_src: PathBuf = templates_dir.join(".github");
            let github_dst: PathBuf = target_dir.join(".github");
            copy_dir_recursive(&github_src, &github_dst)?;
            replace_placeholders_in_dir(&github_dst, info)?;
            return Ok(());
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Unknown file type",
            ));
        }
    };

    copy_with_overwrite_prompt(&src_path, &dst_path)?;

    if dst_path.exists() {
        replace_placeholders_in_file(&dst_path, info)?;
    }

    Ok(())
}

fn replace_placeholders_in_file(path: &Path, info: &UserInfo) -> io::Result<()> {
    let content: String = fs::read_to_string(path)?;
    let content: String = content
        .replace(PLACEHOLDER_YEAR, &info.year.to_string())
        .replace(PLACEHOLDER_AUTHOR, &info.author)
        .replace(PLACEHOLDER_PROJECT, &info.project);
    fs::write(path, content)?;
    println!("Updated placeholders in file: {}", path.display());
    Ok(())
}

fn copy_with_overwrite_prompt(src: &Path, dst: &Path) -> io::Result<()> {
    if dst.exists() {
        let options: Vec<&str> = vec!["Overwrite", "Skip"];
        let choice: &str = Select::new(
            &format!(
                "File {} already exists. What would you like to do?",
                dst.display()
            ),
            options,
        )
        .prompt()
        .unwrap();

        if choice == "Skip" {
            println!("Skipped: {}", dst.display());
            return Ok(());
        }
    }

    fs::copy(src, dst)?;
    println!("Copied: {}", dst.display());
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
    if !dst.exists() {
        fs::create_dir_all(dst)?;
    }

    for entry in fs::read_dir(src)? {
        let entry: DirEntry = entry?;
        let path: PathBuf = entry.path();
        let dest_path: PathBuf = dst.join(entry.file_name());

        if path.is_dir() {
            copy_dir_recursive(&path, &dest_path)?;
        } else {
            copy_with_overwrite_prompt(&path, &dest_path)?;
        }
    }
    Ok(())
}

fn replace_placeholders_in_dir(dir: &Path, info: &UserInfo) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry: DirEntry = entry?;
        let path: PathBuf = entry.path();

        if path.is_dir() {
            replace_placeholders_in_dir(&path, info)?;
        } else {
            replace_placeholders_in_file(&path, info)?;
        }
    }
    Ok(())
}

fn add_config() -> io::Result<()> {
    let config: ConfigFile = create_new_config()?;
    println!("Configuration complete!");
    println!("  Author: {}", config.author.unwrap());
    println!("  Project: {}", config.project_name.unwrap());
    println!("  License: {}", config.license.unwrap());
    Ok(())
}

fn interactive_add(target_dir: &Path, info: &UserInfo, config: &ConfigFile) -> io::Result<()> {
    use inquire::MultiSelect;

    let options: Vec<&str> = vec![
        "readme",
        "contribution",
        "code-of-conduct",
        "security",
        "license",
        "github",
    ];

    let choices: Vec<&str> = MultiSelect::new("Select files to add:", options)
        .prompt()
        .unwrap_or_default();

    for choice in choices {
        if choice == "config" {
            add_config()?;
        } else {
            let license: Option<String> = if choice == "license" {
                config.license.clone().or_else(|| Some(prompt_license()))
            } else {
                None
            };

            add_file(target_dir, info, choice, license.as_deref())?;
        }
    }

    Ok(())
}
