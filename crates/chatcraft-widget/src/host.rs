//! The Matrix widget API: messages between this page and the client around it.
//! <https://github.com/matrix-org/matrix-widget-api>

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
};

use futures_channel::oneshot;
use js_sys::{JSON, Object, Reflect, Uint8Array};
use serde_json::{Value, json};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Blob, MessageEvent, Window};

/// The error when the server refuses something for good.
pub const FORBIDDEN: &str = "You may not do this in this room";

type Heard = Box<dyn Fn(&str, Value)>;

pub struct Host {
    client: Window,
    /// Only messages from and to this address count.
    origin: String,
    widget_id: String,
    /// What this page asks to see and send.
    wishes: Vec<String>,
    waiting: RefCell<HashMap<String, oneshot::Sender<JsValue>>>,
    count: Cell<u32>,
    heard: Heard,
}

fn get(of: &JsValue, key: &str) -> JsValue {
    Reflect::get(of, &key.into()).unwrap_or(JsValue::UNDEFINED)
}

fn set(of: &JsValue, key: &str, value: &JsValue) {
    let _ = Reflect::set(of, &key.into(), value);
}

fn to_js(value: &Value) -> JsValue {
    JSON::parse(&value.to_string()).unwrap_or(JsValue::NULL)
}

fn from_js(value: &JsValue) -> Value {
    let text = JSON::stringify(value).ok().and_then(|s| s.as_string()).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

impl Host {
    /// Start listening. `heard` gets every action of the client that needs no
    /// particular answer.
    pub fn connect(wishes: Vec<String>, heard: impl Fn(&str, Value) + 'static) -> Option<Rc<Self>> {
        let window = web_sys::window()?;
        let client = window.parent().ok()??;
        let search = web_sys::UrlSearchParams::new_with_str(&window.location().search().ok()?).ok()?;
        let origin = web_sys::Url::new(&search.get("parentUrl")?).ok()?.origin();
        let host = Rc::new(Host {
            client,
            origin,
            widget_id: search.get("widgetId")?,
            wishes,
            waiting: RefCell::default(),
            count: Cell::new(0),
            heard: Box::new(heard),
        });
        let this = host.clone();
        let listener = Closure::<dyn Fn(MessageEvent)>::new(move |e: MessageEvent| this.receive(&e));
        window.add_event_listener_with_callback("message", listener.as_ref().unchecked_ref()).ok()?;
        // Listens for as long as the page is open.
        listener.forget();
        // widget.js now hands over what came earlier.
        set(&window, "chatcraftListens", &true.into());
        Some(host)
    }

    fn receive(&self, event: &MessageEvent) {
        let from_client = event.source().is_some_and(|s| JsValue::from(s) == JsValue::from(self.client.clone()));
        let message = event.data();
        if !from_client || event.origin() != self.origin || get(&message, "widgetId").as_string().as_ref() != Some(&self.widget_id) {
            return;
        }
        let id = get(&message, "requestId").as_string().unwrap_or_default();
        match get(&message, "api").as_string().as_deref() {
            Some("fromWidget") if !get(&message, "response").is_undefined() => {
                if let Some(waiting) = self.waiting.borrow_mut().remove(&id) {
                    let _ = waiting.send(get(&message, "response"));
                }
            }
            Some("toWidget") if get(&message, "response").is_undefined() => {
                let action = get(&message, "action").as_string().unwrap_or_default();
                let answer = match action.as_str() {
                    "capabilities" => json!({ "capabilities": self.wishes }),
                    "supported_api_versions" => json!({ "supported_versions": [
                        "0.0.1", "0.0.2", "org.matrix.msc2762", "org.matrix.msc2762_update_state",
                        "org.matrix.msc2876", "org.matrix.msc3869", "org.matrix.msc4039",
                    ] }),
                    _ => json!({}),
                };
                let reply = Object::assign(&Object::new(), message.unchecked_ref());
                set(&reply, "response", &to_js(&answer));
                let _ = self.client.post_message(&reply, &self.origin);
                (self.heard)(&action, from_js(&get(&message, "data")));
            }
            _ => {}
        }
    }

    async fn call(&self, action: &str, data: JsValue) -> Result<JsValue, String> {
        self.count.set(self.count.get() + 1);
        let id = format!("inventory-{}", self.count.get());
        let message = Object::new();
        for (key, value) in [("api", "fromWidget"), ("widgetId", &self.widget_id), ("requestId", &id), ("action", action)] {
            set(&message, key, &value.into());
        }
        set(&message, "data", &data);
        let (tx, rx) = oneshot::channel();
        self.waiting.borrow_mut().insert(id, tx);
        self.client.post_message(&message, &self.origin).map_err(|_| "cannot reach the Matrix client")?;
        let answer = rx.await.map_err(|_| "the Matrix client gave no answer")?;
        let error = get(&answer, "error");
        let code = get(&get(&get(&error, "matrix_api_error"), "response"), "errcode").as_string();
        match get(&error, "message").as_string() {
            Some(_) if code.as_deref() == Some("M_FORBIDDEN") => Err(FORBIDDEN.into()),
            Some(error) => Err(error),
            None => Ok(answer),
        }
    }

    pub async fn request(&self, action: &str, data: Value) -> Result<Value, String> {
        Ok(from_js(&self.call(action, to_js(&data)).await?))
    }

    /// Send an event into the room and return its id. The client encrypts it
    /// if the room is encrypted; state events stay readable for the server.
    pub async fn send(&self, kind: &str, state_key: Option<&str>, content: Value) -> Result<String, String> {
        let mut data = json!({ "type": kind, "content": content });
        if let Some(key) = state_key {
            data["state_key"] = key.into();
        }
        let answer = self.request("send_event", data).await?;
        answer["event_id"].as_str().map(str::to_owned).ok_or_else(|| "the Matrix client did not confirm the change".into())
    }

    pub async fn upload(&self, data: &[u8]) -> Result<String, String> {
        let parts = js_sys::Array::of1(&Uint8Array::from(data));
        let blob = Blob::new_with_u8_array_sequence(&parts).map_err(|_| "cannot prepare the file")?;
        let request = Object::new();
        set(&request, "file", &blob);
        let answer = self.call("org.matrix.msc4039.upload_file", request.into()).await?;
        get(&answer, "content_uri").as_string().ok_or_else(|| "the upload failed".into())
    }

    pub async fn download(&self, address: &str) -> Result<Vec<u8>, String> {
        let request = Object::new();
        set(&request, "content_uri", &address.into());
        let answer = self.call("org.matrix.msc4039.download_file", request.into()).await?;
        let blob: Blob = get(&answer, "file").dyn_into().map_err(|_| "the download failed")?;
        let buffer = JsFuture::from(blob.array_buffer()).await.map_err(|_| "the download failed")?;
        Ok(Uint8Array::new(&buffer).to_vec())
    }
}
