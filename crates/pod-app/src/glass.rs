//! Vidro de verdade: o compositor do Windows desfoca, ao vivo, o que está atrás da janela.
//!
//! É um visual de `Windows.UI.Composition` com o pincel "host backdrop", embaixo da árvore DirectComposition
//! que já desenha o cartão, no mesmo `HWND`. A camada só guarda uma forma: não tem timer, não captura a
//! tela e não produz quadros próprios. Só APIs públicas (Windows 11); onde não existir, `Glass::new` falha e
//! o cartão volta à superfície quase opaca. É a mesma técnica da barra do Dockn't.

use std::cell::{Cell, RefCell};

use windows::core::{Interface, Result, BOOL};
use windows::System::DispatcherQueueController;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{CompositionRoundedRectangleGeometry, Compositor, SpriteVisual, Visual};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_HOSTBACKDROPBRUSH};
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::{CreateDispatcherQueueController, DispatcherQueueOptions, DQTAT_COM_NONE, DQTYPE_THREAD_CURRENT};
use windows_numerics::Vector2;

/// Um por thread de UI: o compositor precisa da fila de despacho, atendida pelo loop de mensagens do app.
#[derive(Clone)]
struct Shared {
    compositor: Compositor,
    _queue: DispatcherQueueController,
}

thread_local! {
    static SHARED: RefCell<Option<Shared>> = const { RefCell::new(None) };
}

fn shared() -> Result<Shared> {
    SHARED.with(|cache| {
        if let Some(s) = cache.borrow().as_ref() {
            return Ok(s.clone());
        }
        // SAFETY: cria a fila desta thread uma única vez; o COM já foi iniciado por quem roda o loop.
        let queue = unsafe {
            CreateDispatcherQueueController(DispatcherQueueOptions {
                dwSize: std::mem::size_of::<DispatcherQueueOptions>() as u32,
                threadType: DQTYPE_THREAD_CURRENT,
                apartmentType: DQTAT_COM_NONE,
            })?
        };
        let s = Shared { compositor: Compositor::new()?, _queue: queue };
        *cache.borrow_mut() = Some(s.clone());
        Ok(s)
    })
}

/// Camada desfocada de uma janela inteira, com cantos arredondados.
pub struct Glass {
    target: DesktopWindowTarget,
    visual: SpriteVisual,
    outline: CompositionRoundedRectangleGeometry,
    shape: Cell<Option<(u32, u32, f32)>>,
}

impl Glass {
    /// `hwnd` é uma janela da thread atual criada com `WS_EX_NOREDIRECTIONBITMAP`.
    pub fn new(hwnd: HWND) -> Result<Self> {
        let Shared { compositor, .. } = shared()?;
        let on = BOOL(1);
        // SAFETY: janela viva desta thread; o atributo é um BOOL.
        unsafe { DwmSetWindowAttribute(hwnd, DWMWA_USE_HOSTBACKDROPBRUSH, (&raw const on).cast(), std::mem::size_of::<BOOL>() as u32)? };
        let interop: ICompositorDesktopInterop = compositor.cast()?;
        // SAFETY: mesma janela. `false` deixa o alvo de cima para o desenho do cartão (`gfx::Surface`).
        let target = unsafe { interop.CreateDesktopWindowTarget(hwnd, false)? };
        let visual = compositor.CreateSpriteVisual()?;
        visual.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
        let outline = compositor.CreateRoundedRectangleGeometry()?;
        visual.SetClip(&compositor.CreateGeometricClipWithGeometry(&outline)?)?;
        target.SetRoot(&visual)?;
        Ok(Self { target, visual, outline, shape: Cell::new(None) })
    }

    /// Cobre a janela (`w` x `h`, em pixels). Repetir a mesma forma não custa nada.
    pub fn fit(&self, w: u32, h: u32, radius: f32) -> Result<()> {
        if self.shape.get() == Some((w, h, radius)) {
            return Ok(());
        }
        let size = Vector2 { X: w as f32, Y: h as f32 };
        self.outline.SetSize(size)?;
        self.outline.SetCornerRadius(Vector2 { X: radius, Y: radius })?;
        self.visual.SetSize(size)?;
        self.shape.set(Some((w, h, radius)));
        Ok(())
    }
}

impl Drop for Glass {
    fn drop(&mut self) {
        let _ = self.target.SetRoot(None::<&Visual>);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_POPUP};

    /// Ligar e desligar o tema recria a camada na mesma janela (oculta aqui).
    #[test]
    fn the_same_window_can_gain_lose_and_regain_its_glass() {
        unsafe {
            windows::Win32::System::Ole::OleInitialize(None).unwrap();
            let hwnd = CreateWindowExW(WS_EX_NOREDIRECTIONBITMAP | WS_EX_TOOLWINDOW, w!("STATIC"), w!("pod-glass-test"), WS_POPUP, 0, 0, 188, 88, None, None, None, None).unwrap();
            match Glass::new(hwnd) {
                // Sem suporte (Windows 10, servidor): o tema usa a reserva, nada a provar aqui.
                Err(e) => eprintln!("sem desfoque nesta máquina: {e}"),
                Ok(first) => {
                    first.fit(188, 88, 22.0).unwrap();
                    first.fit(188, 88, 22.0).unwrap();
                    first.fit(388, 188, 22.0).unwrap();
                    drop(first);
                    let again = Glass::new(hwnd).expect("a mesma janela aceita outra camada");
                    again.fit(188, 88, 44.0).unwrap();
                }
            }
            DestroyWindow(hwnd).unwrap();
        }
    }
}
