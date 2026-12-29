// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: MIT

//! The page that plugins run in, which the window loads into a sandboxed frame from an address of its own.

use tauri::http::{header, Request, Response, StatusCode};

/// The scheme of the page's address, which is `http://plugin.localhost` on Windows and `plugin://localhost` on Linux.
pub const SCHEME: &str = "plugin";
/// Lets the page run its own scripts and what it is handed, and load nothing at all. A worker that it starts has the same. WebKit
/// does not count the page's own address as `'self'`, so the scheme is there too.
const POLICY: &str = "default-src 'none'; script-src 'self' plugin: blob: 'wasm-unsafe-eval'; worker-src blob:";

/// Answers with a file of the page.
pub fn serve(request: &Request<Vec<u8>>) -> Response<&'static [u8]> {
    let (kind, text) = match request.uri().path() {
        "/" => ("text/html", include_str!("frame.html")),
        "/frame.js" => ("text/javascript", include_str!("frame.js")),
        "/worker.js" => ("text/javascript", include_str!("worker.js")),
        _ => ("", ""),
    };
    let mut response = Response::new(text.as_bytes());
    if text.is_empty() {
        *response.status_mut() = StatusCode::NOT_FOUND;
    }
    let fields = [
        (header::CONTENT_TYPE, kind),
        (header::CONTENT_SECURITY_POLICY, POLICY),
        // The sandbox gives the page an origin of its own, for which even this address is another's.
        (header::ACCESS_CONTROL_ALLOW_ORIGIN, "*"),
    ];
    for (name, value) in fields {
        response.headers_mut().insert(name, header::HeaderValue::from_static(value));
    }
    response
}
