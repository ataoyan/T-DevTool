use std::process::Command;
use serde::{Deserialize, Serialize};

/// ADB命令执行结果结构体
/// 
/// 包含ADB命令的执行结果, 支持泛型数据类型
#[derive(Debug, Serialize, Deserialize)]
pub struct AdbResult<T> {
    /// 命令是否执行成功
    pub success: bool,
    /// 返回的数据（如果成功）
    pub data: Option<T>,
    /// 错误信息（如果失败）
    pub error: Option<String>,
}

/// ADB命令执行器, 提供执行各种ADB命令的静态方法
pub struct AdbCommand;

impl AdbCommand {
    /// 执行基本的ADB命令, 并返回结果
    /// 
    /// # 参数
    /// * `args` - ADB命令参数数组
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 命令执行结果
    pub fn execute(args: &[&str]) -> AdbResult<String> {
        // 创建ADB命令
        let mut command = Command::new("adb");
        command.args(args);
        
        // Windows系统下隐藏控制台窗口
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        
        // 执行命令
        let output = command.output();

        match output {
            Ok(output) => {
                if output.status.success() {
                    // 命令执行成功，返回标准输出
                    AdbResult {
                        success: true,
                        data: Some(String::from_utf8_lossy(&output.stdout).to_string()),
                        error: None,
                    }
                } else {
                    // 命令执行失败，返回错误信息
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    AdbResult {
                        success: false,
                        data: None,
                        error: Some(format!("ADB命令执行失败: {}", stderr)),
                    }
                }
            }
            Err(e) => {
                // 命令执行异常，返回异常信息
                AdbResult {
                    success: false,
                    data: None,
                    error: Some(format!("执行ADB命令失败: {}", e)),
                }
            }
        }
    }

    /// 执行带设备序列号的ADB命令

    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `args` - ADB命令参数数组
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 命令执行结果
    pub fn execute_with_device(device_id: &str, args: &[&str]) -> AdbResult<String> {
        // 构造完整的命令参数，添加-s参数指定设备
        let mut full_args = vec!["-s", device_id];
        full_args.extend(args);
        Self::execute(&full_args)
    }

    /// 获取连接的设备列表
    /// 
    /// # 返回值
    /// * `AdbResult<Vec<String>>` - 成功返回设备ID列表，失败返回错误信息
    pub fn get_devices() -> AdbResult<Vec<String>> {
        let result = Self::execute(&["devices"]);
        
        match result {
            AdbResult { success: true, data: Some(output), .. } => {
                // 解析设备列表输出
                let devices: Vec<String> = output
                    .lines()
                    .skip(1) // 跳过标题行 "List of devices attached"
                    .filter(|line| !line.trim().is_empty())
                    .filter_map(|line| {
                        let parts: Vec<&str> = line.split('\t').collect();
                        // 只返回状态为"device"的设备
                        if parts.len() >= 2 && parts[1] == "device" {
                            Some(parts[0].to_string())
                        } else {
                            None
                        }
                    })
                    .collect();

                AdbResult {
                    success: true,
                    data: Some(devices),
                    error: None,
                }
            }
            AdbResult { success: false, error, .. } => AdbResult {
                success: false,
                data: None,
                error,
            },
            _ => AdbResult {
                success: false,
                data: None,
                error: Some("获取设备列表时发生未知错误".to_string()),
            },
        }
    }

    /// 获取设备属性
    /// 
    /// 通过adb shell getprop命令获取Android设备的系统属性
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID（如果为空则使用默认设备）
    /// * `property` - 属性名称（如：ro.product.model, ro.product.brand）
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 成功返回属性值，失败返回错误信息
    pub fn get_device_property(device_id: &str, property: &str) -> AdbResult<String> {
        let args = ["shell", "getprop", property];
        // 根据是否指定设备ID选择执行方式
        let result = if !device_id.is_empty() {
            Self::execute_with_device(device_id, &args)
        } else {
            Self::execute(&args)
        };
        
        match result {
            AdbResult { success: true, data: Some(mut value), .. } => {
                // 去除属性值的前后空白字符
                value = value.trim().to_string();
                AdbResult {
                    success: true,
                    data: Some(value),
                    error: None,
                }
            }
            _ => result,
        }
    }

    /// 检查ADB连接状态
    /// 
    /// # 返回值
    /// * `bool` - ADB是否正常工作
    pub fn check_connection() -> bool {
        let result = Self::execute(&["version"]);
        result.success
    }

    /// 重启ADB服务
    /// 
    /// # 返回值
    /// * `bool` - 重启是否成功
    pub fn restart_server() -> bool {
        // 停止ADB服务器
        let kill_result = Self::execute(&["kill-server"]);
        if !kill_result.success {
            return false;
        }
        
        // 重新启动ADB服务器
        let start_result = Self::execute(&["start-server"]);
        start_result.success
    }

    /// 获取安装的应用总数（包括系统应用）
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `AdbResult<i32>` - 成功返回应用数量，失败返回错误信息
    pub fn get_total_apps_count(device_id: &str) -> AdbResult<i32> {
        let args = ["shell", "pm", "list", "packages"];
        let result = Self::execute_with_device(device_id, &args);
        
        match result {
            AdbResult { success: true, data: Some(output), .. } => {
                let count = output.lines().filter(|line| !line.trim().is_empty()).count() as i32;
                AdbResult {
                    success: true,
                    data: Some(count),
                    error: None,
                }
            }
            _ => AdbResult {
                success: false,
                data: Some(0),
                error: Some("获取应用数量失败".to_string()),
            }
        }
    }

    /// 获取系统应用数量
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `AdbResult<i32>` - 成功返回系统应用数量，失败返回错误信息
    pub fn get_system_apps_count(device_id: &str) -> AdbResult<i32> {
        let args = ["shell", "pm", "list", "packages", "-s"];
        let result = Self::execute_with_device(device_id, &args);
        
        match result {
            AdbResult { success: true, data: Some(output), .. } => {
                let count = output.lines().filter(|line| !line.trim().is_empty()).count() as i32;
                AdbResult {
                    success: true,
                    data: Some(count),
                    error: None,
                }
            }
            _ => AdbResult {
                success: false,
                data: Some(0),
                error: Some("获取系统应用数量失败".to_string()),
            }
        }
    }

    /// 获取第三方应用包名列表
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `AdbResult<Vec<String>>` - 成功返回第三方应用包名列表，失败返回错误信息
    pub fn get_third_party_packages(device_id: &str) -> AdbResult<Vec<String>> {
        let args = ["shell", "pm", "list", "packages", "-3"];
        let result = Self::execute_with_device(device_id, &args);
        
        match result {
            AdbResult { success: true, data: Some(output), .. } => {
                // 解析包名列表，移除"package:"前缀
                let packages: Vec<String> = output
                    .lines()
                    .filter_map(|line| {
                        if line.starts_with("package:") {
                            Some(line.strip_prefix("package:").unwrap_or(line).to_string())
                        } else {
                            None
                        }
                    })
                    .collect();
                
                AdbResult {
                    success: true,
                    data: Some(packages),
                    error: None,
                }
            }
            AdbResult { success: false, error, .. } => {
                AdbResult {
                    success: false,
                    data: None,
                    error,
                }
            }
            _ => {
                AdbResult {
                    success: false,
                    data: None,
                    error: Some("获取第三方应用包名列表时发生未知错误".to_string()),
                }
            }
        }
    }

    /// 获取系统应用包名列表
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `AdbResult<Vec<String>>` - 成功返回系统应用包名列表，失败返回错误信息
    pub fn get_system_packages(device_id: &str) -> AdbResult<Vec<String>> {
        let args = ["shell", "pm", "list", "packages", "-s"];
        let result = Self::execute_with_device(device_id, &args);
        
        match result {
            AdbResult { success: true, data: Some(output), .. } => {
                // 解析包名列表，移除"package:"前缀
                let packages: Vec<String> = output
                    .lines()
                    .filter_map(|line| {
                        if line.starts_with("package:") {
                            Some(line.strip_prefix("package:").unwrap_or(line).to_string())
                        } else {
                            None
                        }
                    })
                    .collect();
                
                AdbResult {
                    success: true,
                    data: Some(packages),
                    error: None,
                }
            }
            AdbResult { success: false, error, .. } => {
                AdbResult {
                    success: false,
                    data: None,
                    error,
                }
            }
            _ => {
                AdbResult {
                    success: false,
                    data: None,
                    error: Some("获取系统应用包名列表时发生未知错误".to_string()),
                }
            }
        }
    }

    /// 获取当前运行的应用包名和活动名
    /// 
    /// 使用 dumpsys activity top 获取栈顶Activity
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `AdbResult<(String, String)>` - 成功返回(包名, 活动名)，失败返回错误信息
    pub fn get_current_app(device_id: &str) -> AdbResult<(String, String)> {
        // 使用 dumpsys activity top 获取栈顶Activity
        let args = ["shell", "dumpsys", "activity", "top"];
        let result = Self::execute_with_device(device_id, &args);
        
        match result {
            AdbResult { success: true, data: Some(output), .. } => {
                // 解析输出，获取最后一个ACTIVITY行
                // 格式: ACTIVITY 包名/活动名 ...
                let (package_name, activity_name) = Self::parse_activity_from_top(&output);
                
                AdbResult {
                    success: true,
                    data: Some((package_name, activity_name)),
                    error: None,
                }
            }
            _ => AdbResult {
                success: false,
                data: Some(("未知".to_string(), "未知".to_string())),
                error: Some("获取当前应用失败".to_string()),
            }
        }
    }

    /// 从dumpsys activity top输出中解析Activity信息
    /// 
    /// # 参数
    /// * `output` - dumpsys命令输出
    /// 
    /// # 返回值
    /// * `(String, String)` - (包名, 活动名)，如果提取失败返回("未知", "未知")
    fn parse_activity_from_top(output: &str) -> (String, String) {
        use regex::Regex;
        
        // 查找所有ACTIVITY行，取最后一个（栈顶）
        // 格式: ACTIVITY 包名/活动名 ...
        if let Ok(re) = Regex::new(r"ACTIVITY\s+([^\s]+)") {
            let mut last_match = None;
            
            for caps in re.captures_iter(output) {
                if let Some(activity_info) = caps.get(1) {
                    last_match = Some(activity_info.as_str());
                }
            }
            
            if let Some(activity_info) = last_match {
                // 分割包名和活动名: com.example.app/.MainActivity
                if let Some(slash_pos) = activity_info.find('/') {
                    let package = &activity_info[..slash_pos];
                    let activity = &activity_info[slash_pos + 1..];
                    
                    // 如果活动名以.开头，说明是相对路径，需要拼接包名
                    let full_activity = if activity.starts_with('.') {
                        format!("{}{}", package, activity)
                    } else {
                        activity.to_string()
                    };
                    
                    return (package.to_string(), full_activity);
                }
            }
        }
        
        ("未知".to_string(), "未知".to_string())
    }

    

    /// 获取应用名称
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `package` - 应用包名
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 成功返回应用名称，失败返回包名
    pub fn get_app_name(device_id: &str, package: &str) -> AdbResult<String> {
        // 使用dumpsys package获取应用信息
        let args = ["shell", "dumpsys", "package", package];
        let result = Self::execute_with_device(device_id, &args);
        
        match result {
            AdbResult { success: true, data: Some(output), .. } => {
                // 从输出中查找应用标签（applicationLabel）
                for line in output.lines() {
                    if line.trim().starts_with("applicationLabel=") {
                        if let Some(name) = line.split('=').nth(1) {
                            return AdbResult {
                                success: true,
                                data: Some(name.trim().to_string()),
                                error: None,
                            };
                        }
                    }
                }
                
                // 如果没找到，返回包名
                AdbResult {
                    success: true,
                    data: Some(package.to_string()),
                    error: None,
                }
            }
            _ => AdbResult {
                success: true,
                data: Some(package.to_string()),
                error: None,
            }
        }
    }

    /// 获取应用的启动Activity
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `package` - 应用包名
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 成功返回启动Activity，失败返回"未知"
    pub fn get_launch_activity(device_id: &str, package: &str) -> AdbResult<String> {
        // 使用dumpsys package获取应用信息，查找MAIN activity
        let args = ["shell", "cmd", "package", "resolve-activity", "--brief", package];
        let result = Self::execute_with_device(device_id, &args);
        
        match result {
            AdbResult { success: true, data: Some(output), .. } => {
                // 解析输出，查找Activity名称
                for line in output.lines() {
                    let line = line.trim();
                    // 跳过空行和非Activity行
                    if line.is_empty() || !line.contains('/') {
                        continue;
                    }
                    
                    // 格式通常是: package/activity
                    if let Some(slash_pos) = line.find('/') {
                        let activity = &line[slash_pos + 1..];
                        return AdbResult {
                            success: true,
                            data: Some(activity.trim().to_string()),
                            error: None,
                        };
                    }
                }
                
                AdbResult {
                    success: true,
                    data: Some("未知".to_string()),
                    error: None,
                }
            }
            _ => AdbResult {
                success: true,
                data: Some("未知".to_string()),
                error: None,
            }
        }
    }

    /// 通过包名+活动名启动应用
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `package_name` - 应用包名
    /// * `activity_name` - 启动活动名
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 启动结果
    pub fn launch_app_with_activity(device_id: &str, package_name: &str, activity_name: &str) -> AdbResult<String> {
        let activity = format!("{}/{}", package_name, activity_name);
        let args = ["shell", "am", "start", "-n", &activity];
        Self::execute_with_device(device_id, &args)
    }

    /// 通过monkey命令启动应用
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `package_name` - 应用包名
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 启动结果
    pub fn launch_app_with_monkey(device_id: &str, package_name: &str) -> AdbResult<String> {
        let args = ["shell", "monkey", "-p", package_name, "-c", "android.intent.category.LAUNCHER", "1"];
        Self::execute_with_device(device_id, &args)
    }

    /// 停止应用
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `package_name` - 应用包名
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 停止结果
    pub fn stop_app(device_id: &str, package_name: &str) -> AdbResult<String> {
        let args = ["shell", "am", "force-stop", package_name];
        Self::execute_with_device(device_id, &args)
    }

    /// 清空应用数据
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `package_name` - 应用包名
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 清空结果
    pub fn clear_app_data(device_id: &str, package_name: &str) -> AdbResult<String> {
        let args = ["shell", "pm", "clear", package_name];
        Self::execute_with_device(device_id, &args)
    }

    /// 提取应用APK
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `package_name` - 应用包名
    /// * `app_name` - 应用名称（用于文件名）
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 提取结果，包含文件路径
    pub fn extract_app(device_id: &str, package_name: &str, app_name: &str) -> AdbResult<String> {
        use std::path::PathBuf;
        use std::fs;
        
        // 创建输出目录
        let output_dir = PathBuf::from("extracted_apps");
        if let Err(e) = fs::create_dir_all(&output_dir) {
            return AdbResult {
                success: false,
                data: None,
                error: Some(format!("创建输出目录失败: {}", e)),
            };
        }
        
        // 生成安全的文件名
        let safe_app_name = app_name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect::<String>();
        let filename = format!("{}_{}.apk", safe_app_name, package_name);
        let output_path = output_dir.join(&filename);
        
        // 获取APK路径
        let get_path_args = ["shell", "pm", "path", package_name];
        let path_result = Self::execute_with_device(device_id, &get_path_args);
        
        match path_result {
            AdbResult { success: true, data: Some(path_output), .. } => {
                // 解析APK路径
                let apk_path = path_output.trim().strip_prefix("package:").unwrap_or(path_output.trim());
                
                // 提取APK文件
                let pull_args = ["pull", apk_path, output_path.to_str().unwrap()];
                let pull_result = Self::execute_with_device(device_id, &pull_args);
                
                match pull_result {
                    AdbResult { success: true, .. } => AdbResult {
                        success: true,
                        data: Some(output_path.to_string_lossy().to_string()),
                        error: None,
                    },
                    AdbResult { success: false, error: Some(err), .. } => AdbResult {
                        success: false,
                        data: None,
                        error: Some(format!("提取APK失败: {}", err)),
                    },
                    _ => AdbResult {
                        success: false,
                        data: None,
                        error: Some("提取APK失败: 未知错误".to_string()),
                    }
                }
            }
            AdbResult { success: false, error: Some(err), .. } => AdbResult {
                success: false,
                data: None,
                error: Some(format!("获取APK路径失败: {}", err)),
            },
            _ => AdbResult {
                success: false,
                data: None,
                error: Some("获取APK路径失败: 未知错误".to_string()),
            }
        }
    }

    /// 捕获设备屏幕截图并保存到文件
    /// 
    /// # 参数
    /// * `device_id` - 设备ID
    /// * `save_path` - 保存路径，可选
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 成功返回保存路径，失败返回错误信息
    pub fn screen_cap(device_id: &str, save_path: Option<&str>) -> AdbResult<String> {
        use std::fs::File;
        use std::io::Write;
        
        // 执行screencap命令
        let mut command = Command::new("adb");
        command.args(&["-s", device_id, "shell", "screencap", "-p"]);
        
        // Windows系统下隐藏控制台窗口
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        
        let output = command.output();
        
        match output {
            Ok(output) => {
                if output.status.success() {
                    // 处理CRLF到LF的转换
                    let mut data = Vec::new();
                    let mut is_cr = false;
                    
                    for &byte in &output.stdout {
                        if is_cr && byte == 0x0A {
                            // CRLF -> LF
                            is_cr = false;
                            if let Some(last) = data.last_mut() {
                                *last = byte;
                            }
                            continue;
                        }
                        is_cr = byte == 0x0D;
                        data.push(byte);
                    }
                    
                    // 确定保存路径
                    let file_path = save_path.unwrap_or("screencap.png");
                    
                    // 写入文件
                    match File::create(file_path) {
                        Ok(mut file) => {
                            if let Err(e) = file.write_all(&data) {
                                return AdbResult {
                                    success: false,
                                    data: None,
                                    error: Some(format!("写入文件失败: {}", e)),
                                };
                            }
                            
                            AdbResult {
                                success: true,
                                data: Some(file_path.to_string()),
                                error: None,
                            }
                        }
                        Err(e) => AdbResult {
                            success: false,
                            data: None,
                            error: Some(format!("创建文件失败: {}", e)),
                        }
                    }
                } else {
                    AdbResult {
                        success: false,
                        data: None,
                        error: Some(format!("截图命令执行失败: {}", String::from_utf8_lossy(&output.stderr))),
                    }
                }
            }
            Err(e) => AdbResult {
                success: false,
                data: None,
                error: Some(format!("执行截图命令失败: {}", e)),
            }
        }
    }

    /// 获取UI布局XML
    /// 
    /// # 参数
    /// * `device_id` - 设备ID
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - UI布局XML内容
    pub fn get_ui_layout(device_id: &str) -> AdbResult<String> {
        // 1. 将UI布局dump到设备的临时文件
        let dump_args = ["shell", "uiautomator", "dump", "/data/local/tmp/window_dump.xml"];
        let dump_result = Self::execute_with_device(device_id, &dump_args);
        
        if !dump_result.success {
            return AdbResult {
                success: false,
                data: None,
                error: Some(format!("UI布局dump失败: {}", dump_result.error.unwrap_or_default())),
            };
        }
        
        // 2. 读取文件内容
        let cat_args = ["shell", "cat", "/data/local/tmp/window_dump.xml"];
        let cat_result = Self::execute_with_device(device_id, &cat_args);
        
        // 3. 删除临时文件
        let _rm_result = Self::execute_with_device(device_id, &["shell", "rm", "/data/local/tmp/window_dump.xml"]);
        
        cat_result
    }

    /// 捕获设备屏幕截图并返回Base64数据
    /// 
    /// # 参数
    /// * `device_id` - 设备ID
    /// 
    /// # 返回值
    /// * `AdbResult<String>` - 包含Base64编码的图片数据
    pub fn screen_cap_base64(device_id: &str) -> AdbResult<String> {
        // 执行screencap命令
        let mut command = Command::new("adb");
        command.args(&["-s", device_id, "shell", "screencap", "-p"]);
        
        // Windows系统下隐藏控制台窗口
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            command.creation_flags(CREATE_NO_WINDOW);
        }
        
        let output = command.output();
        
        match output {
            Ok(output) => {
                if output.status.success() {
                    // 处理CRLF到LF的转换
                    let mut data = Vec::new();
                    let mut is_cr = false;
                    
                    for &byte in &output.stdout {
                        if is_cr && byte == 0x0A {
                            // CRLF -> LF
                            is_cr = false;
                            if let Some(last) = data.last_mut() {
                                *last = byte;
                            }
                            continue;
                        }
                        is_cr = byte == 0x0D;
                        data.push(byte);
                    }
                    
                    // 转换为Base64
                    use base64::{engine::general_purpose::STANDARD, Engine};
                    let base64_data = STANDARD.encode(&data);
                    
                    AdbResult {
                        success: true,
                        data: Some(base64_data),
                        error: None,
                    }
                } else {
                    AdbResult {
                        success: false,
                        data: None,
                        error: Some(format!("截图命令执行失败: {}", String::from_utf8_lossy(&output.stderr))),
                    }
                }
            }
            Err(e) => AdbResult {
                success: false,
                data: None,
                error: Some(format!("执行截图命令失败: {}", e)),
            }
        }
    }
}