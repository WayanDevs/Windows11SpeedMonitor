#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Duration;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, MonitorFromPoint,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    SetWindowLongPtrW, SetWindowPos, GetWindowLongPtrW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};
use serde::Serialize;
use sysinfo::Networks;
use tauri::{Emitter, Manager, PhysicalPosition};

#[derive(Clone, Serialize)]
struct NetworkPayload {
    download: u64,
    upload: u64,
}

/// Ambil raw HWND dari Tauri WebviewWindow
fn get_hwnd(window: &tauri::WebviewWindow) -> Option<HWND> {
    let handle = window.window_handle().ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(h) => Some(HWND(h.hwnd.get() as *mut _)),
        _ => None,
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let window = app
                .get_webview_window("main")
                .expect("main window not found");

            // Posisi widget — tepat di tengah vertikal taskbar
            if let Some(monitor) = window.current_monitor()? {
                let monitor_size = monitor.size();
                let scale = monitor.scale_factor();

                // Baca monitor info via Windows API untuk tahu tinggi taskbar sesungguhnya
                let pt = POINT {
                    x: (monitor_size.width as i32) / 2,
                    y: (monitor_size.height as i32) - 1,
                };

                let hmon: HMONITOR =
                    unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };

                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };

                let got_info = unsafe { GetMonitorInfoW(hmon, &mut mi) }.as_bool();

                // Tinggi taskbar = bottom monitor - bottom work area (physical px)
                let taskbar_height = if got_info {
                    mi.rcMonitor.bottom - mi.rcWork.bottom
                } else {
                    (48.0 * scale) as i32
                };

                // Ukuran widget dalam physical pixels
                let widget_w = (80.0 * scale) as i32;
                let widget_h = (36.0 * scale) as i32;

                // Tengah vertikal taskbar
                let taskbar_top = if got_info {
                    mi.rcWork.bottom
                } else {
                    monitor_size.height as i32 - taskbar_height
                };
                let pos_y = taskbar_top + (taskbar_height - widget_h) / 2;

                // Posisi X: sebelah kiri area tray icon
                let pos_x =
                    monitor_size.width as i32 - widget_w - (220.0 * scale) as i32;

                let _ =
                    window.set_size(tauri::PhysicalSize::new(widget_w as u32, widget_h as u32));
                let _ = window.set_position(PhysicalPosition::new(pos_x, pos_y));

                // Workaround: WebView2 di Windows kadang tidak render transparansi
                // saat pertama launch. Force resize singkat untuk trigger re-render.
                let _ = window.set_size(tauri::PhysicalSize::new(
                    widget_w as u32 - 1,
                    widget_h as u32,
                ));
                let _ = window.set_size(tauri::PhysicalSize::new(
                    widget_w as u32,
                    widget_h as u32,
                ));
            }

            // --- Setup HWND agar widget tidak hilang saat app lain dibuka ---
            if let Some(hwnd) = get_hwnd(&window) {
                unsafe {
                    // Tambah WS_EX_NOACTIVATE + WS_EX_TOOLWINDOW:
                    // - WS_EX_NOACTIVATE → window tidak diaktifkan saat diklik,
                    //   sehingga tidak ikut dalam urutan aktivasi & z-order tidak berubah
                    // - WS_EX_TOOLWINDOW → tidak muncul di Alt+Tab
                    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                    SetWindowLongPtrW(
                        hwnd,
                        GWL_EXSTYLE,
                        ex_style
                            | WS_EX_NOACTIVATE.0 as isize
                            | WS_EX_TOOLWINDOW.0 as isize,
                    );

                    // Assert HWND_TOPMOST pertama kali
                    let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                }

                // Thread keep-alive: re-assert HWND_TOPMOST setiap 500ms
                // Diperlukan karena Windows bisa mereset z-order saat app lain dibuka
                let hwnd_ptr = hwnd.0 as isize;
                std::thread::spawn(move || loop {
                    unsafe {
                        let _ = SetWindowPos(
                            HWND(hwnd_ptr as *mut _),
                            Some(HWND_TOPMOST),
                            0, 0, 0, 0,
                            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                        );
                    }
                    std::thread::sleep(Duration::from_millis(500));
                });
            }

            // Thread monitor network
            let app_handle = app.handle().clone();

            std::thread::spawn(move || {
                let mut networks = Networks::new_with_refreshed_list();

                loop {
                    networks.refresh(true);

                    let mut total_download = 0u64;
                    let mut total_upload = 0u64;

                    for (_, network) in &networks {
                        total_download += network.received();
                        total_upload += network.transmitted();
                    }

                    let _ = app_handle.emit(
                        "network-update",
                        NetworkPayload {
                            download: total_download,
                            upload: total_upload,
                        },
                    );

                    std::thread::sleep(Duration::from_secs(1));
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}