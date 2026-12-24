mod init;
mod install;
mod login;
mod logout;
mod manifest_to_json;
mod package;
mod publish;
mod search;
mod update;
mod utils;

pub use init::InitSubcommand;
pub use install::InstallSubcommand;
pub use login::LoginSubcommand;
pub use logout::LogoutSubcommand;
pub use manifest_to_json::ManifestToJsonSubcommand;
pub use package::PackageSubcommand;
pub use publish::PublishSubcommand;
pub use search::SearchSubcommand;
pub use update::{PackageSpec, UpdateSubcommand};

use structopt::StructOpt;

#[derive(Debug, StructOpt)]
#[structopt(about = env!("CARGO_PKG_DESCRIPTION"))]
pub struct Args {
    #[structopt(flatten)]
    pub global: GlobalOptions,

    #[structopt(subcommand)]
    pub subcommand: Subcommand,
}

impl Args {
    pub fn run(self) -> anyhow::Result<()> {
        match self.subcommand {
            Subcommand::Publish(subcommand) => subcommand.run(self.global),
            Subcommand::Init(subcommand) => subcommand.run(self.global),
            Subcommand::Login(subcommand) => subcommand.run(self.global),
            Subcommand::Logout(subcommand) => subcommand.run(),
            Subcommand::Update(subcommand) => subcommand.run(self.global),
            Subcommand::Search(subcommand) => subcommand.run(),
            Subcommand::Package(subcommand) => subcommand.run(),
            Subcommand::Install(subcommand) => subcommand.run(self.global),
            Subcommand::ManifestToJson(subcommand) => subcommand.run(),
        }
    }
}

/// Options that apply to all subcommands for the CLI.
#[derive(Debug, StructOpt)]
pub struct GlobalOptions {
    /// Enable more verbose logging. Can be specified multiple times to increase
    /// verbosity further.
    #[structopt(global = true, parse(from_occurrences), long = "verbose", short)]
    pub verbosity: u8,

    /// Suppress informational output, such as progress bars and status
    /// messages. Errors are still printed, as is output requested by a
    /// command, such as search results. Takes precedence over --verbose.
    #[structopt(global = true, long = "silent")]
    pub silent: bool,

    /// Flag to indidate if we will be using a test registry. Usable only by tests.
    #[structopt(skip)]
    pub test_registry: bool,

    /// Specify if the package index should be temporary (to prevent multiple use conflicts). Usable only by tests.
    #[structopt(skip)]
    pub use_temp_index: bool,

    /// Specify if a specific auth token should be provided. Usable only by tests.
    #[structopt(skip)]
    pub check_token: Option<String>,
}

impl Default for GlobalOptions {
    fn default() -> Self {
        Self {
            verbosity: 0,
            silent: false,
            test_registry: false,
            use_temp_index: false,
            check_token: None,
        }
    }
}

impl GlobalOptions {
    /// The `env_logger` filter for these options.
    ///
    /// Silent mode keeps error-level logging so that errors are still
    /// reported while informational messages are hidden.
    pub fn log_filter(&self) -> &'static str {
        if self.silent {
            "libwally=error"
        } else {
            match self.verbosity {
                0 => "libwally=info",
                1 => "libwally=debug",
                2 => "libwally=trace",
                _ => "trace",
            }
        }
    }
}

#[derive(Debug, StructOpt)]
pub enum Subcommand {
    Init(InitSubcommand),
    Install(InstallSubcommand),
    Update(UpdateSubcommand),
    Publish(PublishSubcommand),
    Login(LoginSubcommand),
    Logout(LogoutSubcommand),
    Search(SearchSubcommand),
    Package(PackageSubcommand),
    ManifestToJson(ManifestToJsonSubcommand),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_defaults_to_false() {
        let args = Args::from_iter_safe(["wally", "install"]).unwrap();
        assert!(!args.global.silent);
    }

    #[test]
    fn silent_before_subcommand() {
        let args = Args::from_iter_safe(["wally", "--silent", "install"]).unwrap();
        assert!(args.global.silent);
    }

    #[test]
    fn silent_after_subcommand() {
        let args = Args::from_iter_safe(["wally", "install", "--silent"]).unwrap();
        assert!(args.global.silent);
    }

    #[test]
    fn silent_takes_precedence_over_verbose() {
        // structopt cannot enforce a conflict between global flags given on
        // different sides of the subcommand, so silent wins instead.
        for argv in [
            ["wally", "--silent", "-v", "install"],
            ["wally", "-v", "install", "--silent"],
        ] {
            let args = Args::from_iter_safe(argv).unwrap();
            assert!(args.global.silent);
            assert_eq!(args.global.log_filter(), "libwally=error");
        }
    }

    #[test]
    fn log_filter_silent_keeps_errors() {
        let global = GlobalOptions {
            silent: true,
            ..Default::default()
        };
        assert_eq!(global.log_filter(), "libwally=error");
    }

    #[test]
    fn log_filter_verbosity_unchanged() {
        for (verbosity, expected) in [
            (0, "libwally=info"),
            (1, "libwally=debug"),
            (2, "libwally=trace"),
            (3, "trace"),
        ] {
            let global = GlobalOptions {
                verbosity,
                ..Default::default()
            };
            assert_eq!(global.log_filter(), expected);
        }
    }
}
