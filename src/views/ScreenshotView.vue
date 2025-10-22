<template>
  <div class="screenshot-container">
    <div class="screenshot-header">
      <Button 
        icon="pi pi-arrow-left" 
        label="返回设备详情" 
        class="p-button-text"
        @click="$router.push(`/device/${deviceId}`)"
      />
      <h2 class="screenshot-title">设备界面</h2>
      <Button 
        icon="pi pi-refresh" 
        label="重新截图" 
        @click="takeScreenshot"
        :loading="loading"
      />
    </div>

    <div class="screenshot-content">
      <div v-if="screenshotData" class="screenshot-image">
        <img :src="screenshotData" alt="设备界面" class="screenshot-img" />
        <div class="screenshot-controls">
          <Button 
            icon="pi pi-download" 
            label="保存截图" 
            @click="saveScreenshot"
            class="p-button-success"
          />
          <Button 
            icon="pi pi-share-alt" 
            label="分享" 
            @click="shareScreenshot"
            class="p-button-info"
          />
        </div>
      </div>

      <div v-else-if="loading" class="loading-state">
        <SkeletonLoader variant="screenshot" />
      </div>

      <div v-else class="error-state">
        <SkeletonLoader variant="screenshot" />
      </div>
    </div>

    <Toast />
  </div>
</template>

<script setup>
import { ref, onMounted } from 'vue'
import { useRoute } from 'vue-router'
import { useDeviceStore } from '../stores/deviceStore'
import { useToast } from 'primevue/usetoast'
import SkeletonLoader from '../components/SkeletonLoader.vue'

const deviceStore = useDeviceStore()
const toast = useToast()
const screenshotData = ref(null)
const loading = ref(false)
const deviceId = ref(route.params.id)

const takeScreenshot = async () => {
  try {
    loading.value = true
    const result = await deviceStore.takeScreenshot(deviceId.value)
    screenshotData.value = `data:image/png;base64,${result}`
    
    toast.add({
      severity: 'success',
      summary: '截图成功',
      detail: '设备截图已获取',
      life: 3000
    })
  } catch (error) {
    toast.add({
      severity: 'error',
      summary: '截图失败',
      detail: error.message,
      life: 5000
    })
  } finally {
    loading.value = false
  }
}

const saveScreenshot = async () => {
  try {
    if (!screenshotData.value) return
    
    // 创建下载链接
    const link = document.createElement('a')
    link.href = screenshotData.value
    link.download = `screenshot_${deviceId.value}_${Date.now()}.png`
    document.body.appendChild(link)
    link.click()
    document.body.removeChild(link)
    
    toast.add({
      severity: 'success',
      summary: '保存成功',
      detail: '截图已保存到本地',
      life: 3000
    })
  } catch (error) {
    toast.add({
      severity: 'error',
      summary: '保存失败',
      detail: error.message,
      life: 5000
    })
  }
}

const shareScreenshot = async () => {
  try {
    if (!screenshotData.value) return
    
    if (navigator.share) {
      // 使用Web Share API
      const blob = await fetch(screenshotData.value).then(r => r.blob())
      const file = new File([blob], `screenshot_${deviceId.value}.png`, { type: 'image/png' })
      
      await navigator.share({
        files: [file],
        title: '设备界面',
        text: `来自设备 ${deviceId.value} 的截图`
      })
    } else {
      // 降级方案：复制到剪贴板
      await navigator.clipboard.writeText(screenshotData.value)
      toast.add({
        severity: 'info',
        summary: '已复制到剪贴板',
        detail: '截图数据已复制，可粘贴到其他应用',
        life: 3000
      })
    }
  } catch (error) {
    console.error('分享失败:', error)
    toast.add({
      severity: 'error',
      summary: '分享失败',
      detail: error.message,
      life: 5000
    })
  }
}

onMounted(() => {
  takeScreenshot()
})
</script>

<style scoped>
.screenshot-container {
  max-width: 1000px;
  margin: 0 auto;
  /* padding: 1rem; */
}

.screenshot-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 2rem;
}

.screenshot-title {
  margin: 0;
  color: #1d1d1f;
}

.screenshot-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 2rem;
}

.screenshot-image {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1.5rem;
}

.screenshot-img {
  max-width: 100%;
  max-height: 70vh;
  border: 2px solid #e0e0e0;
  border-radius: 8px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.1);
}

.screenshot-controls {
  display: flex;
  gap: 1rem;
}

.loading-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  min-height: 400px;
  gap: 1rem;
  color: #86868b;
}

.error-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  min-height: 400px;
  gap: 1rem;
  color: #86868b;
  text-align: center;
}

.error-state h3 {
  margin: 0;
  color: #1d1d1f;
}

@media (max-width: 768px) {
  .screenshot-header {
    flex-direction: column;
    gap: 1rem;
    align-items: stretch;
  }
  
  .screenshot-controls {
    flex-direction: column;
    align-items: stretch;
  }
}
</style>