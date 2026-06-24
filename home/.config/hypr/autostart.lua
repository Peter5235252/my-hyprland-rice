-- =========================================================================
--  AUTOSTART & ENVS: autostart.lua
-- =========================================================================

-- Fundamental Wayland/Hyprland Environments
hl.env("XDG_CURRENT_DESKTOP", "Hyprland")
hl.env("XDG_SESSION_TYPE", "wayland")
hl.env("XDG_SESSION_DESKTOP", "Hyprland")
hl.env("XCURSOR_SIZE", "24")
hl.env("HYPRCURSOR_SIZE", "24")

-- Critical Nvidia 610.xx Hardware Acceleration Environments
hl.env("LIBVA_DRIVER_NAME", "nvidia")
hl.env("GBM_BACKEND", "nvidia-drm")
hl.env("__GLX_VENDOR_LIBRARY_NAME", "nvidia")
hl.env("NVD_BACKEND", "direct")

-- Aquamarine & G-SYNC Performance Tweaks
hl.env("__GL_GSYNC_ALLOWED", "1")
hl.env("__GL_VRR_ALLOWED", "1")

-- Autostart daemon listener
hl.on("hyprland.start", function ()
  -- DBus and XDG Activation
  hl.exec_cmd("dbus-update-activation-environment --systemd WAYLAND_DISPLAY XDG_CURRENT_DESKTOP=Hyprland PORTAL_INTERFACE_VERSION=2")
  hl.exec_cmd("systemctl --user import-environment WAYLAND_DISPLAY XDG_CURRENT_DESKTOP")
  
  -- Launch Portals cleanly
   hl.exec_cmd("sleep 0.5 && /usr/lib/xdg-desktop-portal-hyprland")
   hl.exec_cmd("sleep 1.0 && /usr/lib/xdg-desktop-portal")

  -- Screen idle Daemon
  hl.exec_cmd("hypridle")

  -- Start Elephant and Walker in-session
  hl.exec_cmd("elephant")
  hl.exec_cmd("sleep 0.4 && walker --gapplication-service")

  -- Wallpaper Daemon
  hl.exec_cmd("awww-daemon")
  hl.exec_cmd("sleep 0.3 && awww img /home/csemanpeter/.config/hypr/wallpaper.png")

  -- On-Screen Display Daemon (volume, brightness, caps-lock)
  hl.exec_cmd("swayosd-server")

  -- Core Desktop Rice Applications
  hl.exec_cmd("waybar")
  hl.exec_cmd("mako")

  -- Clipboard Persistence (keep clipboard alive after source app closes)
  hl.exec_cmd("wl-clip-persist --clipboard both")

  -- Clipboard History Daemon
  hl.exec_cmd("wl-paste --type text --watch cliphist store")
  hl.exec_cmd("wl-paste --type image --watch cliphist store")

  -- Auth Agent
  hl.exec_cmd("/usr/lib/polkit-kde-authentication-agent-1")
end)