use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};

use anyhow::{Context, Result, ensure};
use windows::{
    Win32::{
        Foundation::{
            ERROR_ALREADY_EXISTS, ERROR_CANCELLED, GetLastError, HWND, LPARAM, LRESULT, RECT,
            WPARAM,
        },
        Graphics::Gdi::{
            CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLOR_WINDOW, CreateFontW, DEFAULT_CHARSET,
            DeleteObject, FW_NORMAL, FW_SEMIBOLD, GetSysColorBrush, HFONT, OUT_DEFAULT_PRECIS,
        },
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE,
                CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
            },
            LibraryLoader::GetModuleHandleW,
            Threading::CreateMutexW,
        },
        UI::{
            HiDpi::{
                AdjustWindowRectExForDpi, DPI_AWARENESS_CONTEXT_SYSTEM_AWARE, GetDpiForSystem,
                SetProcessDpiAwarenessContext,
            },
            Input::KeyboardAndMouse::EnableWindow,
            Shell::{
                Common::COMDLG_FILTERSPEC, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR,
                FOS_OVERWRITEPROMPT, FOS_PICKFOLDERS, FileOpenDialog, FileSaveDialog, IFileDialog,
                IFileOpenDialog, IFileSaveDialog, IShellItem, SHCreateItemFromParsingName,
                SIGDN_FILESYSPATH, ShellExecuteW,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{Error, HSTRING, Interface, PCWSTR, w},
};

use super::{DlssMode, Paths, Settings, export_logs, now, start_game};

const TITLE: PCWSTR = w!("WelcomeToFlorida");
const CLASS: PCWSTR = w!("WelcomeToFlorida.Launcher");
const MUTEX: PCWSTR = w!("Local\\WelcomeToFlorida.Launcher");
const WIDTH: i32 = 640;
const MAIN_HEIGHT: i32 = 220;
const SETTINGS_HEIGHT: i32 = 512;
const STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0);
const TIMER: usize = 1;
const ACTION: u32 = WM_APP + 1;

const START: u16 = 100;
const CONFIGURE: u16 = 101;
const OPEN_LOGS: u16 = 102;
const EXPORT: u16 = 103;
const CLOSE: u16 = 104;
const SAVE: u16 = 105;
const RESET: u16 = 106;
const UPSCALER: u16 = 107;
const BROWSE: u16 = 110;

const UPSCALER_CHOICES: [(&str, Option<DlssMode>); 3] = [
    ("DLSS Quality (Q)", Some(DlssMode::Quality)),
    ("DLSS Performance (P)", Some(DlssMode::Performance)),
    ("FidelityFX（游戏原生）", None),
];

pub(super) fn run(paths: Paths) -> Result<()> {
    // SAFETY: the GUI owns this single-instance mutex handle until its message loop ends.
    let (_instance, already_running) = unsafe {
        let handle = CreateMutexW(None, false, MUTEX)?;
        let already_running = GetLastError() == ERROR_ALREADY_EXISTS;
        (OwnedHandle::from_raw_handle(handle.0), already_running)
    };
    if already_running {
        // SAFETY: only show an existing window owned by another instance of this launcher.
        if let Ok(window) = unsafe { FindWindowW(CLASS, TITLE) } {
            unsafe {
                let _ = ShowWindow(window, SW_RESTORE);
                let _ = SetForegroundWindow(window);
            }
        }
        return Ok(());
    }

    // SAFETY: native file dialogs use this GUI thread's STA for their lifetime.
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok()? };
    let _apartment = Apartment;
    let window = Window::open()?;
    let (mut settings, message) = match Settings::load(&paths) {
        Ok(settings) => {
            let found = settings
                .resolved(&paths)
                .game_dir
                .is_some_and(|dir| dir.join(super::play::GAME).is_file());
            let message = if found {
                "已找到游戏，可以启动。"
            } else {
                "未找到游戏。请将启动器放到游戏根目录，或点击「配置」选择目录。"
            };
            (settings, message.into())
        }
        Err(error) => (
            Settings::default(),
            format!("{error:#}。当前使用默认配置。"),
        ),
    };
    window.set_profile(&settings);
    set_text(window.status, &message);
    // SAFETY: the window and all of its controls belong to this thread.
    unsafe {
        let _ = ShowWindow(window.handle, SW_SHOW);
        ensure!(
            SetTimer(Some(window.handle), TIMER, 150, None) != 0,
            "无法启动状态更新"
        );
    }

    let (sender, receiver) = mpsc::channel();
    let mut editing = false;
    let mut game_busy = false;
    let mut export_busy = false;
    let mut hidden = false;
    let mut message = MSG::default();
    loop {
        // SAFETY: message is writable and owned by this thread.
        match unsafe { GetMessageW(&mut message, None, 0, 0) }.0 {
            0 => break,
            -1 => return Err(Error::from_thread()).context("无法读取窗口消息"),
            _ => {}
        }
        if message.hwnd == window.handle && message.message == WM_TIMER && message.wParam.0 == TIMER
        {
            for event in receiver.try_iter() {
                match event {
                    Event::Status(text) => set_text(window.status, &text),
                    Event::GameDone(result) => {
                        game_busy = false;
                        window.enable(window.start, true);
                        show_result(
                            window.status,
                            result,
                            "游戏已退出。可打开日志目录或导出诊断 ZIP。",
                        );
                    }
                    Event::ExportDone(result, path) => {
                        export_busy = false;
                        window.enable(window.export, true);
                        match result {
                            Ok(count) => set_text(
                                window.status,
                                &format!(
                                    "已导出 {count} 个日志文件。可以将 ZIP 发给项目维护者。\r\n{}",
                                    path.display()
                                ),
                            ),
                            Err(error) => set_text(window.status, &format!("{error:#}")),
                        }
                    }
                }
            }
            if hidden
                && !game_busy
                && !export_busy
                && !unsafe { IsWindowVisible(window.handle) }.as_bool()
            {
                unsafe { DestroyWindow(window.handle)? };
            }
        } else if message.hwnd == window.handle && message.message == ACTION {
            let outcome = match message.wParam.0 as u16 {
                START if !game_busy => {
                    game_busy = true;
                    window.enable(window.start, false);
                    set_text(window.status, "正在检查游戏、存档和图形组件…");
                    spawn_game(paths.clone(), settings.clone(), sender.clone());
                    Ok(())
                }
                CONFIGURE => {
                    editing = !editing;
                    if editing {
                        window.fill_settings(&settings.resolved(&paths));
                    }
                    window.toggle_settings(editing)
                }
                SAVE if editing => window.read_settings(&paths).and_then(|updated| {
                    updated.save(&paths)?;
                    settings = updated;
                    window.set_profile(&settings);
                    editing = false;
                    window.toggle_settings(false)?;
                    set_text(window.status, "配置已保存，下次启动游戏时生效。");
                    Ok(())
                }),
                RESET if editing => {
                    window.fill_settings(&paths.defaults());
                    Ok(())
                }
                OPEN_LOGS => open_logs(window.handle, &paths.logs()),
                EXPORT if !export_busy => pick_zip(window.handle, &paths.logs()).map(|chosen| {
                    if let Some(path) = chosen {
                        export_busy = true;
                        window.enable(window.export, false);
                        set_text(window.status, "正在打包文本日志…");
                        let sender = sender.clone();
                        let logs = paths.logs();
                        std::thread::spawn(move || {
                            let result = export_logs(&logs, &path);
                            let _ = sender.send(Event::ExportDone(result, path));
                        });
                    }
                }),
                CLOSE if game_busy || export_busy => {
                    hidden = true;
                    unsafe {
                        let _ = ShowWindow(window.handle, SW_HIDE);
                    }
                    Ok(())
                }
                CLOSE => unsafe { DestroyWindow(window.handle) }.map_err(Into::into),
                id if editing && (BROWSE..BROWSE + 4).contains(&id) => {
                    let field = window.fields[usize::from(id - BROWSE)];
                    pick_folder(window.handle, &window_text(field)).map(|chosen| {
                        if let Some(path) = chosen {
                            set_text(field, &path.to_string_lossy());
                        }
                    })
                }
                _ => Ok(()),
            };
            if let Err(error) = outcome {
                set_text(window.status, &format!("{error:#}"));
            }
        } else {
            // SAFETY: native controls receive Tab, Shift+Tab and keyboard activation through this loop.
            unsafe {
                if !IsDialogMessageW(window.handle, &message).as_bool() {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
    Ok(())
}

enum Event {
    Status(String),
    GameDone(Result<()>),
    ExportDone(Result<usize>, PathBuf),
}

fn spawn_game(paths: Paths, settings: Settings, sender: Sender<Event>) {
    std::thread::spawn(move || {
        let result = start_game(&paths, &settings, |text| {
            let _ = sender.send(Event::Status(text.to_owned()));
        });
        let _ = sender.send(Event::GameDone(result));
    });
}

struct Window {
    handle: HWND,
    profile: HWND,
    start: HWND,
    configure: HWND,
    export: HWND,
    status: HWND,
    upscaler: HWND,
    fields: [HWND; 4],
    settings_controls: Vec<HWND>,
    dpi: u32,
    _fonts: [Font; 2],
}

impl Window {
    fn open() -> Result<Self> {
        // SAFETY: this thread owns the window class, top-level window and all its controls.
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
            let dpi = GetDpiForSystem().max(96);
            let module = GetModuleHandleW(None)?.into();
            let class = WNDCLASSW {
                hInstance: module,
                lpszClassName: CLASS,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hIcon: LoadIconW(None, IDI_APPLICATION)?,
                hbrBackground: GetSysColorBrush(COLOR_WINDOW),
                lpfnWndProc: Some(window_proc),
                ..Default::default()
            };
            ensure!(RegisterClassW(&class) != 0, Error::from_thread());
            let [width, height] = dimensions(MAIN_HEIGHT, dpi)?;
            let x = (GetSystemMetrics(SM_CXSCREEN) - width) / 2;
            let y = ((GetSystemMetrics(SM_CYSCREEN) - height) / 2 - scale(45, dpi)).max(0);
            let handle = CreateWindowExW(
                WINDOW_EX_STYLE(0),
                CLASS,
                TITLE,
                STYLE,
                x.max(0),
                y,
                width,
                height,
                None,
                None,
                Some(module),
                None,
            )?;

            let body = Font::new(15, FW_NORMAL.0, dpi)?;
            let heading = Font::new(27, FW_SEMIBOLD.0, dpi)?;
            let make = |class: PCWSTR,
                        text: &str,
                        id: u16,
                        rect: [i32; 4],
                        styles: u32,
                        ex_style: WINDOW_EX_STYLE|
             -> Result<HWND> {
                let [x, y, width, height] = rect.map(|value| scale(value, dpi));
                let hwnd = CreateWindowExW(
                    ex_style,
                    class,
                    &HSTRING::from(text),
                    WS_CHILD | WINDOW_STYLE(styles),
                    x,
                    y,
                    width,
                    height,
                    Some(handle),
                    Some(HMENU(usize::from(id) as _)),
                    Some(module),
                    None,
                )?;
                let font = if id == 1 { heading.0 } else { body.0 };
                SendMessageW(
                    hwnd,
                    WM_SETFONT,
                    Some(WPARAM(font.0 as usize)),
                    Some(LPARAM(1)),
                );
                Ok(hwnd)
            };
            let label = |text, id, rect, visible: bool| {
                make(
                    w!("STATIC"),
                    text,
                    id,
                    rect,
                    if visible { WS_VISIBLE.0 } else { 0 },
                    WINDOW_EX_STYLE(0),
                )
            };
            let button = |text, id, rect, visible, style| {
                make(
                    w!("BUTTON"),
                    text,
                    id,
                    rect,
                    WS_TABSTOP.0 | if visible { WS_VISIBLE.0 | style } else { style },
                    WINDOW_EX_STYLE(0),
                )
            };

            label("WelcomeToFlorida", 1, [24, 20, 590, 36], true)?;
            let profile = label("", 0, [26, 64, 588, 23], true)?;
            let start = button(
                "启动游戏",
                START,
                [26, 102, 145, 34],
                true,
                BS_DEFPUSHBUTTON as u32,
            )?;
            let configure = button("配置…", CONFIGURE, [181, 102, 114, 34], true, 0)?;
            button("打开日志目录", OPEN_LOGS, [305, 102, 143, 34], true, 0)?;
            let export = button("导出日志 ZIP…", EXPORT, [458, 102, 156, 34], true, 0)?;
            let status = make(
                w!("EDIT"),
                "",
                0,
                [26, 153, 588, 51],
                WS_VISIBLE.0
                    | WS_TABSTOP.0
                    | WS_VSCROLL.0
                    | (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32,
                WS_EX_CLIENTEDGE,
            )?;

            let mut settings_controls = vec![label("启动配置", 0, [26, 227, 165, 24], false)?];
            let mut fields = [HWND::default(); 4];
            let labels = ["游戏目录", "存档目录", "缓存目录", "Streamline"];
            for (index, text) in labels.into_iter().enumerate() {
                let y = 259 + index as i32 * 41;
                settings_controls.push(label(text, 0, [26, y + 6, 111, 23], false)?);
                let field = make(
                    w!("EDIT"),
                    "",
                    120 + index as u16,
                    [139, y, 398, 30],
                    WS_TABSTOP.0 | ES_AUTOHSCROLL as u32,
                    WS_EX_CLIENTEDGE,
                )?;
                fields[index] = field;
                settings_controls.push(field);
                settings_controls.push(button(
                    "浏览…",
                    BROWSE + index as u16,
                    [545, y, 69, 30],
                    false,
                    0,
                )?);
            }
            settings_controls.push(label("超分辨率", 0, [26, 432, 111, 23], false)?);
            let upscaler = make(
                w!("COMBOBOX"),
                "",
                UPSCALER,
                [139, 426, 398, 125],
                WS_TABSTOP.0 | CBS_DROPDOWNLIST as u32,
                WINDOW_EX_STYLE(0),
            )?;
            for (text, _) in UPSCALER_CHOICES {
                let text = HSTRING::from(text);
                let result = SendMessageW(
                    upscaler,
                    CB_ADDSTRING,
                    None,
                    Some(LPARAM(text.as_ptr() as isize)),
                );
                ensure!(result.0 >= 0, "无法添加超分辨率选项。");
            }
            settings_controls.push(upscaler);
            settings_controls.push(button("恢复默认", RESET, [384, 465, 107, 30], false, 0)?);
            settings_controls.push(button("保存配置", SAVE, [501, 465, 113, 30], false, 0)?);
            Ok(Self {
                handle,
                profile,
                start,
                configure,
                export,
                status,
                upscaler,
                fields,
                settings_controls,
                dpi,
                _fonts: [body, heading],
            })
        }
    }

    fn enable(&self, control: HWND, enabled: bool) {
        // SAFETY: the control belongs to this thread.
        unsafe {
            let _ = EnableWindow(control, enabled);
        }
    }

    fn set_profile(&self, settings: &Settings) {
        let upscaler = settings.upscaler_label();
        set_text(
            self.profile,
            &format!("Series S  ·  1080p 输出  ·  {upscaler}  ·  帧生成关闭"),
        );
    }

    fn toggle_settings(&self, show: bool) -> Result<()> {
        let [width, height] =
            dimensions(if show { SETTINGS_HEIGHT } else { MAIN_HEIGHT }, self.dpi)?;
        // SAFETY: the bounds and controls refer to this window and are updated on its thread.
        unsafe {
            let mut rect = RECT::default();
            GetWindowRect(self.handle, &mut rect)?;
            let y = rect
                .top
                .min((GetSystemMetrics(SM_CYSCREEN) - height - scale(36, self.dpi)).max(0));
            SetWindowPos(
                self.handle,
                None,
                rect.left,
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )?;
            for control in &self.settings_controls {
                let _ = ShowWindow(*control, if show { SW_SHOW } else { SW_HIDE });
            }
        }
        set_text(self.configure, if show { "收起配置" } else { "配置…" });
        Ok(())
    }

    fn fill_settings(&self, settings: &Settings) {
        let values = [
            &settings.game_dir,
            &settings.data_dir,
            &settings.cache_dir,
            &settings.streamline_dir,
        ];
        for (field, value) in self.fields.iter().zip(values) {
            set_text(
                *field,
                &value
                    .as_deref()
                    .map_or_else(Default::default, Path::to_string_lossy),
            );
        }
        let dlss_mode = (!settings.fidelityfx).then_some(settings.dlss_mode);
        let selection = UPSCALER_CHOICES
            .iter()
            .position(|&(_, mode)| mode == dlss_mode)
            .unwrap_or_default();
        // SAFETY: the combo box belongs to this thread and takes an integer index.
        unsafe {
            SendMessageW(self.upscaler, CB_SETCURSEL, Some(WPARAM(selection)), None);
        }
    }

    fn read_settings(&self, paths: &Paths) -> Result<Settings> {
        let read = |index, label, default| -> Result<Option<PathBuf>> {
            let path = window_text(self.fields[index]);
            let path = path.trim().trim_matches('"');
            if path.is_empty() {
                return Ok(None);
            }
            let path = PathBuf::from(path);
            ensure!(path.is_absolute(), "{label}需要使用完整路径。");
            Ok((Some(&path) != default).then_some(path))
        };
        let defaults = paths.defaults();
        // SAFETY: the combo box belongs to this thread and returns an integer index.
        let selection = unsafe { SendMessageW(self.upscaler, CB_GETCURSEL, None, None) }.0;
        let &(_, dlss_mode) = UPSCALER_CHOICES
            .get(selection as usize)
            .context("请选择超分辨率模式。")?;
        Ok(Settings {
            game_dir: read(0, "游戏目录", defaults.game_dir.as_ref())?,
            data_dir: read(1, "存档目录", defaults.data_dir.as_ref())?,
            cache_dir: read(2, "缓存目录", defaults.cache_dir.as_ref())?,
            streamline_dir: read(3, "Streamline", None)?,
            fidelityfx: dlss_mode.is_none(),
            dlss_mode: dlss_mode.unwrap_or_default(),
        })
    }
}

struct Apartment;

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: this balances CoInitializeEx on the same thread.
        unsafe { CoUninitialize() }
    }
}

struct Font(HFONT);

impl Font {
    fn new(size: i32, weight: u32, dpi: u32) -> Result<Self> {
        // SAFETY: this returns an owned font handle, used only on the GUI thread.
        let font = unsafe {
            CreateFontW(
                -scale(size, dpi),
                0,
                0,
                0,
                weight as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                w!("Segoe UI"),
            )
        };
        ensure!(!font.0.is_null(), "无法创建窗口字体");
        Ok(Self(font))
    }
}

impl Drop for Font {
    fn drop(&mut self) {
        // SAFETY: the font belongs to this object and outlives the window controls.
        unsafe {
            let _ = DeleteObject(self.0.into());
        }
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    // SAFETY: this procedure only forwards notifications and receives Win32's own window handles.
    unsafe {
        match message {
            WM_COMMAND if (wparam.0 >> 16) as u16 == 0 => {
                let _ = PostMessageW(Some(hwnd), ACTION, wparam, lparam);
                LRESULT(0)
            }
            WM_CLOSE => {
                let _ = PostMessageW(Some(hwnd), ACTION, WPARAM(usize::from(CLOSE)), LPARAM(0));
                LRESULT(0)
            }
            WM_DESTROY => {
                let _ = KillTimer(Some(hwnd), TIMER);
                PostQuitMessage(0);
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, message, wparam, lparam),
        }
    }
}

fn scale(value: i32, dpi: u32) -> i32 {
    (value * dpi as i32 + 48) / 96
}

fn dimensions(height: i32, dpi: u32) -> Result<[i32; 2]> {
    let mut rect = RECT {
        right: scale(WIDTH, dpi),
        bottom: scale(height, dpi),
        ..RECT::default()
    };
    // SAFETY: rect is writable and the style matches the created top-level window.
    unsafe { AdjustWindowRectExForDpi(&mut rect, STYLE, false, WINDOW_EX_STYLE(0), dpi)? };
    Ok([rect.right - rect.left, rect.bottom - rect.top])
}

fn set_text(hwnd: HWND, text: &str) {
    // SAFETY: Win32 copies the UTF-16 text during the call.
    unsafe {
        let _ = SetWindowTextW(hwnd, &HSTRING::from(text));
    }
}

fn window_text(hwnd: HWND) -> String {
    // SAFETY: hwnd is an input on this thread and the buffer includes room for the null terminator.
    unsafe {
        let mut text = vec![0; GetWindowTextLengthW(hwnd).max(0) as usize + 1];
        let size = GetWindowTextW(hwnd, &mut text).max(0) as usize;
        String::from_utf16_lossy(&text[..size])
    }
}

fn show_result(status: HWND, result: Result<()>, success: &str) {
    match result {
        Ok(()) => set_text(status, success),
        Err(error) => set_text(status, &format!("{error:#}")),
    }
}

pub(super) fn show_error(parent: Option<HWND>, text: &str) {
    // SAFETY: text is kept alive for the duration of the modal message box.
    unsafe {
        MessageBoxW(parent, &HSTRING::from(text), TITLE, MB_OK | MB_ICONERROR);
    }
}

fn open_logs(hwnd: HWND, logs: &Path) -> Result<()> {
    std::fs::create_dir_all(logs).context("无法创建日志目录")?;
    // SAFETY: the directory path is a native string and no shell command is composed from it.
    let status = unsafe {
        ShellExecuteW(
            Some(hwnd),
            w!("open"),
            &HSTRING::from(logs.as_os_str()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    ensure!(
        status.0 as usize > 32,
        "无法打开日志目录 {}",
        logs.display()
    );
    Ok(())
}

fn pick_folder(hwnd: HWND, current: &str) -> Result<Option<PathBuf>> {
    // SAFETY: COM is initialized on this thread, which owns the parent of this modal dialog.
    unsafe {
        let picker: IFileOpenDialog =
            CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
        picker.SetOptions(
            picker.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR,
        )?;
        picker.SetTitle(w!("选择目录"))?;
        if !current.is_empty()
            && let Ok(folder) =
                SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(current), None)
        {
            picker.SetFolder(&folder)?;
        }
        chosen_path(hwnd, &picker.cast()?)
    }
}

fn pick_zip(hwnd: HWND, logs: &Path) -> Result<Option<PathBuf>> {
    // SAFETY: the dialog's filters and COM interfaces remain alive while it is shown.
    unsafe {
        let picker: IFileSaveDialog =
            CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
        picker.SetOptions(
            picker.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT | FOS_NOCHANGEDIR,
        )?;
        picker.SetTitle(w!("导出诊断日志 ZIP"))?;
        picker.SetFileTypes(&[COMDLG_FILTERSPEC {
            pszName: w!("ZIP 压缩文件"),
            pszSpec: w!("*.zip"),
        }])?;
        picker.SetDefaultExtension(w!("zip"))?;
        picker.SetFileName(&HSTRING::from(format!(
            "WelcomeToFlorida-logs-{}.zip",
            now()
        )))?;
        if let Ok(folder) =
            SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(logs.as_os_str()), None)
        {
            picker.SetFolder(&folder)?;
        }
        chosen_path(hwnd, &picker.cast()?)
    }
}

fn chosen_path(hwnd: HWND, picker: &IFileDialog) -> Result<Option<PathBuf>> {
    // SAFETY: the shell allocates the selected path and this function releases it with CoTaskMemFree.
    unsafe {
        match picker.Show(Some(hwnd)) {
            Ok(()) => {}
            Err(error) if error.code() == ERROR_CANCELLED.to_hresult() => return Ok(None),
            Err(error) => return Err(error).context("无法打开文件选择窗口"),
        }
        let raw = picker.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
        let path = OsString::from_wide(raw.as_wide());
        CoTaskMemFree(Some(raw.0.cast()));
        Ok(Some(PathBuf::from(path)))
    }
}
