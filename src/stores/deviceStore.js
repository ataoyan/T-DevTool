import { defineStore } from 'pinia'
import { invoke } from '@tauri-apps/api/tauri'

export const useDeviceStore = defineStore('device', {
  state: () => ({
    devices: [],
    selectedDevice: null,
    loading: false,
    error: null,
    autoRefresh: false,
    refreshInterval: 5000, // 5秒
    refreshTimer: null,
    lastRefreshTime: null // 记录最后刷新时间
  }),

  getters: {
    connectedDevices: (state) => state.devices,
    hasDevices: (state) => state.devices.length > 0
  },

  actions: {
    async loadDevices() {
      this.loading = true
      this.error = null
      
      try {
        console.log('开始加载设备列表...')
        // 运行环境检查：若非 Tauri 环境，则直接返回空列表，避免永久 loading
        const isTauri = typeof window !== 'undefined' && !!window.__TAURI__
        if (!isTauri) {
          console.warn('当前非 Tauri 环境，跳过设备检测')
          this.devices = []
          return
        }

        // 超时保护，避免后端长时间无响应导致界面卡在加载
        const withTimeout = (promise, ms) => {
          return Promise.race([
            promise,
            new Promise((_, reject) => setTimeout(() => reject(new Error(`设备检测超时（>${ms}ms）`)), ms))
          ])
        }

        const devices = await withTimeout(invoke('get_connected_devices'), 10000)
        console.log('设备列表加载成功:', devices)
        console.log('加载设备数据:', devices)
        this.devices = devices || []
        this.lastRefreshTime = Date.now() // 更新刷新时间
      } catch (error) {
        this.error = error.toString()
        console.error('加载设备列表失败:', error)
      } finally {
        this.loading = false
        console.log('设备列表加载完成，loading状态:', this.loading)
      }
    },

    async refreshDeviceInfo(deviceId) {
      try {
        const deviceInfo = await invoke('refresh_device_info', { deviceId })
        const index = this.devices.findIndex(d => d.id === deviceId)
        if (index !== -1) {
          this.devices[index] = deviceInfo
        }
        
        this.lastRefreshTime = Date.now() // 更新刷新时间
        
        // 自动检查并设置端口转发（无感操作）
        try {
          await this.setupPortForwardSilently(deviceId)
          console.log('设备刷新时端口转发检查完成')
        } catch (error) {
          console.log('端口转发设置失败，但不影响设备刷新:', error)
        }
        
        return deviceInfo
      } catch (error) {
        console.error('刷新设备信息失败:', error)
        throw error
      }
    },

    updateDeviceBatteryInfo(deviceId, batteryInfo) {
      const index = this.devices.findIndex(d => d.id === deviceId)
      if (index !== -1) {
        // 创建新对象以触发响应式更新
        this.devices[index] = {
          ...this.devices[index],
          ...batteryInfo
        }
      }
    },

    async takeScreenshot(deviceId) {
      try {
        const result = await invoke('take_screenshot', { deviceId })
        if (result.success) {
          return result.data
        } else {
          throw new Error(result.error || '截图失败')
        }
      } catch (error) {
        console.error('截图失败:', error)
        throw error
      }
    },

    async updateDeviceName(deviceId, newName) {
      try {
        await invoke('update_device_name', { deviceId, newName })
        const device = this.devices.find(d => d.id === deviceId)
        if (device) {
          device.name = newName
        }
      } catch (error) {
        console.error('更新设备名称失败:', error)
        throw error
      }
    },

    selectDevice(device) {
      this.selectedDevice = device
    },

    clearSelection() {
      this.selectedDevice = null
    },

    setAutoRefresh(enabled) {
      this.autoRefresh = enabled
      if (enabled) {
        this.startAutoRefresh()
      } else {
        this.stopAutoRefresh()
      }
    },

    startAutoRefresh() {
      this.stopAutoRefresh()
      this.refreshTimer = setInterval(() => {
        if (this.selectedDevice) {
          this.refreshDeviceInfo(this.selectedDevice.id)
        } else {
          this.loadDevices()
        }
      }, this.refreshInterval)
    },

    stopAutoRefresh() {
      if (this.refreshTimer) {
        clearInterval(this.refreshTimer)
        this.refreshTimer = null
      }
    },

    setRefreshInterval(interval) {
      this.refreshInterval = interval
      if (this.autoRefresh) {
        this.startAutoRefresh()
      }
    },

    // 无感的端口转发设置（用于设备刷新时自动设置）
    async setupPortForwardSilently(deviceId) {
      console.log('无感检查端口转发状态，设备ID:', deviceId)
      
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
  }
})