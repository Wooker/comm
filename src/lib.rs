use clap::Subcommand;

use crate::handlers::{invoke::InvokeArgs, kernel_version::KernelVersionArgs, listen::ListenArgs};

pub mod handlers;

#[derive(Subcommand, Debug)]
pub enum Cmd {
    Invoke(InvokeArgs),
    KernelVersion(KernelVersionArgs),
    Listen(ListenArgs),
}
