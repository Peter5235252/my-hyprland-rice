-- =========================================================================
--  USER OVERRIDES & EXPERIMENTAL MODULES: custom.lua
-- =========================================================================
-- You can put any custom configurations or experiments here.
-- Any change saved inside this file is updated instantly on your desktop!

-- -------------------------------------------------------------------------
--  MOUSE WINDOW MANAGEMENT (0.55.4)
-- -------------------------------------------------------------------------
-- Drag threshold prevents accidental drags from registering as moves
hl.config({
  binds = {
    drag_threshold = 10
  }
})

-- Super + LMB: drag/move window
-- Super + RMB: resize window
hl.bind("SUPER + mouse:272", hl.dsp.window.drag(),   { mouse = true })
hl.bind("SUPER + mouse:273", hl.dsp.window.resize(), { mouse = true })
