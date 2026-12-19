use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HotkeyChoice {
    #[default]
    ShiftBackspace,
    ShiftInsert,
    PrtScn,
    ShiftPrtScn,
    /// Combinação escolhida pelo usuário (ver `Settings::custom_hotkey`).
    Custom,
}

/// Formato sugerido no "Salvar como". O usuário ainda pode digitar outra extensão.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ImageFormat {
    #[default]
    Jpg,
    Png,
}

/// Fonte do texto desenhado nas anotações. Bricolage Grotesque é a padrão.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextFont {
    #[default]
    Bricolage,
    Poppins,
    Orbitron,
    /// Fonte de interface do Windows (a mesma do VS Code). Já vem instalada, não é embutida.
    SegoeUi,
    /// Parecida com a Segoe UI, mas embutida: sai igual em qualquer PC.
    Inter,
    /// Fonte de código do VS Code e do Windows Terminal (largura fixa).
    Cascadia,
}

impl TextFont {
    pub const ALL: [TextFont; 6] = [
        TextFont::Bricolage,
        TextFont::Poppins,
        TextFont::Orbitron,
        TextFont::SegoeUi,
        TextFont::Inter,
        TextFont::Cascadia,
    ];

    /// Nome exato da versão seminegrito (peso dos textos), como o GDI a conhece. Fontes
    /// variáveis aparecem no Windows como uma família por peso, com nomes próprios: pedir só
    /// "Bricolage Grotesque" não acha nada e o Windows troca por Arial sem avisar.
    /// O teste `fonts::every_text_font_resolves_by_name` garante que todos existem.
    pub fn face(self) -> &'static str {
        match self {
            TextFont::Bricolage => "Bricolage Grotesque 14pt SemiBold",
            TextFont::Poppins => "Poppins",
            TextFont::Orbitron => "Orbitron SemiBold",
            TextFont::SegoeUi => "Segoe UI Semibold",
            TextFont::Inter => "Inter Variable Text SemiBold",
            TextFont::Cascadia => "Cascadia Code SemiBold",
        }
    }

    /// Nome curto para o botão das configurações.
    pub fn label(self) -> &'static str {
        match self {
            TextFont::Bricolage => "Bricolage",
            TextFont::Poppins => "Poppins",
            TextFont::Orbitron => "Orbitron",
            TextFont::SegoeUi => "Segoe UI",
            TextFont::Inter => "Inter",
            TextFont::Cascadia => "Cascadia Code",
        }
    }
}

/// Cor de destaque da janela de configurações (a bolinha no canto superior direito).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Accent {
    #[default]
    Grafite,
    Azul,
}

impl Accent {
    /// Cor em 0xRRGGBB.
    pub fn rgb(self) -> u32 {
        match self {
            Accent::Grafite => 0x272C38,
            Accent::Azul => 0x1E6BFF,
        }
    }
}

/// Atalho personalizado: `mods` usa os bits de MOD_ALT (1), MOD_CONTROL (2) e MOD_SHIFT (4);
/// `vk` é a tecla virtual do Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hotkey {
    pub mods: u32,
    pub vk: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Color {
    Yellow,
    Blue,
    Green,
    Red,
    Black,
    White,
}

impl Color {
    pub const ALL: [Color; 6] = [
        Color::Yellow,
        Color::Blue,
        Color::Green,
        Color::Red,
        Color::Black,
        Color::White,
    ];

    /// Cor em formato COLORREF do Win32 (0x00BBGGRR).
    pub fn colorref(self) -> u32 {
        match self {
            Color::Yellow => 0x0000_FFFF,
            Color::Blue => 0x00FF_0000,
            Color::Green => 0x0000_C000,
            Color::Red => 0x0000_00FF,
            Color::Black => 0x0000_0000,
            Color::White => 0x00FF_FFFF,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hotkey: HotkeyChoice,
    /// Usado quando `hotkey` é `Custom`.
    pub custom_hotkey: Option<Hotkey>,
    pub start_with_windows: bool,
    pub stroke_width: u32,
    pub text_size: u32,
    /// Última cor escolhida durante uma captura. Vira a cor da próxima captura
    /// (gravada ao fechar a captura, só quando o usuário trocou de cor).
    pub default_color: Color,
    /// Qualidade do JPEG ao salvar (1 a 100). Menor = arquivo mais leve.
    pub jpeg_quality: u8,
    /// Formato padrão do "Salvar como".
    pub save_format: ImageFormat,
    /// Fonte do texto das anotações.
    pub text_font: TextFont,
    /// Cor de destaque da janela de configurações.
    pub accent: Accent,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: HotkeyChoice::ShiftBackspace,
            custom_hotkey: None,
            start_with_windows: false,
            stroke_width: 3,
            text_size: 18,
            default_color: Color::Red,
            jpeg_quality: 80,
            save_format: ImageFormat::Jpg,
            text_font: TextFont::Bricolage,
            accent: Accent::Grafite,
        }
    }
}

impl Settings {
    /// Nunca falha: arquivo ausente ou inválido vira o padrão.
    pub fn load(path: &Path) -> Settings {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let s = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(path, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_prd() {
        let s = Settings::default();
        assert_eq!(s.hotkey, HotkeyChoice::ShiftBackspace);
        assert!(!s.start_with_windows);
        assert_eq!(s.stroke_width, 3);
        assert_eq!(s.text_size, 18);
        assert_eq!(s.default_color, Color::Red);
        assert_eq!(s.jpeg_quality, 80);
    }

    #[test]
    fn old_settings_with_text_background_still_load() {
        // Arquivos antigos tinham "text_background"; o campo foi removido e deve ser ignorado.
        let dir = std::env::temp_dir().join("shot_cfg_old");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.json");
        std::fs::write(&p, r#"{ "stroke_width": 5, "text_background": true }"#).unwrap();
        assert_eq!(Settings::load(&p).stroke_width, 5);
    }

    #[test]
    fn save_format_round_trips() {
        let dir = std::env::temp_dir().join("shot_cfg_fmt");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.json");
        let s = Settings { save_format: ImageFormat::Png, ..Settings::default() };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p).save_format, ImageFormat::Png);
    }

    #[test]
    fn text_font_and_accent_round_trip() {
        let dir = std::env::temp_dir().join("shot_cfg_font");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.json");
        let s = Settings { text_font: TextFont::Orbitron, accent: Accent::Azul, ..Settings::default() };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p), s);
    }

    #[test]
    fn custom_hotkey_round_trips() {
        let dir = std::env::temp_dir().join("shot_cfg_hk");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.json");
        let s = Settings {
            hotkey: HotkeyChoice::Custom,
            custom_hotkey: Some(Hotkey { mods: 2 | 4, vk: 0x53 }),
            ..Settings::default()
        };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p), s);
    }

    #[test]
    fn blue_is_pure_blue_colorref() {
        assert_eq!(Color::Blue.colorref(), 0x00FF_0000);
    }

    #[test]
    fn invalid_file_falls_back_to_defaults() {
        let dir = std::env::temp_dir().join("shot_cfg_invalid");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.json");
        std::fs::write(&p, "{ isto não é json").unwrap();
        assert_eq!(Settings::load(&p), Settings::default());
    }

    #[test]
    fn round_trip_save_load() {
        let dir = std::env::temp_dir().join("shot_cfg_rt");
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("settings.json");
        let s = Settings {
            stroke_width: 7,
            default_color: Color::Blue,
            ..Settings::default()
        };
        s.save(&p).unwrap();
        assert_eq!(Settings::load(&p), s);
    }
}
