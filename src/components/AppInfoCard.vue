<template>
  <div class="info-group app-info-group">
    <div class="group-title">
      <div class="title-left">
        <i class="fas fa-th-large" style="font-size: 1.2rem; color: var(--theme-primary);"></i>
        <span>应用信息</span>
      </div>
    </div>
    
    <div class="app-info-content">
      <div class="info-items-container">
        <!-- 当前运行的包名 -->
        <div class="info-item info-item-full">
          <span class="label">当前应用</span>
          <div class="value-container">
            <span class="value value-long">{{ appInfo.current_package }}</span>
            <div class="action-buttons">
              <Button 
                icon="pi pi-refresh" 
                class="p-button-text p-button-sm action-btn"
                @click="refreshCurrentApp"
                :disabled="refreshingCurrent"
                :class="{ 'spinning': refreshingCurrent }"
                v-tooltip.top="'刷新当前应用'"
              />
              <Button 
                icon="pi pi-copy" 
                class="p-button-text p-button-sm action-btn"
                @click="copyToClipboard(appInfo.current_package)"
                v-tooltip.top="'复制包名'"
              />
            </div>
          </div>
        </div>
        
        <!-- 当前运行的活动名 -->
        <div class="info-item info-item-full">
          <span class="label">当前活动</span>
          <div class="value-container">
            <span class="value value-long">{{ appInfo.current_activity }}</span>
            <div class="action-buttons">
              <Button 
                icon="pi pi-refresh" 
                class="p-button-text p-button-sm action-btn"
                @click="refreshCurrentApp"
                :disabled="refreshingCurrent"
                :class="{ 'spinning': refreshingCurrent }"
                v-tooltip.top="'刷新当前活动'"
              />
              <Button 
                icon="pi pi-copy" 
                class="p-button-text p-button-sm action-btn"
                @click="copyToClipboard(appInfo.current_activity)"
                v-tooltip.top="'复制活动名'"
              />
            </div>
          </div>
        </div>
      </div>
    
      <!-- 应用列表 -->
    <div class="app-list-container">
      <div class="app-list-header">
        <span class="list-title">应用列表</span>
        <div class="header-right">
          <div class="app-type-selector inline">
            <div class="checkbox-group">
              <label class="checkbox-item">
                <input type="checkbox" v-model="includeThirdParty" />
                第三方应用
              </label>
              <label class="checkbox-item">
                <input type="checkbox" v-model="includeSystem" />
                系统应用
              </label>
            </div>
          </div>
          <span class="list-count">共 {{ totalApps }} 个应用 {{ searchQuery ? `(筛选后 ${filteredApps.length} 个)` : '' }}</span>
          <Button 
            label="更新应用" 
            icon="pi pi-refresh" 
            class="p-button-primary p-button-sm"
            @click="refreshAppInfo"
            :loading="loading"
            v-tooltip.top="'更新应用信息'"
          />
        </div>
      </div>
      
        <!-- 搜索框独立一行 -->
        <div v-if="dataLoaded && !loading" class="search-container">
          <i class="pi pi-search search-icon"></i>
          <input 
            v-model="searchQuery" 
            type="text" 
            class="search-input"
            placeholder="搜索应用名称或包名..."
            @input="handleSearch"
            @keydown="handleSearchKeydown"
            @focus="showSearchSuggestions"
            @blur="hideSuggestions"
            ref="searchInput"
          />
          <i 
            v-if="searchQuery" 
            class="pi pi-times clear-icon" 
            @click="clearSearch"
            v-tooltip.top="'清除搜索'"
          ></i>
          
          <!-- 搜索建议下拉框 -->
          <div v-if="showSuggestions && searchSuggestions.length > 0" class="search-suggestions">
            <div 
              v-for="(suggestion, index) in searchSuggestions" 
              :key="suggestion.package"
              class="suggestion-item"
              :class="{ 'active': selectedSuggestionIndex === index }"
              @click="selectSuggestion(suggestion)"
              @mouseenter="selectedSuggestionIndex = index"
            >
              <div class="suggestion-content">
                <div class="suggestion-name">{{ suggestion.name }}</div>
                <div class="suggestion-package">{{ suggestion.package }}</div>
              </div>
              <div class="suggestion-type">
                <span :class="suggestion.is_system ? 'system-badge' : 'user-badge'">
                  <i :class="suggestion.is_system ? 'pi pi-cog' : 'pi pi-user'"></i>
                  {{ suggestion.is_system ? '系统应用' : '第三方应用' }}
                </span>
              </div>
            </div>
          </div>
        </div>
      
      
      
      
      
      <div v-if="loading" class="loading-container">
        <div class="loading-content">
          <i class="pi pi-spin pi-spinner"></i>
          <span class="loading-text">{{ loadingMessage }}</span>
          <div class="progress-bar-container">
            <div class="progress-bar-fill" :style="{ width: loadingProgress + '%' }"></div>
          </div>
          <span class="progress-text">{{ loadingProgress.toFixed(2) }}%</span>
        </div>
      </div>
      
      <div v-else-if="!dataLoaded" class="skeleton-container">
        <div class="skeleton-item">
          <div class="skeleton-index"></div>
          <div class="skeleton-icon"></div>
          <div class="skeleton-details">
            <div class="skeleton-name"></div>
            <div class="skeleton-meta"></div>
            <div class="skeleton-activity"></div>
          </div>
        </div>
        <div class="empty-hint">
          <i class="pi pi-info-circle"></i>
          <span>点击右上角刷新按钮加载应用列表</span>
        </div>
      </div>
      
      <div v-else-if="appInfo.app_list && appInfo.app_list.length > 0" class="app-list">
        <div 
          v-for="(app, index) in appInfo.app_list" 
          :key="app.package"
          class="app-list-item"
        >
          <div class="app-header-section">
            <div class="app-main-info">
              <div class="app-index">{{ (currentPage - 1) * pageSize + index + 1 }}</div>
              <div class="app-icon">
                <img 
                  v-if="app.icon" 
                  :src="'data:image/png;base64,' + app.icon" 
                  alt="App Icon"
                  class="app-icon-img"
                />
                <i v-else class="pi pi-android"></i>
              </div>
            <div class="app-title-section">
              <div class="app-title-line">
                <span class="app-name">{{ app.name }}</span>
                <span v-if="app.is_system" class="system-badge">
                  <i class="pi pi-desktop"></i>
                  系统应用
                </span>
                <span v-else class="user-badge">
                  <i class="pi pi-user"></i>
                  第三方应用
                </span>
                
                <!-- 应用操作按钮区域 -->
                <div class="app-header-actions">
                  <div class="action-buttons-grid">
                    <Button 
                      class="p-button-sm header-action-btn launch-btn"
                      @click="launchApp(app)"
                      :loading="app.launching"
                      :disabled="app.launching || app.stopping || app.clearing || app.extracting"
                      v-tooltip.top="'启动应用'"
                      style="height: 31px !important; max-height: 31px !important; padding: 0.15rem 0.4rem !important; font-size: 0.6rem !important;"
                    >
                      <i class="pi pi-play"></i>
                      启动
                    </Button>
                    <Button 
                      class="p-button-sm header-action-btn stop-btn"
                      @click="stopApp(app)"
                      :loading="app.stopping"
                      :disabled="app.launching || app.stopping || app.clearing || app.extracting"
                      v-tooltip.top="'停止应用'"
                      style="height: 31px !important; max-height: 31px !important; padding: 0.15rem 0.4rem !important; font-size: 0.6rem !important;"
                    >
                      <i class="pi pi-stop"></i>
                      停止
                    </Button>
                    <Button 
                      class="p-button-sm header-action-btn clear-btn"
                      @click="clearAppData(app)"
                      :loading="app.clearing"
                      :disabled="app.launching || app.stopping || app.clearing || app.extracting"
                      v-tooltip.top="'清空数据'"
                      style="height: 31px !important; max-height: 31px !important; padding: 0.15rem 0.4rem !important; font-size: 0.6rem !important;"
                    >
                      <i class="pi pi-trash"></i>
                      清空
                    </Button>
                    <Button 
                      class="p-button-sm header-action-btn extract-btn"
                      @click="extractApp(app)"
                      :loading="app.extracting"
                      :disabled="app.launching || app.stopping || app.clearing || app.extracting"
                      v-tooltip.top="'提取应用'"
                      style="height: 31px !important; max-height: 31px !important; padding: 0.15rem 0.4rem !important; font-size: 0.6rem !important;"
                    >
                      <i class="pi pi-download"></i>
                      提取
                    </Button>
                  </div>
                </div>
              </div>
              <div class="app-version-line">
                <i class="pi pi-tag"></i>
                <span>{{ app.version }}</span>
              </div>
            </div>
          </div>
          </div>
          
          <div class="app-info-section">
            <div class="app-info-row">
              <span class="app-info-label">包名</span>
              <span class="app-info-value">{{ app.package }}</span>
              <Button 
                icon="pi pi-copy" 
                class="p-button-text p-button-sm app-copy-btn"
                @click="copyToClipboard(app.package)"
                v-tooltip.top="'复制包名'"
              />
            </div>
            <div class="app-info-row">
              <span class="app-info-label">启动活动</span>
              <span class="app-info-value">{{ app.launch_activity }}</span>
              <Button 
                icon="pi pi-copy" 
                class="p-button-text p-button-sm app-copy-btn"
                @click="copyToClipboard(app.launch_activity)"
                v-tooltip.top="'复制启动活动'"
              />
            </div>
          </div>
        </div>
      </div>
      
      <!-- 分页控件 -->
      <div v-if="totalPages > 1" class="pagination">
        <button 
          class="page-btn" 
          @click="goToPage(1)" 
          :disabled="currentPage === 1 || loading"
          v-tooltip.top="'首页'"
        >
          <i class="pi pi-angle-double-left"></i>
        </button>
        <button 
          class="page-btn" 
          @click="goToPage(currentPage - 1)" 
          :disabled="currentPage === 1 || loading"
          v-tooltip.top="'上一页'"
        >
          <i class="pi pi-angle-left"></i>
        </button>
        <span class="page-info">{{ currentPage }} / {{ totalPages }}</span>
        <button 
          class="page-btn" 
          @click="goToPage(currentPage + 1)" 
          :disabled="currentPage === totalPages || loading"
          v-tooltip.top="'下一页'"
        >
          <i class="pi pi-angle-right"></i>
        </button>
        <button 
          class="page-btn" 
          @click="goToPage(totalPages)" 
          :disabled="currentPage === totalPages || loading"
          v-tooltip.top="'末页'"
        >
          <i class="pi pi-angle-double-right"></i>
        </button>
      </div>
    </div>
    </div>
  </div>
  
  <!-- 统一弹窗 -->
  <Dialog 
    v-model:visible="serviceDialogVisible" 
    :header="serviceDialogHeader"
    :modal="true"
    :closable="true"
    :dismissableMask="true"
    :style="{ width: '400px' }"
    @hide="handleDialogHide"
  >
    <div class="flex align-items-center gap-3 mb-3">
      <i :class="serviceDialogIcon" :style="{ fontSize: '1.5rem', color: serviceDialogIconColor }"></i>
      <div>
        <h4 class="m-0 mb-2">{{ serviceDialogTitle }}</h4>
        <p class="m-0 text-sm text-600">{{ serviceDialogMessage }}</p>
      </div>
    </div>
    <template #footer>
      <Button 
        label="取消" 
        icon="pi pi-times" 
        class="p-button-text" 
        @click="handleServiceDialogReject"
        :disabled="serviceDialogLoading"
      />
      <Button 
        :label="serviceDialogActionLabel" 
        :icon="serviceDialogActionIcon" 
        :class="serviceDialogActionClass" 
        @click="handleServiceDialogAccept"
        :loading="serviceDialogLoading"
      />
    </template>
  </Dialog>
</template>

<script setup>
import { ref, onMounted, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/tauri'
import { listen } from '@tauri-apps/api/event'
import { useToast } from 'primevue/usetoast'
import Button from 'primevue/button'
import Dialog from 'primevue/dialog'

const props = defineProps({
  deviceId: {
    type: String,
    required: true
  }
})

const toast = useToast()
const loading = ref(false)
const hasShownDialog = ref(false)
const loadingProgress = ref(0) // 加载进度 0-100
const loadingMessage = ref('') // 加载消息

// 统一弹窗状态
const serviceDialogVisible = ref(false)
const serviceDialogLoading = ref(false)
const serviceDialogResolve = ref(null)
const serviceDialogHeader = ref('')
const serviceDialogTitle = ref('')
const serviceDialogMessage = ref('')
const serviceDialogIcon = ref('')
const serviceDialogIconColor = ref('')
const serviceDialogActionLabel = ref('')
const serviceDialogActionIcon = ref('')
const serviceDialogActionClass = ref('')
const serviceDialogAction = ref(null)
const appInfo = ref({
  current_package: '加载中...',
  current_activity: '加载中...',
  total_apps: 0,
  system_apps: 0,
  app_list: []
})

// 完整的应用列表（存储所有已加载的应用）
const fullAppList = ref([])
const dataLoaded = ref(false) // 标记是否已加载数据

// 搜索相关
const searchQuery = ref('')
const filteredApps = ref([])
const searchSuggestions = ref([])
const showSuggestions = ref(false)
const selectedSuggestionIndex = ref(-1)
const searchInput = ref(null)

// 应用类型选择（复选，至少一个）
const includeThirdParty = ref(true)
const includeSystem = ref(false)

const currentAppType = () => {
  if (includeThirdParty.value && includeSystem.value) return 'all'
  if (includeThirdParty.value) return 'third_party'
  if (includeSystem.value) return 'system'
  // 至少勾选一个，默认回退到第三方
  includeThirdParty.value = true
  return 'third_party'
}

// 分页相关
const currentPage = ref(1)
const pageSize = 5 // 每页显示5个应用
const totalApps = ref(0)
const totalPages = ref(0)

// 获取基本信息（当前应用/活动等）
const getBasicInfo = async () => {
  try {
    const result = await invoke('get_app_info', { 
      deviceId: props.deviceId,
      offset: 0,
      limit: 0, // limit为0只获取基本信息
      appType: currentAppType()
    })
    
    appInfo.value.current_package = result.current_package
    appInfo.value.current_activity = result.current_activity
    // 不在这里更新totalApps，等刷新时再更新
  } catch (error) {
    console.error('获取基本信息失败:', error)
  }
}

// 加载所有应用数据（带isLauncher信息和排序）
const loadAllApps = async () => {
  let unlistenProgress = null
  
  try {
    loading.value = true
    loadingProgress.value = 0
    
    // 监听后端真实进度事件 (0-100%)
    loadingMessage.value = '正在获取应用详细信息...'
    
    // 监听后端发送的进度事件
    unlistenProgress = await listen('app-loading-progress', (event) => {
      const data = event.payload
      loadingProgress.value = data.progress
      loadingMessage.value = `正在加载应用 (${data.current}/${data.total})...`
    })
    
    // 调用后端获取所有应用的完整信息（已排序）
    const result = await invoke('get_app_info', { 
      deviceId: props.deviceId,
      offset: 0,
      limit: 999999, // 使用大数字获取所有应用
      appType: currentAppType() // 传递应用类型参数
    })
    
    // 停止监听进度事件
    if (unlistenProgress) {
      unlistenProgress()
    }
    
    loadingProgress.value = 98
    loadingMessage.value = '正在处理数据...'
    
    await new Promise(resolve => setTimeout(resolve, 200))
    
    // 保存完整列表
    fullAppList.value = result.app_list || []
    dataLoaded.value = true
    
    // 更新总数
    appInfo.value.current_package = result.current_package
    appInfo.value.current_activity = result.current_activity
    totalApps.value = fullAppList.value.length
    totalPages.value = Math.ceil(totalApps.value / pageSize)
    
    // 重置到第一页
    currentPage.value = 1
    updateCurrentPageData()
    
    loadingProgress.value = 100
    loadingMessage.value = `加载完成，共 ${fullAppList.value.length} 个应用`
    
    // 短暂显示完成状态
    await new Promise(resolve => setTimeout(resolve, 300))
    
    console.log(`已加载所有 ${fullAppList.value.length} 个应用`)
  } catch (error) {
    console.error('获取应用列表失败:', error)
    toast.add({
      severity: 'error',
      summary: '加载失败',
      detail: '无法获取应用列表',
      life: 3000
    })
  } finally {
    // 确保停止监听
    if (unlistenProgress) {
      unlistenProgress()
    }
    loading.value = false
    loadingProgress.value = 0
  }
}

// 更新当前页显示的数据
const updateCurrentPageData = () => {
  // 根据搜索关键词过滤应用列表
  const sourceList = searchQuery.value ? filteredApps.value : fullAppList.value
  const start = (currentPage.value - 1) * pageSize
  const end = start + pageSize
  appInfo.value.app_list = sourceList.slice(start, end)
}

// 搜索处理
const handleSearch = () => {
  if (!searchQuery.value.trim()) {
    filteredApps.value = []
    // 不清空建议，保持显示
    totalApps.value = fullAppList.value.length
    totalPages.value = Math.ceil(fullAppList.value.length / pageSize)
  } else {
    const query = searchQuery.value.toLowerCase().trim()
    
    // 过滤应用列表
    filteredApps.value = fullAppList.value.filter(app => 
      app.name.toLowerCase().includes(query) || 
      app.package.toLowerCase().includes(query)
    )
    
    // 生成搜索建议（最多显示5个）
    searchSuggestions.value = fullAppList.value
      .filter(app => 
        app.name.toLowerCase().includes(query) || 
        app.package.toLowerCase().includes(query)
      )
      .slice(0, 5)
    
    totalApps.value = filteredApps.value.length
    totalPages.value = Math.ceil(filteredApps.value.length / pageSize)
  }
  // 重置到第一页
  currentPage.value = 1
  updateCurrentPageData()
}

// 显示建议（当聚焦搜索框时）
const showSearchSuggestions = () => {
  showSuggestions.value = true
  if (!searchQuery.value.trim()) {
    // 如果没有搜索内容，显示前5个应用作为建议
    searchSuggestions.value = fullAppList.value.slice(0, 5)
  }
  console.log('[DEBUG] 显示搜索建议:', {
    showSuggestions: showSuggestions.value,
    suggestionsCount: searchSuggestions.value.length,
    hasQuery: !!searchQuery.value.trim(),
    totalApps: fullAppList.value.length
  })
}

// 键盘导航处理
const handleSearchKeydown = (event) => {
  if (!showSuggestions.value || searchSuggestions.value.length === 0) return
  
  switch (event.key) {
    case 'ArrowDown':
      event.preventDefault()
      selectedSuggestionIndex.value = Math.min(
        selectedSuggestionIndex.value + 1, 
        searchSuggestions.value.length - 1
      )
      break
    case 'ArrowUp':
      event.preventDefault()
      selectedSuggestionIndex.value = Math.max(selectedSuggestionIndex.value - 1, -1)
      break
    case 'Enter':
      event.preventDefault()
      if (selectedSuggestionIndex.value >= 0) {
        selectSuggestion(searchSuggestions.value[selectedSuggestionIndex.value])
      }
      break
    case 'Escape':
      showSuggestions.value = false
      selectedSuggestionIndex.value = -1
      break
  }
}

// 选择建议
const selectSuggestion = (suggestion) => {
  searchQuery.value = suggestion.name
  showSuggestions.value = false
  selectedSuggestionIndex.value = -1
  handleSearch()
}

// 隐藏建议
const hideSuggestions = () => {
  // 延迟隐藏，允许点击建议
  setTimeout(() => {
    showSuggestions.value = false
    selectedSuggestionIndex.value = -1
  }, 200)
}

// 清除搜索
const clearSearch = () => {
  searchQuery.value = ''
  filteredApps.value = []
  showSuggestions.value = false
  selectedSuggestionIndex.value = -1
  // 清除后重新显示建议
  setTimeout(() => {
    showSearchSuggestions()
  }, 100)
}

// 切换页码（前端分页，不需要重新请求）
const goToPage = (page) => {
  if (page < 1 || page > totalPages.value) return
  currentPage.value = page
  updateCurrentPageData()
}

const refreshingCurrent = ref(false)

const refreshCurrentApp = async () => {
  try {
    refreshingCurrent.value = true
    
    // 只获取当前应用信息，不加载应用列表
    const result = await invoke('get_app_info', { 
      deviceId: props.deviceId,
      offset: 0,
      limit: 0,  // 设置为0表示只获取当前应用，不加载列表
      appType: currentAppType()
    })
    
    // 只更新当前应用和活动
    appInfo.value.current_package = result.current_package
    appInfo.value.current_activity = result.current_activity
    
    toast.add({
      severity: 'success',
      summary: '刷新成功',
      detail: '当前应用信息已更新',
      life: 2000
    })
  } catch (error) {
    console.error('刷新当前应用失败:', error)
    toast.add({
      severity: 'error',
      summary: '刷新失败',
      detail: '无法刷新当前应用信息',
      life: 3000
    })
  } finally {
    refreshingCurrent.value = false
  }
}

// 检查现有端口转发（不强制设置）
const checkExistingPortForward = async () => {
  console.log('检查现有端口转发状态')
  
  try {
    // 检查是否已有端口转发到8080
    const existingPort = await invoke('get_existing_forward_port', {
      deviceId: props.deviceId
    })
    
    console.log('端口转发信息:', existingPort)
    
    if (existingPort) {
      console.log('已存在端口转发:', existingPort)
      return existingPort
    } else {
      console.log('没有端口转发')
      return null
    }
  } catch (error) {
    console.error('检查端口转发失败:', error)
    return null
  }
}

// 检查服务健康状态
const checkServiceHealthViaAPI = async () => {
  console.log('通过API检查服务健康状态')
  
  try {
    // 获取端口转发信息
    const portInfo = await invoke('get_existing_forward_port', {
      deviceId: props.deviceId
    })
    
    console.log('端口转发信息:', portInfo)
    
    if (!portInfo) {
      console.log('没有端口转发，服务不可用')
      return false
    }
    
    // 通过HTTP请求检查健康状态
    const serviceUrl = `http://127.0.0.1:${portInfo}`
    console.log('检查服务URL:', serviceUrl)
    
    const healthCheck = await invoke('check_service_health', {
      serviceUrl: serviceUrl
    })
    
    console.log('服务健康检查结果:', healthCheck)
    return healthCheck
  } catch (error) {
    console.error('服务健康检查失败:', error)
    return false
  }
}

const refreshAppInfo = async () => {
  try {
    // 直接检查服务状态
    const isServiceHealthy = await checkServiceHealthViaAPI()
    
    if (isServiceHealthy) {
      // 服务健康，直接加载应用列表
      console.log('服务健康，开始加载应用列表')
      await loadAllApps()
    } else {
      // 服务未开启，提示用户在导航栏中开启服务
      console.log('服务未开启，提示用户在导航栏中开启服务')
      
      toast.add({
        severity: 'warn',
        summary: '服务未启动',
        detail: '请先在导航栏中开启远程服务，然后再尝试更新应用',
        life: 4000
      })
    }
  } catch (error) {
    console.error('更新应用信息失败:', error)
    toast.add({
      severity: 'error',
      summary: '更新失败',
      detail: error.toString(),
      life: 3000
    })
  }
}

// 检查APK安装和服务状态的统一函数
const checkApkAndService = async () => {
  try {
    // 步骤1: 检查APK是否已安装
    console.log('检查APK是否已安装')
    const isApkInstalled = await invoke('check_apk_installed', {
      deviceId: props.deviceId
    })
    
    if (!isApkInstalled) {
      console.log('APK未安装，开始安装')
      toast.add({
        severity: 'info',
        summary: 'APK安装',
        detail: '正在安装服务APK...',
        life: 3000
      })
      
      // 安装APK
      await invoke('install_device_apk', {
        deviceId: props.deviceId
      })
      
      toast.add({
        severity: 'success',
        summary: 'APK安装',
        detail: '服务APK安装成功',
        life: 2000
      })
    } else {
      console.log('APK已安装')
    }
    
    // 步骤2: 通过API检查服务状态
    const isServiceHealthy = await checkServiceHealthViaAPI()
    
    if (isServiceHealthy) {
      // 服务健康，开始加载应用信息
      console.log('服务健康，开始加载应用信息')
      await loadAllApps()
      
      // 只有在所有应用都加载完成后才显示成功提示
      toast.add({
        severity: 'success',
        summary: '刷新成功',
        detail: `应用信息已更新，共 ${totalApps.value} 个应用 (${selectedAppType.value === 'third_party' ? '第三方' : selectedAppType.value === 'system' ? '系统' : '全部'}应用)`,
        life: 2000
      })
    } else {
      // 服务未开启，提示用户是否启动
      console.log('服务未开启，提示用户是否启动')
      
      // 检查是否已经显示过对话框
      if (hasShownDialog.value) {
        console.log('对话框已显示过，忽略')
        return
      }
      
      hasShownDialog.value = true
      
      // 使用统一弹窗
      try {
        const confirmed = await showServiceDialog({
          header: '服务检查',
          title: '',
          message: '需要启动设备服务才能获取应用信息，是否启动？',
          icon: 'pi pi-exclamation-triangle',
          iconColor: '#f59e0b',
          actionLabel: '是',
          actionIcon: 'pi pi-check',
          actionClass: 'p-button-primary',
          action: async () => {
            console.log('用户选择启动服务')
            hasShownDialog.value = false // 重置标志
            
            try {
              // 启动服务
              console.log('启动设备服务')
              
              await invoke('start_device_service', {
                deviceId: props.deviceId
              })
              
              console.log('服务启动成功，开始加载应用信息')
              
              // 等待服务启动
              await new Promise(resolve => setTimeout(resolve, 2000))
              
              // 重新检查服务状态
              const isServiceHealthyAfterStart = await checkServiceHealthViaAPI()
              
              if (isServiceHealthyAfterStart) {
                // 服务启动成功，开始加载应用信息
                await loadAllApps()
                
                // 只有在所有应用都加载完成后才显示成功提示
                toast.add({
                  severity: 'success',
                  summary: '刷新成功',
                  detail: `服务已启动，应用信息已更新，共 ${totalApps.value} 个应用`,
                  life: 2000
                })
              } else {
                throw new Error('服务启动后仍不可用')
              }
            } catch (error) {
              console.error('服务启动失败:', error)
              toast.add({
                severity: 'error',
                summary: '服务启动失败',
                detail: error.toString(),
                life: 3000
              })
            }
          }
        })
        
        if (!confirmed) {
          console.log('用户选择取消服务启动')
          hasShownDialog.value = false // 重置标志
          toast.add({
            severity: 'info',
            summary: '取消刷新',
            detail: '用户取消了服务启动',
            life: 2000
          })
        }
        
        // 添加超时重置机制
        setTimeout(() => {
          if (hasShownDialog.value) {
            console.log('服务启动对话框超时，自动重置状态')
            hasShownDialog.value = false
          }
        }, 30000) // 30秒超时
        
      } catch (error) {
        console.error('服务启动对话框失败:', error)
        hasShownDialog.value = false
        toast.add({
          severity: 'error',
          summary: '操作失败',
          detail: '无法显示服务启动对话框',
          life: 3000
        })
      }
    }
  } catch (error) {
    console.error('检查APK和服务失败:', error)
    toast.add({
      severity: 'error',
      summary: '检查失败',
      detail: '无法检查APK安装和服务状态',
      life: 3000
    })
  }
}

// 类型切换（复选）- 移除自动刷新逻辑
const onTypeToggle = (type) => {
  if (type === 'third_party') {
    includeThirdParty.value = !includeThirdParty.value
  } else if (type === 'system') {
    includeSystem.value = !includeSystem.value
  }
  // 保证至少一个被选中
  if (!includeThirdParty.value && !includeSystem.value) {
    // 回退到之前未点击的那个
    if (type === 'third_party') includeSystem.value = true
    if (type === 'system') includeThirdParty.value = true
  }
  // 不再自动刷新，只在点击刷新按钮时执行
}

const copyToClipboard = async (text) => {
  try {
    await navigator.clipboard.writeText(text)
    toast.add({
      severity: 'success',
      summary: '复制成功',
      detail: `已复制: ${text}`,
      life: 2000
    })
  } catch (error) {
    // 降级方案：使用传统的复制方法
    const textArea = document.createElement('textarea')
    textArea.value = text
    document.body.appendChild(textArea)
    textArea.select()
    try {
      document.execCommand('copy')
      toast.add({
        severity: 'success',
        summary: '复制成功',
        detail: `已复制: ${text}`,
        life: 2000
      })
    } catch (fallbackError) {
      toast.add({
        severity: 'error',
        summary: '复制失败',
        detail: '无法复制到剪贴板',
        life: 3000
      })
    }
    document.body.removeChild(textArea)
  }
}

// 启动应用
const launchApp = async (app) => {
  try {
    app.launching = true
    
    let result
    if (app.launch_activity && app.launch_activity !== '未知') {
      // 使用包名+活动名启动
      result = await invoke('launch_app_with_activity', {
        deviceId: props.deviceId,
        packageName: app.package,
        activityName: app.launch_activity
      })
    } else {
      // 使用monkey启动
      result = await invoke('launch_app_with_monkey', {
        deviceId: props.deviceId,
        packageName: app.package
      })
    }
    
    if (result.success) {
      toast.add({
        severity: 'success',
        summary: '启动成功',
        detail: `应用 ${app.name} 已启动`,
        life: 3000
      })
    } else {
      throw new Error(result.error || '启动失败')
    }
  } catch (error) {
    console.error('启动应用失败:', error)
    toast.add({
      severity: 'error',
      summary: '启动失败',
      detail: `无法启动应用 ${app.name}: ${error.message}`,
      life: 5000
    })
  } finally {
    app.launching = false
  }
}

// 停止应用
const stopApp = async (app) => {
  try {
    app.stopping = true
    
    const result = await invoke('stop_app', {
      deviceId: props.deviceId,
      packageName: app.package
    })
    
    if (result.success) {
      toast.add({
        severity: 'success',
        summary: '停止成功',
        detail: `应用 ${app.name} 已停止`,
        life: 3000
      })
    } else {
      throw new Error(result.error || '停止失败')
    }
  } catch (error) {
    console.error('停止应用失败:', error)
    toast.add({
      severity: 'error',
      summary: '停止失败',
      detail: `无法停止应用 ${app.name}: ${error.message}`,
      life: 5000
    })
  } finally {
    app.stopping = false
  }
}

// 清空应用数据
const clearAppData = async (app) => {
  try {
    // 确认对话框
    const confirmed = await showServiceDialog({
      header: '确认清空数据',
      title: '',
      message: `确定要清空应用${app.name}的所有数据吗？此操作不可恢复！`,
      icon: 'pi pi-exclamation-triangle',
      iconColor: '#f59e0b',
      actionLabel: '确认清空',
      actionIcon: 'pi pi-trash',
      actionClass: 'p-button-danger',
      action: async () => {
        try {
          app.clearing = true
          
          const result = await invoke('clear_app_data', {
            deviceId: props.deviceId,
            packageName: app.package
          })
          
          if (result.success) {
            toast.add({
              severity: 'success',
              summary: '清空成功',
              detail: `应用 ${app.name} 的数据已清空`,
              life: 3000
            })
          } else {
            throw new Error(result.error || '清空失败')
          }
        } catch (error) {
          console.error('清空应用数据失败:', error)
          toast.add({
            severity: 'error',
            summary: '清空失败',
            detail: `无法清空应用 ${app.name} 的数据: ${error.message}`,
            life: 5000
          })
        } finally {
          app.clearing = false
        }
      }
    })
    
    if (!confirmed) {
      console.log('用户取消清空数据')
    }
  } catch (error) {
    console.error('清空应用数据失败:', error)
    toast.add({
      severity: 'error',
      summary: '清空失败',
      detail: `无法清空应用 ${app.name} 的数据: ${error.message}`,
      life: 5000
    })
  }
}

// 提取应用
const extractApp = async (app) => {
  try {
    app.extracting = true
    
    const result = await invoke('extract_app', {
      deviceId: props.deviceId,
      packageName: app.package,
      appName: app.name
    })
    
    console.log('提取应用结果:', result) // 添加调试信息
    
    if (result.success) {
      // 显示提取成功的弹窗
      await showServiceDialog({
        header: '提取成功',
        title: '',
        message: `应用 "${app.name}" 已成功提取到：\n${result.filePath}`,
        icon: 'pi pi-check-circle',
        iconColor: '#10b981',
        actionLabel: '打开文件夹',
        actionIcon: 'pi pi-folder-open',
        actionClass: 'p-button-primary',
        action: async () => {
          await invoke('open_folder', { folderPath: result.filePath })
        }
      })
    } else {
      throw new Error(result.error || '提取失败')
    }
  } catch (error) {
    console.error('提取应用失败:', error)
    toast.add({
      severity: 'error',
      summary: '提取失败',
      detail: `无法提取应用 ${app.name}: ${error.message}`,
      life: 5000
    })
  } finally {
    app.extracting = false
  }
}

// 步骤1: 检查并设置端口转发（简化版，不包含对话框）
const setupPortForwardIfNeeded = async () => {
  console.log('设置端口转发')
  
  try {
    // 直接设置端口转发，不显示对话框（对话框已在调用方处理）
    const port = await invoke('setup_port_forward', {
      deviceId: props.deviceId
    })
    
    console.log('端口转发设置成功:', port)
    return port
  } catch (error) {
    console.error('端口转发设置失败:', error)
    throw new Error(`端口转发设置失败: ${error}`)
  }
}


// 统一弹窗处理函数
const showServiceDialog = (config) => {
  return new Promise((resolve) => {
    if (serviceDialogVisible.value) {
      console.log('弹窗已打开，忽略重复请求')
      resolve(false)
      return
    }
    
    serviceDialogHeader.value = config.header || ''
    serviceDialogTitle.value = config.title || ''
    serviceDialogMessage.value = config.message || ''
    serviceDialogIcon.value = config.icon || 'pi pi-info-circle'
    serviceDialogIconColor.value = config.iconColor || '#3b82f6'
    serviceDialogActionLabel.value = config.actionLabel || '确认'
    serviceDialogActionIcon.value = config.actionIcon || 'pi pi-check'
    serviceDialogActionClass.value = config.actionClass || 'p-button-primary'
    serviceDialogAction.value = config.action || null
    
    serviceDialogResolve.value = resolve
    serviceDialogVisible.value = true
  })
}

const handleServiceDialogAccept = async () => {
  console.log('用户确认操作')
  serviceDialogLoading.value = true
  
  try {
    if (serviceDialogAction.value) {
      await serviceDialogAction.value()
    }
    serviceDialogVisible.value = false
    if (serviceDialogResolve.value) {
      serviceDialogResolve.value(true)
      serviceDialogResolve.value = null
    }
  } catch (error) {
    console.error('操作失败:', error)
    serviceDialogVisible.value = false
    if (serviceDialogResolve.value) {
      serviceDialogResolve.value(false)
      serviceDialogResolve.value = null
    }
  } finally {
    serviceDialogLoading.value = false
  }
}

const handleServiceDialogReject = () => {
  console.log('用户取消操作')
  serviceDialogLoading.value = false
  serviceDialogVisible.value = false
  if (serviceDialogResolve.value) {
    serviceDialogResolve.value(false)
    serviceDialogResolve.value = null
  }
}

const handleDialogHide = () => {
  console.log('用户主动关闭弹窗')
  serviceDialogLoading.value = false
  serviceDialogVisible.value = false
  if (serviceDialogResolve.value) {
    serviceDialogResolve.value(false)
    serviceDialogResolve.value = null
  }
}

onMounted(async () => {
  await getBasicInfo()
  // 预取包名列表（不触发详情加载）
  try {
    const thirdParty = await invoke('get_packages', { deviceId: props.deviceId, appType: 'third_party' })
    const systemPkgs = await invoke('get_packages', { deviceId: props.deviceId, appType: 'system' })
    // 仅预取，不渲染；后续刷新时按当前勾选计算目标集合
    window.__prefetchedPackages = {
      third_party: Array.isArray(thirdParty) ? thirdParty : [],
      system: Array.isArray(systemPkgs) ? systemPkgs : []
    }
  } catch (e) {
    console.warn('预取包名失败（不影响后续刷新）', e)
  }
})
</script>

<style scoped>
/* 统一弹窗样式 */
.p-dialog .p-dialog-header {
  font-size: 1rem !important;
}
.p-dialog .p-dialog-header .p-dialog-title {
  font-size: 1rem !important;
  font-weight: 600 !important;
}

/* 信息分组样式 */
.info-group {
  background: rgba(255, 255, 255, 0.6);
  border-radius: 12px;
  padding: 1.5rem;
  border: 1px solid rgba(226, 232, 240, 0.8);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.04);
  transition: all 0.3s ease;
  margin-bottom: 1.5rem;
  overflow: visible;
  position: relative;
  grid-column: 1 / -1; /* 占用整行，像电池信息卡片一样 */
  /* 设置高度与导航栏保持一致 */
  height: calc(100vh - 90px);
  overflow-y: auto;
}

.info-group:hover {
  border-color: var(--theme-primary-alpha-30);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.08);
}

.info-group:last-child {
  margin-bottom: 0;
}

.group-title {
  font-size: 1rem;
  font-weight: 600;
  color: var(--theme-primary);
  margin-bottom: 1.25rem;
  padding-bottom: 0.75rem;
  border-bottom: 2px solid var(--theme-primary-alpha-20);
  position: sticky;
  top: 0;
  z-index: 10;
  background: rgba(248, 250, 252, 0.5);
  backdrop-filter: blur(10px);
  display: flex;
  align-items: center;
  gap: 0.5rem;
  cursor: default;
}

.group-title::before {
  content: '';
  position: absolute;
  bottom: -2px;
  left: 0;
  width: 40px;
  height: 2px;
  background: var(--theme-primary);
  border-radius: 1px;
}

/* 应用信息卡片的进度条宽度 */
.app-info-group .group-title::before {
  content: '';
  position: absolute;
  bottom: -2px;
  left: 0;
  width: 80%; /* 应用信息 - 80% */
  height: 2px;
  background: var(--theme-primary);
  border-radius: 1px;
}


.app-info-content {
  overflow-y: auto;
  height: calc(100% - 80px); /* 减去标题高度 */
}

.info-items-container {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.info-item {
  display: flex;
  align-items: center;
  padding: 0.75rem;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.5);
  border: 1px solid rgba(226, 232, 240, 0.6);
  transition: all 0.2s ease;
  gap: 1rem;
  position: relative;
}

.info-item-full {
  width: 100%;
}

.info-item:hover {
  background: rgba(255, 255, 255, 0.8);
  border-color: var(--theme-primary-alpha-20);
  transform: translateX(2px);
}

.label {
  flex-shrink: 0;
  font-weight: 600;
  color: #475569;
  font-size: 0.9rem;
  cursor: default;
  min-width: 100px;
  text-align: left;
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.label::before {
  content: '•';
  color: var(--theme-primary);
  font-size: 1.2rem;
  opacity: 0.7;
}

.value-container {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  flex: 1;
  position: relative;
  padding-right: 4rem;
  min-width: 0;
}

.action-buttons {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  position: absolute;
  right: 0;
  z-index: 1;
  opacity: 0;
  transition: all 0.2s ease;
  flex-shrink: 0;
}

.info-item:hover .action-buttons {
  opacity: 1;
}

.action-btn {
  padding: 0.25rem !important;
  width: 1.5rem !important;
  height: 1.5rem !important;
  min-width: 1.5rem !important;
  background: transparent !important;
  border: none !important;
  box-shadow: none !important;
  border-radius: 0 !important;
  color: var(--theme-primary) !important;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  flex-shrink: 0;
}

.action-btn:hover {
  background: transparent !important;
  color: var(--theme-primary-dark) !important;
  border: none !important;
  transform: translateY(-1px);
  box-shadow: 0 2px 8px var(--theme-primary-alpha-15);
}

.action-btn:focus {
  background: transparent !important;
  box-shadow: none !important;
  border: none !important;
}

.action-btn.spinning .pi-refresh {
  animation: spin 1s linear infinite;
}

.value {
  color: #0f172a;
  font-weight: 500;
  font-size: 0.9rem;
  cursor: default;
  line-height: 1.4;
}

.value-long {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 100%;
}

/* 深色模式样式 */
.dark-theme .info-group {
  background: rgba(30, 41, 59, 0.6);
  border: 1px solid rgba(51, 65, 85, 0.8);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
  grid-column: 1 / -1; /* 确保深色模式下也占用整行 */
}

.dark-theme .info-group:hover {
  border-color: rgba(37, 99, 235, 0.5);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
}

.dark-theme .group-title {
  color: #60a5fa;
  border-bottom: 2px solid rgba(37, 99, 235, 0.3);
  background: rgba(30, 41, 59, 0.6);
}

.dark-theme .group-title::before {
  background: #60a5fa;
}

.dark-theme .group-title i {
  color: #60a5fa !important;
}

/* 深色模式下的应用列表标题 */
.dark-theme .app-list-header {
  background: rgba(30, 41, 59, 0.95);
}

.dark-theme .info-item {
  background: rgba(15, 23, 42, 0.5);
  border: 1px solid rgba(51, 65, 85, 0.6);
}

.dark-theme .info-item:hover {
  background: rgba(15, 23, 42, 0.8);
  border-color: rgba(37, 99, 235, 0.3);
}

.dark-theme .label {
  color: #cbd5e1;
}

.dark-theme .label::before {
  color: #60a5fa;
}

.dark-theme .value {
  color: #f8fafc;
}

.dark-theme .action-btn {
  color: #60a5fa !important;
}

.dark-theme .action-btn:hover {
  color: #93c5fd !important;
  background: transparent !important;
  transform: translateY(-1px);
  box-shadow: 0 2px 8px rgba(96, 165, 250, 0.15);
}


/* 应用列表样式 */
.app-list-container {
  padding: 0.5rem 0 0 0;
  margin-top: 1rem;
  border-top: 1px solid var(--theme-primary-alpha-10);
  overflow: visible;
  position: relative;
}

.app-list-header {
  position: sticky;
  top: 0;
  z-index: 5;
  background: rgba(248, 250, 252, 0.5);
  backdrop-filter: blur(10px);
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 0.5rem;
  height: 41px;
  padding: 0.5rem 0;
}

.list-title {
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--theme-primary);
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.list-title::before {
  content: '';
  width: 4px;
  height: 16px;
  background: var(--theme-primary);
  border-radius: 2px;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.list-count {
  font-size: 0.8rem;
  color: var(--theme-primary-alpha-60);
  cursor: default;
  transition: color 0.2s ease;
}

.list-count:hover {
  color: var(--theme-primary);
}

/* 搜索框样式 */
.search-container {
  position: relative;
  margin: 0.25rem 0 0.5rem 0;
}

.app-type-selector {
  margin: 0.75rem 0;
  padding: 0.75rem;
  background: var(--theme-surface);
  border-radius: 8px;
  border: 1px solid var(--theme-border);
}

.selector-label {
  font-weight: 500;
  color: var(--theme-text);
  margin-right: 1rem;
}

.app-type-selector.inline { padding: 0.4rem 0.6rem; }
.checkbox-group { 
  display: flex; 
  gap: 1rem; 
  align-items: center;
  padding: 0.5rem;
  border-radius: 6px;
  background: rgba(255, 255, 255, 0.05);
  border: 1px solid rgba(255, 255, 255, 0.1);
}

/* 深色模式下的checkbox-group样式 */
.dark-theme .checkbox-group {
  background: transparent;
  border: none;
}

/* 亮色模式下的checkbox-group样式 */
.light-theme .checkbox-group {
  background: rgba(0, 0, 0, 0.02);
  border: 1px solid rgba(0, 0, 0, 0.08);
}
.checkbox-item { 
  display: flex; 
  align-items: center; 
  gap: 0.4rem; 
  cursor: pointer;
  font-size: 0.8rem;
}
.checkbox-item input[type="checkbox"] { 
  margin: 0; 
  accent-color: var(--theme-primary);
  width: 16px;
  height: 16px;
  cursor: pointer;
}
.checkbox-item:hover { color: var(--theme-primary); }

/* 深色模式下的checkbox样式 */
.dark-theme .checkbox-item {
  color: #f1f5f9;
  font-size: 0.75rem;
}

.dark-theme .checkbox-item input[type="checkbox"] {
  accent-color: #60a5fa;
  background-color: #1e293b;
  border: 1px solid #475569;
  border-radius: 3px;
}

.dark-theme .checkbox-item:hover {
  color: #60a5fa;
}

/* 亮色模式下的checkbox样式 */
.light-theme .checkbox-item {
  color: #1e293b;
  font-size: 0.75rem !important;
  font-weight: normal;
}

.light-theme .checkbox-item input[type="checkbox"] {
  accent-color: #3b82f6;
  background-color: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 3px;
}

.light-theme .checkbox-item:hover {
  color: #3b82f6;
}

.search-input {
  width: 100%;
  padding: 0.6rem 2.5rem 0.6rem 2.5rem;
  border: 1px solid rgba(226, 232, 240, 0.8);
  border-radius: 8px;
  font-size: 0.85rem;
  color: #0f172a;
  background: rgba(255, 255, 255, 0.7);
  transition: all 0.2s ease;
  outline: none;
}

.search-input:focus {
  border-color: var(--theme-primary);
  background: rgba(255, 255, 255, 1);
  box-shadow: 0 0 0 3px var(--theme-primary-alpha-10);
}

.search-input::placeholder {
  color: #94a3b8;
}

.search-icon {
  position: absolute;
  left: 0.75rem;
  top: 50%;
  transform: translateY(-50%);
  color: var(--theme-primary-alpha-60);
  font-size: 0.9rem;
  pointer-events: none;
}

.clear-icon {
  position: absolute;
  right: 0.75rem;
  top: 50%;
  transform: translateY(-50%);
  color: #94a3b8;
  font-size: 0.9rem;
  cursor: pointer;
  transition: all 0.2s ease;
  padding: 0.25rem;
}

.clear-icon:hover {
  color: var(--theme-primary);
  transform: translateY(-50%) scale(1.1);
}

/* 搜索建议下拉框样式 */
.search-suggestions {
  position: absolute;
  top: 100%;
  left: 0;
  right: 0;
  background: var(--theme-surface);
  border: 2px solid var(--theme-border);
  border-radius: 8px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);
  z-index: 1000;
  max-height: 300px;
  overflow-y: auto;
  backdrop-filter: blur(12px);
  margin-top: 4px;
}

.suggestion-item {
  padding: 0.75rem;
  border-bottom: 1px solid var(--theme-border);
  cursor: pointer;
  transition: all 0.2s ease;
  display: flex;
  justify-content: space-between;
  align-items: center;
  position: relative;
}

.suggestion-item::before {
  content: '';
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  width: 3px;
  background: var(--theme-primary);
  opacity: 0;
  transition: opacity 0.2s ease;
}

.suggestion-item:hover::before,
.suggestion-item.active::before {
  opacity: 1;
}

.suggestion-item:last-child {
  border-bottom: none;
}

.suggestion-item:hover,
.suggestion-item.active {
  background: var(--theme-primary-alpha-10);
}

.suggestion-content {
  flex: 1;
}

.suggestion-name {
  font-weight: 500;
  color: var(--theme-text);
  margin-bottom: 0.25rem;
}

.suggestion-package {
  font-size: 0.8rem;
  color: var(--theme-text-400);
}

.suggestion-type {
  margin-left: 0.75rem;
}

.system-badge,
.user-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.25rem 0.5rem;
  border-radius: 4px;
  font-size: 0.75rem;
  font-weight: 500;
}

.system-badge {
  background: rgba(239, 68, 68, 0.1);
  color: #dc2626;
}

.user-badge {
  background: rgba(34, 197, 94, 0.1);
  color: #16a34a;
}

/* 暗色主题下的搜索建议样式 */
.dark-theme .search-suggestions {
  background: rgba(15, 23, 42, 0.9) !important;
  border-color: #475569 !important;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.6) !important;
  backdrop-filter: blur(12px) !important;
}

.dark-theme .suggestion-item {
  border-bottom-color: #334155;
}

.dark-theme .suggestion-item:hover,
.dark-theme .suggestion-item.active {
  background: rgba(59, 130, 246, 0.2) !important;
}

.dark-theme .suggestion-name {
  color: #f8fafc !important;
  font-weight: 600;
}

.dark-theme .suggestion-package {
  color: #cbd5e1 !important;
}

/* 亮色主题下的搜索建议样式 */
.light-theme .search-suggestions {
  background: rgba(255, 255, 255, 0.9) !important;
  border-color: #cbd5e1 !important;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2) !important;
  backdrop-filter: blur(12px) !important;
}

.light-theme .suggestion-item {
  border-bottom-color: #e2e8f0;
}

.light-theme .suggestion-item:hover,
.light-theme .suggestion-item.active {
  background: rgba(59, 130, 246, 0.12) !important;
}

.light-theme .suggestion-name {
  color: #0f172a !important;
  font-weight: 600;
}

.light-theme .suggestion-package {
  color: #475569 !important;
}

.app-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  margin-bottom: 1rem;
}

/* 应用列表项 */
.app-list-item {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  padding: 1rem;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.5);
  border: 1px solid rgba(226, 232, 240, 0.6);
  transition: all 0.2s ease;
  position: relative;
}

.app-list-item:hover {
  background: rgba(255, 255, 255, 0.9);
  border-color: var(--theme-primary-alpha-30);
  box-shadow: 0 2px 8px var(--theme-primary-alpha-10);
}

/* 应用头部区域 */
.app-header-section {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  width: 100%;
}

.app-main-info {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  flex: 1;
  min-width: 0;
}

.app-index {
  width: 28px;
  height: 28px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--theme-primary-alpha-10);
  color: var(--theme-primary);
  border-radius: 50%;
  font-size: 0.8rem;
  font-weight: 600;
  flex-shrink: 0;
  cursor: default;
}

.app-icon {
  width: 48px;
  height: 48px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(255, 255, 255, 0.8);
  border-radius: 10px;
  color: var(--theme-primary);
  flex-shrink: 0;
  overflow: hidden;
  border: 1px solid rgba(226, 232, 240, 0.8);
  cursor: default;
}

.app-icon-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  border-radius: 10px;
}

.app-icon i {
  font-size: 1.5rem;
}

/* 应用标题区域 */
.app-title-section {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 0.35rem;
}

.app-title-line {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-wrap: wrap;
  /* margin-bottom: 0.25rem; */
  justify-content: space-between;
  width: 100%;
}

.app-name {
  font-size: 1rem;
  font-weight: 600;
  color: #0f172a;
  flex-shrink: 0;
  cursor: default;
}

/* 徽章样式 */
.system-badge,
.user-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  font-size: 0.7rem;
  padding: 0.2rem 0.5rem;
  border-radius: 12px;
  font-weight: 500;
  flex-shrink: 0;
  white-space: nowrap;
  transition: all 0.2s ease;
  cursor: default;
}

.system-badge {
  background: rgba(239, 68, 68, 0.1);
  color: #dc2626;
  border: 1px solid rgba(239, 68, 68, 0.2);
}

.user-badge {
  background: rgba(59, 130, 246, 0.1);
  color: #2563eb;
  border: 1px solid rgba(59, 130, 246, 0.2);
}

.system-badge i,
.user-badge i {
  font-size: 0.65rem;
}

/* 版本信息行 */
.app-version-line {
  display: flex;
  align-items: center;
  gap: 0.35rem;
  font-size: 0.75rem;
  color: #64748b;
  cursor: default;
}

.app-version-line i {
  font-size: 0.7rem;
  color: var(--theme-primary-alpha-60);
}

/* 应用信息区域 */
.app-info-section {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding-left: 3.5rem; /* 与图标对齐 */
}

.app-info-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.5rem 0.75rem;
  background: rgba(248, 250, 252, 0.5);
  border-radius: 6px;
  border: 1px solid rgba(226, 232, 240, 0.6);
  position: relative;
  transition: all 0.2s ease;
}

.app-info-row:hover {
  background: rgba(248, 250, 252, 0.9);
  border-color: var(--theme-primary-alpha-20);
}

.app-info-label {
  font-size: 0.75rem;
  font-weight: 600;
  color: #64748b;
  min-width: 80px;
  flex-shrink: 0;
  cursor: default;
}

.app-info-value {
  flex: 1;
  font-size: 0.9rem;
  font-weight: 500;
  color: #0f172a;
  word-break: break-all;
  line-height: 1.5;
  padding-right: 2.5rem;
  cursor: default;
}

.app-copy-btn {
  opacity: 0;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  padding: 0.35rem !important;
  width: 2rem !important;
  height: 2rem !important;
  min-width: 2rem !important;
  background: transparent !important;
  border: none !important;
  box-shadow: none !important;
  border-radius: 0 !important;
  color: var(--theme-primary) !important;
  position: absolute;
  right: 0.5rem;
  top: 60%;
  transform: translateY(-50%);
}

.app-info-row:hover .app-copy-btn {
  opacity: 1;
}

.app-copy-btn:hover {
  background: transparent !important;
  color: var(--theme-primary-dark) !important;
  border: none !important;
  transform: translateY(-50%) scale(1.1);
  box-shadow: 0 2px 8px var(--theme-primary-alpha-15);
}

.app-copy-btn:focus {
  background: transparent !important;
  box-shadow: none !important;
  border: none !important;
}

/* 头部操作按钮区域样式 */
.app-header-actions {
  display: flex;
  align-items: center;
  flex-shrink: 0;
  margin-left: auto;
}

.action-buttons-grid {
  display: flex;
  flex-direction: row;
  gap: 0.3rem;
  flex-wrap: wrap;
}

.header-action-btn {
  width: auto !important;
  max-height: 31px !important;
  border-radius: 4px !important;
  border: 1px solid transparent !important;
  transition: all 0.2s ease !important;
  position: relative;
  overflow: hidden;
  display: flex !important;
  align-items: center !important;
  justify-content: center !important;
  font-size: 0.6rem !important;
  font-weight: 500 !important;
  background: transparent !important;
  box-shadow: none !important;
  padding: 0.15rem 0.4rem !important;
  gap: 0.15rem !important;
  white-space: nowrap !important;
  min-width: 50px !important;
}

/* 强制显示PrimeVue按钮图标 */
.header-action-btn .p-button-icon {
  margin: 0 !important;
  font-size: 0.6rem !important;
  display: inline-block !important;
  width: auto !important;
  height: auto !important;
  visibility: visible !important;
  opacity: 1 !important;
}

.header-action-btn .p-button-label {
  font-size: 0.6rem !important;
  font-weight: 500 !important;
  display: inline-block !important;
  margin: 0 !important;
}

/* 确保图标在按钮内正确显示 */
.header-action-btn i {
  font-size: 0.6rem !important;
  margin-right: 0.15rem !important;
  display: inline-block !important;
}

.header-action-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.header-action-btn:not(:disabled):hover {
  transform: translateY(-1px);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.15);
}

/* 启动按钮样式 */
.launch-btn {
  background: rgba(34, 197, 94, 0.1) !important;
  color: #16a34a !important;
  border: 1px solid rgba(34, 197, 94, 0.2) !important;
}

.launch-btn:hover:not(:disabled) {
  background: rgba(34, 197, 94, 0.15) !important;
  border-color: rgba(34, 197, 94, 0.3) !important;
  color: #16a34a !important;
}

/* 停止按钮样式 */
.stop-btn {
  background: rgba(239, 68, 68, 0.1) !important;
  color: #dc2626 !important;
  border: 1px solid rgba(239, 68, 68, 0.2) !important;
}

.stop-btn:hover:not(:disabled) {
  background: rgba(239, 68, 68, 0.15) !important;
  border-color: rgba(239, 68, 68, 0.3) !important;
  color: #dc2626 !important;
}

/* 清空按钮样式 */
.clear-btn {
  background: rgba(245, 158, 11, 0.1) !important;
  color: #d97706 !important;
  border: 1px solid rgba(245, 158, 11, 0.2) !important;
}

.clear-btn:hover:not(:disabled) {
  background: rgba(245, 158, 11, 0.15) !important;
  border-color: rgba(245, 158, 11, 0.3) !important;
  color: #d97706 !important;
}

/* 提取按钮样式 */
.extract-btn {
  background: rgba(59, 130, 246, 0.1) !important;
  color: #2563eb !important;
  border: 1px solid rgba(59, 130, 246, 0.2) !important;
}

.extract-btn:hover:not(:disabled) {
  background: rgba(59, 130, 246, 0.15) !important;
  border-color: rgba(59, 130, 246, 0.3) !important;
  color: #2563eb !important;
}

/* 加载中容器 */
.loading-container {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2rem;
  color: var(--theme-primary);
}

.loading-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1rem;
  width: 100%;
  max-width: 400px;
}

.loading-container i {
  font-size: 1.5rem;
  margin-bottom: 0.5rem;
}

.loading-text {
  font-size: 0.9rem;
  color: #475569;
  font-weight: 500;
}

.progress-bar-container {
  width: 100%;
  height: 8px;
  background: rgba(226, 232, 240, 0.5);
  border-radius: 4px;
  overflow: hidden;
  position: relative;
}

.progress-bar-fill {
  height: 100%;
  background: linear-gradient(90deg, var(--theme-primary), var(--theme-primary-dark));
  border-radius: 4px;
  transition: width 0.3s ease;
  box-shadow: 0 0 8px var(--theme-primary-alpha-30);
}

.progress-text {
  font-size: 0.85rem;
  color: #64748b;
  font-weight: 600;
}

/* 骨架屏容器 */
.skeleton-container {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding: 1rem 0;
}

.skeleton-item {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.75rem;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.3);
  border: 1px solid rgba(226, 232, 240, 0.4);
}

.skeleton-index {
  width: 30px;
  height: 20px;
  background: linear-gradient(90deg, rgba(226, 232, 240, 0.4) 25%, rgba(226, 232, 240, 0.6) 50%, rgba(226, 232, 240, 0.4) 75%);
  background-size: 200% 100%;
  animation: skeleton-loading 1.5s infinite;
  border-radius: 4px;
}

.skeleton-icon {
  width: 48px;
  height: 48px;
  background: linear-gradient(90deg, rgba(226, 232, 240, 0.4) 25%, rgba(226, 232, 240, 0.6) 50%, rgba(226, 232, 240, 0.4) 75%);
  background-size: 200% 100%;
  animation: skeleton-loading 1.5s infinite;
  border-radius: 8px;
  flex-shrink: 0;
}

.skeleton-details {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.skeleton-name {
  width: 40%;
  height: 18px;
  background: linear-gradient(90deg, rgba(226, 232, 240, 0.4) 25%, rgba(226, 232, 240, 0.6) 50%, rgba(226, 232, 240, 0.4) 75%);
  background-size: 200% 100%;
  animation: skeleton-loading 1.5s infinite;
  border-radius: 4px;
}

.skeleton-meta {
  width: 60%;
  height: 14px;
  background: linear-gradient(90deg, rgba(226, 232, 240, 0.4) 25%, rgba(226, 232, 240, 0.6) 50%, rgba(226, 232, 240, 0.4) 75%);
  background-size: 200% 100%;
  animation: skeleton-loading 1.5s infinite;
  border-radius: 4px;
}

.skeleton-activity {
  width: 80%;
  height: 14px;
  background: linear-gradient(90deg, rgba(226, 232, 240, 0.4) 25%, rgba(226, 232, 240, 0.6) 50%, rgba(226, 232, 240, 0.4) 75%);
  background-size: 200% 100%;
  animation: skeleton-loading 1.5s infinite;
  border-radius: 4px;
}

@keyframes skeleton-loading {
  0% {
    background-position: 200% 0;
  }
  100% {
    background-position: -200% 0;
  }
}

.empty-hint {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 2rem 1rem;
  color: #94a3b8;
  font-size: 0.9rem;
  text-align: center;
}

.empty-hint i {
  font-size: 1.1rem;
}

/* 分页控件 */
.pagination {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.5rem;
  padding: 1rem 0 0.5rem 0;
  border-top: 1px solid var(--theme-primary-alpha-10);
}

.page-btn {
  width: 32px;
  height: 32px;
  border-radius: 6px;
  border: 1px solid var(--theme-primary-alpha-20);
  background: transparent;
  color: var(--theme-primary);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: all 0.2s ease;
  padding: 0;
  font-size: 0.9rem;
}

.page-btn:hover:not(:disabled) {
  background: var(--theme-primary-alpha-10);
  border-color: var(--theme-primary-alpha-40);
  transform: translateY(-1px);
}

.page-btn:disabled {
  opacity: 0.3;
  cursor: not-allowed;
}

.page-info {
  padding: 0 0.75rem;
  font-size: 0.9rem;
  color: #475569;
  font-weight: 500;
  min-width: 80px;
  text-align: center;
}

/* 深色模式下的应用列表 */
.dark-theme .app-list-container {
  border-top: 1px solid rgba(37, 99, 235, 0.2);
}

.dark-theme .list-title {
  color: #60a5fa !important;
}

.dark-theme .list-title::before {
  background: #60a5fa;
}

.dark-theme .list-count {
  color: #94a3b8;
}

.dark-theme .list-count:hover {
  color: #60a5fa;
}

/* 深色模式搜索框样式 */
.dark-theme .search-input {
  background: rgba(30, 41, 59, 0.7);
  border: 1px solid rgba(51, 65, 85, 0.8);
  color: #f8fafc;
}

.dark-theme .search-input:focus {
  background: rgba(30, 41, 59, 1);
  border-color: #60a5fa;
  box-shadow: 0 0 0 3px rgba(96, 165, 250, 0.15);
}

.dark-theme .search-input::placeholder {
  color: #64748b;
}

.dark-theme .search-icon {
  color: #60a5fa;
}

.dark-theme .clear-icon {
  color: #94a3b8;
}

.dark-theme .clear-icon:hover {
  color: #60a5fa;
}

.dark-theme .app-list-item {
  background: rgba(15, 23, 42, 0.5);
  border: 1px solid rgba(51, 65, 85, 0.6);
}

.dark-theme .app-list-item:hover {
  background: rgba(15, 23, 42, 0.8);
  border-color: rgba(37, 99, 235, 0.4);
  box-shadow: 0 2px 8px rgba(96, 165, 250, 0.1);
}

.dark-theme .app-index {
  background: rgba(37, 99, 235, 0.2);
  color: #60a5fa;
}

.dark-theme .app-icon {
  background: rgba(30, 41, 59, 0.8);
  border: 1px solid rgba(51, 65, 85, 0.8);
  color: #60a5fa;
}

.dark-theme .app-name {
  color: #f8fafc;
}

/* 深色模式徽章样式 */
.dark-theme .system-badge {
  background: rgba(239, 68, 68, 0.15);
  color: #fca5a5;
  border: 1px solid rgba(239, 68, 68, 0.3);
}

.dark-theme .user-badge {
  background: rgba(59, 130, 246, 0.15);
  color: #93c5fd;
  border: 1px solid rgba(59, 130, 246, 0.3);
}

.dark-theme .app-version-line {
  color: #94a3b8;
}

.dark-theme .app-version-line i {
  color: #60a5fa;
}

/* 深色模式应用信息区域 */
.dark-theme .app-info-row {
  background: rgba(30, 41, 59, 0.5);
  border: 1px solid rgba(51, 65, 85, 0.6);
}

.dark-theme .app-info-row:hover {
  background: rgba(30, 41, 59, 0.8);
  border-color: rgba(37, 99, 235, 0.3);
}

.dark-theme .app-info-label {
  color: #94a3b8;
}

.dark-theme .app-info-value {
  color: #f8fafc;
}

.dark-theme .app-copy-btn {
  color: #60a5fa !important;
}

.dark-theme .app-copy-btn:hover {
  color: #93c5fd !important;
  background: transparent !important;
  transform: translateY(-50%) scale(1.1);
  box-shadow: 0 2px 8px rgba(96, 165, 250, 0.15);
}

/* 深色模式下的头部操作按钮样式 */
.dark-theme .header-action-btn:not(:disabled):hover {
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);
}

.dark-theme .launch-btn {
  background: rgba(34, 197, 94, 0.15) !important;
  color: #34d399 !important;
  border: 1px solid rgba(34, 197, 94, 0.3) !important;
}

.dark-theme .launch-btn:hover:not(:disabled) {
  background: rgba(34, 197, 94, 0.2) !important;
  border-color: rgba(34, 197, 94, 0.4) !important;
  color: #34d399 !important;
}

.dark-theme .stop-btn {
  background: rgba(239, 68, 68, 0.15) !important;
  color: #f87171 !important;
  border: 1px solid rgba(239, 68, 68, 0.3) !important;
}

.dark-theme .stop-btn:hover:not(:disabled) {
  background: rgba(239, 68, 68, 0.2) !important;
  border-color: rgba(239, 68, 68, 0.4) !important;
  color: #f87171 !important;
}

.dark-theme .clear-btn {
  background: rgba(245, 158, 11, 0.15) !important;
  color: #fbbf24 !important;
  border: 1px solid rgba(245, 158, 11, 0.3) !important;
}

.dark-theme .clear-btn:hover:not(:disabled) {
  background: rgba(245, 158, 11, 0.2) !important;
  border-color: rgba(245, 158, 11, 0.4) !important;
  color: #fbbf24 !important;
}

.dark-theme .extract-btn {
  background: rgba(59, 130, 246, 0.15) !important;
  color: #93c5fd !important;
  border: 1px solid rgba(59, 130, 246, 0.3) !important;
}

.dark-theme .extract-btn:hover:not(:disabled) {
  background: rgba(59, 130, 246, 0.2) !important;
  border-color: rgba(59, 130, 246, 0.4) !important;
  color: #93c5fd !important;
}

.dark-theme .loading-container {
  color: #60a5fa;
}

.dark-theme .loading-text {
  color: #cbd5e1;
}

.dark-theme .progress-bar-container {
  background: rgba(51, 65, 85, 0.5);
}

.dark-theme .progress-bar-fill {
  background: linear-gradient(90deg, #60a5fa, #3b82f6);
  box-shadow: 0 0 8px rgba(96, 165, 250, 0.3);
}

.dark-theme .progress-text {
  color: #94a3b8;
}

.dark-theme .skeleton-item {
  background: rgba(15, 23, 42, 0.3);
  border-color: rgba(51, 65, 85, 0.4);
}

.dark-theme .skeleton-index,
.dark-theme .skeleton-icon,
.dark-theme .skeleton-name,
.dark-theme .skeleton-meta,
.dark-theme .skeleton-activity {
  background: linear-gradient(90deg, rgba(51, 65, 85, 0.4) 25%, rgba(51, 65, 85, 0.6) 50%, rgba(51, 65, 85, 0.4) 75%);
  background-size: 200% 100%;
}

.dark-theme .empty-hint {
  color: #64748b;
}

.dark-theme .page-btn {
  border-color: rgba(37, 99, 235, 0.3);
  color: #60a5fa;
}

.dark-theme .page-btn:hover:not(:disabled) {
  background: rgba(37, 99, 235, 0.15);
  border-color: rgba(37, 99, 235, 0.5);
}

.dark-theme .page-info {
  color: #cbd5e1;
}

.dark-theme .pagination {
  border-top-color: rgba(37, 99, 235, 0.2);
}

.dark-theme .value-long {
  color: #f8fafc;
}

/* 响应式优化 */
@media (max-width: 768px) {
  .app-header-section {
    flex-direction: column;
    align-items: stretch;
    gap: 0.75rem;
  }
  
  .app-main-info {
    justify-content: center;
  }
  
  .app-title-line {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.3rem;
  }
  
  .app-header-actions {
    margin-left: 0;
    width: 100%;
    justify-content: flex-end;
  }
  
  .header-action-btn {
    height: 28px !important;
    font-size: 0.55rem !important;
    padding: 0.1rem 0.3rem !important;
    min-width: 45px !important;
  }
  
  .header-action-btn .p-button-icon {
    font-size: 0.55rem !important;
  }
  
  .header-action-btn .p-button-label {
    font-size: 0.55rem !important;
  }
}

@media (max-width: 480px) {
  .app-header-section {
    gap: 0.5rem;
  }
  
  .app-title-line {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.25rem;
  }
  
  .app-header-actions {
    margin-left: 0;
    width: 100%;
    justify-content: flex-end;
  }
  
  .action-buttons-grid {
    flex-direction: row;
    gap: 0.2rem;
    max-width: none;
    justify-content: flex-end;
  }
  
  .header-action-btn {
    height: 25px !important;
    font-size: 0.5rem !important;
    padding: 0.08rem 0.25rem !important;
    min-width: 40px !important;
  }
  
  .header-action-btn .p-button-icon {
    font-size: 0.5rem !important;
  }
  
  .header-action-btn .p-button-label {
    font-size: 0.5rem !important;
  }
}
</style>


