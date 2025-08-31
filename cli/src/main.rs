pub mod args;
pub mod commands;
pub mod templates;
pub mod utils;

use args::{Args, Commands, GenerateSubCommands};

use clap::Parser;

fn main() {
    let args = Args::parse();

    match args.commands {
        Some(command) => match command {
            Commands::OpenapiRenameEntities => {
                commands::openapi_rename_entities::process();
            }
            Commands::Generate { generate } => match generate {
                GenerateSubCommands::Module { name } => {
                    commands::generate_crud::generate_crud_module(name, false);
                }
                GenerateSubCommands::Lib { name } => {
                    commands::generate_crud::generate_crud_module(name, true);
                }
            },
        },
        None => {}
    }
}
