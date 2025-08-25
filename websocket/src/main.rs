use tokio::net::TcpListener;
use tokio_tungstenite::accept_async;
use futures_util::{StreamExt, SinkExt};

#[tokio::main]
async fn main() {
    // Start TCP server at localhost:8080
    let listener = TcpListener::bind("127.0.0.1:8080")
        .await
        .expect("Failed to bind");

    println!("🚀 WebSocket server running on ws://127.0.0.1:8080");

    // Accept incoming connections
    while let Ok((stream, _)) = listener.accept().await {
        tokio::spawn(async move {
            let ws_stream = accept_async(stream)
                .await
                .expect("Failed to accept WebSocket");

            println!("✅ New WebSocket connection");

            let (mut write, mut read) = ws_stream.split();

            // Echo back any received messages
            while let Some(msg) = read.next().await {
                match msg {
                    Ok(msg) => {
                        println!("📩 Received: {:?}", msg);
                        if write.send(msg).await.is_err() {
                            println!("⚠️ Failed to send message back");
                            break;
                        }
                    }
                    Err(e) => {
                        println!("❌ Error: {}", e);
                        break;
                    }
                }
            }
        });
    }
}
