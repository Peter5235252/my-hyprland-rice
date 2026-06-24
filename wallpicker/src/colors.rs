use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
pub struct MatugenOutput {
    pub colors: ColorsMap,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ColorsMap {
    #[serde(flatten)]
    pub colors: HashMap<String, ColorVariant>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ColorVariant {
    pub dark: ColorEntry,
    #[serde(default)]
    pub default: Option<ColorEntry>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ColorEntry {
    pub color: String,
}

#[derive(Debug, Clone)]
pub struct Palette {
    pub primary: String,
    pub on_primary: String,
    pub primary_container: String,
    pub on_primary_container: String,
    pub secondary: String,
    pub on_secondary: String,
    pub tertiary: String,
    pub on_tertiary: String,
    pub background: String,
    pub on_background: String,
    pub surface: String,
    pub on_surface: String,
    pub surface_variant: String,
    pub on_surface_variant: String,
    pub outline: String,
    pub outline_variant: String,
    pub error: String,
    pub on_error: String,
    pub error_container: String,
    pub inverse_primary: String,
    pub inverse_surface: String,
    pub shadow: String,
}

impl Palette {
    pub fn extract(output: &MatugenOutput) -> Self {
        let c = &output.colors.colors;
        Self {
            primary: Self::get_rgb(c, "primary"),
            on_primary: Self::get_rgb(c, "on_primary"),
            primary_container: Self::get_rgb(c, "primary_container"),
            on_primary_container: Self::get_rgb(c, "on_primary_container"),
            secondary: Self::get_rgb(c, "secondary"),
            on_secondary: Self::get_rgb(c, "on_secondary"),
            tertiary: Self::get_rgb(c, "tertiary"),
            on_tertiary: Self::get_rgb(c, "on_tertiary"),
            background: Self::get_rgb(c, "background"),
            on_background: Self::get_rgb(c, "on_background"),
            surface: Self::get_rgb(c, "surface"),
            on_surface: Self::get_rgb(c, "on_surface"),
            surface_variant: Self::get_rgb(c, "surface_variant"),
            on_surface_variant: Self::get_rgb(c, "on_surface_variant"),
            outline: Self::get_rgb(c, "outline"),
            outline_variant: Self::get_rgb(c, "outline_variant"),
            error: Self::get_rgb(c, "error"),
            on_error: Self::get_rgb(c, "on_error"),
            error_container: Self::get_rgb(c, "error_container"),
            inverse_primary: Self::get_rgb(c, "inverse_primary"),
            inverse_surface: Self::get_rgb(c, "inverse_surface"),
            shadow: Self::get_rgb(c, "shadow"),
        }
    }

    fn get_rgb(map: &HashMap<String, ColorVariant>, key: &str) -> String {
        map.get(key)
            .and_then(|v| {
                let entry = v.default.as_ref().unwrap_or(&v.dark);
                Some(entry.color.clone())
            })
            .unwrap_or_else(|| "rgb(0, 0, 0)".into())
    }

    pub fn run_matugen(image_path: &str, scheme: &str, mode: &str, contrast: f64) -> color_eyre::Result<Self> {
        let mut cmd = std::process::Command::new("matugen");
        cmd.arg("image").arg(image_path);
        cmd.arg("-j").arg("rgb");
        cmd.arg("-t").arg(scheme);
        cmd.arg("-m").arg(mode);
        cmd.arg("--prefer").arg("darkness");
        cmd.arg("--source-color-index").arg("0");

        if contrast != 0.0 {
            cmd.arg("--contrast").arg(contrast.to_string());
        }

        let output = cmd.output()?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            color_eyre::eyre::bail!("matugen failed: {}", stderr);
        }

        let json: MatugenOutput = serde_json::from_slice(&output.stdout)?;
        Ok(Self::extract(&json))
    }

    pub fn active_border(&self) -> &str { &self.primary }

    pub fn inactive_border(&self) -> &str { &self.surface_variant }

    pub fn render_lua(&self) -> String {
        format!(
            r#"local colors = {{
  active_border = "{primary}",
  inactive_border = "{inactive}",
  primary = "{primary}",
  on_primary = "{on_primary}",
  primary_container = "{primary_container}",
  on_primary_container = "{on_primary_container}",
  secondary = "{secondary}",
  on_secondary = "{on_secondary}",
  tertiary = "{tertiary}",
  on_tertiary = "{on_tertiary}",
  background = "{bg}",
  on_background = "{on_bg}",
  surface = "{surface}",
  on_surface = "{on_surface}",
  surface_variant = "{surface_variant}",
  on_surface_variant = "{on_surface_variant}",
  outline = "{outline}",
  outline_variant = "{outline_variant}",
  error = "{error}",
  on_error = "{on_error}",
  error_container = "{error_container}",
  inverse_primary = "{inverse_primary}",
  inverse_surface = "{inverse_surface}",
  shadow = "{shadow}",
}}
return colors
"#,
            primary = self.primary,
            inactive = self.inactive_border(),
            on_primary = self.on_primary,
            primary_container = self.primary_container,
            on_primary_container = self.on_primary_container,
            secondary = self.secondary,
            on_secondary = self.on_secondary,
            tertiary = self.tertiary,
            on_tertiary = self.on_tertiary,
            bg = self.background,
            on_bg = self.on_background,
            surface = self.surface,
            on_surface = self.on_surface,
            surface_variant = self.surface_variant,
            on_surface_variant = self.on_surface_variant,
            outline = self.outline,
            outline_variant = self.outline_variant,
            error = self.error,
            on_error = self.on_error,
            error_container = self.error_container,
            inverse_primary = self.inverse_primary,
            inverse_surface = self.inverse_surface,
            shadow = self.shadow,
        )
    }

    pub fn render_waybar_css(&self) -> String {
        format!(
            "@define-color accent {primary};\n\
             @define-color background {bg};\n\
             @define-color surface {surface};\n\
             @define-color text {text};\n\
             @define-color error {error};\n\
             @define-color border {border};\n\
             @define-color muted {muted};\n\
             /* Glass UI variants (pre-multiplied for GTK3) */\n\
             @define-color bg-glass {bg_glass};\n\
             @define-color accent-glass {accent_glass};\n\
             @define-color border-glass {border_glass};\n\
             @define-color error-glass {error_glass};\n\
             @define-color error-hover {error_hover};\n",
            primary = self.primary,
            bg = self.background,
            surface = self.surface,
            text = self.on_background,
            error = self.error,
            border = self.outline_variant,
            muted = self.on_surface_variant,
            bg_glass = self.to_rgba(&self.background, 0.75),
            accent_glass = self.to_rgba(&self.primary, 0.15),
            border_glass = self.to_rgba(&self.primary, 0.30),
            error_glass = self.to_rgba(&self.error, 0.12),
            error_hover = self.to_rgba(&self.error, 0.25),
        )
    }

    fn to_rgba(&self, rgb: &str, alpha: f64) -> String {
        let inner = rgb.trim_start_matches("rgb(").trim_end_matches(")");
        format!("rgba({}, {:.2})", inner, alpha)
    }

    pub fn render_walker_css(&self) -> String {
        const TEMPLATE: &str = include_str!("walker_theme.css");
        TEMPLATE
            .replace("{{BG}}", &self.background)
            .replace("{{ACCENT}}", &self.primary)
            .replace("{{TEXT}}", &self.on_background)
            .replace("{{ERROR}}", &self.error)
            .replace("{{MUTED}}", &self.on_surface_variant)
            .replace("{{BG_GLASS}}", &self.to_rgba(&self.background, 0.15))
            .replace("{{ACCENT_GLASS}}", &self.to_rgba(&self.primary, 0.20))
            .replace("{{ACCENT_BORDER}}", &self.to_rgba(&self.primary, 0.30))
            .replace("{{BORDER_SUBTLE}}", &self.to_rgba(&self.primary, 0.15))
            .replace("{{BORDER_ACCENT}}", &self.to_rgba(&self.primary, 0.50))
            .replace("{{INPUT_GLASS}}", &self.to_rgba(&self.background, 0.30))
            .replace("{{SELECTION}}", &self.to_rgba(&self.primary, 0.30))
            .replace("{{DIVIDER}}", &self.to_rgba(&self.on_background, 0.10))
            .replace("{{MUTED_GLASS}}", &self.to_rgba(&self.on_surface_variant, 0.50))
    }

    pub fn render_wlogout_css(&self) -> String {
        format!(
            "* {{\n\
               background-image: none;\n\
               box-shadow: none;\n\
               font-family: \"MesloLGM Nerd Font\", monospace;\n\
             }}\n\
             \n\
             window {{\n\
               background: {bg};\n\
               border: 2px solid {accent_border};\n\
\
             }}\n\
             \n\
             box {{\n\
               padding: 75px 28px;\n\
             }}\n\
             \n\
             button {{\n\
               background: {btn_bg};\n\
               color: {text_muted};\n\
               border: 1px solid {border_subtle};\n\
               border-radius: 14px;\n\
               min-width: 100px;\n\
               min-height: 85px;\n\
               margin: 12px;\n\
               padding: 0;\n\
               font-size: 28px;\n\
             }}\n\
             \n\
             button:hover {{\n\
               background: {accent_glass};\n\
               color: {text};\n\
               border: 1px solid {accent_strong};\n\
             }}\n\
             \n\
             #shutdown {{\n\
               color: {error_muted};\n\
               border: 1px solid {error_subtle};\n\
             }}\n\
             \n\
             #shutdown:hover {{\n\
               background: {error_glass};\n\
               color: {error};\n\
               border: 1px solid {error_strong};\n\
             }}",
            bg = self.to_rgba(&self.background, 0.28),
            accent_border = self.to_rgba(&self.primary, 0.30),
            btn_bg = self.to_rgba(&self.background, 0.40),
            text_muted = self.to_rgba(&self.on_background, 0.85),
            border_subtle = self.to_rgba(&self.primary, 0.20),
            accent_glass = self.to_rgba(&self.primary, 0.20),
            text = &self.on_background,
            accent_strong = self.to_rgba(&self.primary, 0.60),
            error_muted = self.to_rgba(&self.error, 0.85),
            error_subtle = self.to_rgba(&self.error, 0.20),
            error_glass = self.to_rgba(&self.error, 0.20),
            error = &self.error,
            error_strong = self.to_rgba(&self.error, 0.60),
        )
    }
}
