use clap::Subcommand;

use crate::handlers::{invoke::InvokeArgs, kernel_version::KernelVersionArgs};

pub mod handlers;

#[derive(Subcommand, Debug)]
pub enum Cmd {
    Invoke(InvokeArgs),
    KernelVersion(KernelVersionArgs),
}
