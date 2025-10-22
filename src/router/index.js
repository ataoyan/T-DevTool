import { createRouter, createWebHistory } from 'vue-router'
import DeviceList from '../views/DeviceList.vue'
import DeviceDetail from '../views/DeviceDetail.vue'
import ScreenshotView from '../views/ScreenshotView.vue'

const routes = [
  {
    path: '/',
    name: 'DeviceList',
    component: DeviceList
  },
  {
    path: '/device/:id',
    name: 'DeviceDetail',
    component: DeviceDetail,
    props: true
  },
  {
    path: '/screenshot/:id',
    name: 'ScreenshotView',
    component: ScreenshotView,
    props: true
  }
]

const router = createRouter({
  history: createWebHistory(),
  routes
})

export default router