use crate::app::types::types_set_wallpaper::WallpaperMode;
use display_info::DisplayInfo;
use std::env;
use std::fs;
use std::process::Command;

fn sync_gnome_dark_wallpaper(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let is_gnome = env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_uppercase()
        .contains("GNOME");

    if !is_gnome {
        return Ok(());
    }

    let abs_path = fs::canonicalize(file_path)?;
    let uri = format!(
        "file://{}",
        abs_path
            .to_str()
            .ok_or("Đường dẫn không phải UTF-8 hợp lệ")?
    );

    let status = Command::new("gsettings")
        .args([
            "set",
            "org.gnome.desktop.background",
            "picture-uri-dark",
            &uri,
        ])
        .status()?;

    if !status.success() {
        return Err("gsetting failed when setting the wallpaper using picture-uri-dark".into());
    }

    Ok(())
}

pub fn set_as_wallpaper(
    file_path: &str,
    mode: WallpaperMode,
) -> Result<(), Box<dyn std::error::Error>> {
    let mode = mode.into();

    let abs_path = std::fs::canonicalize(file_path)?;
    let file_path = abs_path.to_str().ok_or("the path is not valid")?;

    #[cfg(target_os = "linux")]
    {
        wallpaper::set_from_path(file_path)?;
        wallpaper::set_mode(mode)?;
        sync_gnome_dark_wallpaper(file_path)?;
    }

    #[cfg(not(target_os = "linux"))]
    {
        wallpaper::set_mode(mode)?;
        wallpaper::set_from_path(file_path)?;
    }

    Ok(())
}

pub fn take_desktop_size() -> Result<(f32, f32), Box<dyn std::error::Error + Send + Sync + 'static>>
{
    let displays = DisplayInfo::all()?;
    let primary = displays
        .into_iter()
        .find(|d| d.is_primary)
        .or_else(|| DisplayInfo::all().ok()?.into_iter().next())
        .ok_or("Không tìm thấy màn hình nào")?;

    Ok((primary.width as f32, primary.height as f32))
}
