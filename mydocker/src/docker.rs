use bollard::Docker;
use bollard::errors::Error;
use bollard::models::{ContainerSummary, ImageSummary};
use bollard::query_parameters::{
    CreateImageOptionsBuilder, ListContainersOptionsBuilder, ListImagesOptionsBuilder,
};
use futures_util::TryStreamExt;

pub struct DockerClient {
    docker: Docker,
}

impl DockerClient {
    pub fn new() -> Result<Self, Error> {
        let docker =
            Docker::connect_with_unix("/var/run/docker.sock", 5, &bollard::API_DEFAULT_VERSION)?;
        Ok(Self { docker })
    }

    pub async fn list_containers(&self) -> Result<Vec<ContainerSummary>, Error> {
        let options = ListContainersOptionsBuilder::default().all(true).build();
        self.docker.list_containers(Some(options)).await
    }

    pub async fn list_images(&self) -> Result<Vec<ImageSummary>, Error> {
        let options = ListImagesOptionsBuilder::default().all(true).build();
        self.docker.list_images(Some(options)).await
    }

    pub async fn start_container(&self, container_name: &str) -> Result<(), Error> {
        self.docker.start_container(container_name, None).await?;
        Ok(())
    }

    pub async fn stop_container(&self, container_name: &str) -> Result<(), Error> {
        self.docker.stop_container(container_name, None).await?;
        Ok(())
    }

    pub async fn pull_image(&self, image_name: &str) -> Result<(), Error> {
        let options = CreateImageOptionsBuilder::default()
            .from_image(image_name)
            .build();
        let mut stream = self.docker.create_image(Some(options), None, None);
        while let Some(_output) = stream.try_next().await? {}
        Ok(())
    }
}
