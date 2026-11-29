# Series S 渲染验证计划

## NVIDIA 后端本轮目标

在 RTX 5060 Laptop（8 GB，驱动 621.01）上固定 Series S、1280 × 720 内部渲染、DLSS Quality 输出 1920 × 1080，关闭帧生成。采用同一隔离存档、路线与采集方式，从序章跑到首个可达检查点。本轮优先处理 P3 的缺头、缺纹理和模糊，以及 P4 的过曝、黑阴影和反射。最终候选构建须在同一配置下通过画质、帧率及稳定性验收。

| 验收项 | 通过条件 |
| --- | --- |
| 帧率 | 两轮固定路线的前台 3D 实显平均目标为 15–25 FPS，峰值达到 30 FPS。以有效 3D 段统计平均值，用一秒窗口统计峰值。单列各画质机位及固定室外段的平均、P50 和 P95，检查画质改动前后的帧时间。室外段从翻栏后恢复步行至首个抓捕动作，平均须 ≥10 FPS，P95 须 ≤150 ms。对齐显示帧与宿主提交，确认 DLSS 和 Streamline 标准呈现生效。正式采集期间切出前台的轮次需重测。 |
| 人物资源、纹理与清晰度 | 脸、眼睛、头发、衣物、监舍墙面照片、地砖、货架和路面采用同机位、同停留时间的连续帧对照。静止、转动及重新入镜时面部几何应完整，纹理应正确绑定，细节能恢复，无持续缺图、错贴图、低 mip 滞留或明显拖影。记录异常帧号、影响帧数及细节恢复所需时间。已有清晰画面用作本地回归参考。 |
| 光影 | 监舍、走廊、商店和室外阴影保留可辨认的材质细节。门口曝光能收敛，商店受光区域无持续高光溢出。眼部、玻璃和湿表面的反射随视角稳定更新。「去钓鱼」另用隔离存档复核水面反射及船尾水花。记录固定画面区域的暗部层次、高光饱和比例和曝光收敛时间。 |
| 路线与稳定性 | 每轮至少 10 分钟，人物近景、室内移动、门口过渡、室外步行、首个检查点均持续渲染 3D，至少四处通过连续帧对照。确认隔离存档新写入 SARC0015/v2 的数据、头部及 manifest，并以实显和宿主记录确认写入后至少 10 秒仍在前台渲染 3D。单独记录画面提示识别结果。期间无设备丢失、驱动重置、分配失败或意外退出。分别记录整卡显存、进程本地显存及其 DXGI 动态预算、系统内存余量。 |
| 启动 | 从启动到前台实显画面首次同时可辨认人物与 3D 场景，着色器和 PSO 工作缓存为空时 ≤180 秒，暖缓存 ≤120 秒。另记离线准备耗时、关键管线就绪和主要纹理可见的时间。 |

每处已知画质异常都在对应机位检查，按实际动作保留首次入镜、静止、转动和重新入镜的连续画面。缺少异常机位的样本时补采，再判定该项通过。

### 已有实机记录

2026-11-28 的 2 GiB 渲染目标预留试验已走到首个检查点并正常退出。室外样本为显示帧 19558 至 19941 前，41.25 秒内有 381 个前台 3D 帧，平均 9.24 FPS，P50 为 103.90 ms，P95 为 136.19 ms。同区间 383 次宿主提交对应 383 次 DLSS 求值计数增量。计数可跨提交边界，逐帧输出归属待核。室外 16 次整卡 GPU 利用率采样的中位数为 100%，全程整卡显存峰值为 7832 MiB（7.65 GiB）。

本机证据根目录为 `D:/GTAVI/Florida-render-validation/nvidia-dlss-10fps/evidence/route-quality-20261128`。2 GiB 试验为 `texture-reserve-20261128-132959-960`，3 GiB 对照为 `warm-baseline-20261128-131037-884`。用 `displayed-frames.csv`、`host-presents.csv` 和 `desktop/` 对齐实际显示帧、提交和画面。2 GiB 基线的 19335 帧和 20243 帧可用于核对门口泛白与人物暗部。逐 draw 试跑的商店泛白样本为 `draw-atomic-20261128-144535-889/store-light-before-input-16300.jpg`。

以 `85960b55` 为源码基线。减少逐 draw 原子操作的单项版和包含纹理复查、间接光适应的试验版已构建，实机收益按下列顺序验证。每次记录引擎哈希、实际配置、缓存来源及路线输入。

逐 draw 单项版已写入首个检查点的 SARC0015/v2 存档，写入后画面继续更新，进程正常退出（代码 0）。商店和门口仍可见泛白。室外计时期间记录到切出前台，帧率收益待在全程前台的同路线复测中确认。

逐 draw 单项版（引擎 SHA-256 前缀 CB450605）的第二次运行 `draw-atomic-foreground-20261128-151811-822` 写入 SARC0015/v2，写入后实显至少到第 28601 帧，随后正常退出（代码 0）。商店角色衣物和地砖持续过曝，门口泛白与室外衣物阴影过暗仍可见。

按第 22818 帧的室外操控提示到第 23225 帧的抓捕开始估算，该段 43.01 秒内实显 407 个 3D 帧，平均 9.46 FPS，P50 为 101.78 ms，P95 为 136.09 ms，期间记录到 407 次 DLSS 求值。第 23080 帧后切出前台，144 帧在后台显示。失焦前的 263 帧平均 9.79 FPS，P95 为 129.38 ms。这轮用于诊断，完整室外段需重新测量。画面边界见 `outdoor-contact.jpg` 和 `outdoor-finish-contact.jpg`，检查点证据见 `checkpoint-observed.json`。

纹理原位复查试跑为 `texture-recheck-20261128-154636-235`，引擎 SHA-256 前缀为 1E02B47，渲染目标预留设为 2 GiB，间接光适应使用默认值。日志确认 DLSS Quality 以 1280 × 720 输入、1920 × 1080 输出。商店衣物和地面仍过曝，室外阴影吞掉部分细节。商店段一次采样的进程本地显存为 6,938 MiB，同刻 DXGI 预算为 6,562 MiB。SARC0015/v2 写入后仍有实显画面保存，见第 26727 帧，随后正常退出（代码 0）。室外段失焦，本轮用于画质诊断。纹理复查收益待同机位对照。

同一引擎和种子的 3 GiB 纹理复查轮为 `texture-recheck-reserve3072-20261128-161845-219`。室外步行区间约为第 17310 帧至第 17719 帧前，45.16 秒内全部 409 帧均在前台实显，平均 9.06 FPS，P50 为 109.48 ms，P95 为 143.42 ms。边界由每两秒一张的画面估计，见 `outdoor-results.json`。提前从栏杆处的操控提示计时会纳入等待，所得 10.15 FPS 记录在同一文件中。全程整卡显存峰值为 7,580 MiB。写入 SARC0015/v2 后仍显示到第 21726 帧，进程以代码 0 正常退出。商店过曝仍出现，监舍墙面照片转视角后恢复部分细节。两轮的停留时间及失焦情况有差异，纹理变化尚不能归因于预留大小。

宿主副本批量刷新对照为 `refresh-ab-20261128-165831-163`，引擎 SHA-256 前缀为 75950295，采用 2 GiB 渲染目标预留，每 8 秒交替开关批量刷新。室外相邻且全程前台的第 150、151、152 阶段，宿主平均帧时间依次为 105.7、108.9、108.5 ms，开关状态依次为关、开、关。阶段对应的位置有差异，室外后半段失焦，本轮尚无稳定提速证据。整卡显存峰值为 7,830 MiB。新写入 SARC0015/v2 后仍有第 22114 帧前台画面，进程以代码 0 正常退出。见 `displayed-frames.csv`、`checkpoint-observed.json` 和 `test-stop.json`。

间接光单次反馈试跑为 `ambient-once-20261128-173432-703`，引擎 SHA-256 前缀为 75950295，渲染目标预留为 2 GiB，关闭批量刷新。约 90 秒时日志首次记录以 1280 × 720 输入和 1920 × 1080 输出执行 DLSS Quality。约 93 秒时采样到可辨认的序章 3D（第 2278 帧）。监舍墙面照片可见，商店柜台、衣物和地面仍过曝（第 17789、18341、18806 帧），人物暗部和眼部反光仍异常。室外输入延迟和基线有差异，这轮用于画质与功能诊断。

首个检查点 SARC0015/v2 于 09:55:07 UTC 写入，随后继续出帧并进入「去钓鱼」。第 24832 与 25977 帧可见水面反光和船尾水花，采集时窗口已失焦。进程以代码 0 正常退出。对照画面见运行目录内的 `review-quality.jpg`，存档与退出记录见 `checkpoint-observed.json` 和 `test-stop.json`。

时间适应轮 `ambient-settle-route-20261128-201806-920` 使用同一引擎和 2 GiB 预留，设置 `VICTORY_AMBIENT_SETTLE=250,3`。试跑从监舍经商店和室外写入 SARC0015/v2，随后采到「去钓鱼」。商店衣物过曝和门口泛白仍可见，分别见窗口回读第 42769、42976 帧和第 45260 帧。采集时窗口在后台。整卡显存峰值 7,852 MiB，采到可用物理内存最低 1 MiB、提交余量最低 262 MiB。渲染日志未记录设备移除或缓冲区分配失败。测试结束时 `CloseMainWindow` 关闭了窗口，进程继续运行。核对存档后终止了隔离进程。见该轮 `route-diagnostic-summary.json`、`checkpoint-observed.json` 和 `test-stop.json`。

RTX 5060 Laptop 的独立 D3D12 对照中，间接光汇聚的 8×2 线程组每次调度中位耗时约 0.50 ms，32×1 布局约 0.29 ms。三轮测试每轮每种布局各记录 21 次调度的 GPU 时间，使用相同的 720p 合成深度和光照输入。每次回读 172,800 个浮点值，32×1 的输出逐位一致。单次调度结果见 `ambient-gather-groups-20261128/gather-results-*.csv`。

32×1 候选轮 `ambient-gather-wave32-20261128-211902-983` 使用引擎 SHA-256 前缀 E0CF6E70 和 2 GiB 渲染目标预留。日志确认间接光通道执行及 DLSS Quality 720p 输入、1080p 输出。商店的 `candidate-store-control.png` 仍可见衣物与地面的高光溢出。SARC0015/v2 于 14:01:53 UTC 写入，随后两次回读均为 3D 画面，进程以代码 0 正常退出。见 `checkpoint-observed.json`、`test-stop.json`。本轮整卡显存采样峰值 7,581 MiB，可用物理内存最低 26 MiB，系统提交余量最低 3,244 MiB。结束前约 200 秒的窗口回读更新率为 5.37 次/秒，P95 为 300.43 ms，期间窗口一直失焦。室外验收需用带帧编号的同源构建重新测量。

#### PSO 与烘焙纹理复测

11 月 29 日两轮使用引擎 SHA-256 前缀 `2296CE1C`、标准呈现及同一缓存和序章种子。8 和 12 个工作线程首次记录 DLSS 超分分别是启动后 97.47 和 95.45 秒。头部混合形状 PSO 分别早于首绑约 83 和 87 秒。12 线程轮前台第 2441–3962 帧平均 14.20 FPS，P95 为 116.58 ms。第 2594、2607、2623 帧可辨认完整脸和头发。8 线程轮开场失焦，两轮系统内存起点也不同。本次数据不足以判断工作线程对帧率的影响。见 `pso-workers8-standard-20261129-095726-696`、`pso-workers12-standard-20261129-100137-438` 和 `dxgi-immediate-20261129/pso-workers12-opening-measurement.json`。

针对烘焙皮肤出现彩色碎块，移植上游 `3f6ba01` 的延迟上传复查。在提交时按宿主命令列表顺序记录 GPU 写入。较早列表写入过同一宿主纹理时，后续列表跳过旧的 CPU 上传。记录局部复制的列表仍可在复制前初始化未覆盖的像素。用 `VICTORY_PRELUDE_RECHECK=0` 与默认值对照餐厅和监舍，并核对实显帧时间及回读。[烘焙纹理修正](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/3f6ba0116fd1bce95f78e66b5ad00558768a0501)

11 月 29 日，旧引擎 `85573F89` 的隔离诊断轮在餐厅第 11123、11139 和 11191 帧复现了服务员脸部和颈部的彩色碎块，衣物和背景仍可辨认。该轮使用原生 DXGI、立即呈现和 `VICTORY_JOIN_PARTS=1`，于 10:24:00（北京时间）新写入 SARC0015/v2，之后继续实显，关闭窗口后因进程退出超时终止。见 `p2-join-parts1-native-immediate-retry-20261129-100724-212/p3-diner-color-speckle-contact.jpg` 与 `test-stop.json`。带复查开关的同源标准呈现引擎 `32857E0F` 已通过两项提交前上传测试，餐厅镜头的 A/B 以各轮实显证据为准。

标准呈现复查开启轮 `prelude-recheck-route-1-standard-20261129-105420-932` 至少拦截了 16 次较早 GPU 写入之后的延迟上传，并于 11:10:33（北京时间）新写入 SARC0015/v2。检查点之后至少继续前台出帧 17 秒。途中有失焦区间，关闭窗口后进程退出超时。拦截计数可验证路径触发，餐厅皮肤修复仍需核对同机位连续帧及关闭轮。

该轮翻栏后恢复步行至抓捕开始的前台区间为第 14793 帧至第 15203 帧前，长 53.60 秒。实显平均 7.61 FPS，P50 为 100.16 ms，P95 为 166.81 ms，最长帧间隔 2.87 秒。区间内的实显与宿主提交均通过前台校验。商店过曝和门口泛白仍可见。见该轮 `p2-prelude-outdoor-review.json`、`prelude1-fence-contact.jpg` 和 `prelude1-arrest-contact.jpg`。

对齐这个室外区间的提交和显存日志后，刷新耗时中位数为 30.50 ms/帧，约 10,712 次刷新检查中约 9,338 次无需复制。9 次纹理预算采样均显示停传，采样时剩余渲染目标预留均为 0。同期 DXGI 本地显存用量超预算 106–265 MiB。较低的固定预留优先观察开场与商店的纹理加载，室外掉帧还需测 CPU 刷新与显存压力。见该轮 `p2-prelude-outdoor-submit.json`。

同源引擎的开场短测在同一监舍窗前机位采到两段有效前台画面。复查开启的第 3101 帧至第 3524 帧前为 14.79 FPS、P95 100.01 ms。关闭的第 4018 帧至第 4448 帧前为 18.06 FPS、P95 66.97 ms。测量时系统可用物理内存中位数分别为 813 和 3211 MiB，整段还存在启动负荷和播放时序差异，因此需要反序复测。两轮均未走到已知彩块镜头，关闭窗口后均因退出超时终止。完整路线对照开启纹理日志，记录因早先 GPU 写入而跳过的上传。见 `dxgi-immediate-20261129/prelude-recheck-opening-metrics.json`。

#### VIctory-NVIDIA 性能与画质对照

2026 年 11 月 29 日复查时，上游最新发布为 `v2026.11.28.03`，主要更新键鼠。远端 `main` 已到 `e1f2eb6`。该提交相对 `568c5e5d` 只改 README，代码仍包含此前的管线调度、纹理刷新和 Wave64 修正。发布版中的按需准备帧生成与立即呈现来自 `v2026.11.27.10`。后续发布增加了 Series S 540p DLSS Performance，默认启用纹理槽回收、分配器收缩和小缓冲区显存合用。本机固定 720p DLSS Quality 复测。[最新发布](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.28.03) · [发布版与 main 的差异](https://github.com/trustno1-coder/VIctory-NVIDIA/compare/v2026.11.28.03...e1f2eb60492d94dd0230606b453ba82b34e1b98d) · [Series S 画质与内存改动](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.28.01)

上游 README 的 RTX 5070 12 GB 在序章室内用 Series X、1440p DLSS Quality 渲染约 26–30 FPS，Streamline 另有 2× 至 6× 帧生成计数。#885 的 RTX 5090D v2 用户报告开启 DLSS 和 2× MFG 后为 20–60 FPS，未提供固定路线或原始渲染计数。#1806 的 RTX 5070 Ti 在 Series X、1440p DLSS Quality、关闭帧生成时，约 85 分钟的宿主帧率日志中位数为 20.4 FPS。本机按关闭帧生成的前台 3D 实显统计验收。[上游 README](https://github.com/trustno1-coder/VIctory-NVIDIA#where-it-stands) · [2× MFG 报告](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/885) · [RTX 5070 Ti 长测](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/1806)

未合入的 PR #1313 在 RTX 4070 Ti 12 GB 上使用 Series S、1440p 输出及 DLSS Performance，报告游戏基础渲染中位数由 29–32.5 升至 34–38.6 FPS，2× 帧生成后显示 68–72 FPS。该组改动同时涉及 CPU 刷新、写监视、预热和水体体积光，逐项贡献待核对。WTF 已接入其中一项写监视候选。用 `VICTORY_ASK_AHEAD_FAST=1` 时，若提交已有写监视查询结果，批次会在扫描和排序前返回，后续刷新仍按原有规则查找写入记录。使用现有查询记录与锁，回归测试覆盖查询仍在本次提交内有效、未覆盖范围仍能查到写入、提交结束后批次能重新查询。用同构建对照开关，记录提交耗时、P95 与连续帧。该 PR 的两个水体着色器已报告通过 DXIL 验证和 PSO 创建，须在「去钓鱼」确认实际调度、输出和 GPU 代价。上游 `main` 已包含其中的 VolumePortals 程序，并提供实验开关。[PR #1313 的配置与数据](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/1313) · [上游水体开关](https://github.com/trustno1-coder/VIctory-NVIDIA/blob/568c5e5d2b19f97a9e5562c0e6923581eb6fa360/README.md)

上游另有 RTX 5090 D 的固定室外 A/B 报告。预转译 25,758 个着色器，并用 `warm --used` 预建 4,010 个已用管线后，三轮过滤样本的基础渲染平均分别为 20.15、21.78、22.07 FPS，4× 帧生成的暖段输出另记为 72.3、80.4、86.7 FPS。其中一组调整了描述符视图表的锁和查找，另一组同时关闭常驻显卡保频任务并将分配器统计限制在诊断构建。WTF 的隔离基线仍启用 `VICTORY_CARD_AWAKE=1`，可在显存对照之后独立测试关闭保频，记录 GPU 时钟、提交等待及帧时间。预编译复测用同源的已用管线清单，记录待建数和帧时间尖峰。[上游固定室外报告](https://github.com/trustno1-coder/VIctory-NVIDIA/blob/568c5e5d2b19f97a9e5562c0e6923581eb6fa360/docs/findings.md#what-moved-the-outdoor-frame-666-and-548--542)

上游 #1032 的 RTX 4060 8 GB 长约 8.3 分钟样本使用 Series S、720p → 1080p DLSS Quality、`VICTORY_LEVELS_ON_DEMAND=0`、1,280 MiB 渲染目标预留及 85% 纹理预算，报告中位数 15.6 FPS、最大值 28.9 FPS。本机已使用 `VICTORY_LEVELS_ON_DEMAND=0`。先单独对照 2,048 与 1,280 MiB 的预留，再在同一预留下对照默认与 85% 纹理预算。记录 DXGI 超预算时间、占位纹理、重新入镜后的细节恢复和实显 P95。上游同帖的 540p 数据只用于了解该分辨率下的显存行为。[RTX 4060 8 GB 测试](https://github.com/trustno1-coder/VIctory-NVIDIA/issues/1032)

上游 `9bba2a2` 为 79 个原先转译失败的 Wave64 程序中的 77 个生成了 Wave32 可用的候选，涉及间接光探针、阴影分类和反射。同一路线暖缓存、关闭光追时报告约 29 → 23 FPS，间接光和阴影恢复。后续 `d148613` 将会导致车漆、地面及玻璃串色的部分反射程序排除。P4 按间接光、阴影和反射分别测实际 dispatch、画面及 GPU 帧时间。[Wave64 回退](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/9bba2a2) · [反射排除项](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/d148613)

`b02c8334` 修正创建 UAV 时的 mip 总字节数估算，WTF 快照没有对应的按估算大小提前分配路径。`aec5c860` 清理按描述符挑选纹理的整图指纹，日常配置关闭该队列的宿主纹理路径。`5d25d671` 针对上游数 GB 的宿主管线库保存阻塞，WTF 该诊断轮的整库保存约为 28 MB。现阶段先量化刷新、上传和回填在室外的开销。`0338ec6c` 默认关闭估算反射，可用 `VICTORY_AMBIENT_SPECULAR=0` 单独对照商店、车身和水面。[mip 大小](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/b02c8334) · [纹理队列](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/aec5c860) · [PSO 保存](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/5d25d671) · [估算反射](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/0338ec6c)

已接入上游 `7ab985d0` 的刷新任务调度。较重的纹理任务仍逐项领取，短任务可成组领取。旧的 `VICTORY_REFRESH_BATCH` 只覆盖大型轻量刷新分支，本次也覆盖了纹理与缓冲区的混合刷新。上轮室外每帧约 9,741 次刷新检查，约 8,493 次无需复制。先对照 `VICTORY_WIDE_CHUNK=1` 和 `16`，比较提交阶段刷新耗时、队列空闲和实显 P95。默认值仍为 `1`。[刷新调度提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/7ab985d0470082ed8ed00df80ff0c355ec6f511c)

11 月 29 日 `p2-wide16-native-immediate-route1-20261129-103622-857` 诊断轮采用原生 DXGI、立即呈现和 `VICTORY_WIDE_CHUNK=16`。室外第 12179 至 12587 帧前的画面样本为 5.80 FPS，P95 492.19 ms。窗口在这段内保持前台，整卡利用率采样中位数为 99%。54 个日志窗口中，刷新时间中位数为 35.85 ms/帧，内存保护锁等待在各线程合计为 84.60 ms/帧。各线程等待有重叠。该轮于 10:53:07（北京时间）新写入 SARC0015/v2，随后有至少 15 秒前台出帧。关闭窗口后进程退出超时。引擎与呈现方式和既有基线有差异，需同构建同呈现比较分组大小。见 `wide16-outdoor-window.json`、`wide16-outdoor-submission.json` 和 `test-stop.json`。

已接入 `3055afd` 的按范围查询写监视候选。查询锁定覆盖的页，直到写入记录更新。范围相交的查询继续串行。WTF 用 `VICTORY_ASK_HOLD_PAGES=1` 单独启用，便于同构建对照。开关两侧的 22 项查询相关测试均通过。串行库测试在 `VICTORY_INDIRECT_REST=1` 下两侧各通过 474 项（35 项跳过）。室外复测分别记录查询页范围锁、内存保护锁和提交线程等待，并核对纹理重新入镜、掉帧与 GPU 队列空档。[写监视页范围提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/3055afd)

带实显采集的隔离引擎 SHA-256 前缀为 `33314F1F`，按页锁定关闭和开启共用该构建。运行序列由 `dxgi-immediate-20261129/Measure-AskHoldPagesRoute.ps1` 在纹理复查对照结束后执行，两轮使用标准呈现、同一缓存种子以及 2,048 MiB 渲染目标预留。

按页锁定关闭轮启动时与一轮刷新分组测试短暂重叠，另有后台编译与部分区间重叠。核对进程时间后再选有效区间，完整同路线对照需独占 GPU 并避开编译。2,048 与 1,280 MiB 的显存预留对照由隔离脚本 `dxgi-immediate-20261129/Measure-TargetReserveRoute.ps1` 排在按页锁定对照之后。两轮共用引擎和缓存来源，关闭按页锁定，单独改动渲染目标预留。

11 月 29 日，取两轮监舍输入后 2–18 秒内的前台样本。2,048 MiB 轮为 19.41 FPS、P95 66.83 ms，第 3460 帧至第 3770 帧前。1,280 MiB 轮为 10.93 FPS、P95 149.32 ms，第 2953 帧至第 3127 帧前。两轮均确认 DLSS Quality 输入 1280 × 720、输出 1920 × 1080，关闭帧生成。此段 1,280 MiB 轮的 DXGI 本地预算约 5,800 MiB，2,048 MiB 轮约 6,600 MiB。系统可用物理内存中位数相差约 839 MiB，另一个日常游戏实例与后半轮重叠。两轮均有新纹理等待，1,280 MiB 轮在渲染目标预留已降为 0 时仍停传。这组样本用于定位内存压力，不能估计单改预留的帧率或画质收益。默认值先保持 2,048 MiB，等单实例复测。帧号、原始预算日志和截图索引见验证目录的 `dxgi-immediate-20261129/target-reserve-cell-windows.json`，对应对照图为 `target-reserve-cell-windows.jpg`。

关闭按页锁定的诊断轮在翻栏后第 11438 帧至第 11701 帧前保持前台。27.02 秒内有 259 个符合条件的 3D 实显帧，平均 9.59 FPS，P50 为 99.78 ms，P95 为 167.03 ms。路线边界来自约每秒一张的截帧。本段通过前台、帧编号、DLSS 与关闭帧生成校验，开关收益尚待完整对照。见 `ask-hold-pages-0-standard-20261129-112807-257/p2-page-lock-off-outdoor-review.json`。

已接入 `05a269d8` 的动态渲染目标预留，使用 `VICTORY_CARD_ROOM_FOR_TARGETS_PEAK=1` 单独启用。预留按本轮渲染目标峰值的 1.5 倍计算，受现有预留上限约束，已分配部分从预留中扣除。上游 8 GB RTX 4060 Laptop 在 Series S 上曾因固定预留而停传皮肤纹理。用本机 2 GiB 配置单项对照，记录上传队列因预算暂停的次数、纹理重新入镜后恢复细节的时间、本地显存预算与 P95。[动态预留提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/05a269d8)

本机标准呈现轮 `candidate-proxy-standard-20261129-025103-610` 的 57 次纹理队列预算采样中，12 次报告等待新纹理，其中 11 次仍有渲染目标预留。首次等待时预留为 1,034 MiB，队列计入 5,822 MiB，阈值为 5,758 MiB。动态预留复测需同时记录恢复上传和显存超预算情况，并用画面确认恢复的纹理是否对应人物或货架细节。见该轮 `renderer.log` 第 9674 行起。

上游 `a162ae7` 减少大量 PSO 待建或系统内存承压时的管线库写入。本机标准呈现轮访谈区间仍有待建管线，但该段的周期保存记录均为 `bytes=0`，未重写宿主管线库。后续才发生约 26 MB 的完整写入。优先在冷缓存和长时间运行中把完整写入与帧时间尖峰对齐，评估是否需要移植节流。[管线库提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/a162ae7f9facefa6b23ed897da12a96b4dac9c40)

上游 `066f779` 在 RTX 5080、9800X3D、Series X、1440p DLSS Quality 上，以 12 个 PSO 工作线程和取消慢队列并发上限将开场从 18.5 FPS 提升到 26–27 FPS。该环境中约 1,360 条使用静态采样器的管线每次启动都要重建。WTF 的标准呈现对照从启动器启动到一批 2,730 条管线全部就绪约 187 秒，其中 1,281 条从应用管线库加载。用相同引擎、同一暖缓存源的独立副本和同一序章种子复测。候选设 `VICTORY_PIPELINE_WORKERS=12`、`VICTORY_PIPELINE_LOWEST=0` 和 `VICTORY_PIPELINE_SLOW=0`，两轮都保留 500 ms 逐帧等待预算。WTF 将 `LOWEST=0` 映射为低于正常优先级。分别比较首批管线就绪时间、手机和监舍近景的跳过 draw 与缺脸、匹配镜头的前台实显 P95、系统内存余量。室外稳态收益用固定路线另验。[PSO 工作线程提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/066f779)

新一批 `main` 的提交线程候选包括 `225cba4` 的脏区合并和二分跳过，以及 `041d0ee` 的上传复制并行。先测现有的短刷新分组，随后以实际室外段补测这两项。记录刷新与复制字节数、CPU 提交和 GPU 队列空档，并对照实显 P95。固定 720p → 1080p DLSS Quality 和关闭帧生成。上游 `5a9a51f` 报告 RTX 3060 监舍从 17.6 到 20.5 FPS，试验使用游戏 TAA 替换原生 FSR4，可另作超分路径对照。[脏区合并](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/225cba4) · [上传复制](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/041d0ee) · [游戏 TAA](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/5a9a51f)

`225cba4` 的候选适配使用 `VICTORY_CARD_RANGE_BATCH=1`。同一已写区间的页级脏区一次登记，GPU 回填先合并需保留的范围，再按每个片段二分查找。保留现有工作线程和锁，默认关闭。隔离诊断构建 `5A5749F0` 通过 36 项影子副本测试（1 项跳过），包括回填范围等价检查。室外的前台实显和回填耗时仍需对照。见 `dxgi-immediate-20261129/card-range-batch-tests.log`。

11 月 29 日的脏区合并候选轮 `p2-card-range-batch-candidate-20261129-142334-483` 使用 720p → 1080p DLSS Quality，关闭帧生成。翻栏后恢复步行至首个抓捕动作的前台样本为第 17990 帧至第 18366 帧前，47.62 秒内有 372 个符合条件的实显帧，平均 **7.81 FPS**，P50 为 100.52 ms，P95 为 **250.00 ms**。该段未达到 10 FPS 和 P95 ≤150 ms 的室外门槛。最长实显间隔为 666.76 ms，对应宿主 Present 开始间隔为 675.03 ms，两次相关 Present 调用最长 0.93 ms。该段 44 组渲染器汇总的提交耗时中位数为 106.4 ms，刷新耗时中位数为 38.05 ms。汇总采样可用于选择下一步测量点，单个慢帧仍需对齐更细的提交阶段。见 `outdoor-route-diagnostic.json`、`outdoor-gap-alignment.json` 和 `outdoor-submit-diagnostic.json`。

该候选和 `p2-card-range-batch-baseline-20261129-135736-561` 均新写入 `SARC0015/v2`，两轮的 `checkpoint-display.json` 均显示写入后的前台实显覆盖不足 10 秒。随后两个开关对照 `p2-card-range-ab-0-20261129-144656-556`、`p2-card-range-ab-1-20261129-144801-606` 因无法保持前台而中止，见各自的 `test-stop.json`。

补跑使用同一引擎 `5A5749F0`、同一缓存和隔离存档种子、Streamline 标准呈现以及同一路线输入。有效室外段内没有失焦或并行编译。关闭脏区合并的 `p2-card-range-control-20261129-181831-531` 在第 16344 帧至第 16706 帧前实显 **10.18 FPS，P95 133.28 ms**，达到室外门槛。开启的 `p2-card-range-focus-1-20261129-175519-635` 在第 13280 帧至第 13646 帧前实显 **9.28 FPS，P95 149.67 ms**。两轮均新写入 `SARC0015/v2`，并验证写入后连续 10 秒前台实显 3D，之后正常关窗超时，由脚本终止隔离进程。两轮其它片段有失焦，整条路线仍需验收。正式候选保持脏区合并关闭。见各轮的 `outdoor-route-review.json`、`checkpoint-display.json` 和 `test-stop.json`。

另一次关闭脏区合并的复跑 `p2-card-range-accept-20261129-183827-141` 使用相同的引擎、缓存、隔离存档和设置。第 15175 帧至第 15564 帧前共 389 个有效实显帧，平均 **8.16 FPS**，P50 为 116.81 ms，P95 为 **150.31 ms**。该段未失焦，也未观察到并行编译。其它片段发生失焦、进入暂停菜单，且有并行编译。该轮新写入 `SARC0015/v2`，写入后连续 10 秒实显前台 3D，正常关窗超时后由脚本终止。室外诊断汇总中，提交耗时中位数从上一次的 94.2 ms 升至 121.2 ms，提交锁等待从 33.3 ms 升至 48.2 ms，待建管线中位数均为 0。室外 10 FPS 仍需复现。见该轮 `outdoor-route-review.json`、`outdoor-submit-review.json` 和 `checkpoint-display.json`。

同一室外区间内，45 条独立上传汇总记录显示，从 CPU 副本整理上传数据的耗时中位数为 1.95 ms/帧，最大值 3.13 ms/帧。跳过管线的原因日志中，BVH 关闭后被跳过的结构构建和命中着色占主要部分，等待编译仅出现一次，为该窗口的 0.6 次/帧。因此该暖段优先复测资源刷新和 CPU 提交。开场缺脸继续按首次调度、资源输出与预编译对照排查。

已移植 `0174844` 的影子副本锁合并。页级复制记录和最新、最长的整段复制记录现由同一把锁保护，减少刷新检查及复制时的加锁次数。诊断配置下影子副本测试通过 36 项（1 项跳过），`VICTORY_LIGHT_REFRESH=0/1` 各通过四项刷新与 GPU 回填测试。现有基线 `260B0C77` 与候选 `1B7262E0` 的诊断源码快照逐文件核对后，仅 `shadow.rs` 不同。候选和构建、测试记录在验证根目录下的 `p2-shadow-copy-lock-validation`、`shadow-copy-lock-tests.log` 和 `shadow-copy-lock-host-tests.log`。室外开关统一关闭脏区合并和无深度反射估算，固定缓存种子、路线和标准呈现，比较刷新耗时、前台实显平均值与 P95，并核对重入镜后的纹理细节。[上游锁合并提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/0174844ad90608b4664fe63b17ccfc49ebf2e89b)

12 次合成刷新测试中，基线与锁合并候选各运行 6 次。各次平均刷新耗时的组内中位数分别为 18.17 ms 和 18.45 ms，尚未观察到稳定收益。实机室外段仍需同路线对照。原始数据见 `p2-shadow-copy-lock-validation/refresh-bench.json`。

已接入上游 `a296b05` 的页比较优化。影子缓冲区刷新复用已有的 `word_runs`，对满足条件的页使用 AVX2，其他页使用原标量比较。11 月 29 日 `WIDE_CHUNK=16` 诊断轮的多处样本中该路径每帧比较量显示为 0.0 MB，上传准备约 2 ms/帧。帧率影响以比较量明显的匹配场景为准，同时核对比较字节数和变更范围。[AVX2 页比较](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/a296b05)

已按上游 `3a9f195` 将头部混合形状计算管线 `61e54e90adccaf6a` 加入首场景提前准备名单。仅预转译轮的第 2308 帧先绑定，约 51 ms 后日志记录宿主管线创建。同轮后续手机和监舍近景出现缺脸。预编译轮中，该管线的宿主创建早于首绑约 79 秒，同类近景可见完整面部。还需核对首次 dispatch 是否执行，以及深度和 G-buffer 何时恢复。上游 `9eb44fa` 的局部 LDS 边界例外依赖另一套边界检查实现，留待单独排查。[头部混合形状管线](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/3a9f195) · [上游 LDS 修正](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/9eb44fa)

在 `5A5749F0` 候选的 `renderer.log` 中，`61e54e90adccaf6a` 和三角裁剪堆重定位程序 `02384a60fda6f2d0` 的宿主 PSO 分别早于第 2223 帧首次绑定约 76 秒和 65 秒。早期 Series S 配对 Wave64 构建记录到后者的 `Dispatch(1,1,1)`。仅预转译与预编译两轮使用的缓存和内存条件有差异，面部完整度的变化仍待受控复测。诊断构建和机位见 `p3-exact-pso-probe-20261129/README.md`，旧调度记录见 `p34-stage-capture-20261128/p3-startup-evidence.md`。

11 月 29 日，NVIDIA 诊断构建 `2BE9C601` 的仅预转译轮在第 2165 帧首次绑定 `02384a60fda6f2d0`，第 2166 帧建好 PSO `6421f9e6118e7d0c7fcd71894afc9469`。第 2230、2238、2245、2959 帧的逐 draw 记录各有一次该程序的宿主 `Dispatch(1,1,1)`。第 2959 帧失焦时仍取得监舍窗边的深度、六个 G-buffer、DLSS 输入输出和调色前回读。马尾、衣物轮廓及疑似缺失的面部区域在超分输入和深度中均可见，画面缺口早于超分。转身连续画面和同机位正常样本仍待补。早期第 2238、2245 帧的 DLSS 输入输出均为全黑，无法用于手机近景比对。仍需回读重定位程序的 GPU 写入，确认它与面部缺失的关系。运行记录见 `p3-exact-translated-20261129-161623-532`，同帧证据见 `p3-exact-pso-probe-20261129/stages-translated-20261129-161623-199`。

同一引擎、设置和隔离序章存档的前台监舍对照，使用相同的右转输入 `L 1.15 0.30`。仅预转译轮第 4881、5066、5071 帧可见头部和颈部缺口。第 4881 帧的深度、G-buffer 与 720p DLSS 输入已出现该缺口。预编译轮 `p3-exact-pso-20261129-163755-941` 第 4040、4072、4092 帧可见完整后脑、颈部和马尾，第 4072 帧的深度与 G-buffer 也保留头部轮廓。两轮各三帧通过宿主提交与实显前台核对。转角进度、物理内存余量和 PSO 就绪时序有差异，其余阶段回读只有部分帧齐全。

在这两轮中，头部混合形状管线 `61e54e90adccaf6a` 的宿主创建日志，分别晚于首绑 0.91 秒和早于首绑 71.69 秒。三角裁剪堆重定位程序 `02384a60fda6f2d0` 在仅预转译轮第 4881 帧和预编译轮第 4040 帧均记录了宿主调度。预编译轮开场采样仍见眼部异常高光，留给 P4 同镜头回读。

单管线对照使用同一诊断引擎 `01E28337`、仅预转译缓存种子、隔离存档和画面设置，仅切换 `VICTORY_P3_HEAD_EARLY`。开启轮第 10 帧建好宿主 PSO `06010c0e50e811f1243b6e6c85ee8ebe`，第 2261 帧记录首次直接调度。关闭轮第 2313 帧首次直接调度因宿主 PSO 未就绪被跳过，第 2314 帧创建完成，第 2343 帧首次记录直接调度。对齐宿主提交与前台实显后，监舍静止、右转中和右转后，开启轮第 4031、4101、4121 帧的头部完整，关闭轮第 6165、6234、6255 帧均出现头部或颈部缺失。两轮的内存起点和镜头进度有差异，日志只验证了宿主命令记录。两轮均在采样结束后主动请求关窗，超时后终止隔离实例。运行目录分别为 `p3-head-early-1-20261129-173849-434` 和 `p3-head-early-0-20261129-174548-195`。正式候选保留提前准备，需用无回读构建复测实显与帧率。

#### Streamline 交换链对照

VIctory-NVIDIA 在 `v2026.11.27.10` 将帧生成预备改为按需开启。WTF 的两个日常入口原已跳过帧生成预备，并通过单独的 Streamline 交换链代理触发 DLSS 逐帧清理。本轮把按需行为移植到独立的 `victory play` 和 `play-foxhound.ps1`。需要在 F1 中立即启用帧生成时，可用 `--framegen-ready` 或 `-FrameGenReady`。`PlayWithSave.ps1` 和 `Play-SeriesS-DLSS.ps1` 可用 `-NativeSwapChain` 单独测试关闭交换链代理。[上游发布记录](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.27.10) · [提交 b4e1b08](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/b4e1b082457428c9c3df0ae698a2180f85095a9d)

11 月 29 日用引擎 SHA-256 前缀 9AC4E3CE、同一隔离检查点与缓存来源，先测试原生 DXGI，再测试 Streamline 代理。两轮均以前台实显帧统计，日志确认 DLSS Quality 的实际输入为 1280 × 720、输出为 1920 × 1080，帧生成关闭。

| 实显区间 | Streamline 代理 | 原生 DXGI |
| --- | ---: | ---: |
| 最接近的访谈镜头，约 20 秒 | 21.54 FPS | 29.35 FPS |
| 同段 P50 / P95 | 42.80 / 73.02 ms | 32.82 / 41.55 ms |
| 同段一秒峰值 | 27 FPS | 31 FPS |
| 「去钓鱼」乘船片段，近似机位 | 15.47 FPS | 19.21 FPS |

访谈段边界为代理第 3318 至 3752 帧前、原生第 3665 至 4259 帧前。该段整卡显存中位数约为 7135 / 7143 MiB，进程工作集中位数约为 14.32 / 8.03 GiB。系统内存起点与两轮工作集有差异，收益需反序复测。本次从现成检查点加载，完整序章路线和首次写档仍待验收。证据见 `streamline-checkpoint-ab-20261129.json`、`streamline-pair-2880.jpg` 及对应的 `streamline-proxy-checkpoint-20261129-003330-519`、`streamline-native-checkpoint-20261129-002912-436` 运行目录。

原生 DXGI 轮启动后约 93 秒出现 Streamline 的 `presentCommon() was not observed` 日志，表示其按帧清理回调未运行。日常入口默认使用代理。另一次从序章开跑的原生 DXGI 诊断轮写入 `SARC0015/v2` 后继续出帧。该轮路线汇总为 16.42 FPS，一秒峰值 30 FPS，因途中失焦未通过正式采集检查。有效的前台室外步行区间（第 20892 帧至第 21294 帧前）为 9.51 FPS，P95 为 142.59 ms。见 `p2-native-present-route1-20261129-010601-016/route-results.json` 和 `outdoor-route-review.json`。

随后的原生 DXGI 加立即呈现轮使用引擎 SHA-256 前缀 `85573F89`。约 17 分 31 秒的全前台路线按 3D 帧计为 15.54 FPS，一秒峰值 32 FPS，P50 / P95 为 58.22 / 107.43 ms。只计同一提交间隔内既有 draw 增量又有 DLSS 求值增量的显示帧时为 14.71 FPS。新写入 `SARC0015/v2` 后 10 秒继续实显，平均 28.8 FPS。固定室外步行段（第 17107 帧至第 17534 帧前）为 9.43 FPS，P95 为 140.69 ms。此轮同样出现 Streamline 逐帧回调缺失，仍保留交换链代理作为日常入口。见 `p2-native-immediate-route1-20261129-021533-429/route-results.json`、`outdoor-route-review.json` 和 `outdoor-renderer-metrics.json`。

上游 `8fc2254` 的 DXGI 立即呈现已作为 `-ImmediatePresent` 接入。前台对照两轮都保留 Streamline 代理、相同隔离存档和缓存来源，以及 720p → 1080p DLSS Quality，关闭帧生成。引擎 SHA-256 前缀为 85573F89。立即呈现轮确认 `allow_tearing=true`。警局近似镜头的两段实显为标准呈现 3.59 FPS、立即呈现 17.97 FPS，`Present` 调用耗时中位数分别为 1.06 和 0.82 ms。标准轮同期仍有约 770–790 条管线在创建，立即轮为 0，两轮启动时可用物理内存还相差约 4.8 GiB。先统一管线就绪状态和启动内存，再交换顺序复测呈现收益。「去钓鱼」标准轮有 32.79 秒有效前台区间，平均 18.51 FPS，P95 为 73.86 ms，立即轮对应区间失焦。两轮均在关闭窗口超时后终止隔离进程。见 `dxgi-immediate-20261129/station-and-fishing.json` 和 `station-renderer.json`。[提交 8fc2254](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/8fc22547c81a0ae6e2e9d0669f776854016fb8a1)

同一诊断引擎 5C541513 的代理对照从相同隔离存档加载了同一份 25,594,212 字节的宿主管线库，先跑立即呈现，再补跑标准呈现。访谈匹配镜头中，立即呈现平均 26.43 FPS，P95 为 53.12 ms，标准呈现平均 23.54 FPS，P95 为 67.77 ms。宿主 Present 中位数分别为 0.75 和 0.78 ms。两轮启动可用物理内存约为 15.66 和 12.38 GiB，访谈期间分别有 334 至 94 条和 97 至 3 条管线待建。短暂的上船过渡中，立即呈现为 6.97 FPS、P95 481.43 ms，标准呈现为 12.78 FPS、P95 120.01 ms。该区间也看到服装材质不同，后续需确认纹理与管线就绪。上述区间均通过前台实显校验，立即轮的后续乘船片段因失焦排除。继续保留立即呈现开关，默认使用标准呈现。采样边界、内存及帧时间见 dxgi-immediate-20261129/candidate-proxy-interview-ab.json 和 candidate-proxy-fishing-ab.json。

同一上游提交也修复了 `VICTORY_LOOPS_WAVE` 导致的水下计算着色器转译失败。WTF 的两轮对照均已转译 `926c46bab3b86bd6`、创建宿主 PSO 并首次绑定，分别在第 4430 和 4748 帧。水面反射仍需在固定机位核对实际调度和输出。

上游 PR #124 添加了无有效深度时的反射估算。WTF 标准呈现轮的 `06bb6e728c7c99bf` 输出 640 × 360 反射图时，深度槽只有 1 × 1 占位纹理，约 119 秒后才首次记录到有深度的估算。可在相同画面配置下单独对照缺深度时的眼部、皮肤与玻璃反光，统计触发帧、暗部和实显 P95。船尾高光已在第 7703 帧的 DLSS 输入出现，仍需追到超分前的具体通道。[上游 PR #124](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/124)

已适配 PR #124 的 `88e34a4`。当 `CS_RayMiss` 的有效深度缺失且反射目标可用时，`VICTORY_AMBIENT_SPECULAR_BOUND=1` 可用独立根签名运行反射估算，开关默认关闭。FXC 编译、7 项 `ambient::tests` 和发行诊断构建均通过。诊断引擎 `260B0C77` 位于 `p4-reflection-bound-validation/runtime/native/kelvaroq-engine.exe`，该目录保留编译、测试和 SHA-256 记录。

本机 RTX 5060 Laptop 的无窗口 D3D12 对照直接编译了上述诊断引擎所用源码中的 `bound_light`，确认 `R11G11B10_FLOAT` 支持 UAV 读取和写入，并创建了根签名及 PSO。只用房间均值和混合局部光照两种合成输入各回读 640 × 360。独立运行四次，每轮每种输入的 230,400 个像素均在目标格式的一个量化步长内符合 CPU 期望值。见 `p4-reflection-bound-validation/bound-headless.cpp`、`bound-headless.log` 和 `bound-headless-repeat.log`。

11 月 29 日完成两轮序章前台对照。两轮使用相同的诊断引擎、隔离存档和缓存种子，实际为 720p → 1080p DLSS Quality、Streamline 标准呈现，帧生成和 BVH 均关闭。配置中只有 `VICTORY_AMBIENT_SPECULAR_BOUND` 改变。各轮 12 个反射汇总窗口内，关闭轮记录到 0 次无深度估算，开启轮累计 774 次。这是宿主记录的 dispatch 计数。

关闭轮第 2330、2334、2338 帧可见亮眼球，脸部表面难以辨认。开启轮同一段餐厅镜头第 2488 帧可辨认脸部、头发及衣领。手机片段以 2320 至 2330 帧前、2480 至 2488 帧前为边界，两段约 4.6–4.7 秒，前台实显为 1.94 和 1.48 FPS，P95 为 1,217 和 567 ms，分别只有 9 和 7 个有效 3D 帧。正式性能门槛仍待整段测试。两轮系统可用物理内存低点分别为 495 和 45 MiB，开启轮进入 3D 前的宿主管线创建及加载计数更高。两轮均出现失焦并在正常关窗超时后终止隔离进程。记录的时段内未匹配到设备移除或分配失败。保留开关默认关闭，先统一实际 PSO 就绪状态，交换顺序复测手机与人脸，再用同帧深度及 G-buffer 区分面部绘制缺失与照明异常。商店、门口和水面仍需同分辨率超分对照。

原始记录为 `p4-reflection-bound-0-standard-20261129-154741-742` 和 `p4-reflection-bound-1-standard-20261129-155437-036`，前台区间指标见 `p4-reflection-bound-validation/opening-display-matched.json`。

后续复跑使用同一 `260B0C77` 引擎和相同隔离存档、缓存及设置，依次关闭与开启无深度反射估算。各轮 13 个日志汇总窗口分别记录 0 和 2,463 次无深度估算调度。手机与正脸样本均通过前台及宿主帧对齐，画面均可辨认手机、面部和衣领。手机匹配片段约 2 秒，关闭轮 44 帧，实显 **21.12 FPS、P95 66.54 ms**，开启轮 38 帧，实显 **18.69 FPS、P95 116.10 ms**。正脸片段约 1 秒，分别为 12.80 与 13.12 FPS。开启轮开场曾失焦；短样本中的 PSO 就绪与内存压力未做逐帧控制。保留无深度反射估算默认关闭。运行目录为 `p4-reflection-bound-0-standard-20261129-183432-232` 和 `p4-reflection-bound-1-standard-20261129-185548-685`，指标见 `p4-reflection-bound-validation/opening-display-rerun.json`。

上游 `5986a64` 记录了 RTX 5080 同时关闭 `THIN` 和 `JOIN_PARTS` 后，人物头部恢复、帧率从约 14 提升到 21–28 FPS。WTF 的启动配置仍使用 `THIN=1` 和 `JOIN_PARTS=8`。本机先把 `JOIN_PARTS` 降为 `1`，再单独关闭 `THIN` 并显式保留 `ASYNC_SUBMIT=1`，用同一隔离存档、镜头、缓存来源及实际渲染尺寸复测。对齐深度和 G-buffer 中的面部轮廓、首次 PSO 就绪、描述符用量和前台实显帧时间。[提交 5986a64](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/5986a64dd766702cc3dea146ad29bf5e4331c196)

已移植 `1d3b414` 的描述符回收修复。按列表拆分等待的提交路径现在会在同步执行返回后归还已完成部分的动态描述符槽。定向验证使用 `THIN=0`、`ASYNC_SUBMIT=0`、`QUEUE_WAIT=1`、`SPLIT_WAITS=1`、`CUT_WAITS=0`（均为 `VICTORY_` 开头的环境变量），用诊断记录核对存在先执行的列表，再比较动态描述符用量。该配置单独验证同步路径，性能比较仍使用日常异步路径。[提交 1d3b414](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/1d3b4143abea2a3835cb55b4b657d1f0f5e8da9b)

已移植 `74d6f240` 的纹理别名生命周期修复。宿主准备别名复制时，会在资源表锁内持有源纹理引用，直到复制命令录制完毕。原有命令列表继续持有宿主资源供 GPU 执行。该路径也用于部分光照贴图。纹理引用生命周期测试和六项启动参数测试通过，合并候选的发行构建留在隔离目录。实际缺纹理和黑阴影需按相同镜头复测。[提交 74d6f240](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/74d6f2408bd9f0a6b99fb72b6583623f95e7e5d9)

另已移植 `d8b258a`。对于按需 mip 纹理，调整 SRV 起始级别后保留以资源 mip 0 为原点的 `ResourceMinLODClamp`。2D 和 2D 数组描述符测试通过。本机 D3D12 硬件采样测试也通过，最低级别为 3 时，调整前后的视图均采到该级别的值。日常配置关闭按需 mip，手机和货架模糊继续按相同镜头排查。本轮隔离发行构建前缀为 `B888D3BD`，同源实显采集构建为 `5C541513`。[提交 d8b258a](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/d8b258a)

来自上游 PR #58 的 `4eead678` 和 `144aca0f` 已接入 placed SRV/UAV 的创建路径。资源结构填充和视图类型未使用的字段统一置零，使语义相同的视图复用记录。有效字段、客体地址、控制台扩展字段和未知视图类型的原始字段均保留。描述符测试 60 项通过、1 项跳过。固定手机近景、监舍转身和货架重入镜时，记录描述符表增长、进程私有提交量、P95 和缺失部位。上游报告提及开场面部彩块，仍需在本机核对缺头及纹理细节。[上游 PR #58](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/58)

上游 `3f6ba011` 在提交时复查纹理是否已被宿主写入，针对迟到的上传覆盖已烘焙皮肤。上游 RTX 5080 的酒馆样本中，异常由约 5/10 轮降到 0/5 轮，同段仍为 24–25 FPS。WTF 已启用提交前上传。移植前需核对同一列表中先上传、再局部复制的顺序，以及游戏资源释放后地址复用的情况。该样本用于排查面部材质错乱，缺头仍按深度、G-buffer 和 PSO 就绪时间排查。[烘焙纹理修正](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/3f6ba0116fd1bce95f78e66b5ad00558768a0501)

水下的 `926c46bab3b86bd6` 与体积光的 `5dc3b25986622949`、`6f225b641c5b0708` 分别验证。后两条管线仍见于本机室外路线的跳过统计。上游 `64d4931b` 引入的 Wave64 循环和组共享内存初始化可作为水体体积光对照。在「去钓鱼」同一机位核对实际调度、暗块、反射连续性和 GPU 帧时间。旧路径单开水光时曾出现暗块，并增加约 15 ms 的 GPU 帧时间。[上游提交 64d4931b](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/64d4931b)

#### 超分阶段回读

DLSS 诊断轮 `stage-dlss-20261128-231652-330` 使用引擎 SHA-256 前缀 67F493FE、Streamline 2.14.16 和关闭帧生成的 Quality 设置。第 2692 帧的 G-buffer 与深度能看到脸、头发和衣物轮廓。柜台与衣物的大片暗区已出现在 720p 超分输入，线性亮度中位数从输入的 0.00242 到输出的 0.00245。商店过曝、门口曝光和缺脸帧需按对应机位补采。

同源诊断引擎 `9AC4E3CE` 在「去钓鱼」采到两种超分路径各自的三阶段回读，输入 1280 × 720、输出 1920 × 1080。DLSS 船尾镜头第 7703 帧的线性亮度 P99 从输入 155.99 到输出 133.07。原生 FidelityFX 船上人物近景第 4153 帧的 P99 从输入 52.38 到输出 51.91，调色输入为 51.94，G-buffer 仍可辨认花纹。两种路径在不同镜头均记录到超分前已有高光；同机位曝光、反射和帧时间对照仍待补。见 `p34-stage-capture-20261128/dlss-v2-frames-001651/stage-metrics.json` 与 `native-v2-frames-000920/stage-metrics.json`。

该轮写入 SARC0015/v2 后进入「去钓鱼」，最后以代码 0 退出。水面第 20730 帧捕获 720p DLSS 输入、1080p 输出及调色前缓冲。相邻第 20729 帧前台画面可见水面高光和船尾水花。第 20473 至 20729 帧及第 20745 至 21100 帧的前台实显均值分别为 16.13 和 17.30 FPS，P95 为 76.74 和 77.69 ms，一秒窗口峰值均为 21 FPS。完整路线帧率仍待复测。见该轮 `foreground-resume` 和 `p34-stage-capture-20261128/dlss-frames`。

原生对照 `stage-fidelityfx-checkpoint-20261128-234258-291` 复用该轮隔离检查点及同一引擎。日志确认游戏提交的输入为 1280 × 720、输出为 1920 × 1080，关闭帧生成，序列化管线创建失败后回退到 NewBE。第 2799 帧保存了 G-buffer、深度和调色前缓冲，输入与输出探针均提交但无对应回读文件。本轮先修正探针，再补齐同机位对照。

#### 启动缓存对照

各轮使用引擎 SHA-256 前缀 75950295、相同设置与隔离存档、2 GiB 渲染目标预留，关闭批量刷新和 BVH 构建。离线预转译轮 `startup-cache-control/translate-20261128-190121-089` 以 4 个线程在约 289 秒内转译了路线中的 3,348 个着色器样本。随后 `startup-cache-control/warm-pso-native-20261128-191508-475` 用原生引擎的 `warm --used --jobs 2` 在约 366 秒内成功创建了 3,042 条路线 PSO。

| 运行 | 首次 DLSS 求值 | 实显画面样本 |
| --- | --- | --- |
| `startup-cold-20261128-185308-424` | 86.035 秒 | 第 2484 帧（162.3 秒）可辨认监舍窗外轮廓。第 2608 帧（197.9 秒）可辨认人物背影与衣物。 |
| `startup-translated-20261128-190610-257` | 84.368 秒 | 第 2349 帧（107.6 秒）可见手机、手和桌面。第 3098 帧（161.2 秒）可见监舍背影与衣物。第 2360、3081 帧可见大块面部缺失。 |
| `startup-pso-20261128-192213-151` | 93.203 秒 | 第 2418 帧（104.4 秒）可辨认开场人物和室内。第 2464 帧（111.0 秒）可见手机近景。第 2503 帧和监舍第 3102 帧（163.1 秒）可见完整面部。 |
| `warm-library-route-20261128-194346-915` | 93.946 秒 | 前台第 2354 帧（100.6 秒）可辨认室内人物，第 2483 帧（113.7 秒）面部完整，眼部仍有异常亮斑。 |

前三轮取样时游戏窗口未获焦，进程均以代码 0 正常退出。截图见前两轮的 `startup-adjacent.jpg` 和预编译轮的 `startup-pso-contact.jpg`。预编译轮启动时应用管线库为空，同时带入了已用管线清单并复用了 NVIDIA 驱动缓存。仅预转译轮曾采到系统可用物理内存 16 MiB，见该轮 `memory.csv`。正式复测同步记录进程工作集、系统可用内存和提交余量。

暖应用管线库轮的日志确认加载 25,582,190 字节，前台开场画面见 `startup-warm-contact.jpg`。第 13514 帧记录到失焦。随后写入首个检查点 SARC0015/v2，第 26807 帧已确认继续前台出帧，之后进入「去钓鱼」并正常退出（代码 0）。预编译对稳态帧率的影响待完整室外段前台复测。

### CPU 提交与系统内存

dmmchh 在 Windows 10 x64、Core i7-6850K、16 GB 单通道 DDR4-2133、RTX 2070 SUPER 8 GB（驱动 610.88）上报告，每帧约有 5,300–6,000 次 draw，场景物体越多，帧率越低。该构建的 F2 面板显示 CPU 提交耗时偏高，GPU 同时存在空闲。测试机配置了 33 GB 页面文件，游戏期间系统内存占用约 98%。报告未附提交号和逐帧时间线。单线程提交、内存带宽和分页各自的影响待测。[Issue #1](https://github.com/GuoqiFish/WelcomeToFlorida/issues/1)

本机为 Core Ultra 9 275HX，A、B 通道各装一条 16 GiB 内存，配置速率 5600 MT/s。2 GiB 预留的室外基线中，可用物理内存采样最低为 900 MiB。暖应用管线库轮的全程采样最低为 69 MiB，系统提交余量最低为 2,571 MiB。内存记录见各轮 `memory.csv`。

同一室外区间内，382 个相邻宿主 Present 间隔的累计 `draws` 增量中位数约为 11,456，计数可能跨渲染帧边界。38 个完整的 fence 汇总窗口中，宿主监测到的队列空档中位数为 36.8 ms/帧，其中与提交线程工作区间重叠的空档中位数为 28.6 ms/帧。7 个帧率汇总窗口中，副本准备时间的中位数为 26.6 ms/帧。各项均先按窗口计算帧均值，再取中位数。原始数据见该轮 `host-presents.csv` 与 `renderer.log`。

按商店截图时间对齐样本，32×1 候选轮的 13 个提交统计窗口中，每帧等待在途 GPU 提交时间的中位数为 151.8 ms，其中等待在途 GPU 写入、以便读取游戏内存的中位数为 144.5 ms。旧轮对应的 12 个统计窗口中，等待在途提交为 1.6 ms。候选轮与旧轮的进程本地显存分别超出各自 DXGI 动态预算约 394 和 1,724 MiB（各窗口的中位数）。两轮构建与启动时内存状态有差异，需用同构建同机位复测。旧轮还记录到原位缓冲区复制的顺序约束导致上传填充等待。用诊断构建在固定机位交替切换 `VICTORY_PLACED_ORDER`，核对等待、提交与画面。见 `ambient-gather-wave32-20261128-211902-983/queue-budget-comparison.json`。

同一候选构建的游戏原生 FidelityFX 对照 `fidelityfx-quality-control-20261128-220443-672` 在走廊约 30 秒的系统计数器采样中，每秒发起 479–1,113 次硬缺页磁盘读取请求。计数覆盖整机，读取来源可能有程序映像、映射文件和页面文件。证据见 `system-memory-counters.csv`。 [Microsoft 的硬缺页计数器说明](https://learn.microsoft.com/en-us/troubleshoot/windows-client/performance/how-to-determine-the-appropriate-page-file-size-for-64-bit-versions-of-windows#memorypagesec-and-other-hard-page-fault-counters)

用 `clocks.csv` 对齐实显帧、宿主 Present、内存采样和一小段 CPU/GPU 时间线。分别统计游戏侧 draw、宿主 draw、`ExecuteIndirect` 和 `ExecuteCommandLists`。按线程测命令录制、持锁准备、锁或 fence 等待和 CPU 实际运行时间。WTF 可用 F3 打开性能面板，其中 `SUBMIT BUSY` 按经过时间计量，已识别的 GPU 等待单独计数。查看图形、计算与复制队列在同一慢帧里的执行和空闲区间，对照硬缺页及其 I/O 来源、进程工作集、进程本地显存和 DXGI 预算。[面板计数实现](../victory-nvidia/crates/victory-gpu/src/host/panel.rs) · [Microsoft PIX 时间线文档](https://devblogs.microsoft.com/pix/timing-captures-new/)

室外基线已设 `VICTORY_THIN=1` 和 `VICTORY_INDIRECT_BATCH=2`，先核对实际提交线程及间接参数批处理。若提交准备期间 GPU 队列在等新工作，优先测去除重复绑定及无内容变化的刷新，再测合并同一队列中没有同步依赖的相邻提交。若命令录制处在关键路径上，再试并行录制独立的命令列表，核对资源状态、barrier、fence 和提交顺序，并测额外内存开销。若慢帧与硬缺页或驻留等待重合，单独检查上传积压、可回收纹理块和驻留变化。每项用同路线的实显帧时间、关键 draw 和画面复验。[Microsoft D3D12 命令列表文档](https://learn.microsoft.com/en-us/windows/win32/direct3d12/recording-command-lists-and-bundles)

### 追逐战与驾驶压力复测

社区报告中，默认渲染配置运行约 40 分钟后在首场追逐战触发上传和共享缓冲区分配失败（`0x8007000E`），随后设备移除（`0x887A0005`）。贡献者在启动脚本里同时切换 DLSS Performance（`VICTORY_DLSS_MODE=performance`）、80% 纹理副本阈值（`VICTORY_TEXTURE_ROOM_PERCENT=80`）和警告级日志（`VICTORY_LOG=warn`），随后运行 **2 小时 43 分钟**并通过追逐战，手动退出前未再出现上述错误。日志从约 96 MB 降至 110 KB，仍有两条转译缺失和一次动态描述符槽位不足，后者跳过一次 draw。附图显示存档菜单已有「垂钓（3%）」。[Issue #1 实机记录](https://github.com/GuoqiFish/WelcomeToFlorida/issues/1)

面板与标题栏读数中，空旷室内峰值约 16 FPS，空旷室外约 5 FPS，追逐战约 2–3 FPS，对话或切场景瞬间约 0.1–1 FPS。送卡尔回家的驾驶段及任务完成后仍约 1–5 FPS。[Issue #1 场景反馈](https://github.com/GuoqiFish/WelcomeToFlorida/issues/1)

复测用隔离存档分别固定追逐战和驾驶的路线、输入、计时边界和缓存状态，同步采集实显帧时间、提交耗时、内存状态、上传分配及动态描述符用量。若发生设备移除，关联首个分配失败的资源类型和大小、当时的系统提交余量和 DXGI 本地显存预算。

从 DLSS Quality 配置出发，每轮只改一项。80% 阈值按 DXGI 动态预算计算，用于判断是否创建部分纹理的宿主副本，同时记录贴图和 mip 恢复情况。给 `warn` 轮保留独立的帧时间和内存采样，以比较日志 I/O。Performance 轮记录实际输入分辨率和材质清晰度，帧率验收采用 720p / DLSS Quality，关闭帧生成。当前启动脚本清理继承的 `VICTORY_*` 变量，以上试验值应写入隔离测试脚本的配置。[纹理预算实现](../victory-nvidia/crates/victory-gpu/src/resource.rs) · [启动配置](../Play-SeriesS-DLSS.ps1)

### 实施顺序

以同一运行基线对照纹理、光影和室外帧时间，每轮只切换待验证的改动。先用已采集的同场景画面查缺脸与管线就绪的关系，同时用固定室外段采样定位慢帧。每处画质异常对齐输出帧、上游通道输入及对应的资源更新，确认缺陷最早出现的阶段后再改代码。优先采用已有清晰画面的同机位、同动作样本，供最终构建复测。

1. **P3 缺头、缺纹理和模糊。** 固定手机近景、监舍转身和商店货架的机位，采集静止及重新入镜的连续帧。先核对深度及 G-buffer，再对齐绘制跳过原因、PSO 就绪、描述符和 mip 上传，先隔离头部混合形状管线 `61e54e90adccaf6a` 的提前准备和首次调度，再核对三角裁剪堆重定位程序 `02384a60fda6f2d0` 的 GPU 输出和下游读取。用独立 `cool_fox-fork` 的 `c36f9f4` 与 `ca7e21a` 作为输出对照。保持同一机位、停留时长和输入，单独测试 `Told::Recheck`（`8c23f18`）和 2 GiB 与 3 GiB 渲染目标预留。追踪材质描述符、纹理内容版本、mip 上传与驻留，记录纹理重新入镜后的恢复时间。若确认可见纹理受 DXGI 动态预算限制，验证可见 mip 优先上传和驻留，并让因预算推迟的队列项随预算变化重试。用少量同帧回读比较 720p DLSS 输入和 1080p 输出。若细节在 DLSS 阶段丢失，再核对运动向量尺度、抖动、曝光和镜头切换时的历史重置。
2. **P4 过曝、黑阴影和反射。** 固定商店、门口及水面的机位。DLSS Quality 与游戏原生 FidelityFX 均按 720p 输入、1080p 输出和关闭帧生成对照。少量同帧回读调色前颜色和超分输入、输出，在同一区域测阴影细节、商店高光饱和比例及门口曝光收敛时间。检查水面反射连续性。单次反馈和 `VICTORY_AMBIENT_SETTLE=250,3`（独立 `cool_fox-fork` 的 `53f23cf`）两轮均可见异常。参考 [RTX 2070 SUPER 渲染对照](#rtx-2070-super-渲染对照)，增加同分辨率的游戏原生 FidelityFX 对照，定位亮度异常首次出现的位置。眼部另查材质输入和 `CS_RayMiss` 替代输出。反射通道 `06bb6e728c7c99bf` 日志报告找不到射线图或深度。先核对表 1 偏移 96 的 640 × 360 `R32_FLOAT` 输入、深度语义、投影和资源状态，再用玻璃和湿表面的连续帧验证。当前基线关闭 BVH 构建，单独开启曾以 `0xc0000005` 退出。先验证间接光和反射替代路径，再定位 BVH 失效阶段并测其画面、帧时间和显存影响。
3. **同步验证帧率。** 以关闭批量刷新和 2 GiB 渲染目标预留的配置为起点。当前固定室外段的前台实显基线为 9.24 FPS，平均每帧约 108 ms。15 FPS 对应平均约 66.7 ms。记录翻栏恢复步行及抓捕开始的相邻画面和帧号，保持两轮的计时边界和输入一致。按 [CPU 提交与系统内存](#cpu-提交与系统内存) 对齐同帧样本，沿实测关键路径逐项试验。正式帧率使用常规采集配置复测。同机同设置用原版 VIctory-NVIDIA 作对照，独立 `cool_fox-fork` 的逐 draw 改动（`ca7e76a`）按整段前台帧时间复测。
4. **验证缺失的着色器输出。** NVIDIA 日志确认 `6b82bc7d22016cb5` 首次绑定后因缺少 Wave32 转译被拒绝，随后一段平均记录到每帧跳过 7.8 次对应的计算调用。32×1 候选轮中，这份程序首次绑定于第 15982 帧，晚于 SARC0015/v2 的写入。排查检查点前的部件缺失时，优先核对更早的管线与资源。该轮已创建 `926c46bab3b86bd6` 的宿主 PSO，仍需核对实际调度与读写输出。需要补转译时，先用可计算的输入或独立 XCL 对照验证跨半波运算、掩码和组共享状态，再验证宿主 PSO、实际调度和 GPU 输出。
5. **让开场关键管线在首次使用前就绪。** 继续使用实走路线的 3,348 个着色器样本和 3,042 条管线。固定引擎、镜像缓存、隔离存档、宿主 Wave32、描述符 null slot 和转译选项，复测空工作缓存、`translate --warm`、预转译加 `warm --used --jobs 2`。补一轮同一已用管线清单下的对照，分别核对有效的应用管线库命中和驱动预热。根据首次绑定和创建耗时优先准备开场、监舍和商店主要绘制所需的 PSO。记录离线耗时、首个可辨认 3D、主要纹理可见时间、首次进场慢帧和因待编译而跳过的绘制。稳态收益用完整室外段的暖缓存实显帧时间验证。按显卡、驱动、引擎和转译选项核对缓存的复用条件。游戏派生着色器、管线缓存及 GPU 回读保存在仓库外。
6. **验收合并后的配置。** 合并单项验证通过的改动，用固定配置和隔离存档跑两轮完整路线，检查前台实显帧时间、连续画面和检查点。按场景对齐显存预算和系统内存余量，若出现持续增长或分配压力，追踪资源释放、上传队列和管线工作进程的内存。另用隔离存档复测「去钓鱼」的水面反射、船尾水花与运动中的清晰度。只有本机参考的场景记录为本地回归对照。遇到整屏阶梯色带，保留帧号、运行目录和配置交给色带调查。

### Windows 10 兼容性

社区记录了两组 Agility SDK 版本搭配。两份报告均未记录 Windows 更新修订号。

| Windows | 导出值和运行时 | 重编前症状 | 报告结果 |
| --- | --- | --- | --- |
| Windows 10 x64，构建号待补 | `619` / `1.619.6` | 黑屏或 `0x80070057` | 重编后启动，调整渲染配置后通过追逐战。[dmmchh 原帖](https://github.com/GuoqiFish/WelcomeToFlorida/issues/1) |
| Windows 10 22H2（19045）x64 | `620` / `1.620.2` | 贡献者记录到根签名创建失败、零绘制和 `0xc0000005` | 基于 `85960b5` 手动增加导出后跑过序章。[ajiezai 复测](https://github.com/GuoqiFish/WelcomeToFlorida/issues/1#issuecomment-7239923804) |

1. 在创建设备的后端 EXE 导出 `D3D12SDKVersion` 和 `D3D12SDKPath`，按上表选择整数版本，将路径设为 `.\D3D12\`。两个符号都要出现在 EXE 的数据导出表中。本机用 `dumpbin /exports` 核对过 README 构建流程生成的后端，这两个导出待接入。上游 VIctory-NVIDIA 已有导出、延迟加载和匹配运行时版本的实现。[上游链接选项](https://github.com/trustno1-coder/VIctory-NVIDIA/blob/63b902fe1720a5188ee79d94a88c8de0470f6349/apps/victory/build.rs) · [运行时匹配](https://github.com/trustno1-coder/VIctory-NVIDIA/blob/63b902fe1720a5188ee79d94a88c8de0470f6349/apps/victory/src/main.rs)
2. 运行 `Build-SeriesS-DLSS.ps1` 重编，将匹配的 Microsoft NuGet 包中 x64 的 `D3D12Core.dll` 放到 `victory-nvidia/target/wtf-series-s/native/D3D12/`。用 `dumpbin /exports` 核对 `native/kelvaroq-engine.exe`，启动后确认进程加载的核心文件路径及版本。[Agility SDK 规范](https://microsoft.github.io/DirectX-Specs/d3d/D3D12Redistributable.html#application-and-games) · [NuGet 1.619.6](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.619.6) · [NuGet 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2)
3. 在同一台 Win10 机器对照发布构建和上述构建，记录 `winver` 的构建号、更新修订、GPU 与驱动。核对设备能力、Streamline、首次 3D 和首个检查点。故障记录附最先失败的调用和 HRESULT。接入导出时也验证 Win11 在有无应用本地运行时的情况下正常启动。

### RTX 2070 SUPER 渲染对照

ajiezai 使用 i7-9700K、32 GB RAM 和 RTX 2070 SUPER 8 GB（驱动 `32.0.16.1088`）报告了下列结果。FSR 3 插帧交换链为 1920 × 1080，测试场景及逐帧采样区间待补。[Issue #1 新实机报告](https://github.com/GuoqiFish/WelcomeToFlorida/issues/1#issuecomment-7239923804)

| 报告中的配置 | 渲染帧率 | 含生成帧的呈现帧率 |
| --- | ---: | ---: |
| Series S、DLSS Quality、FSR 3 插帧 | 22.7 FPS | 45.4 FPS |
| Series S、DLSS Performance、FSR 3 插帧、`VICTORY_TEARING=0` | 25 FPS | 50 FPS |

报告以 `85960b5` 为构建基线，所用 FSR 3 实现的提交或补丁待核对。本仓库当前的 `play --help` 记录的是 DLSS 帧生成，实测传入 `--fg-type` 会被拒绝。上游 `63b902f` 提供 `--fg-type fsr` 和最高 2× 的 FSR 3 呈现。该提交的 `play` 查找 `VICTORY_FIDELITYFX_DIR`、`get-fsr` 使用的默认目录和程序旁的目录，并在 DLSS 已启用时设置 FSR 帧生成。报告构建遇到过 DLL 查找问题，记录精确构建再对照。[本仓库启动参数](../victory-nvidia/apps/victory/src/play.rs) · [上游帧生成实现](https://github.com/trustno1-coder/VIctory-NVIDIA/blob/63b902fe1720a5188ee79d94a88c8de0470f6349/apps/victory/src/play.rs)

同一报告还描述了 DLSS Quality 下的过曝和约 4 FPS，以及部分近景的头部或头发缺失。复测应记录有效启动参数和同帧的深度、G-buffer、DLSS 输入及输出，并对齐 PSO 就绪、跳过的 draw 和纹理驻留。可用 `VICTORY_FSR_PATH=1` 对照游戏原生 FidelityFX，核对实际输入和输出分辨率。本机正式验收采用 720p、DLSS Quality 1080p、关闭帧生成。[Issue #1 渲染异常](https://github.com/GuoqiFish/WelcomeToFlorida/issues/1#issuecomment-7239923804) · [FidelityFX 对照入口](../victory-nvidia/apps/victory/src/run.rs)

## 早期 cool_fox 实机基线

2026-11-27，RTX 5060 Laptop（8 GB，驱动 621.01），Kelvaroq CLI + cool_fox，Series S，窗口上限 960 × 540。D3D12 日志报告宿主 Wave 宽度范围为 `32..32`。

| 实验 | 已确认结果 |
| --- | --- |
| `20261127-103338-series-s-reference` | 基线能显示序章 3D。5 个 Wave64 计算着色器因缺少 Wave32 转译路径被拒绝。 |
| `20261127-120823-series-s-bvh-precompiled` | 预编译 52 个 BVH 构建管线的运行记录里可见角色随视角转动、室内场景和门外建筑。开场近景脸部有黑块，室内部分场景细节很暗。 |
| `20261127-123832-series-s-early-pipelines` | 开启配对 Wave64 与 BVH，复用存档和镜像缓存，着色器和 D3D12 管线缓存从空目录开始。第 1184 帧是黑底，第 1534 帧有部分 HUD，第 1982 帧仍是黑底，第 1998 帧确认恢复室内场景、人物与门外建筑，距启动约 6 分 35 秒。此后观察到约 1–2 FPS，人物和光照仍有明显异常。 |

本机记录位于 `D:\GTAVI\Florida-render-validation`。各次运行的 `run.txt` 保存构建标识、缓存来源和启动参数，`renderer.log` 保存管线与帧时间，`frames/` 保存截帧。预编译运行和最新运行的构建、缓存及输入脚本不同，缩短黑屏所需的改动还需受控复测。

## 调色色带

用同一个 D3D12 命令列表、描述符、常量和视口重复绘制调色通道，直接回读 10 位渲染目标。发生色带时，进入调色的 FP16 图像仍有平滑渐变。手机近景的固定区域中，10 位输出仅有 96 种 RGB 值。改用显式三线性插值后，同一绘制的同一区域增至 4,980 种，纵向相邻像素的最大通道差达到 32 个码值的比例从 1.599% 降至 0.074%。该故障位于调色通道，早于最终的 8 位输出。

| 验证 | GPU 回读结果 |
| --- | --- |
| 显式切换为点采样 | 另一手机近景帧的同一区域由 7,862 种 RGB 降至 560 种。将 33³ 与 64³ 调色表的四处采样一并改为点采样后降至 330 种，复现大面积彩色色带。 |
| 重新创建原版 D3D12 管线 | 33 次同帧绘制与原管线的 RGB 输出一致。这次运行未出现原始故障。 |
| 独立纹理测试 | RTX 5060 Laptop 驱动 621.01 与 Microsoft WARP 对 64³ RGBA16F 纹理的 65,536 个位置均正确执行 0x14 线性过滤，10 位 RGB 与预期一致。 |

同一构建和相同内容的 64³ 调色表也能输出平滑渐变。游戏内间歇性出现点采样特征的具体触发条件仍待定位。两个像素着色器按 DXBC 摘要匹配，对三处 33³ 采样和一处 64³ 采样读取相邻 texel 并显式插值。两份 DXIL 均通过 Windows SDK 验证和 D3D12 管线创建。着色器缓存会随转译器版本自动更新。

本机诊断产物位于验证根目录。原始故障的同帧对照位于 `20261127-191949-color-paired-pso`，点采样对照位于 `20261127-204152-color-point-positive-control`。正常启动脚本实测记录位于 `20261127-205710-color-project-launch`，手机近景帧为 1657、1659、1661。

新构建约 67 秒进入高绘制量的 3D 场景，连续输出约 19 分钟，测试进程随后手动结束。日志中无设备丢失、驱动重置或内存分配失败。已核对人物近景、室内移动及门前画面，实走到室外和下一检查点待验收。日志按时间段汇总的平均帧时间中位数为 682 ms，P95 为 1,277 ms。

## XCL 对照

XCL 将 Xbox 的一个 Wave64 映射到同一线程组的两个硬件 Wave32。计算、网格与 ES+GS 着色器用组共享内存同步两个半波的掩码和跨 lane 读写。顶点与像素着色器无此组共享通路，XCL 另行跟踪可静态还原的高半波值，部分 Wave 的规约仍有限制。 [XCL PR #67](https://github.com/xcl-dev/xcl/pull/67) · [Wave64 on Wave32 设计](https://github.com/xcl-dev/xcl/blob/main/docs/wave64-on-wave32.md)

cool_fox 的 `VICTORY_WAVE64_PAIRED=1` 在 Wave32 宿主上尝试为部分 Wave64 计算着色器生成配对执行路径。当前实现让每个宿主 lane 处理两个客体 lane，接收线程数为完整 Wave64 整数倍的计算组。已有记录中 6 个筛选测试通过，其中 3 个有 GPU 回读，覆盖跨半波读、规约、共享内存和分支掩码。

基线拒绝的 5 个着色器在 `paired-first-pso.txt` 的独立测试中均通过 DXIL 验证和 D3D12 PSO 创建。最新运行日志确认了其中 3 个的宿主管线，`6b82bc7d22016cb5` 和 `926c46bab3b86bd6` 的实战调度及输出待核实。5 个样本也在 XCL 中生成了 HLSL，其中 3 个留有 DXC 编译产物。下一步在两个后端分别建立对应资源绑定，用相同输入比较 GPU 回读。 [cool_fox 配对实现](../cool_fox/crates/victory-shader/src/emit/bitcode/paired.rs)

XCL 以独立程序作为对照，cool_fox 在现有编译器中实现并测试所需语义。XCL 标注 GPL-2.0-only，cool_fox 标注 GPL-3.0-or-later。 [XCL 许可证声明](https://github.com/xcl-dev/xcl/blob/main/Cargo.toml) · [项目许可证说明](../LICENSE-NOTICES.md) · [GNU GPL 版本兼容性](https://www.gnu.org/licenses/gpl-faq.html#v2v3Compatibility)

## 早期 960 × 540 路线目标和验收

范围为序章和紧随其后的第一个可达检查点。在同一台机器固定存档、Series S 配置、960 × 540 窗口上限和输入路线，使用下列 5 个检查点。全数应持续输出对应的 3D 场景，至少 4 个通过画面比对。

| 检查点 | 画面比对 |
| --- | --- |
| 序章开场人物近景 | 脸、眼睛、头发和衣物几何与材质正常，连续帧无黑块或部件消失。 |
| 室内转动视角并移动 | 墙面、地面、道具和灯光随视角持续更新，主要表面无黑块、明显闪烁或明显错位。 |
| 门口室内外过渡 | 门框和玻璃边缘稳定，逆光、雾和透明部件无明显破碎或持续泛白。 |
| 实际走到室外并转动视角 | 近景人物、远景建筑和阴影连续出现，移出再移入视野后主要贴图与几何仍可见。 |
| 进入下一可达检查点 | 场景切换后持续有 3D 画面，关键人物与场景连续更新。 |

画面按同一场景、机位和动作的连续帧判断。能取得 Series S 原生参考时以其校验光照和材质，只有本地参考的检查点记录为本地回归对照。沿固定路线实测 10 分钟，记录设备丢失、驱动重置、显存分配失败和进程退出，验收要求这些故障均为零。当时的性能基线约 1–2 FPS，记录帧时间中位数和 P95。

## 早期执行顺序

1. **先复现冷启动长黑屏。** 以首次可辨认的 3D 帧为终点，分别做两次着色器及 PSO 冷缓存、两次暖缓存的测试，每组保留同样的镜像缓存和存档。记录启动、首个高绘制帧、关键 PSO 就绪、关键贴图上传及首个可见 3D 帧的时间。拟定验收线为冷缓存 ≤180 秒，暖缓存 ≤120 秒。
2. **验证 Wave64 计算输出。** 对 5 个样本依次确认 DXIL、PSO、实际调度和输出，优先核实日志里缺少记录的两个着色器。用合成输入检查跨半波读、EXEC 掩码、分支、共享内存和不完整线程组的处理。以 XCL 的 GPU 回读或可计算的期望值核对输出，记录失败对应的 shader hash 和渲染通道。
3. **按渲染通道定位剩余缺陷。** 先查脸部近景和主要几何，逐帧关联跳过的绘制或管线、深度缓冲、材质描述符及纹理是否已上传。再独立开关 BVH 构建与纹理同步路径，分别比较室内阴影、门口雾和透明材质。只有日志和画面共同指向 Wave64 时，才扩大到对应的网格或顶点、像素着色器。
4. **跑完固定路线。** 用通过前几项的构建复测全部 5 个检查点。每次记录构建哈希、实际生效的开关、缓存初始状态、输入与帧号，以及显存峰值和关键管线失败。以实拍连续帧作为画面验收证据。
