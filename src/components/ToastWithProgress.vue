<template>
  <Toast ref="toastRef" @life-end="onLifeEnd" />
</template>

<script setup>
import { ref, onMounted, onBeforeUnmount, watch, nextTick } from 'vue'
import Toast from 'primevue/toast'
import ToastEventBus from 'primevue/toasteventbus'

const toastRef = ref(null)
let observer = null
// 使用Map存储消息ID和life值的精确映射
const messageLifeMap = new Map()

// 监听Toast消息添加事件，获取准确的life值
const handleToastAdd = (message) => {
  if (message && message.id !== undefined) {
    // 存储消息ID和life值的映射，如果已存在则不覆盖
    const life = message.life || 3000 // 默认3000ms
    if (!messageLifeMap.has(message.id)) {
      messageLifeMap.set(message.id, life)
    } else {
    }
  }
}

// 监听Toast消息移除事件
const handleToastRemove = (message) => {
  if (message && message.id !== undefined) {
    // 从映射中移除
    messageLifeMap.delete(message.id)
    
    // 查找对应的Toast元素并清理进度条
    const toastElements = document.querySelectorAll(`[data-toast-id*="toast-"]`)
    toastElements.forEach(toastElement => {
      // 检查是否有对应的动画ID
      if (toastElement._progressAnimationId) {
        cancelAnimationFrame(toastElement._progressAnimationId)
        delete toastElement._progressAnimationId
      }
      
      const progressIndicator = toastElement.querySelector('.toast-progress-indicator')
      if (progressIndicator) {
        progressIndicator.remove()
      }
    })
  }
}

// 监听toastRef的变化，当Toast组件更新时检查新消息
watch(toastRef, async (newRef) => {
  if (newRef) {
    // 等待下一个tick确保DOM已更新
    await nextTick()
    // 检查是否有新的Toast消息
    setTimeout(() => {
      checkForNewToasts()
    }, 100)
  }
}, { immediate: true })

// 检查新的Toast消息
function checkForNewToasts() {
  const toastMessages = document.querySelectorAll('.p-toast-message')
  
  toastMessages.forEach((toastElement, index) => {
    if (!toastElement.querySelector('.toast-progress-indicator')) {
      addProgressIndicator(toastElement)
    }
  })
}

// 监听Toast的添加和移除事件
onMounted(() => {
  
  // 监听ToastEventBus的add和remove事件
  ToastEventBus.on('add', handleToastAdd)
  ToastEventBus.on('remove', handleToastRemove)
  
  // 使用定时器定期检查新的Toast消息
  const checkInterval = setInterval(() => {
    checkForNewToasts()
  }, 500)
  
  // 存储定时器ID以便清理
  onBeforeUnmount(() => {
    clearInterval(checkInterval)
  })
  
  // 延迟检查一次
  setTimeout(() => {
    checkForNewToasts()
  }, 100)
})

onBeforeUnmount(() => {
  // 取消监听ToastEventBus
  ToastEventBus.off('add', handleToastAdd)
  ToastEventBus.off('remove', handleToastRemove)
  // 清理映射
  messageLifeMap.clear()
})

function addProgressIndicator(toastElement) {
  
  // 检查是否已经添加了进度条
  if (toastElement.querySelector('.toast-progress-indicator')) {
    return
  }

  // 获取Toast的生命周期时间（毫秒）
  const toastLife = getToastLife(toastElement)
  
  // 如果获取不到life值，使用默认值
  const life = toastLife || 3000
  
  // 创建进度指示器容器
  const progressContainer = document.createElement('div')
  progressContainer.className = 'toast-progress-indicator'
  
  // 创建SVG环形进度条
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('width', '32')
  svg.setAttribute('height', '32')
  svg.setAttribute('viewBox', '0 0 32 32')
  
  // 背景圆环
  const bgCircle = document.createElementNS('http://www.w3.org/2000/svg', 'circle')
  bgCircle.setAttribute('cx', '16')
  bgCircle.setAttribute('cy', '16')
  bgCircle.setAttribute('r', '14')
  bgCircle.setAttribute('fill', 'none')
  bgCircle.setAttribute('stroke', 'currentColor')
  bgCircle.setAttribute('stroke-width', '2.5')
  bgCircle.setAttribute('opacity', '0.12')
  
  // 进度圆环 - 使用CSS动画
  const progressCircle = document.createElementNS('http://www.w3.org/2000/svg', 'circle')
  progressCircle.setAttribute('cx', '16')
  progressCircle.setAttribute('cy', '16')
  progressCircle.setAttribute('r', '14')
  progressCircle.setAttribute('fill', 'none')
  progressCircle.setAttribute('stroke', 'currentColor')
  progressCircle.setAttribute('stroke-width', '2.5')
  progressCircle.setAttribute('stroke-linecap', 'round')
  progressCircle.setAttribute('class', 'progress-ring')
  
  // 计算周长
  const radius = 14
  const circumference = 2 * Math.PI * radius
  progressCircle.style.strokeDasharray = `${circumference}`
  // 初始设置为满圆（100%），然后倒计时到0%
  progressCircle.style.strokeDashoffset = '0'
  
  // 使用JavaScript控制进度，确保与Toast生命周期完全同步
  let startTime = Date.now()
  let animationId = null
  
  const animateProgress = () => {
    // 检查Toast元素是否还在DOM中
    if (!document.contains(toastElement)) {
      return
    }
    
    const elapsed = Date.now() - startTime
    const progress = Math.min(elapsed / life, 1)
    // 倒计时：从100%到0%，所以offset从0到circumference
    const offset = circumference * progress
    progressCircle.style.strokeDashoffset = offset
    
    if (progress < 1) {
      animationId = requestAnimationFrame(animateProgress)
    } else {
      // 动画完成后，检查Toast是否还在DOM中
      setTimeout(() => {
        if (document.contains(toastElement)) {
        }
      }, 100)
    }
  }
  
  // 开始动画
  animationId = requestAnimationFrame(animateProgress)
  
  // 存储动画ID以便清理
  toastElement._progressAnimationId = animationId
  
  // 添加元素到SVG
  svg.appendChild(bgCircle)
  svg.appendChild(progressCircle)
  progressContainer.appendChild(svg)
  
  // 为Toast元素添加唯一ID，用于后续清理
  const toastId = `toast-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`
  toastElement.setAttribute('data-toast-id', toastId)
  
  // 添加到Toast
  toastElement.appendChild(progressContainer)
  
  // 设置进度条颜色（根据Toast类型）
  const toastType = getToastType(toastElement)
  setProgressColor(progressContainer, toastType)
  
  // 确保Toast元素有相对定位，以便进度条能正确定位
  if (getComputedStyle(toastElement).position === 'static') {
    toastElement.style.position = 'relative'
  }
  
  // 监听Toast元素的移除，确保进度条同步清理
  const observer = new MutationObserver((mutations) => {
    mutations.forEach((mutation) => {
      if (mutation.type === 'childList') {
        mutation.removedNodes.forEach((node) => {
          if (node === toastElement) {
            observer.disconnect()
          }
        })
      }
    })
  })
  
  // 观察Toast元素的父容器
  if (toastElement.parentNode) {
    observer.observe(toastElement.parentNode, { childList: true })
  }
}

function getToastLife(toastElement) {
  
  // 尝试从元素的data属性获取life值
  if (toastElement.dataset.toastLife) {
    const life = parseInt(toastElement.dataset.toastLife)
    return life
  }
  
  // 尝试从Vue实例获取消息ID
  let messageId = null
  
  // 方法1: 从父组件的vnode获取
  if (toastElement.__vueParentComponent?.vnode?.key !== null && 
      toastElement.__vueParentComponent?.vnode?.key !== undefined) {
    messageId = toastElement.__vueParentComponent.vnode.key
  }
  
  // 方法2: 从元素自身的vnode获取
  if (!messageId && toastElement.__vnode?.key !== null && 
      toastElement.__vnode?.key !== undefined) {
    messageId = toastElement.__vnode.key
  }
  
  // 如果找到消息ID，从映射中获取life值
  if (messageId !== null && messageId !== undefined) {
    const life = messageLifeMap.get(messageId)
    if (life) {
      // 不删除映射，因为可能有多个Toast使用同一个消息ID
      return life
    }
  }
  
  // 如果映射中只有一个值，直接使用它（不删除）
  if (messageLifeMap.size === 1) {
    const [id, life] = messageLifeMap.entries().next().value
    return life
  }
  
  // 如果映射中有多个值，使用第一个（按添加顺序，不删除）
  if (messageLifeMap.size > 0) {
    const [id, life] = messageLifeMap.entries().next().value
    return life
  }
  
  // 如果都获取不到，返回null
  return null
}

function getToastType(toastElement) {
  if (toastElement.classList.contains('p-toast-message-success')) return 'success'
  if (toastElement.classList.contains('p-toast-message-error')) return 'error'
  if (toastElement.classList.contains('p-toast-message-warn')) return 'warn'
  if (toastElement.classList.contains('p-toast-message-info')) return 'info'
  return 'info'
}

function setProgressColor(container, type) {
  const colors = {
    success: '#10b981',
    error: '#ef4444',
    warn: '#f59e0b',
    info: '#3b82f6'
  }
  container.style.color = colors[type] || colors.info
}

function onLifeEnd() {
  // Toast生命周期结束的处理
}
</script>

<style>
/* Toast 进度指示器 */
.toast-progress-indicator {
  position: absolute;
  top: 16px;
  right: 16px;
  width: 32px;
  height: 32px;
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 10;
  pointer-events: none;
}

.toast-progress-indicator svg {
  transform: rotate(-90deg);
  filter: drop-shadow(0 1px 2px rgba(0, 0, 0, 0.1));
}

/* 深色模式支持 */
html.dark-theme .toast-progress-indicator svg circle:first-child {
  opacity: 0.2;
}

/* Toast 进度条样式优化 */
.toast-progress-indicator .progress-ring {
  transition: stroke-dashoffset 0.1s linear;
}
</style>

