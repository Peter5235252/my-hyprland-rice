# Bazzite + Hyprland Bootc Image

A custom bootc image combining **Bazzite's full gaming stack** (Steam, Lutris, gamescope, mangohud, gamemode, input-remapper) with **Hyprland 0.55.4** as the Wayland compositor.

## Base

`ghcr.io/ublue-os/bazzite:stable` — stripped of KDE/Plasma, keeping all gaming tooling.

## What's Inside

| Category | Packages |
|----------|----------|
| Compositor | Hyprland 0.55.4, hyprlock, hypridle, hyprpaper |
| Shell/Bar | waybar, mako (notifications), wlogout |
| Launcher | walker 2.16.2 (built from source) |
| Wallpaper | awww 0.12.1 (built from source) |
| OSD | swayosd 0.3.1 (built from source) |
| Clipboard | wl-clip-persist 0.5.0 (built from source), cliphist |
| Theming | matugen, MesloLGM Nerd Font v3.4.0 |
| Tools | fish, btop, eza, fd-find, ripgrep, fzf, tmux, bat, ranger |
| Gaming | all Bazzite defaults (Steam, Lutris, gamescope, mangohud, gamemode, Game Mode V3, input-remapper) |
| Login | ly (TUI display manager) |

## Usage

Rebase from any uBlue image:

```bash
sudo bootc switch ghcr.io/peter5235252/my-hyprland-rice:latest
```

## Dotfiles

Config files live in `system_files/etc/skel/.config/` and are copied to `/etc/skel/` at build time. They include a complete frosted-glass Hyprland rice with Material You color theming, Game Mode V3 (Super+G), and aggressive gaming performance tuning (VFR off, vrr=2, direct_scanout=true).

## Build

```bash
cd bootc
podman build -t my-hyprland-rice:latest -f Containerfile .
podman tag my-hyprland-rice:latest ghcr.io/peter5235252/my-hyprland-rice:latest
podman push ghcr.io/peter5235252/my-hyprland-rice:latest
```
