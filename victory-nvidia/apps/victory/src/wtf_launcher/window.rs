use std::cell::Cell;
use std::ffi::OsString;
use std::mem::size_of;
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};

use anyhow::{Context, Result, ensure};
use windows::{
    Win32::{
        Foundation::{
            ERROR_ALREADY_EXISTS, ERROR_CANCELLED, GetLastError, HINSTANCE, HWND, LPARAM, LRESULT,
            RECT, WPARAM,
        },
        Graphics::Gdi::{
            CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, COLOR_WINDOW, CreateFontW, DEFAULT_CHARSET,
            DeleteObject, FW_NORMAL, FW_SEMIBOLD, GetMonitorInfoW, GetSysColorBrush, HFONT,
            MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow, OUT_DEFAULT_PRECIS,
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
            Controls::{
                ICC_PROGRESS_CLASS, INITCOMMONCONTROLSEX, InitCommonControlsEx, PBM_SETMARQUEE,
                PBM_SETPOS, PBM_SETSTATE, PBS_MARQUEE, PBST_ERROR, PBST_NORMAL, PROGRESS_CLASSW,
            },
            HiDpi::{
                AdjustWindowRectExForDpi, DPI_AWARENESS_CONTEXT_SYSTEM_AWARE, GetDpiForSystem,
                SetProcessDpiAwarenessContext,
            },
            Input::KeyboardAndMouse::EnableWindow,
            Shell::{
                Common::COMDLG_FILTERSPEC, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_NOCHANGEDIR,
                FOS_OVERWRITEPROMPT, FOS_PICKFOLDERS, FileOpenDialog, FileSaveDialog, IFileDialog,
                IFileOpenDialog, IFileSaveDialog, IShellItem, SEE_MASK_FLAG_NO_UI,
                SHCreateItemFromParsingName, SHELLEXECUTEINFOW, SIGDN_FILESYSPATH, ShellExecuteExW,
            },
            WindowsAndMessaging::*,
        },
    },
    core::{Error, HSTRING, Interface, PCWSTR, w},
};

use crate::play::{DownloadPhase, DownloadProgress};

use super::{
    DlssMode, ErrorReport, FrameGeneration, LaunchUpdate, Paths, Settings, export_logs, now,
    start_game,
};
use super::maintenance::{clear_shader_cache, import_nvidia_sdk};

const TITLE: PCWSTR = w!("WelcomeToFlorida");
const CLASS: PCWSTR = w!("WelcomeToFlorida.Launcher");
const MUTEX: PCWSTR = w!("Local\\WelcomeToFlorida.Launcher");
/// Resource id of the logo that `build.rs` embeds from `assets/wtfvi.ico`.
const ICON: u16 = 1;
const WIDTH: i32 = 640;
const MAIN_HEIGHT: i32 = 220;
const STATUS_TOP: i32 = 153;
const PROGRESS_ROW_HEIGHT: i32 = 31;
const PROGRESS_HEIGHT: i32 = 5 * PROGRESS_ROW_HEIGHT + 9;
const DETAILS_HEIGHT: i32 = 472;
const DETAILS_TOP: i32 = 218;
const SETTINGS_HEIGHT: i32 = 512;
const STYLE: WINDOW_STYLE =
    WINDOW_STYLE(WS_OVERLAPPED.0 | WS_CAPTION.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0);
const TIMER: usize = 1;
const ACTION: u32 = WM_APP + 1;

/// Loads the launcher logo at one of the icon sizes Windows asks the window for.
fn launcher_icon(module: HINSTANCE, size: i32) -> Result<HICON> {
    // SAFETY: the logo is compiled into this executable's resources; LR_SHARED keeps the
    // returned handle valid for the process lifetime, so it is never destroyed.
    let handle = unsafe {
        LoadImageW(
            Some(module),
            PCWSTR(ICON as usize as *const u16),
            IMAGE_ICON,
            size,
            size,
            LR_SHARED,
        )
    }
    .context("无法加载启动器图标。")?;
    Ok(HICON(handle.0))
}

const START: u16 = 100;
const CONFIGURE: u16 = 101;
const OPEN_LOGS: u16 = 102;
const EXPORT: u16 = 103;
const CLOSE: u16 = 104;
const SAVE: u16 = 105;
const RESET: u16 = 106;
const UPSCALER: u16 = 107;
const DETAILS: u16 = 108;
const FRAME_GENERATION: u16 = 109;
const BROWSE: u16 = 110;
const CLEAR_CACHE: u16 = 114;
const IMPORT_SDK: u16 = 115;

const DIRECTORY_LABELS: [&str; 4] = ["游戏目录", "存档目录", "缓存目录", "Streamline"];
const UPSCALER_CHOICES: [(&str, Option<DlssMode>); 3] = [
    ("DLSS Quality (Q)", Some(DlssMode::Quality)),
    ("DLSS Performance (P)", Some(DlssMode::Performance)),
    ("AMD FSR Quality", None),
];

pub(super) fn run(paths: Paths) -> Result<()> {
    // SAFETY: the GUI owns this single-instance mutex handle until its message loop ends.
    let (_instance, already_running) = unsafe {
        let handle = CreateMutexW(None, false, MUTEX).context("无法检查启动器是否已运行。")?;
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
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok() }
        .context("无法初始化 Windows 文件选择服务。")?;
    let _apartment = Apartment;
    let window = Window::open().context("无法创建启动器窗口。")?;
    let mut settings = match Settings::load(&paths) {
        Ok(settings) => {
            match settings.resolved(&paths).game_executable() {
                Ok(_) => window.set_status("已找到游戏，可以启动。"),
                Err(error) => window.show_error(error.into()),
            }
            settings
        }
        Err(error) => {
            window.show_error(error.into());
            Settings::default()
        }
    };
    window.set_profile(&settings);
    // SAFETY: the window and all of its controls belong to this thread.
    unsafe {
        let _ = ShowWindow(window.handle, SW_SHOW);
        if SetTimer(Some(window.handle), TIMER, 150, None) == 0 {
            return Err(Error::from_thread()).context("无法启动状态更新（SetTimer）。");
        }
    }

    let (sender, receiver) = mpsc::channel();
    let mut editing = false;
    let mut settings_filled = false;
    let mut expanded = false;
    let mut game_busy = false;
    let mut export_busy = false;
    let mut maintenance_busy = false;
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
                    Event::GameProgress(update) => {
                        window.progress.update(update);
                        match update {
                            LaunchUpdate::RestartingFromMenu => window.set_status("已保存 F1 设置，正在重新启动游戏…"),
                            LaunchUpdate::GameStarted => window.set_status("游戏进程已启动。首次运行需要建立着色器缓存，进度可在日志目录查看。"),
                            _ => {}
                        }
                    }
                    Event::GameDone(result) => {
                        game_busy = false;
                        window.enable_game_actions(true);
                        match result {
                            Ok(()) => {
                                window.set_status("游戏已退出。可打开日志目录或导出诊断 ZIP。")
                            }
                            Err(report) => {
                                window.progress.fail();
                                window.show_error(report);
                            }
                        }
                    }
                    Event::ExportDone(result, path) => {
                        export_busy = false;
                        window.enable(window.export, true);
                        match result {
                            Ok(count) => window.set_status(&format!(
                                "已导出 {count} 个日志文件。可以将 ZIP 发给项目维护者。\r\n{}",
                                path.display()
                            )),
                            Err(error) => window.show_error(error.into()),
                        }
                    }
                    Event::MaintenanceDone(result) => {
                        maintenance_busy = false;
                        window.enable_game_actions(true);
                        window.enable(window.save, true);
                        match result {
                            Ok(Maintenance::CacheCleared(0)) => {
                                window.set_status("当前目录没有着色器或管线缓存。")
                            }
                            Ok(Maintenance::CacheCleared(count)) => window.set_status(&format!(
                                "已清除 {count} 个缓存子目录。下次启动游戏时会重建。"
                            )),
                            Ok(Maintenance::SdkImported(bin)) => {
                                let mut updated = settings.clone();
                                updated.streamline_dir = Some(bin.clone());
                                match updated.save(&paths).with_context(|| format!(
                                    "SDK 已导入，但无法保存启动器配置。\nSDK 目录 {}", bin.display()
                                )) {
                                    Ok(()) => {
                                        settings = updated;
                                        set_text(window.fields[3], &bin.to_string_lossy());
                                        window.set_status("已导入 NVIDIA SDK。下次启动会使用本地组件。");
                                    }
                                    Err(error) => window.show_error(error.into()),
                                }
                            }
                            Err(error) => window.show_error(error.into()),
                        }
                    }
                }
            }
            if hidden
                && !game_busy
                && !export_busy
                && !maintenance_busy
                && !unsafe { IsWindowVisible(window.handle) }.as_bool()
            {
                unsafe { DestroyWindow(window.handle) }.context("无法关闭启动器窗口。")?;
            }
        } else if message.hwnd == window.handle && message.message == ACTION {
            let outcome = match message.wParam.0 as u16 {
                START if !game_busy && !maintenance_busy => spawn_game(paths.clone(), settings.clone(), sender.clone())
                    .and_then(|()| {
                        game_busy = true;
                        window.enable_game_actions(false);
                        window.set_status("正在准备启动游戏…");
                        window.progress.begin();
                        window.layout(false, false)?;
                        editing = false;
                        expanded = false;
                        Ok(())
                    }),
                CONFIGURE => {
                    let next_editing = expanded || !editing;
                    if next_editing && !settings_filled {
                        window.fill_settings(&settings.resolved(&paths));
                    }
                    window.layout(next_editing, false).map(|()| {
                        editing = next_editing;
                        settings_filled = next_editing;
                        expanded = false;
                    })
                }
                DETAILS => window
                    .layout(editing, !expanded)
                    .map(|()| expanded = !expanded),
                SAVE if editing && !expanded && !maintenance_busy => window.read_settings(&paths).and_then(|updated| {
                    updated.save(&paths).context("无法保存启动器配置。")?;
                    settings = updated;
                    window.set_profile(&settings);
                    window.set_status("配置已保存，下次启动游戏时生效。");
                    window.layout(false, false)?;
                    editing = false;
                    settings_filled = false;
                    Ok(())
                }),
                RESET if editing && !expanded => {
                    window.fill_settings(&paths.defaults());
                    Ok(())
                }
                UPSCALER if editing && !expanded => {
                    window.update_frame_generation();
                    Ok(())
                }
                CLEAR_CACHE if editing && !expanded && !game_busy && !maintenance_busy => {
                    let cache = settings.resolved(&paths).cache_dir;
                    cache.as_deref().context("无法判断缓存目录。")
                        .and_then(|cache| {
                            if confirm_clear_cache(window.handle, cache) {
                                let paths = paths.clone();
                                let settings = settings.clone();
                                spawn_maintenance(&sender, move || {
                                    clear_shader_cache(&paths, &settings).map(Maintenance::CacheCleared)
                                })?;
                                maintenance_busy = true;
                                window.enable_game_actions(false);
                                window.enable(window.save, false);
                                window.set_status("正在清除着色器和管线缓存…");
                            }
                            Ok(())
                        })
                }
                IMPORT_SDK if editing && !expanded && !game_busy && !maintenance_busy => {
                    pick_sdk_zip(window.handle).context("无法选择 NVIDIA SDK ZIP。").and_then(|chosen| {
                        if let Some(archive) = chosen {
                            let paths = paths.clone();
                            spawn_maintenance(&sender, move || {
                                import_nvidia_sdk(&paths, &archive).map(Maintenance::SdkImported)
                            })?;
                            maintenance_busy = true;
                            window.enable_game_actions(false);
                            window.enable(window.save, false);
                            window.set_status("正在校验并导入本地 NVIDIA SDK…");
                        }
                        Ok(())
                    })
                }
                OPEN_LOGS => open_logs(window.handle, &paths.logs()),
                EXPORT if !export_busy => pick_zip(window.handle, &paths.logs())
                    .context("无法选择日志 ZIP 的保存位置。")
                    .and_then(|chosen| {
                        if let Some(path) = chosen {
                            let sender = sender.clone();
                            let logs = paths.logs();
                            std::thread::Builder::new()
                                .spawn(move || {
                                    let result = export_logs(&logs, &path);
                                    let _ = sender.send(Event::ExportDone(result, path));
                                })
                                .context("无法启动日志导出任务。")?;
                            export_busy = true;
                            window.enable(window.export, false);
                            window.set_status("正在打包文本日志…");
                        }
                        Ok(())
                    }),
                CLOSE if game_busy || export_busy || maintenance_busy => {
                    hidden = true;
                    unsafe {
                        let _ = ShowWindow(window.handle, SW_HIDE);
                    }
                    Ok(())
                }
                CLOSE => unsafe { DestroyWindow(window.handle) }.context("无法关闭启动器窗口。"),
                id if editing && !expanded && (BROWSE..BROWSE + 4).contains(&id) => {
                    let index = usize::from(id - BROWSE);
                    let field = window.fields[index];
                    pick_folder(window.handle, &window_text(field))
                        .with_context(|| format!("无法浏览{}。", DIRECTORY_LABELS[index]))
                        .map(|chosen| {
                            if let Some(path) = chosen {
                                set_text(field, &path.to_string_lossy());
                            }
                        })
                }
                _ => Ok(()),
            };
            if let Err(error) = outcome {
                window.show_error(error.into());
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
    GameProgress(LaunchUpdate),
    GameDone(Result<(), ErrorReport>),
    ExportDone(Result<usize>, PathBuf),
    MaintenanceDone(Result<Maintenance>),
}

enum Maintenance {
    CacheCleared(usize),
    SdkImported(PathBuf),
}

fn spawn_maintenance(
    sender: &Sender<Event>,
    task: impl FnOnce() -> Result<Maintenance> + Send + 'static,
) -> Result<()> {
    let sender = sender.clone();
    std::thread::Builder::new()
        .spawn(move || {
            let _ = sender.send(Event::MaintenanceDone(task()));
        })
        .context("无法创建启动器维护任务。")?;
    Ok(())
}

fn spawn_game(paths: Paths, settings: Settings, sender: Sender<Event>) -> Result<()> {
    std::thread::Builder::new()
        .spawn(move || {
            let result = start_game(&paths, &settings, |update| {
                let _ = sender.send(Event::GameProgress(update));
            });
            let _ = sender.send(Event::GameDone(result));
        })
        .context("无法创建游戏启动任务。")?;
    Ok(())
}

struct Window {
    handle: HWND,
    profile: HWND,
    start: HWND,
    clear_cache: HWND,
    import_sdk: HWND,
    save: HWND,
    configure: HWND,
    export: HWND,
    status: HWND,
    details_toggle: HWND,
    details: HWND,
    progress: LaunchProgress,
    upscaler: HWND,
    frame_generation: HWND,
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
            let controls = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_PROGRESS_CLASS,
            };
            ensure!(InitCommonControlsEx(&controls).as_bool(), "无法初始化 Windows 进度条控件。");
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                hInstance: module,
                lpszClassName: CLASS,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hIcon: launcher_icon(module, GetSystemMetrics(SM_CXICON))?,
                hIconSm: launcher_icon(module, GetSystemMetrics(SM_CXSMICON))?,
                hbrBackground: GetSysColorBrush(COLOR_WINDOW),
                lpfnWndProc: Some(window_proc),
                ..Default::default()
            };
            ensure!(RegisterClassExW(&class) != 0, Error::from_thread());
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
            let status_styles = WS_TABSTOP.0 | WS_VSCROLL.0 | (ES_MULTILINE | ES_READONLY) as u32;
            let status = make(
                w!("EDIT"),
                "",
                0,
                [26, STATUS_TOP, 464, 51],
                WS_VISIBLE.0 | status_styles,
                WS_EX_CLIENTEDGE,
            )?;
            let details_toggle = button(
                "展开详情",
                DETAILS,
                [500, STATUS_TOP + 17, 114, 34],
                true,
                WS_DISABLED.0,
            )?;
            let details = make(
                w!("EDIT"),
                "",
                0,
                [26, DETAILS_TOP, 588, DETAILS_HEIGHT - DETAILS_TOP - 16],
                status_styles,
                WS_EX_CLIENTEDGE,
            )?;

            let progress_row = |index: u16| -> Result<ProgressRow> {
                let y = STATUS_TOP + i32::from(index) * PROGRESS_ROW_HEIGHT;
                let caption = label("", 0, [26, y, 588, 19], false)?;
                let bar = make(
                    PROGRESS_CLASSW,
                    "",
                    140 + index,
                    [26, y + 19, 588, 9],
                    0,
                    WINDOW_EX_STYLE(0),
                )?;
                Ok(ProgressRow { caption, bar, percent: Cell::new(Some(0)) })
            };
            let progress = LaunchProgress {
                stages: [progress_row(0)?, progress_row(1)?, progress_row(2)?, progress_row(3)?],
                overall: progress_row(4)?,
                state: Cell::new(ProgressState::Idle),
            };

            let mut settings_controls = vec![label("启动配置", 0, [26, 227, 165, 24], false)?];
            let mut fields = [HWND::default(); 4];
            for (index, text) in DIRECTORY_LABELS.into_iter().enumerate() {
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
            let combo = |id, bounds, options: &[&str]| -> Result<HWND> {
                let control = make(
                    w!("COMBOBOX"),
                    "",
                    id,
                    bounds,
                    WS_TABSTOP.0 | WS_VSCROLL.0 | CBS_DROPDOWNLIST as u32,
                    WINDOW_EX_STYLE(0),
                )?;
                for &option in options {
                    let text = HSTRING::from(option);
                    let result = SendMessageW(
                        control,
                        CB_ADDSTRING,
                        None,
                        Some(LPARAM(text.as_ptr() as isize)),
                    );
                    ensure!(result.0 >= 0, "无法添加选项 {option}（CB_ADDSTRING 返回 {}）。", result.0);
                }
                Ok(control)
            };
            settings_controls.push(label("超分辨率", 0, [26, 432, 111, 23], false)?);
            let upscaler = combo(UPSCALER, [139, 426, 216, 125], &UPSCALER_CHOICES.map(|(label, _)| label))?;
            settings_controls.push(upscaler);
            settings_controls.push(label("帧生成", 0, [372, 432, 71, 23], false)?);
            let frame_generation_labels = FrameGeneration::OPTIONS.map(FrameGeneration::label);
            let frame_generation = combo(
                FRAME_GENERATION,
                [445, 426, 169, 192],
                &frame_generation_labels.each_ref().map(String::as_str),
            )?;
            settings_controls.push(frame_generation);
            let clear_cache = button("清除着色器缓存…", CLEAR_CACHE, [26, 465, 163, 30], false, 0)?;
            let import_sdk = button("导入 NVIDIA SDK…", IMPORT_SDK, [199, 465, 175, 30], false, 0)?;
            let reset = button("恢复默认", RESET, [384, 465, 107, 30], false, 0)?;
            let save = button("保存配置", SAVE, [501, 465, 113, 30], false, 0)?;
            settings_controls.extend([clear_cache, import_sdk, reset, save]);
            Ok(Self {
                handle,
                profile,
                start,
                clear_cache,
                import_sdk,
                save,
                configure,
                export,
                status,
                details_toggle,
                details,
                progress,
                upscaler,
                frame_generation,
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

    fn enable_game_actions(&self, enabled: bool) {
        for control in [self.start, self.clear_cache, self.import_sdk] {
            self.enable(control, enabled);
        }
    }

    fn set_profile(&self, settings: &Settings) {
        let upscaler = settings.upscaler_label();
        let frame_generation = settings.frame_generation().label();
        set_text(
            self.profile,
            &format!("Series S  ·  1080p 输出  ·  {upscaler}  ·  帧生成{frame_generation}"),
        );
    }

    fn set_status(&self, text: &str) {
        set_text(self.status, text);
    }

    fn show_error(&self, report: ErrorReport) {
        self.set_status(&report.summary);
        let details = report
            .details
            .replace('\0', "")
            .replace("\r\n", "\n")
            .replace('\n', "\r\n");
        set_text(self.details, &format!("最近一次错误\r\n\r\n{details}"));
        self.enable(self.details_toggle, true);
    }

    fn layout(&self, editing: bool, expanded: bool) -> Result<()> {
        self.resize(editing, expanded)
            .context("无法调整启动器窗口。")?;
        set_text(
            self.configure,
            if editing && !expanded {
                "收起配置"
            } else {
                "配置…"
            },
        );
        set_text(
            self.details_toggle,
            if expanded {
                "收起详情"
            } else {
                "展开详情"
            },
        );
        Ok(())
    }

    fn resize(&self, editing: bool, expanded: bool) -> Result<()> {
        let show_progress = !editing && !expanded && self.progress.state.get() != ProgressState::Idle;
        let client_height = if expanded {
            DETAILS_HEIGHT
        } else if editing {
            SETTINGS_HEIGHT
        } else if show_progress {
            MAIN_HEIGHT + PROGRESS_HEIGHT
        } else {
            MAIN_HEIGHT
        };
        let [width, mut height] = dimensions(client_height, self.dpi)?;
        // SAFETY: the bounds and controls refer to this window and are updated on its thread.
        unsafe {
            let monitor = MonitorFromWindow(self.handle, MONITOR_DEFAULTTONEAREST);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            if !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return Err(Error::from_thread()).context("无法读取显示器工作区域。");
            }
            let work = info.rcWork;
            if expanded {
                height = height.min(work.bottom - work.top);
            }
            let mut rect = RECT::default();
            GetWindowRect(self.handle, &mut rect)?;
            let x = rect
                .left
                .clamp(work.left, (work.right - width).max(work.left));
            let y = rect
                .top
                .clamp(work.top, (work.bottom - height).max(work.top));
            SetWindowPos(
                self.handle,
                None,
                x,
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE,
            )?;
            let status_top = STATUS_TOP + if show_progress { PROGRESS_HEIGHT } else { 0 };
            for (control, x, y) in [
                (self.status, 26, status_top),
                (self.details_toggle, 500, status_top + 17),
            ] {
                SetWindowPos(
                    control,
                    None,
                    scale(x, self.dpi),
                    scale(y, self.dpi),
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                )?;
            }
            if expanded {
                let mut client = RECT::default();
                GetClientRect(self.handle, &mut client)?;
                SetWindowPos(
                    self.details,
                    None,
                    0,
                    0,
                    scale(588, self.dpi),
                    (client.bottom - scale(DETAILS_TOP + 16, self.dpi)).max(scale(36, self.dpi)),
                    SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                )?;
            }
            for control in &self.settings_controls {
                let _ = ShowWindow(
                    *control,
                    if editing && !expanded {
                        SW_SHOWNA
                    } else {
                        SW_HIDE
                    },
                );
            }
            let _ = ShowWindow(self.details, if expanded { SW_SHOWNA } else { SW_HIDE });
            let progress_visibility = if show_progress { SW_SHOWNA } else { SW_HIDE };
            for row in self.progress.stages.iter().chain([&self.progress.overall]) {
                let _ = ShowWindow(row.caption, progress_visibility);
                let _ = ShowWindow(row.bar, progress_visibility);
            }
        }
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
        let frame_generation = FrameGeneration::OPTIONS
            .iter()
            .position(|&mode| mode == settings.frame_generation())
            .unwrap_or_default();
        // SAFETY: the combo box belongs to this thread and takes an integer index.
        unsafe {
            SendMessageW(self.upscaler, CB_SETCURSEL, Some(WPARAM(selection)), None);
            SendMessageW(self.frame_generation, CB_SETCURSEL, Some(WPARAM(frame_generation)), None);
        }
        self.update_frame_generation();
    }

    fn selected_dlss_mode(&self) -> Result<Option<DlssMode>> {
        // SAFETY: the combo box belongs to this thread and returns an integer index.
        let selection = unsafe { SendMessageW(self.upscaler, CB_GETCURSEL, None, None) }.0;
        UPSCALER_CHOICES
            .get(selection as usize)
            .map(|&(_, mode)| mode)
            .with_context(|| format!("请选择超分辨率模式。\n当前选项索引 {selection}"))
    }

    fn update_frame_generation(&self) {
        let enabled = self.selected_dlss_mode().is_ok_and(|mode| mode.is_some());
        if !enabled {
            // SAFETY: the combo box belongs to this thread and item zero is Off.
            unsafe { SendMessageW(self.frame_generation, CB_SETCURSEL, Some(WPARAM(0)), None) };
        }
        self.enable(self.frame_generation, enabled);
    }

    fn read_settings(&self, paths: &Paths) -> Result<Settings> {
        let read = |index: usize, default| -> Result<Option<PathBuf>> {
            let label = DIRECTORY_LABELS[index];
            let path = window_text(self.fields[index]);
            let path = path.trim().trim_matches('"');
            if path.is_empty() {
                return Ok(None);
            }
            let path = PathBuf::from(path);
            ensure!(
                path.is_absolute(),
                "{label}需要使用完整路径。\n输入的路径 {}",
                path.display()
            );
            Ok((Some(&path) != default).then_some(path))
        };
        let defaults = paths.defaults();
        let dlss_mode = self.selected_dlss_mode()?;
        // SAFETY: the combo box belongs to this thread and returns an integer index.
        let selected = unsafe { SendMessageW(self.frame_generation, CB_GETCURSEL, None, None) }.0;
        let frame_generation = if dlss_mode.is_some() {
            *FrameGeneration::OPTIONS.get(selected as usize)
                .with_context(|| format!("请选择帧生成倍率。\n当前选项索引 {selected}"))?
        } else {
            FrameGeneration::Off
        };
        Ok(Settings {
            game_dir: read(0, defaults.game_dir.as_ref())?,
            data_dir: read(1, defaults.data_dir.as_ref())?,
            cache_dir: read(2, defaults.cache_dir.as_ref())?,
            streamline_dir: read(3, None)?,
            fidelityfx: dlss_mode.is_none(),
            dlss_mode: dlss_mode.unwrap_or_default(),
            frame_generation,
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LaunchStage {
    Check,
    Download,
    Install,
    Start,
}

impl LaunchStage {
    const LABELS: [&'static str; 4] = ["检查游戏、存档和缓存", "下载 NVIDIA 组件", "安装和校验组件", "启动游戏进程"];

    fn label(self) -> &'static str {
        Self::LABELS[self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ProgressState {
    Idle,
    Active(LaunchStage),
    Complete,
    Failed,
}

struct ProgressRow {
    caption: HWND,
    bar: HWND,
    // None means that the task does not report a total yet.
    percent: Cell<Option<u32>>,
}

impl ProgressRow {
    fn set(&self, text: &str, percent: Option<u32>) {
        set_text(self.caption, text);
        let previous = self.percent.replace(percent);
        // SAFETY: these controls are only updated on their owning GUI thread.
        unsafe {
            if previous.is_none() != percent.is_none() {
                let styles = GetWindowLongPtrW(self.bar, GWL_STYLE);
                if percent.is_none() {
                    SetWindowLongPtrW(self.bar, GWL_STYLE, styles | PBS_MARQUEE as isize);
                    SendMessageW(self.bar, PBM_SETMARQUEE, Some(WPARAM(1)), None);
                } else {
                    SendMessageW(self.bar, PBM_SETMARQUEE, Some(WPARAM(0)), None);
                    SetWindowLongPtrW(self.bar, GWL_STYLE, styles & !(PBS_MARQUEE as isize));
                }
            }
            if let Some(position) = percent {
                SendMessageW(self.bar, PBM_SETPOS, Some(WPARAM(position as usize)), None);
            }
        }
    }

    fn color(&self, state: u32) {
        // SAFETY: the state is one of the PBST_* values for a progress control.
        unsafe { SendMessageW(self.bar, PBM_SETSTATE, Some(WPARAM(state as usize)), None) };
    }
}

struct LaunchProgress {
    stages: [ProgressRow; LaunchStage::LABELS.len()],
    overall: ProgressRow,
    state: Cell<ProgressState>,
}

impl LaunchProgress {
    fn begin(&self) {
        for (row, label) in self.stages.iter().zip(LaunchStage::LABELS) {
            row.color(PBST_NORMAL);
            row.set(&format!("{label} · 等待"), Some(0));
        }
        self.overall.color(PBST_NORMAL);
        self.state.set(ProgressState::Idle);
        self.active(LaunchStage::Check, "进行中", None);
    }

    fn set_stage(&self, stage: LaunchStage, status: &str, percent: Option<u32>) {
        self.stages[stage as usize].set(&format!("{} · {status}", stage.label()), percent);
    }

    fn set_overall(&self, completed: usize, note: &str) {
        let count = self.stages.len();
        self.overall.set(
            &format!("总启动进度 · {completed} / {count} 个阶段已处理{note}"),
            Some((completed * 100 / count) as u32),
        );
    }

    fn active(&self, stage: LaunchStage, status: &str, percent: Option<u32>) {
        let previous = self.state.replace(ProgressState::Active(stage));
        if previous != ProgressState::Active(stage) {
            if let ProgressState::Active(previous) = previous {
                self.set_stage(previous, "完成", Some(100));
            }
            self.set_overall(stage as usize, "");
        }
        self.set_stage(stage, status, percent);
    }

    fn update(&self, update: LaunchUpdate) {
        use LaunchStage::{Download, Install, Start};

        match update {
            LaunchUpdate::RestartingFromMenu => self.begin(),
            LaunchUpdate::PreparingNvidiaDownload => self.active(Download, "准备连接", None),
            LaunchUpdate::NvidiaDownload(DownloadProgress { phase: DownloadPhase::Extract, .. }) => {
                self.active(Install, "正在解压 NVIDIA 组件", None);
            }
            LaunchUpdate::NvidiaDownload(DownloadProgress { phase: DownloadPhase::Verify, .. })
            | LaunchUpdate::VerifyingNvidia => self.active(Install, "正在校验 NVIDIA 组件", None),
            LaunchUpdate::NvidiaDownload(progress) => {
                let phase = match progress.phase {
                    DownloadPhase::Inspect => "正在读取下载信息",
                    DownloadPhase::Range => "按需下载",
                    DownloadPhase::CurlArchive => "整包下载（curl）",
                    DownloadPhase::PowerShellArchive => "整包下载（PowerShell）",
                    DownloadPhase::Extract | DownloadPhase::Verify => unreachable!(),
                };
                let (status, percent) = download_status(phase, progress.received, progress.total);
                self.active(Download, &status, percent);
            }
            LaunchUpdate::UsingInstalledNvidia => {
                self.active(Install, "正在检查本机 Streamline 和 DLSS", None);
                self.set_stage(Download, "跳过，使用本机组件", Some(100));
            }
            LaunchUpdate::UsingFidelityFx => {
                self.active(Start, "正在创建进程", None);
                self.set_stage(Download, "跳过，已选 FidelityFX", Some(100));
                self.set_stage(Install, "跳过，已选 FidelityFX", Some(100));
            }
            LaunchUpdate::StartingGame => self.active(Start, "正在创建进程", None),
            LaunchUpdate::GameStarted => {
                self.state.set(ProgressState::Complete);
                self.set_stage(Start, "已启动", Some(100));
                self.set_overall(self.stages.len(), "");
            }
        }
    }

    fn fail(&self) {
        if let ProgressState::Active(stage) = self.state.get() {
            self.state.set(ProgressState::Failed);
            let row = &self.stages[stage as usize];
            let percent = row.percent.get().unwrap_or(0);
            row.set(&format!("{} · 失败", window_text(row.caption)), Some(percent));
            row.color(PBST_ERROR);
            self.set_overall(stage as usize, " · 启动准备失败");
            self.overall.color(PBST_ERROR);
        }
    }
}

fn download_status(phase: &str, received: u64, total: u64) -> (String, Option<u32>) {
    const MIB: f64 = (1024 * 1024) as f64;
    if total > 0 {
        let percent = (u128::from(received.min(total)) * 100 / u128::from(total)) as u32;
        (
            format!("{phase} · {:.1} / {:.1} MiB（{percent}%）", received as f64 / MIB, total as f64 / MIB),
            Some(percent),
        )
    } else if received > 0 {
        (format!("{phase} · 已收到 {:.1} MiB", received as f64 / MIB), None)
    } else {
        (phase.to_owned(), None)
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
            WM_COMMAND if (wparam.0 >> 16) == 0
                || (wparam.0 as u16 == UPSCALER && (wparam.0 >> 16) as u32 == CBN_SELCHANGE) => {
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

pub(super) fn show_fatal_error(text: &str) {
    // SAFETY: text is kept alive for the duration of the modal message box.
    unsafe {
        MessageBoxW(None, &HSTRING::from(text), TITLE, MB_OK | MB_ICONERROR);
    }
}

fn open_logs(hwnd: HWND, logs: &Path) -> Result<()> {
    std::fs::create_dir_all(logs)
        .with_context(|| format!("创建目录 {}", logs.display()))
        .context("无法创建日志目录。")?;
    let directory = HSTRING::from(logs.as_os_str());
    let mut request = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        hwnd,
        lpVerb: w!("open"),
        lpFile: PCWSTR(directory.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: the request and directory string are valid for this call on the COM thread.
    unsafe { ShellExecuteExW(&mut request) }
        .with_context(|| format!("无法打开日志目录。\n路径 {}", logs.display()))
}

fn pick_folder(hwnd: HWND, current: &str) -> Result<Option<PathBuf>> {
    // SAFETY: COM is initialized on this thread, which owns the parent of this modal dialog.
    unsafe {
        let picker: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .context("创建 Windows 目录选择窗口")?;
        picker
            .SetOptions(
                picker.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_NOCHANGEDIR,
            )
            .context("设置目录选择窗口选项")?;
        picker.SetTitle(w!("选择目录"))?;
        if !current.is_empty()
            && let Ok(folder) =
                SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(current), None)
        {
            picker
                .SetFolder(&folder)
                .with_context(|| format!("打开目录 {}", current))?;
        }
        chosen_path(hwnd, &picker.cast()?)
    }
}

fn confirm_clear_cache(hwnd: HWND, cache: &Path) -> bool {
    let text = HSTRING::from(format!(
        "清除当前配置的着色器和管线缓存？\r\n\r\n{}\r\n\r\n将清除其中的 shaders 和 pipelines 目录。下次启动游戏时会重新编译，可能需要更长时间。",
        cache.display()
    ));
    // SAFETY: the text and owner window are valid for this modal dialog.
    unsafe { MessageBoxW(Some(hwnd), &text, TITLE, MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2) == IDYES }
}

fn pick_sdk_zip(hwnd: HWND) -> Result<Option<PathBuf>> {
    // SAFETY: the dialog is shown on its owning COM thread.
    unsafe {
        let picker: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .context("创建 Windows 文件选择窗口")?;
        picker.SetOptions(
            picker.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_FILEMUSTEXIST | FOS_NOCHANGEDIR,
        )?;
        picker.SetTitle(w!("导入 NVIDIA Streamline 2.14.16 Windows x64 ZIP"))?;
        picker.SetFileTypes(&[COMDLG_FILTERSPEC {
            pszName: w!("NVIDIA SDK ZIP"),
            pszSpec: w!("*.zip"),
        }])?;
        chosen_path(hwnd, &picker.cast()?)
    }
}

fn pick_zip(hwnd: HWND, logs: &Path) -> Result<Option<PathBuf>> {
    // SAFETY: the dialog's filters and COM interfaces remain alive while it is shown.
    unsafe {
        let picker: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)
            .context("创建 Windows 文件保存窗口")?;
        picker
            .SetOptions(
                picker.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_OVERWRITEPROMPT | FOS_NOCHANGEDIR,
            )
            .context("设置文件保存窗口选项")?;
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
            picker
                .SetFolder(&folder)
                .with_context(|| format!("打开目录 {}", logs.display()))?;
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
        let raw = picker
            .GetResult()
            .context("无法取得文件选择结果")?
            .GetDisplayName(SIGDN_FILESYSPATH)
            .context("无法取得所选路径")?;
        let path = OsString::from_wide(raw.as_wide());
        CoTaskMemFree(Some(raw.0.cast()));
        Ok(Some(PathBuf::from(path)))
    }
}
