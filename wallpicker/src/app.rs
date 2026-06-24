use crate::apply;
use crate::config::Config;
use iced::widget::{
    self, button, column, combo_box, container, horizontal_space, row, scrollable,
    slider, text, text_input, toggler, Column, Row,
};
use iced::{
    Background, Border, Color, Element, Fill, FillPortion, Padding, Shadow, Task,
};
use std::path::PathBuf;
use walkdir::WalkDir;

// ── Catppuccin Mocha palette (const f32 versions) ─────────────────────────
const BG_DARK: Color = Color::from_rgba(0.067, 0.067, 0.106, 0.55);
const BG_SURFACE: Color = Color::from_rgba(0.094, 0.094, 0.145, 0.60);
const BG_ELEVATED: Color = Color::from_rgba(0.118, 0.118, 0.180, 0.70);
const BG_HOVER: Color = Color::from_rgba(0.537, 0.706, 0.980, 0.10);
const BG_SELECTED: Color = Color::from_rgba(0.537, 0.706, 0.980, 0.18);

const TEXT: Color = Color::from_rgb(0.804, 0.839, 0.957);
const SUBTEXT: Color = Color::from_rgb(0.651, 0.678, 0.784);
const BLUE: Color = Color::from_rgb(0.537, 0.706, 0.980);
const GREEN: Color = Color::from_rgb(0.651, 0.890, 0.631);
const GREEN_DIM: Color = Color::from_rgba(0.651, 0.890, 0.631, 0.15);
const GREEN_HOVER: Color = Color::from_rgba(0.651, 0.890, 0.631, 0.25);
const RED: Color = Color::from_rgb(0.953, 0.545, 0.659);
const BORDER: Color = Color::from_rgba(0.537, 0.706, 0.980, 0.20);
const BORDER_FOCUS: Color = Color::from_rgba(0.537, 0.706, 0.980, 0.45);
const BORDER_GREEN: Color = Color::from_rgba(0.651, 0.890, 0.631, 0.35);
const SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0.30);

// ── Radius ────────────────────────────────────────────────────────────────
const R: f32 = 12.0;
const RS: f32 = 8.0;

// ── Message ───────────────────────────────────────────────────────────────
#[derive(Debug, Clone)]
pub enum Message {
    DirectoryChosen(String),
    WallpapersScanned(Vec<WallpaperEntry>),
    WallpaperSelected(usize),
    ThumbnailLoaded(usize, iced::widget::image::Handle),
    SchemeChanged(String),
    ModeChanged(String),
    ContrastChanged(f64),
    Apply,
    ApplyDone(Result<(), String>),
    Refresh,
    BackendChanged(String),
    HyprlandChanged(bool),
    WaybarChanged(bool),
    WalkerChanged(bool),
}

#[derive(Debug, Clone)]
pub struct WallpaperEntry {
    pub path: PathBuf,
    pub name: String,
}

pub struct State {
    config: Config,
    wallpapers: Vec<WallpaperEntry>,
    thumbnails: Vec<Option<iced::widget::image::Handle>>,
    selected: Option<usize>,
    scheme: String,
    mode: String,
    contrast: f64,
    applying: bool,
    status: String,
    backend: String,
    enable_hyprland: bool,
    enable_waybar: bool,
    enable_walker: bool,
    directory_input: String,
    scheme_list: combo_box::State<String>,
    mode_list: combo_box::State<String>,
    backend_list: combo_box::State<String>,
}

pub fn boot() -> (State, Task<Message>) {
    let config = Config::load().unwrap_or_default();
    let dir = config
        .wallpaper_dirs
        .first()
        .cloned()
        .unwrap_or_else(|| PathBuf::from("~"))
        .to_string_lossy()
        .to_string();

    let scheme_list = combo_box::State::new(vec![
        "scheme-tonal-spot".into(), "scheme-vibrant".into(), "scheme-neutral".into(), "scheme-monochrome".into(),
        "expressive".into(), "fidelity".into(), "content".into(),
        "neutral".into(), "monochrome".into(), "rainbow".into(),
        "fruit-salad".into(),
    ]);
    let mode_list = combo_box::State::new(vec!["dark".into(), "light".into()]);
    let backend_list = combo_box::State::new(vec!["awww".into(), "hyprpaper".into()]);
    let wallpaper_dir = dir.clone();

    let state = State {
        directory_input: dir,
        wallpapers: Vec::new(),
        thumbnails: Vec::new(),
        selected: None,
        scheme: config.default_scheme.clone(),
        mode: config.default_mode.clone(),
        contrast: config.default_contrast,
        applying: false,
        status: "Ready".into(),
        backend: "awww".into(),
        enable_hyprland: true,
        enable_waybar: true,
        enable_walker: true,
        config,
        scheme_list,
        mode_list,
        backend_list,
    };

    let task = Task::perform(
        async move { scan_wallpapers(&wallpaper_dir).await },
        Message::WallpapersScanned,
    );

    (state, task)
}

fn scan_current_dir(state: &State) -> Task<Message> {
    let dir = state.directory_input.clone();
    Task::perform(
        async move { scan_wallpapers(&dir).await },
        Message::WallpapersScanned,
    )
}

fn load_thumbnail(state: &State, index: usize) -> Task<Message> {
    if let Some(entry) = state.wallpapers.get(index) {
        let path = entry.path.clone();
        let size = state.config.thumbnail_size;
        return Task::perform(
            async move {
                let handle = load_thumbnail_image(&path, size).await;
                (index, handle)
            },
            |(i, h)| Message::ThumbnailLoaded(i, h),
        );
    }
    Task::none()
}

// ── Update ────────────────────────────────────────────────────────────────
pub fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::DirectoryChosen(dir) => {
            state.directory_input = dir;
            scan_current_dir(state)
        }
        Message::WallpapersScanned(wallpapers) => {
            state.wallpapers = wallpapers;
            state.thumbnails = vec![None; state.wallpapers.len()];
            state.selected = state.wallpapers.first().map(|_| 0);
            state
                .wallpapers
                .first()
                .map(|_| load_thumbnail(state, 0))
                .unwrap_or(Task::none())
        }
        Message::WallpaperSelected(index) => {
            state.selected = Some(index);
            if index < state.thumbnails.len() && state.thumbnails[index].is_none() {
                load_thumbnail(state, index)
            } else {
                Task::none()
            }
        }
        Message::ThumbnailLoaded(index, handle) => {
            if index < state.thumbnails.len() {
                state.thumbnails[index] = Some(handle);
            }
            Task::none()
        }
        Message::SchemeChanged(s) => {
            state.scheme = s;
            Task::none()
        }
        Message::ModeChanged(m) => {
            state.mode = m;
            Task::none()
        }
        Message::ContrastChanged(c) => {
            state.contrast = c;
            Task::none()
        }
        Message::BackendChanged(b) => {
            state.backend = b;
            Task::none()
        }
        Message::HyprlandChanged(v) => {
            state.enable_hyprland = v;
            Task::none()
        }
        Message::WaybarChanged(v) => {
            state.enable_waybar = v;
            Task::none()
        }
        Message::WalkerChanged(v) => {
            state.enable_walker = v;
            Task::none()
        }
        Message::Refresh => scan_current_dir(state),
        Message::Apply => {
            if state.applying {
                return Task::none();
            }
            state.applying = true;
            state.status = "Applying...".into();

            let Some(selected) = state.selected else {
                state.applying = false;
                state.status = "No wallpaper selected.".into();
                return Task::none();
            };
            let Some(entry) = state.wallpapers.get(selected) else {
                state.applying = false;
                state.status = "Invalid selection.".into();
                return Task::none();
            };

            let wallpaper_path = entry.path.clone();
            let scheme = state.scheme.clone();
            let mode = state.mode.clone();
            let contrast = state.contrast;
            let config = state.config.clone();

            Task::perform(
                async move {
                    apply::apply(&config, &wallpaper_path, &scheme, &mode, contrast)
                        .map_err(|e| e.to_string())
                },
                Message::ApplyDone,
            )
        }
        Message::ApplyDone(result) => {
            state.applying = false;
            match result {
                Ok(()) => state.status = "Applied successfully!".into(),
                Err(e) => state.status = format!("Error: {}", e),
            }
            Task::none()
        }
    }
}

// ── Style helpers ─────────────────────────────────────────────────────────
fn glass_container() -> impl Fn(&iced::Theme) -> container::Style {
    |_| container::Style {
        background: Some(Background::Color(BG_DARK)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: R.into(),
        },
        shadow: Shadow {
            color: SHADOW,
            offset: iced::Vector::new(0.0, 4.0),
            blur_radius: 16.0,
        },
        text_color: Some(TEXT),
    }
}

fn glass_surface() -> impl Fn(&iced::Theme) -> container::Style {
    |_| container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            color: BORDER,
            width: 1.0,
            radius: RS.into(),
        },
        shadow: Shadow::default(),
        text_color: Some(TEXT),
    }
}

fn glass_input() -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    |_, status| {
        let border_color = match status {
            text_input::Status::Focused => BORDER_FOCUS,
            _ => BORDER,
        };
        text_input::Style {
            background: Background::Color(BG_ELEVATED),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: RS.into(),
            },
            icon: SUBTEXT,
            placeholder: SUBTEXT,
            value: TEXT,
            selection: BG_SELECTED,
        }
    }
}

fn glass_button(
    accent: Color,
    accent_border: Color,
    accent_hover: Color,
    accent_pressed: Color,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, text_color, border_color) = match status {
            button::Status::Active => (None, TEXT, accent_border),
            button::Status::Hovered => {
                (Some(Background::Color(accent_hover)), accent, accent)
            }
            button::Status::Pressed => {
                (Some(Background::Color(accent_pressed)), accent, accent)
            }
            button::Status::Disabled => (None, SUBTEXT, BORDER),
        };
        button::Style {
            background: bg,
            text_color,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: RS.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

fn glass_slider() -> impl Fn(&iced::Theme, slider::Status) -> slider::Style {
    |_, _| slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(Color::from_rgba(0.537, 0.706, 0.980, 0.50)),
                Background::Color(Color::from_rgba(0.537, 0.706, 0.980, 0.12)),
            ),
            width: 4.0,
            border: Border::default(),
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 7.0 },
            background: Background::Color(BLUE),
            border_width: 0.0,
            border_color: Color::BLACK,
        },
    }
}

fn glass_toggler(on: bool) -> impl Fn(&iced::Theme, toggler::Status) -> toggler::Style {
    move |_, _| {
        let c = if on { GREEN } else { SUBTEXT };
        toggler::Style {
            background: if on {
                Color::from_rgba(0.651, 0.890, 0.631, 0.25)
            } else {
                Color::from_rgba(0.651, 0.678, 0.784, 0.15)
            },
            background_border_width: 0.0,
            background_border_color: Color::TRANSPARENT,
            foreground: c,
            foreground_border_width: 0.0,
            foreground_border_color: Color::TRANSPARENT,
        }
    }
}

fn glass_scrollable() -> impl Fn(&iced::Theme, scrollable::Status) -> scrollable::Style {
    |_, _| scrollable::Style {
        container: container::Style {
            background: None,
            border: Border::default(),
            shadow: Shadow::default(),
            text_color: None,
        },
        vertical_rail: scrollable::Rail {
            background: Some(Background::Color(Color::from_rgba(
                0.537, 0.706, 0.980, 0.06,
            ))),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 4.0.into(),
            },
            scroller: scrollable::Scroller {
                color: Color::from_rgba(0.537, 0.706, 0.980, 0.30),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 4.0.into(),
                },
            },
        },
        horizontal_rail: scrollable::Rail {
            background: None,
            border: Border::default(),
            scroller: scrollable::Scroller {
                color: Color::TRANSPARENT,
                border: Border::default(),
            },
        },
        gap: None,
    }
}

// ── View ──────────────────────────────────────────────────────────────────
pub fn view(state: &State) -> Element<'_, Message> {
    container(
        column![
            view_header(),
            container(view_controls(state)).style(glass_surface()).padding([12_u16, 16_u16]).width(Fill),
            container(view_body(state)).width(Fill).height(Fill),
            container(view_footer(state)).style(glass_surface()).padding([10_u16, 16_u16]).width(Fill),
        ]
        .spacing(0),
    )
    .style(glass_container())
    .padding(20)
    .width(Fill)
    .height(Fill)
    .into()
}

fn view_header() -> Element<'static, Message> {
    row![
        widget::text("󰸉  Wallpaper Picker").size(20).color(TEXT),
        horizontal_space(),
        widget::text("material-you").size(12).color(SUBTEXT),
    ]
    .align_y(iced::Alignment::Center)
    .padding(Padding::new(0.0).right(16.0))
    .into()
}

fn view_controls(state: &State) -> Element<'_, Message> {
    let dir = row![
        text("Directory").size(12).color(SUBTEXT),
        text_input("~/Pictures/Wallpapers", &state.directory_input)
            .on_input(Message::DirectoryChosen)
            .style(glass_input())
            .width(280),
        button(text("󰔄").size(14))
            .on_press(Message::Refresh)
            .style(glass_button(TEXT, BORDER_FOCUS, BG_HOVER, BG_SELECTED))
            .padding([4, 10]),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    let cfg = row![
        combo_box::ComboBox::new(
            &state.scheme_list,
            "Scheme",
            Some(&state.scheme),
            Message::SchemeChanged,
        )
        .input_style(glass_input())
        .width(150),
        combo_box::ComboBox::new(
            &state.mode_list,
            "Mode",
            Some(&state.mode),
            Message::ModeChanged,
        )
        .input_style(glass_input())
        .width(110),
        combo_box::ComboBox::new(
            &state.backend_list,
            "Backend",
            Some(&state.backend),
            Message::BackendChanged,
        )
        .input_style(glass_input())
        .width(120),
        text("Contrast").size(12).color(SUBTEXT),
        slider(-1.0..=1.0, state.contrast, Message::ContrastChanged)
            .style(glass_slider())
            .width(140),
        text(format!("{:.2}", state.contrast))
            .size(12)
            .color(SUBTEXT)
            .width(36),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    let toggles = row![
        toggler(state.enable_hyprland)
            .on_toggle(Message::HyprlandChanged)
            .label("Hyprland")
            .style(glass_toggler(state.enable_hyprland)),
        toggler(state.enable_waybar)
            .on_toggle(Message::WaybarChanged)
            .label("Waybar")
            .style(glass_toggler(state.enable_waybar)),
        toggler(state.enable_walker)
            .on_toggle(Message::WalkerChanged)
            .label("Walker")
            .style(glass_toggler(state.enable_walker)),
        horizontal_space(),
    ]
    .spacing(16)
    .align_y(iced::Alignment::Center);

    column![dir, cfg, toggles].spacing(8).into()
}

fn view_body(state: &State) -> Element<'_, Message> {
    if state.wallpapers.is_empty() {
        return container(
            column![
                widget::text("󰸉").size(48).color(SUBTEXT),
                text("No wallpapers found").size(18).color(SUBTEXT),
                text("Check your directory path above").size(13).color(SUBTEXT),
            ]
            .spacing(8)
            .align_x(iced::Alignment::Center),
        )
        .center_x(Fill)
        .center_y(Fill)
        .width(Fill)
        .height(Fill)
        .into();
    }

    let thumb_grid = view_thumbnail_grid(state);

    let content: Element<Message> =
        match state.selected.and_then(|sel| state.thumbnails.get(sel).and_then(|t| t.clone())) {
            Some(handle) => {
                let name = &state.wallpapers[state.selected.unwrap()].name;
                let preview = column![
                    widget::image(handle)
                        .width(Fill)
                        .height(Fill)
                        .content_fit(iced::ContentFit::Contain),
                    container(text(name).size(14).color(TEXT))
                        .width(Fill)
                        .padding(Padding::new(0.0).top(8.0)),
                ]
                .height(Fill);

                let preview_card = container(preview)
                    .style(|_: &iced::Theme| container::Style {
                        background: Some(Background::Color(BG_ELEVATED)),
                        border: Border {
                            color: BORDER_FOCUS,
                            width: 1.0,
                            radius: R.into(),
                        },
                        shadow: Shadow::default(),
                        text_color: None,
                    })
                    .padding(12)
                    .width(Fill)
                    .height(Fill);

                row![
                    scrollable(thumb_grid)
                        .style(glass_scrollable())
                        .width(FillPortion(6))
                        .height(Fill),
                    preview_card.width(FillPortion(4)).height(Fill),
                ]
                .spacing(12)
                .height(Fill)
                .into()
            }
            None => scrollable(thumb_grid)
                .style(glass_scrollable())
                .width(Fill)
                .height(Fill)
                .into(),
        };

    content
}

fn view_thumbnail_grid(state: &State) -> Element<'_, Message> {
    let px = state.config.thumbnail_size as f32;
    let mut grid = Column::new().spacing(8);
    let mut current_row = Row::new().spacing(8);

    for (i, entry) in state.wallpapers.iter().enumerate() {
        let thumb = state.thumbnails.get(i).and_then(|t| t.clone());
        let selected = state.selected == Some(i);
        let btn = make_thumb(entry, thumb, px, i, selected);
        current_row = current_row.push(btn);

        if (i + 1) % 3 == 0 || i == state.wallpapers.len() - 1 {
            grid = grid.push(current_row);
            current_row = Row::new().spacing(8);
        }
    }

    grid.into()
}

fn make_thumb(
    entry: &WallpaperEntry,
    thumb: Option<iced::widget::image::Handle>,
    px: f32,
    index: usize,
    selected: bool,
) -> Element<'static, Message> {
    let name = entry.name.clone();
    let img_w = px - 4.0;
    let img_h = px * 0.65;

    let img: Element<'static, Message> = match thumb {
        Some(h) => widget::image(h)
            .width(img_w)
            .height(img_h)
            .content_fit(iced::ContentFit::Cover)
            .into(),
        None => container(text("..."))
            .center_x(Fill)
            .center_y(Fill)
            .width(img_w)
            .height(img_h)
            .into(),
    };

    let card = column![
        img,
        container(text(name).size(11))
            .width(Fill)
            .padding(Padding::new(0.0).top(6.0)),
    ]
    .spacing(0);

    let border_c = if selected {
        BLUE
    } else {
        Color::from_rgba(0.537, 0.706, 0.980, 0.10)
    };
    let bg = if selected {
        BG_SELECTED
    } else {
        Color::from_rgba(0.118, 0.118, 0.180, 0.35)
    };

    let styled = container(card)
        .width(px)
        .height(px)
        .style(move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(bg)),
            border: Border {
                color: border_c,
                width: if selected { 2.0 } else { 1.0 },
                radius: RS.into(),
            },
            shadow: if selected {
                Shadow {
                    color: Color::from_rgba(0.537, 0.706, 0.980, 0.12),
                    offset: iced::Vector::new(0.0, 2.0),
                    blur_radius: 8.0,
                }
            } else {
                Shadow::default()
            },
            text_color: Some(TEXT),
        })
        .padding(6);

    button(styled)
        .on_press(Message::WallpaperSelected(index))
        .style(button::text)
        .padding(0)
        .into()
}

fn view_footer(state: &State) -> Element<'_, Message> {
    let status_color = if state.status.starts_with("Applied") {
        GREEN
    } else if state.status.starts_with("Error") {
        RED
    } else {
        SUBTEXT
    };

    let status = text(&state.status).size(13).color(status_color);

    let label = if state.applying {
        "󰌪  Applying..."
    } else {
        "󰸉  Apply"
    };
    let mut btn: iced::widget::Button<'_, Message> = button(text(label).size(14))
        .style(glass_button(GREEN, BORDER_GREEN, GREEN_HOVER, GREEN_DIM))
        .padding([8, 24]);
    if !state.applying && state.selected.is_some() {
        btn = btn.on_press(Message::Apply);
    }

    let row: Row<'_, Message> = row![
        status,
        horizontal_space(),
        btn,
    ]
    .align_y(iced::Alignment::Center);
    row.into()
}

// ── Async helpers ─────────────────────────────────────────────────────────
async fn scan_wallpapers(dir: &str) -> Vec<WallpaperEntry> {
    let exts = ["jpg", "jpeg", "png", "webp", "bmp", "gif", "jxl"];
    let dir = if dir.starts_with('~') {
        let home = dirs::home_dir().unwrap_or_default();
        PathBuf::from(dir.replacen('~', &home.to_string_lossy(), 1))
    } else {
        PathBuf::from(dir)
    };

    if !dir.exists() {
        return Vec::new();
    }

    let mut wallpapers: Vec<_> = WalkDir::new(&dir)
        .max_depth(2)
        .into_iter()
        .flatten()
        .filter(|e| {
            e.path().is_file()
                && e.path()
                    .extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| exts.contains(&ext.to_lowercase().as_str()))
                    .unwrap_or(false)
        })
        .map(|e| WallpaperEntry {
            path: e.path().to_path_buf(),
            name: e
                .path()
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("unknown")
                .to_string(),
        })
        .collect();

    wallpapers.sort_by(|a, b| a.name.cmp(&b.name));
    wallpapers
}

async fn load_thumbnail_image(
    path: &PathBuf,
    size: u32,
) -> iced::widget::image::Handle {
    let result = tokio::task::spawn_blocking({
        let path = path.clone();
        move || -> Option<iced::widget::image::Handle> {
            let img = ::image::open(&path).ok()?;
            let thumb = img.thumbnail(size, size);
            let mut buf = std::io::Cursor::new(Vec::new());
            thumb
                .write_to(&mut buf, ::image::ImageFormat::Png)
                .ok()?;
            Some(iced::widget::image::Handle::from_bytes(
                buf.into_inner(),
            ))
        }
    })
    .await;

    result.unwrap_or(None).unwrap_or_else(|| {
        iced::widget::image::Handle::from_rgba(
            size,
            size,
            vec![0u8; size as usize * size as usize * 4],
        )
    })
}
