
use clap::{Parser, Subcommand};


#[derive(Parser, Debug)]
#[command(version = "0.1", long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub commands: Option<Commands>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    OpenapiRenameEntities,
    Generate {
        #[command(subcommand)]
        generate: GenerateSubCommands,
        /*name: String*/
    },
}
#[derive(Subcommand, Debug)]
pub enum GenerateSubCommands {
    Module { name: String },
    Lib { name: String },
}
