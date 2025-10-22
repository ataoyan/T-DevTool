// 通用工具函数

/**
 * 格式化文件大小
 * @param {number} bytes 字节数
 * @returns {string} 格式化后的文件大小
 */
export function formatFileSize(bytes) {
  if (bytes === 0) return '0 B'
  
  const k = 1024
  const sizes = ['B', 'KB', 'MB', 'GB']
  const i = Math.floor(Math.log(bytes) / Math.log(k))
  
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
}

/**
 * 防抖函数
 * @param {Function} func 要防抖的函数
 * @param {number} wait 等待时间
 * @returns {Function} 防抖后的函数
 */
export function debounce(func, wait) {
  let timeout
  return function executedFunction(...args) {
    const later = () => {
      clearTimeout(timeout)
      func(...args)
    }
    clearTimeout(timeout)
    timeout = setTimeout(later, wait)
  }
}

/**
 * 节流函数
 * @param {Function} func 要节流的函数
 * @param {number} limit 时间限制
 * @returns {Function} 节流后的函数
 */
export function throttle(func, limit) {
  let inThrottle
  return function(...args) {
    if (!inThrottle) {
      func.apply(this, args)
      inThrottle = true
      setTimeout(() => inThrottle = false, limit)
    }
  }
}

/**
 * 深拷贝对象
 * @param {any} obj 要拷贝的对象
 * @returns {any} 拷贝后的对象
 */
export function deepClone(obj) {
  if (obj === null || typeof obj !== 'object') return obj
  if (obj instanceof Date) return new Date(obj.getTime())
  if (obj instanceof Array) return obj.map(item => deepClone(item))
  if (obj instanceof Object) {
    const clonedObj = {}
    Object.keys(obj).forEach(key => {
      clonedObj[key] = deepClone(obj[key])
    })
    return clonedObj
  }
}

/**
 * 生成唯一ID
 * @param {number} length ID长度
 * @returns {string} 唯一ID
 */
export function generateId(length = 8) {
  return Math.random().toString(36).substring(2, 2 + length)
}

/**
 * 等待指定时间
 * @param {number} ms 等待毫秒数
 * @returns {Promise} Promise对象
 */
export function sleep(ms) {
  return new Promise(resolve => setTimeout(resolve, ms))
}

/**
 * 验证IP地址格式
 * @param {string} ip IP地址
 * @returns {boolean} 是否有效
 */
export function isValidIP(ip) {
  const ipRegex = /^(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.(25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)$/
  return ipRegex.test(ip)
}

/**
 * 格式化时间
 * @param {Date|string|number} date 日期
 * @param {string} format 格式字符串
 * @returns {string} 格式化后的时间
 */
export function formatDate(date, format = 'YYYY-MM-DD HH:mm:ss') {
  const d = new Date(date)
  const pad = (n) => n.toString().padStart(2, '0')
  
  const replacements = {
    YYYY: d.getFullYear(),
    MM: pad(d.getMonth() + 1),
    DD: pad(d.getDate()),
    HH: pad(d.getHours()),
    mm: pad(d.getMinutes()),
    ss: pad(d.getSeconds())
  }
  
  return format.replace(/YYYY|MM|DD|HH|mm|ss/g, match => replacements[match])
}

/**
 * 下载数据为文件
 * @param {string} data 数据内容
 * @param {string} filename 文件名
 * @param {string} type MIME类型
 */
export function downloadData(data, filename, type = 'application/json') {
  const blob = new Blob([data], { type })
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  document.body.appendChild(link)
  link.click()
  document.body.removeChild(link)
  URL.revokeObjectURL(url)
}

/**
 * 从Base64数据创建图片URL
 * @param {string} base64Data Base64数据
 * @returns {string} 图片URL
 */
export function createImageUrlFromBase64(base64Data) {
  return `data:image/png;base64,${base64Data}`
}

/**
 * 检查ADB命令是否可用
 * @returns {Promise<boolean>} 是否可用
 */
export async function checkAdbAvailable() {
  try {
    // 这里可以添加ADB可用性检查逻辑
    return true
  } catch (error) {
    console.error('ADB检查失败:', error)
    return false
  }
}

/**
 * 分类应用类型
 * @param {string} packageName 包名
 * @returns {string} 应用类型
 */
export function classifyAppType(packageName) {
  const systemKeywords = ['android', 'google', 'com.android']
  const tencentKeywords = ['com.tencent', 'com.qq']
  const alibabaKeywords = ['com.alibaba', 'com.taobao']
  const baiduKeywords = ['com.baidu']
  
  if (systemKeywords.some(keyword => packageName.includes(keyword))) {
    return '系统应用'
  } else if (tencentKeywords.some(keyword => packageName.includes(keyword))) {
    return '腾讯应用'
  } else if (alibabaKeywords.some(keyword => packageName.includes(keyword))) {
    return '阿里应用'
  } else if (baiduKeywords.some(keyword => packageName.includes(keyword))) {
    return '百度应用'
  } else {
    return '第三方应用'
  }
}

/**
 * 截断长文本
 * @param {string} text 文本
 * @param {number} maxLength 最大长度
 * @returns {string} 截断后的文本
 */
export function truncateText(text, maxLength = 50) {
  if (text.length <= maxLength) return text
  return text.substring(0, maxLength) + '...'
}

/**
 * 获取电池状态颜色
 * @param {number} level 电量百分比
 * @param {boolean} charging 是否充电
 * @returns {string} CSS颜色值
 */
export function getBatteryColor(level, charging = false) {
  if (charging) return '#22c55e' // 绿色 - 充电中
  
  if (level > 50) return '#22c55e' // 绿色 - 高电量
  if (level > 20) return '#f59e0b' // 黄色 - 中等电量
  return '#ef4444' // 红色 - 低电量
}