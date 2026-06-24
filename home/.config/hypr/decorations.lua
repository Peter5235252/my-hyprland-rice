-- =========================================================================
--  LOOK & FEEL: decorations.lua - Snappy and Lightweight
-- =========================================================================

local has_colors, matugen = pcall(require, "matugen-colors")
local active_color = "rgb(89b4fa)"
local inactive_color = "rgb(313244)"
local glow_color = "rgba(136, 209, 236, 0.35)"
local glow_inactive = "rgba(64, 72, 76, 0.20)"

local function rgb_to_rgba(rgb_str, alpha)
  local r, g, b = rgb_str:match("(%d+), (%d+), (%d+)")
  if r then
    return string.format("rgba(%d, %d, %d, %.2f)", r, g, b, alpha)
  end
  return nil
end

if has_colors and matugen then
  active_color = matugen.active_border
  inactive_color = matugen.inactive_border
  glow_color = rgb_to_rgba(matugen.primary, 0.35) or glow_color
  glow_inactive = rgb_to_rgba(matugen.surface_variant, 0.20) or glow_inactive
end

hl.config({
  general = {
    gaps_in = 4,
    gaps_out = 8,
    border_size = 2,
    col = {
      active_border = active_color,
      inactive_border = inactive_color
    },
    resize_on_border = true,
    layout = "dwindle"
  },

  decoration = {
    rounding = 8,
    rounding_power = 2,
    active_opacity = 1.0,
    inactive_opacity = 0.94,
    
    shadow = {
      enabled = false
    },

    glow = {
      enabled = true,
      range = 8,
      render_power = 2,
      color = glow_color,
      color_inactive = glow_inactive,
    },

    blur = {
      enabled = true,
      size = 8,
      passes = 2,
      new_optimizations = true,
    }
  },

  dwindle = {
    preserve_split = true,
    smart_split = false,
    smart_resizing = true
  }
})

-- -------------------------------------------------------------------------
--  COMPOSITOR LAYER RULES
-- -------------------------------------------------------------------------

hl.layer_rule({
  match = { namespace = "mako" },
  blur = true,
  ignore_alpha = 0.05
})

hl.layer_rule({
    match = { namespace = "walker" },
  animation = "slide bottom",
    blur = true,
    ignore_alpha = 0.12,
    dim_around = true,
})

-- WLOGOUT: Fullscreen frosted glass power screen.
-- Namespace is "logout_dialog" (set by wlogout via gtk_layer_shell_set_namespace).
-- No dim_around: the window's own semi-transparent bg handles the dimming,
-- avoiding the rectangular-cutout artifact that clashed with rounded corners.
hl.layer_rule({
  match = { namespace = "logout_dialog" },
  animation = "fade",
  blur = true,
  ignore_alpha = 0.05,
})

-- -------------------------------------------------------------------------
--  WINDOW RULES - yad-calendar layout and positioning
-- -------------------------------------------------------------------------

-- Wallpaper picker: frosted glass effect
hl.window_rule({
  match = { class = "^wallpicker$" },
  opacity = 0.96,
  animation = "slide down",
})

hl.window_rule({
  match = { class = "yad-calendar" },
  float = true,
  move = { 840, 46 },
  size = { 240, 180 },
  pin = true,
  animation = "slide down"
})

-- Snappy, perfectly tuned curves
hl.curve("sharpSnap", { type = "bezier", points = { {0.1, 0.9}, {0.2, 1.0} } })
hl.curve("snapBack", { type = "bezier", points = { {0.1, 0.9}, {0.2, 1.05} } })

hl.animation({ leaf = "global", enabled = true, speed = 2.0, bezier = "sharpSnap" })
hl.animation({ leaf = "windows", enabled = true, speed = 2.0, bezier = "sharpSnap", style = "popin 80%" })
hl.animation({ leaf = "windowsIn", enabled = true, speed = 2.2, bezier = "snapBack", style = "popin 80%" })
hl.animation({ leaf = "windowsOut", enabled = true, speed = 1.8, bezier = "sharpSnap", style = "popin 80%" })
hl.animation({ leaf = "windowsMove", enabled = true, speed = 2.0, bezier = "sharpSnap" })
hl.animation({ leaf = "fade", enabled = true, speed = 1.8, bezier = "sharpSnap" })
hl.animation({ leaf = "workspaces", enabled = true, speed = 2.2, bezier = "sharpSnap", style = "slide" })
hl.animation({ leaf = "layers", enabled = true, speed = 2.0, bezier = "sharpSnap" })
