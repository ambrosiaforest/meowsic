use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{HtmlInputElement, RequestInit, Response};

fn document() -> web_sys::Document {
    web_sys::window().unwrap().document().unwrap()
}

fn set_status(msg: &str) {
    if let Some(el) = document().get_element_by_id("status") {
        el.set_text_content(Some(msg));
    }
}

#[wasm_bindgen(start)]
pub fn start() {
    let button = document().get_element_by_id("download").unwrap();

    let on_click = Closure::<dyn FnMut()>::new(|| {
        spawn_local(async {
            if let Err(e) = handle_download().await {
                set_status(&format!("error: {e:?}"));
            }
        });
    });

    button
        .add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())
        .unwrap();
    on_click.forget();
}

async fn handle_download() -> Result<(), JsValue> {
    let input: HtmlInputElement = document().get_element_by_id("url").unwrap().dyn_into()?;
    let url = input.value();

    if url.trim().is_empty() {
        set_status("enter a URL first");
        return Ok(());
    }

    set_status("downloading...");

    let opts = RequestInit::new();
    opts.set_method("POST");
    opts.set_body(&JsValue::from_str(url.trim()));

    let window = web_sys::window().unwrap();
    let resp: Response = JsFuture::from(window.fetch_with_str_and_init("/download", &opts))
        .await?
        .dyn_into()?;

    let text = JsFuture::from(resp.text()?).await?;
    set_status(&text.as_string().unwrap_or_default());

    Ok(())
}
