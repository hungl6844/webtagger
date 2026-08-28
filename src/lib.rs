mod shims;

use js_sys::Uint8Array;
use multitag::{data::Picture, Tag};
use serde::Deserialize;
use std::io::Cursor;
use wasm_bindgen::prelude::*;

#[derive(Deserialize, Clone)]
struct Tags {
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
}

thread_local! {
    pub static FILE: std::cell::RefCell<Option<FileState>> = std::cell::RefCell::new(None);
}

#[repr(C)]
pub struct FileHandle {
    pub fd: i32,
}

pub struct FileState {
    pub data: Vec<u8>,
    pub position: usize,
    pub handle: Box<FileHandle>,
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

#[wasm_bindgen]
pub fn write_to_file(
    filename: &str,
    data: &mut [u8],
    fields: &str,
    cover: Option<Uint8Array>,
    cover_mime: Option<String>,
) -> Result<Vec<u8>, JsValue> {
    FILE.replace(Some(FileState {
        data: data.to_vec(),
        position: 0,
        handle: Box::new(FileHandle { fd: 1 }),
    }));

    let cursor_data = Cursor::new(data);
    let filetype = filename
        .split('.')
        .last()
        .ok_or(JsValue::from_str("no file extension"))?;
    log("hgggg");
    let mut tags = Tag::read_from(filetype, cursor_data)
        .map_err(|_| JsValue::from_str("failed to read tags"))?;

    let new_tags = serde_json::from_str::<Tags>(fields)
        .map_err(|_| JsValue::from_str("failed to parse fields"))?;

    if let Some(title) = new_tags.title {
        tags.set_title(&title);
    }
    if let Some(artist) = new_tags.artist {
        tags.set_artist(&artist);
    }
    if let Some(album) = new_tags.album {
        let album_data = multitag::data::Album {
            title: Some(album),
            cover: cover.and_then(|c| {
                cover_mime.map(|m| Picture {
                    mime_type: m.to_string(),
                    data: c.to_vec(),
                })
            }),
            artist: None,
        };

        tags.set_album_info(album_data)
            .map_err(|_| JsValue::from_str("failed to set album info"))?;
    }

    FILE.with_borrow_mut(|f| {
        if let Some(file) = f {
            tags.write_to_vec(&mut file.data)
                .map_err(|_| JsValue::from_str("failed to write to output"))?;
        }
        Ok::<(), JsValue>(())
    })?;

    Ok(FILE.take().ok_or(JsValue::from_str("file not found"))?.data)
}
