#![allow(dead_code)]

mod args;
mod commands;
mod error;
mod ui;

use anyhow::Result;
use clap::Parser;
use std::borrow::Cow;

fn main() -> Result<()> {
    // Parse arguments
    let cli = args::Cli::parse();

    // Dispatcher: Pattern Matching over Subcommand enum
    match cli.command {
        args::Command::Init(init_args) => {
            commands::init::run(cli.no_color, Cow::Owned(init_args.path))
        }
        args::Command::Add(_) => todo!("Implement add command"),
        args::Command::Query(_) => todo!("Implement query command"),
        args::Command::Viz(_) => todo!("Implement viz command"),
        args::Command::Config(_) => todo!("Implement config command"),
    }
}
