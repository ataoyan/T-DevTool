
<template>
  <div class="app-container">
    <!-- 顶部导航栏（集成自定义标题栏） -->
    <div class="titlebar" data-tauri-drag-region></div>
    <header class="header">
      <div class="drag-region" data-tauri-drag-region></div>
      <div class="header-content">
        <!-- 左侧应用信息 -->
        <div class="header-left">
          <div class="logo-section">
            <img :src="logoIcon" alt="App Logo" class="app-logo" />
            <h1 class="app-title">T-DevTool</h1>
          </div>
        </div>

        <!-- 右侧控制按钮 -->
        <div class="header-right">
          <div class="window-controls">
            <button 
              class="control-btn device-list-btn"
              @click="$router.push('/')"
              v-tooltip="'返回主页'"
            >
              <i class="pi pi-home"></i>
            </button>
            <button 
              class="control-btn theme-toggle-btn" 
              @click="toggleTheme" 
              @mousedown.stop
              v-tooltip="isDarkMode ? '切换到浅色模式' : '切换到深色模式'"
            >
              <i class="pi" :class="isDarkMode ? 'pi-sun' : 'pi-moon'"></i>
            </button>
            <button 
              class="control-btn minimize-btn" 
              @click="fixedMinimizeWindow" 
              @mousedown.stop
              v-tooltip="'最小化窗口'"
            >
              <i class="pi pi-minus"></i>
            </button>
            <button 
              class="control-btn maximize-btn" 
              @click="fixedToggleMaximizeWindow" 
              @mousedown.stop
              v-tooltip="isMaximized ? '还原窗口' : '最大化窗口'"
            >
              <i class="pi" :class="isMaximized ? 'pi-window-minimize' : 'pi-window-maximize'"></i>
            </button>
            <button 
              class="control-btn close-btn" 
              @click="fixedCloseWindow" 
              @mousedown.stop
              v-tooltip="'关闭应用'"
            >
              <i class="pi pi-times"></i>
            </button>
          </div>
        </div>
      </div>
    </header>

    <!-- 主要内容区域 -->
    <main class="main-content">
      <RouterView v-slot="{ Component }">
        <Transition name="fade" mode="out-in">
          <KeepAlive>
            <component :is="Component" :key="$route.path" />
          </KeepAlive>
        </Transition>
      </RouterView>
    </main>



    <!-- 全局Toast -->
    <ToastWithProgress />
  </div>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { useRoute } from 'vue-router'
import { useDeviceStore } from './stores/deviceStore'
import { appWindow } from '@tauri-apps/api/window'
import Button from 'primevue/button'
import ProgressSpinner from 'primevue/progressspinner'
import ToastWithProgress from './components/ToastWithProgress.vue'

const isMaximized = ref(false)
const isDragging = ref(false)
const deviceStore = useDeviceStore()

// 主题切换相关
const isDarkMode = ref(false)

// 动态logo图标
const logoIcon = computed(() => {
  const iconPath = isDarkMode.value ? new URL('/src/assets/icon_dark.png', import.meta.url).href : new URL('/src/assets/icon.png', import.meta.url).href
  console.log('Logo更新:', isDarkMode.value ? '深色模式' : '浅色模式', iconPath)
  return iconPath
})

// 主题切换函数
const toggleTheme = () => {
  isDarkMode.value = !isDarkMode.value
  applyTheme()
  // 保存主题偏好到本地存储
  localStorage.setItem('theme', isDarkMode.value ? 'dark' : 'light')
}

// 应用主题
const applyTheme = () => {
  const root = document.documentElement
  if (isDarkMode.value) {
    root.classList.add('dark-theme')
  } else {
    root.classList.remove('dark-theme')
  }
}

// 初始化主题
const initTheme = () => {
  const savedTheme = localStorage.getItem('theme')
  if (savedTheme === 'dark') {
    isDarkMode.value = true
  } else {
    isDarkMode.value = false
  }
  applyTheme()
}

// 拖拽状态管理
onMounted(() => {
  // 初始化主题
  initTheme()
  
  // 阻止全局右键菜单，但允许有自定义右键菜单的元素
  document.addEventListener('contextmenu', (e) => {
    // 检查是否有自定义右键菜单处理
    const hasCustomContextMenu = e.target.closest('[data-context-menu]') || 
                                e.target.closest('.ui-tree-node')
    
    if (!hasCustomContextMenu) {
      e.preventDefault()
    }
  })
  
  const titlebar = document.querySelector('.titlebar')
  
  titlebar.addEventListener('mousedown', () => {
    isDragging.value = true
    titlebar.setAttribute('data-dragging', '')
  })
  
  const handleMouseUp = () => {
    isDragging.value = false
    titlebar.removeAttribute('data-dragging')
  }
  
  document.addEventListener('mouseup', handleMouseUp)
  document.addEventListener('mouseleave', handleMouseUp)
  
  onUnmounted(() => {
    document.removeEventListener('mouseup', handleMouseUp)
    document.removeEventListener('mouseleave', handleMouseUp)
  })
})

const hasConnectedDevices = computed(() => deviceStore.hasDevices)
const deviceStatusText = computed(() => 
  hasConnectedDevices.value 
    ? `${deviceStore.devices.length} 台设备已连接` 
    : '未检测到设备'
)

// 检查窗口状态
const checkWindowState = async () => {
  isMaximized.value = await appWindow.isMaximized()
}




// 修复窗口控制功能
const fixedMinimizeWindow = async () => {
  try {
    console.log('最小化窗口...')
    await appWindow.minimize()
    console.log('窗口最小化成功')
  } catch (error) {
    console.error('最小化窗口失败:', error)
  }
}

const fixedToggleMaximizeWindow = async () => {
  try {
    console.log('切换窗口状态...')
    const isMax = await appWindow.isMaximized()
    console.log('当前最大化状态:', isMax)
    
    if (isMax) {
      await appWindow.unmaximize()
      console.log('窗口还原成功')
    } else {
      await appWindow.maximize()
      console.log('窗口最大化成功')
    }
    await checkWindowState()
  } catch (error) {
    console.error('切换窗口状态失败:', error)
  }
}

const fixedCloseWindow = async () => {
  try {
    console.log('关闭窗口...')
    await appWindow.close()
  } catch (error) {
    console.error('关闭窗口失败:', error)
  }
}

// 初始化窗口状态
onMounted(async () => {
  await checkWindowState()
  
  // 新的Tauri v1+事件监听方式
  const unlistenResize = appWindow.listen('tauri://resize', ({ payload: maximized }) => {
    isMaximized.value = maximized
    console.log('窗口状态变化:', maximized ? '最大化' : '还原')
  })
  
  onUnmounted(() => {
    unlistenResize?.()
  })
})

// 监听最大化状态变化
watch(isMaximized, (newValue) => {
  console.log('窗口最大化状态变更为:', newValue)
})


</script>

<style>
/* 全局样式，设置最外层HTML和body为透明 */
html, body {
  background: transparent !important;
  margin: 0;
  padding: 0;
  /* height: 100%; */
  overflow: hidden;
  box-shadow: none !important;
  border-radius: 12px !important;
}

/* 移除默认边框和阴影 */
:root {
  --app-shadow: none !important;
}

/* 确保所有容器都有圆角 */
#app {
  border-radius: 12px !important;
  overflow: hidden;
}

.app-container {
  /* min-height: 100vh; */
  display: flex;
  flex-direction: column;
  background: linear-gradient(135deg, #f8f9fa 0%, #e9ecef 100%);
  font-family: 'Segoe UI', Roboto, sans-serif;
  border-radius: 12px !important;
  overflow: hidden;
  box-shadow: none;
  margin: 0;
  position: relative;
  border: 1px solid rgba(203, 213, 225, 0.8);
  box-shadow: 0 0 0 1px rgba(148, 163, 184, 0.1);
  box-sizing: border-box;
}

/* 确保主窗口始终保持圆角 */
#app {
  border-radius: 12px;
  overflow: hidden;
}

/* 修复底部圆角 */
.main-content {
  border-bottom-left-radius: 12px;
  border-bottom-right-radius: 12px;
}

/* 固定在设备列表和状态指示器中间的标题栏 */
.titlebar {
  position: absolute;
  height: 64px;
  top: 0;
  left: 355px;
  right: 210px;
  z-index: 9999;
  transition: all 0.3s ease;
  /* background-color: #10b981; */
}

.drag-region {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  z-index: -1;
}

[data-tauri-drag-region] {
  cursor: default;
  -webkit-app-region: drag;
  app-region: drag;
  transition: all 0.3s ease;
}

/* 更精致的拖拽区域提示效果 - 仅应用于标题栏 */
.titlebar[data-tauri-drag-region] {
  /* background-color: #10b981; */
  position: absolute;
  height: 64px; /* 增加高度以包含提示效果 */
  /* width: 100%; */
  top: 0;
  left: 10px;
  right: 210px;
  z-index: 9999;
}

/* 简洁的拖拽提示效果 */
.titlebar[data-tauri-drag-region]:hover {
  /* background: rgba(37, 99, 235, 0.03); */
  transition: background 0.2s ease;
}

/* 拖拽提示基础样式 */
.titlebar[data-tauri-drag-region]::after {
  /* content: '可拖拽移动'; */
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  font-size: 0.75rem;
  font-weight: 400;
  /* color: rgba(37, 99, 235, 0.7); */
  opacity: 0;
  pointer-events: none;
  white-space: nowrap;
  transition: opacity 0.3s ease;
}

/* 悬停状态 */
.titlebar[data-tauri-drag-region]:hover::after,
.titlebar[data-tauri-drag-region][data-dragging]::after {
  opacity: 1;
}

/* 拖拽状态
.titlebar[data-tauri-drag-region][data-dragging]::after {
  /* content: '拖拽中...'; */
  /* color: rgba(37, 99, 235, 0.9); */
/* } */

/* .titlebar[data-tauri-drag-region]:active {
  /* background: rgba(37, 99, 235, 0.05); */
/* } */

/* 移除光带动画相关代码 */
@keyframes fadeIn {
  to {
    opacity: 1;
  }
}

@keyframes fadeIn {
  to {
    opacity: 1;
  }
}

/* 隐藏滚动条 */
.app-container ::-webkit-scrollbar {
  display: none;
}

.app-container {
  -ms-overflow-style: none;
  scrollbar-width: none;
}

/* 确保主内容区域内的滚动条可见 */
.main-content ::-webkit-scrollbar {
  display: block !important;
}

.header {
  background: rgba(255, 255, 255, 0.98);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border-bottom: 1px solid rgba(226, 232, 240, 1);
  padding: 0.75rem 2rem;
  position: sticky;
  top: 0;
  z-index: 1000;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.05);
  margin-top: 0;
  cursor: default;
  user-select: none;
  border-top-left-radius: 12px;
  border-top-right-radius: 12px;
}

.header-content {
  display: flex;
  justify-content: space-between;
  align-items: center;
  /* max-width: 1400px; */
  margin: 0 auto;
}

.header-left {
  display: flex;
  align-items: center;
  -webkit-app-region: no-drag;
  user-select: none;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 1rem;
  -webkit-app-region: no-drag;
  position: relative;
}

.window-controls {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  position: fixed;
  right: 0;
  top: 50%;
  transform: translateY(-50%);
  padding: 0 1rem;
  z-index: 1001;
  -webkit-app-region: no-drag;
  height: 100%;
  pointer-events: none;
}

.window-controls button {
  pointer-events: auto;
}

.control-btn {
  width: 32px;
  height: 32px;
  border: none;
  background: rgba(255, 255, 255, 0.9);
  border-radius: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  font-size: 0.8rem;
  color: #64748b;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
  backdrop-filter: blur(10px);
  -webkit-backdrop-filter: blur(10px);
  -webkit-app-region: no-drag;
  app-region: no-drag;
  z-index: 1002;
}

.control-btn:hover {
  transform: translateY(-1px);
  box-shadow: 0 2px 6px rgba(0, 0, 0, 0.15);
}

.minimize-btn:hover {
  background: rgba(245, 158, 11, 0.15);
  color: #f59e0b;
}

.maximize-btn:hover {
  background: rgba(16, 185, 129, 0.15);
  color: #10b981;
}

.close-btn:hover {
  background: #ef4444;
  color: white;
  transform: translateY(-1px) scale(1.05);
}

.theme-toggle-btn:hover {
  background: rgba(99, 102, 241, 0.15);
  color: #6366f1;
}

.control-btn i {
  font-size: 1rem;
  font-weight: 600;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
}

.header-content {
  display: flex;
  justify-content: space-between;
  align-items: center;
  width: 100%;
  margin: 0 auto;
}

.logo-section {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.app-logo {
  width: 32px;
  height: 32px;
  object-fit: contain;
  border-radius: 6px;
  transition: transform 0.2s ease;
}

.app-logo:hover {
  transform: scale(1.05);
}

.app-title {
  font-size: 1.4rem;
  font-weight: 600;
  margin: 0;
  background: var(--theme-gradient-primary);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

/* 设备列表按钮悬停效果 */
.device-list-btn:hover {
  background: rgba(96, 166, 72, 0.15);
  color: #60a648;
}



.active-nav {
  background: rgba(37, 99, 235, 0.08) !important;
  border-radius: 8px;
  color: #2563eb !important;
}

.main-content {
  flex: 1;
  margin: 0 auto;
  width: 100%;
  height: calc(100vh - 100px);
  max-height: calc(100vh - 70px);
  -webkit-app-region: no-drag;
  overflow: hidden;
  border-bottom-left-radius: 32px;
  border-bottom-right-radius: 16px;
  position: relative;
  display: flex;
  flex-direction: column;
}

/* 过渡动画 */
.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.4s cubic-bezier(0.4, 0, 0.2, 1);
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}

.slide-enter-active,
.slide-leave-active {
  transition: transform 0.4s cubic-bezier(0.4, 0, 0.2, 1), 
              opacity 0.4s cubic-bezier(0.4, 0, 0.2, 1);
}

.slide-enter-from {
  transform: translateX(-30px);
  opacity: 0;
}

.slide-leave-to {
  transform: translateX(30px);
  opacity: 0;
}

@media (max-width: 768px) {
  .header {
    padding: 0.75rem 1rem;
  }
  
  .header-content {
    flex-direction: row;
    gap: 1rem;
  }
  
  .main-content {
    padding: 1rem 0.5rem;
  }
  
  
  .window-controls {
    position: absolute;
    right: 1rem;
    top: 0.75rem;
  }
}

/* 确保在任何屏幕宽度下窗口控制按钮都在右侧 */
@media (min-width: 769px) {
  .window-controls {
    position: fixed;
    right: 0;
    top: 40;
    height: 50px;
    display: flex;
    align-items: center;
    padding-right: 1rem;
    z-index: 1001;
  }
  
  .header-right {
    position: relative;
    min-width: 200px;
    /* margin-right: 140px; */
  }
}

/* 深色模式样式 */
:root {
  /* 浅色模式颜色变量 */
  --bg-primary: #ffffff;
  --bg-secondary: #f8fafc;
  --bg-tertiary: #f1f5f9;
  --text-primary: #0f172a;
  --text-secondary: #475569;
  --text-tertiary: #64748b;
  --border-primary: #e2e8f0;
  --border-secondary: #cbd5e1;
  --shadow-light: rgba(0, 0, 0, 0.05);
  --shadow-medium: rgba(0, 0, 0, 0.1);
  --shadow-heavy: rgba(0, 0, 0, 0.15);
}

.dark-theme {
  /* 深色模式颜色变量 */
  --bg-primary: #0f172a;
  --bg-secondary: #1e293b;
  --bg-tertiary: #334155;
  --text-primary: #f8fafc;
  --text-secondary: #cbd5e1;
  --text-tertiary: #94a3b8;
  --border-primary: #334155;
  --border-secondary: #475569;
  --shadow-light: rgba(0, 0, 0, 0.3);
  --shadow-medium: rgba(0, 0, 0, 0.4);
  --shadow-heavy: rgba(0, 0, 0, 0.5);
}

/* 深色模式下的应用容器 */
.dark-theme .app-container {
  background: linear-gradient(135deg, #0f172a 0%, #1e293b 50%, #334155 100%);
  border: 1px solid rgba(51, 65, 85, 0.8);
  box-shadow: 0 0 0 1px rgba(51, 65, 85, 0.2);
  box-sizing: border-box;
}

/* 深色模式下的头部 */
.dark-theme .header {
  background: rgba(15, 23, 42, 0.98);
  border-bottom: 1px solid var(--border-primary);
  box-shadow: 0 1px 2px var(--shadow-light);
}

/* 深色模式下的控制按钮 */
.dark-theme .control-btn {
  background: rgba(30, 41, 59, 0.9);
  color: var(--text-secondary);
  box-shadow: 0 1px 3px var(--shadow-medium);
}

.dark-theme .control-btn:hover {
  background: rgba(51, 65, 85, 0.9);
  color: var(--text-primary);
}





/* 深色模式下的主要内容区域 */
.dark-theme .main-content {
  background: transparent;
}


</style>
