-- =========================================================================
--  KEYBINDS & INPUTS: keybinds.lua
-- =========================================================================

local mainMod = "SUPER"

-- Applications - Default terminal switched to Alacritty
local terminal = "alacritty"
local filemanager = "alacritty -e yazi"
local clipboardMenu = "cliphist list | walker --dmenu | cliphist decode | wl-copy"

-- Input Device settings - Hungarian Layout preserved
hl.config({
  input = {
    kb_layout = "hu",
    follow_mouse = 1,
    sensitivity = 0,
    touchpad = {
      natural_scroll = true
    }
  }
})

-- Single-Press SUPER + SPACE Key: Toggle UI safely via native socket wrapper
hl.bind(mainMod .. " + SPACE", hl.dsp.exec_cmd("walker"))

-- ALT+F4 toggles wlogout fullscreen power screen
hl.bind("ALT + F4", hl.dsp.exec_cmd("pkill wlogout || wlogout -p layer-shell -b 3 -L 635 -R 635 -T 410 -B 410"))

-- Wallpaper picker (Super+B)
hl.bind(mainMod .. " + B", hl.dsp.exec_cmd("/home/csemanpeter/wallpicker/target/debug/wallpicker"))

-- Scroll through ALL workspaces on the current monitor with SUPER + ScrollWheel
-- r+1 and r-1 switches relative to current, including empty ones
hl.bind(mainMod .. " + mouse_down", hl.dsp.focus({ workspace = "r+1" }))
hl.bind(mainMod .. " + mouse_up", hl.dsp.focus({ workspace = "r-1" }))

-- Core Keybinds
hl.bind(mainMod .. " + RETURN", hl.dsp.exec_cmd(terminal))
hl.bind(mainMod .. " + E", hl.dsp.exec_cmd(filemanager))
hl.bind(mainMod .. " + Q", hl.dsp.window.close())
hl.bind(mainMod .. " + V", hl.dsp.window.float({ action = "toggle" }))

-- Requested Window Modes
hl.bind(mainMod .. " + F", hl.dsp.window.fullscreen({ mode = "fullscreen", action = "toggle" }))
hl.bind(mainMod .. " + F11", hl.dsp.window.fullscreen({ mode = "maximized", action = "toggle" }))

-- Screenshot Bindings with Hyprshot
hl.bind("Print", hl.dsp.exec_cmd("hyprshot -m output"))
hl.bind(mainMod .. " + Print", hl.dsp.exec_cmd("hyprshot -m window"))
hl.bind("SHIFT + Print", hl.dsp.exec_cmd("hyprshot -m region"))

-- Clipboard Manager Picker integration with Walker
hl.bind(mainMod .. " + SHIFT + V", hl.dsp.exec_cmd(clipboardMenu))

-- Focus switches (Vim directionals)
hl.bind(mainMod .. " + H", hl.dsp.focus({ direction = "l" }))
hl.bind(mainMod .. " + L", hl.dsp.focus({ direction = "r" }))
hl.bind(mainMod .. " + K", hl.dsp.focus({ direction = "u" }))
hl.bind(mainMod .. " + J", hl.dsp.focus({ direction = "d" }))

-- Focus switches (Standard arrow keys)
hl.bind(mainMod .. " + left", hl.dsp.focus({ direction = "l" }))
hl.bind(mainMod .. " + right", hl.dsp.focus({ direction = "r" }))
hl.bind(mainMod .. " + up", hl.dsp.focus({ direction = "u" }))
hl.bind(mainMod .. " + down", hl.dsp.focus({ direction = "d" }))

-- Workspace handling - 1-9
for i = 1, 9 do
  hl.bind(mainMod .. " + " .. i, hl.dsp.focus({ workspace = i }))
  hl.bind(mainMod .. " + SHIFT + " .. i, hl.dsp.window.move({ workspace = i }))
end

-- Special Workspace - Scratchpad
hl.bind(mainMod .. " + S", hl.dsp.workspace.toggle_special("magic"))
hl.bind(mainMod .. " + SHIFT + S", hl.dsp.window.move({ workspace = "special:magic" }))

-- =========================================================================
--  GAME MODE V3: Super+G toggles performance mode
--  Uses file-based persistence so state survives config hot-reload.
--  Auto-restores daemons on reload when game mode is inactive.
-- =========================================================================

local GAMEMODE_FLAG = "/tmp/hypr-gamemode.active"

-- Helper: check if Game Mode is active via persistent flag file
local function is_game_mode_active()
  local f = io.open(GAMEMODE_FLAG, "r")
  if f then
    f:close()
    return true
  end
  return false
end

local function gm_set_active()
  local f = io.open(GAMEMODE_FLAG, "w")
  if f then
    f:write("1")
    f:close()
  end
end

local function gm_set_inactive()
  os.remove(GAMEMODE_FLAG)
end

-- Game Mode toggle
hl.bind(mainMod .. " + G", function()
  if is_game_mode_active() then
    -- Restore visual settings to match decorators.lua
    hl.config({
      general = {
        gaps_in = 4,
        gaps_out = 8,
        border_size = 2,
      },
      animations = { enabled = true },
      decoration = {
        rounding = 8,
        rounding_power = 2,
        inactive_opacity = 0.94,
        blur = { enabled = true },
        shadow = { enabled = false },
      },
    })

    -- Restore VRR if it was saved
    local f = io.open("/tmp/hypr-gamemode.vrr", "r")
    if f then
      local saved_vrr = f:read("*line")
      f:close()
      if saved_vrr and saved_vrr ~= "" then
        hl.config({ misc = { vrr = tonumber(saved_vrr) } })
      end
      os.remove("/tmp/hypr-gamemode.vrr")
    end

    -- Restart daemons (awww wallpaper daemon was NOT killed, wallpaper persists)
    hl.exec_cmd("waybar &")
    hl.exec_cmd("mako &")
    hl.exec_cmd("hypridle &")

    gm_set_inactive()
    hl.exec_cmd("notify-send -t 4000 -u normal 'Game Mode' 'Disabled - eye candy restored.'")
  else
    -- Save current VRR before changing
    local current_vrr = hl.get_config("misc.vrr")
    local vrr_file = io.open("/tmp/hypr-gamemode.vrr", "w")
    if vrr_file then
      vrr_file:write(tostring(current_vrr or ""))
      vrr_file:close()
    end

    -- Strip eye candy
    hl.config({
      general = {
        gaps_in = 0,
        gaps_out = 0,
        border_size = 0,
      },
      animations = { enabled = false },
      decoration = {
        rounding = 0,
        rounding_power = 2,
        inactive_opacity = 1.0,
        blur = { enabled = false },
        shadow = { enabled = false },
      },
    })

    hl.config({ misc = { vrr = 1 } })

    -- Kill non-essential daemons
    hl.exec_cmd("pkill -x waybar")
    hl.exec_cmd("pkill -x mako")
    hl.exec_cmd("pkill -x hypridle")

    gm_set_active()
    hl.exec_cmd("notify-send -t 4000 -u critical 'Game Mode' 'Enabled - all eye candy disabled.'")
  end
end)
