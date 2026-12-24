[package]
name = "venek-{{name}}"
version = "0.0.1"
edition = "2024"
publish = false

[lib]
name = "venek_{{name}}"
crate-type = ["cdylib", "rlib"]

[dependencies]
venek = { path = "../../crates/venek" }
serde = { version = "1", features = ["derive"] }
