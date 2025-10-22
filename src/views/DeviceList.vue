<template>
  <div class="device-list-container">
    <!-- 页面标题和控制栏 -->
    <div class="page-header">
      <div class="header-left">
        <h2 class="page-title">设备管理</h2>
        <p class="page-subtitle">管理已连接的Android设备</p>
      </div>
      <div class="header-controls">
        <Button 
          icon="pi pi-refresh" 
          label="刷新设备" 
          @click="refreshDevices"
          :loading="deviceStore.loading"
          severity="primary"
        />
      </div>
    </div>

    <!-- 设备网格 -->
    <div v-if="deviceStore.hasDevices" class="devices-grid">
      <DeviceCard 
        v-for="device in deviceStore.devices" 
        :key="device.id"
        :device="device"
        @select="selectDevice"
      />
    </div>

    <!-- 空状态 -->
    <div v-else-if="!deviceStore.loading" class="empty-state">
      <div class="empty-content">
        <i class="pi pi-exclamation-triangle empty-warning-icon"></i>
        <h3>未检测到设备</h3>
        <p>请确保Android设备已通过USB连接并启用USB调试模式</p>
        <Button 
          icon="pi pi-refresh" 
          label="重新检测" 
          @click="refreshDevices"
          severity="primary"
        />
      </div>
    </div>

    <!-- 加载状态 -->
    <div v-else class="loading-state">
      <ProgressSpinner />
      <p>正在检测设备...</p>
    </div>

    <!-- 版本信息 -->
    <div class="version-info">
      <span 
        class="version-text"
        @click="openWebsite"
        v-tooltip.top="'查看源代码'"
      >
        ATao v{{ appVersion }} - qiatao0305@163.com
      </span>
    </div>

    <!-- 错误提示 -->
    <Toast />
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useDeviceStore } from '../stores/deviceStore'
import { useConfirm } from 'primevue/useconfirm'
import { useToast } from 'primevue/usetoast'
import DeviceCard from '../components/DeviceCard.vue'
import Button from 'primevue/button'
import Checkbox from 'primevue/checkbox'
import InputNumber from 'primevue/inputnumber'
import ProgressSpinner from 'primevue/progressspinner'
import { invoke } from '@tauri-apps/api/tauri'

const router = useRouter()
const deviceStore = useDeviceStore()
const confirm = useConfirm()
const toast = useToast()

// 版本号
const appVersion = ref('0.1.0')

// 读取应用版本号
const loadAppVersion = async () => {
  try {
    const configPath = await invoke('get_config_path')
    const configContent = await invoke('read_file', { path: configPath })
    const config = JSON.parse(configContent)
    appVersion.value = config.package?.version || '0.1.0'
  } catch (error) {
    console.warn('无法读取版本号，使用默认值:', error)
    appVersion.value = '0.1.0'
  }
}

// 打开官网
const openWebsite = () => {
  window.open('https://tdevinfo.atao.com', '_blank')
}

// 本地的端口转发检查函数（临时解决方案）
const setupPortForwardSilently = async (deviceId) => {
  console.log('本地端口转发检查，设备ID:', deviceId)
  
  if (!deviceId) {
    console.error('设备ID不存在，无法设置端口转发')
    return null
  }
  
  try {
    // 检查是否已有端口转发
    console.log('检查现有端口转发，设备ID:', deviceId)
    const existingPort = await invoke('get_existing_forward_port', {
      deviceId: deviceId
    })
    
    console.log('端口转发信息:', existingPort)
    
    if (existingPort) {
      console.log('已存在端口转发:', existingPort)
      return existingPort
    }
    
    // 没有端口转发，自动设置一个随机端口
    console.log('没有端口转发，自动设置随机端口')
    
    try {
      const port = await invoke('setup_port_forward', {
        deviceId: deviceId
      })
      
      console.log('端口转发设置成功:', port)
      return port
    } catch (error) {
      console.error('端口转发设置失败:', error)
      // 静默失败，不显示toast
      return null
    }
    
  } catch (error) {
    console.error('端口转发检查失败:', error)
    // 静默失败，不显示toast
    return null
  }
}

const autoRefresh = computed({
  get: () => deviceStore.autoRefresh,
  set: (value) => deviceStore.setAutoRefresh(value)
})

const refreshInterval = computed({
  get: () => deviceStore.refreshInterval,
  set: (value) => deviceStore.setRefreshInterval(value)
})

const selectDevice = (device) => {
  console.log('选择设备:', device)
  // 保存当前选中设备到store
  deviceStore.selectDevice(device)
  // 直接跳转到详情页
  router.push(`/device/${device.id}`)
}

const refreshDevices = async () => {
  try {
    console.log('开始加载设备数据...')
    await deviceStore.loadDevices()
    console.log('设备数据加载完成:', deviceStore.devices)
    console.log('设备数量:', deviceStore.devices.length)
    
    // 为每个设备检查端口转发（无感操作）
    if (deviceStore.devices.length > 0) {
      console.log('开始为每个设备检查端口转发...')
      for (const device of deviceStore.devices) {
        console.log(`正在检查设备 ${device.name} (${device.id}) 的端口转发...`)
        try {
          const portResult = await setupPortForwardSilently(device.id)
          console.log(`设备 ${device.name} 端口转发检查完成，结果:`, portResult)
        } catch (error) {
          console.error(`设备 ${device.name} 端口转发设置失败:`, error)
        }
      }
      console.log('所有设备的端口转发检查完成')
    } else {
      console.log('没有设备，跳过端口转发检查')
    }
    
    if (deviceStore.devices.length === 0) {
      console.warn('警告: 设备列表为空')
      toast.add({
        severity: 'warn',
        summary: '未检测到设备',
        detail: '请检查设备连接',
        life: 3000
      })
    } else {
      toast.add({
        severity: 'success',
        summary: `刷新成功`,
        detail: `已更新 ${deviceStore.devices.length} 台设备信息`,
        life: 3000
      })
    }
  } catch (error) {
    console.error('加载设备数据失败:', error)
    toast.add({
      severity: 'error',
      summary: '刷新失败',
      detail: error.message,
      life: 5000
    })
  }
}

const takeScreenshot = async (device) => {
  confirm.require({
    message: `确定要对设备 <strong>${device.name}</strong> 进行截图吗？`,
    header: '确认截图',
    icon: 'pi pi-camera',
    acceptLabel: '确认截图',
    rejectLabel: '取消',
    accept: async () => {
      try {
        await deviceStore.takeScreenshot(device.id)
        toast.add({
          severity: 'success',
          summary: '截图成功',
          detail: `设备 ${device.name} 的截图已保存`,
          life: 3000
        })
        router.push(`/screenshot/${device.id}`)
      } catch (error) {
        toast.add({
          severity: 'error',
          summary: '截图失败',
          detail: error.message,
          life: 5000
        })
      }
    },
    reject: () => {
      toast.add({
        severity: 'info',
        summary: '操作取消',
        detail: '截图操作已取消',
        life: 2000
      })
    }
  })
}

// 移除自动刷新，用户需要手动点击刷新按钮
onMounted(() => {
  console.log('DeviceList 组件已挂载')
  console.log('DeviceList组件已渲染')
  
  // 读取版本号
  loadAppVersion()
})
</script>

<style scoped>
.device-list-container {
  /* max-width: 1400px; */
  margin: 0 auto;
  padding: 1.5rem;
  animation: fadeInUp 0.4s cubic-bezier(0.4, 0, 0.2, 1);
  height: 100%;
  width: 100%;
  min-height: calc(100vh - 200px);
  overflow-y: auto;
  overflow-x: hidden;
  position: relative;
  padding-bottom: 20px;
}

.page-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  margin-bottom: 2rem;
  padding: 0 0.5rem;
}

.header-left h2 {
  margin: 0 1rem 0.5rem 0;
  color: #0f172a;
  font-size: 1.75rem;
  font-weight: 700;
  background: var(--theme-gradient-primary);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

.header-left p {
  margin: 0.25rem 0 0 0;
  color: #64748b;
  font-size: 1rem;
  font-weight: 400;
  line-height: 1.5;
}

.header-controls {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.auto-refresh-control {
  display: flex;
  align-items: center;
  background: rgba(255, 255, 255, 0.9);
  backdrop-filter: blur(10px);
  padding: 0.625rem 1rem;
  border-radius: 8px;
  border: 1px solid rgba(226, 232, 240, 1);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.05);
}

.devices-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, 320px);
  gap: 1.5rem;
  justify-content: center;
}

.card-header {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 1rem 1rem 0.75rem;
}

.card-header i {
  color: var(--theme-primary);
  background: var(--theme-primary-alpha-8);
  padding: 0.5rem;
  border-radius: 6px;
  font-size: 1.1rem;
}

.device-info {
  flex: 1;
}

.device-name {
  margin: 0;
  font-size: 1rem;
  font-weight: 600;
  color: #0f172a;
  line-height: 1.3;
}

.device-id {
  font-size: 0.7rem;
  color: #64748b;
  font-family: 'Cascadia Code', Monaco, monospace;
  margin-top: 0.1rem;
}


.charging-icon {
  color: #f59e0b !important;
  animation: pulse 2s infinite;
}

.device-id-info {
  font-family: 'Cascadia Code', Monaco, monospace;
  font-size: 0.75rem;
  background: var(--theme-primary-alpha-4);
  padding: 0.25rem 0.5rem;
  border-radius: 4px;
  color: var(--theme-primary);
  border: 1px solid var(--theme-primary-alpha-10);
}


.empty-state {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 500px;
  animation: fadeIn 0.8s ease;
}

.empty-content {
  text-align: center;
  color: #86868b;
  max-width: 400px;
}

.empty-warning-icon {
  font-size: 3rem;
  color: #f59e0b;
  margin-bottom: 1rem;
  display: block;
}

.empty-content h3 {
  margin: 0 0 0.5rem 0;
  color: #1d1d1f;
  font-size: 1.3rem;
  font-weight: 600;
}

.empty-content p {
  line-height: 1.6;
  margin-bottom: 1.5rem;
}

.loading-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  min-height: 500px;
  gap: 1.5rem;
  color: #86868b;
}

.loading-state :deep(.p-progress-spinner) {
  width: 48px !important;
  height: 48px !important;
}

/* 动画定义 */
@keyframes fadeInUp {
  from {
    opacity: 0;
    transform: translateY(30px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

@keyframes fadeIn {
  from {
    opacity: 0;
  }
  to {
    opacity: 1;
  }
}

@keyframes pulse {
  0%, 100% {
    opacity: 1;
  }
  50% {
    opacity: 0.5;
  }
}

/* 卡片进入动画 */
/* 动画效果 */
@keyframes cardSlideIn {
  from {
    opacity: 0;
    transform: translateY(20px) scale(0.95);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

@media (max-width: 768px) {
  .page-header {
    flex-direction: column;
    gap: 1.5rem;
    text-align: center;
  }
  
  .devices-grid {
    grid-template-columns: 1fr;
    gap: 1.5rem;
  }
  
  .header-controls {
    flex-direction: column;
    align-items: stretch;
    gap: 1rem;
  }
  
  .auto-refresh-control {
    justify-content: center;
  }
  
  .device-card:hover {
    transform: translateY(-4px) scale(1.01);
  }
}

/* 深色模式样式 */
.dark-theme .device-list-container {
  background-color: transparent;
}

.dark-theme .page-header h2 {
  background: var(--theme-gradient-primary);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

.dark-theme .page-header p {
  color: #94a3b8;
}

.dark-theme .card-header i {
  color: #60a5fa;
  background: rgba(37, 99, 235, 0.1);
}

.dark-theme .device-name {
  color: #ffffff !important;
}

.dark-theme .device-id {
  color: #e2e8f0 !important;
}


.dark-theme .device-id-info {
  background: rgba(37, 99, 235, 0.1);
  color: #60a5fa;
  border: 1px solid rgba(37, 99, 235, 0.2);
}

.dark-theme .empty-content {
  color: #94a3b8;
}

.dark-theme .empty-warning-icon {
  color: #fbbf24;
}

.dark-theme .empty-content h3 {
  color: #f8fafc;
}

.dark-theme .loading-state {
  color: #94a3b8;
}

/* 深色模式下的按钮样式 */
.dark-theme .header-controls .p-button,
.dark-theme .empty-content .p-button {
  background: var(--theme-primary) !important;
  border: none !important;
  color: #ffffff !important;
}

.dark-theme .header-controls .p-button:hover,
.dark-theme .empty-content .p-button:hover {
  background: var(--theme-primary-dark) !important;
  color: #ffffff !important;
  box-shadow: 0 4px 12px var(--theme-primary-alpha-40) !important;
}

/* 深色模式下的确认对话框 */
.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog) {
  background: #1e293b !important;
  border: 1px solid #334155 !important;
  border-radius: 16px !important;
  box-shadow: 0 10px 25px rgba(0, 0, 0, 0.3) !important;
}

.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-header) {
  background: #1e293b !important;
  border-bottom: 1px solid #334155 !important;
  padding: 1rem 1.5rem !important;
}

.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-content) {
  background: #1e293b !important;
  padding: 1.5rem !important;
  color: #cbd5e1 !important;
}

.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-footer) {
  background: #1e293b !important;
  border-top: 1px solid #334155 !important;
  padding: 1rem 1.5rem !important;
}

.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-title) {
  color: #f8fafc !important;
  font-weight: 600 !important;
}

.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-confirm-dialog-message) {
  color: #cbd5e1 !important;
  line-height: 1.5 !important;
}

.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button) {
  border-radius: 6px !important;
  font-weight: 500 !important;
}



.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button.p-confirm-dialog-reject) {
  background: #334155 !important;
  border-color: #475569 !important;
  color: #cbd5e1 !important;
}

.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button.p-confirm-dialog-reject:hover) {
  background: #475569 !important;
  border-color: #64748b !important;
}

/* 版本信息样式 */
.version-info {
  position: fixed;
  bottom: 20px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 1000;
}

.version-text {
  font-size: 12px;
  color: #6b7280;
  cursor: pointer;
  transition: color 0.3s ease;
  user-select: none;
}

.version-text:hover {
  color: #374151;
}

/* 深色模式下的版本信息 */
.dark-theme .version-text {
  color: #94a3b8;
}

.dark-theme .version-text:hover {
  color: #cbd5e1;
}

/* 深色模式下的Toast通知 */
.dark-theme :deep(.p-toast) {
  background: #1e293b !important;
  border: 1px solid #334155 !important;
  color: #cbd5e1 !important;
}

.dark-theme :deep(.p-toast .p-toast-message) {
  background: #1e293b !important;
  border: 1px solid #334155 !important;
  color: #cbd5e1 !important;
}

.dark-theme :deep(.p-toast .p-toast-message-text) {
  color: #cbd5e1 !important;
}

.dark-theme :deep(.p-toast .p-toast-message-summary) {
  color: #f8fafc !important;
  font-weight: 600 !important;
}

.dark-theme :deep(.p-toast .p-toast-message-detail) {
  color: #cbd5e1 !important;
}

.dark-theme :deep(.p-toast .p-toast-icon-close) {
  color: #94a3b8 !important;
}

.dark-theme :deep(.p-toast .p-toast-icon-close:hover) {
  color: #cbd5e1 !important;
}
</style>