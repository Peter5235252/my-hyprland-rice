mod apply;
mod app;
mod colors;
mod config;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let args: Vec<String> = std::env::args().collect();
    if args.len() > 1 {
        match args[1].as_str() {
            "apply" => {
                let config = config::Config::load()?;
                let wallpaper = args.get(2).expect("Usage: wallpicker apply <path>");
                let scheme = args.get(3).map(|s| s.as_str()).unwrap_or("scheme-tonal-spot");
                let mode = args.get(4).map(|s| s.as_str()).unwrap_or("dark");
                apply::apply(&config, wallpaper.as_ref(), scheme, mode, 0.0)?;
                println!("Wallpaper applied.");
                return Ok(());
            }
            _ => {
                eprintln!("Usage: wallpicker [apply <path> [scheme] [mode]]");
                eprintln!("       wallpicker (launches GUI)");
                std::process::exit(1);
            }
        }
    }

    iced::application("Wallpicker", app::update, app::view)
        .theme(|_| iced::Theme::CatppuccinMocha)
        .settings(iced::Settings {
            id: Some("wallpicker".into()),
            default_font: iced::Font::with_name("MesloLGM Nerd Font"),
            ..Default::default()
        })
        .window(iced::window::Settings {
            size: iced::Size::new(1280.0, 860.0),
            min_size: Some(iced::Size::new(900.0, 640.0)),
            transparent: true,
            decorations: true,
            ..Default::default()
        })
        .run_with(app::boot)?;

    apply::cleanup_dead_instances();

    Ok(())
}
