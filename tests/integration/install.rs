use super::temp_project::TempProject;
use libwally::{Args, GlobalOptions, InstallSubcommand, Subcommand, git_util};
use std::path::Path;
use std::process::{Command, Stdio};
use tempfile::tempdir;
use url::Url;

#[test]
fn minimal() {
    run_install_test("minimal");
}

#[test]
fn one_dependency() {
    run_install_test("one-dependency");
}

#[test]
fn transitive_dependency() {
    run_install_test("transitive-dependency");
}

#[test]
fn private_with_public_dependency() {
    run_install_test("private-with-public-dependency");
}

#[test]
fn dev_dependency() {
    run_install_test("dev-dependency");
}

#[test]
fn dev_dependency_also_required_as_non_dev() {
    run_install_test("dev-dependency-also-required-as-non-dev");
}

#[test]
fn cross_realm_dependency() {
    run_install_test("cross-realm-dependency");
}

#[test]
fn cross_realm_explicit_dependency() {
    run_install_test("cross-realm-explicit-dependency");
}

#[test]
fn manifest_links() {
    run_install_test("manifest-links");
}

/// Installs running at the same time in separate processes share one index
/// checkout, so they have to take turns creating and updating it.
#[test]
#[cfg_attr(windows, ignore = "cache directory can't be redirected on Windows")]
fn concurrent_installs() {
    let registry = tempdir().unwrap();
    fs_err::write(
        registry.path().join("config.json"),
        r#"{"api":"http://localhost"}"#,
    )
    .unwrap();
    git_util::init_test_repo(registry.path()).unwrap();
    let registry_url = Url::from_directory_path(registry.path()).unwrap();

    let home = tempdir().unwrap();
    let source_project = Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/test-projects/minimal"
    ));

    let projects: Vec<_> = (0..6)
        .map(|_| {
            let project = TempProject::new(source_project).unwrap();
            let manifest_path = project.path().join("wally.toml");
            let manifest = fs_err::read_to_string(&manifest_path)
                .unwrap()
                .replace("test-registries/primary-registry", registry_url.as_str());
            fs_err::write(&manifest_path, manifest).unwrap();
            project
        })
        .collect();

    // The first round clones the index and the second one updates it.
    for _ in 0..2 {
        let installs: Vec<_> = projects
            .iter()
            .map(|project| {
                Command::new(env!("CARGO_BIN_EXE_wally"))
                    .arg("install")
                    .arg("--project-path")
                    .arg(project.path())
                    .env("HOME", home.path())
                    .env("XDG_CACHE_HOME", home.path().join(".cache"))
                    .stdout(Stdio::null())
                    .stderr(Stdio::piped())
                    .spawn()
                    .unwrap()
            })
            .collect();

        for child in installs {
            let output = child.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

fn run_install_test(name: &str) -> TempProject {
    let source_project =
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/test-projects",)).join(name);

    let project = TempProject::new(&source_project).unwrap();

    let args = Args {
        global: GlobalOptions {
            test_registry: true,
            ..Default::default()
        },
        subcommand: Subcommand::Install(InstallSubcommand {
            project_path: project.path().to_owned(),
        }),
    };

    args.run().unwrap();

    assert_dir_snapshot!(project.path());
    project
}
