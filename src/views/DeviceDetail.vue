<template>
  <div class="device-detail-root">
    <!-- 左侧导航栏 -->
    <div class="detail-navbar">
      <div class="nav-item" @click="scrollToSection('basic-info')">
        <i class="fas fa-info-circle"></i>
        <span>基本信息</span>
      </div>
      <div class="nav-item" @click="scrollToSection('hardware-info')">
        <i class="fas fa-microchip"></i>
        <span>硬件信息</span>
      </div>
      <div class="nav-item" @click="scrollToSection('battery-info')">
        <i class="fas fa-battery-three-quarters"></i>
        <span>电池信息</span>
      </div>
      <div class="nav-item" @click="scrollToSection('app-info')">
        <i class="fas fa-th-large"></i>
        <span>应用信息</span>
      </div>
      <div class="nav-item" @click="scrollToSection('ui-info')">
        <i class="fas fa-desktop"></i>
        <span>界面信息</span>
      </div>
      
      <!-- API服务状态控件 -->
      <div class="api-status-container">
        <div 
          class="api-status-item" 
          :class="{ 'status-online': apiStatus.isOnline, 'status-offline': !apiStatus.isOnline }"
          @click="handleServiceStatusClick"
        >
          <div class="status-indicator">
            <i :class="apiStatus.isOnline ? 'pi pi-check-circle' : 'pi pi-times-circle'"></i>
          </div>
          <div class="status-info">
            <div class="status-text">{{ apiStatus.isOnline ? '服务在线' : '服务离线' }}</div>
            <div class="status-time">{{ apiStatus.lastCheck }}</div>
          </div>
        </div>
      </div>
      
      <!-- 分割线 -->
      <div class="divider"></div>
      
      <!-- 应用元信息 -->
      <div class="app-meta-container">
        <div 
          class="app-meta-item" 
          @click="openWebsite"
          v-tooltip.top="'查看源代码'"
        >
          <div class="meta-indicator">
            <i class="pi pi-info-circle"></i>
          </div>
          <div class="meta-info">
            <div class="meta-text">ATao v{{ appVersion }}</div>
            <div class="meta-subtitle">qiatao0305@163.com</div>
          </div>
        </div>
      </div>
    </div>

    <!-- 设备信息区域 -->
    <div class="content-layout">
      <!-- 信息卡片区域 -->
      <div class="info-grid">
              <!-- 基本信息组 -->
              <div id="basic-info" class="info-group basic-info-group">
                <div class="group-title">
                  <div class="title-left">
                    <i class="fas fa-info-circle" style="font-size: 1.2rem; color: var(--theme-primary);"></i>
                    <span>基本信息</span>
                  </div>
                </div>
                <div class="info-items-container basic-info-grid">
                  <!-- 第一行：设备名称，序列号 -->
                  <div class="info-item">
                    <span class="label">设备名称</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.name }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.name)"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">序列号</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.id }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.id)"
                      />
                    </div>
                  </div>
                  
                  <!-- 第二行：IMEI1，IMEI2 -->
                  <div class="info-item">
                    <span class="label">IMEI1</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.imei1 || '未识别' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.imei1 || '未识别')"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">IMEI2</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.imei2 || '未识别' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.imei2 || '未识别')"
                      />
                    </div>
                  </div>
                  
                  <!-- 第三行：品牌，制造商 -->
                  <div class="info-item">
                    <span class="label">品牌</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.brand }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.brand)"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">制造商</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.manufacturer }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.manufacturer)"
                      />
                    </div>
                  </div>
                  
                  <!-- 第四行：型号，安卓版本 -->
                  <div class="info-item">
                    <span class="label">型号</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.model }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.model)"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">安卓版本</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.android_version || '未知' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.android_version || '未知')"
                      />
                    </div>
                  </div>
                  
                  <!-- 第五行：fingerprint（独占一行） -->
                  <div class="info-item fingerprint-item">
                    <span class="label">fingerprint</span>
                    <div class="value-container">
                      <span class="value code">{{ selectedDevice.fingerprint || '未知' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.fingerprint || '未知')"
                      />
                    </div>
                  </div>
                </div>
              </div>

              <!-- 硬件信息组 -->
              <div id="hardware-info" class="info-group hardware-info-group">
                <div class="group-title">
                  <div class="title-left">
                    <i class="fas fa-microchip" style="font-size: 1.2rem; color: var(--theme-primary);"></i>
                    <span>硬件信息</span>
                  </div>
                </div>
                <div class="info-items-container">
                  <div class="info-item">
                    <span class="label">芯片型号</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.soc_model || '未知' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.soc_model || '未知')"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">芯片制造商</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.soc_manufacturer || '未知' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.soc_manufacturer || '未知')"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">主板型号</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.board_platform || '未知' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.board_platform || '未知')"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">显示</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.display || '未知' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.display || '未知')"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">运行内存</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.ram_size || '未知' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.ram_size || '未知')"
                      />
                    </div>
                  </div>
                  <div class="info-item">
                    <span class="label">存储内存</span>
                    <div class="value-container">
                      <span class="value">{{ selectedDevice.storage_size || '未知' }}</span>
                      <Button 
                        icon="pi pi-copy" 
                        class="p-button-text p-button-sm copy-btn"
                        @click="copyToClipboard(selectedDevice.storage_size || '未知')"
                      />
                    </div>
                  </div>
                </div>
                
                <!-- 存储空间进度条 -->
                <div class="chart-container">
                  <div class="chart-title">
                    <span class="label">存储空间</span>
                    <i class="fas fa-info-circle storage-tip" 
                       v-tooltip.top="'存储信息与手机界面显示不同，因为指令是列出所有物理分区，手机则合并展示并扣除系统预留的空间'"></i>
                  </div>
                  <div class="progress-bar" role="progressbar" :aria-valuenow="usedPercent" aria-valuemin="0" aria-valuemax="100">
                    <div 
                      class="progress-used" 
                      :style="{ width: usedPercent + '%' }"
                      v-tooltip.top="`已使用: ${usedPercent.toFixed(1)}% (${usedGB})`"
                    ></div>
                    <div 
                      class="progress-remaining" 
                      :style="{ width: (100 - usedPercent) + '%' }"
                      v-tooltip.top="`可用空间: ${(100 - usedPercent).toFixed(1)}% (${remainingGB})`"
                    ></div>
                  </div>
                </div>
              </div>

              <!-- 电池信息组 -->
              <div id="battery-info" class="info-group battery-info-group">
                <div class="group-title">
                  <div class="title-left">
                    <i class="fas fa-battery-three-quarters" style="font-size: 1.2rem; color: var(--theme-primary);"></i>
                    <span>电池信息</span>
                    <!-- 电池图标组件 -->
                    <div class="battery-icon" :class="batteryIconClass">
                      <div class="battery-body">
                        <div class="battery-fill" :class="batteryIconClass" :style="{ width: batteryLevel + '%' }"></div>
                        <div class="battery-tip"></div>
                      </div>
                      <div class="battery-percentage">{{ batteryLevel }}%</div>
                    </div>
                  </div>
                  <!-- 实时更新开关 -->
                  <div class="battery-switch-container">
                    <div :class="['custom-switch', { 'switch-checked': batteryRealTimeUpdate }]" @click="toggleBatteryUpdate">
                      <span class="switch-core"></span>
                    </div>
                    <span class="switch-label">实时更新</span>
                  </div>
                </div>
                
                <!-- 电池内容区域 -->
                <div class="battery-content">
                  <!-- 电池基本信息 -->
                  <div class="battery-basic-info">
                    <!-- 第一行：电池技术，电池健康 -->
                    <div class="info-item">
                      <span class="label">电池技术</span>
                      <div class="value-container">
                        <span class="value">{{ batteryTechnology }}</span>
                        <Button 
                          icon="pi pi-copy" 
                          class="p-button-text p-button-sm copy-btn"
                          @click="copyToClipboard(batteryTechnology)"
                        />
                      </div>
                    </div>
                    <div class="info-item">
                      <span class="label">电池健康度</span>
                      <div class="value-container">
                        <span class="value" :class="batteryHealthClass">{{ batteryHealth }}</span>
                        <Button 
                          icon="pi pi-copy" 
                          class="p-button-text p-button-sm copy-btn"
                          @click="copyToClipboard(batteryHealth)"
                        />
                      </div>
                    </div>
                    
                    <!-- 第二行：电量，电池状态 -->
                    <div class="info-item">
                      <span class="label">当前电量</span>
                      <div class="value-container">
                        <span class="value">{{ batteryLevel }}%</span>
                        <Button 
                          icon="pi pi-copy" 
                          class="p-button-text p-button-sm copy-btn"
                          @click="copyToClipboard(batteryLevel + '%')"
                        />
                      </div>
                    </div>
                    <div class="info-item">
                      <span class="label">电池状态</span>
                      <div class="value-container">
                        <span class="value" :class="batteryStatusClass">{{ batteryStatus }}</span>
                        <Button 
                          icon="pi pi-copy" 
                          class="p-button-text p-button-sm copy-btn"
                          @click="copyToClipboard(batteryStatus)"
                        />
                      </div>
                    </div>
                    
                    <!-- 第三行：温度，电压 -->
                    <div class="info-item">
                      <span class="label">温度</span>
                      <div class="value-container">
                        <span class="value">{{ batteryTemperature }}{{ batteryTemperature !== '未知' ? '°C' : '' }}</span>
                        <Button 
                          icon="pi pi-copy" 
                          class="p-button-text p-button-sm copy-btn"
                          @click="copyToClipboard(batteryTemperature !== '未知' ? batteryTemperature + '°C' : batteryTemperature)"
                        />
                      </div>
                    </div>
                    <div class="info-item">
                      <span class="label">电压</span>
                      <div class="value-container">
                        <span class="value">{{ batteryVoltage }}{{ batteryVoltage !== '未知' ? 'V' : '' }}</span>
                        <Button 
                          icon="pi pi-copy" 
                          class="p-button-text p-button-sm copy-btn"
                          @click="copyToClipboard(batteryVoltage !== '未知' ? batteryVoltage + 'V' : batteryVoltage)"
                        />
                      </div>
                    </div>
                    
                    <!-- 第四行：电流，功耗 -->
                    <div class="info-item">
                      <span class="label">电流</span>
                      <div class="value-container">
                        <span class="value">{{ batteryCurrent }}{{ batteryCurrent !== '未知' ? 'A' : '' }}</span>
                        <Button 
                          icon="pi pi-copy" 
                          class="p-button-text p-button-sm copy-btn"
                          @click="copyToClipboard(batteryCurrent !== '未知' ? batteryCurrent + 'A' : batteryCurrent)"
                        />
                      </div>
                    </div>
                    <div class="info-item">
                      <span class="label">功耗</span>
                      <div class="value-container">
                        <span class="value">{{ batteryPower }}{{ batteryPower !== '未知' ? 'W' : '' }}</span>
                        <Button 
                          icon="pi pi-copy" 
                          class="p-button-text p-button-sm copy-btn"
                          @click="copyToClipboard(batteryPower !== '未知' ? batteryPower + 'W' : batteryPower)"
                        />
                      </div>
                    </div>
                  </div>
                  
                  <!-- 电池图表 -->
                  <div class="battery-chart-container">
                    <div ref="batteryChart" class="battery-chart"></div>
                  </div>
                </div>
              </div>

              <!-- 应用信息卡片 -->
              <div id="app-info" class="app-info-wrapper">
                <AppInfoCard v-if="selectedDevice.id" :device-id="selectedDevice.id" />
              </div>

              <!-- UI信息卡片 -->
              <div id="ui-info" class="info-group ui-info-group">
                <div class="group-title">
                  <div class="title-left">
                    <i class="fas fa-desktop" style="font-size: 1.2rem; color: var(--theme-primary);"></i>
                    <span>界面信息</span>
                  </div>
                  <div class="title-actions">
                    <Button 
                      label="更新界面" 
                      icon="pi pi-refresh" 
                      class="p-button-primary p-button-sm"
                      @click="updateUI"
                      :loading="isCapturingScreenshot || isLoadingUILayout"
                    />
                  </div>
                </div>
                <div class="ui-analysis-container" :style="{ gridTemplateColumns: `${screenshotPanelWidth}px 4px 1fr` }">
                  <!-- 左侧截图区域 -->
                  <div class="screenshot-panel">
                    <div class="panel-header">
                      <h4>设备截图</h4>
                      <div class="coordinate-display" v-if="showCoordinates && screenshotPath">
                        ({{ mouseCoordinates.x }}, {{ mouseCoordinates.y }})
                      </div>
                    </div>
                    <div class="screenshot-content">
                      <img 
                        v-if="screenshotPath" 
                        :src="screenshotPath" 
                        alt="设备截图" 
                        class="screenshot-image"
                        @error="handleScreenshotError"
                        @load="handleImageLoad"
                        @mousemove="handleScreenshotMouseMove"
                        @mouseleave="handleScreenshotMouseLeave"
                        @click="handleScreenshotClick"
                        ref="screenshotImage"
                      />
                        <div v-else class="screenshot-placeholder">
                          <SkeletonLoader variant="screenshot" />
                        </div>
                      <!-- UI元素高亮框 - 只显示选中的元素和悬停的元素 -->
                      <div 
                        v-if="selectedElement"
                        class="ui-element-highlight selected"
                        :style="getElementHighlightStyle(selectedElement)"
                      ></div>
                      <div 
                        v-if="hoveredElement && hoveredElement.index !== selectedElement?.index"
                        class="ui-element-highlight hovered"
                        :style="getElementHighlightStyle(hoveredElement)"
                      ></div>
                    </div>
                  </div>
                  
                  <!-- 水平分隔条 -->
                  <div class="resize-handle resize-handle-horizontal" @mousedown="startHorizontalResize"></div>
                  
                  <!-- 右侧UI分析面板 -->
                  <div class="ui-analysis-panel" :style="{ gridTemplateRows: `${uiDetailsHeight}px 4px 1fr` }">
                    <!-- UI元素详细信息 -->
                    <div class="ui-details-panel">
                      <div class="panel-header">
                        <h4>控件详情</h4>
                        <div class="panel-actions">
                          <div class="switch-container">
                            <input 
                              type="checkbox" 
                              id="detailed-info-switch" 
                              v-model="showDetailedInfo"
                              class="switch-input"
                            />
                            <label for="detailed-info-switch" class="switch-label">
                              <span class="switch-slider"></span>
                            </label>
                            <span class="switch-text">详细信息</span>
                          </div>
                        </div>
                      </div>
                      <div class="ui-details-container">
                          <div v-if="!selectedElement" class="empty-state">
                            <SkeletonLoader variant="details" />
                          </div>
                        <div v-else class="ui-details">
                            <div class="detail-section">
                              <h5>基本信息</h5>
                              <div class="detail-item">
                                <span class="label">index:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.index !== null && selectedElement.index !== undefined && selectedElement.index !== ''" class="copy-btn" @click.stop="copyText(selectedElement.index)" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value">{{ selectedElement.index }}</span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.text">
                                <span class="label">text:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.text && selectedElement.text.trim() !== ''" class="copy-btn" @click.stop="copyText(selectedElement.text)" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value">{{ selectedElement.text || '' }}</span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.resourceId">
                                <span class="label">resource-id:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.resourceId && selectedElement.resourceId.trim() !== ''" class="copy-btn" @click.stop="copyText(selectedElement.resourceId)" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value">{{ selectedElement.resourceId || '' }}</span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo">
                                <span class="label">class:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.class && selectedElement.class.trim() !== ''" class="copy-btn" @click.stop="copyText(selectedElement.class)" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value">{{ selectedElement.class }}</span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo">
                                <span class="label">package:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.package && selectedElement.package.trim() !== ''" class="copy-btn" @click.stop="copyText(selectedElement.package)" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value">{{ selectedElement.package }}</span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.contentDesc">
                                <span class="label">content-desc:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.contentDesc && selectedElement.contentDesc.trim() !== ''" class="copy-btn" @click.stop="copyText(selectedElement.contentDesc)" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value">{{ selectedElement.contentDesc || '' }}</span>
                                </div>
                              </div>
                            </div>
                            
                            <div class="detail-section" v-if="showDetailedInfo">
                              <h5>属性</h5>
                              <div class="detail-item">
                                <span class="label">enabled:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.enabled !== null && selectedElement.enabled !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.enabled === true ? 'true' : selectedElement.enabled === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.enabled === true, 'false': selectedElement.enabled === false }">
                                    {{ selectedElement.enabled === true ? 'true' : selectedElement.enabled === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                              <div class="detail-item">
                                <span class="label">checked:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.checked !== null && selectedElement.checked !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.checked === true ? 'true' : selectedElement.checked === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.checked === true, 'false': selectedElement.checked === false }">
                                    {{ selectedElement.checked === true ? 'true' : selectedElement.checked === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.checkable === true || selectedElement.checkable === false">
                                <span class="label">checkable:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.checkable !== null && selectedElement.checkable !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.checkable === true ? 'true' : selectedElement.checkable === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.checkable === true, 'false': selectedElement.checkable === false }">
                                    {{ selectedElement.checkable === true ? 'true' : selectedElement.checkable === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.clickable === true || selectedElement.clickable === false">
                                <span class="label">clickable:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.clickable !== null && selectedElement.clickable !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.clickable === true ? 'true' : selectedElement.clickable === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.clickable === true, 'false': selectedElement.clickable === false }">
                                    {{ selectedElement.clickable === true ? 'true' : selectedElement.clickable === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.focusable === true || selectedElement.focusable === false">
                                <span class="label">focusable:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.focusable !== null && selectedElement.focusable !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.focusable === true ? 'true' : selectedElement.focusable === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.focusable === true, 'false': selectedElement.focusable === false }">
                                    {{ selectedElement.focusable === true ? 'true' : selectedElement.focusable === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.focused === true || selectedElement.focused === false">
                                <span class="label">focused:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.focused !== null && selectedElement.focused !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.focused === true ? 'true' : selectedElement.focused === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.focused === true, 'false': selectedElement.focused === false }">
                                    {{ selectedElement.focused === true ? 'true' : selectedElement.focused === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.scrollable === true || selectedElement.scrollable === false">
                                <span class="label">scrollable:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.scrollable !== null && selectedElement.scrollable !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.scrollable === true ? 'true' : selectedElement.scrollable === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.scrollable === true, 'false': selectedElement.scrollable === false }">
                                    {{ selectedElement.scrollable === true ? 'true' : selectedElement.scrollable === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.longClickable === true || selectedElement.longClickable === false">
                                <span class="label">long-clickable:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.longClickable !== null && selectedElement.longClickable !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.longClickable === true ? 'true' : selectedElement.longClickable === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.longClickable === true, 'false': selectedElement.longClickable === false }">
                                    {{ selectedElement.longClickable === true ? 'true' : selectedElement.longClickable === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                              <div class="detail-item" v-if="showDetailedInfo || selectedElement.selected === true || selectedElement.selected === false">
                                <span class="label">selected:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.selected !== null && selectedElement.selected !== undefined" class="copy-btn" @click.stop="copyText(selectedElement.selected === true ? 'true' : selectedElement.selected === false ? 'false' : '')" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value" :class="{ 'true': selectedElement.selected === true, 'false': selectedElement.selected === false }">
                                    {{ selectedElement.selected === true ? 'true' : selectedElement.selected === false ? 'false' : '' }}
                                  </span>
                                </div>
                              </div>
                            </div>
                            
                            <div class="detail-section">
                              <h5>位置信息</h5>
                              <div class="detail-item">
                                <span class="label">bounds:</span>
                                <div class="value-container">
                                  <button v-if="selectedElement.bounds && selectedElement.bounds.trim() !== ''" class="copy-btn" @click.stop="copyText(selectedElement.bounds)" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value">{{ selectedElement.bounds || '' }}</span>
                                </div>
                              </div>
                              <div class="detail-item">
                                <span class="label">center:</span>
                                <div class="value-container">
                                  <button v-if="centerPoint.x !== null && centerPoint.x !== undefined && centerPoint.y !== null && centerPoint.y !== undefined" class="copy-btn" @click.stop="copyText(`${centerPoint.x}, ${centerPoint.y}`)" v-tooltip.top="'复制'"><i class="pi pi-copy"></i></button>
                                  <span class="value">{{ centerPoint.x }}, {{ centerPoint.y }}</span>
                                </div>
                              </div>
                            </div>
                        </div>
                      </div>
                    </div>
                    
                    <!-- 垂直分隔条 -->
                    <div class="resize-handle resize-handle-vertical" @mousedown="startVerticalResize"></div>
                    
                    <!-- 可视化树 -->
                    <div class="ui-tree-panel">
                      <div class="panel-header">
                        <h4>可视化树</h4>
                      </div>
                      <div class="ui-tree-container" ref="uiTreeContainer">
                          <div v-if="uiTree.length === 0" class="empty-state">
                            <SkeletonLoader variant="tree" />
                          </div>
                        <div v-else class="ui-tree">
                          <UITreeNode 
                            v-for="node in uiTree" 
                            :key="node.id"
                            :node="node"
                            :selected-id="highlightedNodeId"
                            :expanded-nodes="expandedNodes"
                            @select="selectUIElementFromTree"
                            @toggle-expanded="handleNodeToggleExpanded"
                            @hover="handleNodeHover"
                          />
                        </div>
                      </div>
                    </div>
                  </div>
                </div>
              </div>
      </div>
    </div>

    <ToastWithProgress />
    <ConfirmDialog />
    
    <!-- 自定义uiautomator进程终止确认弹窗 -->

    <!-- 自定义服务状态切换确认弹窗 -->
    <Dialog 
      v-model:visible="serviceDialogVisible" 
      :header="serviceDialogHeader"
      :modal="true"
      :closable="true"
      :dismissableMask="true"
      :style="{ width: '400px' }"
      @hide="handleDialogHide"
    >
      <div class="flex align-items-center gap-3 mb-3">
        <i :class="serviceDialogIcon" :style="{ fontSize: '1.5rem', color: serviceDialogIconColor }"></i>
        <div>
          <h4 class="m-0 mb-2">{{ serviceDialogTitle }}</h4>
          <p class="m-0 text-sm text-600">{{ serviceDialogMessage }}</p>
        </div>
      </div>
      <template #footer>
        <Button 
          label="取消" 
          icon="pi pi-times" 
          class="p-button-text" 
          @click="handleServiceDialogReject"
          :disabled="serviceDialogLoading"
        />
        <Button 
          :label="serviceDialogActionLabel" 
          :icon="serviceDialogActionIcon" 
          :class="serviceDialogActionClass" 
          @click="handleServiceDialogAccept"
          :loading="serviceDialogLoading"
        />
      </template>
    </Dialog>
  </div>
</template>

<script setup>
import { computed, onMounted, ref, nextTick, onUnmounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useDeviceStore } from '../stores/deviceStore'
import { useToast } from 'primevue/usetoast'
import { useConfirm } from 'primevue/useconfirm'
import Card from 'primevue/card'
import Button from 'primevue/button'
import Dialog from 'primevue/dialog'
import ConfirmDialog from 'primevue/confirmdialog'
import ToastWithProgress from '../components/ToastWithProgress.vue'
import * as echarts from 'echarts'
import { invoke } from '@tauri-apps/api/tauri'
import { ask } from '@tauri-apps/api/dialog'
import AppInfoCard from '../components/AppInfoCard.vue'
import UITreeNode from '../components/UITreeNode.vue'
import SkeletonLoader from '../components/SkeletonLoader.vue'

const route = useRoute()
const router = useRouter()
const deviceStore = useDeviceStore()
const toast = useToast()
const confirm = useConfirm()

// 版本号
const appVersion = ref('0.1.0')

const formatPlain = (value) => {
  return value === undefined || value === null ? '' : value
}

const formatBool = (value) => {
  if (value === true) return 'true'
  if (value === false) return 'false'
  return ''
}

// 读取应用版本号
const loadAppVersion = async () => {
  try {
    const configPath = await invoke('get_config_path')
    const configContent = await invoke('read_file', { path: configPath })
    const config = JSON.parse(configContent)
    appVersion.value = config.package?.version || '0.1.0'
  } catch (error) {
    console.warn('无法读取版本号，使用默认值:', error)
    appVersion.value = '0.1.0'
  }
}

// 打开官网
const openWebsite = () => {
  window.open('https://tdevinfo.atao.com', '_blank')
}

const expandAllNodes = () => {
  const allNodeIds = new Set()
  const collectNodeIds = (tree) => {
    for (const node of tree) {
      allNodeIds.add(node.id)
      if (node.children && node.children.length > 0) {
        collectNodeIds(node.children)
      }
    }
  }
  collectNodeIds(uiTree.value)
  
  // 展开所有节点
  for (const nodeId of allNodeIds) {
    expandedNodes.value[nodeId] = true
  }
}

const collapseAllNodes = () => {
  // 折叠所有节点
  expandedNodes.value = {}
}

// 布局调整函数
const startHorizontalResize = (event) => {
  event.preventDefault()
  isResizing.value = true
  resizeType.value = 'horizontal'
  resizeStartX.value = event.clientX
  resizeStartWidth.value = screenshotPanelWidth.value
  
  document.addEventListener('mousemove', handleHorizontalResize)
  document.addEventListener('mouseup', stopResize)
  document.body.style.cursor = 'col-resize'
  document.body.style.userSelect = 'none'
}

const handleHorizontalResize = (event) => {
  if (!isResizing.value || resizeType.value !== 'horizontal') return
  
  const deltaX = event.clientX - resizeStartX.value
  const newWidth = Math.max(200, Math.min(800, resizeStartWidth.value + deltaX))
  screenshotPanelWidth.value = newWidth
}

const startVerticalResize = (event) => {
  event.preventDefault()
  isResizing.value = true
  resizeType.value = 'vertical'
  resizeStartY.value = event.clientY
  resizeStartHeight.value = uiDetailsHeight.value
  
  document.addEventListener('mousemove', handleVerticalResize)
  document.addEventListener('mouseup', stopResize)
  document.body.style.cursor = 'row-resize'
  document.body.style.userSelect = 'none'
}

const handleVerticalResize = (event) => {
  if (!isResizing.value || resizeType.value !== 'vertical') return
  
  const deltaY = event.clientY - resizeStartY.value
  const newHeight = Math.max(150, Math.min(600, resizeStartHeight.value + deltaY))
  uiDetailsHeight.value = newHeight
}

const stopResize = () => {
  isResizing.value = false
  resizeType.value = ''
  document.removeEventListener('mousemove', handleHorizontalResize)
  document.removeEventListener('mousemove', handleVerticalResize)
  document.removeEventListener('mouseup', stopResize)
  document.body.style.cursor = ''
  document.body.style.userSelect = ''
}

// 生命周期钩子需要在异步操作之前注册
onMounted(() => {
  console.log('DeviceDetail组件已渲染 - 设备数据:', selectedDevice.value)
  
  // 读取版本号
  loadAppVersion()
  
  // 启动API状态检测
  startApiStatusCheck()
  
  // 自动刷新设备信息（包含端口转发检查）
  if (selectedDevice.value?.id) {
    console.log('页面加载时自动刷新设备信息')
    refreshDeviceInfo()
  }
  
  // 添加窗口resize事件监听器
  window.addEventListener('resize', handleWindowResize)
  
  // 初始化电池图表
  nextTick(() => {
    initBatteryChart()
    
    // 使用ResizeObserver监听图表容器大小变化
    if (batteryChart.value) {
      resizeObserver = new ResizeObserver(() => {
        resizeChart()
      })
      resizeObserver.observe(batteryChart.value)
    }
  })
  
  // 监听主题变化
  const themeObserver = new MutationObserver(() => {
    if (chartInstance) {
      // 主题变化时重新初始化图表
      setTimeout(() => {
        initBatteryChart()
      }, 100)
    }
  })
  
  themeObserver.observe(document.documentElement, {
    attributes: true,
    attributeFilter: ['class']
  })
  
  // 添加窗口大小变化监听器
  window.addEventListener('resize', resizeChart)
  
  // 监听弹窗关闭事件，重置对话框显示标志
  const handleDialogClose = () => {
    console.log('弹窗已关闭，重置对话框显示标志')
    hasShownDialog.value = false
    isProcessingBatteryUpdate.value = false
  }
  
  // 使用 MutationObserver 监听弹窗的显示和隐藏
  const dialogObserver = new MutationObserver((mutations) => {
    mutations.forEach((mutation) => {
      if (mutation.type === 'childList') {
        // 检查是否有弹窗被移除
        const removedNodes = Array.from(mutation.removedNodes)
        const hasDialogRemoved = removedNodes.some(node => 
          node.nodeType === Node.ELEMENT_NODE && 
          (node.classList?.contains('p-dialog-mask') || 
           node.querySelector?.('.p-dialog-mask'))
        )
        
        if (hasDialogRemoved) {
          console.log('检测到弹窗被移除，重置状态')
          handleDialogClose()
        }
      }
    })
  })
  
  // 开始观察 body 元素的变化
  dialogObserver.observe(document.body, {
    childList: true,
    subtree: true
  })
  
  // 监听遮罩层点击事件（点击遮罩层关闭弹窗）
  document.addEventListener('click', (event) => {
    if (event.target.classList.contains('p-dialog-mask')) {
      handleDialogClose()
    }
  })
  
  // 监听ESC键关闭弹窗
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') {
      handleDialogClose()
    }
  })
  
  // 添加延迟检查
  setTimeout(() => {
    console.log('延迟检查 - 设备数据:', selectedDevice.value)
    const container = document.querySelector('.device-detail-container')
    console.log('容器元素:', container)
    console.log('容器可见性:', container?.offsetParent !== null)
  }, 500)
  
  if (!selectedDevice.value) {
    toast.add({
      severity: 'warn',
      summary: '设备不存在',
      detail: '请选择有效的设备',
      life: 3000
    })
  }
  
  // 电池实时更新默认为关闭状态，需要用户手动开启
})

onUnmounted(() => {
  // 移除窗口resize事件监听器
  window.removeEventListener('resize', handleWindowResize)
  
  // 清理电池图表实例
  if (chartInstance) {
    chartInstance.dispose()
    chartInstance = null
  }
  
  // 清理ResizeObserver
  if (resizeObserver) {
    resizeObserver.disconnect()
    resizeObserver = null
  }
  
  // 清理定时器
  stopBatteryRealTimeUpdate()
  stopApiStatusCheck()
})

// 电池图表相关
const batteryChart = ref(null)
let chartInstance = null
let resizeObserver = null
const batteryData = ref({
  voltage: [],
  current: [],
  power: [],
  time: []
})

// 电池实时更新控制
const batteryRealTimeUpdate = ref(false)
let batteryUpdateInterval = null
let isProcessingBatteryUpdate = ref(false) // 添加处理标志
let hasShownDialog = ref(false) // 添加对话框显示标志
let lastClickTime = 0 // 记录上次点击时间
let clickCount = 0 // 记录点击次数

// API服务状态
const apiStatus = ref({
  isOnline: false,
  isRunning: false,
  isLoading: false,
  lastCheck: '未检测'
})
let apiStatusInterval = null

// 截图相关
const screenshotPath = ref('')
const isCapturingScreenshot = ref(false)
const isRefreshingScreenshot = ref(false)

// UI分析相关
const uiTree = ref([])
const uiElements = ref([])
const selectedElement = ref(null)
const hoveredElement = ref(null)
const isLoadingUILayout = ref(false)
const screenshotImage = ref(null)
const screenshotScale = ref(1)
const screenshotOffset = ref({ x: 0, y: 0 })
// 鼠标坐标相关
const mouseCoordinates = ref({ x: 0, y: 0 })
const showCoordinates = ref(false)
// 布局调整相关
const screenshotPanelWidth = ref(400) // 截图面板宽度
const uiDetailsHeight = ref(300) // UI详情面板高度
const isResizing = ref(false)
const resizeType = ref('') // 'horizontal' 或 'vertical'
const resizeStartX = ref(0)
const resizeStartY = ref(0)
const resizeStartWidth = ref(0)
const resizeStartHeight = ref(0)
const showDetailedInfo = ref(false) // 是否显示详细信息
const uiTreeContainer = ref(null) // 可视化树容器引用

// 防抖定时器
let highlightUpdateTimer = null

// 存储空间进度条数据
const usedPercent = computed(() => selectedDevice.value?.storage_used_percent || 0)
const usedGB = computed(() => {
  const storageSize = selectedDevice.value?.storage_size || '未知'
  const percent = usedPercent.value
  if (storageSize !== '未知' && percent > 0) {
    const sizeMatch = storageSize.match(/(\d+(?:\.\d+)?)/)
    if (sizeMatch) {
      const totalGB = parseFloat(sizeMatch[1])
      const used = (totalGB * percent / 100).toFixed(1)
      return `${used}G`
    }
  }
  return '未知'
})

const remainingGB = computed(() => {
  const storageSize = selectedDevice.value?.storage_size || '未知'
  const percent = usedPercent.value
  if (storageSize !== '未知' && percent > 0) {
    const sizeMatch = storageSize.match(/(\d+(?:\.\d+)?)/)
    if (sizeMatch) {
      const totalGB = parseFloat(sizeMatch[1])
      const remaining = (totalGB * (100 - percent) / 100).toFixed(1)
      return `${remaining}G`
    }
  }
  return '未知'
})

// 电池信息计算属性
const batteryLevel = computed(() => selectedDevice.value?.battery_level || 0)
const batteryStatus = computed(() => selectedDevice.value?.battery_status || '未知')
const batteryHealth = computed(() => selectedDevice.value?.battery_health || '未知')
const batteryTechnology = computed(() => selectedDevice.value?.battery_technology || '未知')
const batteryCapacity = computed(() => selectedDevice.value?.battery_capacity || '未知')
const batteryTemperature = computed(() => {
  const temp = selectedDevice.value?.battery_temperature || 0
  if (temp > 0) {
    // 确保正确的浮点数精度显示
    const rounded = Math.round(temp * 10) / 10
    return rounded.toFixed(1)
  }
  return '未知'
})
const batteryVoltage = computed(() => {
  const voltage = selectedDevice.value?.battery_voltage
  // 检查是否为有效数值（包括0，但排除NaN和undefined/null）
  if (voltage !== undefined && voltage !== null && !isNaN(voltage)) {
    // 确保正确的浮点数精度显示
    const rounded = Math.round(voltage * 1000) / 1000
    return rounded.toFixed(3)
  }
  return '未知'
})
const batteryCurrent = computed(() => {
  const current = selectedDevice.value?.battery_current
  // 检查是否为有效数值（包括0和负数，但排除NaN和undefined/null）
  if (current !== undefined && current !== null && !isNaN(current)) {
    // 转换为A并保留三位小数（电流可能是正数、负数或0）
    const currentInA = current / 1000
    return currentInA.toFixed(3)
  }
  return '未知'
})
const batteryPower = computed(() => {
  const voltage = selectedDevice.value?.battery_voltage
  const current = selectedDevice.value?.battery_current
  // 检查两个值是否都是有效数值
  if (voltage !== undefined && voltage !== null && !isNaN(voltage) &&
      current !== undefined && current !== null && !isNaN(current)) {
    // 功耗 = 电压 × 电流 (W)，保留三位小数
    const power = (voltage * current) / 1000
    return power.toFixed(3)
  }
  return '未知'
})

// 电池图标样式类
const batteryIconClass = computed(() => {
  const level = batteryLevel.value
  const status = batteryStatus.value
  
  let classes = []
  
  // 根据电量设置颜色
  if (level <= 20) {
    classes.push('low')
  } else if (level <= 50) {
    classes.push('medium')
  } else {
    classes.push('high')
  }
  
  // 根据状态设置充电样式
  if (status.includes('充电中') || status === '已充满') {
    classes.push('charging')
  }
  
  return classes.join(' ')
})

// 电池状态样式类
const batteryStatusClass = computed(() => {
  const status = batteryStatus.value
  // 检查是否包含充电类型信息（支持API和ADB两种模式）
  if (status.includes('充电中') || status.includes('AC充电中') || status.includes('USB充电中') || status.includes('无线充电中')) {
    return 'status-charging'
  } else if (status.includes('已充满')) {
    return 'status-full'
  } else if (status === '放电中') {
    return 'status-discharging'
  } else if (status === '未充电') {
    return 'status-not-charging'
  } else {
    return 'status-unknown'
  }
})

// 电池健康度样式类
const batteryHealthClass = computed(() => {
  const health = batteryHealth.value
  switch (health) {
    case '良好':
      return 'health-good'
    case '过热':
    case '过冷':
      return 'health-temperature'
    case '损坏':
    case '过压':
    case '未知故障':
      return 'health-bad'
    default:
      return 'health-unknown'
  }
})

// 存储空间图表配置
const storageChartOption = computed(() => {
  const usedPercent = selectedDevice.value?.storage_used_percent || 0
  const availablePercent = 100 - usedPercent
  const storageSize = selectedDevice.value?.storage_size || '未知'
  
  // 计算已使用的具体容量
  let usedGB = '未知'
  if (storageSize !== '未知' && usedPercent > 0) {
    // 从存储大小字符串中提取数字（如 "128G" -> 128）
    const sizeMatch = storageSize.match(/(\d+(?:\.\d+)?)/)
    if (sizeMatch) {
      const totalGB = parseFloat(sizeMatch[1])
      const used = (totalGB * usedPercent / 100).toFixed(1)
      usedGB = `${used}G`
      
      // 调试信息
      console.log('存储空间计算:', {
        总容量: storageSize,
        使用百分比: usedPercent + '%',
        已使用容量: usedGB,
        计算过程: `${totalGB}G × ${usedPercent}% = ${used}G`
      })
    }
  }
  
  return {
    backgroundColor: 'transparent',
    tooltip: {
      trigger: 'item',
      backgroundColor: 'rgba(255, 255, 255, 0.95)',
      borderColor: 'var(--theme-primary-alpha-20)',
      borderWidth: 1,
      textStyle: {
        color: '#0f172a',
        fontSize: 12,
        fontFamily: 'inherit'
      },
      formatter: function(params) {
        if (params.seriesName === '已使用') {
          return `${params.marker}<span style="color: var(--theme-primary); font-weight: 600;">${params.seriesName}</span>: ${params.value}% (${usedGB})`
        } else {
          return `${params.marker}<span style="color: #64748b;">${params.seriesName}</span>: ${params.value}%`
        }
      }
    },
    grid: {
      left: '2%',
      right: '2%',
      top: '5%',
      bottom: '5%',
      containLabel: true,
      backgroundColor: 'transparent'
    },
    xAxis: {
      type: 'value',
      max: 100,
      show: false,
      axisLine: {
        show: false
      },
      axisTick: {
        show: false
      },
      splitLine: {
        show: false
      }
    },
    yAxis: {
      type: 'category',
      data: ['存储空间'],
      show: false,
      axisLine: {
        show: false
      },
      axisTick: {
        show: false
      }
    },
    series: [
      {
        name: '已使用',
        type: 'bar',
        stack: 'total',
        data: [usedPercent],
        itemStyle: {
          color: {
            type: 'linear',
            x: 0,
            y: 0,
            x2: 1,
            y2: 0,
            colorStops: [{
              offset: 0,
              color: 'var(--theme-primary-alpha-80)'
            }, {
              offset: 1,
              color: 'var(--theme-primary)'
            }]
          },
          borderRadius: [8, 0, 0, 8],
          borderColor: 'var(--theme-primary-alpha-30)',
          borderWidth: 1
        },
        barWidth: '40%',
        z: 2,
        hoverAnimation: true,
        emphasis: {
          itemStyle: {
            color: {
              type: 'linear',
              x: 0,
              y: 0,
              x2: 1,
              y2: 0,
              colorStops: [{
                offset: 0,
                color: 'var(--theme-primary-alpha-90)'
              }, {
                offset: 1,
                color: 'var(--theme-primary)'
              }]
            },
            opacity: 1,
            shadowBlur: 8,
            shadowColor: 'var(--theme-primary-alpha-30)',
            shadowOffsetX: 0,
            shadowOffsetY: 2
          },
          focus: 'series'
        }
      },
      {
        name: '可用空间',
        type: 'bar',
        stack: 'total',
        data: [availablePercent],
        itemStyle: {
          color: 'var(--theme-primary-alpha-5)',
          borderColor: 'var(--theme-primary-alpha-15)',
          borderWidth: 1,
          borderRadius: [0, 8, 8, 0]
        },
        barWidth: '40%',
        z: 1,
        hoverAnimation: false,
        tooltip: { show: false },
        emphasis: {
          disabled: true
        }
      }
    ]
  }
})

const deviceId = computed(() => {
  const id = route.params.id
  console.log('路由参数ID:', id)
  return id
})

const allDevices = computed(() => {
  console.log('设备存储中的设备列表:', deviceStore.devices)
  return deviceStore.devices
})

const selectedDevice = computed(() => {
  const found = allDevices.value.find(d => d.id === deviceId.value)
  
  if (!found) {
    console.warn('警告: 未找到匹配的设备')
    return {
      id: deviceId.value,
      name: '设备未连接',
      model: '请检查设备连接',
      brand: '未知',
      manufacturer: '未知',
      error: '未找到设备数据'
    }
  }

  return found
})

// Tauri确认对话框函数
const tauriConfirm = async (message, title = '确认') => {
  console.log('=== Tauri确认对话框 ===')
  console.log('消息:', message)
  console.log('标题:', title)
  
  try {
    const result = await ask(message, { title })
    console.log('用户选择:', result ? '确认' : '取消')
    return result
  } catch (error) {
    console.error('Tauri对话框失败:', error)
    // 如果Tauri对话框失败，回退到原生对话框
    const result = window.confirm(`${title}\n\n${message}`)
    console.log('回退到原生对话框，用户选择:', result ? '确认' : '取消')
    return result
  }
}

const takeScreenshot = async () => {
  console.log('=== 截图点击 ===')
  
  try {
    confirm.require({
      message: `确定要对设备 ${selectedDevice.value?.name} 进行截图吗？`,
      header: '确认截图',
      icon: 'pi pi-camera',
      accept: async () => {
        console.log('用户确认截图')
        try {
          await deviceStore.takeScreenshot(selectedDevice.value.id)
          toast.add({
            severity: 'success',
            summary: '截图成功',
            detail: `设备 ${selectedDevice.value.name} 的截图已保存`,
            life: 3000
          })
          router.push(`/screenshot/${selectedDevice.value.id}`)
        } catch (error) {
          console.error('截图操作失败:', error)
          toast.add({
            severity: 'error',
            summary: '截图失败',
            detail: error.message,
            life: 5000
          })
        }
      },
      reject: () => {
        console.log('用户取消截图')
        toast.add({
          severity: 'info',
          summary: '操作取消',
          detail: '截图操作已取消',
          life: 2000
        })
      }
    })
  } catch (error) {
    console.error('截图操作失败:', error)
    toast.add({
      severity: 'error',
      summary: '截图失败',
      detail: error.message,
      life: 5000
    })
  }
}

const refreshDeviceInfo = async () => {
  try {
    // 刷新当前设备数据
    const deviceId = selectedDevice.value.id
    console.log('开始刷新设备信息，设备ID:', deviceId)
    
    await deviceStore.refreshDeviceInfo(deviceId)
    
    // 验证设备是否仍然连接
    const currentDevice = deviceStore.devices.find(d => d.id === deviceId)
    if (!currentDevice) {
      throw new Error('设备已断开连接')
    }

    console.log('设备信息刷新成功，开始检查端口转发')

    // 自动设置端口转发（无感操作）
    try {
      const portResult = await setupPortForwardSilently()
      console.log('设备刷新时端口转发检查完成，结果:', portResult)
    } catch (error) {
      console.error('端口转发设置失败，但不影响设备刷新:', error)
    }

    // 刷新成功，不显示toast（避免过多提示）
  } catch (error) {
    console.error('设备刷新失败:', error)
    toast.add({
      severity: 'error',
      summary: '刷新失败',
      detail: error.message.includes('断开') ? 
        '设备连接已断开，请重新连接' : 
        `刷新失败: ${error.message}`,
      life: 5000
    })
    
    // 自动返回设备列表
    setTimeout(() => router.push('/'), 2000)
  }
}

const copyText = async (text) => {
  try {
    await navigator.clipboard.writeText(text)
    toast.add({
      severity: 'success',
      summary: '复制成功',
      detail: '已复制到剪贴板',
      life: 2000
    })
  } catch (error) {
    // 降级方案：使用传统的复制方法
    const textArea = document.createElement('textarea')
    textArea.value = text
    document.body.appendChild(textArea)
    textArea.select()
    try {
      document.execCommand('copy')
      toast.add({
        severity: 'success',
        summary: '复制成功',
        detail: '已复制到剪贴板',
        life: 2000
      })
    } catch (fallbackError) {
      toast.add({
        severity: 'error',
        summary: '复制失败',
        detail: '无法复制到剪贴板',
        life: 3000
      })
    } finally {
      document.body.removeChild(textArea)
    }
  }
}

const copyToClipboard = async (text) => {
  try {
    await navigator.clipboard.writeText(text)
    // 复制成功，不显示toast（避免过多提示）
  } catch (error) {
    // 降级方案：使用传统的复制方法
    const textArea = document.createElement('textarea')
    textArea.value = text
    document.body.appendChild(textArea)
    textArea.select()
    try {
      document.execCommand('copy')
      // 复制成功，不显示toast（避免过多提示）
    } catch (fallbackError) {
      toast.add({
        severity: 'error',
        summary: '复制失败',
        detail: '无法复制到剪贴板',
        life: 3000
      })
    }
    document.body.removeChild(textArea)
  }
}

// 滚动到指定区域
const scrollToSection = (sectionId) => {
  console.log('尝试滚动到:', sectionId)
  const element = document.getElementById(sectionId)
  console.log('找到元素:', element)
  
  if (element) {
    // 获取滚动容器（device-detail-root）
    const scrollContainer = document.querySelector('.device-detail-root')
    console.log('找到滚动容器:', scrollContainer)
    
    if (scrollContainer) {
      // 计算目标滚动位置
      // 左侧导航栏内容开始位置：top(80px) + padding(1.2rem ≈ 19.2px) = 99.2px
      // 右侧内容区域padding：1.2rem ≈ 19.2px
      // 对齐偏移量：应该是1.2rem，让右侧标题与左侧导航栏内容对齐
      const navbarTop = 80
      const navbarPadding = 19.2
      const contentPadding = 19.2
      const alignmentOffset = contentPadding // 使用1.2rem作为对齐偏移量
      
      // 获取元素相对于滚动容器的位置
      const elementRect = element.getBoundingClientRect()
      const containerRect = scrollContainer.getBoundingClientRect()
      const elementOffsetFromContainer = elementRect.top - containerRect.top + scrollContainer.scrollTop
      
      console.log('elementRect.top:', elementRect.top)
      console.log('containerRect.top:', containerRect.top)
      console.log('scrollContainer.scrollTop:', scrollContainer.scrollTop)
      console.log('elementOffsetFromContainer (元素相对于容器顶部):', elementOffsetFromContainer)
      console.log('alignmentOffset (计算出的对齐偏移量):', alignmentOffset)
      
      // 计算目标滚动位置：让元素顶部出现在距离容器顶部alignmentOffset的位置
      const targetScrollTop = elementOffsetFromContainer - alignmentOffset
      
      console.log('目标滚动位置:', targetScrollTop)
      
      // 平滑滚动到目标位置
      scrollContainer.scrollTo({
        top: targetScrollTop,
        behavior: 'smooth'
      })
      console.log('滚动完成，已调整位移')
    } else {
      console.error('未找到滚动容器')
    }
  }
}

// 截图相关方法
const captureScreenshot = async () => {
  if (!selectedDevice.value?.id) {
    toast.add({
      severity: 'warn',
      summary: '提示',
      detail: '请先选择设备',
      life: 2000
    })
    return
  }

  isCapturingScreenshot.value = true
  
  // 设置超时机制，5秒后自动取消
  const timeoutPromise = new Promise((_, reject) => {
    setTimeout(() => reject(new Error('截图超时')), 5000)
  })
  
  try {
    const screenshotPromise = invoke('screen_cap_base64', {
      deviceId: selectedDevice.value.id
    })
    const base64Data = await Promise.race([screenshotPromise, timeoutPromise])
    
    // 直接使用Base64数据作为图片源
    screenshotPath.value = `data:image/png;base64,${base64Data}`
    
    // 自动获取UI布局
    const uiLayoutSuccess = await refreshUILayoutWithRetry()
    
    // 只有UI布局也成功时才显示完成提示
    if (uiLayoutSuccess) {
      toast.add({
        severity: 'success',
        summary: '更新完成',
        detail: '截图和UI布局已更新',
        life: 2000
      })
    } else {
      // UI布局失败，只显示截图成功
      toast.add({
        severity: 'warn',
        summary: '部分完成',
        detail: '截图成功，但UI布局获取失败',
        life: 3000
      })
    }
  } catch (error) {
    console.error('截图失败:', error)
    toast.add({
      severity: 'error',
      summary: '截图失败',
      detail: error.message || error.toString(),
      life: 3000
    })
  } finally {
    isCapturingScreenshot.value = false
  }
}

const refreshScreenshot = async () => {
  await captureScreenshot()
}

// 更新UI方法 - 同时获取截图和UI布局
const updateUI = async () => {
  await captureScreenshot()
}

// 仅更新UI布局方法
const updateUILayoutOnly = async () => {
  if (!selectedDevice.value?.id) {
    toast.add({
      severity: 'warn',
      summary: '请先选择设备',
      life: 2000
    })
    return
  }
  
  try {
    const success = await refreshUILayout(true) // 显示成功提示
    if (!success) {
      // 如果refreshUILayout返回false，说明操作未成功，显示失败提示
      toast.add({
        severity: 'error',
        summary: '更新失败',
        detail: 'UI布局获取失败',
        life: 3000
      })
    }
  } catch (error) {
    console.error('更新UI布局失败:', error)
    toast.add({
      severity: 'error',
      summary: '更新失败',
      detail: error.message || '无法更新UI布局',
      life: 3000
    })
  }
}


// 检查uiautomator服务是否被占用
const checkUIAutomatorService = async () => {
  if (!selectedDevice.value?.id) return null
  
  try {
    console.log('开始检查uiautomator服务占用情况')
    
    // 使用diagnose_service_status API来获取设备状态信息
    const diagnostics = await invoke('diagnose_service_status', {
      deviceId: selectedDevice.value.id
    })
    
    console.log('设备诊断信息:', diagnostics)
    
    // 在诊断信息中查找uiautomator相关信息
    const lines = diagnostics.split('\n')
    for (const line of lines) {
      if (line.includes('⚠️ uiautomator服务被占用:')) {
        console.log('检测到uiautomator服务被占用:', line)
        
        // 从行中提取进程信息
        const match = line.match(/app=ProcessRecord\{[^}]+ (\d+):([^/]+)\//)
        if (match) {
          const serviceInfo = {
            pid: match[1],
            packageName: match[2]
          }
          return serviceInfo
        }
      }
    }
    
    console.log('未检测到uiautomator服务被占用')
    return null
  } catch (error) {
    console.error('检查uiautomator服务失败:', error)
    return null
  }
}

// 停止uiautomator应用
const stopUIAutomatorApp = async (packageName) => {
  if (!selectedDevice.value?.id) return false
  
  try {
    console.log('尝试停止uiautomator应用:', packageName)
    
    // 使用am force-stop命令停止应用
    const result = await invoke('force_stop_app', {
      deviceId: selectedDevice.value.id,
      packageName: packageName
    })
    
    console.log('应用停止结果:', result)
    return result
  } catch (error) {
    console.error('停止uiautomator应用失败:', error)
    return false
  }
}

// 服务状态弹窗相关
const serviceDialogVisible = ref(false)
const serviceDialogLoading = ref(false)
const serviceDialogResolve = ref(null)
const serviceDialogHeader = ref('')
const serviceDialogTitle = ref('')
const serviceDialogMessage = ref('')
const serviceDialogIcon = ref('')
const serviceDialogIconColor = ref('')
const serviceDialogActionLabel = ref('')
const serviceDialogActionIcon = ref('')
const serviceDialogActionClass = ref('')
const serviceDialogAction = ref(null) // 存储要执行的操作函数

// 显示uiautomator进程终止确认弹窗
const showUIAutomatorKillDialog = (serviceInfo) => {
  return new Promise((resolve) => {
    // 防止重复打开弹窗
    if (serviceDialogVisible.value) {
      console.log('弹窗已打开，忽略重复请求')
      resolve(false)
      return
    }
    
    
    // 使用统一的弹窗配置
    serviceDialogHeader.value = 'uiautomator服务被占用'
    serviceDialogTitle.value = ''
    serviceDialogMessage.value = `检测到uiautomator服务被${serviceInfo.packageName}占用，是否停止此应用以释放uiautomator服务？`
    serviceDialogIcon.value = 'pi pi-exclamation-triangle'
    serviceDialogIconColor.value = '#f59e0b'
    serviceDialogActionLabel.value = '停止应用'
    serviceDialogActionIcon.value = 'pi pi-check'
    serviceDialogActionClass.value = 'p-button-primary'
    serviceDialogAction.value = async () => {
      const success = await stopUIAutomatorApp(serviceInfo.packageName)
      if (success) {
        return true
      } else {
        throw new Error('停止应用失败')
      }
    }
    
    serviceDialogResolve.value = resolve
    serviceDialogVisible.value = true
  })
}


// 显示服务状态切换确认弹窗
const showServiceDialog = (isOnline) => {
  return new Promise((resolve) => {
    // 防止重复打开弹窗
    if (serviceDialogVisible.value) {
      console.log('服务弹窗已打开，忽略重复请求')
      resolve(false)
      return
    }
    
    
    if (isOnline) {
      // 服务在线，询问是否关闭
      serviceDialogHeader.value = '关闭服务'
      serviceDialogTitle.value = ''
      serviceDialogMessage.value = '服务当前在线，是否要关闭服务？'
      serviceDialogIcon.value = 'pi pi-exclamation-triangle'
      serviceDialogIconColor.value = '#ef4444'
      serviceDialogActionLabel.value = '关闭'
      serviceDialogActionIcon.value = 'pi pi-times'
      serviceDialogActionClass.value = 'p-button-primary'
      serviceDialogAction.value = () => toggleRemoteService(false)
    } else {
      // 服务离线，询问是否开启
      serviceDialogHeader.value = '开启服务'
      serviceDialogTitle.value = ''
      serviceDialogMessage.value = '服务当前离线，是否要在手机中开启服务端？开启后可以在电脑上获取更详细的设备信息。'
      serviceDialogIcon.value = 'pi pi-info-circle'
      serviceDialogIconColor.value = '#3b82f6'
      serviceDialogActionLabel.value = '开启'
      serviceDialogActionIcon.value = 'pi pi-check'
      serviceDialogActionClass.value = 'p-button-primary'
      serviceDialogAction.value = () => toggleRemoteService(true)
    }
    
    serviceDialogResolve.value = resolve
    serviceDialogVisible.value = true
  })
}

// 处理服务弹窗的确认
const handleServiceDialogAccept = async () => {
  console.log('用户确认服务操作')
  serviceDialogLoading.value = true
  
  try {
    if (serviceDialogAction.value) {
      await serviceDialogAction.value()
    }
    serviceDialogVisible.value = false
    if (serviceDialogResolve.value) {
      serviceDialogResolve.value(true)
      serviceDialogResolve.value = null
    }
  } catch (error) {
    console.error('服务操作失败:', error)
    // 即使失败也要关闭弹窗
    serviceDialogVisible.value = false
    if (serviceDialogResolve.value) {
      serviceDialogResolve.value(false)
      serviceDialogResolve.value = null
    }
  } finally {
    serviceDialogLoading.value = false
  }
}

// 处理弹窗关闭事件（用户主动关闭，如点击X或ESC）
const handleDialogHide = () => {
  console.log('用户主动关闭弹窗')
  serviceDialogLoading.value = false
  serviceDialogVisible.value = false
  if (serviceDialogResolve.value) {
    serviceDialogResolve.value(false)
    serviceDialogResolve.value = null
  }
}

// 处理服务弹窗的取消
const handleServiceDialogReject = () => {
  console.log('用户取消服务操作')
  serviceDialogLoading.value = false // 重置loading状态
  serviceDialogVisible.value = false
  if (serviceDialogResolve.value) {
    serviceDialogResolve.value(false)
    serviceDialogResolve.value = null
  }
}

// 带重试的UI布局获取函数
const refreshUILayoutWithRetry = async () => {
  const result = await refreshUILayout()
  
  // 如果第一次失败，等待2秒后重试一次
  if (!result) {
    console.log('UI布局获取失败，2秒后重试...')
    await new Promise(resolve => setTimeout(resolve, 2000))
    return await refreshUILayout()
  }
  
  return result
}

// UI分析相关方法
const refreshUILayout = async (showSuccessToast = false) => {
  if (!selectedDevice.value?.id) return false
  
  isLoadingUILayout.value = true
  
  // 设置超时机制，10秒后自动取消
  const timeoutPromise = new Promise((_, reject) => {
    setTimeout(() => reject(new Error('获取UI布局超时')), 10000)
  })
  
  try {
    const xmlContentPromise = invoke('get_ui_layout', { deviceId: selectedDevice.value.id })
    const xmlContent = await Promise.race([xmlContentPromise, timeoutPromise])
    
    const parsedData = parseUILayoutXML(xmlContent)
    uiTree.value = parsedData.tree
    uiElements.value = parsedData.elements
    
    // 初始化展开状态 - 保留用户已设置的展开状态，只添加新的默认展开节点
    // 首先清理不存在的节点ID
    const existingNodeIds = new Set()
    const collectNodeIds = (tree) => {
      for (const node of tree) {
        existingNodeIds.add(node.id)
        if (node.children && node.children.length > 0) {
          collectNodeIds(node.children)
        }
      }
    }
    collectNodeIds(uiTree.value)
    
    // 清理不存在的节点ID
    for (const nodeId in expandedNodes.value) {
      if (!existingNodeIds.has(nodeId)) {
        delete expandedNodes.value[nodeId]
      }
    }
    
    // 然后初始化默认展开状态
    initializeExpandedNodes(uiTree.value)
    
    // 重置用户手动操作标志，允许新的UI布局使用自动展开功能
    userManualToggle.value = false
    // UI布局更新成功，根据参数决定是否显示toast
    if (showSuccessToast) {
      toast.add({ 
        severity: 'success', 
        summary: 'UI布局已更新', 
        life: 2000 
      })
    }
    return true // 返回成功状态
  } catch (error) {
    console.error('获取UI布局失败:', error)
    console.log('错误类型:', typeof error)
    console.log('错误消息:', error.message)
    console.log('错误字符串:', error.toString())
    
    // 检查uiautomator服务是否被占用（所有错误都检查）
    console.log('UI布局获取失败，检查uiautomator服务占用情况')
    const serviceInfo = await checkUIAutomatorService()
    if (serviceInfo) {
      console.log('检测到uiautomator服务被占用，显示确认弹窗')
      try {
        // 显示确认弹窗
        const confirmed = await showUIAutomatorKillDialog(serviceInfo)
        console.log('用户选择结果:', confirmed)
        if (confirmed) {
          // 进程终止成功，不显示toast（避免过多提示）
          // 终止进程后，等待2秒再返回false，让调用方决定是否重试
          setTimeout(() => {
            console.log('进程终止完成，可以重试UI布局获取')
          }, 2000)
          return false // 当前操作未成功，等待重试
        } else {
          // 用户取消终止，不显示任何成功提示
          console.log('用户取消终止进程')
          return false // 用户取消，操作未成功
        }
      } catch (dialogError) {
        console.error('弹窗处理失败:', dialogError)
        return false // 弹窗处理失败
      }
    } else {
      console.log('未检测到uiautomator服务被占用')
    }
    
    // 如果没有检测到uiautomator服务被占用，显示错误toast
    if (!serviceInfo) {
      toast.add({ 
        severity: 'error', 
        summary: '获取UI布局失败', 
        life: 3000 
      })
    }
    return false // 返回失败状态
  } finally {
    isLoadingUILayout.value = false
  }
}

const parseUILayoutXML = (xmlContent) => {
  try {
    const parser = new DOMParser()
    const doc = parser.parseFromString(xmlContent, 'text/xml')
    const hierarchy = doc.querySelector('hierarchy')
    
    if (!hierarchy) {
      throw new Error('无法解析UI布局XML')
    }
    
    const elements = []
    const tree = []
    let elementCounter = 0 // 用于生成唯一ID
    
    const parseNode = (node, parent = null, level = 0) => {
      const bounds = node.getAttribute('bounds')
      const boundsMatch = bounds?.match(/\[(\d+),(\d+)\]\[(\d+),(\d+)\]/)
      
      const element = {
        id: `element_${elementCounter++}`, // 生成唯一ID
        index: node.getAttribute('index') || '0',
        class: node.getAttribute('class') || '',
        package: node.getAttribute('package') || '',
        text: node.getAttribute('text') || '',
        contentDesc: node.getAttribute('content-desc') || '',
        resourceId: node.getAttribute('resource-id') || '',
        clickable: node.getAttribute('clickable') === 'true',
        scrollable: node.getAttribute('scrollable') === 'true',
        enabled: node.getAttribute('enabled') === 'true',
        selected: node.getAttribute('selected') === 'true',
        checkable: node.getAttribute('checkable') === 'true',
        checked: node.getAttribute('checked') === 'true',
        focusable: node.getAttribute('focusable') === 'true',
        focused: node.getAttribute('focused') === 'true',
        longClickable: node.getAttribute('long-clickable') === 'true',
        password: node.getAttribute('password') === 'true',
        bounds: bounds || '',
        boundsRect: boundsMatch ? {
          left: parseInt(boundsMatch[1]),
          top: parseInt(boundsMatch[2]),
          right: parseInt(boundsMatch[3]),
          bottom: parseInt(boundsMatch[4])
        } : null,
        children: [],
        level,
        parent: parent
      }
      
      // 只有当元素有有效的bounds时才添加到elements数组中
      // 这样可以确保可视化树显示所有元素，但只有有bounds的元素才能被选择
      if (element.boundsRect && isValidBounds(element.boundsRect)) {
        elements.push(element)
      }
      
      // 解析子节点
      const childNodes = node.children
      for (let i = 0; i < childNodes.length; i++) {
        const childElement = parseNode(childNodes[i], element, level + 1)
        element.children.push(childElement)
      }
      
      return element
    }
    
    // 解析根节点
    const rootNode = hierarchy.querySelector('node')
    if (rootNode) {
      const rootElement = parseNode(rootNode)
      tree.push(rootElement)
    }
    
    return { tree, elements }
  } catch (error) {
    console.error('解析UI布局XML失败:', error)
    throw error
  }
}

const selectUIElementFromTree = (treeNode) => {
  // 从视觉树中选择元素时，需要找到uiElements中对应的元素
  const elementInArray = uiElements.value.find(e => e.id === treeNode.id)
  if (elementInArray) {
    selectedElement.value = elementInArray
    // 自动展开父节点，确保选中的元素可见
    autoExpandParentNodes(elementInArray)
  }
}

const selectUIElement = (element) => {
  // 确保选择的是uiElements中的元素，而不是树形结构中的元素
  const elementInArray = uiElements.value.find(e => e.id === element.id)
  if (elementInArray) {
    selectedElement.value = elementInArray
  } else {
    selectedElement.value = element
  }
  
  // 自动展开父节点，确保选中的元素在视觉树中可见
  if (selectedElement.value) {
    console.log('选中UI元素:', selectedElement.value.id, '类名:', selectedElement.value.class)
    autoExpandParentNodes(selectedElement.value)
    
    // 延迟一帧后滚动到选中的节点，确保展开动画完成
    nextTick(() => {
      scrollToSelectedNode()
    })
  }
}

// 检查元素是否在视觉树中被收缩（不可见）
const isElementCollapsedInTree = (element) => {
  if (!element) return false
  
  // 检查元素本身是否在视觉树中
  const elementInTree = findNodeInTree(uiTree.value, element.id)
  if (!elementInTree) return true // 如果元素不在树中，认为是被隐藏的
  
  // 递归检查父节点是否被收缩
  let currentParent = element.parent
  while (currentParent) {
    // 检查父节点是否在视觉树中被收缩
    const parentInTree = findNodeInTree(uiTree.value, currentParent.id)
    if (parentInTree) {
      // 检查父节点是否在展开状态中
      const isParentExpanded = expandedNodes.value[currentParent.id]
      if (!isParentExpanded) {
        return true
      }
    }
    currentParent = currentParent.parent
  }
  return false
}

// 在视觉树中查找节点
const findNodeInTree = (tree, nodeId) => {
  for (const node of tree) {
    if (node.id === nodeId) {
      return node
    }
    if (node.children && node.children.length > 0) {
      const found = findNodeInTree(node.children, nodeId)
      if (found) return found
    }
  }
  return null
}

// 检查节点是否展开（这里需要与UITreeNode组件的展开状态同步）
const expandedNodes = ref({})
// 跟踪用户是否手动操作了展开状态
const userManualToggle = ref(false)

// 初始化展开状态，默认展开前两级
const initializeExpandedNodes = (tree, level = 0) => {
  for (const node of tree) {
    // 默认展开前两级，但只有在expandedNodes中没有明确设置时才添加
    if (level < 2 && !expandedNodes.value[node.id]) {
      expandedNodes.value[node.id] = true
    }
    if (node.children && node.children.length > 0) {
      initializeExpandedNodes(node.children, level + 1)
    }
  }
}

// 获取应该高亮的节点ID（如果选中元素被收缩，则自动展开父节点并高亮选中元素）
const highlightedNodeId = computed(() => {
  if (!selectedElement.value) return null
  
  // 检查选中元素是否在视觉树中可见
  const elementInTree = findNodeInTree(uiTree.value, selectedElement.value.id)
  if (!elementInTree) {
    console.warn('选中的元素不在视觉树中:', selectedElement.value.id)
    return null
  }
  
  // 只有在用户没有手动操作展开状态时，才自动展开父节点
  if (!userManualToggle.value && isElementCollapsedInTree(selectedElement.value)) {
    autoExpandParentNodes(selectedElement.value)
  }
  
  return selectedElement.value.id
})

// 自动展开父节点，确保选中的元素在视觉树中可见
const autoExpandParentNodes = (element) => {
  if (!element) return
  
  // 首先检查元素本身是否在视觉树中
  const elementInTree = findNodeInTree(uiTree.value, element.id)
  if (!elementInTree) {
    console.warn('选中的元素不在视觉树中:', element.id)
    return
  }
  
  console.log('开始自动展开父节点，目标元素:', element.id, '类名:', element.class)
  
  // 展开所有父节点，确保选中元素可见
  let currentParent = element.parent
  let expandedCount = 0
  
  while (currentParent) {
    const parentInTree = findNodeInTree(uiTree.value, currentParent.id)
    if (parentInTree) {
      // 检查父节点是否已经展开
      const isAlreadyExpanded = expandedNodes.value[currentParent.id]
      if (!isAlreadyExpanded) {
        expandedNodes.value[currentParent.id] = true
        expandedCount++
        console.log('展开父节点:', currentParent.id, '类名:', currentParent.class)
      }
    }
    currentParent = currentParent.parent
  }
  
  // 不强制展开当前元素本身，避免用户刚收缩又被还原
  
  console.log(`自动展开完成，共展开了 ${expandedCount} 个父节点`)
}

// 检查节点是否展开
const isNodeExpanded = (node) => {
  return expandedNodes.value[node.id]
}

// 处理节点展开/收缩状态变化
const handleNodeToggleExpanded = (nodeId, isExpanded) => {
  console.log('=== 处理节点展开状态变化 ===')
  console.log('节点ID:', nodeId)
  console.log('目标状态:', isExpanded ? '展开' : '收缩')
  console.log('当前状态:', expandedNodes.value[nodeId] ? '已展开' : '已收缩')
  
  // 标记用户手动操作了展开状态
  userManualToggle.value = true
  
  if (isExpanded) {
    expandedNodes.value[nodeId] = true
    console.log('✅ 添加节点到展开状态:', nodeId)
  } else {
    delete expandedNodes.value[nodeId]
    console.log('❌ 从展开状态中删除节点:', nodeId)
  }
  
  console.log('更新后的展开节点数量:', Object.keys(expandedNodes.value).length)
  console.log('当前展开的节点:', Object.keys(expandedNodes.value))
  console.log('=== 处理完成 ===')
}

const handleNodeHover = (node) => {
  hoveredElement.value = node
}

// 滚动到选中的节点
const scrollToSelectedNode = () => {
  if (!selectedElement.value || !uiTreeContainer.value) return
  
  // 查找选中节点在DOM中的元素
  const selectedNodeElement = uiTreeContainer.value.querySelector(`[data-node-id="${selectedElement.value.id}"]`)
  if (selectedNodeElement) {
    selectedNodeElement.scrollIntoView({
      behavior: 'smooth',
      block: 'center',
      inline: 'nearest'
    })
  } else {
    // 如果找不到特定元素，尝试通过类名查找
    const nodeElements = uiTreeContainer.value.querySelectorAll('.ui-tree-node')
    for (const nodeElement of nodeElements) {
      if (nodeElement.textContent.includes(selectedElement.value.class)) {
        nodeElement.scrollIntoView({
          behavior: 'smooth',
          block: 'center',
          inline: 'nearest'
        })
        break
      }
    }
  }
}

const getElementHighlightStyle = (element) => {
  if (!element.boundsRect || !screenshotImage.value) return {}
  
  const img = screenshotImage.value
  const container = img.parentElement
  
  // 强制重新获取最新的图片和容器尺寸
  const imgRect = img.getBoundingClientRect()
  const containerRect = container.getBoundingClientRect()
  
  // 获取容器的内边距
  const containerStyle = window.getComputedStyle(container)
  const paddingLeft = parseFloat(containerStyle.paddingLeft) || 0
  const paddingTop = parseFloat(containerStyle.paddingTop) || 0
  
  // 计算图片在容器中的偏移量（居中显示）
  const imgOffsetX = (containerRect.width - imgRect.width) / 2 + paddingLeft
  const imgOffsetY = (containerRect.height - imgRect.height) / 2 + paddingTop
  
  // 计算缩放比例
  const scaleX = imgRect.width / img.naturalWidth
  const scaleY = imgRect.height / img.naturalHeight
  
  // 计算UI元素在截图中的相对位置
  const left = element.boundsRect.left * scaleX + imgOffsetX
  const top = element.boundsRect.top * scaleY + imgOffsetY
  const width = (element.boundsRect.right - element.boundsRect.left) * scaleX
  const height = (element.boundsRect.bottom - element.boundsRect.top) * scaleY
  
  return {
    position: 'absolute',
    left: `${Math.round(left)}px`,
    top: `${Math.round(top)}px`,
    width: `${Math.round(width)}px`,
    height: `${Math.round(height)}px`,
    pointerEvents: 'none',
    zIndex: 100
  }
}

// 将原始 boundsRect 映射到容器坐标，供 UI 信息展示
const getMappedBounds = (boundsRect) => {
  if (!boundsRect || !screenshotImage.value) return { left: 0, top: 0, width: 0, height: 0 }

  const img = screenshotImage.value
  const container = img.parentElement

  // 强制重新获取最新的图片和容器尺寸
  const imgRect = img.getBoundingClientRect()
  const containerRect = container.getBoundingClientRect()

  // 获取容器的内边距
  const containerStyle = window.getComputedStyle(container)
  const paddingLeft = parseFloat(containerStyle.paddingLeft) || 0
  const paddingTop = parseFloat(containerStyle.paddingTop) || 0

  const offsetX = (containerRect.width - imgRect.width) / 2 + paddingLeft
  const offsetY = (containerRect.height - imgRect.height) / 2 + paddingTop

  const scaleX = imgRect.width / img.naturalWidth
  const scaleY = imgRect.height / img.naturalHeight

  const left = Math.round(boundsRect.left * scaleX + offsetX)
  const top = Math.round(boundsRect.top * scaleY + offsetY)
  const width = Math.round((boundsRect.right - boundsRect.left) * scaleX)
  const height = Math.round((boundsRect.bottom - boundsRect.top) * scaleY)

  return { left, top, width, height }
}

const mappedBounds = computed(() => {
  return selectedElement.value?.boundsRect
    ? getMappedBounds(selectedElement.value.boundsRect)
    : { left: 0, top: 0, width: 0, height: 0 }
})

const centerPoint = computed(() => {
  if (!selectedElement.value?.boundsRect) {
    return { x: 0, y: 0 }
  }
  const bounds = selectedElement.value.boundsRect
  return {
    x: Math.round((bounds.left + bounds.right) / 2),
    y: Math.round((bounds.top + bounds.bottom) / 2)
  }
})

const handleScreenshotMouseMove = (event) => {
  // 获取容器元素（screenshot-content）
  const container = event.target.parentElement
  
  // 更新鼠标坐标 - 使用容器的坐标系统
  const rect = container.getBoundingClientRect()
  const x = Math.round(event.clientX - rect.left)
  const y = Math.round(event.clientY - rect.top)
  
  // 将图片坐标转换为手机屏幕的实际坐标
  let actualCoordinates = { x, y }
  if (screenshotImage.value) {
    const img = screenshotImage.value
    const imgRect = img.getBoundingClientRect()
    
    // 获取容器的内边距
    const containerStyle = window.getComputedStyle(container)
    const paddingLeft = parseFloat(containerStyle.paddingLeft) || 0
    const paddingTop = parseFloat(containerStyle.paddingTop) || 0
    
    // 计算图片在容器中的偏移量（居中显示）
    const imgOffsetX = (rect.width - imgRect.width) / 2 + paddingLeft
    const imgOffsetY = (rect.height - imgRect.height) / 2 + paddingTop
    
    // 计算缩放比例
    const scaleX = imgRect.width / img.naturalWidth
    const scaleY = imgRect.height / img.naturalHeight
    
    // 将容器坐标转换为手机屏幕的实际坐标
    const actualX = Math.round((x - imgOffsetX) / scaleX)
    const actualY = Math.round((y - imgOffsetY) / scaleY)
    
    // 确保坐标在有效范围内
    if (actualX >= 0 && actualX <= img.naturalWidth && actualY >= 0 && actualY <= img.naturalHeight) {
      actualCoordinates = { x: actualX, y: actualY }
    }
  }
  
  mouseCoordinates.value = actualCoordinates
  showCoordinates.value = true
  
  // 如果已经有选中的元素，则不显示悬停效果
  if (selectedElement.value) {
    hoveredElement.value = null
    event.target.style.cursor = 'default'
    return
  }
  
  // 鼠标悬停效果
  // 找到悬停位置对应的UI元素
  const element = findElementAtPosition(x, y, false) // 悬停时优先选择子控件
  
  // 更新悬停状态
  hoveredElement.value = element
  
  // 更新鼠标样式
  event.target.style.cursor = 'default'
}

const handleScreenshotMouseLeave = () => {
  // 鼠标离开截图区域，清除悬停状态和坐标显示
  hoveredElement.value = null
  showCoordinates.value = false
}

const handleScreenshotClick = (event) => {
  // 点击截图区域，可以用于选择UI元素
  // 获取容器元素（screenshot-content）
  const container = event.target.parentElement
  const rect = container.getBoundingClientRect()
  const x = event.clientX - rect.left
  const y = event.clientY - rect.top
  
  // 如果已经有选中的元素，则点击任意位置都取消选中
  if (selectedElement.value) {
    selectedElement.value = null
    return
  }
  
  // 找到点击位置对应的UI元素
  const clickedElement = findElementAtPositionWithCycle(x, y, false) // 截图点击优先选择子控件
  
  if (clickedElement) {
    selectUIElement(clickedElement)
  }
}

// 存储点击位置和对应的元素列表，用于循环选择
const clickPositionCache = ref({ x: 0, y: 0, elements: [], currentIndex: 0 })

const findElementAtPositionWithCycle = (x, y, preferParent = false) => {
  // 根据点击位置找到对应的UI元素，支持循环选择重叠元素
  if (!screenshotImage.value) return null
  
  const img = screenshotImage.value
  const container = img.parentElement
  
  // 强制重新获取最新的图片和容器尺寸
  const imgRect = img.getBoundingClientRect()
  const containerRect = container.getBoundingClientRect()
  
  // 获取容器的内边距
  const containerStyle = window.getComputedStyle(container)
  const paddingLeft = parseFloat(containerStyle.paddingLeft) || 0
  const paddingTop = parseFloat(containerStyle.paddingTop) || 0
  
  // 计算图片在容器中的偏移量（居中显示）
  const imgOffsetX = (containerRect.width - imgRect.width) / 2 + paddingLeft
  const imgOffsetY = (containerRect.height - imgRect.height) / 2 + paddingTop
  
  // 计算缩放比例
  const scaleX = imgRect.width / img.naturalWidth
  const scaleY = imgRect.height / img.naturalHeight
  
  // 将点击坐标转换为截图坐标
  const screenshotX = (x - imgOffsetX) / scaleX
  const screenshotY = (y - imgOffsetY) / scaleY
  
  // 找到所有包含该点的UI元素
  const containingElements = []
  for (const element of uiElements.value) {
    if (element.boundsRect && isValidBounds(element.boundsRect)) {
      if (isPointInBounds(screenshotX, screenshotY, element.boundsRect)) {
        containingElements.push(element)
      }
    }
  }
  
  // 如果没有找到任何元素，返回null
  if (containingElements.length === 0) {
    clickPositionCache.value = { x: 0, y: 0, elements: [], currentIndex: 0 }
    return null
  }
  
  // 如果有多个元素，按照UiAutomatorViewer的逻辑排序
  if (containingElements.length > 1) {
    containingElements.sort((a, b) => {
      const areaA = calculateElementArea(a)
      const areaB = calculateElementArea(b)
      
      if (preferParent) {
        // 优先选择父控件：层级浅的优先，面积大的优先
        const levelA = a.level || 0
        const levelB = b.level || 0
        if (levelA !== levelB) {
          return levelA - levelB
        }
        return areaB - areaA
      } else {
        // 优先选择子控件：面积小的优先，层级深的优先
        if (areaA !== areaB) {
          return areaA - areaB
        }
        const levelA = a.level || 0
        const levelB = b.level || 0
        return levelB - levelA
      }
    })
  }
  
  // 检查是否是同一个点击位置
  const tolerance = 5 // 5像素的容差
  const isSamePosition = Math.abs(clickPositionCache.value.x - x) < tolerance && 
                        Math.abs(clickPositionCache.value.y - y) < tolerance
  
  if (isSamePosition && clickPositionCache.value.elements.length > 1) {
    // 同一个位置，循环选择下一个元素
    clickPositionCache.value.currentIndex = (clickPositionCache.value.currentIndex + 1) % clickPositionCache.value.elements.length
    return clickPositionCache.value.elements[clickPositionCache.value.currentIndex]
  } else {
    // 新位置，重置缓存
    clickPositionCache.value = {
      x: x,
      y: y,
      elements: containingElements,
      currentIndex: 0
    }
    return containingElements[0]
  }
}

const findElementAtPosition = (x, y, preferParent = false) => {
  // 根据点击位置找到对应的UI元素
  if (!screenshotImage.value) return null
  
  const img = screenshotImage.value
  const container = img.parentElement
  
  // 强制重新获取最新的图片和容器尺寸
  const imgRect = img.getBoundingClientRect()
  const containerRect = container.getBoundingClientRect()
  
  // 获取容器的内边距
  const containerStyle = window.getComputedStyle(container)
  const paddingLeft = parseFloat(containerStyle.paddingLeft) || 0
  const paddingTop = parseFloat(containerStyle.paddingTop) || 0
  
  // 计算图片在容器中的偏移量（居中显示）
  const imgOffsetX = (containerRect.width - imgRect.width) / 2 + paddingLeft
  const imgOffsetY = (containerRect.height - imgRect.height) / 2 + paddingTop
  
  // 计算缩放比例
  const scaleX = imgRect.width / img.naturalWidth
  const scaleY = imgRect.height / img.naturalHeight
  
  // 将点击坐标转换为截图坐标
  const screenshotX = (x - imgOffsetX) / scaleX
  const screenshotY = (y - imgOffsetY) / scaleY
  
  // 找到所有包含该点的UI元素（包括所有有bounds的元素）
  const containingElements = []
  for (const element of uiElements.value) {
    if (element.boundsRect && isValidBounds(element.boundsRect)) {
      if (isPointInBounds(screenshotX, screenshotY, element.boundsRect)) {
        containingElements.push(element)
      }
    }
  }
  
  // 如果没有找到任何元素，返回null
  if (containingElements.length === 0) {
    return null
  }
  
  // 如果只有一个元素，直接返回
  if (containingElements.length === 1) {
    return containingElements[0]
  }
  
  // 如果有多个元素，按照UiAutomatorViewer的逻辑选择
  containingElements.sort((a, b) => {
    const areaA = calculateElementArea(a)
    const areaB = calculateElementArea(b)
    
    if (preferParent) {
      // 优先选择父控件：层级浅的优先，面积大的优先
      const levelA = a.level || 0
      const levelB = b.level || 0
      if (levelA !== levelB) {
        return levelA - levelB
      }
      return areaB - areaA
    } else {
      // 优先选择子控件：面积小的优先，层级深的优先
    if (areaA !== areaB) {
      return areaA - areaB
    }
    const levelA = a.level || 0
    const levelB = b.level || 0
    return levelB - levelA
    }
  })
  
  return containingElements[0]
}

// 检查bounds是否有效
const isValidBounds = (boundsRect) => {
  return boundsRect && 
         boundsRect.left >= 0 && 
         boundsRect.top >= 0 && 
         boundsRect.right > boundsRect.left && 
         boundsRect.bottom > boundsRect.top
}

// 检查点是否在bounds内
const isPointInBounds = (x, y, boundsRect) => {
  return x >= boundsRect.left && 
         x <= boundsRect.right && 
         y >= boundsRect.top && 
         y <= boundsRect.bottom
}

// 计算UI元素的面积
const calculateElementArea = (element) => {
  if (!element.boundsRect) return Infinity
  
  const width = element.boundsRect.right - element.boundsRect.left
  const height = element.boundsRect.bottom - element.boundsRect.top
  return width * height
}

const handleScreenshotError = () => {
  screenshotPath.value = ''
  toast.add({
    severity: 'warn',
    summary: '图片加载失败',
    detail: '请重新获取截图',
    life: 2000
  })
}

// 图片加载完成后重新计算UI元素位置
const handleImageLoad = () => {
  // 强制重新渲染UI元素高亮框
  nextTick(() => {
    // 触发响应式更新
    uiElements.value = [...uiElements.value]
  })
}

// 监听窗口大小变化，重新计算坐标
const handleWindowResize = () => {
  // 强制重新渲染UI元素高亮框
  nextTick(() => {
    uiElements.value = [...uiElements.value]
  })
}

// 电池实时更新切换处理
const toggleBatteryUpdate = async () => {
  const now = Date.now()
  clickCount++
  
  // 防抖：如果500ms内重复点击，直接忽略
  if (now - lastClickTime < 500) {
    console.log('防抖：忽略重复点击')
    return
  }
  
  lastClickTime = now
  
  // 如果正在处理中，直接返回
  if (isProcessingBatteryUpdate.value) {
    console.log('正在处理中，忽略点击')
    return
  }

  // 如果当前是开启状态，直接关闭
  if (batteryRealTimeUpdate.value) {
    console.log('关闭实时更新')
    batteryRealTimeUpdate.value = false
    stopBatteryRealTimeUpdate()
    toast.add({
      severity: 'info',
      summary: '电池监控',
      detail: '已关闭电池信息实时更新',
      life: 2000
    })
    return
  }

  // 检查设备
  if (!selectedDevice.value?.id) {
    toast.add({
      severity: 'error',
      summary: '错误',
      detail: '请先选择设备',
      life: 3000
    })
    return
  }

  // 设置处理标志
  isProcessingBatteryUpdate.value = true

  try {
    // 直接检查服务状态
    const isServiceHealthy = await checkServiceHealthViaAPI()
    
    if (isServiceHealthy) {
      // 服务健康，直接启动实时更新
      console.log('服务健康，启动实时更新')
      batteryRealTimeUpdate.value = true
      startBatteryRealTimeUpdate()
      toast.add({
        severity: 'success',
        summary: '电池监控',
        detail: '已开启电池信息实时更新',
        life: 2000
      })
      isProcessingBatteryUpdate.value = false
    } else {
      // 服务未开启，提示用户在导航栏中开启服务
      console.log('服务未开启，提示用户在导航栏中开启服务')
      
      toast.add({
        severity: 'warn',
        summary: '服务未启动',
        detail: '请先在导航栏中开启远程服务，然后再尝试实时更新',
        life: 4000
      })
      
      isProcessingBatteryUpdate.value = false
    }
  } catch (error) {
    console.error('实时更新启动失败:', error)
    toast.add({
      severity: 'error',
      summary: '启动失败',
      detail: error.toString(),
      life: 3000
    })
    batteryRealTimeUpdate.value = false
    isProcessingBatteryUpdate.value = false
  }
}

// 步骤1: 检查并设置端口转发
const setupPortForwardIfNeeded = async () => {
  console.log('检查端口转发状态')
  
  try {
    // 检查是否已有端口转发到8080
    const existingPort = await invoke('get_existing_forward_port', {
      deviceId: selectedDevice.value.id
    })
    
    console.log('端口转发信息:', existingPort)
    
    if (existingPort) {
      console.log('已存在端口转发:', existingPort)
      return existingPort
    }
    
    // 没有端口转发，提示用户
    console.log('没有端口转发，提示用户')
    
    // 检查是否已经显示过对话框
    if (hasShownDialog.value) {
      console.log('对话框已显示过，忽略')
      throw new Error('用户取消端口转发设置')
    }
    
    hasShownDialog.value = true
    
    return new Promise((resolve, reject) => {
      confirm.require({
        message: '需要设置端口转发才能进行实时更新，是否设置？',
        header: '端口转发检查',
        icon: 'pi pi-exclamation-triangle',
        acceptLabel: '是',
        rejectLabel: '否',
        accept: async () => {
          console.log('用户选择设置端口转发')
          hasShownDialog.value = false // 重置标志
          
          try {
            // 设置新的端口转发
            console.log('设置新的端口转发')
            
            const port = await invoke('setup_port_forward', {
              deviceId: selectedDevice.value.id
            })
            
            console.log('端口转发设置成功:', port)
            resolve(port)
          } catch (error) {
            console.error('端口转发设置失败:', error)
            toast.add({
              severity: 'error',
              summary: '端口转发失败',
              detail: error.toString(),
              life: 3000
            })
            reject(error)
          }
        },
        reject: () => {
          console.log('用户选择取消端口转发设置')
          hasShownDialog.value = false // 重置标志
          reject(new Error('用户取消端口转发设置'))
        }
      })
      
      // 添加超时重置机制
      setTimeout(() => {
        if (hasShownDialog.value) {
          console.log('端口转发对话框超时，自动重置状态')
          hasShownDialog.value = false
          reject(new Error('端口转发设置超时'))
        }
      }, 30000) // 30秒超时
    })
    
  } catch (error) {
    console.error('端口转发检查失败:', error)
    throw new Error(`端口转发检查失败: ${error}`)
  }
}

// 无感的端口转发设置（用于设备刷新时自动设置）
const setupPortForwardSilently = async () => {
  console.log('无感检查端口转发状态')
  
  // 检查设备ID是否存在
  if (!selectedDevice.value?.id) {
    console.error('设备ID不存在，无法设置端口转发')
    return null
  }
  
  try {
    // 检查是否已有端口转发
    console.log('检查现有端口转发，设备ID:', selectedDevice.value.id)
    const existingPort = await invoke('get_existing_forward_port', {
      deviceId: selectedDevice.value.id
    })
    
    console.log('端口转发信息:', existingPort)
    
    if (existingPort) {
      console.log('已存在端口转发:', existingPort)
      return existingPort
    }
    
    // 没有端口转发，自动设置一个随机端口
    console.log('没有端口转发，自动设置随机端口')
    
    try {
      const port = await invoke('setup_port_forward', {
        deviceId: selectedDevice.value.id
      })
      
      console.log('端口转发设置成功:', port)
      return port
    } catch (error) {
      console.error('端口转发设置失败:', error)
      // 静默失败，不显示toast
      return null
    }
    
  } catch (error) {
    console.error('端口转发检查失败:', error)
    // 静默失败，不显示toast
    return null
  }
}

// 步骤2: 通过API检查服务健康状态
const checkServiceHealthViaAPI = async () => {
  console.log('通过API检查服务健康状态')
  
  try {
    // 获取端口转发信息
    const portInfo = await invoke('get_existing_forward_port', {
      deviceId: selectedDevice.value.id
    })
    
    console.log('端口转发信息:', portInfo)
    
    if (!portInfo) {
      console.log('没有端口转发，服务不可用')
      return false
    }
    
    // 通过HTTP请求检查健康状态
    const serviceUrl = `http://127.0.0.1:${portInfo}`
    
    const healthCheck = await invoke('check_service_health', {
      serviceUrl: serviceUrl
    })
    
    console.log('服务健康检查结果:', healthCheck)
    return healthCheck
  } catch (error) {
    console.error('服务健康检查失败:', error)
    return false
  }
}

// 步骤3: 启动服务（如果需要）
const startServiceIfNeeded = async () => {
  console.log('检查并启动服务')
  
  try {
    // 检查APK是否已安装
    const isApkInstalled = await invoke('check_apk_installed', {
      deviceId: selectedDevice.value.id
    })
    
    if (!isApkInstalled) {
      console.log('APK未安装，开始安装')
      
      // 安装APK
      await invoke('install_device_apk', {
        deviceId: selectedDevice.value.id
      })
      
      console.log('APK安装完成')
    } else {
      console.log('APK已安装')
    }
    
    // 启动前台服务
    console.log('启动前台服务')
    
    await invoke('start_device_service', {
      deviceId: selectedDevice.value.id
    })
    
    console.log('前台服务启动完成')
    
    // 等待服务启动
    console.log('等待服务启动')
    await waitForServiceReady()
    
  } catch (error) {
    console.error('服务启动失败:', error)
    throw new Error(`服务启动失败: ${error}`)
  }
}

// 等待服务就绪
const waitForServiceReady = async () => {
  console.log('等待服务就绪')
  
  const maxAttempts = 15
  const delay = 2000
  
  for (let i = 0; i < maxAttempts; i++) {
    try {
      const isHealthy = await checkServiceHealthViaAPI()
      if (isHealthy) {
        console.log('服务已就绪')
        return
      }
    } catch (error) {
      console.log(`服务检查失败，重试 ${i + 1}/${maxAttempts}`)
    }
    
    if (i < maxAttempts - 1) {
      await new Promise(resolve => setTimeout(resolve, delay))
    }
  }
  
  throw new Error('服务启动超时')
}

// 开始电池实时更新
const startBatteryRealTimeUpdate = () => {
  if (batteryUpdateInterval) {
    clearInterval(batteryUpdateInterval)
  }
  
  // 清空图表数据
  if (window.realtimeBatteryData) {
    window.realtimeBatteryData.current = []
    window.realtimeBatteryData.voltage = []
    window.realtimeBatteryData.power = []
    window.realtimeBatteryData.time = []
  }
  
  // 清空本地图表数据
  batteryData.value.current = []
  batteryData.value.voltage = []
  batteryData.value.power = []
  batteryData.value.time = []
  
  // 更新图表显示
  if (chartInstance) {
    chartInstance.setOption({
      xAxis: {
        data: []
      },
      series: [
        {
          name: '电压(V)',
          data: []
        },
        {
          name: '电流(A)',
          data: []
        },
        {
          name: '功耗(W)',
          data: []
        }
      ]
    })
  }
  
  batteryUpdateInterval = setInterval(async () => {
    if (selectedDevice.value?.id) {
      try {
        // 检查服务状态，决定使用API还是ADB模式
        const isServiceRunning = await invoke('check_device_service_status', { 
          deviceId: selectedDevice.value.id 
        })
        
        if (isServiceRunning) {
          // 使用API模式获取实时电池信息
          await updateBatteryInfoViaAPI()
        } else {
          // 使用ADB模式获取基础设备信息
          await deviceStore.refreshDeviceInfo(selectedDevice.value.id)
        }
        
        // 更新图表数据
        updateBatteryChart()
      } catch (error) {
        console.error('实时更新失败:', error)
        // 降级到ADB模式
        try {
          await deviceStore.refreshDeviceInfo(selectedDevice.value.id)
          updateBatteryChart()
        } catch (adbError) {
          console.error('ADB模式也失败:', adbError)
        }
      }
    }
  }, 1000) // 每1秒更新一次
}

// API服务状态检测
const checkApiServiceStatus = async () => {
  if (!selectedDevice.value?.id) {
    apiStatus.value.isOnline = false
    apiStatus.value.isRunning = false
    apiStatus.value.lastCheck = '无设备'
    return
  }

  try {
    // 检查设备服务状态（使用现有的API）
    const isServiceRunning = await invoke('check_device_service_status', { 
      deviceId: selectedDevice.value.id 
    })
    
    apiStatus.value.isRunning = isServiceRunning
    // 简化逻辑：如果服务运行，就认为是在线状态
    apiStatus.value.isOnline = isServiceRunning
    
    // 更新检测时间
    const now = new Date()
    apiStatus.value.lastCheck = now.toLocaleTimeString()
    
    
  } catch (error) {
    console.error('服务状态检测失败:', error)
    apiStatus.value.isOnline = false
    apiStatus.value.isRunning = false
    const now = new Date()
    apiStatus.value.lastCheck = now.toLocaleTimeString()
  }
}

// 启动API状态检测
const startApiStatusCheck = () => {
  // 立即执行一次检测
  checkApiServiceStatus()
  
  // 设置定时器，每1秒检测一次
  apiStatusInterval = setInterval(() => {
    checkApiServiceStatus()
  }, 1000)
}

// 停止API状态检测
const stopApiStatusCheck = () => {
  if (apiStatusInterval) {
    clearInterval(apiStatusInterval)
    apiStatusInterval = null
  }
}

// 处理服务状态点击
const handleServiceStatusClick = async () => {
  if (!selectedDevice.value?.id) {
    toast.add({
      severity: 'warn',
      summary: '提示',
      detail: '请先选择设备',
      life: 2000
    })
    return
  }

  try {
    await showServiceDialog(apiStatus.value.isOnline)
  } catch (error) {
    console.error('服务弹窗显示失败:', error)
  }
}

// 切换远程服务状态
const toggleRemoteService = async (shouldStart) => {
  if (!selectedDevice.value?.id) return

  apiStatus.value.isLoading = true

  try {
    if (shouldStart) {
      // 启动服务前先检查端口转发
      console.log('检查端口转发状态...')
      const portResult = await setupPortForwardSilently()
      
      if (!portResult) {
        console.log('端口转发设置失败，无法启动服务')
        toast.add({
          severity: 'error',
          summary: '端口转发失败',
          detail: '无法设置端口转发，请检查设备连接',
          life: 3000
        })
        return
      }
      
      console.log('端口转发检查完成，端口:', portResult)
      
      // 启动服务（使用现有的API）
      console.log('正在启动服务...')
      await startServiceIfNeeded()
      
      toast.add({
        severity: 'success',
        summary: '远程服务',
        detail: '远程服务已启动',
        life: 2000
      })
      console.log('服务启动成功')
    } else {
      // 暂停服务（使用stop_app命令）
      console.log('正在关闭服务...')
      await invoke('stop_app', {
        deviceId: selectedDevice.value.id,
        packageName: 'com.atao.tdeviceservice'
      })
      
      toast.add({
        severity: 'info',
        summary: '远程服务',
        detail: '远程服务已暂停',
        life: 2000
      })
      console.log('服务关闭成功')
    }
    
    // 立即检测一次状态
    
  } catch (error) {
    console.error('远程服务操作失败:', error)
    toast.add({
      severity: 'error',
      summary: '远程服务',
      detail: error.message || error.toString(),
      life: 3000
    })
  } finally {
    console.log('远程服务操作完成，重置loading状态')
    apiStatus.value.isLoading = false
  }
}

// 通过API更新电池信息
const updateBatteryInfoViaAPI = async () => {
  try {
    console.log('开始通过API更新电池信息')
    
    // 并行获取所有电池信息
    const [levelResult, isChargingResult, chargingResult, chargeTypeResult, temperatureResult, voltageResult, currentResult] = await Promise.all([
      invoke('get_request', { deviceId: selectedDevice.value.id, endpoint: 'api/battery/level' }),
      invoke('get_request', { deviceId: selectedDevice.value.id, endpoint: 'api/battery/isCharging' }),
      invoke('get_request', { deviceId: selectedDevice.value.id, endpoint: 'api/battery/charging' }),
      invoke('get_request', { deviceId: selectedDevice.value.id, endpoint: 'api/battery/chargeType' }),
      invoke('get_request', { deviceId: selectedDevice.value.id, endpoint: 'api/battery/temperature' }),
      invoke('get_request', { deviceId: selectedDevice.value.id, endpoint: 'api/battery/voltage' }),
      invoke('get_request', { deviceId: selectedDevice.value.id, endpoint: 'api/battery/current' })
    ])
    
    console.log('API获取的电池信息:', {
      level: levelResult,
      isCharging: isChargingResult,
      charging: chargingResult,
      chargeType: chargeTypeResult,
      temperature: temperatureResult,
      voltage: voltageResult,
      current: currentResult
    })
    
    // 解析JSON响应，提取data字段
    const parseApiResponse = (response) => {
      try {
        const parsed = JSON.parse(response)
        if (parsed.success && parsed.data) {
          return parsed.data
        }
        return response // 如果解析失败，返回原始响应
      } catch (e) {
        console.warn('解析API响应失败:', e, '原始响应:', response)
        return response
      }
    }
    
    // 解析电池电量 (例如: "85.5" -> 85.5)
    const batteryLevelData = parseApiResponse(levelResult)
    const batteryLevel = parseFloat(batteryLevelData)
    
    // 解析电池状态 (结合isCharging、charging和chargeType)
    let batteryStatus = '未知'
    const isChargingData = parseApiResponse(isChargingResult)
    const chargingData = parseApiResponse(chargingResult)
    const chargeTypeData = parseApiResponse(chargeTypeResult)
    
    if (isChargingData === 'true') {
      // 正在充电，根据充电类型显示状态
      if (chargeTypeData && chargeTypeData !== 'null' && chargeTypeData !== '') {
        // 有具体的充电类型信息，使用与ADB模式一致的格式：充电中(类型)
        switch (chargeTypeData.toLowerCase()) {
          case 'ac':
            batteryStatus = '充电中(交流)'
            break
          case 'usb':
            batteryStatus = '充电中(USB)'
            break
          case 'wireless':
            batteryStatus = '充电中(无线)'
            break
          case 'unknown':
            batteryStatus = '充电中'
            break
          default:
            batteryStatus = `充电中(${chargeTypeData})`
        }
      } else {
        // 没有充电类型信息，使用charging字段
        if (chargingData && chargingData !== 'null' && chargingData !== '') {
          batteryStatus = chargingData === 'Charging' ? '充电中' : chargingData
        } else {
          batteryStatus = '充电中'
        }
      }
    } else {
      // 未充电
      batteryStatus = '未充电'
    }
    
    // 解析电池温度 (例如: "32.5" -> 32.5)
    const temperatureData = parseApiResponse(temperatureResult)
    const batteryTemperature = parseFloat(temperatureData)
    
    // 解析电池电压 (例如: "4.318" -> 4.318)
    const voltageData = parseApiResponse(voltageResult)
    let batteryVoltage = parseFloat(voltageData)
    // 如果解析失败，设置为 undefined 而不是 NaN
    if (isNaN(batteryVoltage)) {
      console.warn('电压解析失败，原始数据:', voltageData)
      batteryVoltage = undefined
    }
    
    // 解析电池电流 (例如: "1500" -> 1500)
    const currentData = parseApiResponse(currentResult)
    let batteryCurrent = parseFloat(currentData)
    // 如果解析失败，设置为 undefined 而不是 NaN
    if (isNaN(batteryCurrent)) {
      console.warn('电流解析失败，原始数据:', currentData)
      batteryCurrent = undefined
    }
    
    // 计算功耗 (电流/1000 × 电压，单位: W，保留三位小数)
    let batteryPower = undefined
    if (batteryVoltage !== undefined && batteryCurrent !== undefined) {
      batteryPower = parseFloat(((batteryCurrent / 1000) * batteryVoltage).toFixed(3))
    }
    
    console.log('解析后的电池信息:', {
      level: batteryLevel,
      status: batteryStatus,
      temperature: batteryTemperature,
      voltage: batteryVoltage,
      current: batteryCurrent,
      power: batteryPower
    })
    
    // 更新设备信息中的电池相关字段
    // 使用 deviceStore 的方法更新以确保响应式更新
    // 只更新有效的数据，避免用 undefined/NaN 覆盖已有的有效数据
    const updateData = {}
    
    if (!isNaN(batteryLevel) && batteryLevel !== undefined) {
      updateData.battery_level = batteryLevel
    }
    if (batteryStatus !== undefined && batteryStatus !== '未知') {
      updateData.battery_status = batteryStatus
    }
    if (!isNaN(batteryTemperature) && batteryTemperature !== undefined) {
      updateData.battery_temperature = batteryTemperature
    }
    if (batteryVoltage !== undefined) {
      updateData.battery_voltage = batteryVoltage
    }
    if (batteryCurrent !== undefined) {
      updateData.battery_current = batteryCurrent
    }
    
    // 只在有数据需要更新时才调用
    if (Object.keys(updateData).length > 0) {
      deviceStore.updateDeviceBatteryInfo(selectedDevice.value.id, updateData)
    }
    
    // 存储实时数据用于图表显示（只在有有效数据时更新）
    if (batteryVoltage !== undefined && batteryCurrent !== undefined) {
      if (!window.realtimeBatteryData) {
        window.realtimeBatteryData = {
          current: [],
          voltage: [],
          power: [],
          time: []
        }
      }
      
      // 添加新数据点
      const now = new Date().toLocaleTimeString()
      window.realtimeBatteryData.current.push(batteryCurrent / 1000) // 转换为A
      window.realtimeBatteryData.voltage.push(batteryVoltage)
      window.realtimeBatteryData.power.push(batteryPower || 0) // 如果功耗计算失败，使用0
      window.realtimeBatteryData.time.push(now)
      
      // 保持最近20个数据点
      const maxPoints = 20
      if (window.realtimeBatteryData.current.length > maxPoints) {
        window.realtimeBatteryData.current.shift()
        window.realtimeBatteryData.voltage.shift()
        window.realtimeBatteryData.power.shift()
        window.realtimeBatteryData.time.shift()
      }
    } else {
      console.warn('电池数据无效，跳过图表更新 - voltage:', batteryVoltage, 'current:', batteryCurrent)
    }
  } catch (error) {
    console.error('API获取电池信息失败:', error)
    throw error
  }
}

// 停止电池实时更新
const stopBatteryRealTimeUpdate = () => {
  if (batteryUpdateInterval) {
    clearInterval(batteryUpdateInterval)
    batteryUpdateInterval = null
  }
}

// 获取图表主题配置
const getChartTheme = () => {
  const isDark = document.documentElement.classList.contains('dark-theme')
  
  if (isDark) {
    return {
      backgroundColor: 'transparent',
      textColor: '#cbd5e1',
      gridColor: '#475569',
      axisLineColor: '#475569',
      splitLineColor: '#334155',
      tooltip: {
        backgroundColor: 'rgba(30, 41, 59, 0.95)',
        borderColor: '#475569',
        textStyle: {
          color: '#cbd5e1'
        }
      }
    }
  } else {
    return {
      backgroundColor: 'transparent',
      textColor: '#475569',
      gridColor: '#e2e8f0',
      axisLineColor: '#e2e8f0',
      splitLineColor: '#f1f5f9',
      tooltip: {
        backgroundColor: 'rgba(255, 255, 255, 0.95)',
        borderColor: '#e2e8f0',
        textStyle: {
          color: '#0f172a'
        }
      }
    }
  }
}

// 初始化电池图表
const initBatteryChart = () => {
  if (!batteryChart.value) return
  
  chartInstance = echarts.init(batteryChart.value)
  const theme = getChartTheme()
  
  const option = {
    backgroundColor: theme.backgroundColor,
    tooltip: {
      trigger: 'axis',
      axisPointer: {
        type: 'cross'
      },
      backgroundColor: theme.tooltip.backgroundColor,
      borderColor: theme.tooltip.borderColor,
      textStyle: theme.tooltip.textStyle,
      formatter: function(params) {
        let result = params[0].name + '<br/>'
        params.forEach(param => {
          result += `${param.marker} ${param.seriesName}: ${param.value}`
          if (param.seriesName.includes('电压')) result += ' V'
          else if (param.seriesName.includes('电流')) result += ' A'
          else if (param.seriesName.includes('功耗')) result += ' W'
          result += '<br/>'
        })
        return result
      }
    },
    legend: {
      data: ['电压(V)', '电流(A)', '功耗(W)'],
      top: 10,
      textStyle: {
        color: theme.textColor
      }
    },
    grid: {
      left: '8%',
      right: '12%',
      bottom: '8%',
      top: '25%',
      containLabel: true,
      borderColor: theme.gridColor
    },
    xAxis: {
      type: 'category',
      boundaryGap: false,
      data: batteryData.value.time,
      axisLine: {
        lineStyle: {
          color: theme.axisLineColor
        }
      },
      axisLabel: {
        color: theme.textColor
      },
      splitLine: {
        lineStyle: {
          color: theme.splitLineColor
        }
      }
    },
    yAxis: [
      {
        type: 'value',
        position: 'left',
        name: '电压(V)',
        axisLine: {
          lineStyle: {
            color: theme.axisLineColor
          }
        },
        axisLabel: {
          formatter: '{value} V',
          color: theme.textColor
        },
        splitLine: {
          lineStyle: {
            color: theme.splitLineColor
          }
        },
        nameTextStyle: {
          color: theme.textColor
        }
      },
      {
        type: 'value',
        position: 'right',
        name: '电流(A)/功耗(W)',
        axisLine: {
          lineStyle: {
            color: theme.axisLineColor
          }
        },
        axisLabel: {
          formatter: '{value}',
          margin: 15,
          color: theme.textColor
        },
        splitLine: {
          lineStyle: {
            color: theme.splitLineColor
          }
        },
        nameTextStyle: {
          color: theme.textColor
        }
      }
    ],
    series: [
      {
        name: '电压(V)',
        type: 'line',
        yAxisIndex: 0,
        data: batteryData.value.voltage,
        smooth: true,
        lineStyle: {
          color: '#3b82f6'
        },
        itemStyle: {
          color: '#3b82f6'
        }
      },
      {
        name: '电流(A)',
        type: 'line',
        yAxisIndex: 1,
        data: batteryData.value.current,
        smooth: true,
        lineStyle: {
          color: '#ef4444'
        },
        itemStyle: {
          color: '#ef4444'
        }
      },
      {
        name: '功耗(W)',
        type: 'line',
        yAxisIndex: 1,
        data: batteryData.value.power,
        smooth: true,
        lineStyle: {
          color: '#10b981'
        },
        itemStyle: {
          color: '#10b981'
        }
      }
    ]
  }
  
  chartInstance.setOption(option)
}

// 更新电池图表数据
const updateBatteryChart = () => {
  if (!chartInstance) return
  
  // 检查是否有实时数据
  if (window.realtimeBatteryData && window.realtimeBatteryData.time.length > 0) {
    // 使用实时API数据
    chartInstance.setOption({
      xAxis: {
        data: window.realtimeBatteryData.time
      },
      series: [
        {
          name: '电压(V)',
          data: window.realtimeBatteryData.voltage
        },
        {
          name: '电流(A)',
          data: window.realtimeBatteryData.current
        },
        {
          name: '功耗(W)',
          data: window.realtimeBatteryData.power
        }
      ]
    })
  } else {
    // 使用ADB数据
    const now = new Date()
    const timeStr = now.toLocaleTimeString()
    
    // 添加新数据点
    batteryData.value.time.push(timeStr)
    batteryData.value.voltage.push(parseFloat(batteryVoltage.value) || 0)
    // ADB模式下的电流单位转换：从mA转换为A，与API模式保持一致
    batteryData.value.current.push(parseFloat(batteryCurrent.value) || 0)
    batteryData.value.power.push(parseFloat(batteryPower.value) || 0)
    
    // 保持最多20个数据点
    const maxPoints = 20
    if (batteryData.value.time.length > maxPoints) {
      batteryData.value.time.shift()
      batteryData.value.voltage.shift()
      batteryData.value.current.shift()
      batteryData.value.power.shift()
    }
    
    // 更新图表
    chartInstance.setOption({
      xAxis: {
        data: batteryData.value.time
      },
      series: [
        {
          name: '电压(V)',
          data: batteryData.value.voltage
        },
        {
          name: '电流(A)',
          data: batteryData.value.current
        },
        {
          name: '功耗(W)',
          data: batteryData.value.power
        }
      ]
    })
  }
}

// 图表响应式调整
const resizeChart = () => {
  if (chartInstance) {
    chartInstance.resize()
  }
}
</script>

<style scoped>
/* 导航栏样式 - 左侧布局 */
.detail-navbar {
  position: fixed;
  left: 10px; /* 距离左侧10px */
  top: 80px; /* 下移80px避免被标题栏遮挡 */
  bottom: 10px; /* 距离底部10px */
  width: 160px; /* 减少宽度从200px到160px */
  z-index: 100;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding: 1.2rem 0.8rem; /* 相应减少内边距 */
  background: rgba(255, 255, 255, 0.95);
  border-right: 1px solid rgba(226, 232, 240, 0.8);
  box-shadow: 2px 0 8px rgba(0, 0, 0, 0.04);
  transition: all 0.3s ease;
  backdrop-filter: blur(10px);
  overflow-y: auto;
  border-radius: 12px; /* 添加圆角让导航栏更美观 */
}

.detail-navbar:hover {
  border-color: var(--theme-primary-alpha-30);
  box-shadow: 2px 0 12px rgba(0, 0, 0, 0.08);
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 0.6rem; /* 减少图标和文字间距 */
  padding: 0.8rem; /* 减少内边距 */
  background: rgba(255, 255, 255, 0.9);
  border: 1px solid rgba(226, 232, 240, 0.5);
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s ease;
  font-size: 0.85rem; /* 稍微减小字体 */
  font-weight: 500;
  color: #64748b;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.05);
  text-align: left;
  width: 100%;
}

.nav-item:hover {
  background: var(--theme-primary-alpha-10);
  border-color: var(--theme-primary-alpha-30);
  color: var(--theme-primary);
  transform: translateX(4px);
  box-shadow: 0 4px 12px var(--theme-primary-alpha-20);
}

.nav-item.active {
  background: var(--theme-primary);
  border-color: var(--theme-primary);
  color: white;
  box-shadow: 0 4px 12px var(--theme-primary-alpha-40);
}

.nav-item i {
  font-size: 0.9rem; /* 稍微减小图标大小 */
  width: 14px; /* 减少图标容器宽度 */
  text-align: center;
}

.nav-item span {
  flex: 1;
  white-space: nowrap;
}

/* API服务状态控件样式 */
.api-status-container {
  margin-top: auto;
  padding-top: 0.5rem;
  border-top: 1px solid rgba(226, 232, 240, 0.3);
}

.api-status-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.6rem;
  background: rgba(255, 255, 255, 0.9);
  border: 1px solid rgba(226, 232, 240, 0.5);
  border-radius: 8px;
  transition: all 0.3s ease;
  font-size: 0.8rem;
  cursor: pointer;
}

.api-status-item:hover {
  background: rgba(255, 255, 255, 1);
  border-color: var(--theme-primary-alpha-20);
  transform: translateX(2px);
}

.api-status-item.status-online {
  border-color: rgba(34, 197, 94, 0.3);
  background: rgba(34, 197, 94, 0.05);
}

.api-status-item.status-online:hover {
  background: rgba(34, 197, 94, 0.1);
  border-color: rgba(34, 197, 94, 0.4);
}

.api-status-item.status-offline {
  border-color: rgba(239, 68, 68, 0.3);
  background: rgba(239, 68, 68, 0.05);
}

.api-status-item.status-offline:hover {
  background: rgba(239, 68, 68, 0.1);
  border-color: rgba(239, 68, 68, 0.4);
}

.status-indicator {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
}

.status-indicator i {
  font-size: 0.9rem;
}

.status-online .status-indicator i {
  color: #22c55e;
}

.status-offline .status-indicator i {
  color: #ef4444;
}

.status-info {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.1rem;
}

.status-text {
  font-weight: 500;
  font-size: 0.7rem;
  line-height: 1.1;
  white-space: nowrap;
}

.status-online .status-text {
  color: #16a34a;
}

.status-offline .status-text {
  color: #dc2626;
}

.status-time {
  font-size: 0.6rem;
  color: #64748b;
  line-height: 1;
}

/* 分割线样式 */
.divider {
  height: 1px;
  background: rgba(226, 232, 240, 0.3);
  margin: 0.1rem 0;
}

/* 应用元信息样式 - 类似服务在线控件 */
.app-meta-container {
  padding-top: 0.1rem;
}

.app-meta-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.6rem;
  background: rgba(255, 255, 255, 0.9);
  border: 1px solid rgba(226, 232, 240, 0.5);
  border-radius: 8px;
  transition: all 0.3s ease;
  font-size: 0.8rem;
  cursor: pointer;
}

.app-meta-item:hover {
  background: rgba(255, 255, 255, 1);
  border-color: var(--theme-primary-alpha-20);
  transform: translateX(2px);
}

.meta-indicator {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  flex-shrink: 0;
}

.meta-indicator i {
  font-size: 0.9rem;
  color: var(--theme-primary);
}

.meta-info {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.1rem;
}

.meta-text {
  font-weight: 500;
  font-size: 0.7rem;
  line-height: 1.1;
  white-space: nowrap;
  color: #374151;
}

.meta-subtitle {
  font-size: 0.6rem;
  color: #64748b;
  line-height: 1;
}

/* 响应式导航栏 */
@media (max-width: 1024px) {
  .detail-navbar {
    width: 140px; /* 减少中等屏幕的导航栏宽度 */
    padding: 1rem 0.6rem; /* 相应减少内边距 */
  }
  
  .nav-item {
    padding: 0.7rem; /* 减少内边距 */
    font-size: 0.8rem; /* 减小字体 */
  }
  
  .nav-item i {
    font-size: 0.85rem; /* 减小图标 */
  }
}

@media (max-width: 768px) {
  .detail-navbar {
    position: fixed;
    top: auto;
    bottom: 10px; /* 距离底部10px */
    left: 10px; /* 距离左侧10px */
    right: 10px; /* 距离右侧10px */
    width: auto; /* 自动宽度 */
    height: auto;
    flex-direction: row;
    padding: 0.75rem;
    border-right: none;
    border-top: 1px solid rgba(226, 232, 240, 0.8);
    box-shadow: 0 -2px 8px rgba(0, 0, 0, 0.04);
    border-radius: 12px; /* 保持圆角 */
  }
  
  .nav-item {
    flex: 1;
    justify-content: center;
    padding: 0.75rem 0.5rem;
    font-size: 0.8rem;
    text-align: center;
  }
  
  .nav-item span {
    display: none;
  }
  
  .nav-item i {
    font-size: 1.1rem;
  }
  
  /* 移动端分割线 */
  .divider {
    height: 1px;
    background: rgba(226, 232, 240, 0.3);
    margin: 0.05rem 0;
  }
  
  /* 移动端应用元信息 */
  .app-meta-container {
    margin-top: 0;
    padding-top: 0;
    border-top: none;
    border-left: 1px solid rgba(226, 232, 240, 0.3);
    padding-left: 0.5rem;
    margin-left: 0.5rem;
  }
  
  .app-meta-item {
    padding: 0.5rem;
    min-width: 80px;
    gap: 0.3rem;
  }
  
  .meta-info {
    display: none; /* 移动端隐藏详细信息 */
  }
  
  .meta-indicator {
    width: 18px;
    height: 18px;
  }
  
  .meta-indicator i {
    font-size: 0.9rem;
  }
  
  /* 移动端API状态控件 */
  .api-status-container {
    margin-top: 0;
    padding-top: 0;
    border-top: none;
    border-left: 1px solid rgba(226, 232, 240, 0.3);
    padding-left: 0.5rem;
    margin-left: 0.5rem;
  }
  
  .api-status-item {
    padding: 0.5rem;
    min-width: 80px;
    gap: 0.3rem;
  }
  
  .status-info {
    display: none; /* 移动端隐藏详细信息 */
  }
  
  .status-indicator {
    width: 18px;
    height: 18px;
  }
  
  .status-indicator i {
    font-size: 0.9rem;
  }
}

@media (max-width: 480px) {
  .detail-navbar {
    padding: 0.5rem;
  }
  
  .nav-item {
    padding: 0.5rem;
  }
  
  .nav-item i {
    font-size: 1rem;
  }
}

/* 深色模式下的导航栏 */
.dark-theme .detail-navbar {
  background: rgba(30, 41, 59, 0.6);
  border: 1px solid rgba(51, 65, 85, 0.8);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
}

.dark-theme .detail-navbar:hover {
  border-color: rgba(37, 99, 235, 0.5);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
}

.dark-theme .nav-item {
  background: rgba(30, 41, 59, 0.7);
  border: 1px solid rgba(51, 65, 85, 0.4);
  color: #e2e8f0;
}

.dark-theme .nav-item:hover {
  background: var(--theme-primary);
  color: white;
  border-color: var(--theme-primary);
  box-shadow: 0 4px 12px rgba(37, 99, 235, 0.4);
}

/* 深色模式下的分割线 */
.dark-theme .divider {
  background: rgba(51, 65, 85, 0.3);
}

/* 深色模式下的应用元信息 */
.dark-theme .app-meta-item {
  background: rgba(30, 41, 59, 0.7);
  border: 1px solid rgba(51, 65, 85, 0.4);
}

.dark-theme .app-meta-item:hover {
  background: rgba(30, 41, 59, 0.9);
  border-color: rgba(37, 99, 235, 0.3);
}

.dark-theme .meta-indicator i {
  color: #60a5fa;
}

.dark-theme .meta-text {
  color: #e2e8f0;
}

.dark-theme .meta-subtitle {
  color: #94a3b8;
}

/* 深色模式下的API状态控件 */
.dark-theme .api-status-container {
  border-top-color: rgba(51, 65, 85, 0.3);
}

.dark-theme .api-status-item {
  background: rgba(30, 41, 59, 0.7);
  border: 1px solid rgba(51, 65, 85, 0.4);
}

.dark-theme .api-status-item:hover {
  background: rgba(30, 41, 59, 1);
  border-color: rgba(37, 99, 235, 0.5);
}

.dark-theme .api-status-item.status-online {
  border-color: rgba(34, 197, 94, 0.4);
  background: rgba(34, 197, 94, 0.1);
}

.dark-theme .api-status-item.status-online:hover {
  background: rgba(34, 197, 94, 0.15);
  border-color: rgba(34, 197, 94, 0.5);
}

.dark-theme .api-status-item.status-offline {
  border-color: rgba(239, 68, 68, 0.4);
  background: rgba(239, 68, 68, 0.1);
}

.dark-theme .api-status-item.status-offline:hover {
  background: rgba(239, 68, 68, 0.15);
  border-color: rgba(239, 68, 68, 0.5);
}

.dark-theme .status-online .status-indicator i {
  color: #4ade80;
}

.dark-theme .status-offline .status-indicator i {
  color: #f87171;
}

.dark-theme .status-online .status-text {
  color: #4ade80;
}

.dark-theme .status-offline .status-text {
  color: #f87171;
}

.dark-theme .status-time {
  color: #94a3b8;
}

.device-detail-root {
  position: relative;
  min-height: calc(100vh - 200px);
  padding: 1.2rem 1rem 1.2rem 190px; /* 顶部padding与左侧导航栏一致(1.2rem) */
  background-color: transparent;
  height: 100%;
  overflow-y: auto;
  overflow-x: hidden;
  padding-bottom: 0px;
}

.device-detail-container {
  position: relative;
  min-height: 80vh;
  background: rgba(255, 255, 255, 0.95); 
  border: 1px solid rgba(226, 232, 240, 0.8);
  z-index: 100;
  opacity: 1 !important;
  visibility: visible !important;
  padding: 20px;
  margin: 20px auto;
  max-width: 1400px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.06);
  border-radius: 12px;
  animation: fadeInUp 0.4s cubic-bezier(0.4, 0, 0.2, 1);
  backdrop-filter: blur(10px);
  -webkit-backdrop-filter: blur(10px);
  overflow: visible;
}

.content-layout {
  display: flex;
  gap: 1.5rem;
  align-items: flex-start;
  overflow: visible;
}

.info-grid {
  flex: 1;
  display: grid;
  grid-template-columns: 1fr;
  gap: 1.5rem;
  width: 100%;
  overflow: visible;
}

/* 响应式网格布局 - 卡片单列显示 */
@media (min-width: 480px) {
  .info-grid {
    grid-template-columns: 1fr;
  }
  
  /* 确保所有信息卡片都占用整行 */
  .info-group {
    grid-column: 1 / -1;
  }
}



/* 信息分组样式 */
.info-group {
  background: rgba(255, 255, 255, 0.6);
  border-radius: 12px;
  padding: 1.5rem;
  border: 1px solid rgba(226, 232, 240, 0.8);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.04);
  transition: all 0.3s ease;
  margin-bottom: 1.5rem;
  overflow: visible;
  position: relative;
  /* 设置高度与导航栏保持一致 */
  height: calc(100vh - 90px);
  overflow-y: auto;
}

.info-group:hover {
  border-color: var(--theme-primary-alpha-30);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.08);
}

.info-group:last-child {
  margin-bottom: 0;
}

.group-title {
  font-size: 1rem;
  font-weight: 600;
  color: var(--theme-primary);
  margin-bottom: 1.25rem;
  padding-bottom: 0.75rem;
  border-bottom: 2px solid var(--theme-primary-alpha-20);
  position: sticky;
  top: 0;
  z-index: 10;
  background: rgba(248, 250, 252, 0.5);
  backdrop-filter: blur(10px);
  display: flex;
  align-items: center;
  gap: 0.5rem;
  cursor: default;
}

/* 不同信息卡片的进度条宽度 */
.basic-info-group .group-title::before {
  content: '';
  position: absolute;
  bottom: -2px;
  left: 0;
  width: 20%; /* 基本信息 - 20% */
  height: 2px;
  background: var(--theme-primary);
  border-radius: 1px;
}

.hardware-info-group .group-title::before {
  content: '';
  position: absolute;
  bottom: -2px;
  left: 0;
  width: 40%; /* 硬件信息 - 40% */
  height: 2px;
  background: var(--theme-primary);
  border-radius: 1px;
}

.battery-info-group .group-title::before {
  content: '';
  position: absolute;
  bottom: -2px;
  left: 0;
  width: 60%; /* 电池信息 - 60% */
  height: 2px;
  background: var(--theme-primary);
  border-radius: 1px;
}

.ui-info-group .group-title::before {
  content: '';
  position: absolute;
  bottom: -2px;
  left: 0;
  width: 100%; /* UI信息 - 100% */
  height: 2px;
  background: var(--theme-primary);
  border-radius: 1px;
}

/* 应用信息卡片通过AppInfoCard组件处理，进度条宽度为80% */

.group-title i {
  font-size: 1.1rem;
  opacity: 0.8;
}

/* 大屏幕布局 - 保持单列显示 */
@media (min-width: 1200px) {
  .info-list {
    grid-template-columns: 1fr;
    gap: 1.5rem;
  }
  
  .info-group {
    margin-bottom: 1.5rem;
  }
  
  /* 所有信息卡片都占用整行 */
  .info-group {
    grid-column: 1 / -1;
  }
  
  /* 系统信息组内的信息项保持单列布局 */
  .system-info-group .info-items-container {
    grid-template-columns: 1fr !important;
  }
}

.info-items-container {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.75rem;
}

/* 基本信息卡片的两列布局 */
.basic-info-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 0.75rem;
}

/* fingerprint项独占一行 */
.basic-info-grid .fingerprint-item {
  grid-column: 1 / -1;
}

/* 确保系统信息组在所有屏幕尺寸下都保持单列显示 */
.system-info-group .info-items-container {
  grid-template-columns: 1fr !important;
}

/* 电池信息组样式 */
.battery-info-group {
  position: relative;
  grid-column: 1 / -1; /* 占用整个页面的两列 */
}

.app-info-wrapper {
  position: relative;
  grid-column: 1 / -1; /* 占用整个页面的两列 */
  /* 设置高度与导航栏保持一致 */
  height: calc(100vh - 90px);
  overflow-y: auto;
}

.ui-info-group {
  position: relative;
  grid-column: 1 / -1; /* 占用整个页面的两列 */
}

/* 标题样式 */
.title-left {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  font-weight: 600;
  font-size: 1.1rem;
  color: var(--theme-text-primary);
}

.title-actions {
  display: flex;
  gap: 0.5rem;
  align-items: center;
}

/* 布局调整分隔条样式 */
.resize-handle {
  background: transparent;
  transition: background-color 0.2s ease;
  z-index: 10;
}

.resize-handle:hover {
  background: var(--theme-primary-alpha-20);
}

.resize-handle-horizontal {
  cursor: col-resize;
  width: 4px;
  height: 100%;
  grid-column: 2;
  grid-row: 1;
}

.resize-handle-vertical {
  cursor: row-resize;
  width: 100%;
  height: 4px;
  grid-column: 1;
  grid-row: 2;
}

.resize-handle:active {
  background: var(--theme-primary-alpha-40);
}

/* UI分析容器样式 */
.ui-analysis-container {
  display: grid;
  gap: 0.75rem; /* 减少列间距 */
  height: calc(100% - 60px); /* 占据ui-info卡片的剩余高度，减去标题高度 */
  max-height: calc(100% - 60px);
  min-height: 400px; /* 设置最小高度确保可用性 */
}

.screenshot-panel {
  background: rgba(255, 255, 255, 0.6);
  border-radius: 8px;
  border: 1px solid rgba(226, 232, 240, 0.8);
  overflow: hidden;
  height: 100%;
  max-height: 100%;
  min-height: 0; /* 防止被内容撑大 */
  display: flex;
  flex-direction: column;
}

.screenshot-placeholder {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  position: relative;
  min-height: 200px;
}

.empty-state {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  min-height: 200px;
}

.screenshot-content {
  flex: 1;
  position: relative;
  width: 100%;
  height: 100%;
  max-height: 100%; /* 防止被撑大 */
  min-height: 0; /* 允许收缩 */
  display: flex;
  justify-content: center;
  align-items: center;
  overflow: hidden; /* 防止因高亮边框或子元素尺寸引入滚动条导致容器尺寸变化 */
  padding: 1px; /* 减少内边距，只预留高亮边框空间 */
}

.screenshot-image {
  max-width: 100%;
  max-height: 100%;
  object-fit: contain;
  border-radius: 6px;
  box-shadow: 0 4px 8px rgba(0, 0, 0, 0.1);
  cursor: crosshair;
  display: block;
}

.ui-element-highlight {
  position: absolute;
  border: none; /* 默认不显示边框 */
  background-color: transparent; /* 默认透明背景 */
  pointer-events: none; /* 改为none，避免影响点击事件 */
  cursor: pointer;
  transition: all 0.15s ease;
  z-index: 100; /* 提高z-index确保显示在最上层 */
  box-sizing: border-box;
  /* 确保高亮框完全覆盖目标区域 */
  min-width: 1px;
  min-height: 1px;
  /* 关键：确保不影响布局 */
  transform: translateZ(0);
  isolation: isolate;
}

.ui-element-highlight:hover,
.ui-element-highlight.hovered {
  background-color: rgba(255, 255, 0, 0.2); /* hover时淡黄色背景 */
  border: 1px dashed #ff4444; /* hover时显示细红色破折线边框 */
}

.ui-element-highlight.selected {
  background-color: transparent; /* 选中时透明背景 */
  border: 2px solid #ff0000; /* 选中时红色实线边框，稍微粗一点 */
}

.ui-analysis-panel {
  display: grid;
  grid-template-columns: 1fr; /* 单列布局 */
  grid-template-rows: 1fr 1fr; /* 两行布局，控件详情在上面，可视化树在下面 */
  gap: 1rem;
  height: 100%; /* 确保高度固定 */
  max-height: 100%; /* 防止被内容撑大 */
  min-height: 0; /* 允许收缩 */
  overflow: hidden; /* 防止内容溢出 */
}

.ui-tree-panel,
.ui-details-panel {
  background: rgba(255, 255, 255, 0.6);
  border-radius: 8px;
  border: 1px solid rgba(226, 232, 240, 0.8);
  overflow: hidden;
  height: 100%;
  max-height: 100%;
  min-height: 0; /* 防止被内容撑大 */
  display: flex;
  flex-direction: column;
}

.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0.75rem 1rem;
  border-bottom: 1px solid rgba(226, 232, 240, 0.5);
  background: rgba(248, 250, 252, 0.5);
  flex-shrink: 0;
}

.panel-header h4 {
  margin: 0;
  font-size: 0.95rem;
  font-weight: 600;
  color: var(--theme-text-primary);
}

.panel-actions {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.switch-container {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.switch-input {
  display: none;
}

.switch-label {
  position: relative;
  display: inline-flex;
  align-items: center;
  height: 22px;
  font-size: 14px;
  line-height: 22px;
  vertical-align: middle;
  cursor: pointer;
}

.switch-slider {
  position: relative;
  box-sizing: border-box;
  width: 40px;
  height: 22px;
  margin: 0;
  vertical-align: middle;
  background: #c8ccd3;
  border: 1px solid #c8ccd3;
  border-radius: 11px;
  outline: 0;
  transition: border-color 0.3s, background-color 0.3s;
}

.switch-slider::after {
  position: absolute;
  top: 1px;
  left: 1px;
  width: 18px;
  height: 18px;
  border-radius: 50%;
  background-color: #fff;
  content: '';
  transition: all 0.3s;
}

.switch-input:checked + .switch-label .switch-slider {
  background-color: var(--theme-primary);
  border-color: var(--theme-primary);
}

.switch-input:checked + .switch-label .switch-slider::after {
  left: 100%;
  margin-left: -19px;
}

.switch-text {
  font-size: 0.75rem;
  font-weight: 500;
  color: #64748b;
  white-space: nowrap;
}

.coordinate-display {
  font-size: 0.8rem;
  color: var(--theme-primary);
  font-family: 'Segoe UI', 'Roboto', 'Helvetica Neue', Arial, sans-serif;
  font-weight: 600;
  padding: 0.1rem 0.3rem;
  border-radius: 3px;
  letter-spacing: 0.5px;
}

.ui-tree-container,
.ui-details-container {
  flex: 1;
  overflow-y: auto;
  overflow-x: auto;
  padding: 0.5rem 0 0.5rem 0.5rem;
  min-height: 0;
  max-height: calc(100vh - 300px); /* 与主容器保持一致的高度 */
  /* 确保水平滚动条始终可见（用于调试） */
  scrollbar-width: thin;
  scrollbar-color: #cbd5e1 #f1f5f9;
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100%;
  color: var(--theme-text-secondary);
  text-align: center;
}

.empty-state p {
  margin: 0.5rem 0 0 0;
  font-size: 0.85rem;
}

.ui-tree {
  font-size: 0.85rem;
  min-width: max-content; /* 确保树内容可以超出容器宽度 */
  width: max-content; /* 强制设置宽度为内容宽度 */
}

.ui-details {
  font-size: 0.85rem;
}

.detail-section {
  margin-bottom: 1rem;
}

.detail-section h5 {
  margin: 0 0 0.5rem 0;
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--theme-text-primary);
  border-bottom: 1px solid rgba(226, 232, 240, 0.5);
  padding-bottom: 0.25rem;
}

.detail-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0.25rem 0;
  border-bottom: 1px solid rgba(226, 232, 240, 0.2);
  gap: 1rem;
}

.detail-item:last-child {
  border-bottom: none;
}


.detail-item {
  display: flex;
  align-items: center;
  padding: 0.25rem 0;
  border-bottom: 1px solid rgba(226, 232, 240, 0.2);
  position: relative;
}

.detail-item .label {
  font-weight: 500;
  color: var(--theme-text-secondary);
  min-width: 120px;
  flex-shrink: 0;
}

.detail-item .value-container {
  flex: 1;
  display: flex;
  justify-content: flex-end;
  align-items: center;
  gap: 0.25rem;
  transition: margin-right 0.2s ease;
}

.detail-item:hover .value-container {
  margin-right: 1.5rem;
}

.detail-item .value {
  color: var(--theme-text-primary);
  word-break: break-all;
}

.detail-item .value.true {
  color: #059669;
  font-weight: 500;
}

.detail-item .value.false {
  color: #dc2626;
  font-weight: 500;
}

/* 深色模式下的UI分析样式 */
.dark-theme .ui-tree-panel,
.dark-theme .ui-details-panel {
  background: rgba(30, 41, 59, 0.6);
  border-color: rgba(51, 65, 85, 0.8);
}

.dark-theme .panel-header {
  background: rgba(51, 65, 85, 0.3);
  border-bottom-color: rgba(51, 65, 85, 0.5);
}

.dark-theme .coordinate-display {
  color: #60a5fa;
}

.dark-theme .screenshot-panel {
  background: rgba(30, 41, 59, 0.6);
  border-color: rgba(51, 65, 85, 0.8);
}

.dark-theme .screenshot-panel h4 {
  color: #ffffff !important;
}

.dark-theme .screenshot-image {
  border-color: rgba(51, 65, 85, 0.8);
}

.dark-theme .ui-analysis-container {
  background: transparent;
}

.dark-theme .ui-info-group {
  background: var(--theme-card-bg);
  border-color: var(--theme-border);
}

.dark-theme .ui-info-group .group-title {
  background: var(--theme-card-bg);
  border-bottom-color: var(--theme-border);
}

.dark-theme .detail-section h5 {
  border-bottom-color: rgba(51, 65, 85, 0.5);
}

.dark-theme .detail-item {
  border-bottom-color: rgba(51, 65, 85, 0.2);
}

.dark-theme .screenshot-placeholder {
  background: rgba(30, 41, 59, 0.3);
  color: var(--theme-text-secondary);
}

.dark-theme .empty-state {
  color: var(--theme-text-secondary);
}

.dark-theme .empty-state i {
  color: var(--theme-text-secondary);
}

.dark-theme .ui-element-highlight {
  border-color: rgba(59, 130, 246, 0.8);
  background-color: rgba(59, 130, 246, 0.1);
}

.dark-theme .ui-element-highlight.selected {
  border-color: rgba(34, 197, 94, 0.8);
  background-color: rgba(34, 197, 94, 0.1);
}

/* 深色模式下的面板标题样式 */
.dark-theme .panel-header h4 {
  color: #ffffff !important;
}

.dark-theme .panel-header {
  background: rgba(51, 65, 85, 0.3);
  border-bottom-color: rgba(51, 65, 85, 0.5);
}

/* 深色模式下的开关样式 */
.dark-theme .switch-container {
  color: #ffffff !important;
}

.dark-theme .switch-text {
  color: #d1d5db !important;
}

/* 深色模式下的UI详情样式 */
.dark-theme .ui-details {
  background: transparent;
}

.dark-theme .detail-section h5 {
  color: #ffffff !important;
  border-bottom-color: rgba(51, 65, 85, 0.5);
}

.dark-theme .detail-item .label {
  color: #d1d5db !important;
}

.dark-theme .detail-item .value {
  color: #ffffff !important;
}

/* 深色模式下的UI树样式 */
.dark-theme .ui-tree {
  background: transparent;
}

.dark-theme .ui-tree-node {
  color: #ffffff !important;
}

.dark-theme .ui-tree-node:hover {
  background-color: rgba(51, 65, 85, 0.3);
}

.dark-theme .ui-tree-node.selected {
  background-color: rgba(59, 130, 246, 0.2);
}

/* 深色模式下的滚动条样式 */
.dark-theme .ui-tree-container::-webkit-scrollbar,
.dark-theme .ui-details-container::-webkit-scrollbar {
  width: 6px;
}

.dark-theme .ui-tree-container::-webkit-scrollbar-track,
.dark-theme .ui-details-container::-webkit-scrollbar-track {
  background: rgba(51, 65, 85, 0.3);
}

.dark-theme .ui-tree-container::-webkit-scrollbar-thumb,
.dark-theme .ui-details-container::-webkit-scrollbar-thumb {
  background: rgba(71, 85, 105, 0.6);
  border-radius: 3px;
}

.dark-theme .ui-tree-container::-webkit-scrollbar-thumb:hover,
.dark-theme .ui-details-container::-webkit-scrollbar-thumb:hover {
  background: rgba(71, 85, 105, 0.8);
}

/* 响应式设计 */
@media (max-width: 1200px) {
  .ui-analysis-container {
    grid-template-columns: minmax(300px, calc(100vh - 350px)) minmax(550px, 1fr); /* 中等屏幕下截图宽度根据高度调整，UI详情最小550px */
    gap: 0.75rem; /* 减少列间距 */
    height: calc(100% - 80px); /* 占据ui-info卡片的剩余高度 */
    max-height: calc(100% - 80px);
    min-height: 350px;
  }
  
  .screenshot-panel {
    max-height: 100%; /* 与主容器保持一致 */
  }
  
  .ui-tree-container,
  .ui-details-container {
    max-height: 100%; /* 与主容器保持一致 */
  }
  
  .ui-analysis-panel {
    grid-template-columns: 1fr; /* 保持单列布局 */
    grid-template-rows: 1fr 1fr; /* 保持两行布局 */
  }
}

@media (max-width: 768px) {
  .ui-analysis-container {
    grid-template-columns: 1fr;
    grid-template-rows: calc(50% - 40px) calc(50% - 40px); /* 移动端垂直布局，各占一半高度 */
    height: calc(100% - 80px);
    max-height: calc(100% - 80px);
    min-height: 300px;
  }
  
  .screenshot-panel {
    max-height: calc(50% - 40px); /* 移动端截图区域高度 */
  }
  
  .ui-tree-container,
  .ui-details-container {
    max-height: calc(50% - 40px); /* 移动端右侧区域高度 */
  }
  
  .ui-analysis-panel {
    grid-template-columns: 1fr;
    grid-template-rows: 1fr 1fr;
  }
}

@media (max-width: 480px) {
  .ui-analysis-container {
    grid-template-rows: calc(40% - 32px) calc(60% - 32px); /* 小屏幕垂直布局，截图占40%，详情占60% */
    height: calc(100% - 80px);
    max-height: calc(100% - 80px);
    min-height: 250px;
  }
  
  .screenshot-panel {
    max-height: calc(40% - 32px); /* 小屏幕截图区域高度 */
  }
  
  .ui-tree-container,
  .ui-details-container {
    max-height: calc(60% - 32px); /* 小屏幕右侧区域高度 */
  }
  
  .ui-analysis-panel {
    grid-template-columns: 1fr;
    grid-template-rows: 1fr 1fr;
  }
}

/* 响应式UI信息卡片 */
@media (max-width: 768px) {
  .screenshot-content {
    min-height: 250px;
  }
  
  .screenshot-image {
    max-height: 300px;
  }
  
  .title-actions {
    flex-direction: column;
    gap: 0.25rem;
  }
}

@media (max-width: 480px) {
  .screenshot-content {
    min-height: 200px;
  }
  
  .screenshot-image {
    max-height: 250px;
  }
  
  .group-title {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.75rem;
  }
  
  .title-actions {
    width: 100%;
    justify-content: flex-start;
  }
}

/* 电池内容区域 - 使用flexbox布局 */
.battery-content {
  display: flex;
  flex-direction: column;
  height: calc(100% - 60px); /* 减去标题高度 */
  gap: 0.75rem;
}

/* 电池基本信息样式 */
.battery-basic-info {
  display: grid;
  grid-template-columns: 1fr 1fr; /* 两列显示 */
  gap: 0.75rem;
  flex-shrink: 0; /* 不收缩 */
}

/* 电池图表容器 - 占据剩余空间 */
.battery-chart-container {
  flex: 1; /* 占据剩余空间 */
  min-height: 300px; /* 增加最小高度 */
  position: relative;
  background: rgba(255, 255, 255, 0.3);
  border-radius: 12px;
  border: 1px solid rgba(226, 232, 240, 0.6);
  padding: 1rem;
  overflow: hidden; /* 防止超出 */
}

.battery-chart {
  width: 100%;
  height: 100%;
  min-height: 250px; /* 增加图表最小高度 */
}

/* 电池信息分割线 */
.battery-divider {
  height: 1px;
  background: linear-gradient(90deg, transparent, #e5e7eb, transparent);
  margin: 0.75rem 0;
  position: relative;
}

.battery-divider::before {
  content: '';
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  width: 4px;
  height: 4px;
  background: #e5e7eb;
  border-radius: 50%;
}

/* 电池主要分割线 - 更明显 */
.battery-main-divider {
  height: 2px;
  background: linear-gradient(90deg, transparent, var(--theme-primary-alpha-30), var(--theme-primary-alpha-50), var(--theme-primary-alpha-30), transparent);
  margin: 1.5rem 0;
  position: relative;
  border-radius: 1px;
}

.battery-main-divider::before {
  content: '';
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  width: 8px;
  height: 8px;
  background: var(--theme-primary);
  border-radius: 50%;
  box-shadow: 0 0 8px var(--theme-primary-alpha-40);
}

/* 电池状态信息标签样式 */
.battery-info-group .battery-status-info .info-item .label {
  color: var(--theme-primary) !important; /* 主题色 */
  font-weight: 600;
}

/* 深色模式下的电池状态信息标签样式 */
.dark-theme .battery-info-group .battery-status-info .info-item .label {
  color: #60a5fa !important; /* 深色模式下的蓝色主题色 */
  font-weight: 600;
}

.battery-info-group .group-title {
  display: flex;
  align-items: center;
  justify-content: flex-start;
  gap: 0.75rem;
  position: relative;
}

.title-left {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex: 1;
}

.title-left .battery-icon {
  margin-left: 1rem;
}

.battery-switch-container {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.custom-switch {
  position: relative;
  display: inline-flex;
  align-items: center;
  height: 22px;
  font-size: 14px;
  line-height: 22px;
  vertical-align: middle;
  cursor: pointer;
}

.switch-core {
  position: relative;
  box-sizing: border-box;
  width: 40px;
  height: 22px;
  margin: 0;
  vertical-align: middle;
  background: #c8ccd3;
  border: 1px solid #c8ccd3;
  border-radius: 11px;
  outline: 0;
  transition: border-color 0.3s, background-color 0.3s;
}

.switch-core::after {
  position: absolute;
  top: 1px;
  left: 1px;
  width: 18px;
  height: 18px;
  background-color: #fff;
  border-radius: 100%;
  transition: all 0.3s;
  content: "";
}

.custom-switch.switch-checked .switch-core {
  background-color: var(--theme-primary);
  border-color: var(--theme-primary);
}

.custom-switch.switch-checked .switch-core::after {
  left: 100%;
  margin-left: -19px;
}

.switch-label {
  font-size: 0.75rem;
  font-weight: 500;
  color: #64748b;
  white-space: nowrap;
}

.title-left {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.battery-icon {
  display: flex;
  align-items: center;
  gap: 0.25rem;
}

.battery-body {
  width: 40px;
  height: 16px;
  border: 1px solid #e5e7eb;
  border-radius: 4px;
  position: relative;
  overflow: hidden;
  background: #f8fafc;
}

.battery-fill {
  height: 100%;
  transition: all 0.3s ease;
  min-width: 2px;
  position: relative;
  border-radius: 3px;
  background: #e5e7eb; /* 默认背景色 */
}

.battery-fill::after {
  content: '';
  position: absolute;
  right: 1px;
  top: 1px;
  bottom: 1px;
  width: 2px;
  background: rgba(255,255,255,0.4);
  border-radius: 1px;
}

.battery-tip {
  width: 2px;
  height: 6px;
  background: #e5e7eb;
  border-radius: 0 1px 1px 0;
  margin-left: -1px;
}

.battery-percentage {
  font-size: 0.75rem;
  font-weight: 600;
  color: var(--theme-primary);
  min-width: 25px;
  text-align: center;
}

/* 电池电量颜色分级 - 红橙绿渐变 */
.battery-fill.low {
  background: linear-gradient(90deg, #dc2626, #ef4444, #f87171) !important;
}

.battery-fill.medium {
  background: linear-gradient(90deg, #ea580c, #f59e0b, #fbbf24) !important;
}

.battery-fill.high {
  background: linear-gradient(90deg, #16a34a, #22c55e, #4ade80) !important;
}

/* 充电状态动画 */
.battery-fill.charging::before {
  content: '';
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(255, 255, 255, 0.3);
  animation: pulse 1.5s infinite;
  z-index: 1;
}

/* 电池状态样式 */
.status-charging {
  color: #22c55e !important;
  font-weight: 600;
}

.status-discharging {
  color: #f59e0b !important;
}

.status-full {
  color: #22c55e !important;
  font-weight: 600;
}

.status-not-charging {
  color: #64748b !important;
}

.status-unknown {
  color: #64748b !important;
}

/* 电池健康度样式 */
.health-good {
  color: #22c55e !important;
  font-weight: 600;
}

.health-temperature {
  color: #f59e0b !important;
  font-weight: 600;
}

.health-bad {
  color: #ef4444 !important;
  font-weight: 600;
}

.health-unknown {
  color: #64748b !important;
}

.info-item {
  display: flex;
  align-items: center;
  padding: 0.75rem;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.5);
  border: 1px solid rgba(226, 232, 240, 0.6);
  transition: all 0.2s ease;
  gap: 1rem;
  position: relative;
}

.info-item:hover {
  background: rgba(255, 255, 255, 0.8);
  border-color: var(--theme-primary-alpha-20);
  transform: translateX(2px);
}

.label {
  flex-shrink: 0;
  font-weight: 600;
  color: #475569;
  font-size: 0.9rem;
  cursor: default;
  min-width: 100px;
  text-align: left;
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.label::before {
  content: '•';
  color: var(--theme-primary);
  font-size: 1.2rem;
  opacity: 0.7;
}

.value-container {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  flex: 1;
  position: relative;
  padding-right: 1rem;
}

.copy-btn {
  opacity: 0;
  transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  padding: 0.25rem !important;
  width: 1.5rem !important;
  height: 1.5rem !important;
  min-width: 1.5rem !important;
  background: transparent !important;
  border: none !important;
  box-shadow: none !important;
  position: absolute;
  right: 0;
  z-index: 1;
  border-radius: 0 !important;
  color: var(--theme-primary) !important;
}

.info-item:hover .copy-btn {
  opacity: 1;
}

.copy-btn:hover {
  background: transparent !important;
  color: var(--theme-primary-dark) !important;
  border: none !important;
  transform: translateY(-1px);
  box-shadow: 0 2px 8px var(--theme-primary-alpha-15);
}

.copy-btn:focus {
  background: transparent !important;
  box-shadow: none !important;
  border: none !important;
}

/* 弹窗标题字体大小调整 */
.p-dialog .p-dialog-header {
  font-size: 1rem !important;
}

.p-dialog .p-dialog-header .p-dialog-title {
  font-size: 1rem !important;
  font-weight: 600 !important;
}

/* 控件详情内的复制按钮样式（左侧内联显示，悬浮可见） */
.ui-details .value-container {
  display: flex;
  justify-content: flex-end;
  align-items: center;
  gap: 0.25rem;
}

.ui-details .copy-btn {
  display: none;
  opacity: 1;
  padding: 0.125rem !important;
  width: auto !important;
  height: auto !important;
  min-width: 0 !important;
  color: var(--theme-text-secondary) !important;
  background: transparent !important;
  border: none !important;
  cursor: pointer;
  position: absolute;
  right: 0;
}

.ui-details .detail-item:hover .copy-btn {
  display: inline-flex;
  color: var(--theme-primary) !important;
}


.value {
  color: #0f172a;
  font-weight: 500;
  font-size: 0.9rem;
  cursor: default;
  line-height: 1.4;
}

.value.code {
  font-family: 'Monaco', 'Cascadia Code', monospace;
  background: var(--theme-primary-alpha-4);
  padding: 0.5rem 0.75rem;
  border-radius: 6px;
  font-size: 0.85rem;
  border: 1px solid var(--theme-primary-alpha-10);
  cursor: default;
  word-break: break-word;
  line-height: 1.5;
}

/* fingerprint字段特殊样式 */
.fingerprint-item {
  grid-column: 1 / -1;
}

.fingerprint-item .value.code {
  font-size: 0.8rem;
  line-height: 1.6;
  background: var(--theme-primary-alpha-2);
  border: 1px solid var(--theme-primary-alpha-5);
}

/* 大屏幕下的单列布局 */
@media (min-width: 1200px) {
  .info-item {
    margin-bottom: 0;
  }
}

.battery-info {
  display: flex;
  justify-content: center;
  align-items: center;
  padding: 0.75rem 0;
}

.battery-level {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.battery-icon {
  display: flex;
  align-items: center;
}



.charging-icon {
  position: absolute;
  left: 50%;
  top: 50%;
  transform: translate(-50%, -50%);
  color: white;
  font-size: 1rem;
  text-shadow: 0 0 3px rgba(0,0,0,0.5);
  z-index: 2;
}

.battery-tip {
  width: 3px;
  height: 10px;
  background: var(--theme-primary);
  border-radius: 0 2px 2px 0;
  margin-left: -1px;
}

.battery-text {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.125rem;
}

.percentage {
  font-size: 1.25rem;
  font-weight: 700;
  color: #0f172a;
}

.status {
  font-size: 0.8rem;
  color: var(--theme-primary);
}

.status.charging {
  color: var(--theme-primary);
  font-weight: 500;
}

/* 存储空间图表样式 */
.chart-container {
  padding: 0.5rem 0;
  margin-top: 1rem;
  border-top: 1px solid var(--theme-primary-alpha-10);
  overflow: visible;
  position: relative;
}

.chart-title {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 0.75rem;
}

.chart-title .label {
  font-size: 0.9rem;
  font-weight: 600;
  color: var(--theme-primary);
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.chart-title .label::before {
  content: '';
  width: 4px;
  height: 16px;
  background: var(--theme-primary);
  border-radius: 2px;
}

.storage-tip {
  color: var(--theme-primary-alpha-60);
  font-size: 0.8rem;
  cursor: default;
  transition: color 0.2s ease;
}

.storage-tip:hover {
  color: var(--theme-primary);
}

.storage-chart {
  width: 100%;
  height: 80px;
  border-radius: 8px;
  overflow: hidden;
  background: transparent;
}

/* 存储空间进度条 */
.progress-bar {
  display: flex;
  width: 100%;
  height: 18px;
  background: linear-gradient(180deg, rgba(236,72,153,0.06), rgba(236,72,153,0.04));
  border: 1px solid var(--theme-primary-alpha-15);
  border-radius: 6px;
  overflow: visible;
  position: relative;
}

.progress-used {
  background: var(--theme-primary);
  border-right: 1px solid var(--theme-primary-alpha-20);
  cursor: pointer;
  pointer-events: auto;
  transition: all 0.3s ease;
  position: relative;
  border-radius: 6px 0 0 6px;
  clip-path: content-box;
}

.progress-used:hover {
  background: var(--theme-primary-dark);
  transform: scaleY(1.05);
  z-index: 1;
}

.progress-remaining {
  background: transparent;
  cursor: pointer;
  pointer-events: auto;
  transition: all 0.3s ease;
  position: relative;
  border-radius: 0 6px 6px 0;
  clip-path: content-box;
}

.progress-remaining:hover {
  background: var(--theme-primary-alpha-10);
  transform: scaleY(1.05);
  z-index: 1;
}

/* Tooltip 样式已在 global.css 中统一定义 */

.current-app {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.75rem;
}

.app-icon {
  width: 40px;
  height: 40px;
  background: var(--theme-gradient-primary);
  border-radius: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
  font-size: 1.25rem;
}

.app-info {
  flex: 1;
}

.app-name {
  margin: 0;
  font-size: 1rem;
  font-weight: 600;
  color: #0f172a;
  line-height: 1.3;
}

.activity-label {
  color: #64748b;
  margin-right: 0.5rem;
  font-size: 0.8rem;
}

.activity-value {
  font-family: 'Monaco', 'Cascadia Code', monospace;
  background: var(--theme-primary-alpha-8);
  padding: 0.25rem 0.5rem;
  border-radius: 4px;
  color: var(--theme-primary);
  font-size: 0.85rem;
}

.app-activity {
  margin-top: 0.25rem;
  display: flex;
  align-items: center;
}

.apps-list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
  gap: 0.75rem;
  max-height: 300px;
  overflow-y: auto;
  padding: 0.75rem;
}

.app-item {
  display: flex;
  align-items: center;
  gap: 0.625rem;
  padding: 0.625rem;
  border-radius: 8px;
  background: rgba(248, 250, 252, 1);
  border: 1px solid rgba(226, 232, 240, 1);
  transition: all 0.2s ease;
}

.app-item:hover {
  background: rgba(37, 99, 235, 0.04);
  border-color: rgba(37, 99, 235, 0.2);
  transform: translateX(2px);
}

.app-icon-small {
  width: 28px;
  height: 28px;
  background: var(--theme-primary-alpha-8);
  border-radius: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--theme-primary);
  font-size: 0.875rem;
}

.app-details {
  flex: 1;
  display: flex;
  flex-direction: column;
}

.app-details .app-name {
  font-size: 0.8rem;
  font-weight: 500;
  color: #0f172a;
}

.app-details .app-version {
  font-size: 0.75rem;
  color: #64748b;
  margin-top: 0.1rem;
}

.empty-apps {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 1.5rem;
  color: #64748b;
  gap: 0.5rem;
}

.no-device-selected {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 400px;
}

.empty-content {
  text-align: center;
  color: #64748b;
  max-width: 320px;
}

.empty-content h3 {
  margin: 0.75rem 0 0.5rem 0;
  color: #0f172a;
  font-size: 1.25rem;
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

@keyframes pulse {
  0%, 100% {
    opacity: 1;
  }
  50% {
    opacity: 0.7;
  }
}

@media (max-width: 479px) {
  .header-content {
    flex-direction: column;
    gap: 1rem;
    text-align: center;
  }
  
  .content-layout {
    flex-direction: column;
    gap: 1rem;
  }
  
  .info-grid {
    width: 100%;
  }
  
  .info-group {
    padding: 1rem;
    margin-bottom: 1rem;
  }
  
  .group-title {
    font-size: 0.95rem;
    margin-bottom: 1rem;
  }
  
  .info-items-container {
    grid-template-columns: 1fr;
    gap: 0.5rem;
  }
  
  .info-item {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
    padding: 0.75rem;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.8);
    border: 1px solid rgba(226, 232, 240, 0.8);
  }
  
  .label {
    min-width: auto;
    font-size: 0.85rem;
    color: #64748b;
  }
  
  .label::before {
    display: none;
  }
  
  .value-container {
    padding-right: 0;
    width: 100%;
  }
  
  .copy-btn {
    opacity: 0;
    position: relative;
    margin-top: 0.5rem;
    align-self: flex-end;
    transition: opacity 0.2s ease;
  }
  
  .info-item:hover .copy-btn {
    opacity: 1;
  }
  
  .value {
    font-size: 0.9rem;
    word-break: break-word;
  }
  
  .value.code {
    font-size: 0.8rem;
    padding: 0.5rem;
    width: 100%;
  }
  
  .fingerprint-item .value.code {
    font-size: 0.75rem;
  }
}

@media (max-width: 480px) {
  .device-detail-root {
    padding: 1rem;
  }
  
  .info-group {
    padding: 0.75rem;
  }
  
  .info-item {
    padding: 0.5rem;
  }
  
  .group-title {
    font-size: 0.9rem;
  }
  
  .label {
    font-size: 0.8rem;
  }
  
  .value {
    font-size: 0.85rem;
  }
}

/* 浅色模式下的确认对话框样式 - 只在非深色模式下生效 */
:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog) {
  background: white !important;
  border-radius: 16px !important;
  box-shadow: 0 10px 25px rgba(0, 0, 0, 0.1) !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-header) {
  background: white !important;
  border-bottom: 1px solid #e5e7eb !important;
  padding: 1rem 1.5rem !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-content) {
  background: white !important;
  padding: 1.5rem !important;
  color: #374151 !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-footer) {
  background: white !important;
  border-top: 1px solid #e5e7eb !important;
  padding: 1rem 1.5rem !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-title) {
  color: #1f2937 !important;
  font-weight: 600 !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-confirm-dialog-message) {
  color: #374151 !important;
  line-height: 1.5 !important;
}

:deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button) {
  border-radius: 6px !important;
  font-weight: 500 !important;
}

/* 浅色模式下的确认对话框按钮样式 - 只在非深色模式下生效 */
:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button.p-confirm-dialog-accept),
:not(.dark-theme) :deep(.p-confirm-popup .p-confirm-popup-footer .p-button.p-confirm-dialog-accept),
:not(.dark-theme) :deep(.p-dialog .p-dialog-footer .p-button.p-button-primary) {
  background: var(--theme-primary) !important;
  border-color: var(--theme-primary) !important;
  color: #ffffff !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button.p-confirm-dialog-accept:hover),
:not(.dark-theme) :deep(.p-confirm-popup .p-confirm-popup-footer .p-button.p-confirm-dialog-accept:hover),
:not(.dark-theme) :deep(.p-dialog .p-dialog-footer .p-button.p-button-primary:hover) {
  background: var(--theme-primary-dark) !important;
  border-color: var(--theme-primary-dark) !important;
  color: #ffffff !important;
  box-shadow: 0 4px 12px var(--theme-primary-alpha-40) !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button.p-confirm-dialog-reject) {
  background: #f3f4f6 !important;
  border-color: #d1d5db !important;
  color: #374151 !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button.p-confirm-dialog-reject:hover) {
  background: #e5e7eb !important;
  border-color: #9ca3af !important;
}

/* 浅色模式下的全局覆盖，确保所有对话框都是白色背景 - 只在非深色模式下生效 */
:not(.dark-theme) :deep(.p-dialog-mask .p-dialog) {
  background: white !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog .p-dialog-content) {
  background: white !important;
  color: #374151 !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog .p-dialog-header) {
  background: white !important;
}

:not(.dark-theme) :deep(.p-dialog-mask .p-dialog .p-dialog-footer) {
  background: white !important;
}

/* 深色模式样式 */
.dark-theme .device-detail-root {
  background-color: transparent;
}

.dark-theme .info-group {
  background: rgba(30, 41, 59, 0.6);
  border: 1px solid rgba(51, 65, 85, 0.8);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.2);
}

.dark-theme .info-group:hover {
  border-color: rgba(37, 99, 235, 0.5);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.3);
}

.dark-theme .group-title {
  color: #60a5fa;
  border-bottom: 2px solid rgba(37, 99, 235, 0.3);
  background: rgba(30, 41, 59, 0.6);
}

.dark-theme .group-title::before {
  background: #60a5fa;
}

/* 深色模式下的分组图标 */
.dark-theme .group-title i {
  color: #60a5fa !important;
}

.dark-theme .info-item {
  background: rgba(15, 23, 42, 0.5);
  border: 1px solid rgba(51, 65, 85, 0.6);
}

.dark-theme .info-item:hover {
  background: rgba(15, 23, 42, 0.8);
  border-color: rgba(37, 99, 235, 0.3);
}

.dark-theme .label {
  color: #cbd5e1;
}

.dark-theme .label::before {
  color: #60a5fa;
}

.dark-theme .value {
  color: #f8fafc;
}

.dark-theme .value.code {
  background: rgba(37, 99, 235, 0.1);
  border: 1px solid rgba(37, 99, 235, 0.2);
  color: #60a5fa;
}



/* 深色模式下的电池信息 */
.dark-theme .battery-info-group {
  background: rgba(30, 41, 59, 0.6);
  border: 1px solid rgba(51, 65, 85, 0.8);
}

.dark-theme .battery-basic-info {
  background: transparent;
}

.dark-theme .battery-basic-info .info-item {
  background: rgba(15, 23, 42, 0.5);
  border: 1px solid rgba(51, 65, 85, 0.6);
}

.dark-theme .battery-basic-info .label {
  color: #cbd5e1 !important;
}

.dark-theme .battery-basic-info .value {
  color: #f8fafc !important;
}

.dark-theme .battery-status-info .info-item {
  background: rgba(15, 23, 42, 0.5);
  border: 1px solid rgba(51, 65, 85, 0.6);
}

.dark-theme .battery-status-info .label {
  color: #60a5fa !important;
}

.dark-theme .battery-status-info .value {
  color: #f8fafc !important;
}

.dark-theme .battery-divider {
  background: linear-gradient(90deg, transparent, #475569, transparent);
}

.dark-theme .battery-divider::before {
  background: #475569;
}

/* 深色模式下的存储空间进度条 */
.dark-theme .progress-bar {
  background: linear-gradient(180deg, rgba(37, 99, 235, 0.1), rgba(37, 99, 235, 0.05));
  border: 1px solid rgba(37, 99, 235, 0.2);
}

.dark-theme .progress-used {
  background: #60a5fa;
  border-right: 1px solid rgba(37, 99, 235, 0.3);
}

.dark-theme .progress-used:hover {
  background: #3b82f6;
}

.dark-theme .progress-remaining:hover {
  background: rgba(37, 99, 235, 0.15);
}

/* 深色模式下的图表容器 */
.dark-theme .battery-chart-container {
  background: rgba(15, 23, 42, 0.3);
  border-radius: 8px;
  border: 1px solid rgba(51, 65, 85, 0.6);
}

/* 深色模式下的存储空间图表标题 */
.dark-theme .chart-title .label {
  color: #60a5fa !important;
}

.dark-theme .chart-title .label::before {
  background: #60a5fa;
}

.dark-theme .storage-tip {
  color: #94a3b8;
}

.dark-theme .storage-tip:hover {
  color: #60a5fa;
}

/* 深色模式下的状态样式 */
.dark-theme .status-charging {
  color: #34d399 !important;
}

.dark-theme .status-discharging {
  color: #fbbf24 !important;
}

.dark-theme .status-full {
  color: #34d399 !important;
}

.dark-theme .status-not-charging {
  color: #94a3b8 !important;
}

.dark-theme .status-unknown {
  color: #94a3b8 !important;
}

/* 深色模式下的健康度样式 */
.dark-theme .health-good {
  color: #34d399 !important;
}

.dark-theme .health-temperature {
  color: #fbbf24 !important;
}

.dark-theme .health-bad {
  color: #f87171 !important;
}

.dark-theme .health-unknown {
  color: #94a3b8 !important;
}

/* 深色模式下的电池图标 */
.dark-theme .battery-fill.low {
  background: linear-gradient(90deg, #f87171, #fb7185, #fca5a5) !important;
}

.dark-theme .battery-fill.medium {
  background: linear-gradient(90deg, #fbbf24, #fcd34d, #fde68a) !important;
}

.dark-theme .battery-fill.high {
  background: linear-gradient(90deg, #34d399, #6ee7b7, #a7f3d0) !important;
}

/* 深色模式下的确认对话框 - 使用更强的选择器 */
html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog) {
  background: #1e293b !important;
  border: 1px solid #334155 !important;
  border-radius: 16px !important;
  box-shadow: 0 10px 25px rgba(0, 0, 0, 0.3) !important;
}

html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-header) {
  background: #1e293b !important;
  border-bottom: 1px solid #334155 !important;
  padding: 1rem 1.5rem !important;
}

html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-content) {
  background: #1e293b !important;
  padding: 1.5rem !important;
  color: #cbd5e1 !important;
}

html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-footer) {
  background: #1e293b !important;
  border-top: 1px solid #334155 !important;
  padding: 1rem 1.5rem !important;
}

html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-title) {
  color: #f8fafc !important;
  font-weight: 600 !important;
}

html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-confirm-dialog-message) {
  color: #cbd5e1 !important;
  line-height: 1.5 !important;
}

html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button.p-confirm-dialog-reject) {
  background: #334155 !important;
  border-color: #475569 !important;
  color: #cbd5e1 !important;
}

html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-button.p-confirm-dialog-reject:hover) {
  background: #475569 !important;
  border-color: #64748b !important;
}



/* 深色模式下的对话框图标 */
html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-header .p-dialog-header-icon) {
  color: #fbbf24 !important;
}

/* 深色模式下的对话框关闭按钮 */
html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-header .p-dialog-header-close) {
  color: #94a3b8 !important;
}

html.dark-theme :deep(.p-dialog-mask .p-dialog.p-confirm-dialog .p-dialog-header .p-dialog-header-close:hover) {
  color: #cbd5e1 !important;
  background: rgba(51, 65, 85, 0.5) !important;
}

/* 深色模式下的Toast通知 - 使用更强的选择器 */
html.dark-theme :deep(.p-toast) {
  background: #1e293b !important;
  border: 1px solid #334155 !important;
  color: #cbd5e1 !important;
}

html.dark-theme :deep(.p-toast .p-toast-message) {
  background: #1e293b !important;
  border: 1px solid #334155 !important;
  color: #cbd5e1 !important;
}

html.dark-theme :deep(.p-toast .p-toast-message-text) {
  color: #cbd5e1 !important;
}

html.dark-theme :deep(.p-toast .p-toast-message-summary) {
  color: #f8fafc !important;
  font-weight: 600 !important;
}

html.dark-theme :deep(.p-toast .p-toast-message-detail) {
  color: #cbd5e1 !important;
}

html.dark-theme :deep(.p-toast .p-toast-icon-close) {
  color: #94a3b8 !important;
}

html.dark-theme :deep(.p-toast .p-toast-icon-close:hover) {
  color: #cbd5e1 !important;
}

/* 深色模式下的Toast图标颜色 */
html.dark-theme :deep(.p-toast .p-toast-message.p-toast-message-success .p-toast-message-icon) {
  color: #34d399 !important;
}

html.dark-theme :deep(.p-toast .p-toast-message.p-toast-message-error .p-toast-message-icon) {
  color: #f87171 !important;
}

html.dark-theme :deep(.p-toast .p-toast-message.p-toast-message-warn .p-toast-message-icon) {
  color: #fbbf24 !important;
}

html.dark-theme :deep(.p-toast .p-toast-message.p-toast-message-info .p-toast-message-icon) {
  color: #60a5fa !important;
}

/* 响应式布局调整 */
@media (max-width: 1024px) {
  .device-detail-root {
    padding-left: 170px; /* 为左侧导航栏留出空间(140px + 10px + 20px) */
    padding-right: 0.75rem; /* 减少右侧padding */
  }
}

@media (max-width: 768px) {
  .device-detail-root {
    padding: 1rem 1rem 80px 1rem; /* 为底部导航栏留出空间 */
  }
}

/* 深色模式下的电池图标百分比 */
.dark-theme .battery-percentage {
  color: #60a5fa;
}

/* 深色模式下的电池图标边框 */
.dark-theme .battery-body {
  border: 1px solid #475569;
  background: rgba(15, 23, 42, 0.5);
}

.dark-theme .battery-tip {
  background: #475569;
}

/* 深色模式下的开关标签 */
.dark-theme .switch-label {
  color: #94a3b8;
}

/* 深色模式下的开关核心 */
.dark-theme .switch-core {
  background: #475569;
  border: 1px solid #475569;
}

.dark-theme .switch-core::after {
  background-color: #f8fafc;
}

.dark-theme .custom-switch.switch-checked .switch-core {
  background-color: #60a5fa;
  border-color: #60a5fa;
}

.dark-theme .switch-input:checked + .switch-label .switch-slider {
  background-color: #60a5fa;
  border-color: #60a5fa;
}

.dark-theme .switch-text {
  color: #94a3b8;
}

/* 深色模式下的指纹项特殊样式 */
.dark-theme .fingerprint-item .value.code {
  background: rgba(37, 99, 235, 0.05);
  border: 1px solid rgba(37, 99, 235, 0.1);
  color: #60a5fa;
}

/* 深色模式下的应用标题 */
.dark-theme .app-title {
  background: var(--theme-gradient-primary);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}
</style>
