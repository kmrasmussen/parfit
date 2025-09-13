use wasm_bindgen::prelude::*;
use std::cell::RefCell;
use shared::{Event, EventContainer, make_root_container, append_event}; 
use console_error_panic_hook;
use web_sys::{WebSocket, MessageEvent};

thread_local! {
    static EC_HEAP: RefCell<Vec<EventContainer>> = RefCell::new(vec![]);
    static WS_CONNECTION: RefCell<Option<WebSocket>> = RefCell::new(None);
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}

pub fn add_ec_to_local_heap(ec: EventContainer) -> Result<(), JsValue> {
    EC_HEAP.with(|list| {
        let mut list = list.borrow_mut();
        list.push(ec.clone());
        Ok(())
    })
}

#[wasm_bindgen]
pub fn connect_websocket(url: String) -> Result<(), JsValue> {
    web_sys::console::log_1(&format!("Connecting to WebSocket: {}", url).into());
    
    let ws = WebSocket::new(&url)?;
    
    // Message handler
    let onmessage_callback = Closure::wrap(Box::new(move |e: MessageEvent| {
        if let Ok(msg) = e.data().dyn_into::<js_sys::JsString>() {
            web_sys::console::log_1(&format!("WebSocket received: {}", msg).into());
            let msg_str = msg.as_string().unwrap();
            let ec: EventContainer = serde_json::from_str(&msg_str).unwrap();
            web_sys::console::log_1(&format!("it was an ec: {:?}", ec).into());
            match add_ec_to_local_heap(ec) {
              Ok(()) => {
                web_sys::console::log_1(&"Successfully added EC to heap".into());
              }
              Err(e) => {
                web_sys::console::log_1(&format!("Failed to add EC to heap: {:?}", e).into());
              }
            }
        }
    }) as Box<dyn FnMut(MessageEvent)>);
    ws.set_onmessage(Some(onmessage_callback.as_ref().unchecked_ref()));
    onmessage_callback.forget();
    
    // Store the connection
    WS_CONNECTION.with(|conn| {
        *conn.borrow_mut() = Some(ws);
    });
    
    web_sys::console::log_1(&"WebSocket connection initiated".into());
    Ok(())
}

#[wasm_bindgen]
pub fn send_websocket_message(message: String) -> Result<(), JsValue> {
    WS_CONNECTION.with(|conn| {
        if let Some(ws) = &*conn.borrow() {
            web_sys::console::log_1(&format!("Sending: {}", message).into());
            ws.send_with_str(&message)
        } else {
            web_sys::console::log_1(&"No WebSocket connection".into());
            Err(JsValue::from_str("No WebSocket connection"))
        }
    })
}

#[wasm_bindgen]
pub fn send_latest_event() -> Result<(), JsValue> {
    let message = EC_HEAP.with(|list| {
        let list = list.borrow();
        if let Some(latest_ec) = list.last() {
            serde_json::to_string(latest_ec).map_err(|e| JsValue::from_str(&e.to_string()))
        } else {
            Err(JsValue::from_str("No events in heap"))
        }
    })?;
    
    WS_CONNECTION.with(|conn| {
        if let Some(ws) = &*conn.borrow() {
            web_sys::console::log_1(&format!("Sending latest EC: {}", message).into());
            ws.send_with_str(&message)
        } else {
            web_sys::console::log_1(&"No WebSocket connection".into());
            Err(JsValue::from_str("No WebSocket connection"))
        }
    })
}

#[wasm_bindgen]
pub fn add_user_submission_local_heap(text: String) -> String {
    let event = Event::UserTextSubmission { text };
    let container = EC_HEAP.with(|list| {
      let mut list = list.borrow_mut();
      let new_container = if let Some(prev) = list.last() {
        append_event(prev, &event)
      } else {
        make_root_container(&event)
      };
      list.push(new_container.clone());
      new_container
    });
    serde_json::to_string(&container).unwrap()
}

#[wasm_bindgen]
pub fn request_nonstreaming_assistant_message() -> String {
    let event = Event::RequestNonstreamingAssistantMessage { };
    let container = EC_HEAP.with(|list| {
      let mut list = list.borrow_mut();
      let new_container = if let Some(prev) = list.last() {
        append_event(prev, &event)
      } else {
        make_root_container(&event)
      };
      list.push(new_container.clone());
      new_container
    });
    serde_json::to_string(&container).unwrap()
}


#[wasm_bindgen]
pub fn get_event_list() -> String {
  EC_HEAP.with(|list| serde_json::to_string(&*list.borrow()).unwrap())
}
