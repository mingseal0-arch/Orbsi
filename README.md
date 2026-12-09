# T

<p align="center">
  <img src="assets/orbsi.svg" width="112" alt="T Logo" />
</p>

> **T** — 轻量级 Windows 单文件纯 TUN 网络代理客户端。  
> 基于 **Rust + Native Shell 0.8.1** 与 **Mihomo** 构建，内嵌内核与权限服务，下载即用。

## 核心特性

- **单文件开箱即用**：构建时自动拉取最新稳定版 `Mihomo` 内核并连同 `T-helper.exe` 内嵌进单个 `T.exe`，无需手动放置 `core/` 或 `data/` 目录；首次运行自动初始化配置（同目录新建空 `data` 文件夹即可切换为便携模式）。
- **内核版本识别与一键更新**：在「偏好设置」内支持自动识别当前 Mihomo 内核版本，一键检查并在线拉取最新 Release 覆盖升级。
- **纯 TUN 虚拟网卡与安全防护**：Windows 采用独立 `TTunHelper` LocalSystem 权限服务，首次开启仅触发一次 UAC，后续零弹窗；内置防 WebRTC / DNS / IPv6 泄露、断流保护（Kill Switch）与退出自动清理系统代理。
- **简洁平铺操作台**：底部采用平铺式单层导航栏（`节点` / `连接` / `订阅`），支持标准 / 紧凑节点列表切换、一键测速、延迟色阶标示、按延迟排序与快速筛选。
- **多格式订阅与规则分流**：支持远程 URL 订阅、本地 `.yaml` / `.yml`、sing-box JSON 配置、剪贴板一键导入与常见节点 URI（VLESS REALITY / WS / gRPC、VMess、Trojan、Hysteria2、TUIC v5、AnyTLS、Shadowsocks）；支持一键编辑当前配置 YAML、自定义域名 / IP / CIDR 与**进程级（`PROCESS-NAME`）**直连/代理规则及命中测试。
- **双层 DNS 分流与排查工具**：DNS 精简为「直连 DNS」（默认 `system` 系统 DNS）与「代理 DNS」，自定义直连规则自动绑定直连 DNS；「连接」页支持按域名 / IP / 进程 / 规则筛选排序、DNS 实时解析测试与内核日志查看。
- **便捷系统集成**：支持开机静默自启到托盘、全局快捷键（`Ctrl+Alt+T` / `Alt+Shift+T`）一键开关连接、双形态悬浮网速条及一键导出脱敏诊断报告。

## 下载使用

前往 [Releases](https://github.com/mingseal0-arch/Orbsi/releases) 页面直接下载最新的 **`T.exe`** 运行即可。

## 仓库描述建议（GitHub About）

```text
T — 轻量级 Windows 单文件纯 TUN 代理客户端（Rust + Mihomo），内置自动拉取最新内核、进程级与域名分流、双层 DNS、Kill Switch 防泄露、实时连接与 DNS 排查及全局快捷键。
```

## 目录结构

```text
.
├── assets/               # T 矢量图标、生成 PNG/ICO 资源与 Phosphor 图标库
├── core/                 # core-manifest.json（记录 Mihomo 内核版本与 SHA-256）
├── crates/
│   ├── orbsi-core/       # 订阅解析、全局/进程分流规则、纯 TUN 配置生成、Mihomo 管理与内核更新
│   ├── orbsi-helper/     # Windows LocalSystem TUN 权限助手服务 (T-helper.exe)
│   └── orbsi-ui/         # Native Shell 原生 Rust 界面、悬浮网速条、托盘与全局快捷键 (T.exe)
├── installer/            # Inno Setup 6 安装包脚本
├── scripts/              # 测试与发布打包脚本
└── tools/gen-icons/      # T 图标资源生成工具
```

## GitHub Actions 自动构建与 Release

工作流 [build-windows.yml](.github/workflows/build-windows.yml) 会在每次推送到仓库时自动执行：
1. 生成最新 `T` 图标资源（`tools/gen-icons`）；
2. 运行 `orbsi-core` 单元测试；
3. 编译 `T-helper.exe` 并自动拉取最新稳定版 `Mihomo` 内核；
4. 内嵌打包为单文件 `T.exe`，上传至 Actions 产物 `T-Windows-x64` 并自动更新 **GitHub Release**。

## 开源协议与致谢

- **源代码**：采用 [GNU General Public License v3.0 (GPL-3.0)](LICENSE) 协议开源。
- **代理内核 [Mihomo](https://github.com/MetaCubeX/mihomo)**：GPL-3.0-only。
- **GUI 框架 [Native Shell](https://github.com/longbridge/nsh)**：Apache-2.0。
- **矢量图标 [Phosphor Icons](https://phosphoricons.com/)**：[MIT License](assets/icons/phosphor/LICENSE)。
- **分流规则集 [meta-rules-dat](https://github.com/MetaCubeX/meta-rules-dat)**（GPL-3.0）。
