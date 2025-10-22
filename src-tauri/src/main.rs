// Windows平台下隐藏控制台窗口（仅在发布版本中）
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

// 模块声明
mod adb_commands;           // ADB命令执行模块
mod service_apis;           // 服务API管理模块
mod infos_basic;            // 基础设备信息模块

use tauri::State;
use std::collections::HashMap;
use std::sync::Mutex;
use serde::{Deserialize, Serialize};
use service_apis::ServiceApiManager;
use infos_basic::BasicDeviceInfo;

/// 截图结果结构体
/// 
/// 包含截图操作的结果信息
#[derive(Debug, Serialize, Deserialize)]
pub struct ScreenshotResult {
    /// 操作是否成功
    pub success: bool,
    /// 截图数据（Base64编码）
    pub data: Option<String>,
    /// 错误信息（如果失败）
    pub error: Option<String>,
}

/// 应用程序状态结构体
/// 
/// 管理整个应用程序的全局状态，包括设备信息和服务API管理器
pub struct AppState {
    /// 设备信息映射表 (设备ID -> 设备信息)
    devices: Mutex<HashMap<String, BasicDeviceInfo>>,
    /// 服务API管理器，负责管理Android服务
    service_api_manager: ServiceApiManager,
}

impl Default for AppState {
    /// 创建默认的应用程序状态
    /// 
    /// # 返回值
    /// * `Self` - 新的应用程序状态实例
    fn default() -> Self {
        Self {
            devices: Mutex::new(HashMap::new()),
            service_api_manager: ServiceApiManager::new(),
        }
    }
}

/// 获取已连接的设备列表
/// 
/// 通过ADB命令获取所有已连接的Android设备，并为每个设备获取基础信息
/// 如果设备信息已缓存，直接返回缓存信息；否则异步获取设备详细信息
/// 
/// # 参数
/// * `state` - 应用程序状态
/// 
/// # 返回值
/// * `Result<Vec<BasicDeviceInfo>, String>` - 成功返回设备列表，失败返回错误信息
#[tauri::command]
async fn get_connected_devices(state: State<'_, AppState>) -> Result<Vec<BasicDeviceInfo>, String> {
    use crate::adb_commands::AdbCommand;
    
    // 执行adb devices命令获取设备列表
    let devices_result = AdbCommand::get_devices();
    
    match devices_result {
        crate::adb_commands::AdbResult { success: true, data: Some(device_ids), .. } => {
            let mut devices = Vec::new();
            
            if device_ids.is_empty() {
                return Ok(devices);
            }
            
            // 先收集所有需要查询的设备ID（避免重复查询已缓存的设备）
            let mut devices_to_query = Vec::new();
            {
                let state_devices = state.devices.lock().unwrap();
                for device_id in &device_ids {
                    if let Some(device) = state_devices.get(device_id) {
                        // 使用已缓存的设备信息
                        devices.push(device.clone());
                    } else {
                        // 需要查询新设备
                        devices_to_query.push(device_id.clone());
                    }
                }
            }
            
            // 异步查询设备信息（不持有锁，避免阻塞）
            for device_id in devices_to_query {
                
                // 添加超时处理（10秒）
                let init_result = tokio::time::timeout(
                    tokio::time::Duration::from_secs(10),
                    initialize_device_service(&state, &device_id)
                ).await;
                
                match init_result {
                    Ok(Ok(device_info)) => {
                        // 更新状态并添加到结果列表
                        let mut state_devices = state.devices.lock().unwrap();
                        state_devices.insert(device_id.clone(), device_info.clone());
                        devices.push(device_info);
                    }
                    Ok(Err(e)) => {
                        eprintln!("获取设备 {} 信息失败: {}", device_id, e);
                        // 返回基础设备信息作为备选方案
                        let basic_info = BasicDeviceInfo {
                            id: device_id.clone(),
                            imei1: "未识别".to_string(),
                            imei2: "未识别".to_string(),
                            brand: "未知".to_string(),
                            manufacturer: "未知".to_string(),
                            name: format!("设备 {}", device_id),
                            model: "未知".to_string(),
                            soc_model: "未知".to_string(),
                            soc_manufacturer: "未知".to_string(),
                            board_platform: "未知".to_string(),
                            ram_size: "未知".to_string(),
                            storage_size: "未知".to_string(),
                            storage_used_percent: 0,
                            display: "未知".to_string(),
                            android_version: "未知".to_string(),
                            fingerprint: "未知".to_string(),
                            os: "未知".to_string(),
                            battery_level: 0,
                            battery_status: "未知".to_string(),
                            battery_health: "未知".to_string(),
                            battery_technology: "未知".to_string(),
                            battery_capacity: "未知".to_string(),
                            battery_temperature: 0.0,
                            battery_voltage: 0.0,
                            battery_current: 0.0,
                        };
                        devices.push(basic_info);
                    }
                    Err(_) => {
                        eprintln!("设备 {} 初始化超时", device_id);
                        // 返回基础设备信息作为备选方案
                        let basic_info = BasicDeviceInfo {
                            id: device_id.clone(),
                            imei1: "未识别".to_string(),
                            imei2: "未识别".to_string(),
                            brand: "未知".to_string(),
                            manufacturer: "未知".to_string(),
                            name: format!("设备 {} (超时)", device_id),
                            model: "未知".to_string(),
                            soc_model: "未知".to_string(),
                            soc_manufacturer: "未知".to_string(),
                            board_platform: "未知".to_string(),
                            ram_size: "未知".to_string(),
                            storage_size: "未知".to_string(),
                            storage_used_percent: 0,
                            display: "未知".to_string(),
                            android_version: "未知".to_string(),
                            fingerprint: "未知".to_string(),
                            os: "未知".to_string(),
                            battery_level: 0,
                            battery_status: "未知".to_string(),
                            battery_health: "未知".to_string(),
                            battery_technology: "未知".to_string(),
                            battery_capacity: "未知".to_string(),
                            battery_temperature: 0.0,
                            battery_voltage: 0.0,
                            battery_current: 0.0,
                        };
                        devices.push(basic_info);
                    }
                }
            }

            Ok(devices)
        }
        crate::adb_commands::AdbResult { success: false, error, .. } => {
            let error_msg = error.unwrap_or_else(|| "获取设备列表失败".to_string());
            eprintln!("获取设备列表失败: {}", error_msg);
            Err(error_msg)
        }
        _ => {
            let error_msg = "获取设备列表时发生未知错误".to_string();
            eprintln!("{}", error_msg);
            Err(error_msg)
        }
    }
}

/// 初始化设备服务
/// 
/// 为指定设备获取基础信息，不安装APK和启动service服务
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<BasicDeviceInfo, String>` - 成功返回设备信息，失败返回错误信息
async fn initialize_device_service(_state: &State<'_, AppState>, device_id: &str) -> Result<BasicDeviceInfo, String> {
    // 直接获取设备基础信息，不安装APK和启动服务
    let device_info = infos_basic::BasicDeviceInfoProvider::get_device_info(device_id)?;
    Ok(device_info)
}

/// 获取UI布局XML
/// 
/// # 参数
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<String, String>` - 成功返回UI布局XML，失败返回错误信息
#[tauri::command]
async fn get_ui_layout(device_id: String) -> Result<String, String> {
    let result = adb_commands::AdbCommand::get_ui_layout(&device_id);
    
    match result {
        adb_commands::AdbResult { success: true, data: Some(xml_content), .. } => Ok(xml_content),
        adb_commands::AdbResult { success: false, error: Some(err), .. } => Err(err),
        _ => Err("获取UI布局失败: 未知错误".to_string()),
    }
}

/// 截取设备屏幕（ADB方式，返回Base64）
/// 
/// 通过ADB命令截取指定设备的屏幕，返回Base64编码的图片数据
/// 
/// # 参数
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<String, String>` - 成功返回Base64数据，失败返回错误信息
#[tauri::command]
async fn screen_cap_base64(device_id: String) -> Result<String, String> {
    let result = adb_commands::AdbCommand::screen_cap_base64(&device_id);
    
    match result {
        adb_commands::AdbResult { success: true, data: Some(base64_data), .. } => Ok(base64_data),
        adb_commands::AdbResult { success: false, error: Some(err), .. } => Err(err),
        _ => Err("截图失败: 未知错误".to_string()),
    }
}

/// 截取设备屏幕（ADB方式）
/// 
/// 通过ADB命令截取指定设备的屏幕，保存到本地文件
/// 
/// # 参数
/// * `device_id` - 目标设备ID
/// * `save_path` - 保存路径，可选
/// 
/// # 返回值
/// * `Result<String, String>` - 成功返回保存路径，失败返回错误信息
#[tauri::command]
async fn screen_cap(device_id: String, save_path: Option<String>) -> Result<String, String> {
    let result = adb_commands::AdbCommand::screen_cap(&device_id, save_path.as_deref());
    
    match result {
        adb_commands::AdbResult { success: true, data: Some(path), .. } => Ok(path),
        adb_commands::AdbResult { success: false, error: Some(err), .. } => Err(err),
        _ => Err("截图失败: 未知错误".to_string()),
    }
}

/// 截取设备屏幕
/// 
/// 通过Android服务API截取指定设备的屏幕，返回Base64编码的图片数据
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<ScreenshotResult, String>` - 成功返回截图结果，失败返回错误信息
#[tauri::command]
async fn take_screenshot(state: State<'_, AppState>, device_id: String) -> Result<ScreenshotResult, String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    
    // 通过API获取设备截图
    let result = state.service_api_manager.get_request(&device_id, "api/screenshot").await;
    
    match result {
        Ok(image_data) => {
            // 将图片数据编码为Base64格式
            let base64_data = STANDARD.encode(&image_data.into_bytes());
            
            Ok(ScreenshotResult {
                success: true,
                data: Some(base64_data),
                error: None,
            })
        }
        Err(e) => {
            // 截图失败，返回错误信息
            Ok(ScreenshotResult {
                success: false,
                data: None,
                error: Some(e),
            })
        }
    }
}

/// 更新设备名称
/// 
/// 修改指定设备的显示名称
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// * `new_name` - 新的设备名称
/// 
/// # 返回值
/// * `Result<(), String>` - 成功返回Ok(())，失败返回错误信息
#[tauri::command]
async fn update_device_name(
    state: State<'_, AppState>,
    device_id: String,
    new_name: String,
) -> Result<(), String> {
    let mut devices = state.devices.lock().unwrap();
    if let Some(device) = devices.get_mut(&device_id) {
        device.name = new_name;
    }
    Ok(())
}

/// 刷新设备信息
/// 
/// 重新获取指定设备的基础信息并更新缓存
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<BasicDeviceInfo, String>` - 成功返回设备信息，失败返回错误信息
#[tauri::command]
async fn refresh_device_info(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<BasicDeviceInfo, String> {
    // 重新获取设备基础信息
    let device_info = infos_basic::BasicDeviceInfoProvider::get_device_info(&device_id)?;
    // 更新缓存
    let mut devices = state.devices.lock().unwrap();
    devices.insert(device_id, device_info.clone());
    Ok(device_info)
}

/// 检查ADB连接状态
/// 
/// 通过执行adb version命令检查ADB是否正常工作
/// 
/// # 返回值
/// * `Result<bool, String>` - 成功返回连接状态，失败返回错误信息
#[tauri::command]
async fn check_adb_connection() -> Result<bool, String> {
    use crate::adb_commands::AdbCommand;
    Ok(AdbCommand::check_connection())
}

/// 重启ADB服务
/// 
/// 停止并重新启动ADB服务器，用于解决连接问题
/// 
/// # 返回值
/// * `Result<bool, String>` - 成功返回重启状态，失败返回错误信息
#[tauri::command]
async fn restart_adb() -> Result<bool, String> {
    use crate::adb_commands::AdbCommand;
    Ok(AdbCommand::restart_server())
}

/// 检查设备服务状态
/// 
/// 检查指定设备上的Android服务是否正在运行
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<bool, String>` - 成功返回服务运行状态，失败返回错误信息
#[tauri::command]
async fn check_device_service_status(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<bool, String> {
    // 检查服务是否已经在运行
    if let Some(existing_port) = state.service_api_manager.get_existing_forward_port(&device_id)? {
        let service_url = format!("http://127.0.0.1:{}", existing_port);
        let is_healthy = state.service_api_manager.check_service_health(&service_url).await;
        Ok(is_healthy)
    } else {
        Ok(false)
    }
}

/// 检查APK是否已安装
/// 
/// 检查指定设备上是否已安装TDeviceService APK
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<bool, String>` - 成功返回安装状态，失败返回错误信息
#[tauri::command]
async fn check_apk_installed(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<bool, String> {
    state.service_api_manager.is_apk_installed(&device_id)
}

/// 安装APK到设备
/// 
/// 将TDeviceService APK安装到指定设备
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<(), String>` - 成功返回Ok(())，失败返回错误信息
#[tauri::command]
async fn install_device_apk(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<(), String> {
    state.service_api_manager.install_apk(&device_id)
}

/// 启动设备服务
/// 
/// 启动指定设备上的Android服务（前台服务）
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<(), String>` - 成功返回Ok(())，失败返回错误信息
#[tauri::command]
async fn start_device_service(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<(), String> {
    state.service_api_manager.start_service_background(&device_id).await
}

/// 获取实时电池信息
/// 
/// 通过Android服务的HTTP API获取详细的实时电池数据
/// 包括电流、功耗等ADB无法获取的信息
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<infos_basic::RealtimeBatteryInfo, String>` - 成功返回实时电池信息，失败返回错误信息
#[tauri::command]
async fn get_realtime_battery_info(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<infos_basic::RealtimeBatteryInfo, String> {
    infos_basic::BasicDeviceInfoProvider::get_realtime_battery_info(
        &state.service_api_manager,
        &device_id,
    ).await
}

/// 诊断服务状态
/// 
/// 检查Android服务的详细状态，包括端口转发、API响应等
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<String, String>` - 成功返回诊断信息，失败返回错误信息
#[tauri::command]
async fn diagnose_service_status(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<String, String> {
    let mut diagnostics = Vec::new();
    
    // 1. 检查APK安装状态
    match state.service_api_manager.is_apk_installed(&device_id) {
        Ok(true) => diagnostics.push("✅ APK安装: 已安装".to_string()),
        Ok(false) => diagnostics.push("❌ APK安装: 未安装".to_string()),
        Err(e) => diagnostics.push(format!("❌ APK检查: {}", e)),
    }
    
    // 2. 检查所有端口转发
    use crate::adb_commands::AdbCommand;
    let forward_result = AdbCommand::execute_with_device(&device_id, &["forward", "--list"]);
    if forward_result.success {
        if let Some(output) = forward_result.data {
            if output.trim().is_empty() {
                diagnostics.push("❌ 端口转发: 无任何端口转发".to_string());
            } else {
                diagnostics.push(format!("📋 所有端口转发:\n{}", output));
            }
        }
    } else {
        diagnostics.push("❌ 端口转发: 无法获取端口转发列表".to_string());
    }
    
    // 3. 检查特定端口转发
    if let Ok(Some(port)) = state.service_api_manager.get_existing_forward_port(&device_id) {
        diagnostics.push(format!("✅ 目标端口转发: {} -> 8080", port));
        
        // 4. 检查服务健康状态
        let service_url = format!("http://127.0.0.1:{}", port);
        let is_healthy = state.service_api_manager.check_service_health(&service_url).await;
        if is_healthy {
            diagnostics.push("✅ 服务健康检查: 通过".to_string());
            
            // 5. 测试各个API端点
            let endpoints = vec![
                ("健康检查", "api/health"),
                ("电池电量", "api/battery/level"),
                ("电池温度", "api/battery/temperature"),
                ("电池电流", "api/battery/current"),
                ("电池电压", "api/battery/voltage"),
                ("充电状态", "api/battery/charging"),
            ];
            
            for (name, endpoint) in endpoints {
                match state.service_api_manager.get_request(&device_id, endpoint).await {
                    Ok(response) => {
                        diagnostics.push(format!("✅ {}: {}", name, response));
                    }
                    Err(e) => {
                        diagnostics.push(format!("❌ {}: {}", name, e));
                    }
                }
            }
        } else {
            diagnostics.push("❌ 服务健康检查: 失败".to_string());
        }
    } else {
        diagnostics.push("❌ 目标端口转发: 未找到 (8080端口)".to_string());
    }
    
    // 6. 检查设备上的进程
    let ps_result = AdbCommand::execute_with_device(&device_id, &["shell", "ps", "|", "grep", "tdeviceservice"]);
    if ps_result.success {
        if let Some(output) = ps_result.data {
            if output.trim().is_empty() {
                diagnostics.push("❌ 设备进程: 未找到TDeviceService进程".to_string());
            } else {
                diagnostics.push(format!("📋 设备进程:\n{}", output));
            }
        }
    }
    
    // 7. 检查uiautomator服务占用情况
    let uiautomator_result = AdbCommand::execute_with_device(&device_id, &["shell", "dumpsys", "activity", "services"]);
    if uiautomator_result.success {
        if let Some(output) = uiautomator_result.data {
            // 在输出中查找uiautomator相关信息
            let lines: Vec<&str> = output.lines().collect();
            let mut uiautomator_found = false;
            for line in lines {
                if line.to_lowercase().contains("uiautomator") && line.contains("app=") {
                    diagnostics.push(format!("⚠️ uiautomator服务被占用: {}", line));
                    uiautomator_found = true;
                }
            }
            if !uiautomator_found {
                diagnostics.push("✅ uiautomator服务: 未被占用".to_string());
            }
        }
    }
    
    Ok(diagnostics.join("\n"))
}

/// 手动设置端口转发
/// 
/// 手动为设备设置端口转发，用于调试和修复端口转发问题
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<u16, String>` - 成功返回端口号，失败返回错误信息
#[tauri::command]
async fn setup_manual_port_forward(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<u16, String> {
    // 先尝试设置端口转发
    let port = state.service_api_manager.setup_port_forward(&device_id)?;
    
    // 验证端口转发是否成功
    let service_url = format!("http://127.0.0.1:{}", port);
    let is_healthy = state.service_api_manager.check_service_health(&service_url).await;
    
    if is_healthy {
        Ok(port)
    } else {
        Err("端口转发设置成功，但服务未响应".to_string())
    }
}

/// 强制启动Android服务
/// 
/// 强制启动Android服务，包括安装APK、启动服务、设置端口转发
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<String, String>` - 成功返回服务信息，失败返回错误信息
#[tauri::command]
async fn force_start_android_service(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<String, String> {
    let mut steps = Vec::new();
    
    // 1. 检查并安装APK
    match state.service_api_manager.is_apk_installed(&device_id) {
        Ok(true) => {
            steps.push("✅ APK已安装".to_string());
        }
        Ok(false) => {
            steps.push("📦 开始安装APK...".to_string());
            match state.service_api_manager.install_apk(&device_id) {
                Ok(_) => steps.push("✅ APK安装成功".to_string()),
                Err(e) => return Err(format!("APK安装失败: {}", e)),
            }
        }
        Err(e) => return Err(format!("APK检查失败: {}", e)),
    }
    
    // 2. 启动服务
    steps.push("🚀 启动Android服务...".to_string());
    match state.service_api_manager.start_service_background(&device_id).await {
        Ok(_) => steps.push("✅ 服务启动成功".to_string()),
        Err(e) => return Err(format!("服务启动失败: {}", e)),
    }
    
    // 3. 设置端口转发
    steps.push("🔗 设置端口转发...".to_string());
    match state.service_api_manager.setup_port_forward(&device_id) {
        Ok(port) => {
            steps.push(format!("✅ 端口转发设置成功: {} -> 8080", port));
            
            // 4. 等待服务就绪
            steps.push("⏳ 等待服务就绪...".to_string());
            let service_url = format!("http://127.0.0.1:{}", port);
            
            // 等待最多30秒
            for _i in 0..15 {
                if state.service_api_manager.check_service_health(&service_url).await {
                    steps.push("✅ 服务就绪！".to_string());
                    return Ok(steps.join("\n"));
                }
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
            }
            
            Err("服务启动超时".to_string())
        }
        Err(e) => Err(format!("端口转发设置失败: {}", e)),
    }
}

/// 获取现有的端口转发
/// 
/// 检查设备是否已经设置了端口转发到8080
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<Option<u16>, String>` - 成功返回端口号，如果没有则返回None
#[tauri::command]
fn get_existing_forward_port(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<Option<u16>, String> {
    state.service_api_manager.get_existing_forward_port(&device_id)
}

/// 设置端口转发
/// 
/// 查找可用端口并设置端口转发到设备的8080端口
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// 
/// # 返回值
/// * `Result<u16, String>` - 成功返回设置的端口号
#[tauri::command]
fn setup_port_forward(
    state: State<'_, AppState>,
    device_id: String,
) -> Result<u16, String> {
    state.service_api_manager.setup_port_forward(&device_id)
}

/// 检查服务健康状态
/// 
/// 通过HTTP请求检查服务的/api/health端点
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `service_url` - 服务URL地址（例如: http://127.0.0.1:8080）
/// 
/// # 返回值
/// * `Result<bool, String>` - 成功返回健康状态
#[tauri::command]
async fn check_service_health(
    state: State<'_, AppState>,
    service_url: String,
) -> Result<bool, String> {
    Ok(state.service_api_manager.check_service_health(&service_url).await)
}

/// 发送HTTP GET请求到Android服务
/// 
/// 通过端口转发向Android服务发送HTTP GET请求
/// 
/// # 参数
/// * `state` - 应用程序状态
/// * `device_id` - 目标设备ID
/// * `endpoint` - API端点路径（例如: api/battery/level）
/// 
/// # 返回值
/// * `Result<String, String>` - 成功返回响应数据，失败返回错误信息
#[tauri::command]
async fn get_request(
    state: State<'_, AppState>,
    device_id: String,
    endpoint: String,
) -> Result<String, String> {
    state.service_api_manager.get_request(&device_id, &endpoint).await
}

/// 获取设备应用信息
/// 
/// 通过Android服务API获取设备应用信息，包括总应用数、系统应用数、当前运行的应用等
/// 
/// # 参数
/// * `device_id` - 目标设备ID
/// * `offset` - 偏移量（从第几个应用开始加载）
/// * `limit` - 限制数量（加载多少个应用）
/// * `app_type` - 应用类型过滤 ("third_party", "system", "all")
/// * `state` - 应用程序状态
/// 
/// # 返回值
/// * `Result<infos_basic::AppInfo, String>` - 成功返回应用信息，失败返回错误信息
#[tauri::command]
async fn get_app_info(
    device_id: String,
    offset: usize,
    limit: usize,
    app_type: String,
    state: State<'_, AppState>,
    app_handle: tauri::AppHandle,
) -> Result<infos_basic::AppInfo, String> {
    infos_basic::BasicDeviceInfoProvider::get_app_info(&state.service_api_manager, &device_id, offset, limit, &app_type, Some(app_handle)).await
}

/// 获取指定类型的包名列表（不加载详情）
#[tauri::command]
fn get_packages(
    device_id: String,
    app_type: String,
) -> Result<Vec<String>, String> {
    infos_basic::BasicDeviceInfoProvider::get_packages(&device_id, &app_type)
}

/// 启动应用（通过包名+活动名）
#[tauri::command]
async fn launch_app_with_activity(
    device_id: String,
    package_name: String,
    activity_name: String,
) -> Result<serde_json::Value, String> {
    use crate::adb_commands::AdbCommand;
    
    let result = AdbCommand::launch_app_with_activity(&device_id, &package_name, &activity_name);
    
    if result.success {
        Ok(serde_json::json!({
            "success": true,
            "message": "应用启动成功"
        }))
    } else {
        Err(result.error.unwrap_or_else(|| "启动应用失败".to_string()))
    }
}

/// 启动应用（通过monkey命令）
#[tauri::command]
async fn launch_app_with_monkey(
    device_id: String,
    package_name: String,
) -> Result<serde_json::Value, String> {
    use crate::adb_commands::AdbCommand;
    
    let result = AdbCommand::launch_app_with_monkey(&device_id, &package_name);
    
    if result.success {
        Ok(serde_json::json!({
            "success": true,
            "message": "应用启动成功"
        }))
    } else {
        Err(result.error.unwrap_or_else(|| "启动应用失败".to_string()))
    }
}

/// 停止应用
#[tauri::command]
async fn stop_app(
    device_id: String,
    package_name: String,
) -> Result<serde_json::Value, String> {
    use crate::adb_commands::AdbCommand;
    
    let result = AdbCommand::stop_app(&device_id, &package_name);
    
    if result.success {
        Ok(serde_json::json!({
            "success": true,
            "message": "应用停止成功"
        }))
    } else {
        Err(result.error.unwrap_or_else(|| "停止应用失败".to_string()))
    }
}

/// 清空应用数据
#[tauri::command]
async fn clear_app_data(
    device_id: String,
    package_name: String,
) -> Result<serde_json::Value, String> {
    use crate::adb_commands::AdbCommand;
    
    let result = AdbCommand::clear_app_data(&device_id, &package_name);
    
    if result.success {
        Ok(serde_json::json!({
            "success": true,
            "message": "应用数据清空成功"
        }))
    } else {
        Err(result.error.unwrap_or_else(|| "清空应用数据失败".to_string()))
    }
}

/// 提取应用APK
#[tauri::command]
async fn extract_app(
    device_id: String,
    package_name: String,
    app_name: String,
) -> Result<serde_json::Value, String> {
    use crate::adb_commands::AdbCommand;
    
    let result = AdbCommand::extract_app(&device_id, &package_name, &app_name);
    
    if result.success {
        Ok(serde_json::json!({
            "success": true,
            "message": "应用提取成功",
            "filePath": result.data.unwrap_or_default()
        }))
    } else {
        Err(result.error.unwrap_or_else(|| "提取应用失败".to_string()))
    }
}


/// 停止应用
/// 
/// 通过am force-stop命令停止指定应用
/// 
/// # 参数
/// * `device_id` - 目标设备ID
/// * `package_name` - 应用包名
/// 
/// # 返回值
/// * `Result<bool, String>` - 成功返回true，失败返回错误信息
#[tauri::command]
async fn force_stop_app(
    device_id: String,
    package_name: String,
) -> Result<bool, String> {
    use crate::adb_commands::AdbCommand;
    
    let result = AdbCommand::execute_with_device(&device_id, &["shell", "am", "force-stop", &package_name]);
    
    if result.success {
        Ok(true)
    } else {
        Err(result.error.unwrap_or_else(|| "停止应用失败".to_string()))
    }
}

/// 终止设备进程
/// 
/// 通过进程ID终止设备上的进程
/// 
/// # 参数
/// * `device_id` - 目标设备ID
/// * `pid` - 进程ID
/// 
/// # 返回值
/// * `Result<bool, String>` - 成功返回true，失败返回错误信息
#[tauri::command]
async fn kill_device_process(
    device_id: String,
    pid: String,
) -> Result<bool, String> {
    use crate::adb_commands::AdbCommand;
    
    let result = AdbCommand::execute_with_device(&device_id, &["shell", "kill", "-9", &pid]);
    
    if result.success {
        Ok(true)
    } else {
        Err(result.error.unwrap_or_else(|| "终止进程失败".to_string()))
    }
}

/// 获取配置文件路径
#[tauri::command]
async fn get_config_path() -> Result<String, String> {
    use std::path::PathBuf;
    
    // 获取当前可执行文件所在目录
    let exe_path = std::env::current_exe()
        .map_err(|e| format!("无法获取可执行文件路径: {}", e))?;
    
    let exe_dir = exe_path.parent()
        .ok_or("无法获取可执行文件目录")?;
    
    // 构建 tauri.conf.json 路径
    let config_path = exe_dir.join("tauri.conf.json");
    
    // 如果当前目录没有配置文件，尝试在 src-tauri 目录中查找
    if !config_path.exists() {
        let src_tauri_path = exe_dir.join("src-tauri").join("tauri.conf.json");
        if src_tauri_path.exists() {
            return Ok(src_tauri_path.to_string_lossy().to_string());
        }
        
        // 如果在开发环境中，尝试从项目根目录查找
        let dev_config_path = exe_dir.join("..").join("src-tauri").join("tauri.conf.json");
        if dev_config_path.exists() {
            return Ok(dev_config_path.to_string_lossy().to_string());
        }
    }
    
    Ok(config_path.to_string_lossy().to_string())
}

/// 读取文件内容
#[tauri::command]
async fn read_file(path: String) -> Result<String, String> {
    use std::fs;
    
    fs::read_to_string(&path)
        .map_err(|e| format!("无法读取文件 {}: {}", path, e))
}

/// 打开文件夹
#[tauri::command]
async fn open_folder(folder_path: String) -> Result<serde_json::Value, String> {
    use std::process::Command;
    use std::path::Path;
    
    // 如果传入的是文件路径，获取其父目录
    let path = Path::new(&folder_path);
    let target_path = if path.is_file() {
        path.parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| folder_path.clone())
    } else {
        folder_path.clone()
    };
    
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("explorer")
            .arg(&target_path)
            .output();
        
        match output {
            Ok(_) => Ok(serde_json::json!({
                "success": true,
                "message": "文件夹已打开"
            })),
            Err(e) => Err(format!("无法打开文件夹: {}", e))
        }
    }
    
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("open")
            .arg(&target_path)
            .output();
        
        match output {
            Ok(_) => Ok(serde_json::json!({
                "success": true,
                "message": "文件夹已打开"
            })),
            Err(e) => Err(format!("无法打开文件夹: {}", e))
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        let output = Command::new("xdg-open")
            .arg(&target_path)
            .output();
        
        match output {
            Ok(_) => Ok(serde_json::json!({
                "success": true,
                "message": "文件夹已打开"
            })),
            Err(e) => Err(format!("无法打开文件夹: {}", e))
        }
    }
    
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        Err("不支持的操作系统".to_string())
    }
}

/// 应用程序主入口
/// 
/// 初始化Tauri应用程序，设置状态管理和命令处理器
/// 注册所有前端可调用的命令函数
fn main() {
    tauri::Builder::default()
        // 管理应用程序状态
        .manage(AppState::default())
        // 注册命令处理器，将Rust函数暴露给前端
        .invoke_handler(tauri::generate_handler![
            get_connected_devices,    // 获取已连接设备列表
            take_screenshot,          // 截取设备屏幕
            screen_cap,               // 截取设备屏幕（ADB方式）
            screen_cap_base64,        // 截取设备屏幕（ADB方式，Base64）
            get_ui_layout,            // 获取UI布局XML
            update_device_name,       // 更新设备名称
            refresh_device_info,      // 刷新设备信息
            check_adb_connection,     // 检查ADB连接状态
            restart_adb,              // 重启ADB服务
            check_device_service_status, // 检查设备服务状态
            check_apk_installed,      // 检查APK是否已安装
            install_device_apk,       // 安装APK到设备
            start_device_service,     // 启动设备服务
            get_realtime_battery_info, // 获取实时电池信息
            diagnose_service_status,  // 诊断服务状态
            setup_manual_port_forward, // 手动设置端口转发
            force_start_android_service, // 强制启动Android服务
            get_existing_forward_port, // 获取现有端口转发
            setup_port_forward,       // 设置端口转发
            check_service_health,     // 检查服务健康状态
            get_request,              // 发送HTTP GET请求
            get_app_info,             // 获取设备应用信息
            get_packages,             // 获取包名列表（第三方/系统）
            launch_app_with_activity, // 通过包名+活动名启动应用
            launch_app_with_monkey,   // 通过monkey启动应用
            stop_app,                 // 停止应用
            clear_app_data,           // 清空应用数据
            extract_app,              // 提取应用APK
            kill_device_process,      // 终止设备进程
            force_stop_app,           // 停止应用
            open_folder,              // 打开文件夹
            get_config_path,          // 获取配置文件路径
            read_file                 // 读取文件内容
        ])
        // 运行应用程序
        .run(tauri::generate_context!())
        .expect("运行Tauri应用时出错");
}