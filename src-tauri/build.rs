use std::{env, fs, path::PathBuf};

fn decode_base64(input: &str) -> Vec<u8> {
    let mut output = Vec::new();
    let mut buffer: u32 = 0;
    let mut bits = 0;
    for byte in input.bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            b' ' | b'\n' | b'\r' | b'\t' => continue,
            _ => panic!("Invalid character in embedded icon base64"),
        };
        buffer = (buffer << 6) | value as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((buffer >> bits) as u8);
        }
    }
    output
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let icon_dir = manifest.join("icons");
    let icon_path = icon_dir.join("icon.ico");
    let encoded_path = icon_dir.join("icon.ico.base64");

    if !icon_path.exists() {
        let encoded = fs::read_to_string(&encoded_path)
            .expect("missing embedded Windows icon source");
        fs::create_dir_all(&icon_dir).expect("create icon directory");
        fs::write(&icon_path, decode_base64(&encoded))
            .expect("write generated Windows icon");
    }

    println!("cargo:rerun-if-changed={}", encoded_path.display());
    tauri_build::build()
}
