use wasm_bindgen::prelude::*;
use std::cell::RefCell;
use shared::{Event, EventContainer, make_root_container, append_event}; 

use console_error_panic_hook;
use wasm_bindgen_futures::JsFuture;
use web_sys::{Request, RequestInit, RequestMode, Response};



#[wasm_bindgen]
pub async fn sync_events_to_backend() -> Result<String, JsValue> {
    web_sys::console::log_1(&"trying to sync".into());
    
    let event_list = EC_HEAP.with(|list| list.borrow().clone());
    
    web_sys::console::log_1(&format!("syncing {} events", event_list.len()).into());
    
    let json_string = serde_json::to_string(&event_list).unwrap();
    web_sys::console::log_1(&format!("JSON being sent: {}", json_string).into());
    
    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(RequestMode::Cors);
    opts.set_body(&JsValue::from_str(&json_string));
    
    let request = Request::new_with_str_and_init("http://127.0.0.1:3000/events", &opts)?;
    request.headers().set("Content-Type", "application/json")?;
    
    let window = web_sys::window().unwrap();
    let resp_value = JsFuture::from(window.fetch_with_request(&request)).await?;
    let resp: Response = resp_value.dyn_into().unwrap();
    let text = JsFuture::from(resp.text()?).await?;
    
    Ok(text.as_string().unwrap())
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}

thread_local! {
  static EC_HEAP: RefCell<Vec<EventContainer>> = RefCell::new(vec![]);
}

#[wasm_bindgen]
pub fn create_event_json() -> String {
    let event = Event::StartEvent { text: "heyo".into(), age: 32 };
    let container = make_root_container(&event);
    serde_json::to_string(&container).unwrap()
}

#[wasm_bindgen]
pub fn add_user_submission(text: String) -> String {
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
pub fn get_event_list() -> String {
  EC_HEAP.with(|list| serde_json::to_string(&*list.borrow()).unwrap())
}
