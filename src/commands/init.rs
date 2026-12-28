use std::env::current_dir;
use std::path::PathBuf;

use anyhow::{Context, bail};
use structopt::StructOpt;
use toml_edit::{Document, value};

use crate::manifest::MANIFEST_FILE_NAME;

const DEFAULT_MANIFEST: &str = r#"[package]
name = "placeholder/placeholder"
version = "0.1.0"
registry = "https://github.com/UpliftGames/wally-index"
realm = "shared"

[dependencies]
"#;

/// Initialize a new Wally project.
#[derive(Debug, StructOpt)]
pub struct InitSubcommand {
    /// The path to the project to initialize. Defaults to the current
    /// directory.
    path: Option<PathBuf>,
}

impl InitSubcommand {
    pub fn run(self) -> anyhow::Result<()> {
        let path = match self.path {
            Some(path) => path,
            None => current_dir()?,
        };

        let manifest_path = path.join(MANIFEST_FILE_NAME);

        match fs_err::metadata(&manifest_path) {
            Ok(_) => bail!(
                "There is already a Wally project in this directory. Manifest file ({}) already \
                 exists.",
                MANIFEST_FILE_NAME
            ),

            Err(err) => {
                if err.kind() == std::io::ErrorKind::NotFound {
                    // Perfect! This is the state that we want
                } else {
                    bail!(
                        "Error accessing manifest file ({}): {}",
                        MANIFEST_FILE_NAME,
                        err
                    );
                }
            }
        }

        let canonical = fs_err::canonicalize(&path);
        let package_name = match &canonical {
            Ok(canonical) => canonical
                .file_name()
                .and_then(|name| name.to_str())
                .context("Folder name contained invalid Unicode")?,
            Err(_) => "unknown",
        };

        let mut doc = DEFAULT_MANIFEST
            .parse::<Document>()
            .expect("Built-in default manifest was invalid TOML");

        let full_name = format!(
            "{}/{}",
            to_valid_name(&whoami::username()),
            to_valid_name(package_name)
        );
        doc["package"]["name"] = value(full_name.clone());

        fs_err::write(manifest_path, doc.to_string())?;
        println!("Initialized project {} in {}", full_name, path.display());

        Ok(())
    }
}

/// Converts text such as a username or folder name into a valid package scope
/// or name, which can only have up to 64 lowercase letters, digits, and dashes.
fn to_valid_name(text: &str) -> String {
    let mut name = String::new();

    for char in text.to_lowercase().chars() {
        if char.is_ascii_lowercase() || char.is_ascii_digit() {
            name.push(char);
        } else if !name.is_empty() && !name.ends_with('-') {
            name.push('-');
        }
    }

    name.truncate(64);
    let name = name.trim_end_matches('-');

    if name.is_empty() {
        "placeholder".to_owned()
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::package_name::PackageName;

    #[test]
    fn valid_names_are_unchanged() {
        assert_eq!(to_valid_name("roact"), "roact");
        assert_eq!(
            to_valid_name("sisyphus-simulator-2"),
            "sisyphus-simulator-2"
        );
    }

    #[test]
    fn invalid_characters_are_replaced() {
        assert_eq!(to_valid_name("My Game"), "my-game");
        assert_eq!(to_valid_name("my_game"), "my-game");
        assert_eq!(to_valid_name("My Game (v1.2)!"), "my-game-v1-2");
        assert_eq!(to_valid_name(".hidden"), "hidden");
    }

    #[test]
    fn names_are_never_empty() {
        assert_eq!(to_valid_name(""), "placeholder");
        assert_eq!(to_valid_name("___"), "placeholder");
        assert_eq!(to_valid_name("ゲーム"), "placeholder");
    }

    #[test]
    fn names_are_always_valid() {
        let long = "a".repeat(100);
        let long_with_dash = format!("{}_b", "a".repeat(63));

        for text in ["José's Game", "a/b", &long, &long_with_dash] {
            let name = to_valid_name(text);
            PackageName::new(name.clone(), name).unwrap();
        }
    }
}
