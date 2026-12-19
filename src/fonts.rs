//! Fontes embutidas no .exe (Bricolage Grotesque, Poppins, Orbitron, Inter e Cascadia Code,
//! todas SIL OFL). A Segoe UI não entra aqui: já vem com o Windows.
//! Ficam registradas só para este processo: não instalam nada no Windows, e os textos saem
//! iguais em outros computadores.

use std::ffi::c_void;
use windows::Win32::Graphics::Gdi::AddFontMemResourceEx;

const FONTS: [&[u8]; 6] = [
    include_bytes!("../assets/fonts/BricolageGrotesque-Variable.ttf"),
    include_bytes!("../assets/fonts/Poppins-Regular.ttf"),
    include_bytes!("../assets/fonts/Poppins-Bold.ttf"),
    include_bytes!("../assets/fonts/Orbitron-Variable.ttf"),
    include_bytes!("../assets/fonts/InterVariable.ttf"),
    include_bytes!("../assets/fonts/CascadiaCode-Variable.ttf"),
];

#[cfg(test)]
mod tests {
    use crate::config::TextFont;
    use windows::Win32::Graphics::Gdi::{
        CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateFontW, DEFAULT_CHARSET, DeleteDC,
        DeleteObject, GetTextFaceW, HGDIOBJ, OUT_DEFAULT_PRECIS, SelectObject,
    };
    use windows::core::{HSTRING, PCWSTR};

    /// Nome da fonte que o Windows realmente usa quando pedimos `family` com esse peso.
    fn face_of(family: &str, weight: i32) -> String {
        let name = HSTRING::from(family);
        unsafe {
            let dc = CreateCompatibleDC(None);
            let font = CreateFontW(-24, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, PCWSTR(name.as_ptr()));
            let old = SelectObject(dc, HGDIOBJ(font.0));
            let mut buf = [0u16; 64];
            let n = GetTextFaceW(dc, Some(&mut buf));
            SelectObject(dc, old);
            let _ = DeleteObject(HGDIOBJ(font.0));
            let _ = DeleteDC(dc);
            String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize])
        }
    }

    /// Cada fonte da lista tem que ser achada pelo nome; se não, o Windows troca por outra
    /// sem avisar e o texto sai em Arial (foi o que aconteceu com a Bricolage por um tempo).
    #[test]
    fn every_text_font_resolves_by_name() {
        super::load();
        for f in TextFont::ALL {
            assert_eq!(face_of(f.face(), 600), f.face(), "fonte {:?} não foi encontrada pelo nome", f);
        }
    }
}

/// Registra as fontes embutidas. Chamar uma vez, antes de criar qualquer fonte.
pub fn load() {
    for data in FONTS {
        let mut n = 0u32;
        unsafe {
            AddFontMemResourceEx(data.as_ptr() as *const c_void, data.len() as u32, None, &mut n);
        }
    }
}
