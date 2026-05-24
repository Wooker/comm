use clap::{Parser, Subcommand};
use comm::{Cmd, handlers};

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
    #[arg(short)]
    debug: bool,
}

fn main() {
    let cli = Cli::parse();
    if cli.debug {
        println!("{:?}", cli);
    }

    match cli.cmd {
        Cmd::Invoke(args) => match handlers::invoke::handle(args){_=>{}},
        Cmd::Listen(args) => handlers::listen::handle(args),
        Cmd::KernelVersion(args) => handlers::kernel_version::handle(args),
    }
}
