use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use futures_util::{SinkExt, StreamExt};
use shared::EventContainer;

#[tokio::main]
async fn main() {
    println!("starting echo server");
    let listener = TcpListener::bind("127.0.0.1:8005").await.unwrap();
    println!("echo server listening on 127.0.0.1:8005");
    
    loop {
        let result = listener.accept().await;
        match result {
            Ok((stream, addr)) => {
                println!("New connection from: {}", addr);
                tokio::spawn(handle_echo_connection(stream));
            }
            Err(e) => {
                println!("Error accepting connection {}", e);
                break;
            }
        }
    }
}

async fn handle_echo_connection(stream: TcpStream) {
    let mut ec_heap: Vec<EventContainer> = Vec::new();

    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            println!("WebSocket handshake failed: {}", e);
            return;
        }
    };
    
    let (sender, mut receiver) = ws_stream.split();
    
    while let Some(msg_result) = receiver.next().await {
        match msg_result {
            Ok(Message::Text(text)) => {
                println!("Got text, trying to deserialize to EventContainer");
                let ec: EventContainer = serde_json::from_str(&text).unwrap();
                println!("we got an easy on the backend i think {:?}", ec);
                ec_heap.push(ec);
                println!("now ec_heap has {}", ec_heap.len());
            }
            Ok(Message::Close(_)) => break,
            Err(_) => break,
            _ => {}
        }
    }
    
    println!("Echo connection closed");
}
