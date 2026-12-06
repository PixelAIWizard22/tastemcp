#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tastemcp::server::run().await
}
