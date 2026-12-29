mod cli;
mod docker;
use clap::Parser;
use cli::{Cli, ListCommands};
use docker::DockerClient;

#[tokio::main]
async fn main() {
    let args = Cli::parse();

    match &args.command {
        cli::Commands::List { list_command } => {
            let docker_client = match DockerClient::new() {
                Ok(client) => client,
                Err(error) => {
                    eprintln!("Failed to connect to Docker: {error}");
                    return;
                }
            };

            match list_command {
                ListCommands::Containers { all: _ } => {
                    match docker_client.list_containers().await {
                        Ok(containers) => {
                            for container in containers {
                                println!(
                                    "{}\t{}\t{}",
                                    container.id.unwrap_or_default(),
                                    container.image.unwrap_or_default(),
                                    container.status.unwrap_or_default()
                                );
                            }
                        }
                        Err(error) => eprintln!("Error listing containers: {error}"),
                    }
                }
                ListCommands::Images => match docker_client.list_images().await {
                    Ok(images) => {
                        for image in images {
                            println!("{}\t{}", image.id, image.repo_tags.join(", "));
                        }
                    }
                    Err(error) => eprintln!("Error listing images: {error}"),
                },
            }
        }
        cli::Commands::Start { container_name } => {
            let docker_client = match DockerClient::new() {
                Ok(client) => client,
                Err(error) => {
                    eprintln!("Failed to connect to Docker: {error}");
                    return;
                }
            };

            // Handle start command
            println!("Starting container with ID or name: {}", container_name);
            match docker_client.start_container(container_name).await {
                Ok(_) => println!("Container {} started successfully.", container_name),
                Err(error) => eprintln!("Error starting container {}: {}", container_name, error),
            }
        }

        cli::Commands::Stop { container_name } => {
            let docker_client = match DockerClient::new() {
                Ok(client) => client,
                Err(error) => {
                    eprintln!("Failed to connect to Docker: {error}");
                    return;
                }
            };

            // Handle stop command
            println!("Stopping container with ID or name: {}", container_name);
            match docker_client.stop_container(container_name).await {
                Ok(_) => println!("Container {} stopped successfully.", container_name),
                Err(error) => eprintln!("Error stopping container {}: {}", container_name, error),
            }
        }

        cli::Commands::Pull { image_name } => {
            let docker_client = match DockerClient::new() {
                Ok(client) => client,
                Err(error) => {
                    eprintln!("Failed to connect to Docker: {error}");
                    return;
                }
            };

            // Handle pull command
            println!("Pulling image: {}", image_name);
            match docker_client.pull_image(image_name).await {
                Ok(_) => println!("Image {} pulled successfully.", image_name),
                Err(error) => eprintln!("Error pulling image {}: {}", image_name, error),
            }
        }
    }
}
