<template>
  <div class="ui-tree-node" :class="{ 'selected': isSelected }" :ref="nodeRef" :data-node-id="node.id">
    <div class="node-content" @click="handleClick" @mouseenter="handleMouseEnter" @mouseleave="handleMouseLeave" @contextmenu.prevent="handleContextMenu">
      <div class="node-indent" :style="{ paddingLeft: (level * 16) + 'px' }"></div>
      <div class="node-toggle" v-if="hasChildren" @click.stop="toggleExpanded">
        <i :class="expanded ? 'pi pi-chevron-down' : 'pi pi-chevron-right'" class="toggle-icon"></i>
      </div>
      <div class="node-info" ref="nodeInfoRef" @wheel="handleWheel" @mousedown="handleMouseDown">
        <span class="node-class" v-tooltip.top="nodeDisplayName">{{ nodeDisplayName }}</span>
        <span class="node-children-count">({{ node.children ? node.children.length : 0 }})</span>
      </div>
    </div>
    
    <!-- 子节点 -->
    <div v-if="hasChildren && expanded" class="node-children">
      <UITreeNode 
        v-for="child in node.children" 
        :key="child.id"
        :node="child"
        :level="level + 1"
        :selected-id="selectedId"
        :expanded-nodes="expandedNodes"
        @select="$emit('select', $event)"
        @toggle-expanded="(nodeId, isExpanded) => $emit('toggle-expanded', nodeId, isExpanded)"
      />
    </div>
    
    <!-- 右键菜单 -->
    <ContextMenu
      :visible="contextMenuVisible"
      :x="contextMenuX"
      :y="contextMenuY"
      :items="contextMenuItems"
      @item-click="handleContextMenuItemClick"
      @close="closeContextMenu"
    />
  </div>
</template>

<script>
import { ref, computed, watch, nextTick } from 'vue'
import ContextMenu from './ContextMenu.vue'

export default {
  name: 'UITreeNode',
  components: {
    ContextMenu
  },
  props: {
    node: {
      type: Object,
      required: true
    },
    level: {
      type: Number,
      default: 0
    },
    selectedId: {
      type: String,
      default: null
    },
    expandedNodes: {
      type: Object,
      default: () => ({})
    }
  },
  emits: ['select', 'toggle-expanded', 'hover'],
  setup(props, { emit }) {
    const nodeRef = ref(null)
    const nodeInfoRef = ref(null)
    
    // 右键菜单相关
    const contextMenuVisible = ref(false)
    const contextMenuX = ref(0)
    const contextMenuY = ref(0)
    
    const hasChildren = computed(() => {
      return props.node.children && props.node.children.length > 0
    })
    
    const isSelected = computed(() => {
      const selected = props.selectedId === props.node.id
      if (selected) {
        console.log(`✅ 节点 ${props.node.id} (层级${props.level}) 被选中`)
      }
      return selected
    })
    
    // 使用外部传入的展开状态
    const expanded = computed(() => {
      // 完全依赖expandedNodes的状态
      const isExpanded = props.expandedNodes && props.expandedNodes[props.node.id]
      console.log(`节点 ${props.node.id} (层级${props.level}) expanded计算:`, isExpanded)
      return isExpanded
    })
    
    // 监听选中状态变化，自动滚动到选中节点
    watch(() => props.selectedId, (newSelectedId) => {
      if (newSelectedId === props.node.id) {
        nextTick(() => {
          scrollToNode()
        })
      }
    })
    
    // 监听展开状态变化，用于调试
    watch(() => props.expandedNodes, (newExpandedNodes) => {
      const isExpanded = newExpandedNodes && newExpandedNodes[props.node.id]
      console.log(`节点 ${props.node.id} 展开状态变化:`, isExpanded)
    }, { deep: true })
    
    const scrollToNode = () => {
      if (nodeRef.value) {
        nodeRef.value.scrollIntoView({
          behavior: 'smooth',
          block: 'center',
          inline: 'center'
        })
      }
    }
    
    const nodeDisplayName = computed(() => {
      const node = props.node
      let displayName = node.class || ''
      
      // 优先使用content-desc，其次使用text
      if (node.contentDesc && node.contentDesc.trim() !== '') {
        displayName += `{${node.contentDesc}}`
      } else if (node.text && node.text.trim() !== '') {
        displayName += `:${node.text}`
      }
      
      return displayName
    })
    
    const toggleExpanded = () => {
      const currentExpanded = Boolean(expanded.value)
      const newExpanded = !currentExpanded
      console.log('=== UITreeNode toggleExpanded ===')
      console.log('节点ID:', props.node.id)
      console.log('节点层级:', props.level)
      console.log('当前展开状态:', currentExpanded)
      console.log('目标展开状态:', newExpanded)
      console.log('expandedNodes:', props.expandedNodes)
      console.log('节点在expandedNodes中:', props.expandedNodes && props.expandedNodes[props.node.id])
      emit('toggle-expanded', props.node.id, newExpanded)
      console.log('=== toggleExpanded 完成 ===')
      
      // 箭头点击不选中节点，只切换展开状态
    }
    
    const handleClick = () => {
      // 点击class文字区域只选中节点，不切换展开状态
      emit('select', props.node)
    }

    const handleMouseEnter = () => {
      emit('hover', props.node)
    }

    const handleMouseLeave = () => {
      emit('hover', null)
    }

    // Shift + 滚轮 => 横向滚动
    const handleWheel = (event) => {
      if (event.shiftKey && nodeInfoRef.value) {
        // 阻止垂直滚动，改为横向滚动
        event.preventDefault()
        nodeInfoRef.value.scrollLeft += event.deltaY
      }
    }

    // 中键按住拖动 => 横向滚动
    let isMiddleDragging = false
    let dragStartX = 0
    let startScrollLeft = 0
    const handleMouseDown = (event) => {
      if (event.button === 1 && nodeInfoRef.value) { // 中键
        isMiddleDragging = true
        dragStartX = event.clientX
        startScrollLeft = nodeInfoRef.value.scrollLeft
        // 阻止默认中键行为（如自动滚动图标）
        event.preventDefault()
        // 监听全局事件，确保拖动顺畅
        window.addEventListener('mousemove', handleMouseMove)
        window.addEventListener('mouseup', handleMouseUp, { once: true })
      }
    }
    const handleMouseMove = (event) => {
      if (!isMiddleDragging || !nodeInfoRef.value) return
      const deltaX = event.clientX - dragStartX
      nodeInfoRef.value.scrollLeft = startScrollLeft - deltaX
    }
    const handleMouseUp = () => {
      isMiddleDragging = false
      window.removeEventListener('mousemove', handleMouseMove)
    }
    
    // 右键菜单相关方法
    const contextMenuItems = computed(() => [
      {
        label: '复制类名',
        icon: 'pi pi-copy',
        command: () => copyToClipboard(props.node.class || '')
      },
      {
        label: '复制文本',
        icon: 'pi pi-copy',
        command: () => copyToClipboard(props.node.text || '')
      },
      {
        label: '复制资源ID',
        icon: 'pi pi-copy',
        command: () => copyToClipboard(props.node.resourceId || '')
      },
      {
        separator: true
      },
      {
        label: props.expanded ? '折叠' : '展开',
        icon: props.expanded ? 'pi pi-chevron-up' : 'pi pi-chevron-down',
        command: () => toggleExpanded()
      }
    ])
    
    const handleContextMenu = (event) => {
      event.preventDefault()
      contextMenuX.value = event.clientX
      contextMenuY.value = event.clientY
      contextMenuVisible.value = true
    }
    
    const handleContextMenuItemClick = (item) => {
      // 菜单项点击处理
    }
    
    const closeContextMenu = () => {
      contextMenuVisible.value = false
    }
    
    const copyToClipboard = async (text) => {
      try {
        await navigator.clipboard.writeText(text)
        // 可以添加toast提示
      } catch (err) {
        console.error('复制失败:', err)
      }
    }
    
    return {
      expanded,
      hasChildren,
      isSelected,
      nodeDisplayName,
      nodeRef,
      nodeInfoRef,
      toggleExpanded,
      handleClick,
      handleMouseEnter,
      handleMouseLeave,
      handleWheel,
      handleMouseDown,
      // 右键菜单相关
      contextMenuVisible,
      contextMenuX,
      contextMenuY,
      contextMenuItems,
      handleContextMenu,
      handleContextMenuItemClick,
      closeContextMenu,
      copyToClipboard
    }
  }
}
</script>

<style scoped>
.ui-tree-node {
  font-size: 0.85rem;
  line-height: 1.4;
  min-width: 0; /* 允许节点内容在容器内换行显示 */
}

.node-content {
  display: flex;
  align-items: flex-start; /* 允许多行内容顶部对齐 */
  padding: 0.25rem 0;
  cursor: pointer;
  border-radius: 4px;
  transition: background-color 0.2s ease;
  min-width: 0; /* 允许在父容器内收缩，从而启用横向滚动 */
}

.node-content:hover {
  background-color: rgba(59, 130, 246, 0.1);
}

.ui-tree-node.selected > .node-content {
  background-color: rgba(59, 130, 246, 0.2) !important;
}

.ui-tree-node.selected > .node-content .node-class {
  color: var(--theme-primary) !important;
}

.ui-tree-node.selected > .node-content .node-children-count {
  color: var(--theme-primary) !important;
}

/* 确保非选中节点使用默认样式 */
.ui-tree-node:not(.selected) .node-content {
  background-color: transparent;
}

.ui-tree-node:not(.selected) .node-content .node-class {
  color: var(--theme-text-primary);
}

.ui-tree-node:not(.selected) .node-content .node-children-count {
  color: var(--theme-text-secondary);
}

.node-indent {
  flex-shrink: 0;
}

.node-toggle {
  flex-shrink: 0;
  width: 16px;
  height: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  margin-right: 4px;
}

.toggle-icon {
  font-size: 0.75rem;
  color: var(--theme-text-secondary);
}

.node-info {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex: 1;
  min-width: 0; /* 允许元素在flex容器中收缩 */
  overflow-x: auto; /* 启用横向滚动 */
  white-space: nowrap; /* 单行显示以产生横向滚动 */
  scrollbar-width: thin;
}

.node-class {
  font-weight: 500;
  color: var(--theme-text-primary);
  font-size: 0.85rem;
  white-space: nowrap; /* 防止文本换行，保持单行以便横向滚动 */
}

.node-children-count {
  color: var(--theme-text-secondary);
  font-size: 0.8rem;
}

.node-children {
  margin-left: 8px;
}

/* 深色模式 */
.dark-theme .node-content:hover {
  background-color: rgba(59, 130, 246, 0.15);
}

.dark-theme .ui-tree-node.selected .node-content {
  background-color: rgba(59, 130, 246, 0.25);
}

.dark-theme .toggle-icon {
  color: var(--theme-text-secondary);
}
</style>
