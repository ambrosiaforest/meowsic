# meowsic

This project is going to be a self hostable web ui for downloading music from youtube with yt-dlp. 

## Dependencies
```
yt-dlp
rust
wasm-pack
trunk
```


## How to run
```
cargo run -p server
cd web
wasm-pack build
trunk serve
```

## Config

Set desired output directory by setting the env var `MEOWSIC_OUTPUT_DIR` or by setting it as the first command line argument. Ex; `cargo run -p server -- ~/Music`
