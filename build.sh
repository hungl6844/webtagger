RUSTFLAGS="-C link-arg=--no-entry" EMCC_CFLAGS="-s WASM=1" cargo build --release --target wasm32-unknown-emscripten

emcc target/wasm32-unknown-emscripten/release/libwebtagger.a \
  -o out/index.html \
  -s WASM=1 \
  -s EXPORTED_FUNCTIONS='["_process_file_c","_malloc","_free"]' \
  -s EXPORTED_RUNTIME_METHODS='["ccall","cwrap","HEAPU8","stringToNewUTF8","UTF8ToString","HEAPU32","FS"]' \
  -s ALLOW_MEMORY_GROWTH=1 \
  --shell-file shell_template.html
