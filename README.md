# T

<p align="center">
  <img src="assets/orbsi.svg" width="112" alt="T Logo" />
</p>

> **T** — 轻量级 Windows 纯 TUN 网络代理客户端。  
> 基于 **Rust + Native Shell 0.8.1** 与 **Mihomo** 构建，参考 [LingCore/Orbsi](https://github.com/LingCore/Orbsi) 项目并在其基础上进行定制与功能重构，解压即用。

## 核心特性

- **便携压缩包开箱即用**：提供 `T-Windows-x64.zip` 便携包（内含 `T.exe`、`T-helper.exe` 与构建时自动拉取的最新稳定版 `core/mihomo.exe`），无运行时释放可执行文件行为；同目录新建空 `data` 文件夹即可切换为便携配置模式。
- **内核版本识别与一键更新**：在「偏好设置」内支持自动识别当前 Mihomo 内核版本，一键检查并在线拉取最新 Release 覆盖升级。
- **纯 TUN 虚拟网卡与安全防护**：Windows 采用独立 `TTunHelper` LocalSystem 权限服务，首次开启仅触发一次 UAC，后续零弹窗；内置防 WebRTC / DNS / IPv6 泄露、断流保护（Kill Switch）与退出自动清理系统代理。
- **简洁平铺操作台**：底部采用平铺式单层导航栏（`节点` / `连接` / `订阅`），支持标准 / 紧凑节点列表切换、一键测速、延迟色阶标示、按延迟排序与快速筛选。
- **多格式订阅与规则分流**：支持远程 URL 订阅、本地 `.yaml` / `.yml`、sing-box JSON 配置、剪贴板一键导入与常见节点 URI（VLESS REALITY / WS / gRPC、VMess、Trojan、Hysteria2、TUIC v5、AnyTLS、Shadowsocks）；支持一键编辑当前配置 YAML、自定义域名 / IP / CIDR 与**进程级（`PROCESS-NAME`）**直连/代理规则及命中测试。
- **双层 DNS 分流与排查工具**：DNS 精简为「直连 DNS」（默认 `system` 系统 DNS）与「代理 DNS」，自定义直连规则自动绑定直连 DNS；「连接」页支持按域名 / IP / 进程 / 规则筛选排序、DNS 实时解析测试与内核日志查看。
- **便捷系统集成**：支持开机静默自启到托盘、全局快捷键（`Ctrl+Alt+T` / `Alt+Shift+T`）一键开关连接、双形态悬浮网速条及一键导出脱敏诊断报告。

## 下载使用

前往 [Releases](https://github.com/mingseal0-arch/Orbsi/releases) 页面下载最新的 **`T-Windows-x64.zip`**，解压后直接运行 `T.exe` 即可。

## GitHub Actions 自动构建与 Release

工作流 [build-windows.yml](.github/workflows/build-windows.yml) 会在每次推送到仓库时自动执行：
1. 生成最新 `T` 图标资源；
2. 运行核心单元测试；
3. 编译 `T.exe` 与 `T-helper.exe` 并自动拉取最新稳定版 `Mihomo` 内核；
4. 打包为便携压缩包 `T-Windows-x64.zip`，上传至 Actions 产物并自动更新 **GitHub Release**。

## 开源协议与致谢

- **上游参考**：本项目参考并基于 [LingCore/Orbsi](https://github.com/LingCore/Orbsi) 进行构建与二次开发。
- **源代码**：采用 [GNU General Public License v3.0 (GPL-3.0)](LICENSE) 协议开源。
- **代理内核 [Mihomo](https://github.com/MetaCubeX/mihomo)**：GPL-3.0-only。
- **GUI 框架 [Native Shell](https://github.com/longbridge/nsh)**：Apache-2.0。
- **矢量图标 [Phosphor Icons](https://phosphoricons.com/)**：[MIT License](assets/icons/phosphor/LICENSE)。
- **分流规则集 [meta-rules-dat](https://github.com/MetaCubeX/meta-rules-dat)**（GPL-3.0）。
