<template>
  <div class="device-card-container" @click="toggleFlip">
    <div class="device-card" :class="{ 'flipped': isFlipped }">
      <!-- 正面 -->
      <div class="card-front">
        <!-- 左上角设备名称 -->
        <div class="device-name">{{ displayName }}</div>
        
        <!-- 中间设备截图 -->
        <div class="device-screenshot">
          <!-- 真实截图 -->
          <img 
            v-if="screenshotData && !screenshotLoading && !screenshotError"
            :src="screenshotData" 
            alt="设备截图" 
            class="screenshot-image"
            @error="screenshotError = true"
          />
          
          <!-- 加载状态 -->
          <div v-else-if="screenshotLoading" class="screenshot-loading">
            <div class="loading-spinner"></div>
            <span class="loading-text">获取截图中...</span>
          </div>
          
          <!-- 错误状态或占位符 -->
          <div v-else class="screenshot-placeholder">
            <i class="fas fa-paw screenshot-icon"></i>
            <span class="screenshot-text">{{ screenshotError ? '截图获取失败' : '设备截图' }}</span>
            <button v-if="screenshotError" class="retry-button" @click.stop="loadScreenshot">
              <i class="pi pi-refresh"></i>
              重试
            </button>
          </div>
        </div>
        
        <!-- 左下角品牌和序列号 -->
        <div class="device-info-left">
          <div class="brand-info">
            <i class="pi pi-mobile brand-icon"></i>
            <span class="brand-text">{{ device.brand || 'Unknown' }}</span>
          </div>
          <div class="serial-info">
            <span class="serial-number">{{ device.id }}</span>
          </div>
        </div>
        
        <!-- 右下角详情按钮 -->
        <div class="detail-button" @click.stop="goToDetail">
          <div class="button-texture"></div>
          <i class="pi pi-arrow-right button-icon"></i>
        </div>
      </div>

      <!-- 背面 -->
      <div class="card-back">
        <!-- 背面装饰效果 -->
        <div class="back-decoration">
          <div class="back-pattern"></div>
          <div class="back-overlay"></div>
        </div>
        
        <!-- 设备名称 -->
        <div class="back-device-name">{{ displayName }}</div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, watch } from 'vue'
import { useConfirm } from 'primevue/useconfirm'
import { useToast } from 'primevue/usetoast'
import { useDeviceStore } from '../stores/deviceStore'
import { invoke } from '@tauri-apps/api/tauri'

const props = defineProps({
  device: {
    type: Object,
    required: true
  },
  showActions: {
    type: Boolean,
    default: true
  }
})

const emit = defineEmits(['select', 'screenshot', 'refresh', 'rename'])

const confirm = useConfirm()
const toast = useToast()
const deviceStore = useDeviceStore()

const displayName = computed(() => props.device.name)
const connectionStatus = computed(() => 'connected')

// 翻转状态
const isFlipped = ref(false)

// 截图相关
const screenshotData = ref(null)
const screenshotLoading = ref(false)
const screenshotError = ref(false)

// 翻转卡片
const toggleFlip = () => {
  isFlipped.value = !isFlipped.value
}

// 进入详情页面
const goToDetail = () => {
  emit('select', props.device)
}

// 获取设备截图
const loadScreenshot = async () => {
  if (!props.device?.id) return
  
  screenshotLoading.value = true
  screenshotError.value = false
  
  try {
    // 使用正确的截图接口
    const base64Data = await invoke('screen_cap_base64', {
      deviceId: props.device.id
    })
    screenshotData.value = `data:image/png;base64,${base64Data}`
  } catch (error) {
    console.error('获取截图失败:', error)
    screenshotError.value = true
  } finally {
    screenshotLoading.value = false
  }
}

// 组件挂载时自动获取截图
onMounted(() => {
  loadScreenshot()
})

// 监听设备刷新事件，重新获取截图
watch(() => deviceStore.lastRefreshTime, (newTime, oldTime) => {
  // 当设备刷新时，强制重新获取截图
  if (newTime && newTime !== oldTime) {
    console.log('设备刷新，强制重新获取截图:', props.device.id)
    // 强制刷新截图，即使设备信息没有变化
    forceRefreshScreenshot()
  }
}, { immediate: false })

// 监听设备ID变化，如果设备ID改变也重新获取截图
watch(() => props.device.id, (newId, oldId) => {
  if (newId && newId !== oldId) {
    console.log('设备ID变化，重新获取截图:', newId)
    loadScreenshot()
  }
}, { immediate: false })

// 监听设备对象变化，当设备信息更新时重新获取截图
watch(() => props.device, (newDevice, oldDevice) => {
  if (newDevice && oldDevice && newDevice.id === oldDevice.id) {
    // 检查是否有重要字段变化（比如电池信息更新）
    const hasSignificantChange = 
      newDevice.battery_level !== oldDevice.battery_level ||
      newDevice.battery_status !== oldDevice.battery_status ||
      newDevice.soc_model !== oldDevice.soc_model ||
      newDevice.soc_manufacturer !== oldDevice.soc_manufacturer
    
    if (hasSignificantChange) {
      console.log('设备信息更新，重新获取截图:', newDevice.id)
      loadScreenshot()
    }
  }
}, { deep: true, immediate: false })

// 监听设备列表变化，确保刷新时更新截图
watch(() => deviceStore.devices, (newDevices, oldDevices) => {
  if (newDevices && oldDevices) {
    // 查找当前设备在列表中的位置
    const currentDeviceIndex = newDevices.findIndex(d => d.id === props.device.id)
    if (currentDeviceIndex !== -1) {
      const currentDevice = newDevices[currentDeviceIndex]
      const oldDevice = oldDevices.find(d => d.id === props.device.id)
      
      // 如果设备存在且信息有变化，强制刷新截图
      if (oldDevice && currentDevice) {
        console.log('设备列表更新，检查是否需要刷新截图:', props.device.id)
        // 延迟一点时间确保设备信息完全更新
        setTimeout(() => {
          forceRefreshScreenshot()
        }, 100)
      }
    }
  }
}, { deep: true, immediate: false })

// 强制刷新截图（用于设备刷新时）
const forceRefreshScreenshot = async () => {
  if (!props.device?.id) return
  
  console.log('强制刷新截图:', props.device.id)
  
  // 清除当前截图数据，强制重新加载
  screenshotData.value = null
  screenshotLoading.value = true
  screenshotError.value = false
  
  try {
    // 使用正确的截图接口
    const base64Data = await invoke('screen_cap_base64', {
      deviceId: props.device.id
    })
    screenshotData.value = `data:image/png;base64,${base64Data}`
    console.log('强制刷新截图成功:', props.device.id)
  } catch (error) {
    console.error('强制刷新截图失败:', error)
    screenshotError.value = true
  } finally {
    screenshotLoading.value = false
  }
}

const truncatePackageName = (packageName) => {
  if (packageName.length > 20) {
    return packageName.substring(0, 17) + '...'
  }
  return packageName
}

const renameDevice = () => {
  emit('rename', props.device)
}

const exportDeviceInfo = () => {
  const dataStr = JSON.stringify(props.device, null, 2)
  const dataBlob = new Blob([dataStr], { type: 'application/json' })
  const url = URL.createObjectURL(dataBlob)
  const link = document.createElement('a')
  link.href = url
  link.download = `device_${props.device.id}_info.json`
  link.click()
  URL.revokeObjectURL(url)
  
  toast.add({
    severity: 'success',
    summary: '导出成功',
    detail: '设备信息已导出',
    life: 3000
  })
}
</script>

<style scoped>
.device-card-container {
  width: 320px;
  height: 560px;
  perspective: 1000px;
  cursor: pointer;
}

.device-card {
  width: 100%;
  height: 100%;
  position: relative;
  transform-style: preserve-3d;
  transition: transform 0.6s cubic-bezier(0.4, 0, 0.2, 1);
}

.device-card.flipped {
  transform: rotateY(180deg);
}

.card-front,
.card-back {
  position: absolute;
  width: 100%;
  height: 100%;
  backface-visibility: hidden;
  border-radius: 20px;
  background: linear-gradient(145deg, #ffffff 0%, #f8fafc 100%);
  box-shadow: 
    0 8px 24px rgba(0, 0, 0, 0.06),
    0 4px 12px rgba(0, 0, 0, 0.04),
    inset 0 1px 0 rgba(255, 255, 255, 0.8);
  border: 1px solid rgba(255, 255, 255, 0.2);
  overflow: hidden;
}

.card-back {
  transform: rotateY(180deg);
  display: flex;
  flex-direction: column;
  justify-content: center;
  align-items: center;
  padding: 40px;
  gap: 40px;
  position: relative;
  overflow: hidden;
}

/* 背面装饰效果 */
.back-decoration {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  pointer-events: none;
}

.back-pattern {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: 
    radial-gradient(circle at 20% 20%, rgba(236, 72, 153, 0.1) 0%, transparent 50%),
    radial-gradient(circle at 80% 80%, rgba(236, 72, 153, 0.08) 0%, transparent 50%),
    radial-gradient(circle at 40% 60%, rgba(236, 72, 153, 0.06) 0%, transparent 50%),
    linear-gradient(45deg, transparent 30%, rgba(236, 72, 153, 0.05) 50%, transparent 70%);
  backdrop-filter: blur(20px);
}

.back-overlay {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: 
    linear-gradient(135deg, rgba(255, 255, 255, 0.1) 0%, rgba(255, 255, 255, 0.05) 100%);
  backdrop-filter: blur(30px);
}

/* 背面设备名称 */
.back-device-name {
  font-size: 24px;
  font-weight: 700;
  color: rgba(17, 24, 39, 0.8);
  text-align: center;
  letter-spacing: -0.025em;
  font-family: 'Segoe UI', Roboto, sans-serif;
  text-shadow: 0 2px 4px rgba(0, 0, 0, 0.1);
  z-index: 10;
  position: relative;
}

.device-card-container:hover .device-card:not(.flipped) {
  transform: translateY(-4px);
}

.device-card-container:hover .device-card:not(.flipped) .card-front {
  box-shadow: 
    0 12px 32px rgba(0, 0, 0, 0.08),
    0 6px 16px rgba(0, 0, 0, 0.06),
    inset 0 1px 0 rgba(255, 255, 255, 0.9);
}

/* Hover时保持品牌和序列号信息清晰 */
.device-card-container:hover .device-card:not(.flipped) .brand-info,
.device-card-container:hover .device-card:not(.flipped) .serial-info {
  background: rgba(255, 255, 255, 0.98);
  transform: translateY(-1px);
  box-shadow: 
    0 4px 12px rgba(0, 0, 0, 0.08),
    0 2px 6px rgba(0, 0, 0, 0.06),
    inset 0 1px 0 rgba(255, 255, 255, 0.9);
  border: 1px solid rgba(255, 255, 255, 0.4);
}

.device-card-container:hover .device-card:not(.flipped) .brand-text {
  color: #0f172a;
  font-weight: 700;
}

.device-card-container:hover .device-card:not(.flipped) .serial-number {
  color: #1e293b;
  font-weight: 600;
}

/* 左上角设备名称 */
.device-name {
  position: absolute;
  top: 20px;
  left: 20px;
  font-size: 20px;
  font-weight: 700;
  color: #111827;
  z-index: 10;
  letter-spacing: -0.025em;
  font-family: 'Segoe UI', Roboto, sans-serif;
}

/* 中间设备截图 */
.device-screenshot {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #f8fafc 0%, #f1f5f9 100%);
  position: relative;
  overflow: hidden;
  padding: 40px 15px 60px 15px;
  box-sizing: border-box;
}

/* 真实截图图片 */
.screenshot-image {
  max-width: 90%;
  max-height: 90%;
  width: auto;
  height: auto;
  object-fit: contain;
  object-position: center;
  border-radius: 16px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.08), 0 2px 8px rgba(0, 0, 0, 0.04);
  border: 2px solid rgba(255, 255, 255, 0.8);
  position: relative;
  z-index: 1;
  backdrop-filter: blur(10px);
}

/* 截图背景模糊效果 */
.screenshot-image::before {
  content: '';
  position: absolute;
  top: -20px;
  left: -20px;
  right: -20px;
  bottom: -20px;
  background: inherit;
  filter: blur(20px);
  opacity: 0.3;
  z-index: -1;
  border-radius: 20px;
}

/* 加载状态 */
.screenshot-loading {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  color: #6b7280;
}

.loading-spinner {
  width: 32px;
  height: 32px;
  border: 3px solid #e5e7eb;
  border-top: 3px solid #ec4899;
  border-radius: 50%;
  animation: spin 1s linear infinite;
}

@keyframes spin {
  0% { transform: rotate(0deg); }
  100% { transform: rotate(360deg); }
}

.loading-text {
  font-size: 14px;
  font-weight: 500;
  color: #6b7280;
  font-family: 'Segoe UI', Roboto, sans-serif;
}

/* 占位符和错误状态 */
.screenshot-placeholder {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  color: #6b7280;
}

.screenshot-icon {
  font-size: 3.5rem;
  color: #ec4899;
  opacity: 0.7;
}

.screenshot-text {
  font-size: 16px;
  font-weight: 500;
  color: #6b7280;
  letter-spacing: 0.025em;
  font-family: 'Segoe UI', Roboto, sans-serif;
}

/* 重试按钮 */
.retry-button {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 8px 16px;
  background: rgba(236, 72, 153, 0.1);
  border: 1px solid rgba(236, 72, 153, 0.3);
  border-radius: 6px;
  color: #ec4899;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.2s ease;
  font-family: 'Segoe UI', Roboto, sans-serif;
}

.retry-button:hover {
  background: rgba(236, 72, 153, 0.2);
  border-color: rgba(236, 72, 153, 0.5);
  transform: translateY(-1px);
}

/* 左下角品牌和序列号 */
.device-info-left {
  position: absolute;
  bottom: 20px;
  left: 20px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  z-index: 10;
}

.brand-info {
  display: flex;
  align-items: center;
  gap: 8px;
  background: rgba(255, 255, 255, 0.95);
  padding: 10px 14px;
  border-radius: 12px;
  box-shadow: 
    0 2px 8px rgba(0, 0, 0, 0.06),
    inset 0 1px 0 rgba(255, 255, 255, 0.8);
  border: 1px solid rgba(255, 255, 255, 0.3);
  transition: all 0.3s ease;
}

.brand-icon {
  font-size: 16px;
  color: #ec4899;
}

.brand-text {
  font-size: 15px;
  font-weight: 700;
  color: #111827;
  letter-spacing: -0.01em;
  font-family: 'Segoe UI', 'Helvetica Neue', 'Arial', sans-serif;
  text-transform: capitalize;
}

.serial-info {
  display: flex;
  align-items: center;
  background: rgba(255, 255, 255, 0.95);
  padding: 10px 14px;
  border-radius: 12px;
  box-shadow: 
    0 2px 8px rgba(0, 0, 0, 0.06),
    inset 0 1px 0 rgba(255, 255, 255, 0.8);
  border: 1px solid rgba(255, 255, 255, 0.3);
  transition: all 0.3s ease;
}

.serial-number {
  font-size: 11px;
  font-weight: 600;
  color: #374151;
  font-family: 'Monaco', 'Inconsolata', 'Roboto Mono', 'JetBrains Mono', monospace;
  max-width: 140px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  letter-spacing: 0.02em;
  line-height: 1.2;
}

/* 右下角详情按钮 */
.detail-button {
  position: absolute;
  bottom: 20px;
  right: 20px;
  width: 52px;
  height: 52px;
  background: linear-gradient(135deg, #ec4899 0%, #be185d 100%);
  border-radius: 16px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 10;
  overflow: hidden;
  transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
  box-shadow: 
    0 4px 16px rgba(236, 72, 153, 0.25),
    0 2px 8px rgba(236, 72, 153, 0.15),
    inset 0 1px 0 rgba(255, 255, 255, 0.2);
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.detail-button:hover {
  transform: translateY(-2px) scale(1.05);
  box-shadow: 
    0 8px 24px rgba(236, 72, 153, 0.35),
    0 4px 12px rgba(236, 72, 153, 0.25),
    inset 0 1px 0 rgba(255, 255, 255, 0.3);
}

.detail-button:hover .button-texture {
  opacity: 1;
  transform: scale(1.1);
}

.detail-button:hover .button-icon {
  transform: translateX(2px);
}

.button-texture {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: 
    radial-gradient(circle at 20% 20%, rgba(255, 255, 255, 0.1) 0%, transparent 50%),
    radial-gradient(circle at 80% 80%, rgba(255, 255, 255, 0.1) 0%, transparent 50%),
    linear-gradient(45deg, transparent 30%, rgba(255, 255, 255, 0.05) 50%, transparent 70%);
  opacity: 0;
  transition: all 0.3s ease;
}

.button-icon {
  font-size: 18px;
  color: white;
  transition: transform 0.3s ease;
  z-index: 1;
}

/* 暗色主题适配 */
.dark-theme .device-card {
  background: #1f2937;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);
}

.dark-theme .device-name {
  color: #f9fafb;
}

.dark-theme .device-screenshot {
  background: linear-gradient(135deg, #374151 0%, #4b5563 100%);
}

.dark-theme .brand-info,
.dark-theme .serial-info {
  background: rgba(31, 41, 55, 0.95);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
}

.dark-theme .brand-text {
  color: #f8fafc;
  font-weight: 700;
}

.dark-theme .serial-number {
  color: #cbd5e1;
  font-weight: 600;
}

.dark-theme .screenshot-text {
  color: #9ca3af;
}

.dark-theme .screenshot-icon {
  color: #60a5fa;
}

.dark-theme .loading-spinner {
  border-color: #4b5563;
  border-top-color: #60a5fa;
}

.dark-theme .loading-text {
  color: #9ca3af;
}

.dark-theme .retry-button {
  background: rgba(96, 165, 250, 0.1);
  border-color: rgba(96, 165, 250, 0.3);
  color: #60a5fa;
}

.dark-theme .retry-button:hover {
  background: rgba(96, 165, 250, 0.2);
  border-color: rgba(96, 165, 250, 0.5);
}

.dark-theme .detail-button {
  background: linear-gradient(135deg, #60a5fa 0%, #3b82f6 100%);
  box-shadow: 0 4px 12px rgba(96, 165, 250, 0.3);
}

.dark-theme .detail-button:hover {
  box-shadow: 0 8px 20px rgba(96, 165, 250, 0.4);
}

/* 响应式设计 */
@media (max-width: 768px) {
  .device-card {
    width: 280px;
    height: 490px;
  }
  
  .device-name {
    font-size: 18px;
    top: 16px;
    left: 16px;
  }
  
  .device-info-left {
    bottom: 16px;
    left: 16px;
  }
  
  .device-screenshot {
    padding: 35px 12px 55px 12px;
  }
  
  .brand-info,
  .serial-info {
    padding: 7px 10px;
  }
  
  .detail-button {
    bottom: 16px;
    right: 16px;
    width: 44px;
    height: 44px;
  }
  
  .button-icon {
    font-size: 16px;
  }
  
  .screenshot-icon {
    font-size: 3rem;
  }
  
  .screenshot-text {
    font-size: 15px;
  }
}

@media (max-width: 480px) {
  .device-card {
    width: 240px;
    height: 420px;
  }
  
  .device-name {
    font-size: 16px;
    top: 12px;
    left: 12px;
  }
  
  .device-info-left {
    bottom: 12px;
    left: 12px;
  }
  
  .device-screenshot {
    padding: 30px 10px 50px 10px;
  }
  
  .brand-info,
  .serial-info {
    padding: 6px 8px;
  }
  
  .brand-text {
    font-size: 13px;
  }
  
  .serial-number {
    font-size: 10px;
    max-width: 120px;
  }
  
  .detail-button {
    bottom: 12px;
    right: 12px;
    width: 40px;
    height: 40px;
  }
  
  .button-icon {
    font-size: 14px;
  }
  
  .screenshot-icon {
    font-size: 2.5rem;
  }
  
  .screenshot-text {
    font-size: 14px;
  }
}

/* 背面样式 */

/* 响应式设计 - 背面 */
@media (max-width: 768px) {
  .device-card-container {
    width: 280px;
    height: 490px;
  }
  
  .card-back {
    padding: 30px;
  }
  
  .back-device-name {
    font-size: 20px;
  }
}

@media (max-width: 480px) {
  .device-card-container {
    width: 240px;
    height: 420px;
  }
  
  .card-back {
    padding: 20px;
  }
  
  .back-device-name {
    font-size: 18px;
  }
}

/* 深色模式样式 */

.dark-theme .card-front,
.dark-theme .card-back {
  background: linear-gradient(145deg, #1e293b 0%, #0f172a 100%);
  border: 1px solid rgba(255, 255, 255, 0.1);
  box-shadow: 
    0 8px 24px rgba(0, 0, 0, 0.3),
    0 4px 12px rgba(0, 0, 0, 0.2),
    inset 0 1px 0 rgba(255, 255, 255, 0.1);
}

.dark-theme .device-card-container:hover .device-card:not(.flipped) .card-front {
  box-shadow: 
    0 12px 32px rgba(0, 0, 0, 0.4),
    0 6px 16px rgba(0, 0, 0, 0.3),
    inset 0 1px 0 rgba(255, 255, 255, 0.15);
}

/* 深色模式 Hover时保持品牌和序列号信息清晰 */
.dark-theme .device-card-container:hover .device-card:not(.flipped) .brand-info,
.dark-theme .device-card-container:hover .device-card:not(.flipped) .serial-info {
  background: rgba(30, 41, 59, 0.95);
  transform: translateY(-1px);
  box-shadow: 
    0 4px 12px rgba(0, 0, 0, 0.4),
    0 2px 6px rgba(0, 0, 0, 0.3),
    inset 0 1px 0 rgba(255, 255, 255, 0.1);
  border: 1px solid rgba(255, 255, 255, 0.15);
}

.dark-theme .device-card-container:hover .device-card:not(.flipped) .brand-text {
  color: #f8fafc;
  font-weight: 700;
}

.dark-theme .device-card-container:hover .device-card:not(.flipped) .serial-number {
  color: #e2e8f0;
  font-weight: 600;
}

/* 深色模式 - 设备名称 */
.dark-theme .device-name {
  color: #f8fafc;
}

/* 深色模式 - 截图区域 */
.dark-theme .device-screenshot {
  background: linear-gradient(135deg, #334155 0%, #1e293b 100%);
}

/* 深色模式 - 截图图片 */
.dark-theme .screenshot-image {
  border: 2px solid rgba(255, 255, 255, 0.2);
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.3), 0 2px 8px rgba(0, 0, 0, 0.2);
}

/* 深色模式 - 加载状态 */
.dark-theme .loading-spinner {
  border: 3px solid #475569;
  border-top: 3px solid #ec4899;
}

.dark-theme .loading-text {
  color: #94a3b8;
}

/* 深色模式 - 占位符 */
.dark-theme .screenshot-placeholder {
  color: #94a3b8;
}

.dark-theme .screenshot-text {
  color: #94a3b8;
}

/* 深色模式 - 重试按钮 */
.dark-theme .retry-button {
  background: rgba(236, 72, 153, 0.2);
  border: 1px solid rgba(236, 72, 153, 0.4);
  color: #ec4899;
}

.dark-theme .retry-button:hover {
  background: rgba(236, 72, 153, 0.3);
  border-color: rgba(236, 72, 153, 0.6);
}

/* 深色模式 - 品牌和序列号信息 */
.dark-theme .brand-info,
.dark-theme .serial-info {
  background: rgba(30, 41, 59, 0.9);
  border: 1px solid rgba(255, 255, 255, 0.1);
  box-shadow: 
    0 2px 8px rgba(0, 0, 0, 0.3),
    inset 0 1px 0 rgba(255, 255, 255, 0.1);
}

.dark-theme .brand-text {
  color: #f8fafc;
}

.dark-theme .serial-number {
  color: #cbd5e1;
}

/* 深色模式 - 品牌图标 */
.dark-theme .brand-icon {
  color: #60a5fa; /* 蓝色图标 */
}

/* 深色模式 - 详情按钮 */
.dark-theme .detail-button {
  background: linear-gradient(135deg, #3b82f6 0%, #1d4ed8 100%); /* 蓝色渐变 */
  box-shadow: 
    0 4px 16px rgba(59, 130, 246, 0.4),
    0 2px 8px rgba(59, 130, 246, 0.3),
    inset 0 1px 0 rgba(255, 255, 255, 0.2);
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.dark-theme .detail-button:hover {
  background: linear-gradient(135deg, #2563eb 0%, #1e40af 100%); /* 深蓝色渐变 */
  box-shadow: 
    0 8px 24px rgba(59, 130, 246, 0.5),
    0 4px 12px rgba(59, 130, 246, 0.4),
    inset 0 1px 0 rgba(255, 255, 255, 0.3);
}

/* 深色模式 - 按钮图标 */
.dark-theme .button-icon {
  color: white;
}

/* 深色模式 - 截图图标 */
.dark-theme .screenshot-icon {
  color: #60a5fa; /* 蓝色图标 */
}

/* 深色模式 - 背面装饰 */
.dark-theme .back-pattern {
  background: 
    radial-gradient(circle at 20% 20%, rgba(59, 130, 246, 0.15) 0%, transparent 50%),
    radial-gradient(circle at 80% 80%, rgba(59, 130, 246, 0.12) 0%, transparent 50%),
    radial-gradient(circle at 40% 60%, rgba(59, 130, 246, 0.1) 0%, transparent 50%),
    linear-gradient(45deg, transparent 30%, rgba(59, 130, 246, 0.08) 50%, transparent 70%);
}

.dark-theme .back-overlay {
  background: 
    linear-gradient(135deg, rgba(255, 255, 255, 0.05) 0%, rgba(255, 255, 255, 0.02) 100%);
}

/* 深色模式 - 背面设备名称 */
.dark-theme .back-device-name {
  color: rgba(248, 250, 252, 0.9);
  text-shadow: 0 2px 4px rgba(0, 0, 0, 0.3);
}
</style>