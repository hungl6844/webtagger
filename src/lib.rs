mod shims;

use multitag::{data::Picture, Tag};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use std::path::Path;
use wasm_bindgen::prelude::*;

#[derive(Clone, Deserialize, Serialize)]
struct Tags {
    title: Option<String>,
    artist: Option<String>,
    album: Option<Album>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Album {
    album: Option<String>,
    album_artist: Option<String>,
    cover: Option<Cover>,
}

#[derive(Clone, Deserialize, Serialize)]
struct Cover {
    mime_type: String,
    data: Vec<u8>,
}

thread_local! {
    pub static FILE: std::cell::RefCell<Option<FileState>> =
        const { std::cell::RefCell::new(None) }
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
pub fn set_file(data: Vec<u8>) {
    FILE.replace(Some(FileState {
        data: data,
        position: 0,
        handle: Box::new(FileHandle { fd: 1 }),
    }));
}

#[wasm_bindgen]
pub fn take_file() -> Result<Vec<u8>, JsValue> {
    Ok(FILE.take().ok_or(JsValue::from_str("file not found"))?.data)
}

#[wasm_bindgen]
pub fn read_from_file(filename: &str) -> Result<JsValue, JsValue> {
    FILE.with_borrow_mut(|file| {
        file.as_mut().map(|state| {
            let cursor_data = Cursor::new(&state.data);
            let filetype = filetype(filename)?;
            let tags = Tag::read_from(&filetype, cursor_data)
                .map_err(|_| JsValue::from_str("failed to read tags"))?;

            let fields = Tags {
                title: tags.title().map(str::to_owned),
                artist: tags.artist(),
                album: tags.get_album_info().map(|album| Album {
                    album: album.title,
                    album_artist: album.artist,
                    cover: album.cover.map(|cover| Cover {
                        mime_type: cover.mime_type,
                        data: cover.data,
                    }),
                }),
            };

            serde_wasm_bindgen::to_value(&fields)
                .map_err(|_| JsValue::from_str("failed to serialize tags"))
        })
    })
    .ok_or(JsValue::from_str("file not found"))?
}

#[wasm_bindgen]
pub fn write_to_file(filename: &str, fields: JsValue) -> Result<(), JsValue> {
    FILE.with_borrow_mut(|file| -> Result<(), JsValue> {
        let state = file.as_mut().ok_or(JsValue::from_str("file not found"))?;
        let cursor_data = Cursor::new(&state.data);
        let filetype = filetype(filename)?;
        let mut tags = Tag::read_from(&filetype, cursor_data)
            .map_err(|_| JsValue::from_str("failed to read tags"))?;

        let new_tags: Tags = serde_wasm_bindgen::from_value(fields)
            .map_err(|_| JsValue::from_str("failed to parse fields"))?;

        if let Some(title) = new_tags.title {
            tags.set_title(&title);
        }
        if let Some(artist) = new_tags.artist {
            tags.set_artist(&artist);
        }

        let new_cover = new_tags
            .album
            .as_ref()
            .and_then(|album| album.cover.as_ref())
            .map(|cover| {
                if !cover.mime_type.starts_with("image/") {
                    return Err(JsValue::from_str("cover must be an image"));
                }
                if cover.data.is_empty() {
                    return Err(JsValue::from_str("cover is empty"));
                }
                Ok(Picture {
                    mime_type: cover.mime_type.clone(),
                    data: cover.data.clone(),
                })
            });
        let new_cover = new_cover.transpose()?;

        if new_tags.album.is_some() || new_cover.is_some() {
            let existing_album = tags.get_album_info().unwrap_or_default();
            let album_data = multitag::data::Album {
                title: new_tags
                    .album
                    .as_ref()
                    .and_then(|album| album.album.clone())
                    .or(existing_album.title),
                cover: new_cover.or(existing_album.cover),
                artist: new_tags
                    .album
                    .as_ref()
                    .and_then(|album| album.album_artist.clone())
                    .or(existing_album.artist),
            };

            tags.set_album_info(album_data)
                .map_err(|_| JsValue::from_str("failed to set album info"))?;
        }

        let mut output = state.data.clone();
        tags.write_to_vec(&mut output)
            .map_err(|_| JsValue::from_str("failed to write to output"))?;
        state.data = output;
        state.position = 0;
        Ok(())
    })
}

fn filetype(filename: &str) -> Result<String, JsValue> {
    Path::new(filename)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .ok_or_else(|| JsValue::from_str("no file extension"))
}
