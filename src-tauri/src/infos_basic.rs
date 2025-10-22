use serde::{Deserialize, Serialize};
use tauri::Manager;
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};
use tokio::sync::Semaphore;
use futures::stream::{FuturesUnordered, StreamExt};
use crate::adb_commands::AdbResult;

/// 应用详细信息结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppDetailInfo {
    /// 应用名称
    pub name: String,
    /// 包名
    pub package: String,
    /// 启动活动名
    pub launch_activity: String,
    /// 是否为系统应用
    pub is_system: bool,
    /// 应用图标（Base64编码）
    pub icon: String,
    /// 版本信息
    pub version: String,
}

/// 应用信息结构体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInfo {
    /// 安装的应用总数（包括系统应用）
    pub total_apps: i32,
    /// 系统应用数量
    pub system_apps: i32,
    /// 当前运行的应用包名
    pub current_package: String,
    /// 当前运行的应用活动名
    pub current_activity: String,
    /// 应用列表
    pub app_list: Vec<AppDetailInfo>,
}

/// 电池信息结构体
#[derive(Debug, Clone)]
pub struct BatteryInfo {
    pub level: u8,
    pub status: String,
    pub health: String,
    pub technology: String,
    pub capacity: String,
    pub temperature: f32,
    pub voltage: f32,
}

/// 实时电池信息结构体（通过API获取）
/// 
/// 包含更详细的实时电池数据，用于实时更新功能
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeBatteryInfo {
    /// 电池电量百分比 (0-100)
    pub level: u8,
    /// 电池状态 (Charging, Discharging, Full, Not Charging)
    pub status: String,
    /// 电池健康状态 (Good, Cold, Dead, Overheat, etc.)
    pub health: String,
    /// 电池技术类型 (Li-ion, Li-poly, etc.)
    pub technology: String,
    /// 电池容量 (mAh)
    pub capacity: String,
    /// 电池温度 (摄氏度)
    pub temperature: f32,
    /// 电池电压 (伏特)
    pub voltage: f32,
    /// 电池电流 (毫安) - 新增
    pub current: f32,
    /// 充电方式 (AC, USB, Wireless, None) - 新增
    pub charge_type: String,
    /// 是否正在充电 - 新增
    pub is_charging: bool,
    /// 功耗 (毫瓦) - 计算得出: voltage * current - 新增
    pub power_consumption: f32,
    /// 数据获取时间戳 - 新增
    pub timestamp: u64,
}

/// 基础设备信息结构体
/// 
/// 包含Android设备的基础信息，用于前端显示和状态管理
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct BasicDeviceInfo {
    /// 设备ID
    pub id: String,
    /// IMEI1  # adb shell service call iphonesubinfo 4 i32 0 s16 shell
    pub imei1: String,
    /// IMEI2  # adb shell service call iphonesubinfo 4 i32 1 s16 shell
    pub imei2: String,
    /// 设备品牌 adb shell getprop ro.product.brand
    pub brand: String,
    /// 制造商 adb shell getprop ro.product.manufacturer
    pub manufacturer: String,
    /// 设备名称 adb shell getprop ro.product.name
    pub name: String,
    /// 设备型号 adb shell getprop ro.product.model
    pub model: String,
    /// 芯片 ro.soc.model
    pub soc_model: String,
    /// 芯片制造商 ro.soc.manufacturer
    pub soc_manufacturer: String,
    /// 主板型号 ro.board.platform
    pub board_platform: String,
    /// 运行内存大小 (GB)
    pub ram_size: String,
    /// 存储内存大小 (GB)
    pub storage_size: String,
    /// 已使用存储内存百分比 (0-100)
    pub storage_used_percent: u8,
    /// 显示 adb shell wm size + adb shell getprop ro.sf.lcd_density  720x1280(280dpi)
    pub display: String,
    /// 安卓版本 adb shell getprop ro.build.version.release 
    pub android_version: String,
    /// fingerprint adb shell getprop ro.build.fingerprint
    pub fingerprint: String,
    /// os 根据品牌和制造商推算
    pub os: String,
    /// 电池电量百分比 (0-100)
    pub battery_level: u8,
    /// 电池状态 (Charging, Discharging, Not charging, Full)
    pub battery_status: String,
    /// 电池健康度 (Good, Overheat, Dead, Over voltage, Unspecified failure, Cold)
    pub battery_health: String,
    /// 电池技术 (Li-ion, Li-poly, NiMH, NiCd, Unknown)
    pub battery_technology: String,
    /// 电池容量 (mAh)
    pub battery_capacity: String,
    /// 电池温度 (摄氏度)
    pub battery_temperature: f32,
    /// 电池电压 (伏特)
    pub battery_voltage: f32,
    /// 电池电流 (毫安) - 新增字段
    pub battery_current: f32,
}

/// 基础设备信息提供者
/// 
/// 提供获取设备基础信息的功能
pub struct BasicDeviceInfoProvider;

impl BasicDeviceInfoProvider {
    /// 仅获取指定类型的应用包名列表
    /// 
    /// # 参数
    /// * `device_id` - 设备ID
    /// * `app_type` - 应用类型 ("third_party" | "system")
    /// 
    /// # 返回值
    /// * `Result<Vec<String>, String>` - 包名列表
    pub fn get_packages(device_id: &str, app_type: &str) -> Result<Vec<String>, String> {
        use crate::adb_commands::{AdbCommand, AdbResult};
        let res = match app_type {
            "third_party" => AdbCommand::get_third_party_packages(device_id),
            "system" => AdbCommand::get_system_packages(device_id),
            _ => return Err(format!("不支持的应用类型: {}", app_type))
        };
        match res {
            AdbResult { success: true, data: Some(pkgs), .. } => Ok(pkgs),
            AdbResult { success: false, error, .. } => Err(error.unwrap_or_else(|| "获取包名失败".to_string())),
            _ => Err("未知错误".to_string()),
        }
    }
    /// 根据品牌和制造商推算OS名称
    /// 
    /// 支持国内外常见手机厂商的OS识别
    /// 
    /// # 参数
    /// * `brand` - 设备品牌
    /// * `manufacturer` - 制造商
    /// 
    /// # 返回值
    /// * `String` - 推算的OS名称
    fn detect_os_from_brand(brand: &str, manufacturer: &str) -> String {
        let brand_lower = brand.to_lowercase();
        let manufacturer_lower = manufacturer.to_lowercase();
        
        // 国内厂商
        if brand_lower.contains("xiaomi") || manufacturer_lower.contains("xiaomi") {
            "MIUI".to_string()
        } else if brand_lower.contains("huawei") || manufacturer_lower.contains("huawei") || 
                  brand_lower.contains("honor") || manufacturer_lower.contains("honor") {
            "HarmonyOS".to_string()
        } else if brand_lower.contains("oppo") || manufacturer_lower.contains("oppo") {
            "ColorOS".to_string()
        } else if brand_lower.contains("vivo") || manufacturer_lower.contains("vivo") {
            "FuntouchOS".to_string()
        } else if brand_lower.contains("oneplus") || manufacturer_lower.contains("oneplus") {
            "OxygenOS".to_string()
        } else if brand_lower.contains("realme") || manufacturer_lower.contains("realme") {
            "RealmeUI".to_string()
        } else if brand_lower.contains("meizu") || manufacturer_lower.contains("meizu") {
            "Flyme".to_string()
        } else if brand_lower.contains("transsion") || manufacturer_lower.contains("transsion") ||
                  brand_lower.contains("tecno") || manufacturer_lower.contains("tecno") ||
                  brand_lower.contains("itel") || manufacturer_lower.contains("itel") ||
                  brand_lower.contains("infinix") || manufacturer_lower.contains("infinix") {
            "HiOS".to_string()
        } else if brand_lower.contains("lenovo") || manufacturer_lower.contains("lenovo") {
            "ZUI".to_string()
        } else if brand_lower.contains("zte") || manufacturer_lower.contains("zte") {
            "MiFavor".to_string()
        } else if brand_lower.contains("coolpad") || manufacturer_lower.contains("coolpad") {
            "CoolUI".to_string()
        } else if brand_lower.contains("gionee") || manufacturer_lower.contains("gionee") {
            "AmigoOS".to_string()
        }
        // 国外厂商
        else if brand_lower.contains("samsung") || manufacturer_lower.contains("samsung") {
            "One UI".to_string()
        } else if brand_lower.contains("google") || manufacturer_lower.contains("google") {
            "Android".to_string()
        } else if brand_lower.contains("sony") || manufacturer_lower.contains("sony") {
            "Xperia UI".to_string()
        } else if brand_lower.contains("lg") || manufacturer_lower.contains("lg") {
            "LG UX".to_string()
        } else if brand_lower.contains("htc") || manufacturer_lower.contains("htc") {
            "Sense UI".to_string()
        } else if brand_lower.contains("motorola") || manufacturer_lower.contains("motorola") ||
                  brand_lower.contains("moto") || manufacturer_lower.contains("moto") {
            "My UX".to_string()
        } else if brand_lower.contains("nokia") || manufacturer_lower.contains("nokia") ||
                  brand_lower.contains("hmd") || manufacturer_lower.contains("hmd") {
            "Android One".to_string()
        } else if brand_lower.contains("asus") || manufacturer_lower.contains("asus") {
            "ZenUI".to_string()
        } else if brand_lower.contains("blackberry") || manufacturer_lower.contains("blackberry") {
            "BlackBerry OS".to_string()
        } else if brand_lower.contains("essential") || manufacturer_lower.contains("essential") {
            "Essential OS".to_string()
        } else if brand_lower.contains("pixel") || manufacturer_lower.contains("pixel") {
            "Android".to_string()
        }
        // 默认情况呃
        else {
            "Android".to_string()
        }
    }

    /// 推算存储容量到标准规格
    /// 
    /// 将实际存储容量推算到最接近的标准规格
    /// 标准规格：1G, 2G, 4G, 8G, 16G, 32G, 64G, 128G, 256G, 512G, 1T, 2T
    /// 例如：90G -> 64G, 122G -> 128G, 150G -> 128G
    /// 
    /// # 参数
    /// * `size_gb` - 实际存储容量（GB）
    /// 
    /// # 返回值
    /// * `String` - 推算后的标准规格
    fn round_memory_size(size_gb: f64) -> String {
        let standard_sizes = vec![
            1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0, 256.0, 512.0, 1024.0, 2048.0
        ];
        
        // 找到最接近的标准规格
        let mut closest_size = standard_sizes[0];
        let mut min_diff = (size_gb - closest_size).abs();
        
        for &standard_size in &standard_sizes {
            let diff = (size_gb - standard_size).abs();
            if diff < min_diff {
                min_diff = diff;
                closest_size = standard_size;
            }
        }
        
        // 如果最接近的规格比实际大小小很多，选择下一个更大的规格
        if closest_size < size_gb && min_diff > size_gb * 0.1 {
            for &standard_size in &standard_sizes {
                if standard_size > size_gb {
                    closest_size = standard_size;
                    break;
                }
            }
        }
        
        if closest_size >= 1024.0 {
            format!("{:.0}T", closest_size / 1024.0)
        } else {
            format!("{:.0}G", closest_size)
        }
    }
    
    /// 获取运行内存大小
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回运行内存大小，失败返回错误信息
    fn get_ram_size(device_id: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        // 尝试多种方法获取内存信息
        let commands = vec![
            vec!["shell", "cat", "/proc/meminfo"],
            vec!["shell", "getprop", "ro.config.low_ram"],
            vec!["shell", "dumpsys", "meminfo"]
        ];
        
        for cmd in commands {
            let result = AdbCommand::execute_with_device(device_id, &cmd);
            if result.success {
                if let Some(output) = result.data {
                    // 解析 /proc/meminfo
                    if cmd[1] == "cat" && cmd[2] == "/proc/meminfo" {
                        for line in output.lines() {
                            if line.starts_with("MemTotal:") {
                                if let Some(kb_str) = line.split_whitespace().nth(1) {
                                    if let Ok(kb) = kb_str.parse::<f64>() {
                                        let gb = kb / (1024.0 * 1024.0);
                                        return Ok(Self::round_memory_size(gb));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        
        Ok("未知".to_string())
    }
    
    /// 获取存储内存大小
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回存储内存大小，失败返回错误信息
    fn get_storage_size(device_id: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        // 尝试获取存储信息
        let commands = vec![
            vec!["shell", "df", "/data"],
            vec!["shell", "df", "/"],
            vec!["shell", "getprop", "ro.product.device"]
        ];
        
        for cmd in commands {
            let result = AdbCommand::execute_with_device(device_id, &cmd);
            if result.success {
                if let Some(output) = result.data {
                    // 解析 df 命令输出
                    if cmd[1] == "df" {
                        let lines: Vec<&str> = output.lines().collect();
                        if lines.len() > 1 {
                            let parts: Vec<&str> = lines[1].split_whitespace().collect();
                            if parts.len() >= 2 {
                                if let Ok(kb) = parts[1].parse::<f64>() {
                                    let gb = kb / (1024.0 * 1024.0);
                                    return Ok(Self::round_memory_size(gb));
                                }
                            }
                        }
                    }
                }
            }
        }
        
        Ok("未知".to_string())
    }

    /// 获取存储使用百分比
    /// 
    /// # 参数
    /// * `device_id` - 设备ID
    /// 
    /// # 返回值
    /// * `Result<u8, String>` - 成功返回使用百分比(0-100)，失败返回错误信息
    fn get_storage_used_percent(device_id: &str) -> Result<u8, String> {
        use crate::adb_commands::AdbCommand;
        
        // 尝试多个命令获取存储使用情况（按优先级排序）
        let commands = vec![
            vec!["shell", "df", "/storage/emulated/0"], // 内部存储（用户数据）
            vec!["shell", "df", "/data"],       // 数据分区
            vec!["shell", "df", "/sdcard"],     // SD卡分区
            vec!["shell", "df", "/"],           // 根分区（最后选择，通常100%）
        ];
        
        for cmd in commands {
            let result = AdbCommand::execute_with_device(device_id, &cmd);
            if result.success {
                if let Some(output) = result.data {
                    let lines: Vec<&str> = output.lines().collect();
                    if lines.len() > 1 {
                        let parts: Vec<&str> = lines[1].split_whitespace().collect();
                        if parts.len() >= 5 {
                            // df 输出格式: Filesystem 1K-blocks Used Available Use% Mounted-on
                            // 我们需要第5列（Use%）
                            let percent_str = parts[4].to_string();
                            // 移除 % 符号
                            let percent_clean = percent_str.replace("%", "");
                            if let Ok(percent) = percent_clean.parse::<u8>() {
                                // 验证百分比合理性（0-100）
                                if percent <= 100 {
                                    // 优先返回用户存储分区的使用情况
                                    if cmd[2] == "/storage/emulated/0" || cmd[2] == "/data" || cmd[2] == "/sdcard" {
                                        return Ok(percent);
                                    }
                                    // 跳过根分区，因为通常100%且不代表用户存储
                                    if cmd[2] == "/" {
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        
        // 如果获取失败，返回默认值 0
        Ok(0)
    }

    /// 获取设备基础信息
    /// 
    /// 通过ADB命令获取设备的基础信息（品牌、型号、制造商等）
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<BasicDeviceInfo, String>` - 成功返回设备信息，失败返回错误信息
    pub fn get_device_info(device_id: &str) -> Result<BasicDeviceInfo, String> {
        use crate::adb_commands::AdbCommand;
        
        // 获取设备型号
        let model_result = AdbCommand::get_device_property(device_id, "ro.product.model");
        let model = if model_result.success {
            model_result.data.unwrap_or_else(|| "未知".to_string())
        } else {
            "未知".to_string()
        };
        
        // 获取设备品牌
        let brand_result = AdbCommand::get_device_property(device_id, "ro.product.brand");
        let brand = if brand_result.success {
            brand_result.data.unwrap_or_else(|| "未知".to_string())
        } else {
            "未知".to_string()
        };
        
        // 获取制造商
        let manufacturer_result = AdbCommand::get_device_property(device_id, "ro.product.manufacturer");
        let manufacturer = if manufacturer_result.success {
            manufacturer_result.data.unwrap_or_else(|| "未知".to_string())
        } else {
            "未知".to_string()
        };
        
        // 获取设备名称
        let name_result = AdbCommand::get_device_property(device_id, "ro.product.name");
        let name = if name_result.success {
            name_result.data.unwrap_or_else(|| format!("{} {}", brand, model))
        } else {
            format!("{} {}", brand, model)
        };
        
        // 获取芯片型号
        let soc_model_result = AdbCommand::get_device_property(device_id, "ro.soc.model");
        let soc_model = if soc_model_result.success {
            soc_model_result.data.unwrap_or_else(|| "未知".to_string())
        } else {
            "未知".to_string()
        };
        
        // 获取芯片制造商
        let soc_manufacturer_result = AdbCommand::get_device_property(device_id, "ro.soc.manufacturer");
        let soc_manufacturer = if soc_manufacturer_result.success {
            soc_manufacturer_result.data.unwrap_or_else(|| "未知".to_string())
        } else {
            "未知".to_string()
        };
        
        // 获取主板型号
        let board_platform_result = AdbCommand::get_device_property(device_id, "ro.board.platform");
        let board_platform = if board_platform_result.success {
            board_platform_result.data.unwrap_or_else(|| "未知".to_string())
        } else {
            "未知".to_string()
        };
        
        // 获取运行内存大小
        let ram_size = Self::get_ram_size(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 获取存储内存大小
        let storage_size = Self::get_storage_size(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 获取存储使用百分比
        let storage_used_percent = Self::get_storage_used_percent(device_id).unwrap_or(0);
        
        // 获取显示信息
        let display = Self::get_display_info(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 获取IMEI1
        let imei1 = Self::get_imei(device_id, 0).unwrap_or_else(|_| "未识别".to_string());
        
        // 获取IMEI2
        let imei2 = Self::get_imei(device_id, 1).unwrap_or_else(|_| "未识别".to_string());
        
        // 获取Android版本
        let android_version = Self::get_android_version(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 获取设备指纹
        let fingerprint = Self::get_fingerprint(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 根据品牌和制造商推算OS
        let os = Self::detect_os_from_brand(&brand, &manufacturer);
        
        // 获取电池信息
        let battery_info = Self::get_battery_info(device_id);
        
        // 构造设备信息对象
        Ok(BasicDeviceInfo {
            id: device_id.to_string(),
            imei1,
            imei2,
            brand,
            manufacturer,
            name,
            model,
            soc_model,
            soc_manufacturer,
            board_platform,
            ram_size,
            storage_size,
            storage_used_percent,
            display,
            android_version,
            fingerprint,
            os,
            battery_level: battery_info.level,
            battery_status: battery_info.status,
            battery_health: battery_info.health,
            battery_technology: battery_info.technology,
            battery_capacity: battery_info.capacity,
            battery_temperature: battery_info.temperature,
            battery_voltage: battery_info.voltage,
            battery_current: 0.0, // ADB模式下无法获取电流，设为0
        })
    }

    /// 获取设备属性
    /// 
    /// 通过ADB命令获取设备的系统属性
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `property` - 属性名称
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回属性值，失败返回错误信息
    pub fn get_device_property(device_id: &str, property: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::get_device_property(device_id, property);
        
        if result.success {
            Ok(result.data.unwrap_or_else(|| "未知".to_string()))
        } else {
            Err(result.error.unwrap_or_else(|| format!("获取属性 {} 失败", property)))
        }
    }

    /// 获取设备制造商信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回制造商名称，失败返回错误信息
    pub fn get_manufacturer(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.product.manufacturer")
    }

    /// 获取设备型号信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回型号名称，失败返回错误信息
    pub fn get_model(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.product.model")
    }

    /// 获取设备品牌信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回品牌名称，失败返回错误信息
    pub fn get_brand(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.product.brand")
    }

    /// 获取芯片型号信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回芯片型号，失败返回错误信息
    pub fn get_soc_model(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.soc.model")
    }

    /// 获取芯片制造商信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回芯片制造商，失败返回错误信息
    pub fn get_soc_manufacturer(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.soc.manufacturer")
    }

    /// 获取主板型号信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回主板型号，失败返回错误信息
    pub fn get_board_platform(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.board.platform")
    }

    /// 获取Android版本信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回Android版本，失败返回错误信息
    pub fn get_android_version(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.build.version.release")
    }

    /// 获取设备指纹信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回设备指纹，失败返回错误信息
    pub fn get_fingerprint(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.build.fingerprint")
    }

    /// 获取API级别信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回API级别，失败返回错误信息
    pub fn get_api_level(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.build.version.sdk")
    }

    /// 获取设备序列号
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回序列号，失败返回错误信息
    pub fn get_serial_number(device_id: &str) -> Result<String, String> {
        Self::get_device_property(device_id, "ro.serialno")
    }

    /// 获取设备分辨率信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<(String, String), String>` - 成功返回(宽度, 高度)，失败返回错误信息
    pub fn get_screen_resolution(device_id: &str) -> Result<(String, String), String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "wm", "size"]);
        
        if result.success {
            if let Some(output) = result.data {
                // 解析分辨率输出，格式通常为 "Physical size: 1080x1920"
                if let Some(resolution) = output.split(": ").nth(1) {
                    if let Some((width, height)) = resolution.trim().split_once('x') {
                        return Ok((width.to_string(), height.to_string()));
                    }
                }
            }
        }
        
        Err("无法获取屏幕分辨率".to_string())
    }

    /// 获取设备密度信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回密度值，失败返回错误信息
    pub fn get_screen_density(device_id: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "wm", "density"]);
        
        if result.success {
            if let Some(output) = result.data {
                // 解析密度输出，格式通常为 "Physical density: 420"
                if let Some(density) = output.split(": ").nth(1) {
                    return Ok(density.trim().to_string());
                }
            }
        }
        
        Err("无法获取屏幕密度".to_string())
    }

    /// 获取IMEI码
    /// 
    /// 获取设备的IMEI码，支持IMEI1和IMEI2
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// * `slot` - SIM卡槽位 (0=IMEI1, 1=IMEI2)
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回IMEI码，失败返回错误信息
    fn get_imei(device_id: &str, slot: i32) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        // 执行service call命令获取IMEI
        let result = AdbCommand::execute_with_device(
            device_id, 
            &["shell", "service", "call", "iphonesubinfo", "4", "i32", &slot.to_string(), "s16", "shell"]
        );
        
        if result.success {
            if let Some(output) = result.data {
                // 解析输出，查找IMEI码
                if let Some(imei) = Self::parse_imei_from_output(&output) {
                    return Ok(imei);
                }
            }
        }
        
        Err("无法获取IMEI码".to_string())
    }

    /// 从service call输出中解析IMEI码
    /// 
    /// # 参数
    /// * `output` - service call命令的输出
    /// 
    /// # 返回值
    /// * `Option<String>` - 解析出的IMEI码，如果解析失败返回None
    fn parse_imei_from_output(output: &str) -> Option<String> {
        // 使用Python相同的逻辑 - 查找数字后跟点号的模式
        // 正则表达式 r'[0-9]\.' 匹配数字后跟点号的模式
        let digit_dot_pattern = regex::Regex::new(r"[0-9]\.").unwrap();
        let mut imei_digits = String::new();
        
        for mat in digit_dot_pattern.find_iter(output) {
            let matched = mat.as_str();
            // 提取数字部分（去掉点号）
            if let Some(digit) = matched.chars().next() {
                imei_digits.push(digit);
            }
        }
        
        // 如果提取的数字长度足够，取前15位作为IMEI
        if imei_digits.len() >= 15 {
            let imei = imei_digits.chars().take(15).collect::<String>();
            return Some(imei);
        }
        
        None
    }

    /// 获取设备显示信息
    /// 
    /// 获取设备的屏幕分辨率和密度信息，格式为 "720x1280(280dpi)"
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<String, String>` - 成功返回显示信息，失败返回错误信息
    fn get_display_info(device_id: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        // 获取屏幕分辨率
        let size_result = AdbCommand::execute_with_device(device_id, &["shell", "wm", "size"]);
        let resolution = if size_result.success {
            if let Some(output) = size_result.data {
                // 解析分辨率输出，格式通常为 "Physical size: 1080x1920"
                if let Some(resolution_str) = output.split(": ").nth(1) {
                    resolution_str.trim().to_string()
                } else {
                    "未知".to_string()
                }
            } else {
                "未知".to_string()
            }
        } else {
            "未知".to_string()
        };
        
        // 获取屏幕密度
        let density_result = AdbCommand::execute_with_device(device_id, &["shell", "getprop", "ro.sf.lcd_density"]);
        let density = if density_result.success {
            if let Some(output) = density_result.data {
                output.trim().to_string()
            } else {
                "未知".to_string()
            }
        } else {
            "未知".to_string()
        };
        
        // 组合显示信息
        if resolution != "未知" && density != "未知" {
            Ok(format!("{}({}dpi)", resolution, density))
        } else if resolution != "未知" {
            Ok(resolution)
        } else if density != "未知" {
            Ok(format!("密度: {}dpi", density))
        } else {
            Ok("未知".to_string())
        }
    }

    /// 获取电池信息
    /// 
    /// # 参数
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `BatteryInfo` - 电池信息结构体
    fn get_battery_info(device_id: &str) -> BatteryInfo {
        // 获取电池电量
        let level = Self::get_battery_level(device_id).unwrap_or(0);
        
        // 获取电池状态
        let status = Self::get_battery_status(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 获取电池健康度
        let health = Self::get_battery_health(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 获取电池技术
        let technology = Self::get_battery_technology(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 获取电池容量
        let capacity = Self::get_battery_capacity(device_id).unwrap_or_else(|_| "未知".to_string());
        
        // 获取电池温度
        let temperature = Self::get_battery_temperature(device_id).unwrap_or(0.0);
        
        // 获取电池电压
        let voltage = Self::get_battery_voltage(device_id).unwrap_or(0.0);
        
        BatteryInfo {
            level,
            status,
            health,
            technology,
            capacity,
            temperature,
            voltage,
        }
    }

    /// 获取电池电量百分比
    fn get_battery_level(device_id: &str) -> Result<u8, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "dumpsys", "battery"]);
        
        if result.success {
            if let Some(output) = result.data {
                for line in output.lines() {
                    if line.contains("level:") {
                        if let Some(level_str) = line.split(':').nth(1) {
                            if let Ok(level) = level_str.trim().parse::<u8>() {
                                return Ok(level);
                            }
                        }
                    }
                }
            }
        }
        
        Err("无法获取电池电量".to_string())
    }

    /// 获取电池状态
    fn get_battery_status(device_id: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "dumpsys", "battery"]);
        
        if result.success {
            if let Some(output) = result.data {
                let mut status = "未知".to_string();
                let mut charge_type = "".to_string();
                
                for line in output.lines() {
                    if line.contains("status:") {
                        if let Some(status_str) = line.split(':').nth(1) {
                            let status_val = status_str.trim();
                            status = match status_val {
                                "2" => "充电中".to_string(),
                                "3" => "放电中".to_string(),
                                "4" => "未充电".to_string(),
                                "5" => "已充满".to_string(),
                                _ => format!("未知状态({})", status_val),
                            };
                        }
                    }
                    
                    // 获取充电类型
                    if line.contains("AC powered:") {
                        if let Some(ac_str) = line.split(':').nth(1) {
                            if ac_str.trim() == "true" {
                                charge_type = "交流".to_string();
                            }
                        }
                    } else if line.contains("USB powered:") {
                        if let Some(usb_str) = line.split(':').nth(1) {
                            if usb_str.trim() == "true" {
                                charge_type = "USB".to_string();
                            }
                        }
                    } else if line.contains("Wireless powered:") {
                        if let Some(wireless_str) = line.split(':').nth(1) {
                            if wireless_str.trim() == "true" {
                                charge_type = "无线".to_string();
                            }
                        }
                    }
                }
                
                // 如果是充电状态，添加充电类型
                if status == "充电中" && !charge_type.is_empty() {
                    return Ok(format!("充电中({})", charge_type));
                } else if status == "已充满" && !charge_type.is_empty() {
                    return Ok(format!("已充满({})", charge_type));
                }
                
                return Ok(status);
            }
        }
        
        Err("无法获取电池状态".to_string())
    }

    /// 获取电池健康度
    fn get_battery_health(device_id: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "dumpsys", "battery"]);
        
        if result.success {
            if let Some(output) = result.data {
                for line in output.lines() {
                    if line.contains("health:") {
                        if let Some(health_str) = line.split(':').nth(1) {
                            let health = health_str.trim();
                            return Ok(match health {
                                "2" => "良好".to_string(),
                                "3" => "过热".to_string(),
                                "4" => "损坏".to_string(),
                                "5" => "过压".to_string(),
                                "6" => "未知故障".to_string(),
                                "7" => "过冷".to_string(),
                                _ => format!("未知健康度({})", health),
                            });
                        }
                    }
                }
            }
        }
        
        Err("无法获取电池健康度".to_string())
    }

    /// 获取电池技术
    fn get_battery_technology(device_id: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "dumpsys", "battery"]);
        
        if result.success {
            if let Some(output) = result.data {
                for line in output.lines() {
                    if line.contains("technology:") {
                        if let Some(tech_str) = line.split(':').nth(1) {
                            return Ok(tech_str.trim().to_string());
                        }
                    }
                }
            }
        }
        
        Err("无法获取电池技术".to_string())
    }

    /// 获取电池容量
    fn get_battery_capacity(device_id: &str) -> Result<String, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "dumpsys", "battery"]);
        
        if result.success {
            if let Some(output) = result.data {
                for line in output.lines() {
                    if line.contains("capacity:") {
                        if let Some(cap_str) = line.split(':').nth(1) {
                            let capacity = cap_str.trim();
                            if !capacity.is_empty() && capacity != "0" {
                                return Ok(format!("{}mAh", capacity));
                            }
                        }
                    }
                }
            }
        }
        
        Err("无法获取电池容量".to_string())
    }

    /// 获取电池温度
    fn get_battery_temperature(device_id: &str) -> Result<f32, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "dumpsys", "battery"]);
        
        if result.success {
            if let Some(output) = result.data {
                for line in output.lines() {
                    if line.contains("temperature:") {
                        if let Some(temp_str) = line.split(':').nth(1) {
                            if let Ok(temp) = temp_str.trim().parse::<f32>() {
                                // 温度单位从0.1°C转换为°C
                                return Ok(temp / 10.0);
                            }
                        }
                    }
                }
            }
        }
        
        Err("无法获取电池温度".to_string())
    }

    /// 获取电池电压
    fn get_battery_voltage(device_id: &str) -> Result<f32, String> {
        use crate::adb_commands::AdbCommand;
        
        let result = AdbCommand::execute_with_device(device_id, &["shell", "dumpsys", "battery"]);
        
        if result.success {
            if let Some(output) = result.data {
                for line in output.lines() {
                    if line.contains("voltage:") && !line.contains("Max charging voltage") {
                        if let Some(volt_str) = line.split(':').nth(1) {
                            if let Ok(voltage) = volt_str.trim().parse::<f32>() {
                                // 电压单位从mV转换为V
                                return Ok(voltage / 1000.0);
                            }
                        }
                    }
                }
            }
        }
        
        Err("无法获取电池电压".to_string())
    }

    /// 通过API获取实时电池信息
    /// 
    /// 使用Android服务的HTTP API获取更详细的实时电池数据
    /// 包括电流、功耗等ADB无法获取的信息
    /// 
    /// # 参数
    /// * `service_api_manager` - 服务API管理器
    /// * `device_id` - 目标设备ID
    /// 
    /// # 返回值
    /// * `Result<RealtimeBatteryInfo, String>` - 成功返回实时电池信息，失败返回错误信息
    pub async fn get_realtime_battery_info(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<RealtimeBatteryInfo, String> {
        use std::time::{SystemTime, UNIX_EPOCH};
        
        // 获取当前时间戳
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // 并行获取所有电池信息
        let (level_result, temperature_result, health_result, charging_result, 
             is_charging_result, charge_type_result, current_result, voltage_result) = tokio::join!(
            Self::get_battery_level_from_api(service_api_manager, device_id),
            Self::get_battery_temperature_from_api(service_api_manager, device_id),
            Self::get_battery_health_from_api(service_api_manager, device_id),
            Self::get_battery_charging_from_api(service_api_manager, device_id),
            Self::get_battery_is_charging_from_api(service_api_manager, device_id),
            Self::get_battery_charge_type_from_api(service_api_manager, device_id),
            Self::get_battery_current_from_api(service_api_manager, device_id),
            Self::get_battery_voltage_from_api(service_api_manager, device_id),
        );
        
        // 解析各个API的响应
        let level = level_result.unwrap_or(0);
        let temperature = temperature_result.unwrap_or(0.0);
        let health = health_result.unwrap_or_else(|_| "未知".to_string());
        let status = charging_result.unwrap_or_else(|_| "未知".to_string());
        let is_charging = is_charging_result.unwrap_or(false);
        let charge_type = charge_type_result.unwrap_or_else(|_| "未知".to_string());
        let current = current_result.unwrap_or(0.0);
        let voltage = voltage_result.unwrap_or(0.0);
        
        // 计算功耗 (毫瓦)
        let power_consumption = voltage * current;
        
        Ok(RealtimeBatteryInfo {
            level,
            status,
            health,
            technology: "Li-ion".to_string(), // API中没有技术信息，使用默认值
            capacity: "未知".to_string(), // API中没有容量信息，使用默认值
            temperature,
            voltage,
            current,
            charge_type,
            is_charging,
            power_consumption,
            timestamp,
        })
    }

    /// 从API获取电池电量
    async fn get_battery_level_from_api(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<u8, String> {
        let response = service_api_manager.get_request(device_id, "api/battery/level").await?;
        let api_response: crate::service_apis::ApiResponse<String> = serde_json::from_str(&response)
            .map_err(|e| format!("解析API响应失败: {}", e))?;
        
        if api_response.success {
            if let Some(data) = api_response.data {
                // 解析百分比字符串，如 "85.5%"
                if let Some(percent_str) = data.strip_suffix('%') {
                    if let Ok(level) = percent_str.parse::<f32>() {
                        return Ok(level.round() as u8);
                    }
                }
            }
        }
        
        Err(api_response.error.unwrap_or_else(|| "获取电池电量失败".to_string()))
    }

    /// 从API获取电池温度
    async fn get_battery_temperature_from_api(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<f32, String> {
        let response = service_api_manager.get_request(device_id, "api/battery/temperature").await?;
        let api_response: crate::service_apis::ApiResponse<String> = serde_json::from_str(&response)
            .map_err(|e| format!("解析API响应失败: {}", e))?;
        
        if api_response.success {
            if let Some(data) = api_response.data {
                // 解析温度字符串，如 "32.5°C"
                if let Some(temp_str) = data.strip_suffix('°') {
                    if let Ok(temperature) = temp_str.parse::<f32>() {
                        return Ok(temperature);
                    }
                }
            }
        }
        
        Err(api_response.error.unwrap_or_else(|| "获取电池温度失败".to_string()))
    }

    /// 从API获取电池健康状态
    async fn get_battery_health_from_api(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<String, String> {
        let response = service_api_manager.get_request(device_id, "api/battery/health").await?;
        let api_response: crate::service_apis::ApiResponse<String> = serde_json::from_str(&response)
            .map_err(|e| format!("解析API响应失败: {}", e))?;
        
        if api_response.success {
            if let Some(data) = api_response.data {
                return Ok(data);
            }
        }
        
        Err(api_response.error.unwrap_or_else(|| "获取电池健康状态失败".to_string()))
    }

    /// 从API获取充电状态
    async fn get_battery_charging_from_api(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<String, String> {
        let response = service_api_manager.get_request(device_id, "api/battery/charging").await?;
        let api_response: crate::service_apis::ApiResponse<String> = serde_json::from_str(&response)
            .map_err(|e| format!("解析API响应失败: {}", e))?;
        
        if api_response.success {
            if let Some(data) = api_response.data {
                return Ok(data);
            }
        }
        
        Err(api_response.error.unwrap_or_else(|| "获取充电状态失败".to_string()))
    }

    /// 从API获取是否正在充电
    async fn get_battery_is_charging_from_api(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<bool, String> {
        let response = service_api_manager.get_request(device_id, "api/battery/isCharging").await?;
        let api_response: crate::service_apis::ApiResponse<String> = serde_json::from_str(&response)
            .map_err(|e| format!("解析API响应失败: {}", e))?;
        
        if api_response.success {
            if let Some(data) = api_response.data {
                return Ok(data.to_lowercase() == "true");
            }
        }
        
        Err(api_response.error.unwrap_or_else(|| "获取充电状态失败".to_string()))
    }

    /// 从API获取充电方式
    async fn get_battery_charge_type_from_api(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<String, String> {
        let response = service_api_manager.get_request(device_id, "api/battery/chargeType").await?;
        let api_response: crate::service_apis::ApiResponse<String> = serde_json::from_str(&response)
            .map_err(|e| format!("解析API响应失败: {}", e))?;
        
        if api_response.success {
            if let Some(data) = api_response.data {
                return Ok(data);
            }
        }
        
        Err(api_response.error.unwrap_or_else(|| "获取充电方式失败".to_string()))
    }

    /// 从API获取电池电流
    async fn get_battery_current_from_api(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<f32, String> {
        let response = service_api_manager.get_request(device_id, "api/battery/current").await?;
        
        let api_response: crate::service_apis::ApiResponse<String> = serde_json::from_str(&response)
            .map_err(|e| format!("解析API响应失败: {}", e))?;
        
        if api_response.success {
            if let Some(data) = api_response.data {
                // 解析电流字符串，如 "1500 mA" 或 "未知"
                if data == "未知" || data == "Unknown" {
                    return Err("设备不支持电流获取".to_string());
                }
                
                if let Some(current_str) = data.strip_suffix(" mA") {
                    if let Ok(current) = current_str.parse::<f32>() {
                        return Ok(current);
                    }
                }
                
                // 尝试直接解析数字
                if let Ok(current) = data.parse::<f32>() {
                    return Ok(current);
                }
            }
        }
        
        Err(api_response.error.unwrap_or_else(|| "获取电池电流失败".to_string()))
    }

    /// 从API获取电池电压
    async fn get_battery_voltage_from_api(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
    ) -> Result<f32, String> {
        let response = service_api_manager.get_request(device_id, "api/battery/voltage").await?;
        let api_response: crate::service_apis::ApiResponse<String> = serde_json::from_str(&response)
            .map_err(|e| format!("解析API响应失败: {}", e))?;
        
        if api_response.success {
            if let Some(data) = api_response.data {
                // 解析电压字符串，如 "4.318 V"
                if let Some(volt_str) = data.strip_suffix(" V") {
                    if let Ok(voltage) = volt_str.parse::<f32>() {
                        return Ok(voltage);
                    }
                }
            }
        }
        
        Err(api_response.error.unwrap_or_else(|| "获取电池电压失败".to_string()))
    }

    /// 获取设备应用信息（通过API）
    /// 
    /// 通过Android服务API获取应用信息，包括总应用数、系统应用数、当前运行的应用等
    /// 
    /// # 参数
    /// * `service_api_manager` - 服务API管理器
    /// * `device_id` - 目标设备ID
    /// * `offset` - 偏移量（从第几个应用开始加载）
    /// * `limit` - 限制数量（加载多少个应用）
    /// * `app_type` - 应用类型过滤 ("third_party", "system", "all")
    /// 
    /// # 返回值
    /// * `Result<AppInfo, String>` - 成功返回应用信息，失败返回错误信息
    pub async fn get_app_info(
        service_api_manager: &crate::service_apis::ServiceApiManager,
        device_id: &str,
        offset: usize,
        limit: usize,
        app_type: &str,
        app_handle: Option<tauri::AppHandle>,
    ) -> Result<AppInfo, String> {
        use crate::adb_commands::AdbCommand;
        use crate::service_apis::ApiResponse;
        
        // 获取安装的应用总数（通过ADB）
        let total_apps_result = AdbCommand::get_total_apps_count(device_id);
        let total_apps = if total_apps_result.success {
            total_apps_result.data.unwrap_or(0)
        } else {
            0
        };
        
        // 获取系统应用数量（通过ADB）
        let system_apps_result = AdbCommand::get_system_apps_count(device_id);
        let system_apps = if system_apps_result.success {
            system_apps_result.data.unwrap_or(0)
        } else {
            0
        };
        
        // 获取当前运行的应用（通过ADB）
        let current_app_result = AdbCommand::get_current_app(device_id);
        let (current_package, current_activity) = if current_app_result.success {
            current_app_result.data.unwrap_or(("未知".to_string(), "未知".to_string()))
        } else {
            ("未知".to_string(), "未知".to_string())
        };
        
        // 获取应用列表（通过ADB）
        let mut app_list = Vec::new();

        // 若仅请求基本信息（limit == 0），直接返回，不进行包名获取与日志输出
        if limit == 0 {
            return Ok(AppInfo {
                total_apps,
                system_apps,
                current_package,
                current_activity,
                app_list,
            });
        }
        
        // 根据应用类型获取包名列表
        let packages_result = match app_type {
            "third_party" => AdbCommand::get_third_party_packages(device_id),
            "system" => AdbCommand::get_system_packages(device_id),
            "all" => {
                // 获取所有应用包名
                let third_party_result = AdbCommand::get_third_party_packages(device_id);
                let system_result = AdbCommand::get_system_packages(device_id);
                
                match (third_party_result, system_result) {
                    (AdbResult { success: true, data: Some(mut third_party), .. }, 
                     AdbResult { success: true, data: Some(system), .. }) => {
                        third_party.extend(system);
                        AdbResult { success: true, data: Some(third_party), error: None }
                    }
                    (AdbResult { success: true, data: Some(third_party), .. }, _) => {
                        AdbResult { success: true, data: Some(third_party), error: None }
                    }
                    (_, AdbResult { success: true, data: Some(system), .. }) => {
                        AdbResult { success: true, data: Some(system), error: None }
                    }
                    _ => AdbResult { success: false, data: None, error: Some("获取应用包名失败".to_string()) }
                }
            }
            _ => return Err(format!("不支持的应用类型: {}", app_type))
        };
        
        if packages_result.success {
            if let Some(mut packages) = packages_result.data {
                println!("[DEBUG] 包名获取完成: 类型={}, 数量={}", app_type, packages.len());
                
                // 优先显示桌面应用和用户应用：获取所有应用的 isLauncher 和 isSystem 信息并排序
                // 可根据需要进行排序（不再输出冗长日志）
                // 并发限流：避免对设备/服务造成过载
                let concurrent_limit_sort = 16usize; // 可根据设备性能调整
                let semaphore_sort = Arc::new(Semaphore::new(concurrent_limit_sort));
                let mut tasks_sort = FuturesUnordered::new();
                for package in packages.iter().cloned() {
                    let sem = semaphore_sort.clone();
                    let svc = service_api_manager; // 借用引用即可
                    let dev_id = device_id.to_string();
                    tasks_sort.push(async move {
                        let _permit = sem.acquire().await.unwrap();
                        let is_launcher_endpoint = format!("api/apps/isLauncher?package={}", package);
                        let is_system_endpoint = format!("api/apps/isSystem?package={}", package);
                        let (is_launcher_result, is_system_result) = tokio::join!(
                            svc.get_request(&dev_id, &is_launcher_endpoint),
                            svc.get_request(&dev_id, &is_system_endpoint),
                        );
                        let is_launcher = if let Ok(response) = is_launcher_result {
                            if let Ok(api_response) = serde_json::from_str::<ApiResponse<String>>(&response) {
                                api_response.data.unwrap_or_else(|| "false".to_string()) == "true"
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        let is_system = if let Ok(response) = is_system_result {
                            if let Ok(api_response) = serde_json::from_str::<ApiResponse<String>>(&response) {
                                api_response.data.unwrap_or_else(|| "false".to_string()) == "true"
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        (package, is_launcher, is_system)
                    });
                }
                let mut app_status: Vec<(String, bool, bool)> = Vec::with_capacity(packages.len());
                while let Some(item) = tasks_sort.next().await {
                    app_status.push(item);
                }
                
                // 排序优先级：
                // 1. 有桌面图标的用户应用（最优先）
                // 2. 有桌面图标的系统应用
                // 3. 无桌面图标的用户应用
                // 4. 无桌面图标的系统应用（最后）
                app_status.sort_by(|a, b| {
                    let (_, a_launcher, a_system) = a;
                    let (_, b_launcher, b_system) = b;
                    
                    // 计算优先级分数（分数越高越靠前）
                    let score_a = if *a_launcher { 2 } else { 0 } + if !*a_system { 1 } else { 0 };
                    let score_b = if *b_launcher { 2 } else { 0 } + if !*b_system { 1 } else { 0 };
                    
                    score_b.cmp(&score_a) // 降序排序
                });
                
                // 更新 packages 为排序后的列表
                packages = app_status.iter().map(|(pkg, _, _)| pkg.clone()).collect();
                
                // 排序完成后不再打印详细统计日志
                
                // 计算实际加载范围
                let start = offset;
                let end = (offset + limit).min(packages.len());
                
                if start >= packages.len() {
                    println!("[DEBUG] offset ({}) 超出范围，无应用可加载", start);
                    // 返回空列表
                } else {
                    println!("[DEBUG] 将加载第 {} 到第 {} 个应用（共 {} 个）", start + 1, end, end - start);
                    let total_count = packages.len();
                    let concurrent_limit_details = 16usize; // 详情阶段并发上限
                    let semaphore_details = Arc::new(Semaphore::new(concurrent_limit_details));
                    let mut tasks_details = FuturesUnordered::new();
                    let current_counter = Arc::new(AtomicUsize::new(0));
                    for (idx, package) in packages.iter().enumerate().skip(start).take(end - start) {
                        let sem = semaphore_details.clone();
                        let svc = service_api_manager;
                        let dev_id = device_id.to_string();
                        let pkg = package.clone();
                        let handle_clone = app_handle.clone();
                        let counter = current_counter.clone();
                        tasks_details.push(async move {
                            let _permit = sem.acquire().await.unwrap();
                            // 构建端点
                            let name_endpoint = format!("api/apps/name?package={}", pkg);
                            let launch_endpoint = format!("api/apps/launcherActivity?package={}", pkg);
                            let version_endpoint = format!("api/apps/version?package={}", pkg);
                            let icon_endpoint = format!("api/apps/icon?package={}", pkg);
                            let is_system_endpoint = format!("api/apps/isSystem?package={}", pkg);
                            // 并行请求
                            let (name_result, launch_result, version_result, icon_result, is_system_result) = tokio::join!(
                                svc.get_request(&dev_id, &name_endpoint),
                                svc.get_request(&dev_id, &launch_endpoint),
                                svc.get_request(&dev_id, &version_endpoint),
                                svc.get_request(&dev_id, &icon_endpoint),
                                svc.get_request(&dev_id, &is_system_endpoint),
                            );
                            // 解析
                            let name = if let Ok(response) = name_result {
                                if let Ok(api_response) = serde_json::from_str::<ApiResponse<String>>(&response) {
                                    api_response.data.unwrap_or_else(|| pkg.clone())
                                } else { pkg.clone() }
                            } else { pkg.clone() };
                            let launch_activity = if let Ok(response) = launch_result {
                                if let Ok(api_response) = serde_json::from_str::<ApiResponse<String>>(&response) {
                                    api_response.data.unwrap_or_else(|| "未知".to_string())
                                } else { "未知".to_string() }
                            } else { "未知".to_string() };
                            let version = if let Ok(response) = version_result {
                                if let Ok(api_response) = serde_json::from_str::<ApiResponse<String>>(&response) {
                                    api_response.data.unwrap_or_else(|| "未知".to_string())
                                } else { "未知".to_string() }
                            } else { "未知".to_string() };
                            let icon = if let Ok(response) = icon_result {
                                if let Ok(api_response) = serde_json::from_str::<ApiResponse<String>>(&response) {
                                    api_response.data.unwrap_or_else(|| String::new())
                                } else { String::new() }
                            } else { String::new() };
                            let is_system = if let Ok(response) = is_system_result {
                                if let Ok(api_response) = serde_json::from_str::<ApiResponse<String>>(&response) {
                                    api_response.data.unwrap_or_else(|| "false".to_string()) == "true"
                                } else { false }
                            } else { false };
                            // 进度更新（基于已完成数量）
                            let finished = counter.fetch_add(1, Ordering::SeqCst) + 1;
                            if let Some(ref handle) = handle_clone {
                                let progress = (finished as f64 / total_count as f64 * 100.0).min(100.0);
                                let _ = handle.emit_all("app-loading-progress", serde_json::json!({
                                    "current": finished,
                                    "total": total_count,
                                    "progress": progress,
                                    "package": pkg
                                }));
                            }
                            println!("[DEBUG] 应用加载完成: {} ({}) - {}", name, pkg, if is_system { "系统" } else { "第三方" });
                            (idx, AppDetailInfo { name, package: pkg, launch_activity, is_system, icon, version })
                        });
                    }
                    let mut ordered: Vec<(usize, AppDetailInfo)> = Vec::new();
                    while let Some(item) = tasks_details.next().await {
                        ordered.push(item);
                    }
                    // 恢复按索引顺序
                    ordered.sort_by_key(|(i, _)| *i);
                    for (_, info) in ordered {
                        app_list.push(info);
                    }
                    println!("[DEBUG] 最终加载了 {} 个应用到列表", app_list.len());
                }
            }
        } else {
            return Err(packages_result.error.unwrap_or_else(|| "获取应用包名失败".to_string()));
        }
        
        Ok(AppInfo {
            total_apps,
            system_apps,
            current_package,
            current_activity,
            app_list,
        })
    }
}
