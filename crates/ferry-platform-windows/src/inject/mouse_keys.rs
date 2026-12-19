//! 没有鼠标时强制显示光标。
//!
//! Windows 没接鼠标（只用对方的键鼠控制它，或者是平板、迷你主机），或者最近一次输入来自触屏时，
//! 系统根本不画光标；`SendInput` 注入的移动不会让它出现，于是光标切过来后看不见。
//! 打开“鼠标键”后系统认为有指针设备，光标就会画出来。这是 Deskflow / Synergy 的做法。
//!
//! 只在光标进入本机、而系统此时确实不画光标时才打开，离开时（以及本对象销毁时）恢复原来的设置。
//! 小键盘照常输入数字：鼠标键只在 Num Lock 与当前相反的状态下接管小键盘。
//! 系统设置改不了（例如安全桌面上的受限令牌）时什么也不做，只是光标照旧看不见。

use windows::Win32::UI::Accessibility::MOUSEKEYS;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_NUMLOCK};
use windows::Win32::UI::WindowsAndMessaging::{
    CURSOR_SHOWING, CURSOR_SUPPRESSED, CURSORINFO, GetCursorInfo, GetSystemMetrics, MKF_AVAILABLE,
    MKF_MOUSEKEYSON, MKF_REPLACENUMBERS, SM_MOUSEPRESENT, SPI_GETMOUSEKEYS, SPI_SETMOUSEKEYS,
    SPIF_SENDCHANGE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
};

#[derive(Debug, Default)]
pub(crate) struct MouseKeys {
    /// 打开之前的设置；为 `None` 表示没有动过。
    saved: Option<MOUSEKEYS>,
}

impl MouseKeys {
    /// 光标进入本机后调用：系统不画光标时打开鼠标键。
    pub(crate) fn show(&mut self) {
        if self.saved.is_none() && !cursor_drawn() {
            let Some(old) = get() else { return };
            self.saved = Some(old);
        }
        let Some(old) = self.saved else { return };
        // SAFETY: 只读查询键盘状态；最低位表示 Num Lock 是否打开。
        let num_lock = unsafe { GetKeyState(i32::from(VK_NUMLOCK.0)) } & 1 != 0;
        // MKF_REPLACENUMBERS 表示 Num Lock 打开时由鼠标键接管小键盘。取与当前相反的状态，数字照常输入。
        let mut flags = MKF_AVAILABLE | MKF_MOUSEKEYSON;
        if !num_lock {
            flags |= MKF_REPLACENUMBERS;
        }
        let wanted = MOUSEKEYS {
            dwFlags: flags,
            ..old
        };
        if get() != Some(wanted) && !set(wanted) {
            self.saved = None;
        }
    }

    /// 光标离开本机时调用：恢复原来的设置。
    pub(crate) fn restore(&mut self) {
        if let Some(old) = self.saved.take() {
            set(old);
        }
    }
}

impl Drop for MouseKeys {
    fn drop(&mut self) {
        self.restore();
    }
}

/// 系统现在是不是画着光标：有鼠标、光标处于显示状态、没有因触屏输入被压下去。
fn cursor_drawn() -> bool {
    let mut info = CURSORINFO {
        cbSize: size_of::<CURSORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: 只读查询，输出指向本地变量，cbSize 已填好。
    unsafe {
        if GetSystemMetrics(SM_MOUSEPRESENT) == 0 {
            return false;
        }
        if GetCursorInfo(&mut info).is_err() {
            // 查不到就当作看得见，不去改系统设置。
            return true;
        }
    }
    info.flags.0 & CURSOR_SHOWING.0 != 0 && info.flags.0 & CURSOR_SUPPRESSED.0 == 0
}

fn get() -> Option<MOUSEKEYS> {
    let mut keys = MOUSEKEYS {
        cbSize: size_of::<MOUSEKEYS>() as u32,
        ..Default::default()
    };
    // SAFETY: pvParam 指向本地的 MOUSEKEYS，uiParam 是它的大小。
    unsafe {
        SystemParametersInfoW(
            SPI_GETMOUSEKEYS,
            keys.cbSize,
            Some((&raw mut keys).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    }
    .ok()?;
    Some(keys)
}

/// 只改当前会话，不写进用户配置：进程意外退出后，重新登录即恢复。
fn set(mut keys: MOUSEKEYS) -> bool {
    keys.cbSize = size_of::<MOUSEKEYS>() as u32;
    // SAFETY: pvParam 指向本地的 MOUSEKEYS，uiParam 是它的大小。
    unsafe {
        SystemParametersInfoW(
            SPI_SETMOUSEKEYS,
            keys.cbSize,
            Some((&raw mut keys).cast()),
            SPIF_SENDCHANGE,
        )
    }
    .is_ok()
}
