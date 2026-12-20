//! Linux 窗口管理：剪贴板窗口需显式打开 focusable 才能收到键盘事件。
//! macOS 用 NSPanel 接管 key 焦点、Windows 用低级键盘钩子补偿 `focusable: false`，
//! Linux 两者皆无，故建窗后打开 focusable，键盘交互直接走 webview 浏览器事件；
//! show 时的 `set_focus`（window/mod.rs Linux 分支）负责实际拿焦点。

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{AppHandle, Manager, Window};

use super::{get_window, CLIPBOARD_WINDOW_LABEL};
use crate::core::Result;

/// 剪贴板窗口最近一次是否持有焦点。用于区分「失焦」与「从未拿到焦点」：
/// 后者（WM 拒绝聚焦等）不应触发自动隐藏，否则窗口会在 show 后立刻消失。
static CLIPBOARD_WINDOW_FOCUSED: AtomicBool = AtomicBool::new(false);

/// setup 调用：剪贴板窗口打开 focusable，使 webview 能接收浏览器键盘事件
/// （ESC / 方向键 / 搜索框输入等）。
pub fn setup_clipboard_window(app_handle: &AppHandle) -> Result<()> {
    get_window(app_handle, CLIPBOARD_WINDOW_LABEL)?
        .set_focusable(true)
        .map_err(|e| anyhow::anyhow!(e))?;

    Ok(())
}

/// on_window_event 调用：Linux 剪贴板窗口失焦即隐藏，对齐 macOS resign key 行为，
/// 尊重 Pin / 暂停开关；从未拿到过焦点的窗口不隐藏（见 `CLIPBOARD_WINDOW_FOCUSED`）。
pub fn handle_clipboard_window_focus(window: &Window, focused: bool) {
    if window.label() != CLIPBOARD_WINDOW_LABEL {
        return;
    }

    let was_focused = CLIPBOARD_WINDOW_FOCUSED.swap(focused, Ordering::Relaxed);

    if focused || !was_focused || !super::should_auto_hide_clipboard_window() {
        return;
    }

    if let Err(err) = super::hide_window(window.app_handle(), CLIPBOARD_WINDOW_LABEL) {
        log::warn!("auto-hide clipboard window on focus lost failed: {err}");
    }
}
