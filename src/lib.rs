mod shims;

use base64::Engine;
use js_sys::Uint8Array;
use multitag::{data::Picture, Tag};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use wasm_bindgen::prelude::*;

#[derive(Deserialize, Serialize, Clone)]
struct Tags {
    title: Option<String>,
    artist: Option<String>,
    album: Option<Album>,
}

#[derive(Deserialize, Serialize, Clone)]
struct Cover {
    mime_type: String,
    data: String,
}

#[derive(Deserialize, Serialize, Clone)]
struct Album {
    album: Option<String>,
    album_artist: Option<String>,
    cover: Option<Cover>,
}

thread_local! {
    pub static FILE: std::cell::RefCell<Option<FileState>> =
        std::cell::RefCell::new(None);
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
pub fn set_file(data: &mut [u8]) {
    FILE.replace(Some(FileState {
        data: data.to_vec(),
        position: 0,
        handle: Box::new(FileHandle { fd: 1 }),
    }));
}

#[wasm_bindgen]
pub fn get_file() -> Result<Vec<u8>, JsValue> {
    Ok(FILE.take().ok_or(JsValue::from_str("file not found"))?.data)
}

#[wasm_bindgen]
pub fn read_from_file(filename: &str) -> Result<String, JsValue> {
    FILE.with_borrow(|file| {
        file.as_ref().map(|state| {
            let cursor_data = Cursor::new(&state.data);
            let filetype = filename
                .split('.')
                .last()
                .ok_or(JsValue::from_str("no file extension"))?;
            let tags = Tag::read_from(filetype, cursor_data)
                .map_err(|_| JsValue::from_str("failed to read tags"))?;
            let out_tags = Tags {
                title: tags.title().map(|s| s.to_string()),
                artist: tags.artist().map(|s| s.to_string()),
                album: tags.get_album_info().map(|a| Album {
                    album: a.title,
                    album_artist: a.artist,
                    cover: a.cover.map(|c| Cover {
                        mime_type: c.mime_type,
                        data: base64::prelude::BASE64_STANDARD.encode(&c.data),
                    }),
                }),
            };

            serde_json::to_string(&out_tags)
                .map_err(|_| JsValue::from_str("failed to serialize tags"))
        })
    })
    .ok_or(JsValue::from_str("file not found"))?
}

#[wasm_bindgen]
pub fn write_to_file(
    filename: &str,
    fields: &str,
    cover: Option<Uint8Array>,
    cover_mime: Option<String>,
) -> Result<(), JsValue> {
    FILE.with_borrow_mut(|file| -> Result<(), JsValue> {
        let state = file.as_mut().ok_or(JsValue::from_str("file not found"))?;
        let cursor_data = Cursor::new(&state.data);
        let filetype = filename
            .split('.')
            .last()
            .ok_or(JsValue::from_str("no file extension"))?;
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
        if new_tags.album.is_some() || cover.is_some() {
            let existing_album = tags.get_album_info().unwrap_or_default();
            let album_data = multitag::data::Album {
                title: new_tags
                    .album
                    .as_ref()
                    .and_then(|album| album.album.clone())
                    .or(existing_album.title),
                cover: cover
                    .zip(cover_mime)
                    .map(|(data, mime_type)| Picture {
                        mime_type,
                        data: data.to_vec(),
                    })
                    .or(existing_album.cover),
                artist: new_tags
                    .album
                    .as_ref()
                    .and_then(|album| album.album_artist.clone())
                    .or(existing_album.artist),
            };

            tags.set_album_info(album_data)
                .map_err(|_| JsValue::from_str("failed to set album info"))?;
        }

        tags.write_to_vec(&mut state.data)
            .map_err(|_| JsValue::from_str("failed to write to output"))
    })
}
