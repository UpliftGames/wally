use std::process::exit;

use structopt::StructOpt;

use libwally::Args;

fn main() {
    let args = Args::from_args();

    // In silent mode the flag wins over RUST_LOG, otherwise an environment
    // filter could re-enable the informational logging it hides.
    let mut log_builder = if args.global.silent {
        let mut builder = env_logger::Builder::new();
        builder.parse_filters(args.global.log_filter());
        builder
    } else {
        let log_env = env_logger::Env::default().default_filter_or(args.global.log_filter());
        env_logger::Builder::from_env(log_env)
    };

    log_builder
        .format_module_path(false)
        .format_timestamp(None)
        // Indent following lines equal to the log level label, like `[ERROR] `
        .format_indent(Some(8))
        .init();

    if let Err(err) = args.run() {
        eprintln!("{:?}", err);
        exit(1);
    }
}
