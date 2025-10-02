use chrono::{Datelike, Utc};
use inquire::Select;
use inquire::Text;
use std::fs;
use std::io;
use std::path::Path;
use std::path::PathBuf;

struct UserInfo {
    author: String,
    project: String,
    year: i32,
}

fn main() {
    let info: UserInfo = prompt_user_info();
    println!("Автор: {}", info.author);
    println!("Проєкт: {}", info.project);
    println!("Рік: {}", info.year);
    let license: String = prompt_license();
    println!("Обрана ліцензія: {}", license);

    let current_dir: PathBuf =
        std::env::current_dir().expect("Не вдалося отримати поточну директорію");
    copy_template_files(&current_dir, &license).expect("Не вдалося скопіювати файли");
    replace_placeholders_in_files(&current_dir, &info).expect("Не вдалося оновити placeholders");
}

fn prompt_user_info() -> UserInfo {
    let author: String = Text::new("Enter author name:").prompt().unwrap();
    let project: String = Text::new("Enter project name:").prompt().unwrap();
    let year: i32 = Utc::now().year();

    UserInfo {
        author,
        project,
        year,
    }
}

fn prompt_license() -> String {
    let licenses: Vec<&str> = vec!["MIT", "Apache-2.0", "GPL-3.0", "BSD-3-Clause", "Unlicense"];

    let choice: &str = Select::new("Оберіть ліцензію:", licenses)
        .prompt()
        .expect("Не вдалося обрати ліцензію");

    choice.to_string()
}

fn copy_template_files(target_dir: &Path, license: &str) -> io::Result<()> {
    let templates_dir = Path::new("templates");

    let main_files: Vec<&str> = vec![
        "README.md",
        "CONTRIBUTING.md",
        "CODE_OF_CONDUCT.md",
        "SECURITY.md",
    ];
    for file_name in main_files {
        let src_path: PathBuf = templates_dir.join(file_name);
        let dst_path: PathBuf = target_dir.join(file_name);
        copy_with_overwrite_prompt(&src_path, &dst_path)?;
    }

    let license_src: PathBuf = templates_dir.join("licenses").join(license);
    let license_dst: PathBuf = target_dir.join("LICENSE");
    copy_with_overwrite_prompt(&license_src, &license_dst)?;

    Ok(())
}

fn copy_with_overwrite_prompt(src: &Path, dst: &Path) -> io::Result<()> {
    if dst.exists() {
        let options: Vec<&str> = vec!["Перезаписати", "Пропустити"];
        let choice: &str = Select::new(
            &format!("Файл {} вже існує. Що робимо?", dst.display()),
            options,
        )
        .prompt()
        .unwrap();

        if choice == "Пропустити" {
            println!("Пропущено: {}", dst.display());
            return Ok(());
        }
    }

    fs::copy(src, dst)?;
    println!("Скопійовано: {}", dst.display());
    Ok(())
}

fn replace_placeholders_in_files(target_dir: &Path, info: &UserInfo) -> io::Result<()> {
    let files: Vec<&str> = vec![
        "README.md",
        "CONTRIBUTING.md",
        "CODE_OF_CONDUCT.md",
        "SECURITY.md",
        "LICENSE",
    ];

    for file_name in files {
        let file_path: PathBuf = target_dir.join(file_name);
        if file_path.exists() {
            let content: String = fs::read_to_string(&file_path)?;
            let content: String = content
                .replace("<YEAR>", &info.year.to_string())
                .replace("<AUTHOR>", &info.author)
                .replace("<PROJECT_NAME>", &info.project);
            fs::write(&file_path, content)?;
            println!("Оновлено placeholders у файлі: {}", file_path.display());
        }
    }

    Ok(())
}
