-- =========================================================================
--  MONITORS & PERFORMANCE VRR: monitors.lua
-- =========================================================================

-- Target: DP-3, 1920x1080 Resolution @ 144Hz
-- G-SYNC Configured: VRR = 2 - Fullscreen applications only
hl.monitor({
  output = "DP-3",
  mode = "1920x1080@144",
  position = "0x0",
  scale = 1,
  vrr = 2
})

-- Dynamic fallback for any hot-plugged secondary monitors
hl.monitor({
  output = "",
  mode = "preferred",
  position = "auto",
  scale = "auto"
})

-- Global compositor settings for performance
hl.config({
  misc = {
    vrr = 2, -- Ensure VRR is set to 2 - fullscreen only - across the system
    disable_hyprland_logo = true,
    disable_splash_rendering = true,
    force_default_wallpaper = 0,
    background_color = "0x11111b"
  },
  render = {
    direct_scanout = true -- Fullscreen apps bypass the compositor entirely for massive FPS gains
  },
  debug = {
    vfr = false -- Disabled Variable Frame Rate (eliminates wake-up microstutters on Nvidia)
  }
})
