use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::{accept_async, tungstenite::Message};
use futures_util::{StreamExt, SinkExt};
use shared::{append_event,EventContainer,Event};
use tokio::sync::{RwLock, mpsc, watch};
use std::sync::{Arc};
use std::collections::HashMap;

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

fn machine(ecs: &[EventContainer]) -> Option<EventContainer> {
  let hash_to_index: HashMap<&String, usize> = ecs
    .iter()
    .enumerate()
    .map(|(i,ec)| (&ec.curr_hash, i))
    .collect();

  let mut successors: HashMap<&String, Vec<&String>> = HashMap::new();
  for ec in ecs {
    if let Some(ref prev_hash) = ec.prev_hash {
      successors
        .entry(prev_hash)
        .or_insert_with(Vec::new)
        .push(&ec.curr_hash);
    }
  }

  for ec in ecs {
    match ec.event {
      Event::UserTextSubmission {..} => {
        let has_receipt_successor = successors
          .get(&ec.curr_hash)
          .unwrap_or(&vec![])
          .iter()
          .any(|succ_hash| {
            if let Some(&idx) = hash_to_index.get(succ_hash) {
              matches!(ecs[idx].event, Event::Receipt { .. })
            } else {
              false
            }
          });
        if !has_receipt_successor {
          let receipt = Event::Receipt {
            text: "readit".to_string()
          };
          let receipt_ec = append_event(&ec, &receipt);
          return Some(receipt_ec);
        }
      }
      _ => {}
    }
  }

  None
}

async fn handle_echo_connection(stream: TcpStream) {
    let ws_stream = match accept_async(stream).await {
        Ok(ws) => ws,
        Err(e) => {
            println!("WebSocket handshake failed: {}", e);
            return;
        }
    };
    let (mut ws_sender, mut ws_receiver) = ws_stream.split();
    let (ws_ec_sender, mut ws_ec_receiver) = mpsc::channel::<EventContainer>(10000);
    tokio::spawn(async move {
      while let Some(ec) = ws_ec_receiver.recv().await {
       let json_msg = serde_json::to_string(&ec).unwrap();
       ws_sender.send(Message::Text(json_msg)).await.unwrap();
      }
    });
    let ec_heap = Arc::new(RwLock::new(Vec::<EventContainer>::new()));
    let (manager_sender, mut manager_receiver) = mpsc::channel::<EventContainer>(10000);
    let (watch_tx, mut watch_rx) = watch::channel::<Option<EventContainer>>(None);
    
    let manager_heap = Arc::clone(&ec_heap);
    tokio::spawn(async move {
        while let Some(ec) = manager_receiver.recv().await {
            // Clone before moving into the vec
            let ec_clone = ec.clone();
            manager_heap.write().await.push(ec); 
            watch_tx.send(Some(ec_clone)).unwrap();
        }
    });
    
    let worker_heap = Arc::clone(&ec_heap);
    let worker2manager_sender = manager_sender.clone();
    tokio::spawn(async move {
        while watch_rx.changed().await.is_ok() {
            // Clone the event to avoid holding the borrow across await
            let watch_ec = watch_rx.borrow().clone();
            if let Some(watch_ec) = watch_ec {
                println!("worker watched some ec: {:?}", watch_ec);
                let worker_ec_heap = worker_heap.read().await;
                println!("worker sees {} ecs in its echeap", worker_ec_heap.len());
                let machine_output = machine(&worker_ec_heap);
                match machine_output {
                  Some(output_ec) => {
                    println!("Machine output ec: {:?}", output_ec);
                    worker2manager_sender.send(output_ec.clone()).await.unwrap();
                    ws_ec_sender.send(output_ec.clone()).await.unwrap();
                  }
                  None => {
                    println!("Machine output no ec");
                  }
                }
            }
        }  
    });
    
    
    while let Some(msg_result) = ws_receiver.next().await {
        match msg_result {
            Ok(Message::Text(text)) => {
                println!("Got text, trying to deserialize to EventContainer");
                let ec: EventContainer = serde_json::from_str(&text).unwrap();
                println!("we got an easy on the backend i think {:?}", ec);
                // Send to manager
                manager_sender.send(ec).await.unwrap();
            }
            Ok(Message::Close(_)) => break,
            Err(_) => break,
            _ => {}
        }
    }
    
    println!("Echo connection closed");
}
