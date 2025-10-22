# T-DevTool

<div align="center">

<img src="src/assets/icon.png" alt="T-DevTool Logo" width="91" height="91">

**现代化的Android设备信息管理工具**

[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows-blue.svg)](https://github.com/yourusername/T-DevTool)
[![Vue](https://img.shields.io/badge/Vue-3.x-4FC08D.svg)](https://vuejs.org/)
[![Tauri](https://img.shields.io/badge/Tauri-1.x-FFC131.svg)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-1.x-000000.svg)](https://rust-lang.org/)

[🚀 快速开始](#-快速开始) • [✨ 功能特性](#-功能特性) • [🛠️ 技术栈](#️-技术栈) • [📖 使用指南](#-使用指南) • [🤝 贡献](#-贡献)

</div>

---

## ✨ 功能特性

### 🔧 设备管理
- **多设备支持** - 同时管理多台Android设备
- **设备信息** - 硬件规格、系统版本、应用列表
- **UI布局分析** - 获取设备当前界面布局结构
- **元素定位** - 精确定位界面元素坐标和属性

### 🎨 现代化界面
- **响应式设计** - 适配不同屏幕尺寸
- **深色模式** - 支持明暗主题切换
- **流畅动画** - 现代化的交互动效
- **直观操作** - 简洁易用的用户界面

### ⚡ 高性能
- **原生性能** - 基于Tauri框架，接近原生应用性能
- **内存优化** - 高效的资源管理和内存使用
- **快速启动** - 秒级应用启动时间

## 🛠️ 技术栈

### 前端
- **Vue 3** - 渐进式JavaScript框架
- **PrimeVue** - 企业级UI组件库
- **Pinia** - Vue状态管理
- **Vue Router** - 官方路由管理器

### 后端
- **Rust** - 系统级编程语言
- **Tauri** - 跨平台桌面应用框架
- **ADB** - Android调试桥接

### 开发工具
- **Vite** - 快速构建工具
- **ESLint** - 代码质量检查
- **Prettier** - 代码格式化

## 🚀 快速开始

### 环境要求

- **Node.js** >= 16.0.0
- **Rust** >= 1.70.0
- **ADB** (Android Debug Bridge)
- **Android设备** (启用USB调试)

### 安装步骤

1. **克隆项目（Windows）**
   ```bash
   git clone https://github.com/ataoyan/T-DevTool.git
   cd T-DevTool
   ```

2. **安装依赖**
   ```bash
   npm install
   ```

3. **启动开发服务器**
   ```bash
   npm run tauri:dev
   ```

4. **构建生产版本**
   ```bash
   npm run tauri:build
   ```

### 首次使用

1. 连接Android设备并启用USB调试
2. 启动T-DevTool应用
3. 应用将自动检测连接的设备
4. 点击设备卡片查看详细信息

## 📖 使用指南

### 设备连接
- 确保设备已启用**开发者选项**和**USB调试**
- 使用USB线连接设备到电脑
- 首次连接时需要在设备上授权调试权限

### 功能操作
- **刷新设备** - 点击刷新按钮重新扫描设备
- **查看详情** - 点击设备卡片右下角的详情按钮进入详情页面
- **主题切换** - 使用右上角主题切换按钮

### 故障排除
- **设备未检测到** - 检查ADB连接状态

## 📱 界面预览

<div align="center">

![设备列表](docs/screenshots/device_list.png)
*设备列表界面*

![深色模式](docs/screenshots/device_list_black.png)
*深色模式界面*

![设备详情](docs/screenshots/device_detail.png)
*设备详情界面*

![设备UI](docs/screenshots/device_ui.png)
*设备UI界面*

</div>

## 🤝 贡献

欢迎所有形式的贡献！

### 贡献方式
- 🐛 **报告Bug** - 在Issues中提交问题
- 💡 **功能建议** - 提出新功能想法
- 🔧 **代码贡献** - 提交Pull Request
- 📖 **文档改进** - 完善项目文档

### 开发流程
1. Fork项目
2. 创建功能分支
3. 提交更改
4. 推送到分支
5. 创建Pull Request

## 📄 许可证

本项目基于 [MIT许可证](LICENSE) 开源。

## 🙏 致谢

感谢以下开源项目的支持：
- [Vue.js](https://vuejs.org/) - 渐进式JavaScript框架
- [Tauri](https://tauri.app/) - 跨平台桌面应用框架
- [PrimeVue](https://primevue.org/) - Vue UI组件库
- [Rust](https://rust-lang.org/) - 系统编程语言

---

<div align="center">

**⭐ 如果这个项目对您有帮助，请给一个Star！**

</div>
