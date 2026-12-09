# T

> **T** — 轻量级 Windows 纯 TUN 网络代理客户端。
> 基于 **Rust + Native Shell 0.8.1** 与 **Mihomo v1.19.34** 构建，界面简洁直观，开箱即用。

<p align="center">
  <img src="assets/orbsi-256.png" width="112" alt="T Logo" />
</p>

## 核心特性

- **纯 TUN 虚拟网卡 · 零系统代理侵入**：Windows 采用独立 LocalSystem 权限助手服务（`orbsi-helper.exe`），首次开启 TUN 仅触发一次 UAC 安装，后续零弹窗；退出或断开时自动清理残留系统代理。
- **简洁平铺操作台**：底部采用平铺式单层导航栏（`节点` / `连接` / `订阅`），快速切换节点列表、实时连接监控与订阅管理。
- **多格式订阅与节点导入**：支持远程 URL 订阅、本地 `.yaml` / `.yml`、sing-box JSON 配置、剪贴板一键导入以及常见节点 URI（VLESS REALITY / WS / gRPC、VMess、Trojan、Hysteria2、TUIC v5、AnyTLS、Shadowsocks）；支持一键编辑当前配置 YAML、一键测速、延迟色阶标示、按延迟排序与快速筛选。
- **自定义直连/代理规则与规则测试**：支持在界面内直接增删自定义直连（`DIRECT`）与代理（`PROXY`）域名/IP/CIDR 规则，内置规则匹配测试器，修改即时生效。
- **双层 DNS 分流与防泄露保护**：DNS 精简为「直连 DNS」（默认 `system` 系统 DNS）与「代理 DNS」，自定义直连规则自动绑定直连 DNS；内置防 WebRTC / DNS / IPv6 泄露及防 QUIC 漏 IP 保护。
- **实时连接监控与悬浮网速条**：可实时查看活动连接的目标域名、命中规则、代理链路与流量统计，支持一键断开指定连接；提供紧凑单行 / 仪表卡双形态悬浮网速条与系统托盘快捷切换节点和代理模式。

## 仓库描述建议（GitHub About）

```text
T — 轻量级 Windows 纯 TUN 网络代理客户端（Rust + Mihomo），支持多格式及 sing-box JSON 订阅导入、自定义直连/代理规则、双层 DNS 分流、防泄露保护与实时连接监控。
```

## 目录结构

```text
.
├── assets/               # T 应用图标、托盘双态图标、Phosphor 矢量图标
├── core/                 # core-manifest.json（构建时校验 Mihomo v1.19.34 SHA-256）
├── crates/
│   ├── orbsi-core/       # 订阅解析、全局分流规则、纯 TUN 运行配置生成与 Mihomo 生命周期管理
│   ├── orbsi-helper/     # Windows LocalSystem TUN 权限助手服务
│   ├── orbsi-updater/    # 安全原子更新执行器
│   └── orbsi-ui/         # Native Shell 原生 Rust 界面、悬浮窗与系统托盘
├── installer/            # Inno Setup 6 安装包脚本
├── scripts/              # 测试与发布打包脚本 (package-release.ps1)
└── tools/gen-icons/      # T 图标资源生成工具
```

## Windows 构建

GitHub Actions 工作流（`.github/workflows/build-windows.yml`）会在每次推送到 `main` 时自动生成 `T` 图标、运行单元测试并构建 `T-Windows-x64` 产物。

本地构建要求：Windows 10 1809 及以上 x64、Visual Studio C++ Build Tools、Rust 1.98.0（参见 `rust-toolchain.toml`）。

```powershell
# 生成 T 图标资源
cargo run --manifest-path tools/gen-icons/Cargo.toml --locked

# 运行工作区全部单元测试
cargo test --locked --workspace

# 编译发布版
cargo build --locked --release --workspace
```

## 开源协议与致谢

- **源代码**：采用 [GNU General Public License v3.0 (GPL-3.0)](LICENSE) 协议开源。
- **代理内核 [Mihomo](https://github.com/MetaCubeX/mihomo)**：GPL-3.0-only。
- **GUI 框架 [Native Shell](https://github.com/longbridge/nsh)**：Apache-2.0。
- **矢量图标 [Phosphor Icons](https://phosphoricons.com/)**：[MIT License](assets/icons/phosphor/LICENSE)。
- **分流规则集 [meta-rules-dat](https://github.com/MetaCubeX/meta-rules-dat)**（GPL-3.0）。
