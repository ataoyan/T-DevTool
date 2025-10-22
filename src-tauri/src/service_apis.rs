use std::collections::HashMap;
use std::sync::Mutex;
use serde::{Deserialize, Serialize};
use serde_json;
use reqwest::Client;
use rand::Rng;

/// 设备服务信息结构体
/// 
/// 记录每个设备上Android服务的状态信息
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DeviceServiceInfo {
    /// 设备ID
    pub device_id: String,
    /// 端口转发端口号
    pub port: u16,
    /// 服务是否正在运行
    pub is_running: bool,
    /// 服务URL地址
    pub service_url: String,
}

/// API响应结构体
/// 
/// 用于解析Android服务返回的JSON响应
#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    /// 请求是否成功
    pub success: bool,
    /// 返回的数据
    pub data: Option<T>,
    /// 错误信息（如果失败）
    pub error: Option<String>,
}

/// 服务API管理器
/// 
/// 负责管理所有设备上的Android服务，包括：
/// - APK安装和启动
/// - 端口转发管理
/// - 服务状态监控
/// - HTTP API请求
pub struct ServiceApiManager {
    /// 设备服务信息映射表 (设备ID -> 服务信息)
    services: Mutex<HashMap<String, DeviceServiceInfo>>,
    /// HTTP客户端，用于与Android服务通信
    client: Client,
}

impl ServiceApiManager {
    /// 创建新的服务API管理器
    /// 
    /// # 返回值
    /// * `Self` - 新的服务API管理器实例
    pub fn new() -> Self {
        Self {
            services: Mutex::new(HashMap::new()),
            client: Client::new(),
        }
    }

    /// 安装APK到设备
    /// 
    /// 使用adb install命令将TDeviceService APK安装到指定设备
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<(), String>` - 成功返回Ok(())，失败返回错误信息
    pub fn install_apk(&self, device_id: &str) -> Result<(), String> {
        use crate::adb_commands::AdbCommand;
        
        // 获取APK文件路径
        let apk_path = self.get_apk_path()?;
        
        println!("使用APK文件: {}", apk_path);
        
        // 执行adb install命令，-r参数表示覆盖安装
        let result = AdbCommand::execute_with_device(device_id, &["install", "-r", &apk_path]);
        
        if result.success {
            Ok(())
        } else {
            Err(result.error.unwrap_or_else(|| "APK安装失败".to_string()))
        }
    }
    
    /// 获取APK文件路径
    /// 
    /// 优先从应用资源中获取，如果不存在则从开发目录获取
    fn get_apk_path(&self) -> Result<String, String> {
        use std::env;
        use std::path::{Path, PathBuf};
        
        // 1. 尝试从应用资源目录获取
        if let Ok(exe_dir) = env::current_exe() {
            if let Some(exe_parent) = exe_dir.parent() {
                // 打包后的资源路径
                let bundled_paths = vec![
                    exe_parent.join("apps").join("app-debug.apk"),
                    exe_parent.join("resources").join("apps").join("app-debug.apk"),
                    exe_parent.join("..").join("apps").join("app-debug.apk"),
                ];
                
                for path in bundled_paths {
                    if path.exists() {
                        return Ok(path.to_string_lossy().to_string());
                    }
                }
            }
        }
        
        // 2. 尝试从开发目录获取
        let dev_paths = vec![
            "apps/app-debug.apk",
            "src-tauri/apps/app-debug.apk",
            "../service/app/build/outputs/apk/debug/app-debug.apk",
        ];
        
        for path in dev_paths {
            if Path::new(path).exists() {
                return Ok(path.to_string());
            }
        }
        
        Err("APK文件不存在，请确保APK文件在正确的位置".to_string())
    }

    /// 检查APK是否已安装
    /// 
    /// 使用adb shell pm list packages命令检查TDeviceService是否已安装
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<bool, String>` - 成功返回是否已安装，失败返回错误信息
    pub fn is_apk_installed(&self, device_id: &str) -> Result<bool, String> {
        use crate::adb_commands::AdbCommand;
        
        // TDeviceService的包名
        let package_name = "com.atao.tdeviceservice";
        // 执行pm list packages命令检查包是否已安装
        let result = AdbCommand::execute_with_device(
            device_id,
            &["shell", "pm", "list", "packages", package_name]
        );
        
        if result.success {
            if let Some(output) = result.data {
                // 检查输出中是否包含包名
                Ok(output.contains(package_name))
            } else {
                Ok(false)
            }
        } else {
            Err(result.error.unwrap_or_else(|| "检查APK安装状态失败".to_string()))
        }
    }

    /// 检查服务健康状态
    /// 
    /// 通过HTTP请求检查Android服务是否正常运行
    /// 
    /// # 参数
    /// * `service_url` - Android服务的URL地址
    /// 
    /// # 返回值get_request
    /// * `bool` - 服务健康返回true，否则返回false
    pub async fn check_service_health(&self, service_url: &str) -> bool {
        // 构造健康检查URL
        let health_url = format!("{}/api/health", service_url);
        
        // 发送HTTP GET请求检查服务状态
        match self.client.get(&health_url).timeout(std::time::Duration::from_secs(5)).send().await {
            Ok(response) => {
                let status = response.status();
                let is_success = status.is_success();
                is_success
            },
            Err(_e) => {
                false
            },
        }
    }

    /// 启动设备服务（后台运行，不打开界面）
    /// 
    /// 使用am start-foreground-service命令启动Android前台服务
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<(), String>` - 成功返回Ok(())，失败返回错误信息
    pub async fn start_service_background(&self, device_id: &str) -> Result<(), String> {
        use crate::adb_commands::AdbCommand;
        
        let package_name = "com.atao.tdeviceservice";
        
        // 使用前台服务启动命令
        println!("[DEBUG] 启动前台服务: am start-foreground-service -n {}/.service.DeviceService", package_name);
        let start_result = AdbCommand::execute_with_device(
            device_id, 
            &["shell", "am", "start-foreground-service", "-n", &format!("{}/.service.DeviceService", package_name)]
        );
        
        println!("[DEBUG] 前台服务启动结果: success={}, error={:?}", start_result.success, start_result.error);
        
        if start_result.success {
            println!("[DEBUG] 前台服务启动成功，等待3秒...");
            // 等待服务启动
            tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
            Ok(())
        } else {
            let error_msg = start_result.error.unwrap_or_else(|| "前台服务启动失败".to_string());
            println!("[DEBUG] 前台服务启动失败: {}", error_msg);
            Err(error_msg)
        }
    }

    /// 设置端口转发
    /// 
    /// 为Android服务设置ADB端口转发，将本地端口映射到设备的8080端口
    /// 优先使用已有的端口转发，避免重复设置
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<u16, String>` - 成功返回本地端口号，失败返回错误信息
    pub fn setup_port_forward(&self, device_id: &str) -> Result<u16, String> {
        use crate::adb_commands::AdbCommand;
        
        // 检查是否已有端口转发
        let existing_port = self.get_existing_forward_port(device_id)?;
        if let Some(port) = existing_port {
            return Ok(port);
        }
        
        // 生成随机端口（8000-8999范围）
        let port = self.generate_random_port();
        
        // 执行adb forward命令设置端口转发
        let result = AdbCommand::execute_with_device(
            device_id,
            &["forward", &format!("tcp:{}", port), "tcp:8080"]
        );
        
        if result.success {
            Ok(port)
        } else {
            Err(result.error.unwrap_or_else(|| "端口转发设置失败".to_string()))
        }
    }

    /// 获取已有的端口转发
    /// 
    /// 检查是否已经存在指向设备8080端口的端口转发
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<Option<u16>, String>` - 成功返回已有端口号（如果有），失败返回错误信息
    pub fn get_existing_forward_port(&self, device_id: &str) -> Result<Option<u16>, String> {
        use crate::adb_commands::AdbCommand;
        
        // 执行adb forward --list命令获取所有端口转发
        let result = AdbCommand::execute_with_device(device_id, &["forward", "--list"]);
        
        if result.success {
            if let Some(output) = result.data {
                // println!("[DEBUG] ADB端口转发列表: {}", output);
                // 遍历所有端口转发行
                for line in output.lines() {
                    // println!("[DEBUG] 检查端口转发行: {}", line);
                    // 检查是否包含设备ID和8080端口
                    if line.contains(device_id) && line.contains("tcp:8080") {
                        // println!("[DEBUG] 找到匹配的端口转发行: {}", line);
                        // 解析端口号 - 格式: 设备ID tcp:本地端口 tcp:8080
                        let parts: Vec<&str> = line.split_whitespace().collect();
                        if parts.len() >= 3 {
                            // parts[1] 应该是 "tcp:端口号"
                            if let Some(port_str) = parts[1].strip_prefix("tcp:") {
                                if let Ok(port_num) = port_str.parse::<u16>() {
                                    // println!("[DEBUG] 找到现有端口转发: {}", port_num);
                                    return Ok(Some(port_num));
                                }
                            }
                        }
                    }
                }
            }
        }
        
        Ok(None)
    }

    /// 生成随机端口
    /// 
    /// 在8000-8999范围内生成一个随机端口号
    /// 
    /// # 返回值
    /// * `u16` - 随机端口号
    fn generate_random_port(&self) -> u16 {
        let mut rng = rand::thread_rng();
        rng.gen_range(8000..9000)
    }

    /// 初始化设备服务
    /// 
    /// 完整的设备服务初始化流程，包括：
    /// 1. 检查服务是否已在运行
    /// 2. 检查并安装APK（如需要）
    /// 3. 启动Android服务
    /// 4. 设置端口转发
    /// 5. 等待服务就绪
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<DeviceServiceInfo, String>` - 成功返回服务信息，失败返回错误信息
    pub async fn initialize_device_service(&self, device_id: &str) -> Result<DeviceServiceInfo, String> {
        // 1. 检查服务是否已经在运行
        if let Some(existing_port) = self.get_existing_forward_port(device_id)? {
            let service_url = format!("http://127.0.0.1:{}", existing_port);
            if self.check_service_health(&service_url).await {
                let service_info = DeviceServiceInfo {
                    device_id: device_id.to_string(),
                    port: existing_port,
                    is_running: true,
                    service_url,
                };
                
                // 保存服务信息
                {
                    let mut services = self.services.lock().unwrap();
                    services.insert(device_id.to_string(), service_info.clone());
                }
                
                return Ok(service_info);
            }
        }
        
        // 2. 检查APK是否已安装
        if !self.is_apk_installed(device_id)? {
            self.install_apk(device_id)?;
        }
        
        // 3. 启动服务（不打开界面）
        self.start_service_background(device_id).await?;
        
        // 4. 设置端口转发
        let port = self.setup_port_forward(device_id)?;
        
        let service_info = DeviceServiceInfo {
            device_id: device_id.to_string(),
            port,
            is_running: true,
            service_url: format!("http://127.0.0.1:{}", port),
        };
        
        // 5. 保存服务信息
        {
            let mut services = self.services.lock().unwrap();
            services.insert(device_id.to_string(), service_info.clone());
        }
        
        // 6. 等待服务就绪（添加超时）
        match tokio::time::timeout(
            tokio::time::Duration::from_secs(20),
            self.wait_for_service_ready(&service_info.service_url)
        ).await {
            Ok(Ok(())) => {
                // 服务启动成功
            }
            Ok(Err(e)) => {
                return Err(format!("服务启动失败: {}", e));
            }
            Err(_) => {
                return Err("服务启动超时".to_string());
            }
        }
        
        Ok(service_info)
    }

    /// 等待服务就绪
    /// 
    /// 通过健康检查接口等待Android服务完全启动
    /// 最多尝试15次，每次间隔2秒
    /// 
    /// # 参数
    /// * `service_url` - Android服务的URL地址
    /// 
    /// # 返回值
    /// * `Result<(), String>` - 成功返回Ok(())，失败返回错误信息
    async fn wait_for_service_ready(&self, service_url: &str) -> Result<(), String> {
        let health_url = format!("{}/api/health", service_url);
        
        // 最多尝试15次，每次间隔2秒
        for _i in 0..15 {
            match self.client.get(&health_url).send().await {
                Ok(response) => {
                    if response.status().is_success() {
                        return Ok(());
                    }
                }
                Err(_e) => {
                    // 服务未就绪，继续重试
                }
            }
            // 服务还未就绪，等待2秒后重试
            tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
        }
        
        Err("服务启动超时".to_string())
    }

    /// 获取设备服务信息
    /// 
    /// 从内存中获取指定设备的服务信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Option<DeviceServiceInfo>` - 如果存在返回服务信息，否则返回None
    pub fn get_service_info(&self, device_id: &str) -> Option<DeviceServiceInfo> {
        let services = self.services.lock().unwrap();
        services.get(device_id).cloned()
    }

    /// 发送HTTP GET请求到Android服务
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `endpoint` - API端点路径
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回响应数据，失败返回错误信息
    pub async fn get_request(&self, device_id: &str, endpoint: &str) -> Result<String, String> {
        // 获取端口转发信息
        if let Ok(Some(port)) = self.get_existing_forward_port(device_id) {
            let url = format!("http://127.0.0.1:{}/{}", port, endpoint);
            
            match self.client.get(&url).send().await {
                Ok(response) => {
                    if response.status().is_success() {
                        match response.text().await {
                            Ok(text) => {
                                // 只对电池相关的API显示数据
                                if endpoint.starts_with("api/battery/") {
                                    // 解析JSON响应，提取data字段的值
                                    if let Ok(api_response) = serde_json::from_str::<ApiResponse<String>>(&text) {
                                        if api_response.success {
                                            if let Some(data) = api_response.data {
                                                println!("[电池数据] {}: {}", endpoint, data);
                                            }
                                        }
                                    }
                                }
                                Ok(text)
                            },
                            Err(e) => Err(format!("解析响应失败: {}", e)),
                        }
                    } else {
                        Err(format!("HTTP请求失败: {}", response.status()))
                    }
                }
                Err(e) => Err(format!("请求失败: {}", e)),
            }
        } else {
            Err("设备服务未初始化，请先设置端口转发".to_string())
        }
    }

    /// 发送HTTP POST请求到Android服务
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `endpoint` - API端点路径
    /// * `body` - 请求体数据
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回响应数据，失败返回错误信息
    pub async fn post_request(&self, device_id: &str, endpoint: &str, body: &str) -> Result<String, String> {
        if let Some(service_info) = self.get_service_info(device_id) {
            let url = format!("{}/{}", service_info.service_url, endpoint);
            
            match self.client.post(&url).body(body.to_string()).send().await {
                Ok(response) => {
                    if response.status().is_success() {
                        match response.text().await {
                            Ok(text) => Ok(text),
                            Err(e) => Err(format!("解析响应失败: {}", e)),
                        }
                    } else {
                        Err(format!("HTTP请求失败: {}", response.status()))
                    }
                }
                Err(e) => Err(format!("请求失败: {}", e)),
            }
        } else {
            Err("设备服务未初始化".to_string())
        }
    }
}
