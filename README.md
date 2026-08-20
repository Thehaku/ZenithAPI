# ZenithAPI

<div align="center">

  <img src="logo.svg" alt="ZenithAPI Logo" width="110" height="110">

![License: MIT / Apache 2.0](https://img.shields.io/badge/License-MIT%20%2F%20Apache--2.0-blue.svg?style=for-the-badge)
![Rust Edition](https://img.shields.io/badge/Rust-2024%20%7C%201.85%2B-orange?style=for-the-badge&logo=rust)
![OpenAPI 3.0](https://img.shields.io/badge/OpenAPI-3.0%20%2F%20Swagger%20%2F%20Redoc-brightgreen?style=for-the-badge)
![gRPC](https://img.shields.io/badge/gRPC-High%20Performance-informational?style=for-the-badge)
![AI MCP](https://img.shields.io/badge/AI%20Protocol-MCP%20Server-purple?style=for-the-badge)

<p align="center">
  <strong>Enterprise-Grade, Modular API-First, OpenAPI, gRPC & AI MCP Web Ecosystem for Rust</strong>
</p>

</div>

---

## Overview

**ZenithAPI** is a full-featured, ergonomic, and modular web framework designed for building modern microservices, APIs, and AI-enabled tool services in Rust. Built with an API-first mindset, ZenithAPI seamlessly unifies REST, OpenAPI 3.0 auto-documentation, gRPC services, Serverless deployments, and the Model Context Protocol (MCP) into a single cohesive ecosystem.

---

## Ecosystem Modules

| Crate | Description |
| :--- | :--- |
| **`zenith`** | Core asynchronous web engine, extractors, routing, and middlewares |
| **`zenith-openapi`** | Automatic OpenAPI v3 specification, Swagger UI, and Redoc generation |
| **`zenith-grpc`** | Native high-throughput gRPC client and server framework |
| **`zenith-mcpserver`** | Model Context Protocol (MCP) server implementation for AI & LLMs |
| **`zenith-lambda`** | Native AWS Lambda serverless runtime adapter |
| **`zenith-worker`** | Cloudflare Workers integration |

---

## Quick Examples

### 1. Minimal Web Service

```rust
use zenith::{get, handler, listener::TcpListener, route, Route, Server};

#[handler]
fn hello() -> &'static str {
    "Hello from ZenithAPI!"
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let app = Route::new().at("/hello", get(hello));
    Server::new(TcpListener::bind("127.0.0.1:3000"))
        .run(app)
        .await
}
```

### 2. Type-Safe OpenAPI 3.0 with Swagger UI

```rust
use zenith::{listener::TcpListener, Route, Server};
use zenith_openapi::{
    payload::PlainText,
    OpenApi, OpenApiService,
};

struct Api;

#[OpenApi]
impl Api {
    /// Greet the user with a custom name
    #[oai(path = "/hello", method = "get")]
    async fn index(&self, name: zenith_openapi::param::Query<Option<String>>) -> PlainText<String> {
        match name.0 {
            Some(name) => PlainText(format!("Hello, {name}!")),
            None => PlainText("Hello, World!".to_string()),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let api_service = OpenApiService::new(Api, "Zenith API Demo", "1.0")
        .server("http://localhost:3000/api");
    let ui = api_service.swagger_ui();
    let app = Route::new().nest("/api", api_service).nest("/docs", ui);

    Server::new(TcpListener::bind("127.0.0.1:3000"))
        .run(app)
        .await
}
```

---

## Building from Source

```shell
# Build workspace
cargo build --workspace

# Run all test suites
cargo test --workspace
```

---

## License

ZenithAPI is dual-licensed under:
- **MIT License** ([LICENSE-MIT](LICENSE-MIT))
- **Apache License, Version 2.0** ([LICENSE-APACHE](LICENSE-APACHE))