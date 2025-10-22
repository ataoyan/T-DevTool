<template>
  <div class="theme-selector">
    <Button 
      icon="pi pi-palette" 
      class="p-button-text theme-toggle-btn"
      @click="toggleThemeMenu"
      v-tooltip.top="'切换主题色'"
    />
    
    <Menu 
      ref="themeMenu" 
      :model="themeOptions" 
      :popup="true"
    />
  </div>
</template>

<script setup>
import { ref } from 'vue'
import Button from 'primevue/button'
import Menu from 'primevue/menu'
import { applyTheme, THEME_CONFIG } from '../config/theme'

const themeMenu = ref()

const themeOptions = [
  {
    label: '粉色主题',
    icon: 'pi pi-circle-fill',
    style: 'color: #ec4899',
    command: () => changeTheme('#ec4899')
  },
  {
    label: '蓝色主题',
    icon: 'pi pi-circle-fill',
    style: 'color: #2563eb',
    command: () => changeTheme('#2563eb')
  },
  {
    label: '绿色主题',
    icon: 'pi pi-circle-fill',
    style: 'color: #10b981',
    command: () => changeTheme('#10b981')
  },
  {
    label: '紫色主题',
    icon: 'pi pi-circle-fill',
    style: 'color: #8b5cf6',
    command: () => changeTheme('#8b5cf6')
  },
  {
    label: '橙色主题',
    icon: 'pi pi-circle-fill',
    style: 'color: #f59e0b',
    command: () => changeTheme('#f59e0b')
  },
  {
    separator: true
  },
  {
    label: '自定义颜色',
    icon: 'pi pi-cog',
    command: () => openColorPicker()
  }
]

const toggleThemeMenu = (event) => {
  themeMenu.value.toggle(event)
}

const changeTheme = (color) => {
  // 应用新主题色
  applyTheme(color)
  
  // 保存到本地存储
  localStorage.setItem('theme-color', color)
  
  // 更新主题配置
  THEME_CONFIG.primary = color
}

const openColorPicker = () => {
  // 创建颜色选择器
  const colorPicker = document.createElement('input')
  colorPicker.type = 'color'
  colorPicker.value = THEME_CONFIG.primary
  
  colorPicker.addEventListener('change', (e) => {
    changeTheme(e.target.value)
  })
  
  colorPicker.click()
}

// 初始化时应用保存的主题色
const initTheme = () => {
  const savedColor = localStorage.getItem('theme-color')
  if (savedColor) {
    applyTheme(savedColor)
    THEME_CONFIG.primary = savedColor
  }
}

// 组件挂载时初始化主题
import { onMounted } from 'vue'
onMounted(() => {
  initTheme()
})
</script>

<style scoped>
.theme-selector {
  position: relative;
}

.theme-toggle-btn {
  padding: 0.5rem !important;
  border-radius: 50% !important;
  width: 2.5rem !important;
  height: 2.5rem !important;
  min-width: 2.5rem !important;
  display: flex !important;
  align-items: center !important;
  justify-content: center !important;
}

.theme-toggle-btn:hover {
  background: var(--theme-primary-alpha-8) !important;
  color: var(--theme-primary) !important;
}

.theme-toggle-btn:focus {
  box-shadow: 0 0 0 2px var(--theme-primary-alpha-20) !important;
}
</style>
