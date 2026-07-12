//! Files phonto keeps under `~/.cache/phonto`.

use std::path::Path;

use anyhow::Context;
use serde::Serialize;

const CACHE_PATH: &str = ".cache/phonto";

#[derive(Serialize)]
struct Current<'a> {
    path: &'a str,
    shader: Option<&'a str>,
}

/// Persist the path of the wallpaper being played, and its shader, to
/// `~/.cache/phonto/current.json` so other tools (e.g. hyprlock) can reuse them.
pub fn write_current(path: &str, shader: Option<&str>) -> anyhow::Result<()> {
    let home = std::env::var("HOME")?;
    let cache_dir = Path::new(&home).join(CACHE_PATH);

    std::fs::create_dir_all(&cache_dir)
        .context(format!("could not create cache dir {CACHE_PATH}"))?;

    std::fs::write(
        cache_dir.join("current.json"),
        serde_json::to_string(&Current { path, shader })?,
    )
    .context("could not create current.json")?;

    Ok(())
}
