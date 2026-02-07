use clap::{Parser, Subcommand};

mod handlers;

use handlers::invoke::InvokeArgs;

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
}

fn main() {
    let cli = Cli::parse();
    if cli.debug {
        println!("{:?}", cli);
    }

    match cli.cmd {
        Cmd::Invoke(args) => handlers::invoke::handle(args),
    }
}
