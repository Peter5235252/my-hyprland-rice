use crate::colors::Palette;
use crate::config::Config;
use std::path::Path;

pub fn apply(
    config: &Config,
    wallpaper_path: &Path,
    scheme: &str,
    mode: &str,
    contrast: f64,
) -> color_eyre::Result<()> {
    let wallpaper_str = wallpaper_path.to_string_lossy();

    // 1. Run matugen
    let palette = Palette::run_matugen(&wallpaper_str, scheme, mode, contrast)?;

    // 2. Copy wallpaper to hypr dir (handle src == dest safely)
    let hypr_wall = &config.hypr_wallpaper_path;
    if let Some(parent) = hypr_wall.parent() {
        std::fs::create_dir_all(parent)?;
    }
    if wallpaper_path.canonicalize().ok().as_deref() != Some(hypr_wall) {
        std::fs::copy(wallpaper_path, hypr_wall)?;
    }

    // 3. Write matugen-colors.lua
    let lua_path = hypr_wall
        .parent()
        .unwrap_or_else(|| Path::new("~/.config/hypr"))
        .join("matugen-colors.lua");
    std::fs::write(&lua_path, palette.render_lua())?;

    // 4. Write Waybar colors.css
    if let Some(parent) = config.waybar_colors_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&config.waybar_colors_path, palette.render_waybar_css())?;

    // 5. Write Walker theme CSS (complete theme, replaces default)
    let walker_theme = config.walker_colors_path
        .parent()
        .unwrap_or_else(|| Path::new("~/.config/walker"))
        .join("themes")
        .join("frosted")
        .join("style.css");
    if let Some(parent) = walker_theme.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&walker_theme, palette.render_walker_css())?;

    // 6. Write Wlogout frozen glass CSS
    if let Some(parent) = config.wlogout_css_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&config.wlogout_css_path, palette.render_wlogout_css())?;

    // 7. Set wallpaper via awww
    set_wallpaper_awww(&config.monitors, hypr_wall)?;

    // 8. Update Hyprland borders live via eval (0.55+)
    hyprctl_eval(&format!(
        "hl.config({{ general = {{ col = {{ active_border = '{}', inactive_border = '{}' }} }} }})",
        palette.active_border(),
        palette.inactive_border(),
    ))?;

    // 9. Reload Waybar gracefully (SIGUSR2 = reload config without killing)
    let _ = std::process::Command::new("pkill")
        .arg("-SIGUSR2")
        .arg("-x")
        .arg("waybar")
        .status();

    Ok(())
}

fn set_wallpaper_awww(monitors: &[String], path: &Path) -> color_eyre::Result<()> {
    let path_str = path.to_string_lossy();

    // Start awww-daemon if not already running
    let status = std::process::Command::new("awww")
        .arg("query")
        .status()?;
    if !status.success() {
        let _ = std::process::Command::new("awww-daemon")
            .spawn();
        std::thread::sleep(std::time::Duration::from_millis(500));
    }

    // Send the image to each monitor
    for monitor in monitors {
        let status = std::process::Command::new("awww")
            .arg("img")
            .arg("--outputs")
            .arg(monitor)
            .arg(&*path_str)
            .status()?;
        if !status.success() {
            eprintln!("awww failed for monitor {}", monitor);
        }
    }

    Ok(())
}

fn hyprctl_eval(lua: &str) -> color_eyre::Result<()> {
    let status = std::process::Command::new("hyprctl")
        .arg("eval")
        .arg(lua)
        .status()?;
    if !status.success() {
        color_eyre::eyre::bail!("hyprctl eval failed: {}", lua);
    }
    Ok(())
}

pub fn cleanup_dead_instances() {
    let _ = std::process::Command::new("pkill")
        .arg("-x")
        .arg("awww")
        .status();
}
