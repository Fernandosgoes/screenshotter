//! Seta do mouse própria do app, para nunca aparecer a "seta com bolinha girando".
//!
//! Enquanto algum programa está abrindo (muito comum logo após ligar o PC, quando vários
//! apps sobem juntos), o Windows troca a seta padrão do sistema (IDC_ARROW) pela seta de
//! "aplicativo iniciando", em todas as janelas. A troca só vale para o handle compartilhado
//! da seta padrão: cursores próprios (como o I de texto, ou o do Lightshot) ficam intactos.
//! Por isso usamos uma cópia da seta do sistema: mesma imagem, handle nosso, sem bolinha.

use std::sync::OnceLock;
use windows::Win32::UI::WindowsAndMessaging::{CopyIcon, HCURSOR, HICON, IDC_ARROW, LoadCursorW, SetCursor};

/// Handle da cópia (como número, para caber num static). 0 = cópia falhou.
static ARROW: OnceLock<isize> = OnceLock::new();

/// Seta própria. Criada na primeira chamada e mantida até o app fechar.
pub fn arrow() -> HCURSOR {
    let h = *ARROW.get_or_init(|| unsafe {
        LoadCursorW(None, IDC_ARROW)
            .ok()
            .and_then(|sys| CopyIcon(HICON(sys.0)).ok())
            .map_or(0, |c| c.0 as isize)
    });
    if h != 0 {
        HCURSOR(h as *mut _)
    } else {
        // Sem cópia, usa a do sistema (pode mostrar a bolinha, mas funciona).
        unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() }
    }
}

/// Aplica a seta própria agora (para WM_SETCURSOR).
pub fn set_arrow() {
    unsafe {
        SetCursor(Some(arrow()));
    }
}
