<template>
  <div class="skeleton-loader" :class="variant">
    <div v-if="variant === 'screenshot'" class="skeleton-screenshot">
      <div class="skeleton-image"></div>
      <div class="skeleton-controls">
        <div class="skeleton-button"></div>
        <div class="skeleton-button"></div>
      </div>
    </div>
    
    <div v-else-if="variant === 'details'" class="skeleton-details">
      <div class="skeleton-header"></div>
      <div class="skeleton-content">
        <div class="skeleton-line"></div>
        <div class="skeleton-line"></div>
        <div class="skeleton-line short"></div>
        <div class="skeleton-line"></div>
        <div class="skeleton-line short"></div>
      </div>
    </div>
    
    <div v-else-if="variant === 'tree'" class="skeleton-tree">
      <div class="skeleton-tree-item">
        <div class="skeleton-tree-icon"></div>
        <div class="skeleton-tree-text"></div>
      </div>
      <div class="skeleton-tree-item">
        <div class="skeleton-tree-icon"></div>
        <div class="skeleton-tree-text"></div>
      </div>
      <div class="skeleton-tree-item">
        <div class="skeleton-tree-icon"></div>
        <div class="skeleton-tree-text"></div>
      </div>
    </div>
    
    <div v-else class="skeleton-default">
      <div class="skeleton-line"></div>
      <div class="skeleton-line"></div>
      <div class="skeleton-line short"></div>
    </div>
  </div>
</template>

<script setup>
defineProps({
  variant: {
    type: String,
    default: 'default',
    validator: (value) => ['default', 'screenshot', 'details', 'tree'].includes(value)
  }
})
</script>

<style scoped>
.skeleton-loader {
  width: 100%;
  height: 100%;
  padding: 1rem;
}

/* 骨架屏动画 */
@keyframes shimmer {
  0% {
    background-position: -200px 0;
  }
  100% {
    background-position: calc(200px + 100%) 0;
  }
}

.skeleton-image,
.skeleton-button,
.skeleton-line,
.skeleton-header,
.skeleton-tree-icon,
.skeleton-tree-text {
  background: linear-gradient(90deg, #f0f0f0 25%, #e0e0e0 50%, #f0f0f0 75%);
  background-size: 200px 100%;
  animation: shimmer 1.5s infinite;
  border-radius: 4px;
}

/* 截图骨架屏 */
.skeleton-screenshot {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  align-items: center;
}

.skeleton-image {
  width: 100%;
  max-width: 400px;
  height: 300px;
  border-radius: 8px;
}

.skeleton-controls {
  display: flex;
  gap: 1rem;
}

.skeleton-button {
  width: 100px;
  height: 40px;
  border-radius: 6px;
}

/* 详情骨架屏 */
.skeleton-details {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.skeleton-header {
  width: 60%;
  height: 24px;
}

.skeleton-content {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.skeleton-line {
  width: 100%;
  height: 16px;
}

.skeleton-line.short {
  width: 70%;
}

/* 树形骨架屏 */
.skeleton-tree {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.skeleton-tree-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.25rem 0;
}

.skeleton-tree-icon {
  width: 16px;
  height: 16px;
  border-radius: 50%;
}

.skeleton-tree-text {
  width: 80%;
  height: 14px;
}

/* 默认骨架屏 */
.skeleton-default {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

/* 暗色主题适配 */
@media (prefers-color-scheme: dark) {
  .skeleton-image,
  .skeleton-button,
  .skeleton-line,
  .skeleton-header,
  .skeleton-tree-icon,
  .skeleton-tree-text {
    background: linear-gradient(90deg, #2a2a2a 25%, #3a3a3a 50%, #2a2a2a 75%);
    background-size: 200px 100%;
  }
}

/* 主题变量支持 */
:root {
  --skeleton-bg: #f0f0f0;
  --skeleton-shimmer: #e0e0e0;
}

[data-theme="dark"] {
  --skeleton-bg: #2a2a2a;
  --skeleton-shimmer: #3a3a3a;
}

.skeleton-image,
.skeleton-button,
.skeleton-line,
.skeleton-header,
.skeleton-tree-icon,
.skeleton-tree-text {
  background: linear-gradient(90deg, var(--skeleton-bg) 25%, var(--skeleton-shimmer) 50%, var(--skeleton-bg) 75%);
  background-size: 200px 100%;
}
</style>
