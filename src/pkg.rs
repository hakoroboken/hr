use crate::args::PkgConfig;
use crate::package_xml::Maintainer;
use crate::{cmake, log_info, log_warn, node, package_xml};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn create(config: &PkgConfig) -> Result<(), String> {
    let root = source_dir()?.join(&config.name);
    if root.exists() {
        return Err(format!("{} already exists.", root.display()));
    }

    let maintainer = Maintainer {
        name: git_config("user.name", "TODO"),
        email: git_config("user.email", "todo@todo.todo"),
    };

    make_dir(&root.join("src"))?;
    make_dir(&root.join("include").join(&config.name))?;
    write(
        &root.join("package.xml"),
        &package_xml::render(config, &maintainer),
    )?;
    write(&root.join("CMakeLists.txt"), &cmake::render(config))?;
    for name in &config.nodes {
        write(
            &root.join("src").join(format!("{name}.cpp")),
            &node::render(name),
        )?;
    }

    log_info!(
        "Dependencies are linked with {}",
        if config.modern {
            "target_link_libraries()"
        } else {
            "ament_target_dependencies()"
        }
    );
    log_info!("Build: colcon build --packages-select {}", config.name);
    if let Some(name) = config.nodes.first() {
        log_info!("Run:   ros2 run {} {name}", config.name);
    }
    Ok(())
}

/// The workspace's src directory, seen from the workspace root or from src itself.
fn source_dir() -> Result<PathBuf, String> {
    if Path::new("package.xml").exists() {
        return Err("This directory is a package. Move to the workspace directory first.".into());
    }
    if Path::new("src").is_dir() {
        return Ok("src".into());
    }
    let current = std::env::current_dir().map_err(|e| e.to_string())?;
    if current.file_name().is_some_and(|name| name == "src") {
        return Ok(".".into());
    }
    Err("\"src\" folder not found. Move to the workspace directory first.".into())
}

fn git_config(key: &str, fallback: &str) -> String {
    let value = Command::new("git")
        .args(["config", "--get", key])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    if value.is_empty() {
        log_warn!("git {key} is not set. Edit <maintainer> in package.xml later.");
        return fallback.to_string();
    }
    value
}

fn make_dir(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).map_err(|e| format!("Failed to create {}: {e}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("Failed to write {}: {e}", path.display()))?;
    log_info!("Created {}", path.display());
    Ok(())
}
