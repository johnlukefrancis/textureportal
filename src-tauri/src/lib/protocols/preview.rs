// Path: src-tauri/src/lib/protocols/preview.rs
// Description: tp-out preview protocol handler for generated maps.

use std::sync::{Arc, Mutex};

use tauri::{http, AppHandle, Manager, Runtime};

use crate::registries::PreviewAssetRegistry;
use textureportal_runtime::paths::mapping::OutputPathsIo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PreviewMap {
    BaseColor,
    Normal,
    Orm,
    Height,
}

impl PreviewMap {
    fn from_segment(segment: &str) -> Option<Self> {
        let key = segment.trim_matches('/').to_lowercase();
        match key.as_str() {
            "basecolor.png" | "base_color.png" | "basecolor" | "base_color" => {
                Some(Self::BaseColor)
            }
            "normal.png" | "normal" => Some(Self::Normal),
            "orm.png" | "orm" => Some(Self::Orm),
            "height.png" | "height" => Some(Self::Height),
            _ => None,
        }
    }

    fn resolve<'a>(&self, paths: &'a OutputPathsIo) -> &'a str {
        match self {
            Self::BaseColor => paths.base_color.as_str(),
            Self::Normal => paths.normal.as_str(),
            Self::Orm => paths.orm.as_str(),
            Self::Height => paths.height.as_str(),
        }
    }
}

fn parse_request(path: &str) -> Option<(String, PreviewMap)> {
    let trimmed = path.trim_start_matches('/');
    let mut parts = trimmed.splitn(2, '/');
    let request_id = parts.next()?.trim();
    let map_segment = parts.next()?;
    if request_id.is_empty() {
        return None;
    }
    let map = PreviewMap::from_segment(map_segment)?;
    Some((request_id.to_string(), map))
}

fn response_with_cors(
    status: http::StatusCode,
    content_type: &'static str,
    body: Vec<u8>,
) -> http::Response<Vec<u8>> {
    http::Response::builder()
        .status(status)
        .header(http::header::CONTENT_TYPE, content_type)
        .header(http::header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(body)
        .unwrap_or_else(|_| http::Response::new(Vec::new()))
}

fn handle_request<R: Runtime>(
    app: &AppHandle<R>,
    request: http::Request<Vec<u8>>,
) -> http::Response<Vec<u8>> {
    let Some((request_id, map)) = parse_request(request.uri().path()) else {
        return response_with_cors(
            http::StatusCode::BAD_REQUEST,
            "text/plain",
            b"Invalid preview request".to_vec(),
        );
    };

    let registry = app.state::<Arc<Mutex<PreviewAssetRegistry>>>();
    let registry = match registry.lock() {
        Ok(guard) => guard,
        Err(_) => {
            return response_with_cors(
                http::StatusCode::INTERNAL_SERVER_ERROR,
                "text/plain",
                b"Preview registry lock failed".to_vec(),
            );
        }
    };

    let Some(paths) = registry.get(&request_id) else {
        return response_with_cors(
            http::StatusCode::NOT_FOUND,
            "text/plain",
            b"Unknown request_id".to_vec(),
        );
    };
    let path = map.resolve(paths);

    match std::fs::read(path) {
        Ok(bytes) => response_with_cors(http::StatusCode::OK, "image/png", bytes),
        Err(_) => response_with_cors(
            http::StatusCode::NOT_FOUND,
            "text/plain",
            b"Preview asset missing".to_vec(),
        ),
    }
}

pub fn register_preview_protocol<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.register_asynchronous_uri_scheme_protocol("tp-out", |ctx, request, responder| {
        let app = ctx.app_handle().clone();
        std::thread::spawn(move || {
            let response = handle_request(&app, request);
            responder.respond(response);
        });
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use textureportal_runtime::paths::mapping::IoPath;

    fn io_path(value: &str) -> IoPath {
        IoPath(value.to_string())
    }

    #[test]
    fn preview_protocol_accepts_height_map() {
        let (request_id, map) = parse_request("/request-1/Height.png").expect("parse height");
        assert_eq!(request_id, "request-1");
        assert_eq!(map, PreviewMap::Height);

        let paths = OutputPathsIo {
            base_color: io_path("/out/BaseColor.png"),
            normal: io_path("/out/Normal.png"),
            ao: io_path("/out/AO.png"),
            roughness: io_path("/out/Roughness.png"),
            metallic: io_path("/out/Metallic.png"),
            orm: io_path("/out/ORM.png"),
            height: io_path("/out/Height.png"),
            metadata: io_path("/out/TexturePortalMaterial.json"),
        };

        assert_eq!(map.resolve(&paths), "/out/Height.png");
    }
}
