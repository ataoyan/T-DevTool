<template>
  <div class="context-menu" v-if="visible" :style="menuStyle" @click.stop>
    <div class="menu-item" v-for="item in items" :key="item.key || item.label" @click="handleItemClick(item)">
      <i v-if="item.icon" :class="item.icon" class="menu-icon"></i>
      <span class="menu-label">{{ item.label }}</span>
      <i v-if="item.shortcut" class="menu-shortcut">{{ item.shortcut }}</i>
    </div>
    <div v-if="hasSeparator" class="menu-separator"></div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, onUnmounted } from 'vue'

const props = defineProps({
  items: {
    type: Array,
    required: true
  },
  visible: {
    type: Boolean,
    default: false
  },
  x: {
    type: Number,
    default: 0
  },
  y: {
    type: Number,
    default: 0
  }
})

const emit = defineEmits(['item-click', 'close'])

const hasSeparator = computed(() => {
  return props.items.some(item => item.separator)
})

const menuStyle = computed(() => {
  return {
    position: 'fixed',
    left: `${props.x}px`,
    top: `${props.y}px`,
    zIndex: 9999
  }
})

const handleItemClick = (item) => {
  if (item.command) {
    item.command()
  }
  emit('item-click', item)
  emit('close')
}

const handleClickOutside = (event) => {
  if (!event.target.closest('.context-menu')) {
    emit('close')
  }
}

onMounted(() => {
  document.addEventListener('click', handleClickOutside)
})

onUnmounted(() => {
  document.removeEventListener('click', handleClickOutside)
})
</script>

<style scoped>
.context-menu {
  background: rgba(255, 255, 255, 0.95);
  border: 1px solid rgba(226, 232, 240, 0.8);
  border-radius: 8px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.1);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  padding: 0.5rem;
  min-width: 160px;
  max-width: 240px;
  animation: contextMenuFadeIn 0.15s cubic-bezier(0.16, 1, 0.3, 1);
}

.menu-item {
  display: flex;
  align-items: center;
  padding: 0.75rem 1rem;
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.2s ease;
  color: #475569;
  font-size: 0.875rem;
  position: relative;
}

.menu-item:hover {
  background: var(--theme-primary-alpha-4);
  color: var(--theme-primary);
}

.menu-icon {
  margin-right: 0.75rem;
  font-size: 0.875rem;
  color: #64748b;
  width: 16px;
  text-align: center;
}

.menu-item:hover .menu-icon {
  color: var(--theme-primary);
}

.menu-label {
  flex: 1;
  font-weight: 500;
}

.menu-shortcut {
  font-size: 0.75rem;
  color: #94a3b8;
  margin-left: 0.5rem;
}

.menu-separator {
  height: 1px;
  background: rgba(226, 232, 240, 0.6);
  margin: 0.25rem 0;
}

/* 深色模式 */
.dark-theme .context-menu {
  background: rgba(30, 41, 59, 0.95);
  border-color: rgba(51, 65, 85, 0.8);
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.3);
}

.dark-theme .menu-item {
  color: #e2e8f0;
}

.dark-theme .menu-item:hover {
  background: var(--theme-primary-alpha-4);
  color: var(--theme-primary-light);
}

.dark-theme .menu-icon {
  color: #94a3b8;
}

.dark-theme .menu-item:hover .menu-icon {
  color: var(--theme-primary-light);
}

.dark-theme .menu-shortcut {
  color: #64748b;
}

.dark-theme .menu-separator {
  background: rgba(51, 65, 85, 0.6);
}

/* 动画 */
@keyframes contextMenuFadeIn {
  0% {
    opacity: 0;
    transform: scale(0.95) translateY(-4px);
  }
  100% {
    opacity: 1;
    transform: scale(1) translateY(0);
  }
}
</style>
