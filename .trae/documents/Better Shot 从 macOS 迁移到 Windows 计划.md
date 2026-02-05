# Better Shot 从 macOS 迁移到 Windows 计划

## 项目分析

当前项目是一个使用 Tauri 2 构建的截图工具应用，主要支持 macOS 平台，使用了很多 macOS 特定的 Rust 包。

### 主要功能
- 截图（区域、全屏、窗口）
- OCR 文本识别（暂时不迁移）
- 图像处理（裁剪、特效）
- 剪贴板操作
- 系统集成（托盘菜单、快捷键）

### 需要迁移的部分

1. **依赖项**
   - 移除 macOS 特定的依赖（objc2 系列）
   - 保留跨平台依赖（如 xcap）

2. **核心功能**
   - 截图功能：使用 xcap 库实现跨平台截图
   - 鼠标位置获取：替换 AppleScript
   - 窗口管理：调整为 Windows 风格

3. **系统集成**
   - 自动启动：调整为 Windows 风格
   - 托盘菜单：确保在 Windows 上正常显示
   - 权限处理：调整为 Windows 权限模型

## 迁移步骤

### 1. 依赖项调整
- 修改 `Cargo.toml`，移除 macOS 特定依赖
- 保留 `xcap` 等跨平台依赖
- 添加 Windows 特定依赖（如需要）

### 2. 截图功能迁移
- 保留并利用现有的 `xcap` 库实现跨平台截图
- 为 Windows 实现 `native_capture_*` 系列函数，替代 macOS 原生的 `screencapture` 命令
  - 实现 `native_capture_interactive`
  - 实现 `native_capture_fullscreen`
  - 实现 `native_capture_window`

### 3. 辅助功能迁移
- 实现 Windows 平台的鼠标位置获取
- 调整窗口管理逻辑，移除 macOS 特定代码

### 4. 系统集成调整
- 调整自动启动配置，适配 Windows 注册表
- 确保托盘菜单在 Windows 上正常工作
- 调整权限处理逻辑，适配 Windows 权限模型

### 5. OCR 功能处理
- 保留 OCR 功能的占位符
- 暂时禁用 Windows 平台的 OCR 功能
- 后续考虑使用 RESTful API 方式实现

### 6. 测试与验证
- 测试所有功能在 Windows 上的正常运行
- 确保快捷键、托盘菜单等系统集成功能正常
- 验证截图、图像处理等核心功能正常

## 技术选型

### 截图实现
- 使用现有的 `xcap` 库实现跨平台截图
- 对于需要原生 Windows 功能的部分，使用 Windows API 补充

### 鼠标位置获取
- 使用 Windows API (GetCursorPos) 或跨平台库

### 窗口管理
- 使用 Tauri 提供的跨平台窗口管理 API
- 对于平台特定功能，使用条件编译

## 预期结果

- 应用能够在 Windows 上正常运行
- 核心功能（截图、图像处理）在 Windows 上可用
- 系统集成功能（托盘菜单、快捷键、自动启动）在 Windows 上正常工作
- OCR 功能暂时禁用，预留接口
- 保持代码的跨平台兼容性，确保在 macOS 上仍然可以正常运行