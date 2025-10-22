import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// https://vitejs.dev/config/
export default defineConfig({
  plugins: [vue()],
  
  // 防止 vite 输出复杂的 rust 错误
  clearScreen: false,
  
  // Tauri 使用固定端口，如果端口被占用会失败
  server: {
    strictPort: true,
    port: 1420
  },
  
  // 使用 `TAURI_PLATFORM`、`TAURI_ARCH`、`TAURI_FAMILY`、`TAURI_PLATFORM_VERSION`、`TAURI_PLATFORM_TYPE` 和 `TAURI_DEBUG` 环境变量
  envPrefix: ['VITE_', 'TAURI_'],
  
  build: {
    // Tauri 支持 es2021
    target: ['es2021', 'chrome100', 'safari13'],
    
    // 不为调试构建生成 minify
    minify: !process.env.TAURI_DEBUG ? 'esbuild' : false,
    
    // 为调试构建生成 sourcemap
    sourcemap: !!process.env.TAURI_DEBUG
  }
})