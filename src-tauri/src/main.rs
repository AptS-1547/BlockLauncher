#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, Size, LogicalSize, LogicalPosition, Position};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let window = app.handle().get_webview_window("main").unwrap();
            
            // 设置初始小尺寸
            window.set_size(Size::Logical(LogicalSize { 
                width: 100.0, 
                height: 100.0 
            }))?;
            
            // 居中显示
            let screen = window.current_monitor()?.unwrap();
            let screen_size = screen.size();
            window.set_position(Position::Logical(LogicalPosition { 
                x: (screen_size.width as f64 - 100.0) / 2.0,
                y: (screen_size.height as f64 - 100.0) / 2.0
            }))?;
            
            // 禁用窗口调整大小，等动画完成后再启用
            window.set_resizable(false)?;
            window.show()?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![greet, resize_window, enable_resize])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// 窗口调整大小命令
#[tauri::command]
async fn resize_window(
    window: tauri::Window,
    width: f64,
    height: f64
) -> Result<(), String> {
    let screen = window.current_monitor().map_err(|e| e.to_string())?.unwrap();
    let screen_size = screen.size();
    
    // 批量设置尺寸和位置
    window.set_size(Size::Logical(LogicalSize { width, height }))
        .map_err(|e| e.to_string())?;
    
    window.set_position(Position::Logical(LogicalPosition { 
        x: (screen_size.width as f64 - width) / 2.0,
        y: (screen_size.height as f64 - height) / 2.0
    })).map_err(|e| e.to_string())?;
    
    Ok(())
}

// 启用窗口调整大小
#[tauri::command]
async fn enable_resize(window: tauri::Window) -> Result<(), String> {
    window.set_resizable(true).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
async fn launch_minecraft(version: String) -> Result<(), String> {
    // 启动Minecraft的逻辑
    Ok(())
}