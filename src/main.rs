use rust_api::application::app;

#[tokio::main]
async fn main() {
    app::run().await;
}