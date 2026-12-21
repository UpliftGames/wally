use std::env::current_dir;
use std::path::PathBuf;

use anyhow::{Context, bail};
use serde_json::json;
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

const PROJECT_FILE_NAME: &str = "default.project.json";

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

        let full_name = format!("{}/{}", whoami::username(), package_name)
            .to_lowercase()
            .replace(" ", "-");
        doc["package"]["name"] = value(full_name.clone());

        fs_err::write(manifest_path, doc.to_string())?;
        println!("Initialized project {} in {}", full_name, path.display());

        // Rojo needs a project file to build or serve the package, so create
        // one that points at `src`, the same layout Wally packages use. An
        // existing project file is left alone.
        let project_path = path.join(PROJECT_FILE_NAME);
        if !project_path.exists() {
            let project = json!({
                "name": package_name.to_lowercase().replace(" ", "-"),
                "tree": {
                    "$path": "src"
                }
            });

            fs_err::write(
                &project_path,
                serde_json::to_string_pretty(&project)? + "\n",
            )?;
            println!("Created {}", PROJECT_FILE_NAME);
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn creates_project_file() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("My Package");
        fs_err::create_dir(&path).unwrap();

        InitSubcommand {
            path: Some(path.clone()),
        }
        .run()
        .unwrap();

        assert!(path.join(MANIFEST_FILE_NAME).exists());

        let contents = fs_err::read_to_string(path.join(PROJECT_FILE_NAME)).unwrap();
        let project: serde_json::Value = serde_json::from_str(&contents).unwrap();
        assert_eq!(
            project,
            json!({
                "name": "my-package",
                "tree": {
                    "$path": "src"
                }
            })
        );
    }

    #[test]
    fn keeps_existing_project_file() {
        let dir = tempdir().unwrap();
        let existing = "{\"name\": \"existing\", \"tree\": {\"$path\": \"lib\"}}";
        fs_err::write(dir.path().join(PROJECT_FILE_NAME), existing).unwrap();

        InitSubcommand {
            path: Some(dir.path().to_owned()),
        }
        .run()
        .unwrap();

        assert!(dir.path().join(MANIFEST_FILE_NAME).exists());
        assert_eq!(
            fs_err::read_to_string(dir.path().join(PROJECT_FILE_NAME)).unwrap(),
            existing
        );
    }
}
