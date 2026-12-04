# WelcomeToFlorida

在 Windows x64 上运行 Xbox Series 游戏，提供单文件启动器和 Kelvaroq CLI 启动方式。当前 NVIDIA 实机验证使用 VIctory-NVIDIA 后端和 Series S 配置，仓库也提供基于 cool_fox 的启动方式。

## 单文件启动器

将 `WelcomeToFlorida.exe` 放到游戏根目录，与 `game_scarlett_master.exe` 同级。双击打开启动器，点击「启动游戏」。启动器默认使用 Series S、720p 内部渲染与 DLSS Quality 1080p 输出，采用无边框全屏与固定静态采样器顺序，关闭帧生成。已有的超分和帧生成选项由启动器配置继续保存。游戏进度和游戏内设置共用 `%LOCALAPPDATA%\WTFVI\Data`，着色器和管线缓存使用 `%LOCALAPPDATA%\WelcomeToFlorida\nvidia\cache`。

「配置」可以修改游戏、存档、缓存和 Streamline 目录。「超分辨率」可选 DLSS Quality（Q，默认）、DLSS Performance（P）或游戏原生 FidelityFX。以 1080p 输出时，Q 的目标内部渲染分辨率为 1280×720，P 为 960×540。若 Q 启动时崩溃，可以选 P 复测。点击「保存配置」后，下次启动游戏时生效。每次启动的所选模式都会写入诊断日志。Streamline 目录留空会优先使用本机已有的组件，缺失时从 NVIDIA 下载 Streamline 2.14.16 和 DLSS。

「帧生成」可选关闭（默认）或 2× 至 6×，在 DLSS Quality 和 Performance 下可用，保存后下次启动生效。实际倍率由显卡和驱动决定。Windows 需开启硬件加速 GPU 调度。启动日志记录请求倍率，游戏日志记录 Streamline 的支持情况和实际倍率。[NVIDIA Streamline 帧生成文档](https://github.com/NVIDIA-RTX/Streamline/blob/v2.14.16/docs/ProgrammingGuideDLSS_G.md)

「配置 → 清除着色器缓存」会在确认后清除当前已保存缓存目录中的 `shaders` 和 `pipelines`，下次启动游戏时重新编译。游戏运行或正在启动时，此按钮不可用。

「配置 → 导入 NVIDIA SDK」可离线导入官方的 `streamline-sdk-v2.14.16.zip`（Windows x64）。启动器核对 ZIP 的官方 SHA-256，将 DLSS 和帧生成组件安装到 `%LOCALAPPDATA%\WelcomeToFlorida\nvidia\imported-sdk\2.14.16` 并保存所选目录。已有解压目录时，也可以用「Streamline → 浏览」选择 `bin\x64`。[官方 ZIP 与 SHA-256](https://github.com/NVIDIA-RTX/Streamline/releases/expanded_assets/v2.14.16)

游戏中按 F1 可调整渲染选项。「SAVE FOR NEXT START」保存到 `%LOCALAPPDATA%\WelcomeToFlorida\victory-settings.txt`，下次通过单文件启动器启动时自动加载。「SAVE AND RESTART NOW」保存后重新启动游戏。「RESET ALL TO PLAY DEFAULTS」清除 F1 设置，下次启动时恢复启动器预设。DLSS 和 FidelityFX 通过启动器的「配置」切换。

点击「启动游戏」后，界面分别显示检查目录、下载 NVIDIA 组件、安装校验和启动进程的进度。下载会显示已接收大小，获取到总大小时也会显示百分比。连接、解压等没有百分比的阶段会滚动显示等待状态。已有合用组件或选择 FidelityFX 时，对应阶段会标记为跳过。总进度按已处理的阶段计算，游戏进程启动后达到 100%。

「打开日志目录」会打开 `%LOCALAPPDATA%\WelcomeToFlorida\logs`。每次启动会创建一个会话目录，记录启动配置、游戏和渲染输出、Streamline、下载及崩溃文本。「导出日志 ZIP」可将这些会话的文本日志打包，选好保存位置后即可把 ZIP 发给项目维护者。日志可能含本机目录名和设备型号，可先打开检查。

启动器报错时，点击右下角「展开详情」可查看并复制最近一次错误的原因、相关路径和错误代码。游戏或组件安装失败时，详情会显示本次启动的日志目录和相关日志末尾。完整日志可通过「导出日志 ZIP」打包。

**NVIDIA 组件安装失败。** 导出日志 ZIP，查看失败会话里的 `streamline-download.log`。可在「配置」中选择游戏原生 FidelityFX 并保存，跳过 NVIDIA 组件下载。需要 DLSS 时，从 [NVIDIA 官方发布页](https://github.com/NVIDIA-RTX/Streamline/releases/tag/v2.14.16) 下载 `streamline-sdk-v2.14.16.zip` 并解压，在「配置 → Streamline」中选择包含 `sl.interposer.dll`、`sl.common.dll`、`sl.dlss.dll` 和 `nvngx_dlss.dll` 的 `bin\x64` 目录，然后保存配置。

开启帧生成还需要同一 SDK 目录中的 `sl.dlss_g.dll`、`sl.reflex.dll`、`sl.pcl.dll` 和 `nvngx_dlssg.dll`。Streamline 目录留空时，启动器会在启动阶段下载并校验所需组件。

本地构建需要 Rustup、MSVC C++ 构建工具和 Windows SDK。在仓库根目录运行以下命令。

```powershell
.\Build-Launcher.ps1
```

生成文件在 `victory-nvidia\target\wtf-launcher\WelcomeToFlorida.exe`。可用 `-OutputDirectory` 更改输出位置。二进制分发适用 VIctory-NVIDIA 及所含组件的条款。BCPack 表的授权例外见 [许可证说明](LICENSE-NOTICES.md)。

## 构建和启动

准备 Windows x64、支持 AVX2 的 CPU、支持 Shader Model 6.6 和 Mesh Shader 的 Direct3D 12 GPU，以及包含 `game_scarlett_master.exe` 的完整本地游戏目录。构建需要 Rustup、MSVC C++ 构建工具、Windows SDK、Python 3 和 .NET Framework 4.8。

本项目的 NVIDIA 配置已在 Windows 11 x64（内部版本 26200）实测。社区报告记录了 Windows 10 x64 上重编后端并通过追逐战，以及 Windows 10 22H2（19045）上使用 Agility SDK 1.620.2 跑过序章。当前发布配置的 Win10 实机验证仍待完成。[Windows 10 复现说明](docs/series-s-rendering-plan.md#windows-10-兼容性)

### VIctory-NVIDIA（Series S 与 DLSS）

**PowerShell 启动请使用 [`PlayWithSave.ps1`](PlayWithSave.ps1)。** 游戏进度和游戏内设置默认保存在 `%LOCALAPPDATA%\WTFVI\Data`。每次用同一个数据目录启动即可继续游玩。

首次使用时，在仓库根目录打开 PowerShell，构建后端并下载 Streamline `2.14.16`。

```powershell
.\Build-SeriesS-DLSS.ps1
.\victory-nvidia\scripts\get-nvidia-sdks.ps1 -To "$env:LOCALAPPDATA\WelcomeToFlorida\nvidia\sdk"
```

构建完成后运行下面的命令，将路径替换成自己的游戏目录。如果游戏位于脚本默认的同级目录，可以直接运行 `.\PlayWithSave.ps1`。

```powershell
.\PlayWithSave.ps1 -GameDirectory 'D:\Games\My Xbox Game'
```

已有 Streamline 时，可用 `-StreamlineDirectory` 指定包含 DLL 的目录。也可用 `-DataDirectory` 指定仓库外的自定义存档目录，之后每次启动都传入同一路径。

可用 `.\PlayWithSave.ps1 -ImmediatePresent` 试用 DXGI 立即呈现，同时保留 Streamline 代理。另可用 `-NativeSwapChain` 单独测试原生交换链。两项默认关闭，均沿用 DLSS Quality 和关闭帧生成的配置。RTX 5060 Laptop 的帧率与内存记录见 [交换链对照](docs/series-s-rendering-plan.md#streamline-交换链对照)。

**迁移旧档。** 正常退出游戏后，将旧 `data` 目录的全部内容复制到 `%LOCALAPPDATA%\WTFVI\Data`，使游戏的子目录（例如 `7952987A`）直接位于 `Data` 下。如果目标已有存档，请先备份。直接用 `Play-SeriesS-DLSS.ps1` 启动时，旧档默认在 `%LOCALAPPDATA%\WelcomeToFlorida\nvidia\data`。隔离测试的存档位置可在对应 `run.txt` 的 `VICTORY_DATA_DIR=` 一行查到。

### cool_fox

在仓库根目录打开 PowerShell，按顺序构建后端和 CLI，再将后端放到 CLI 的 `native` 目录。

```powershell
Push-Location .\cool_fox
cargo build --locked --profile diag -p victory --features diagnostics
Pop-Location

cargo +1.98.1 build --locked --release --bin kelvaroq --manifest-path .\kelvaroq\Cargo.toml
$cliDir = Join-Path $PWD 'kelvaroq\target\release'
$nativeDir = Join-Path $cliDir 'native'
New-Item -ItemType Directory -Path $nativeDir -Force | Out-Null
Copy-Item -LiteralPath '.\cool_fox\target\diag\victory.exe' -Destination (Join-Path $nativeDir 'kelvaroq-engine.exe')
```

将下面的示例路径替换成自己的游戏目录。

```powershell
.\Play-3D.cmd 'D:\Games\My Xbox Game'
```

已有装入 cool_fox 后端的 Kelvaroq 便携包时，也可传入该目录。目录中应有 `kelvaroq-cli.exe` 和 `native\kelvaroq-engine.exe`。

```powershell
.\Play-3D.cmd 'D:\Games\My Xbox Game' 'D:\Tools\Kelvaroq-Florida'
```

默认存档路径为 `%LOCALAPPDATA%\WelcomeToFlorida\data`，着色器缓存路径为 `%LOCALAPPDATA%\WelcomeToFlorida\cache`。启动前设置 `VICTORY_DATA_DIR` 或 `VICTORY_CACHE_DIR` 可复用已有的本地目录。首次运行需要生成着色器缓存。

#### 复现早期实机配置

按上文构建并安装后端后，从仓库根目录运行以下命令。脚本默认运行本仓库构建的 Kelvaroq 和 cool_fox，游戏路径默认指向同级的游戏目录。本机有 `20261127-133203-series-s-full-textures` 验证目录时，脚本复用其中的缓存和存档。启动后手动进入游戏。

```powershell
.\Play-3D-Validated.ps1
```

用 `-GameDirectory` 指定其他游戏目录。复现历史构建时，另用 `-ValidationDirectory` 指定包含 `portable`、`cache`、`data` 的验证目录。该选项会运行目录内的便携后端。

```powershell
.\Play-3D-Validated.ps1 -GameDirectory 'D:\Games\My Xbox Game' -ValidationDirectory 'D:\Runs\series-s-full-textures'
```

## 渲染验证

2026 年 11 月 28 日，在 RTX 5060 Laptop（8 GB 显存、驱动 `621.01`）上验证 VIctory-NVIDIA 后端。Series S 以 1280×720 渲染，用 DLSS Quality 输出 1920×1080，关闭帧生成。实机已通过序章首个检查点，并拍到了「去钓鱼」任务的乘船段。

| 指标 | 实机记录 |
| --- | --- |
| 帧率 | 观察峰值约 **25 FPS**，序章片段平均约 **15–20 FPS**。帧率随场景变化，固定路线仍待复测。 |
| 固定室外步行实显 | 2 GiB 渲染目标预留试验平均 **9.24 FPS**，P95 帧时间 **136.19 ms**。本轮固定路线的前台 3D 实显目标为平均 **15–25 FPS**、峰值 **30 FPS**。 |
| 整卡显存占用 | 峰值约 **8 GB**（纹理预算试验为 7.64 GiB），短程对照平均约 **5 GB**（5.47 GiB）。跑至首个检查点的一轮平均为 6.59 GiB。 |

固定路线的 CPU 提交、内存压力和画质复测见 [Series S 渲染验证计划](docs/series-s-rendering-plan.md)。RTX 2070 SUPER 上的社区记录另有追逐战设备移除、长时间运行和驾驶掉帧样本。[追逐战与驾驶压力复测](docs/series-s-rendering-plan.md#追逐战与驾驶压力复测)

RTX 2070 SUPER 的另一份报告记录了 FSR 3 帧生成、DLSS 过曝和近景人物缺失。适用构建和帧率统计口径见 [RTX 2070 SUPER 渲染对照](docs/series-s-rendering-plan.md#rtx-2070-super-渲染对照)。

当前配置关闭 BVH 构建，依赖 BVH 的光追通道会被跳过。部分阴影偏暗，材质细节仍在验证。

手机过场的彩色色带出现在 10 位调色通道。当前后端对两份受影响的像素着色器使用显式三线性插值，RTX 5060 Laptop 实机复测已通过手机近景。[调色验证记录](docs/series-s-rendering-plan.md#调色色带)

### NVIDIA 实机截图

![VIctory-NVIDIA 渲染的序章监舍与人物近景](docs/screenshots/nvidia-prologue-cell.png)

![「去钓鱼」任务中的乘船路段，画面可见船尾水花和低空飞机](docs/screenshots/nvidia-fishing-mission.png)

### 早期 cool_fox 截图

2026 年 11 月 27 日，cool_fox 在同一台电脑上以 Series S 配置运行。启用实验性的 Wave64 配对转译、关闭按需 mip 驻留和 BVH 构建后，暖缓存运行约 54 秒显示序章 3D，帧率约 1–2 FPS。

![序章人物与监舍内的阳光](docs/screenshots/prologue-character.png)

![序章人物在窗前，透过玻璃可见院内人物和建筑](docs/screenshots/prologue-window.png)

[下载 5 张原始 PNG 截图（ZIP，约 4.6 MiB）](docs/screenshots/series-s-prologue.zip?raw=true)

## 源码与历史

| 路径 | 用途与版本 |
| --- | --- |
| [`kelvaroq/`](kelvaroq/) | Kelvaroq 启动器和参考实现，来自 [v0.2.0](https://github.com/fablinoo/kelvaroq/tree/v0.2.0)（`0a3c30d`）。 |
| [`cool_fox/`](cool_fox/) | 实测用的 VIctory 分支与原生渲染后端，版本 `f4b48ad`。该提交和父提交来自 [cool-fox-codec 镜像](https://github.com/ComputerScape04/cool-fox-codec/tree/f4b48ad766ddbec1a1867022cd42f7645b0dd55e)，源码树已与实测副本核对。 |
| [`victory-nvidia/`](victory-nvidia/) | 当前 NVIDIA 验证使用的渲染后端，基于 [VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA) 的 `d12eb1b2`。 |
| [原有兼容性探针](docs/legacy-probe.md) | 本仓库中的 Scarlett 调试与启动实验记录。 |

导入的源码保留了上游提交及其祖先。可以用 `git log kelvaroq-v0.2.0`、`git log pareto-residency-37a410b1` 或 `git log d12eb1b2` 查看相应历史。根目录的旧探针提交也保留在 `main`。

## 许可证

根目录的 [LICENSE](LICENSE) 将自有兼容性探针和文档置于 Unlicense 下，[LICENSE-NOTICES.md](LICENSE-NOTICES.md) 说明各导入组件的授权边界。Kelvaroq 主体、VIctory-NVIDIA、cool_fox 和改编自 cool_fox 的 Play-3D.cmd 适用 GPL-3.0-or-later。[Kelvaroq 的研究模块](kelvaroq/research/LICENSE) 适用 GPL-2.0-or-later。

分发 GPL 组件的二进制时，请按对应版本的 GPL 提供完整对应源码，并保留许可证和版权声明。Kelvaroq 的名称和标识另有[上游说明](kelvaroq/README.md#contributing)。

Microsoft DirectStorage SDK 适用 [随附条款和声明](vendor/directstorage-1.3.0/README.md)。BCPack 常量表的权利说明见 [cool_fox 的资产政策](cool_fox/docs/asset-policy.md#the-one-exception)。截图中游戏画面的权利归相应权利人，具体范围见 [许可证说明](LICENSE-NOTICES.md#组件范围)。
