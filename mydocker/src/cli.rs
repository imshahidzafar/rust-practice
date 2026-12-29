use clap::{Parser, Subcommand};

// top level CLI parser
#[derive(Parser)]
#[command(name = "mydocker", about = "a minimal Docker cli in rust")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

/// enumeration of all the subcommands
#[derive(Subcommand)]
pub enum Commands {
    /// List all containers
    List {
        // subcommand for list containers
        #[command(subcommand)]
        list_command: ListCommands,
    },
    /// Start a container
    Start {
        #[arg(short, long, help = "Container ID or name")]
        container_name: String,
    },
    // stop a container
    Stop {
        #[arg(short, long, help = "Container ID or name")]
        container_name: String,
    },
    // pull an image
    Pull {
        #[arg(short, long, help = "Image name")]
        image_name: String,
    },
}

// enumeration of all the subcommands for list
#[derive(Subcommand)]
pub enum ListCommands {
    /// List all containers
    Containers {
        #[arg(short, long, help = "List all containers")]
        all: bool,
    },
    /// list all images
    Images,
}
