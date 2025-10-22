import { createApp } from 'vue'
import { createPinia } from 'pinia'
import PrimeVue from 'primevue/config'
import ConfirmationService from 'primevue/confirmationservice'
import ToastService from 'primevue/toastservice'
import Toast from 'primevue/toast'
import ConfirmDialog from 'primevue/confirmdialog'
import Tooltip from 'primevue/tooltip'
import ECharts from 'vue-echarts'
import { use } from 'echarts/core'
import { CanvasRenderer } from 'echarts/renderers'
import { BarChart } from 'echarts/charts'
import {
  TitleComponent,
  TooltipComponent,
  LegendComponent,
  GridComponent
} from 'echarts/components'
import App from './App.vue'
import router from './router'

// 导入PrimeVue样式
import 'primevue/resources/primevue.min.css'
import 'primeicons/primeicons.css'
import '@fortawesome/fontawesome-free/css/all.css'
import 'primeflex/primeflex.css'
import './assets/global.css'

// 注册 ECharts 组件
use([
  CanvasRenderer,
  BarChart,
  TitleComponent,
  TooltipComponent,
  LegendComponent,
  GridComponent
])

// 创建应用实例
const app = createApp(App)

// 使用插件
app.use(createPinia())
app.use(PrimeVue)
app.use(ConfirmationService)
app.use(ToastService)
app.use(router)

// 注册 PrimeVue 组件
app.component('Toast', Toast)
app.component('ConfirmDialog', ConfirmDialog)

// 注册 PrimeVue 指令
app.directive('tooltip', Tooltip)

// 注册 ECharts 组件
app.component('v-chart', ECharts)

// 全局配置
app.config.globalProperties.$filters = {
  truncate(value, length = 50) {
    if (!value) return ''
    if (value.length <= length) return value
    return value.substring(0, length) + '...'
  },
  
  formatBytes(bytes) {
    if (bytes === 0) return '0 B'
    const k = 1024
    const sizes = ['B', 'KB', 'MB', 'GB']
    const i = Math.floor(Math.log(bytes) / Math.log(k))
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i]
  }
}

// 挂载应用
app.mount('#app')

// 错误处理
app.config.errorHandler = (err, vm, info) => {
  console.error('Vue应用错误:', err)
  console.error('组件:', vm)
  console.error('错误信息:', info)
}

// 添加全局路由守卫
router.beforeEach((to, from, next) => {
  console.log('路由切换:', from.path, '->', to.path)
  next()
})
