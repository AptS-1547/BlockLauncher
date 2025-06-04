<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { invoke } from "@tauri-apps/api/core"

// 响应式数据
const selectedVersion = ref('1.20.4')
const username = ref('AptS_1547')
const isLaunching = ref(false)
const currentTab = ref('home')
const launchProgress = ref(0)
const newsIndex = ref(0)
const isWindowAnimating = ref(true) // 窗口动画状态

// 新闻数据
const news = [
  { title: "Minecraft 1.21 'Tricky Trials' 现已发布!", content: "全新的试炼密室和微风生物等待你的探索" },
  { title: "联机功能更新！", content: "使用 RustVNT 获得更稳定的跨平台游戏体验" },
  { title: "Java版性能优化", content: "帧率提升30%，加载速度显著改善" }
]

// 版本数据
const versions = [
  { id: '1.21', name: '1.21 - Tricky Trials', type: 'release' },
  { id: '1.20.4', name: '1.20.4', type: 'release' },
  { id: '1.20.1', name: '1.20.1', type: 'release' },
  { id: '1.19.4', name: '1.19.4', type: 'release' },
  { id: '24w14a', name: '24w14a', type: 'snapshot' }
]

// 导航菜单
const menuItems = [
  { id: 'home', name: '主页', icon: '🏠' },
  { id: 'installations', name: '安装', icon: '⬇️' },
  { id: 'settings', name: '设置', icon: '⚙️' }
]

let newsInterval: number | null = null

// 启动游戏函数
async function handleLaunch() {
  isLaunching.value = true
  launchProgress.value = 0

  const steps = [
    { name: '检查游戏文件...', duration: 800 },
    { name: '验证账户信息...', duration: 600 },
    { name: '下载缺失资源...', duration: 1200 },
    { name: '启动游戏...', duration: 1000 }
  ]

  try {
    for (let i = 0; i < steps.length; i++) {
      await new Promise(resolve => setTimeout(resolve, steps[i].duration))
      launchProgress.value = ((i + 1) / steps.length) * 100
    }

    // 调用Tauri命令启动Minecraft
    const result = await invoke('launch_minecraft', { version: selectedVersion.value })
    console.log(result)

    setTimeout(() => {
      isLaunching.value = false
      launchProgress.value = 0
    }, 500)
  } catch (error) {
    console.error('启动游戏失败:', error)
    isLaunching.value = false
    launchProgress.value = 0
  }
}

// 窗口动画函数
async function startWindowAnimation() {
  const startSize = { width: 100, height: 100 }
  const targetSize = { width: 1200, height: 800 } // 启动器适合的尺寸
  const duration = 800 // 稍微延长动画时间
  
  let startTime: number | null = null
  
  function animate(currentTime: number) {
    if (!startTime) startTime = currentTime
    const elapsed = currentTime - startTime
    
    if (elapsed >= duration) {
      // 动画结束，设置最终尺寸
      invoke('resize_window', {
        width: targetSize.width,
        height: targetSize.height
      }).then(() => {
        // 动画完成后允许调整大小并显示主界面
        invoke('enable_resize')
        isWindowAnimating.value = false
      })
      return
    }
    
    // 计算进度 (0-1)
    const progress = elapsed / duration
    
    // easeOutCubic 缓动函数
    const factor = 1 - Math.pow(1 - progress, 3)
    
    // 计算当前尺寸
    const currentWidth = startSize.width + (targetSize.width - startSize.width) * factor
    const currentHeight = startSize.height + (targetSize.height - startSize.height) * factor
    
    // 调用Rust函数更新窗口尺寸
    invoke('resize_window', {
      width: currentWidth,
      height: currentHeight
    })
    
    // 继续动画
    requestAnimationFrame(animate)
  }
  
  // 开始动画
  requestAnimationFrame(animate)
}

// 组件挂载时启动窗口动画和新闻轮播
onMounted(() => {
  // 启动窗口动画
  setTimeout(() => {
    startWindowAnimation()
  }, 150)
  
  // 启动新闻轮播（延迟到窗口动画完成后）
  setTimeout(() => {
    newsInterval = setInterval(() => {
      newsIndex.value = (newsIndex.value + 1) % news.length
    }, 4000)
  }, 1000)
})

// 组件卸载时清理定时器
onUnmounted(() => {
  if (newsInterval) {
    clearInterval(newsInterval)
  }
})
</script>

<template>
  <div class="launcher-container">
    <!-- 窗口动画加载界面 -->
    <div v-if="isWindowAnimating" class="window-loading">
      <div class="loading-content">
        <div class="minecraft-logo">
          <div class="logo-block">M</div>
          <div class="logo-block">C</div>
        </div>
        <div class="loading-spinner"></div>
        <h2>Minecraft 启动器</h2>
        <p>正在初始化...</p>
      </div>
    </div>

    <!-- 主界面（动画完成后显示） -->
    <div v-else class="main-interface">
      <!-- 背景动画效果 -->
      <div class="bg-effects">
        <div class="bg-orb bg-orb-1"></div>
        <div class="bg-orb bg-orb-2"></div>
        <div class="bg-orb bg-orb-3"></div>
      </div>
    </div>

    <!-- 主容器 -->
    <div class="main-layout">
      <!-- 侧边栏 -->
      <div class="sidebar">
        <!-- Logo区域 -->
        <div class="logo-section">
          <div class="logo-container">
            <div class="logo">MC</div>
            <div class="logo-text">
              <h1>Minecraft</h1>
              <p>Java Edition</p>
            </div>
          </div>
        </div>

        <!-- 导航菜单 -->
        <nav class="nav-menu">
          <button
            v-for="item in menuItems"
            :key="item.id"
            @click="currentTab = item.id"
            :class="['nav-item', { active: currentTab === item.id }]"
          >
            <span class="nav-icon">{{ item.icon }}</span>
            {{ item.name }}
          </button>
        </nav>

        <!-- 用户信息 -->
        <div class="user-info">
          <div class="user-avatar">👤</div>
          <div class="user-details">
            <p class="username">{{ username }}</p>
            <p class="account-type">正版账户</p>
          </div>
        </div>
      </div>

      <!-- 主内容区域 -->
      <div class="main-content">
        <!-- 主页标签 -->
        <div v-if="currentTab === 'home'" class="home-tab">
          <!-- 新闻横幅 -->
          <div class="news-banner">
            <div class="news-header">
              <h2>最新资讯</h2>
              <span class="news-icon">🌐</span>
            </div>
            <div class="news-content">
              <h3>{{ news[newsIndex].title }}</h3>
              <p>{{ news[newsIndex].content }}</p>
            </div>
            <div class="news-dots">
              <div
                v-for="(_, index) in news"
                :key="index"
                :class="['news-dot', { active: index === newsIndex }]"
              />
            </div>
          </div>

          <!-- 游戏启动区域 -->
          <div class="launch-area">
            <div class="launch-container">
              <h2>准备开始游戏</h2>
              
              <!-- 版本选择 -->
              <div class="version-select">
                <label>选择版本</label>
                <div class="select-wrapper">
                  <select v-model="selectedVersion">
                    <option
                      v-for="version in versions"
                      :key="version.id"
                      :value="version.id"
                    >
                      {{ version.name }} {{ version.type === 'snapshot' ? '(快照)' : '' }}
                    </option>
                  </select>
                </div>
              </div>

              <!-- 启动进度 -->
              <div v-if="isLaunching" class="launch-progress">
                <div class="progress-bar">
                  <div 
                    class="progress-fill"
                    :style="{ width: `${launchProgress}%` }"
                  />
                </div>
                <p>启动中... {{ Math.round(launchProgress) }}%</p>
              </div>

              <!-- 启动按钮 -->
              <button
                @click="handleLaunch"
                :disabled="isLaunching"
                :class="['launch-button', { launching: isLaunching }]"
              >
                <span class="launch-icon">▶️</span>
                {{ isLaunching ? '启动中...' : '启动游戏' }}
              </button>

              <!-- 快速设置 -->
              <div class="quick-settings">
                <div class="setting-item">
                  <h4>内存分配</h4>
                  <p>4GB / 16GB</p>
                </div>
                <div class="setting-item">
                  <h4>Java版本</h4>
                  <p>Java 17</p>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 安装标签 -->
        <div v-else-if="currentTab === 'installations'" class="installations-tab">
          <h2>游戏安装</h2>
          <div class="installations-list">
            <div
              v-for="version in versions"
              :key="version.id"
              class="installation-item"
            >
              <div class="version-info">
                <h3>{{ version.name }}</h3>
                <p>{{ version.type === 'snapshot' ? '开发快照' : '正式版本' }}</p>
              </div>
              <div class="installation-actions">
                <button class="install-btn">安装</button>
                <button class="folder-btn">📁</button>
              </div>
            </div>
          </div>
        </div>

        <!-- 设置标签 -->
        <div v-else-if="currentTab === 'settings'" class="settings-tab">
          <h2>设置</h2>
          <div class="settings-section">
            <h3>游戏设置</h3>
            <div class="settings-form">
              <div class="form-group">
                <label>游戏目录</label>
                <input
                  type="text"
                  value="C:/Users/Steve/AppData/Roaming/.minecraft"
                  readonly
                />
              </div>
              <div class="form-group">
                <label>JVM内存分配 (MB)</label>
                <input
                  type="range"
                  min="1024"
                  max="8192"
                  :value="4096"
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.launcher-container {
  height: 100vh;
  background: linear-gradient(135deg, #1e3a3a, #0f5132, #134e4a);
  color: white;
  overflow: hidden;
  position: relative;
}

/* 窗口动画加载界面 */
.window-loading {
  position: fixed;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #1e3a3a, #0f5132, #134e4a);
  z-index: 2000;
}

.loading-content {
  text-align: center;
  animation: fadeInUp 0.8s ease-out;
}

.minecraft-logo {
  display: flex;
  justify-content: center;
  gap: 0.5rem;
  margin-bottom: 2rem;
}

.logo-block {
  width: 4rem;
  height: 4rem;
  background: linear-gradient(135deg, #4ade80, #10b981);
  border-radius: 0.5rem;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: bold;
  font-size: 2rem;
  box-shadow: 0 8px 32px rgba(74, 222, 128, 0.3);
  animation: blockFloat 2s ease-in-out infinite;
}

.logo-block:nth-child(2) {
  animation-delay: 0.5s;
}

@keyframes blockFloat {
  0%, 100% { transform: translateY(0px); }
  50% { transform: translateY(-10px); }
}

.loading-spinner {
  width: 3rem;
  height: 3rem;
  border: 4px solid rgba(255, 255, 255, 0.1);
  border-top: 4px solid #4ade80;
  border-radius: 50%;
  animation: spin 1s linear infinite;
  margin: 0 auto 1.5rem;
}

@keyframes spin {
  0% { transform: rotate(0deg); }
  100% { transform: rotate(360deg); }
}

.loading-content h2 {
  font-size: 2rem;
  font-weight: bold;
  margin: 0 0 0.5rem 0;
  color: #4ade80;
}

.loading-content p {
  font-size: 1.125rem;
  color: rgba(255, 255, 255, 0.7);
  margin: 0;
}

@keyframes fadeInUp {
  from {
    opacity: 0;
    transform: translateY(30px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}

/* 主界面动画 */
.main-interface {
  animation: fadeIn 0.6s ease-out;
}

@keyframes fadeIn {
  from { opacity: 0; }
  to { opacity: 1; }
}

.bg-effects {
  position: absolute;
  inset: 0;
  opacity: 0.2;
}

.bg-orb {
  position: absolute;
  border-radius: 50%;
  mix-blend-mode: multiply;
  filter: blur(40px);
  animation: pulse 4s ease-in-out infinite;
}

.bg-orb-1 {
  top: 5rem;
  left: 5rem;
  width: 8rem;
  height: 8rem;
  background: #4ade80;
}

.bg-orb-2 {
  top: 10rem;
  right: 5rem;
  width: 6rem;
  height: 6rem;
  background: #60a5fa;
  animation-delay: 1s;
}

.bg-orb-3 {
  bottom: 5rem;
  left: 10rem;
  width: 7rem;
  height: 7rem;
  background: #a78bfa;
  animation-delay: 2s;
}

@keyframes pulse {
  0%, 100% { transform: scale(1); }
  50% { transform: scale(1.1); }
}

.main-layout {
  display: flex;
  height: 100%;
  position: relative;
  z-index: 10;
}

.sidebar {
  width: 20rem;
  background: rgba(0, 0, 0, 0.3);
  backdrop-filter: blur(16px);
  border-right: 1px solid rgba(255, 255, 255, 0.1);
  padding: 1.5rem;
}

.logo-section {
  margin-bottom: 2rem;
}

.logo-container {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-bottom: 0.5rem;
}

.logo {
  width: 3rem;
  height: 3rem;
  background: linear-gradient(135deg, #4ade80, #10b981);
  border-radius: 0.5rem;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: bold;
  font-size: 1.25rem;
}

.logo-text h1 {
  font-size: 1.25rem;
  font-weight: bold;
  margin: 0;
}

.logo-text p {
  font-size: 0.875rem;
  color: rgba(255, 255, 255, 0.6);
  margin: 0;
}

.nav-menu {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  margin-bottom: 2rem;
}

.nav-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.75rem 1rem;
  border-radius: 0.5rem;
  background: none;
  border: none;
  color: rgba(255, 255, 255, 0.7);
  cursor: pointer;
  transition: all 0.2s;
}

.nav-item:hover {
  background: rgba(255, 255, 255, 0.05);
  color: rgba(255, 255, 255, 0.9);
}

.nav-item.active {
  background: rgba(34, 197, 94, 0.3);
  color: #86efac;
  border: 1px solid rgba(34, 197, 94, 0.3);
}

.nav-icon {
  font-size: 1.25rem;
}

.user-info {
  background: rgba(255, 255, 255, 0.05);
  border-radius: 0.5rem;
  padding: 1rem;
  border: 1px solid rgba(255, 255, 255, 0.1);
  display: flex;
  align-items: center;
  gap: 0.75rem;
}

.user-avatar {
  width: 2.5rem;
  height: 2.5rem;
  background: linear-gradient(135deg, #60a5fa, #a855f7);
  border-radius: 0.5rem;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 1.25rem;
}

.username {
  font-weight: 500;
  margin: 0;
}

.account-type {
  font-size: 0.875rem;
  color: rgba(255, 255, 255, 0.6);
  margin: 0;
}

.main-content {
  flex: 1;
  padding: 2rem;
}

.home-tab {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.news-banner {
  background: linear-gradient(90deg, rgba(147, 51, 234, 0.4), rgba(59, 130, 246, 0.4));
  border-radius: 0.75rem;
  padding: 1.5rem;
  margin-bottom: 2rem;
  border: 1px solid rgba(255, 255, 255, 0.1);
  backdrop-filter: blur(8px);
}

.news-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 1rem;
}

.news-header h2 {
  font-size: 1.5rem;
  font-weight: bold;
  margin: 0;
}

.news-icon {
  font-size: 1.5rem;
  color: #60a5fa;
}

.news-content {
  transition: all 0.5s;
}

.news-content h3 {
  font-size: 1.25rem;
  font-weight: 600;
  margin: 0 0 0.5rem 0;
  color: #93c5fd;
}

.news-content p {
  color: rgba(255, 255, 255, 0.8);
  margin: 0;
}

.news-dots {
  display: flex;
  gap: 0.5rem;
  margin-top: 1rem;
}

.news-dot {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.3);
  transition: all 0.3s;
}

.news-dot.active {
  background: #60a5fa;
}

.launch-area {
  flex: 1;
  background: rgba(0, 0, 0, 0.2);
  border-radius: 0.75rem;
  padding: 2rem;
  border: 1px solid rgba(255, 255, 255, 0.1);
  backdrop-filter: blur(8px);
}

.launch-container {
  max-width: 32rem;
  margin: 0 auto;
}

.launch-container h2 {
  font-size: 1.875rem;
  font-weight: bold;
  margin: 0 0 2rem 0;
  text-align: center;
}

.version-select {
  margin-bottom: 2rem;
}

.version-select label {
  display: block;
  font-size: 0.875rem;
  font-weight: 500;
  margin-bottom: 0.75rem;
  color: rgba(255, 255, 255, 0.8);
}

.select-wrapper {
  position: relative;
}

.select-wrapper select {
  width: 100%;
  background: rgba(255, 255, 255, 0.1);
  border: 1px solid rgba(255, 255, 255, 0.2);
  border-radius: 0.5rem;
  padding: 0.75rem 1rem;
  color: white;
  appearance: none;
  outline: none;
  transition: all 0.2s;
}

.select-wrapper select:focus {
  border-color: #22c55e;
  box-shadow: 0 0 0 2px rgba(34, 197, 94, 0.2);
}

.launch-progress {
  margin-bottom: 2rem;
}

.progress-bar {
  background: rgba(255, 255, 255, 0.1);
  border-radius: 9999px;
  height: 0.75rem;
  margin-bottom: 0.5rem;
  overflow: hidden;
}

.progress-fill {
  background: linear-gradient(90deg, #4ade80, #10b981);
  height: 100%;
  transition: width 0.3s ease-out;
}

.launch-progress p {
  text-align: center;
  font-size: 0.875rem;
  color: rgba(255, 255, 255, 0.8);
  margin: 0;
}

.launch-button {
  width: 100%;
  padding: 1rem;
  border-radius: 0.75rem;
  font-weight: bold;
  font-size: 1.25rem;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.75rem;
  transition: all 0.2s;
  transform: scale(1);
  cursor: pointer;
  border: none;
  background: linear-gradient(90deg, #22c55e, #10b981);
  color: white;
  box-shadow: 0 4px 6px rgba(0, 0, 0, 0.1);
}

.launch-button:hover:not(:disabled) {
  transform: scale(1.05);
  background: linear-gradient(90deg, #16a34a, #059669);
  box-shadow: 0 10px 25px rgba(34, 197, 94, 0.25);
}

.launch-button:disabled {
  background: #6b7280;
  cursor: not-allowed;
  transform: scale(1);
}

.launch-icon {
  font-size: 1.5rem;
}

.quick-settings {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 1rem;
  margin-top: 2rem;
}

.setting-item {
  background: rgba(255, 255, 255, 0.05);
  border-radius: 0.5rem;
  padding: 1rem;
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.setting-item h4 {
  font-weight: 500;
  margin: 0 0 0.5rem 0;
}

.setting-item p {
  font-size: 0.875rem;
  color: rgba(255, 255, 255, 0.6);
  margin: 0;
}

.installations-tab h2,
.settings-tab h2 {
  font-size: 1.875rem;
  font-weight: bold;
  margin: 0 0 2rem 0;
}

.installations-list {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.installation-item {
  background: rgba(255, 255, 255, 0.05);
  border-radius: 0.5rem;
  padding: 1.5rem;
  border: 1px solid rgba(255, 255, 255, 0.1);
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.version-info h3 {
  font-weight: bold;
  font-size: 1.125rem;
  margin: 0 0 0.25rem 0;
}

.version-info p {
  color: rgba(255, 255, 255, 0.6);
  margin: 0;
}

.installation-actions {
  display: flex;
  gap: 0.5rem;
}

.install-btn {
  padding: 0.5rem 1rem;
  background: #2563eb;
  border: none;
  border-radius: 0.5rem;
  color: white;
  cursor: pointer;
  transition: background 0.2s;
}

.install-btn:hover {
  background: #1d4ed8;
}

.folder-btn {
  padding: 0.5rem;
  background: rgba(255, 255, 255, 0.1);
  border: none;
  border-radius: 0.5rem;
  color: white;
  cursor: pointer;
  transition: background 0.2s;
}

.folder-btn:hover {
  background: rgba(255, 255, 255, 0.2);
}

.settings-section {
  background: rgba(255, 255, 255, 0.05);
  border-radius: 0.5rem;
  padding: 1.5rem;
  border: 1px solid rgba(255, 255, 255, 0.1);
}

.settings-section h3 {
  font-weight: bold;
  font-size: 1.125rem;
  margin: 0 0 1rem 0;
}

.settings-form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.form-group label {
  display: block;
  font-size: 0.875rem;
  font-weight: 500;
  margin-bottom: 0.5rem;
}

.form-group input {
  width: 100%;
  background: rgba(255, 255, 255, 0.1);
  border: 1px solid rgba(255, 255, 255, 0.2);
  border-radius: 0.5rem;
  padding: 0.5rem;
  color: white;
  outline: none;
}

.form-group input:focus {
  border-color: #22c55e;
}
</style>