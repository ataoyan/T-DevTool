// 主题色配置
export const THEME_CONFIG = {
  // 主主题色 - 只需要修改这里就能改变整个应用的主题色
  primary: '#ec4899',        // 主色 - 粉色（浅色模式）
  primaryLight: '#f472b6',   // 浅色变体
  primaryDark: '#2563eb',    // 深色变体 - 蓝色
  
  // 透明度变体（基于主色自动生成）
  primaryAlpha: {
    4: 'rgba(236, 72, 153, 0.04)',   // 4% 透明度
    8: 'rgba(236, 72, 153, 0.08)',   // 8% 透明度
    10: 'rgba(236, 72, 153, 0.1)',   // 10% 透明度
    20: 'rgba(236, 72, 153, 0.2)',   // 20% 透明度
    30: 'rgba(236, 72, 153, 0.3)',   // 30% 透明度
    40: 'rgba(236, 72, 153, 0.4)',    // 40% 透明度
  },
  
  // 渐变配置
  gradients: {
    primary: 'linear-gradient(135deg, #ec4899 0%, #f472b6 100%)',
    horizontal: 'linear-gradient(90deg, #ec4899, #f472b6)',
  },
  
  // 其他预设主题色（可选）
  presets: {
    pink: {
      primary: '#ec4899',
      primaryLight: '#f472b6',
      primaryDark: '#be185d',
    },
    blue: {
      primary: '#2563eb',
      primaryLight: '#3b82f6',
      primaryDark: '#1d4ed8',
    },
    green: {
      primary: '#10b981',
      primaryLight: '#34d399',
      primaryDark: '#059669',
    },
    purple: {
      primary: '#8b5cf6',
      primaryLight: '#a78bfa',
      primaryDark: '#7c3aed',
    },
    orange: {
      primary: '#f59e0b',
      primaryLight: '#fbbf24',
      primaryDark: '#d97706',
    },
  }
}

// 动态生成透明度变体的函数
export function generateAlphaVariants(color) {
  const rgb = hexToRgb(color)
  if (!rgb) return {}
  
  return {
    4: `rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, 0.04)`,
    8: `rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, 0.08)`,
    10: `rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, 0.1)`,
    20: `rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, 0.2)`,
    30: `rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, 0.3)`,
    40: `rgba(${rgb.r}, ${rgb.g}, ${rgb.b}, 0.4)`,
  }
}

// 将十六进制颜色转换为RGB
function hexToRgb(hex) {
  const result = /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex)
  return result ? {
    r: parseInt(result[1], 16),
    g: parseInt(result[2], 16),
    b: parseInt(result[3], 16)
  } : null
}

// 生成渐变
export function generateGradients(primary, primaryLight) {
  return {
    primary: `linear-gradient(135deg, ${primary} 0%, ${primaryLight} 100%)`,
    horizontal: `linear-gradient(90deg, ${primary}, ${primaryLight})`,
  }
}

// 应用主题色的函数
export function applyTheme(themeColor) {
  const root = document.documentElement
  
  // 生成颜色变体
  const alphaVariants = generateAlphaVariants(themeColor)
  const gradients = generateGradients(themeColor, lightenColor(themeColor, 20))
  
  // 设置CSS变量
  root.style.setProperty('--theme-primary', themeColor)
  root.style.setProperty('--theme-primary-light', lightenColor(themeColor, 20))
  root.style.setProperty('--theme-primary-dark', darkenColor(themeColor, 20))
  
  // 设置透明度变体
  Object.entries(alphaVariants).forEach(([key, value]) => {
    root.style.setProperty(`--theme-primary-alpha-${key}`, value)
  })
  
  // 设置渐变
  root.style.setProperty('--theme-gradient-primary', gradients.primary)
  root.style.setProperty('--theme-gradient-horizontal', gradients.horizontal)
}

// 颜色变亮函数
function lightenColor(color, percent) {
  const rgb = hexToRgb(color)
  if (!rgb) return color
  
  const factor = percent / 100
  const r = Math.min(255, Math.round(rgb.r + (255 - rgb.r) * factor))
  const g = Math.min(255, Math.round(rgb.g + (255 - rgb.g) * factor))
  const b = Math.min(255, Math.round(rgb.b + (255 - rgb.b) * factor))
  
  return `#${r.toString(16).padStart(2, '0')}${g.toString(16).padStart(2, '0')}${b.toString(16).padStart(2, '0')}`
}

// 颜色变暗函数
function darkenColor(color, percent) {
  const rgb = hexToRgb(color)
  if (!rgb) return color
  
  const factor = percent / 100
  const r = Math.max(0, Math.round(rgb.r * (1 - factor)))
  const g = Math.max(0, Math.round(rgb.g * (1 - factor)))
  const b = Math.max(0, Math.round(rgb.b * (1 - factor)))
  
  return `#${r.toString(16).padStart(2, '0')}${g.toString(16).padStart(2, '0')}${b.toString(16).padStart(2, '0')}`
}

// 导出当前主题色
export const CURRENT_THEME = THEME_CONFIG.primary
