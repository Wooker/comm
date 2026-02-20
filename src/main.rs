use clap::{Parser, Subcommand};

mod handlers;

use handlers::invoke::InvokeArgs;

use crate::handlers::kernel_version::KernelVersionArgs;

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
    #[arg(short)]
    debug: bool,
}

#[derive(Subcommand, Debug)]
enum Cmd {
    Invoke(InvokeArgs),
    KernelVersion(KernelVersionArgs),
}

fn main() {
    let cli = Cli::parse();
    if cli.debug {
        println!("{:?}", cli);
    }

    match cli.cmd {
        Cmd::Invoke(args) => handlers::invoke::handle(args),
        Cmd::KernelVersion(args) => handlers::kernel_version::handle(args),
    }
}
