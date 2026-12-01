# Series S 渲染验证计划

## NVIDIA 后端本轮目标

在 RTX 5060 Laptop（8 GB，驱动 621.01）上固定 Series S、1280 × 720 内部渲染、DLSS Quality 输出 1920 × 1080，关闭帧生成。采用同一隔离存档、路线与采集方式，从序章跑到首个可达检查点。本轮优先恢复 P4 的阴影细节，同时复测门口曝光与反射，继续处理 P3 的缺头、缺纹理和模糊。最终候选构建须在同一配置下通过画质、帧率及稳定性验收。

| 验收项 | 通过条件 |
| --- | --- |
| 帧率 | 两轮固定路线的前台 3D 实显平均目标为 15–25 FPS，峰值达到 30 FPS。以有效 3D 段统计平均值，用一秒窗口统计峰值。单列各画质机位及固定室外段的平均、P50 和 P95，检查画质改动前后的帧时间。室外段从翻栏后恢复步行至首个抓捕动作，平均须 ≥10 FPS，P95 须 ≤150 ms。对齐显示帧与宿主提交，确认 DLSS 和 Streamline 标准呈现生效。正式采集期间切出前台的轮次需重测。 |
| 人物资源、纹理与清晰度 | 脸、眼睛、头发、衣物、监舍墙面照片、地砖、货架和路面采用同机位、同停留时间的连续帧对照。静止、转动及重新入镜时面部几何应完整，纹理应正确绑定，细节能恢复，无持续缺图、错贴图、低 mip 滞留或明显拖影。记录异常帧号、影响帧数及细节恢复所需时间。已有清晰画面用作本地回归参考。 |
| 光影 | 「九个月前」逆光双人、餐厅服务员、监舍、商店及围网旁的狭窄巷道，在对应机位的连续帧中能辨认阴影里的面部、衣料或环境材质。商店回忆段保留主机参考中白兜帽、柜台和地面的直射高光，核对柜台背光处、货架和地砖暗部的细节。门口按对应镜头检查曝光收敛。眼部、玻璃和湿表面的反射随视角稳定更新。「去钓鱼」另用隔离存档复核水面反射及船尾水花。记录固定画面区域的暗部层次、高光饱和比例和曝光收敛时间。 |
| 路线与稳定性 | 每轮至少 10 分钟，人物近景、室内移动、门口过渡、室外步行、首个检查点均持续渲染 3D，至少四处通过连续帧对照。确认隔离存档新写入 SARC0015/v2 的数据、头部及 manifest，并以实显和宿主记录确认写入后至少 10 秒仍在前台渲染 3D。单独记录画面提示识别结果。期间无设备丢失、驱动重置、分配失败或意外退出。分别记录整卡显存、进程本地显存及其 DXGI 动态预算、系统内存余量。 |
| 启动 | 从启动到前台实显画面首次同时可辨认人物与 3D 场景，着色器和 PSO 工作缓存为空时 ≤180 秒，暖缓存 ≤120 秒。另记离线准备耗时、关键管线就绪和主要纹理可见的时间。 |

每处已知画质异常都在对应机位检查，按实际动作保留首次入镜、静止、转动和重新入镜的连续画面。缺少异常机位的样本时补采，再判定该项通过。

### 商店回忆段主机画面参考

用户提供的第三方主机截图取自 B 站「11的游戏世界」的视频 `BV1NDsS6UE8D` 第 2 段，画面处于「使用 R 瞄准柜员」提示。Lucia 的白兜帽、柜台正面与右侧地砖的直射光处均亮到发白，背光处仍能辨认柜台和人物。以这个镜头的高反差作为回忆段的视觉参考。高光饱和比例继续用作同机位回归数据，验收重点是阴影中材质和纹理是否可辨认。参考图在下述证据根目录的 `console-reference/store-flashback-BV1NDsS6UE8D-p2.png`。

本机 `p2-card-range-accept-20261129-183827-141` 的第 14754 帧有对应的瞄准提示及直射光斑，可用于对照同一地点的受光区域。人物姿态和视角存在差异，以匹配动作和机位的连续帧核对局部亮度及暗部细节。门口曝光用进出门的镜头单独检查。

### 已有实机记录

2026-11-28 的 2 GiB 渲染目标预留试验已走到首个检查点并正常退出。室外样本为显示帧 19558 至 19941 前，41.25 秒内有 381 个前台 3D 帧，平均 9.24 FPS，P50 为 103.90 ms，P95 为 136.19 ms。同区间 383 次宿主提交对应 383 次 DLSS 求值计数增量。计数可跨提交边界，逐帧输出归属待核。室外 16 次整卡 GPU 利用率采样的中位数为 100%，全程整卡显存峰值为 7832 MiB（7.65 GiB）。

本机证据根目录为 `D:/GTAVI/Florida-render-validation/nvidia-dlss-10fps/evidence/route-quality-20261128`。2 GiB 试验为 `texture-reserve-20261128-132959-960`，3 GiB 对照为 `warm-baseline-20261128-131037-884`。用 `displayed-frames.csv`、`host-presents.csv` 和 `desktop/` 对齐实际显示帧、提交和画面。2 GiB 基线的 19335 帧和 20243 帧可用于核对门口泛白与人物暗部。逐 draw 试跑的商店高光样本为 `draw-atomic-20261128-144535-889/store-light-before-input-16300.jpg`。

以 `85960b55` 为源码基线。减少逐 draw 原子操作的单项版和包含纹理复查、间接光适应的试验版已构建，实机收益按下列顺序验证。每次记录引擎哈希、实际配置、缓存来源及路线输入。

逐 draw 单项版已写入首个检查点的 SARC0015/v2 存档，写入后画面继续更新，进程正常退出（代码 0）。商店直射处亮到发白，门口曝光待同镜头复核。室外计时期间记录到切出前台，帧率收益待在全程前台的同路线复测中确认。

逐 draw 单项版（引擎 SHA-256 前缀 CB450605）的第二次运行 `draw-atomic-foreground-20261128-151811-822` 写入 SARC0015/v2，写入后实显至少到第 28601 帧，随后正常退出（代码 0）。商店角色衣物和地砖的受光处亮到发白，门口泛白与室外衣物阴影过暗仍可见。

按第 22818 帧的室外操控提示到第 23225 帧的抓捕开始估算，该段 43.01 秒内实显 407 个 3D 帧，平均 9.46 FPS，P50 为 101.78 ms，P95 为 136.09 ms，期间记录到 407 次 DLSS 求值。第 23080 帧后切出前台，144 帧在后台显示。失焦前的 263 帧平均 9.79 FPS，P95 为 129.38 ms。这轮用于诊断，完整室外段需重新测量。画面边界见 `outdoor-contact.jpg` 和 `outdoor-finish-contact.jpg`，检查点证据见 `checkpoint-observed.json`。

纹理原位复查试跑为 `texture-recheck-20261128-154636-235`，引擎 SHA-256 前缀为 1E02B47，渲染目标预留设为 2 GiB，间接光适应使用默认值。日志确认 DLSS Quality 以 1280 × 720 输入、1920 × 1080 输出。商店衣物和地面仍有亮白光斑，室外阴影吞掉部分细节。商店段一次采样的进程本地显存为 6,938 MiB，同刻 DXGI 预算为 6,562 MiB。SARC0015/v2 写入后仍有实显画面保存，见第 26727 帧，随后正常退出（代码 0）。室外段失焦，本轮用于画质诊断。纹理复查收益待同机位对照。

同一引擎和种子的 3 GiB 纹理复查轮为 `texture-recheck-reserve3072-20261128-161845-219`。室外步行区间约为第 17310 帧至第 17719 帧前，45.16 秒内全部 409 帧均在前台实显，平均 9.06 FPS，P50 为 109.48 ms，P95 为 143.42 ms。边界由每两秒一张的画面估计，见 `outdoor-results.json`。提前从栏杆处的操控提示计时会纳入等待，所得 10.15 FPS 记录在同一文件中。全程整卡显存峰值为 7,580 MiB。写入 SARC0015/v2 后仍显示到第 21726 帧，进程以代码 0 正常退出。商店仍有亮白光斑，监舍墙面照片转视角后恢复部分细节。两轮的停留时间及失焦情况有差异，纹理变化尚不能归因于预留大小。

宿主副本批量刷新对照为 `refresh-ab-20261128-165831-163`，引擎 SHA-256 前缀为 75950295，采用 2 GiB 渲染目标预留，每 8 秒交替开关批量刷新。室外相邻且全程前台的第 150、151、152 阶段，宿主平均帧时间依次为 105.7、108.9、108.5 ms，开关状态依次为关、开、关。阶段对应的位置有差异，室外后半段失焦，本轮尚无稳定提速证据。整卡显存峰值为 7,830 MiB。新写入 SARC0015/v2 后仍有第 22114 帧前台画面，进程以代码 0 正常退出。见 `displayed-frames.csv`、`checkpoint-observed.json` 和 `test-stop.json`。

间接光单次反馈试跑为 `ambient-once-20261128-173432-703`，引擎 SHA-256 前缀为 75950295，渲染目标预留为 2 GiB，关闭批量刷新。约 90 秒时日志首次记录以 1280 × 720 输入和 1920 × 1080 输出执行 DLSS Quality。约 93 秒时采样到可辨认的序章 3D（第 2278 帧）。监舍墙面照片可见，商店柜台、衣物和地面的直射处亮到发白（第 17789、18341、18806 帧），人物暗部和眼部反光仍异常。室外输入延迟和基线有差异，这轮用于画质与功能诊断。

首个检查点 SARC0015/v2 于 09:55:07 UTC 写入，随后继续出帧并进入「去钓鱼」。第 24832 与 25977 帧可见水面反光和船尾水花，采集时窗口已失焦。进程以代码 0 正常退出。对照画面见运行目录内的 `review-quality.jpg`，存档与退出记录见 `checkpoint-observed.json` 和 `test-stop.json`。

时间适应轮 `ambient-settle-route-20261128-201806-920` 使用同一引擎和 2 GiB 预留，设置 `VICTORY_AMBIENT_SETTLE=250,3`。试跑从监舍经商店和室外写入 SARC0015/v2，随后采到「去钓鱼」。商店衣物的亮白光斑见窗口回读第 42769、42976 帧，门口泛白见第 45260 帧。采集时窗口在后台。整卡显存峰值 7,852 MiB，采到可用物理内存最低 1 MiB、提交余量最低 262 MiB。渲染日志未记录设备移除或缓冲区分配失败。测试结束时 `CloseMainWindow` 关闭了窗口，进程继续运行。核对存档后终止了隔离进程。见该轮 `route-diagnostic-summary.json`、`checkpoint-observed.json` 和 `test-stop.json`。

RTX 5060 Laptop 的独立 D3D12 对照中，间接光汇聚的 8×2 线程组每次调度中位耗时约 0.50 ms，32×1 布局约 0.29 ms。三轮测试每轮每种布局各记录 21 次调度的 GPU 时间，使用相同的 720p 合成深度和光照输入。每次回读 172,800 个浮点值，32×1 的输出逐位一致。单次调度结果见 `ambient-gather-groups-20261128/gather-results-*.csv`。

32×1 候选轮 `ambient-gather-wave32-20261128-211902-983` 使用引擎 SHA-256 前缀 E0CF6E70 和 2 GiB 渲染目标预留。日志确认间接光通道执行及 DLSS Quality 720p 输入、1080p 输出。商店的 `candidate-store-control.png` 可见衣物与地面的亮白光斑。SARC0015/v2 于 14:01:53 UTC 写入，随后两次回读均为 3D 画面，进程以代码 0 正常退出。见 `checkpoint-observed.json`、`test-stop.json`。本轮整卡显存采样峰值 7,581 MiB，可用物理内存最低 26 MiB，系统提交余量最低 3,244 MiB。结束前约 200 秒的窗口回读更新率为 5.37 次/秒，P95 为 300.43 ms，期间窗口一直失焦。室外验收需用带帧编号的同源构建重新测量。

#### PSO 与烘焙纹理复测

11 月 29 日两轮使用引擎 SHA-256 前缀 `2296CE1C`、标准呈现及同一缓存和序章种子。8 和 12 个工作线程首次记录 DLSS 超分分别是启动后 97.47 和 95.45 秒。头部混合形状 PSO 分别早于首绑约 83 和 87 秒。12 线程轮前台第 2441–3962 帧平均 14.20 FPS，P95 为 116.58 ms。第 2594、2607、2623 帧可辨认完整脸和头发。8 线程轮开场失焦，两轮系统内存起点也不同。本次数据不足以判断工作线程对帧率的影响。见 `pso-workers8-standard-20261129-095726-696`、`pso-workers12-standard-20261129-100137-438` 和 `dxgi-immediate-20261129/pso-workers12-opening-measurement.json`。

针对烘焙皮肤出现彩色碎块，移植上游 `3f6ba01` 的延迟上传复查。在提交时按宿主命令列表顺序记录 GPU 写入。较早列表写入过同一宿主纹理时，后续列表跳过旧的 CPU 上传。记录局部复制的列表仍可在复制前初始化未覆盖的像素。用 `VICTORY_PRELUDE_RECHECK=0` 与默认值对照餐厅和监舍，并核对实显帧时间及回读。[烘焙纹理修正](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/3f6ba0116fd1bce95f78e66b5ad00558768a0501)

11 月 29 日，旧引擎 `85573F89` 的隔离诊断轮在餐厅第 11123、11139 和 11191 帧复现了服务员脸部和颈部的彩色碎块，衣物和背景仍可辨认。该轮使用原生 DXGI、立即呈现和 `VICTORY_JOIN_PARTS=1`，于 10:24:00（北京时间）新写入 SARC0015/v2，之后继续实显，关闭窗口后因进程退出超时终止。见 `p2-join-parts1-native-immediate-retry-20261129-100724-212/p3-diner-color-speckle-contact.jpg` 与 `test-stop.json`。带复查开关的同源标准呈现引擎 `32857E0F` 已通过两项提交前上传测试，餐厅镜头的 A/B 以各轮实显证据为准。

标准呈现复查开启轮 `prelude-recheck-route-1-standard-20261129-105420-932` 至少拦截了 16 次较早 GPU 写入之后的延迟上传，并于 11:10:33（北京时间）新写入 SARC0015/v2。检查点之后至少继续前台出帧 17 秒。途中有失焦区间，关闭窗口后进程退出超时。拦截计数可验证路径触发，餐厅皮肤修复仍需核对同机位连续帧及关闭轮。

该轮翻栏后恢复步行至抓捕开始的前台区间为第 14793 帧至第 15203 帧前，长 53.60 秒。实显平均 7.61 FPS，P50 为 100.16 ms，P95 为 166.81 ms，最长帧间隔 2.87 秒。区间内的实显与宿主提交均通过前台校验。商店直射处有亮白光斑，门口曝光待同镜头复核。见该轮 `p2-prelude-outdoor-review.json`、`prelude1-fence-contact.jpg` 和 `prelude1-arrest-contact.jpg`。

对齐这个室外区间的提交和显存日志后，刷新耗时中位数为 30.50 ms/帧，约 10,712 次刷新检查中约 9,338 次无需复制。9 次纹理预算采样均显示停传，采样时剩余渲染目标预留均为 0。同期 DXGI 本地显存用量超预算 106–265 MiB。较低的固定预留优先观察开场与商店的纹理加载，室外掉帧还需测 CPU 刷新与显存压力。见该轮 `p2-prelude-outdoor-submit.json`。

同源引擎的开场短测在同一监舍窗前机位采到两段有效前台画面。复查开启的第 3101 帧至第 3524 帧前为 14.79 FPS、P95 100.01 ms。关闭的第 4018 帧至第 4448 帧前为 18.06 FPS、P95 66.97 ms。测量时系统可用物理内存中位数分别为 813 和 3211 MiB，整段还存在启动负荷和播放时序差异，因此需要反序复测。两轮均未走到已知彩块镜头，关闭窗口后均因退出超时终止。完整路线对照开启纹理日志，记录因早先 GPU 写入而跳过的上传。见 `dxgi-immediate-20261129/prelude-recheck-opening-metrics.json`。

#### VIctory-NVIDIA 性能与画质对照

2026 年 11 月 30 日核对，最新正式版 `v2026.11.29.05` 和远端 `main` 均指向 `41adb551`。上游默认在已用管线清单少于 1,000 条时改为全量预热，防止前一轮停在菜单或崩溃导致大批 PSO 留到游戏中编译。本机暖缓存已预建固定路线的 3,047 条管线，短清单修正主要用于首次启动和失败后重试。发布说明报告小幅稳态提速，涉及纹理写监视、CPU 侧副本刷新和描述符批处理。[正式发布](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.29.05) · [预热提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/32b386699ed2d171fd98cfe6db530d1f7779430c)

WTF 已适配 #2795。纹理刷新直接询问是否有新写入，仍使用原有写监视、页记录和回退逻辑。50 项写监视测试通过，其中一项覆盖布尔查询先发现新写入后，其他请求仍能读取对应页记录。隔离发行构建的引擎 SHA-256 前缀为 `ADF5B5EA`。`p2-texture-write-summary-262144-r1-20261130-165555-338` 用同一暖缓存进入监舍，日志确认 DLSS Quality 720p → 1080p、帧生成关闭。失焦后未匹配商店路线，关闭隔离窗口后以代码 0 退出。固定室外段的收益待复测。[纹理写监视提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/06ff01a67ada0cc291863bb43c834c602fef58d1)

11 月 30 日未合入的 #3809 同时开启提交准备与发送重叠、限制大副本的比较范围、复用已更新的描述符表项。作者在 RTX 5080 上固定同一机位，以 Series X 原生 1440p、关闭 DLSS 和帧生成复测，两轮基础帧率由 30.9 / 30.1 升至 36.4 / 34.2 FPS。WTF 当前引擎缺少这些开关的实现，需逐项对接并复核提交顺序、长帧和画面。[提交开关](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3809)

#3832 针对小显存机型的纹理队列重试，已给出单元测试结果。本机 `p4-depth-release-262144-r1-20261130-161850-263` 翻栏至抓捕的 7 个队列统计窗口均报 `no room`，每个窗口的累计锁等待为 89–247 ms。WTF 的旧队列缺少该 PR 用于唤醒长期挂起纹理的采样反馈，适配时需验证重新入镜、内存重映射及空余显存恢复后的唤醒。#3828 在 RTX 4070 Laptop 8 GiB 验证暂存释放和 mip 回填，实机沿不同路线采样，内部渲染为 640 × 360。[纹理队列](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3832) · [资源池和 mip](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3828)

从 #3073 适配可选的 `VICTORY_AMBIENT_FLOOR`。它在关闭 BVH 的路线中给现有的间接漫反射估算设置下限，仍按开敞度保留接触阴影。`cool_fox` 报告 RTX 5060 在 Proton、Series S、1080p 使用 `0.4` 后能看清监舍人物和床铺。本机以关闭和 `0.4` 做单变量对照，核对逆光人物、餐厅服务员和巷道。商店按主机参考检查直射光斑，另外核对门口曝光收敛。游戏内的暗部细节和帧时间待同机位复验。[间接光下限](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3073) · [cool_fox 测试记录](https://github.com/DoubleGhosty/cool_fox/commit/98c33331274ad10461a2f8b0cbb6f30a32299160)

同一 `ACAA19E5` 构建以 `0` 和 `0.4` 做两轮开场短测。餐厅 8 秒前台统计分别为 17.88 与 17.63 FPS，P95 为 100.21 与 100.09 ms。两张相近餐厅画面中，天花板阴影选区的 8 位亮度中位数从 21.10 到 32.15，顶灯选区为 210.12 和 211.69。两张逆光画面的人物姿态和机位有差异，无法用来判断黑脸是否改善。继续使用默认关闭的配置采集材质输入，再做同机位画质对照。见 `repo-ambient-floor-20261130/opening-comparison.json`。

已适配 #3844 的固定循环次数分析。Series S 关闭 BVH 的开场日志确认三份环境 BRDF 像素着色器均实际绑定。对这三份着色器的 DXIL 逐行对照，六处循环上限由 128 改为原程序需要的 256 或 512，数据决定退出条件的循环仍使用原阶段上限。三份着色器均通过 DXIL 验证和宿主 PSO 创建。RTX 5060 Laptop 上的 256 × 256 FP16 离屏回读确认三张查找表的输出均有变化。游戏内暗部和帧率按同机位连续帧验收，离屏数据见 `p34-stage-capture-20261128/repo-brdf-loops-20261130/brdf-readback-metrics.json`。[环境 BRDF 循环修正](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3844)

同一诊断构建 `4520A378` 的两轮开场均记录了三份 BRDF 着色器的首次绑定，测试区间都在前台，进程以代码 0 退出。首次 DLSS 求值后第 25–33 秒的餐厅段，关闭和开启循环修正分别测得 4.13 和 13.88 FPS。关闭轮的一个同期统计窗口仍有每帧约 656 次绘制因宿主管线构建中而跳过。这两轮用于诊断启动阶段的管线就绪和曝光适应，见 `repo-brdf-loops-20261130/brdf-opening-cold-metrics.json`。

暖缓存复测按各自缓存键预编译同一份 3,047 条管线清单，两组均成功，游戏内餐厅测试窗口的待编译管线数为 0。关闭与开启修正的逆光段为 16.50 与 14.33 FPS，餐厅段为 21.62 与 17.12 FPS，餐厅 P95 为 66.93 与 100.07 ms。近似机位的逆光衣纹与墙板更容易辨认，餐厅近景变化较小。两轮开场采用反序启动，仍需重复并在完整路线量化帧率和画质。见 `repo-brdf-loops-20261130/brdf-opening-warm-metrics.json` 和 `brdf-opening-warm-contact.jpg`。

从两轮暖缓存开场日志提取的 2,297 份首次绑定着色器，在相同 Wave32 配置下均成功转译。切换固定循环分析后，只有上述三份 BRDF 着色器的转译结果有所不同。两轮实显采集均无断档，餐厅窗口内宿主提交分别为 22.00 和 18.12 FPS，与实显差异方向一致。复测应检查三份查找表的绘制频次、后续场景的 GPU 耗时与纹理流送，证据见 `repo-brdf-loops-20261130/brdf-opening-modules.txt`。

已适配 #3840 的纹理上传修正。上传时读取的描述符版本随提交回调和纹理工作线程回调一起保留。标题重写同一位置后，旧上传的完成通知不能把替换后的描述符标成已上传。3 项延迟发布测试通过，覆盖宿主槽为空及已有替换记录的情况。人物和货架重新入镜后的实显画面待同路线复测。[纹理描述符发布修正](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3840)

晚间以 `40a44728` 为基线的隔离构建 `29ED0618` 使用候选暖缓存跑到首次检查点。固定路线从开场近景至写入新存档共 868.41 秒，诊断平均为 16.94 FPS，一秒峰值 32 FPS，P50 为 50.12 ms，P95 为 99.95 ms。抓捕后至检查点前有 72 个后台显示帧，整段需复跑才能计入前台验收。室外步行样本为第 15198 帧至第 15581 帧前，36.12 秒全程前台，平均 10.60 FPS，P95 为 117.07 ms。该段纹理队列仍持续报显存不足，新纹理处于等待状态。SARC0015/v2 新写入后 10 秒内记录 298 个前台 3D 帧，随后以代码 0 正常退出。显卡和 Windows 事件日志均未记录设备丢失、驱动重置或分配失败。

第 2323 帧的开场人物仍出现明显黑脸，办公室近景可辨认脸部、头发与制服缝线。商店保留主机参考中的直射白斑。旧巷道模板在本轮命中的是室外平台，围网窄巷仍需补采。见 `p4-brdf-traced-candidate-262144-current-route-20261130-192755-320` 内的 `route-metrics.json`、`checkpoint-display.json` 与 `route-boundaries.csv`。

`e530c003` 防止旧 CPU 上传盖掉角色的 GPU 烘焙结果，并让放置纹理的 SRV 读到正确的宿主纹理。本机异常轮第 2412 帧，深度仍有两人的头部轮廓，脸部和右侧人物的上衣在 G-buffer 0 已发黑，见 `p34-stage-capture-20261128/opening-material-pso-ab-review.jpg`。WTF 的 `VICTORY_PRELUDE_RECHECK` 已覆盖延迟上传队列，下一步按异常帧追踪放置视图和同址异格式纹理的内容。`388714ee` 在 BVH 构建器运行时限制光追间接漫反射的亮度波动，当前关闭 BVH 的路线先验证间接光深度修正。匹配机位比较逆光人物和餐厅服务员的脸与衣物，商店以主机参考的直射高光为准。[烘焙与放置视图](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/e530c00340f7ecb3d8add5a19b369fa012e2ac42) · [光追间接光](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/388714eee163b8c6ce55224395069603f8a82092)

已适配 `e530c003` 中对 GPU 写入纹理的 mip 保留。用 256 × 256、9 级 mip 的 BC7 放置纹理复现旧行为时，驻留从第 2 级开始，标记 GPU 写入后请求第 0 级会替换原宿主副本。加上保护后，同一回归测试确认继续使用该宿主副本，普通 CPU 填充纹理仍会按请求补齐较高 mip。18 项资源测试通过。隔离的开场采集构建 `9244B90E` 已确认匹配 3,047 条预编译管线的缓存键，可对齐深度、G-buffer、压缩纹理的采样地址和此前的 GPU 写入。黑脸与这条 mip 路径的关系待实机确认。见 `p34-stage-capture-20261128/repo-baked-material-20261130` 下的测试日志及 `Measure-MaterialInputs.ps1`。

补齐缓冲区写入压缩放置纹理的路径。绘制先请求较小 mip 时，宿主纹理可能从第 2 级起建，游戏随后仍以原始第 0 级的尺寸和索引写入。现在在记录拷贝前准备完整的 mip 布局，在拷贝所在提交完成后更新采样视图。RTX 5060 Laptop 上通过游戏的命令列表和队列写入 256 × 256 BC7，第 0 级回读逐行字节一致。关闭这一步准备的隔离对照仍停留在第 2 级，提交拷贝前即触发断言。19 项资源测试通过，见 `repo-baked-material-20261130/compressed-bake-copy-tests.log` 和 `compressed-bake-test-without-preparation.log`。本改动对开场画面、帧率和显存的影响待固定机位实测。

采集轮 `p34-current-material-trace-20261130-201849-537` 记录到 111 个不同的 BC3 或 BC7 游戏内地址曾有宿主 GPU 写入。游戏窗口未进入前台，三次同帧回读均未触发，进程退出码为 0。已接入前台监控，待补采同帧的深度、G-buffer 与材质采样地址。

重新对齐上午两轮第 2412 帧，两帧均确认前台和帧编号。异常轮的右脸颊、右上衣采样区在 G-buffer 0 逐像素为 RGB 0，左侧白背心的 RGB 中位数为 218/208/196。正常参考轮同一部位留有肤色和衣纹，白背心中位数为 216/206/194。两轮构建和姿态有差异，采样用于定位极端无材质的区域。采集器现按已编号的宿主提交触发材质回读，失焦的回读可用于诊断，每个回读帧都对齐宿主提交记录并保留前台状态。合成输入验证了前台和失焦各能触发并正确标记。见 `repo-baked-material-20261130/opening-gbuffer-2412-regions.json`。

`VICTORY_BAKED_VIEWS=1` 候选从 `e530c003` 适配了缓冲区写入完整 BC3 或 BC7 mip 时，同步更新同址、同尺寸且已有宿主副本的压缩放置视图。候选复用同一次上传的压缩块，在原命令列表内写入各视图。RTX 5060 Laptop 的回归用 256 × 256 BC3 的 9 级纹理和同址 BC7 的 8 级视图，先只让 BC7 驻留第 2 级及以下，再通过游戏拷贝接口写入 BC3 第 0 级。BC7 第 0 级在宿主 GPU 的回读逐行与输入一致，共 20 项资源测试通过。部分区域拷贝、写入后才创建的视图、地址复用及长期显存占用仍需验证。开关默认关闭。隔离构建 `DFABE529` 两侧均识别同一缓存键中的 3,047 条预编译管线，可用 `Measure-MaterialInputs.ps1 -BakedViews off/on` 对照。见 `repo-baked-material-20261130/bc3-bc7-existing-views-tests.log`。[上游烘焙视图修正](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/e530c00340f7ecb3d8add5a19b369fa012e2ac42)

重新扫描已保存的逐帧命令，找到 26 条 BC3/BC7 目标拷贝记录，来源均为纹理子资源。`backlit-gbuffer-20261130-002040-640` 第 2341 帧的目标为两张 256 × 256 纹理，`p4-local-exposure-half-matched-20261130-062120-095` 第 2635 帧的目标为 128 × 128 的 BC3。已让直接纹理拷贝写入压缩放置纹理前也准备完整 mip 布局。将数据经独立 BC7 纹理写入从第 2 级驻留的目标，第 0 级原始字节回读一致，21 项资源测试通过。更新后的隔离构建 `738CC115` 在开关两侧均识别 3,047 条相同缓存键的预编译管线。此构建的命令清单会记录宿主源纹理格式、尺寸及两端子资源索引，定位哪些直接拷贝需要同步到采样视图。见 `repo-baked-material-20261130/compressed-guest-copy-sources.json` 和 `texture-bake-mip-zero-tests.log`。[D3D12 纹理拷贝规则](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12graphicscommandlist-copytextureregion)

`VICTORY_BAKED_VIEWS=1` 现覆盖纹理直拷。已驻留的同址视图需要更新时，先在原命令列表将写入后的 mip 拷入 GPU 暂存缓冲区，再按各视图的格式写入相同压缩块。RTX 5060 Laptop 上用独立 BC3 源通过游戏命令接口写入 BC3 目标，同址 BC7 视图的 mip 0 回读与原数据逐字节一致。22 项资源测试通过，见 `repo-baked-material-20261130/texture-bake-views-tests.log`。最新隔离构建 `EA4E0333` 在开关两侧识别同一缓存键下的 3,047 条预编译管线。前台对照仍需核实开场人物细节、暂存拷贝成本、地址复用及长路线的显存峰值。

两个历史人物帧中的直接拷贝分别有 18 和 8 条，各自在同一命令列表中记录。候选现在让同一列表复用容量足够的 GPU 暂存缓冲区，每次拷贝后恢复 COMMON 状态。扩容时旧缓冲区保留到列表执行完毕。RTX 5060 Laptop 上通过游戏命令接口在同一列表中写入两个不同尺寸的 mip，BC7 视图的两级结果均逐字节一致。23 项资源测试和 1 项缓冲区复用及扩容测试通过。隔离构建 `F7F8842F` 在开关两侧均识别 3,047 条已编译管线。见 `repo-baked-material-20261130/reuse-bake-staging-resource-tests.log` 和 `reuse-bake-staging-host-test.log`。

同址视图的烘焙结果现在跟随游戏页映射的生命周期。同址新视图和相邻页重映射保留当前结果，覆盖纹理的重映射使旧副本失效，已录制的命令继续持有自己的副本。下次访问重建宿主纹理并从驻留的最高精度 mip 上传，完成后再更新描述符。RTX 5060 Laptop 的回归覆盖缓冲区写入、纹理直拷、映射失效及从第 2 级请求触发新副本上传。23 项资源测试与 1 项映射范围测试通过。隔离构建 `717F5B66` 的开关两侧识别同一缓存键下的 3,047 条已编译管线，采集分析会分别标记原始 GPU 写入和同步给视图的写入。见 `repo-baked-material-20261130/remapped-bake-views-resource-tests.log` 和 `remapped-bake-views-texback-tests.log`。

开场异常第 2412 帧，间接光校正输出和灯光合成的 `s0+1008` 输入全图逐字一致。G-buffer 已发黑的右脸颊仍收到非零间接光，右脸颊和上衣在灯光合成后的 720p 输入已经明显暗于左侧白背心。右脸颊线性亮度中位数在 DLSS 前后分别为 0.00986 和 0.00867，上衣为 0.01088 和 0.01088。另一灯光输入 `s0+456` 与 `6fad2980c2774c90` 输出逐字一致，所选人物区域在这一过程中与帧统计输出完全相同。该帧优先排查材质输入。室外平台第 18166 帧的 69,182 个近黑选定像素在禁用局部曝光后仍有 94.95% 低于或等于 10 位亮度 32。平台与铁丝网窄巷须分别测。证据见 `repo-baked-material-20261130/backlit-2412-surface-stages.json` 与 `paired-exposure-near-black.json`。

11 月 30 日 21:49 核对，VIctory-NVIDIA 的 `main` 和最新正式版仍为 `41adb551` 与 `v2026.11.29.05`。未合并的 #3976 使用 GPU 缓冲区传递不同格式族的压缩块，与本候选的直拷实现方向一致。#3979 给其他候选的直接拷贝增加格式族校验。#3848 针对 8 GB 机器的纹理排队和驱逐计数不一致，与本机室外队列持续无余量值得对照。#3958 的提交准备时间有局部下降，作者提供的长帧分布尚有波动。先完成当前隔离开关对照。[正式版](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.29.05) · [跨格式缓冲拷贝](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3976) · [直接拷贝格式检查](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3979) · [8 GB 纹理驱逐](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3848) · [提交刷新](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3958)

`p34-bake-views-off-20261130-214442-353` 的窗口进入前台，但隔离构建 `717F5B66` 的源码同步遗漏了实显帧编号探针，三个回读未触发。进程以代码 0 退出。诊断构建 `7E147E09` 恢复了该探针，并在启动前检查二进制是否包含探针。两组均识别缓存键 `326d5cdb2b9b0cb0` 下的 3,047 条预编译管线。

`p34-bake-views-off-20261130-215528-820` 和 `p34-bake-views-on-20261130-215730-349` 使用同一诊断构建、预热缓存与隔离存档，仅切换烘焙视图同步。每组完成三次前台同帧抓取，均正常退出。六张输出中都能辨认人物面部与衣物，三张抓到 G-buffer 0 的帧均未重现第 2412 帧的全黑面部区域。开启轮的两次同步分别发生在第 2195 与 2670 帧，对应的游戏地址与宿主对象均未在该轮三个采样帧的命令清单中找到。先保留为实验开关，继续追踪能重现异常的画面。

关闭与开启轮的逆光六秒窗口分别为 9.50 和 16.67 FPS，P95 分别为 250.88 和 116.43 ms。餐厅五秒窗口分别为 14.60 和 17.20 FPS，P95 分别为 116.90 和 99.65 ms。整卡显存峰值分别为 6,916 和 7,340 MiB。两个时间窗口含 GPU 回读，且人物姿态与启动时序存在差异，需无回读的长路线重复测量才能判断开关的帧率与显存影响。见 `repo-baked-material-20261130/bake-views-opening-metrics.json` 和 `live-bake-views-review.jpg`。

复核 #3848 时，`p4-brdf-traced-candidate-262144-current-route-20261130-192755-320` 的室外步行段七次统计中，纹理队列均超过流送准入线 33–72 MiB。该段渲染目标预留已归零，游戏拷贝临时缓冲区预留为 7–12 MiB。扣除两项预留后，七次仍超出 26–62 MiB。世界载入早期则有仅因预留计数越线的样本。现有 WTF 清理路径会计入两项预留，室外和启动期的纹理流送需分别诊断。见 `repo-baked-material-20261130/queue-budget-3848-outdoor.json`。[上游纹理驱逐提案](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3848)

cool_fox #177 的室外驾驶报告中，待建 PSO 为 0，慢帧纹理准备约 50–70 ms，维护者从日志指出可能存在驱逐后反复上传。本机用同一室外步行日志复核，七次采样的待建 PSO 也为 0，提交准备为 33.7–47.1 ms，纹理准备仅为 1.4–1.8 ms。两份报告覆盖不同场景和设备，本机该段的纹理压力主要表现为队列无余量。见 `repo-baked-material-20261130/outdoor-cool-fox-177-review.json`。[cool_fox #177](https://github.com/DoubleGhosty/cool_fox/issues/177)

22:03 再查，官方主线和正式版仍为 `41adb551` 与 `v2026.11.29.05`。未合并的 #3809 在 RTX 5080、Series X、原生 1440p、关闭帧生成的静止机位，把两轮帧率中位数从 30.9／30.1 提到 36.4／34.2。它同时启用提交阶段重叠、显存拷贝比较和描述符表去重，需先核对 WTF 的现有实现，再逐项测移动路线的提交耗时和 P95。#3780 记录到 3D 和立方体纹理等待上传时绑定空视图。WTF 的 `neutral_for` 也只给 2D 和 2D 数组提供备用纹理，可先记录阴影异常帧实际绑定的空视图及其恢复时间。#3994 针对上游每秒清理上传暂存缓冲区引发的反复分配，当前 WTF 无此定时 `send::trim` 路径。[提交开关](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3809) · [纹理备用视图](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3780) · [上传暂存缓冲区](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3994)

22:54 核对，VIctory-NVIDIA 主线更新到 `c71899d9`，正式版 `v2026.11.30.01` 包含默认关闭的 DXR 1.1、粒子光照图集修正和 3D／立方体备用纹理。上游在 RTX 5070、Series X、原生 1440p 报告关闭光追约 17.5–18.4 FPS，开启 DXR 约 9–10 FPS。#3874 修复关闭光追结构构建器时阴影中的亮点网格，按该异常的机位对照。#3896 的两个程序 `2561af9577c47289` 和 `c06aa62112ffba4c` 在 WTF 完整路线第 2288 帧均首次绑定。用隔离构建 `7C2C7532` 独立翻译确认 WTF 已对两份程序选择本地 Wave32，DXIL 验证及实际 PSO 创建均通过。室内 GPU 通道耗时需实显对照。见 `repo-baked-material-20261130/upstream-3896-local-wave-check.log`。[VIctory-NVIDIA 正式版](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.30.01) · [图集程序](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3896) · [阴影亮点](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3874)

独立的 cool_fox 主线更新到 `164e130f`，正式版为 `v2026.11.30.01`。#166 用已分配纹理块中的空档继续流送，在 RTX 5060 8 GB、Series S、Proton 上报告恢复监舍制服印花、脸部及墙面纹理。使用 16 MiB 块时两个样本帧耗时为 93／101 ms，关闭空档复用时为 84／99 ms。该组有四个制服材质槽读零的回放，适合参考 WTF 的新纹理准入；Windows D3D12 上须核对分配期间是否新建块、实际驻留和长帧。#165 的线性小纹理重叠判定可结合 WTF 已有修正对照。[cool_fox 正式版](https://github.com/DoubleGhosty/cool_fox/releases/tag/v2026.11.30.01) · [纹理块复用](https://github.com/DoubleGhosty/cool_fox/pull/166) · [线性纹理](https://github.com/DoubleGhosty/cool_fox/pull/165)

WTF 已能在预算回升后恢复挂起的纹理。开场 `p34-bake-views-off-20261130-215528-820` 的无余量统计中，有一次待处理队列含 1,092 张已有宿主副本的纹理。现有准入只认可当前槽已有同一记录，候选 `VICTORY_REUSE_RESIDENT_TEXTURES=1` 也允许新槽使用同址且描述完全匹配的已有完整副本。它沿用原暂存预算，持有该副本直到命令列表完成，并按原记录键发布新视图。候选仅适用于包含全部 mip 的常规分配，测试时关闭烘焙视图同步。24 项资源测试通过，隔离构建 `7C2C7532` 在开关两侧均识别原缓存键的 3,047 条管线。开场实机对照使用 `repo-baked-material-20261130/Measure-MaterialInputs.ps1 -ResidentTextures off/on`，该开关默认关闭。围网窄巷的实测按用户要求暂缓。

从 cool_fox #166 适配显存满载时的纹理池空档。`VICTORY_FILL_FREE_PIECES=1` 允许完整映射的放置纹理从已有活跃块中取空间，沿用显存准入线和暂存预算。取空间时按 D3D12 返回的分配大小与对齐要求，在同一锁内完成查找和保留。只选已有纹理且早于在途提交的块。没有合适空档时，纹理回到等待队列并保留重试资格。GPU 上传完成后按原描述符记录发布视图。`VICTORY_TEXTURE_BLOCK_MB` 可单独测试 16 MiB，默认 64 MiB，按字节保持备用块限额。[cool_fox #166](https://github.com/DoubleGhosty/cool_fox/pull/166)

两种块大小各通过 8 项池测试及 25 项资源测试，新增的 256 × 256 BC7 放置纹理在两种大小下均完成 D3D12 写入和逐行字节回读。隔离构建 `0B16B740` 的关闭／64 MiB、开启／64 MiB 和开启／16 MiB 三组均识别缓存键 `326d5cdb2b9b0cb0` 的 3,047 条预编译管线。`Measure-MaterialInputs.ps1 -FreePieces off/on -TextureBlockMiB 64/16` 固定 Series S、DLSS Quality、Streamline 标准呈现及关闭帧生成，三组配置已核对。比较前两组衡量纹理准入，比较后两组衡量块大小。游戏内纹理恢复、P95 和显存峰值待同机位复测。构建、回读及缓存日志在 `repo-baked-material-20261130/free-pool-*`。

补测游戏描述符到 GPU 视图的完整流送路径。无窗口 D3D12 测试将纹理准入上限设为 0 MiB，以复现无余量分支。旧实现中，内容未变化的常驻纹理在新空槽处只安排普通视图更新，提交完成后仍保留空槽。修正后沿用延迟上传的视图发布规则，且用原描述符记录键防止覆盖新记录。测试确认提交前槽尚未发布，完成后常驻材质的新槽指向原 GPU 纹理。开启空档复用时，新分配的 64 × 64 RGBA8 材质也发布，GPU 回读逐行一致，纹理池总大小相同。关闭／64 MiB、开启／64 MiB、开启／16 MiB、开启／16 MiB 加异步预上传四组通过，旧记录防覆盖回归另通过。见 `free-pool-streaming-before-flip-fix.log`、`free-pool-streaming-after-flip-fix-*` 与 `free-pool-streaming-stale-key.log`。

实机 A/B 入口已更新到隔离构建 `2D2F19B8`。三组各识别 `326d5cdb2b9b0cb0` 下的 3,047 条预编译管线。无窗口回读覆盖合成材质，实显路线中的纹理恢复、黑影及 15–25 FPS 平均和 30 FPS 峰值仍待验证。见 `build-free-pool-streaming-flip-fix.log` 和 `free-pool-streaming-cache-*`。

16 MiB 基线在关闭空档复用时启动约 10 秒后退出，D3D12 录制预上传命令返回 `E_INVALIDARG`。调试层复测确认，命令列表向独立分配的纹理录制了别名屏障。WTF 适配 VIctory-NVIDIA 的修复，在提交前预上传和常规上传两处均用纹理池的分配记录识别可别名资源。诊断证据见 `p34-free-pool-off-16-20261130-233127-077` 与 `p34-free-pool-off-16-debug-20261130-233300-226` 的 `crash.log`。[上游别名屏障修复](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/cc3b4655d2ca7ee0ea3dcb70f220cf8556100411)

修复后的 `E2FA9846` 隔离构建采用 16 MiB 纹理块、同一暖缓存和存档副本。两轮均使用 Series S、1280 × 720 → 1920 × 1080 DLSS Quality、关闭帧生成，完成开场和监舍截帧并以代码 0 退出。空档复用关闭／开启的监舍 3 秒前台样本为 18.00／18.67 FPS，P95 为 83.40／67.04 ms，一秒峰值均为 20 FPS。开场背光 6 秒样本为 3.33／12.67 FPS，P95 为 733.62／150.44 ms。餐馆 5 秒样本为 16.60／15.40 FPS，P95 为 100.55／101.14 ms。关闭组在餐馆取样结束后、进入监舍前失焦约 7 秒，三个计时窗口均在前台。开场两轮的加载时序和 GPU 回读可影响短窗口的帧时间。

开启组日志至少记录 12,000 次从已有纹理块取空档的准入操作。采样到的整卡显存峰值从 7,390 增至 7,518 MiB，系统提交余量从最低 3,307 降至 2,707 MiB。两轮监舍的制服印花、墙面和头发都可辨认，未观察到该镜头的阴影或纹理有明确改善。空档复用继续作为实验开关。两轮目录为 `p34-free-pool-alias-off-16-20261130-234151-223` 和 `p34-free-pool-alias-on-16-20261130-234454-503`。帧时间、内存和截帧索引见 `repo-baked-material-20261130/free-pool-placed-alias-cell-metrics.json`。开启 D3D12 调试层的无窗口回归通过，覆盖过期驻留纹理的池标识、普通回读缓冲的分类和上传后逐行字节校验，见 `free-pool-placed-alias-d3d12-test.log`。

复核关闭组第 2399 帧，深度仍有完整头部轮廓，花纹衬衫人物的脸颊选区在基础色附件的 640 × 360 回读预览中有 98.05% 像素为纯黑，同帧衬衫花纹清楚。开启组第 2453 帧的同一人物在另一姿态下脸颊基础色中位数为 RGB (149, 91, 72)。两轮七份含固定光照槽记录的命令清单里，共 587 条记录持有宿主资源，其中包含立方体视图。该结果指向第 2399 帧的材质通道，姿态和纹理就绪时序有差异，无法量化开关对黑脸的影响。见 `repo-baked-material-20261130/backlit-2399-vs-2453-stage-review.json`。

`VICTORY_LIST_SLOTS` 的人物材质清单现记录命令录制时宿主槽持有的纹理对象、尺寸、格式、mip 数和该对象是否为占位纹理或当前客体记录对应的副本。启用 D3D12 调试层的回归验证了空槽、实际副本和 1 × 1 占位三种状态。隔离构建 `D2DB3439` 在 `p34-backlit-material-bindings-off-16-20261201-001327-198` 取得四次前台回读并正常退出。第 2244 帧可见人物基础色，部分材质记录却仍指向低精度副本。例如槽 54712 对应客体视图的完整 512 × 1024 数据已映射，宿主槽仍持有 64 × 128 纹理。当时较高精度版本仍在队列等待。清单包含材质记录中可能用作索引的数值，需核对着色器实际取样及精度回升时间。该轮没有复现第 2399 帧的全黑脸颊。见 `capture-20261201-001327-133/gbuffer-bound-materials.json` 和 `material-bound-resource-test.log`。

`VICTORY_MIP_PRIORITY=1` 候选仅在常规纹理流送有显存余量时，优先处理部分已经到期的高精度请求。要求宿主槽保留的是同一地址、资源描述及视图类型的旧 2D 纹理，新视图请求更高分辨率的 mip。每次最多占用八分之一的队列名额且不超过 64 个，沿用映射检查、上传预算和完成后的描述符版本核对。50 项宿主描述符测试通过，覆盖同纹理识别、名额限制、预算恢复后重排和槽位重写。隔离诊断构建为 `FB1894DD`。实显对照时以 `Measure-MaterialInputs.ps1 -FreePieces off -TextureBlockMiB 16 -BoundMaterials -MipPriority off/on` 固定其余设置。

`FB1894DD` 的开关短对照均正常退出。六秒开场窗口为 3.00／12.17 FPS，五秒餐馆窗口为 7.00／15.20 FPS。首轮采集过滤了描述符模块的 INFO 日志，无法核对调度是否触发。两轮镜头进度也有差异，帧率差暂不归因。恢复日志后，构建 `49CE07C6` 在空档复用已经开启的常规纹理流送中也允许按优先顺序检查，实际分配继续受现有显存准入规则约束。`p34-mip-priority-pool-on-20261201-003943-107` 确认至少 4,105 次优先选中，另记录至少 5,500 次使用已有纹理块空档的准入操作。两项为各自累计计数，无法直接关联同一次上传。该轮进入画面前失焦约 4 秒，两个计时窗口均保持前台，平均分别为 7.17 与 14.80 FPS，整卡显存峰值 7,204 MiB，进程以代码 0 退出。候选默认关闭。开关能否提前发布目标材质、改善清晰度和满足全路线帧率，需由同构建同机位的发布时间与实显画面对照确认。证据见 `mip-priority-short-metrics.json` 和 `mip-priority-pool-logged-metrics.json`。

构建 `FEFC4955` 的 `VICTORY_MIP_TRACE=1` 对固定抽样槽记录升 mip 请求、待上传发布和宿主视图发布。按堆、槽、描述符记录键配对，核对上传回调或已完成的提交编号及绑定纹理尺寸。即时镜像另记，不计为 GPU 上传后发布。55 项宿主描述符测试通过。两轮固定 16 MiB 纹理块、空档复用开启、同一缓存及隔离存档，先开启再关闭优先调度。保持 720p → 1080p DLSS Quality、关闭帧生成，采集前台显示帧和日志，关闭 GPU 回读和逐 draw 抓取。两轮均正常退出。

首次 DLSS 后前 25 秒，关闭与开启组各抽到 28 次升 mip 请求，10 秒内确认上传后发布且尺寸达标的分别为 8 与 18 次。已确认样本的延迟中位数为 115.10 与 839.09 ms，两组按游戏帧计的中位数均为 3 帧。严格按客体地址、槽、尺寸、格式与前后 mip 匹配时，这个窗口没有可直接配对的请求。最相近的餐馆前台画面为关闭组第 2559 帧、开启组第 2410 帧，两张都可辨认脸和卫衣纹理，开启组的墙上告示没有变清晰。

两轮开场 6 秒前台窗为 12.33／3.33 FPS，餐馆 5 秒窗为 14.80／3.60 FPS（关闭／开启）。开场的宿主 Present 调用中位数为 1.02／0.97 ms，调用开始的间隔中位数为 74.34／305.16 ms。两轮最低系统提交余量为 4,162／491 MiB，整体负载和镜头进度有差异。候选继续默认关闭，下一次性能对照先对齐系统内存及管线状态。记录见 `mip-publication-comparison.json`、`mip-publication-pose-matches.json` 和 `mip-publication-present-timing.json`。

从同两轮汇总日志复核首次 DLSS 后 30 秒。关闭／开启组的待建 PSO 中位数为 38／812，因管线仍在构建而跳过的 draw 为每帧 0.7／211.0 次（只统计含该条记录的窗口）。GPU 队列空档的窗口中位数为 33.1／262.6 ms，提交线程处于工作区间时的空档为 29.6／64.7 ms。上述计数按各自的日志汇总窗口计算，覆盖范围不同。开启组启动的主要增量来自 GPU 等待新命令的区间，提交内的录制、PSO 等待和分页仍需分开计量。两轮已有的已用清单均含缓存种子的 3,047 个键，关闭组另记录 3 个键。见 `opening-stage-bottleneck.json`。后续预热沿用已验证的采样器缓存策略。

用 `FEFC4955` 对关闭组缓存的隔离副本执行 `warm --again --used --jobs 2`。在 455 秒内重新创建全部 3,050 个已用 PSO，无拒绝或子进程异常退出。测得 205 条仍需至少一秒，旧慢管线名单中的 200 条这次低于一秒。最新名单单独留作队列对照。预热记录见 `warm-publication-psos-20261201-010328/rewarm.log` 和 `publication-slow-refreshed.json`。

将 `known-pipelines.bin` 改为有界缓冲读取。预热子进程跳过自己未请求的记录，选中记录仍按调用顺序创建；遇到尾部残缺记录仍停在上一条完整记录。配套两项测试通过。同目录的无窗口对照两次扫描共 88,567 条目录记录时，峰值提交占用由 147.57–148.79 MiB 降到 97.41–104.34 MiB。旧构建和候选 `72B11C84` 分别成功创建同一组 8 条真实 PSO，工作集和创建时间有离群样本。见 `book-scan-20261201-011351/metrics.json`。

使用重新预热的隔离副本重跑 `p34-mip-rewarmed-on-20261201-011444-876`。该轮沿用 `FEFC4955`、16 MiB 纹理块和升 mip 优先候选。首次 DLSS 后连续 37 秒均在前台，3D 实显平均 17.16 FPS，P95 为 116.18 ms，一秒峰值 29 FPS。开场逆光 6 秒为 17.33 FPS，餐馆 5 秒为 21.20 FPS。前 30 秒的六个统计窗口均无待建 PSO，录制线程的管线等待均报 0。该区间最低系统提交余量为 4,983 MiB，两轮的系统内存状态和镜头时序有差异。进程以代码 0 退出，完整检查点路线尚待复测。见 `rewarmed-opening-37s.json`、`rewarmed-opening-metrics.json` 和 `opening-stage-bottleneck.json`。

12 月 1 日远程复核，VIctory-NVIDIA 主线和热修 `v2026.11.30.02` 均指向 `84bd61e2`，比上一版沿主线多 16 次提交。热修发布说明中的 RTX 5070 路线为 Series X、原生 1440p，报告约 16–18 FPS。独立的 cool_fox 主线和发布版仍在 `164e130f`，新增 4 GB 启动参数以及 DirectStorage 等接口。4 GB 启动参数调整了常量缓冲和纹理预算，发布版未提供本机 Series S 720p → 1080p、关闭帧生成的对照数据。[VIctory-NVIDIA 主线](https://github.com/trustno1-coder/VIctory-NVIDIA/compare/c71899d9e862e1f3b1383f78b7f5cc42a2c2a9cf...84bd61e2c73e84933796bf8ede1a3343e64b26b1) · [VIctory-NVIDIA 热修](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.30.02) · [cool_fox 发布版](https://github.com/DoubleGhosty/cool_fox/releases/tag/v2026.11.30.01)

VIctory-NVIDIA #3750 修复驱逐时遇到忙碌槽或新视图仍释放当前纹理的情况。WTF 现有同步清理只收走已经没有描述符或命令列表引用的副本，沿用现有路径，继续用同机位跟踪流送空槽。#4005 的 512 MiB 显存余量可用于分析 8 GiB 设备的预算耗尽，需要同时测纹理重新入镜和分配失败。上游最新默认配置撤回 #3838 回写分组，因为出现了面部和头发变形。本机使用的是较早的 `VICTORY_WC_NO_BACK=1` 路径，应用的门槛为 1 MiB，可单独验证角色异常。全量等待 PSO 会把缺画改成长帧，目前沿用预热及关键管线优先策略。[纹理驱逐](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3750) · [显存余量](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4005) · [回写回退](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/78978f867b0d0c8d72d239cdc319d5b9a338c15c) · [管线等待](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/661241550cbbe48c2ea1dd6ec32dcb5ede3e7824)

另两条主线更新修正了原生 1440p 随显示器宽高比变形，以及源码启动器的着色器预加载缓存键。WTF 的对照固定 16:9 和 1080p 输出，继续用明确指定的隔离缓存验证转译版本及设置。上游会清理默认目录里的旧版本着色器缓存，测试配置继续使用项目外的独立缓存路径。[宽屏修复](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/cbb4fe61b9509e806994251d7f04e5758f37f0a1) · [启动器缓存键](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/84bd61e2c73e84933796bf8ede1a3343e64b26b1) · [旧版本缓存处理](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/5baad7e316f2257de8b490566327aec4aa046c4d)

已适配 #4003 的打包颜色写入。四个通道来自同一个按位拼装的 32 位值时，以整数写入目标，避免浮点处理改变原始位。本机 9 项纹理着色器测试通过，合成的 `0x7f800001` 经 GPU 回读逐位一致，旧构建也通过该合成输入。从本机管线目录提取的游戏 TAA 程序 `b2b1ea29bc3987db` 在新旧构建均通过 DXIL 验证和 D3D12 PSO 创建。反汇编确认只把该程序五处纹理写入中的两处改为整数。对应 PSO `84e1e27e5ca5cf13dbacc6c5134d63bd` 未进入当前 DLSS 路线的已用清单。候选构建为 `C7F8A0AA`，在隔离目录保存。回归日志见 `upstream-4003-final-size-tests.log` 和 `upstream-4003-runtime`。该改动涉及开场卫衣黑斑，路线中的阴影过暗仍按原始光照和材质通道测试。[打包颜色写入](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4003)

对保存的 2,297 个开场着色器做批量转译。两版均能转译全量样本，2,263 个输出吻合，变化的 34 个计算程序均通过 DXIL 验证和本机宿主 PSO 创建，其中包括路线实际绑定的粒子光照图集程序 `2561af9577c47289` 和 `c06aa62112ffba4c`。候选仍需核对实显画面和帧时间。新转译使用不同的缓存指纹，前台 A/B 前需分别预热两组缓存。见 `upstream-4003-runtime/route-code-comparison.json` 与 `upstream-4003-runtime/final/changed-route-validate.log`。

复核第 2321 与 2412 帧的命令清单，两条粒子光照图集程序各记录到一张 1,024 × 1,024 的 `R32_UINT` UAV，与整数写入匹配。使用同一已用清单在新指纹 `963368b66597c2ce` 下完成 3,050 条 PSO 的预热，耗时 417 秒，无拒绝或子进程异常退出。具有 Present 及桌面帧对齐采集的构建 `C180E0D0` 读取同一指纹。证据见 `upstream-4003-runtime/atlas-uav-captures.json` 和 `upstream-4003-runtime/warm-c7f8-20261201-013943-565/rewarm.log`。

`C180E0D0` 以 `VICTORY_AMBIENT_FLOOR=0.4`、`0` 的顺序采集开场和监舍，共用预热副本、Series S 隔离存档和 720p → 1080p DLSS Quality，关闭帧生成及 GPU 回读。两轮的计时区间均在前台并正常退出。从首次 DLSS 起 37 秒，`0.4`／`0` 两轮实显为 3.32／14.00 FPS，监舍匹配段为 13.58／17.87 FPS。前 30 秒待建 PSO 中位数为 847／47，且两轮当时各自在创建应用管线库。画质和帧率不据此判定光照开关的影响。见 `packed-shadow-floor-ab.json`。

从正常关闭的 `0` 轮复制游戏实际生成的 25,647,714 字节应用管线库及同一缓存，将 `0.4` 复跑在独立目录 `p4-packed-shadow-0p4-20261201-015336-821`。该轮前 30 秒各采样中待建 PSO 为 0，开场 37 秒共 644 个前台 3D 实显帧，平均 17.41 FPS、一秒峰值 30 FPS、P95 101.08 ms。逆光 6 秒为 17.67 FPS，餐馆 5 秒为 19.00 FPS。启动后 85.64 秒首次调用 DLSS，约 99.6 秒的第 2427 帧可辨认人物和 3D 场景。整卡显存峰值 7,479 MiB，首个 DLSS 后 30 秒内最低系统提交余量 526 MiB，正常退出。仅离线创建 PSO 的种子尚无应用管线库，两种暖缓存状态分别记录。见 `packed-shadow-appwarm-metrics.json`。

在最接近的逆光机位，第 2383／2427 帧的背光脸颊亮度中位数为 49.55／53.12，卫衣暗部为 27.79／28.79，窗外固定区域由 151.38 升至 222.57。餐馆第 2656／2744 帧的背光脸颊为 44.37／45.73。亮度为 8 位实显亮度，两个应用管线库状态有差异。当前样本没有证明 `0.4` 稳定恢复阴影材质，继续作为实验值。对照图像索引和统计见 `packed-shadow-appwarm-pose-matches.json` 与 `packed-shadow-appwarm-rois.json`。

`p34-packed-appwarm-route-20261201-020044-564` 复用同一应用管线库，以 `C180E0D0` 关闭间接光下限和 mip 跟踪，沿固定路线实走到首个检查点。Series S、720p → 1080p DLSS Quality、Streamline 标准呈现及关闭帧生成均由日志和实显验证。889.31 秒的前台 3D 实显平均 19.44 FPS，一秒峰值 32 FPS，P50／P95 为 49.87／99.84 ms。只计同一间隔有 draw 和 DLSS 求值的显示帧时为 17.14 FPS。八个现场截图通过帧号、屏幕时间及宿主提交对齐，全程无失焦、设备移除或分配失败，Windows 稳定性事件查询为空，正常关窗退出。检查点新写入隔离存档的 `SARC0015/v2` 数据、头部与 manifest，写入后 10 秒记录到 291 个前台 3D 帧。见该轮 `route-results.json`、`route-boundaries.csv`、`checkpoint-display.json` 和 `isolated-checkpoint-hashes.json`。

第 18059 帧是翻栏后有跑步提示的前台实显，第 18464 帧可见首个抓捕警员进入画面。两者之间 40.72 秒内有 405 个 3D 实显帧，平均 9.946 FPS，P95 133.66 ms。P95 达标，平均值低于 10 FPS。路线峰值及整段平均达标，整体帧率门槛仍未通过。整轮显存峰值 7,826 MiB，进程 DXGI 本地使用量峰值 6,960 MiB，系统提交余量最低 347 MiB。室外进程本地使用超过同一时刻的预算最多 286 MiB。室外提交准备中位数为 93.90 ms，其中刷新 22.25 ms，先前同路线 10.60 FPS 样本的对应值为 92.60 和 18.30 ms。两轮室外待建 PSO 中位数均为 0。约 2,573 次/帧的已关闭 BVH 调用是诊断统计中主要的固定跳过原因。见该轮 `outdoor-submission-comparison.json` 和 `outdoor-drop-causes.json`。

该轮保留了逆光双人、手机、监舍、商店和室外各三个相邻截图。第 2324、2333、2342 帧的双人面部和衣料可以辨认，手机和监舍样本仍有较暗区域。商店连续帧保留直射高光。室外第 18059、18066、18073 帧的树荫与背光衣物仍很暗，商店的精确对照机位待补采。另从旧第 2399 帧逐条核对实际渲染目标顺序，脸颊区域的底色有 151／154 个像素为零，同一区域的第三个颜色附件 154／154 为零，深度有数据。另一姿态的第 2453 帧，底色和第三个附件均非零。后续优先追踪黑脸时的材质写入。见该轮 `continuous-scene-samples.jpg`，以及 `repo-baked-material-20261130/material-black-cheek-attachment-trace.json` 和 `repo-baked-material-20261130/material-gbuffer-render-target-order.json`。

诊断构建把已关闭 BVH 的固定跳过原因记入单独的原子计数器，按原频率汇总并保留抓帧时的逐条输出。四线程测试确认 4,096 次计数正确汇总及清零，隔离发行构建 `B19F7420` 识别原指纹及 3,050 条预编译记录。采集入口 `Measure-ToneLutDisplay.ps1 -PackedBaseline -PackedRuntime drop-counters` 使用同一缓存、存档和路线。见 `disabled-builder-count-test.log`、`disabled-builder-count-build.log` 与 `disabled-builder-count-cache-check.log`。

`p34-packed-drop-counters-route-20261201-023038-274` 以 `B19F7420` 复跑同一前台路线。875.05 秒内 3D 实显平均 16.03 FPS、一秒峰值 33 FPS、P95 为 100.27 ms。翻栏后首个步行提示的第 14590 帧到首个警员进入画面的第 14990 帧之间，平均 10.31 FPS、P95 为 133.33 ms，两个实显帧率门槛均通过。只计区间有 draw 和 DLSS 求值的显示帧时，整段为 15.14 FPS，室外为 9.69 FPS。新写入检查点后的 10 秒实显 295 帧，正常退出，Windows 稳定性查询无事件。整卡显存最高 7,826 MiB，进程 DXGI 本地用量最高 7,188 MiB。室外提交准备和刷新的中位数为 93.30／18.55 ms，上一轮为 93.90／22.25 ms。两轮的开场管线就绪和运行时内存状态有差异。见该轮 `route-results.json`、`outdoor-boundaries.jpg` 和 `outdoor-submission-comparison.json`。

该轮约 112.2 秒时的第 2325 帧可辨认 Lucia 的脸和衣料，符合暖启动时间上限。更早的逆光双人镜头可见白雾和低细节人物，室外连续帧中的背光卫衣和树荫仍缺细节。见 `opening-startup-samples.jpg` 和 `outdoor-boundaries.jpg`。目前只有 `B19F7420` 一轮通过完整路线的两个实显帧率门槛，阴影和冷启动仍须复验。

`d7c2d8a7` 将 NVIDIA 受限堆的动态描述符从 262,144 提到 393,216。WTF 的 `p4-sdr-release-r1-20261130-145903-797` 室外日志记录过一笔 178 槽的动态表分配失败。WTF 已为受限堆加入 `VICTORY_DYNAMIC_SLOTS` 试验覆盖，默认保留 262,144，描述符模块的 49 项测试均通过。固定同一构建对照 262,144 与 393,216，记录动态表分配失败、常驻视图超出范围和流送后纹理完整性。将动态槽提到 393,216 时，受限堆留给常驻视图的槽位从 737,855 降到 606,783。[上游描述符提交](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/d7c2d8a7f549cba85e21d3adbb84479661968c02)

12 月 1 日再次核对，VIctory-NVIDIA 主线与热修 `v2026.11.30.03` 均指向 `e1251c31`，比 `84bd61e2` 多 3 次提交，改动仅涉及 `victory play` 的缓存迁移和预加载。升级时保留游戏记录的管线与着色器清单。关闭帧生成时也会在首次启动或只有清单而没有编译产物时预加载。上游在 RTX 5070、Series X、原生 1440p 预编译 1,853 条管线用时 125 秒，后续路线约 15–18 FPS。WTF 已通过隔离缓存和 `warm --used` 预编译。启动时出现同类症状需核对当前指纹下的实际覆盖率及开场待建管线，评估时计入预编译用时。[热修说明](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.30.03) · [提交对比](https://github.com/trustno1-coder/VIctory-NVIDIA/compare/84bd61e2c73e84933796bf8ede1a3343e64b26b1...e1251c3199465565147711887351d80359162bb0)

独立的 cool_fox 主线和发布版仍指向 `164e130f`，与上次核对一致。4 GB 启动器改动中，1,024 MiB 渲染目标预留可以作为 WTF 纹理队列的单变量候选。WTF 已使用同一大块写合并回写策略，仍以本机的 720p → 1080p DLSS Quality 及关闭帧生成验收。已适配的纹理块空档复用有本机连续帧与显存数据，见上文 16 MiB 对照。[cool_fox 发布版](https://github.com/DoubleGhosty/cool_fox/releases/tag/v2026.11.30.01) · [4 GB 启动器改动](https://github.com/DoubleGhosty/cool_fox/commit/bb070ded0f47d21d27978da792a46ca672b56bc3)

再查两个远端的主线和标签，VIctory-NVIDIA 仍为 `e1251c31`（`v2026.11.30.03`），独立 cool_fox 仍为 `164e130f`（`v2026.11.30.01`）。VIctory-NVIDIA #4535 把空缓存首跑的全局黑影追溯到 PSO 等待策略 #2580，正式版已经回退该策略，WTF 也没有对应路径。#4535 另提出按视线中的表面亮度限制近处雾光，可用于排查雾遮住的细节。WTF 的暖缓存平台样本仍有背光材质过暗，继续按同帧延迟光照写入定位。#4548 的逐 draw 深度状态复核已存在于 WTF，#4567 指出的右移后消去掩码的规则未进入本地转译器。cool_fox #190 仍是独立的 Windows 页映射合并候选，RTX 4060 Laptop 的合并次数和监舍纸张光照对照见上文。[间接光回归](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/3fa588eb7e7f105ccdba4688e535f7057ba4c2ff) · [雾光](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4535) · [深度状态](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4548) · [头发](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4567) · [页映射合并](https://github.com/DoubleGhosty/cool_fox/pull/190)

从 VIctory-NVIDIA #4571 适配 `VICTORY_ASK_ONCE_GAP_KB=512`。它收紧每次提交中稀疏缓冲区间的扫描合并距离，保留原有的分批查询、锁和未覆盖区间回退处理。未设置时继续使用 8 MiB。默认和 512 KiB 环境各通过 37 项写监视测试，新增用例确认两端区间和中间延迟访问的脏页都能被发现。上游合成提交中的准备耗时降低 7.77–10.43 ms。WTF 最新室外固定段提交线程本项开销中位数为 4.80／5.25 ms，尚无 512 KiB 的实显帧率数据。证据见 `repo-baked-material-20261130/write-watch-once-gap-*-tests.log` 与 `list-keep-fast-route-ab.json`。[提交扫描范围](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4571)

实显对照构建 `94676FDC` 已编译。在同一份预热种子中，8192 KiB 和 512 KiB 均识别指纹 `e5093c888df0bb23` 下的 3,071 条管线，待建及已拒绝的数量均为 0。采集入口 `Measure-ToneLutDisplay.ps1 -Current -WriteWatchGapKiB 8192/512` 保持描述符快速路径关闭，并记录每轮实际采用的合并距离，同一份存档及缓存分别复制到独立运行目录。证据见 `runtime-write-watch-gap-20261201/gap-*-cache-check.log`。

512 KiB 的实显轮 `p2-write-watch-gap-512-20261201-081420-911` 由日志确认配置生效。845.31 秒全程前台 3D 平均 16.32 FPS，一秒峰值 33 FPS，P50／P95 为 50.13／100.25 ms。室外前台从第 14333 帧移动提示到首个警员入镜第 14713 帧，共 380 帧／38.553 秒，平均 9.8565 FPS、P95 133.40 ms。只计 draw 与 DLSS 同时增加的实显，整段为 15.40 FPS，室外为 9.42 FPS。检查点写入后 10 秒有 291 个前台 3D 帧，退出代码为 0，Windows 稳定性查询为空。整卡显存峰值 7,786 MiB，进程 DXGI 本地用量峰值 7,121 MiB，系统可用物理内存最低 511 MiB。见 `route-results.json` 及 `checkpoint-display.json`。

第 2245 帧在启动后 109.93 秒已可辨认手机、人物和餐厅桌面。监舍相邻样本可见制服印花、墙面照片及床铺，商店仍保留直射高光，室外第 14333、14340、14348 帧的卫衣暗部接近剪影。见 `visual-review.json` 和 `write-watch-512-continuous-review.jpg`。

按同一段首尾画面对照旧 8 MiB 默认轮的 36 个室外统计点。两轮每帧扫描量中位数为 1,522.5／1,112.0 MB，内核查询次数为 260.5／395，提交线程写监视耗时为 5.25／4.25 ms，提交准备为 100.40／95.35 ms。室外实显为 9.4435／9.8565 FPS。两次用了不同构建，开场首次 DLSS 后 40 秒的待建管线中位数为 170／816，物理内存余量也有差异。室外样本的待建管线中位数均为 0，同构建 8 MiB 对照仍待实显复验。见 `write-watch-512-prior-comparison.json` 与 `previous-run-config-comparison.json`。

同构建 8 MiB 对照 `p2-write-watch-gap-8192-20261201-083451-493` 已完成。剔除运行目录和时间等记录字段后，两轮清单只差写监视的合并距离。室外步行段连续在前台，从首个跑步提示第 15989 帧至警员从右侧入镜第 16359 帧，370 帧／36.503 秒，实显平均 10.14 FPS、P95 133.14 ms。只计 draw 和 DLSS 同时增加的实显为 9.75 FPS。整段 823.11 秒记录平均 18.54 FPS、一秒峰值 33 FPS，途中失焦约 3.9 秒，整段不能计入正式验收。首个检查点写入后 10 秒有 295 个前台 3D 帧，正常退出，Windows 稳定性查询无事件。整卡显存峰值为 7,801 MiB，系统提交余量最低 353 MiB。见 `route-results.json` 和 `outdoor-exact-review.jpg`。

同构建 8 MiB／512 KiB 室外样本每帧的内核扫描量中位数为 1,517／1,112 MB，查询次数为 264／395，提交线程写监视为 5.00／4.25 ms，提交总耗时为 94.60／95.35 ms。两轮室外均无待建 PSO，开场首次 DLSS 后 40 秒的待建管线中位数为 0／816。当前保留 8 MiB 默认值，后续复测优先控制启动时应用管线库的实际就绪状态。证据见 `repo-baked-material-20261130/write-watch-gap-ab.json`。

cool_fox #176 将毛发和雾等着色器的大型常量表移到根 SRV。作者在 RTX 5080、Proton、Series S 的开场测到显存和纹理队列压力下降，涉及 dxil-spirv 将常量数组转换为线程私有内存。WTF 的 Windows D3D12 路径需要先测对应着色器的显存和长帧，再决定是否移植根签名及缓存格式改动。[cool_fox 常量表](https://github.com/DoubleGhosty/cool_fox/pull/176)

再查远端主线和正式版，VIctory-NVIDIA 仍为 `e1251c31`，cool_fox 仍为 `164e130f`。VIctory-NVIDIA 提案 #4501 把序章辐照度缓存计算管线 `a53a7977fe762268` 放到创建时编译的队列。WTF 暖缓存路线中，该管线建成后约 31 秒才在第 2370 帧首次绑定。WTF 已将该管线加入原有的开场优先队列，用于提前准备冷启动时的计算调度。管线调度的 8 项测试通过。上游提前完成了这条管线，但严格空缓存测试仍触发序章看门狗，需在本机单独计时。[序章辐照度 PSO](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4501)

VIctory-NVIDIA #4496 让高寄存器用量的水体局部光源程序 `6f225b641c5b0708` 优先使用折叠 Wave64，针对明确的水面暗块。WTF 已记录该程序在旧水体路径被跳过，后续按「去钓鱼」机位比较暗块和 GPU 帧时间。#4491 的写监视开关 `VICTORY_STORE_BESIDE=1` 已存在于 WTF，且上游开启后新增九项 GPU 库测试失败，保留关闭。cool_fox #190 的 Windows 快速方案报告了 RTX 4060 Laptop 上的页映射合并次数，并给出监舍纸张偏紫随间接光模式变化的 A/B。页映射的帧率收益和室外阴影需各自复测。[水体光照](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4496) · [写监视](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4491) · [Windows 快速方案](https://github.com/DoubleGhosty/cool_fox/pull/190)

12 月 1 日再查，VIctory-NVIDIA 的远端 `main` 更新为 `7d93ee07`，最新正式版仍为 `v2026.11.30.03`（`e1251c31`）。以两者的文件树比较，启动器相同，运行时代码的主要差别是加载器对并发指令异常的处理和默认关闭 SSE4a 就地替换。其余差别主要是文档和测试。cool_fox 的 `main` 和 `v2026.11.30.01` 均仍为 `164e130f`。两个本地参考项目的工作树保持原有提交，仅刷新远端引用。[VIctory-NVIDIA 主线](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/7d93ee07599bff5ceffdd1b50a1ed822bb854383) · [VIctory-NVIDIA 发布版](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.30.03) · [cool_fox 发布版](https://github.com/DoubleGhosty/cool_fox/releases/tag/v2026.11.30.01)

随后核对远端 HEAD，VIctory-NVIDIA 主线为 `f5c3d243`，正式版仍为 `v2026.11.30.03`。自 `7d93ee07` 以来的文件树差异仅涉及 F1/F3 字体、菜单和性能面板。cool_fox 主线与正式版仍指向 `164e130f`，新增 #191 是 NixOS 构建环境提案。其 4 GiB 启动器已记录管线并跳过指定的大尺寸回写，WTF 的当前对照已启用这两项，继续使用 2 GiB 渲染目标预留及原分辨率。#4545 对大尺寸非 XOR 纹理改用分块 CPU 解平铺，作者验证了字节一致性和离线吞吐，本机日志尚无按平铺模式拆分的数据。[VIctory-NVIDIA F1/F3](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4634) · [cool_fox 4 GiB 启动器](https://github.com/DoubleGhosty/cool_fox/commit/bb070ded0f47d21d27978da792a46ca672b56bc3) · [NixOS 构建](https://github.com/DoubleGhosty/cool_fox/pull/191) · [CPU 纹理解平铺](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4545)

WTF 已接入 Alilou92 在 #4545 的分块解平铺实现。1,597 组 mip 与切片组合的双向复制结果逐字节一致，覆盖行距、深度间距和 mip 尾部。仓库 `victory-formats` 测试通过 42 项、跳过 5 项。两轮本机 CPU 对照交替执行旧实现和候选，4096 × 4096 RGBA8 单次解平铺中位数由 10.34／10.19 ms 降至 9.02／9.25 ms。256 × 256 × 64 R8 由 1.57／1.75 ms 降至 0.78／0.96 ms。部分 2D 示例波动覆盖差异，游戏内的纹理准备时间、连续画面和实显帧率待同机位测量。原始结果见 `repo-baked-material-20261130/texture-detile-4545-20261201` 的 `compare.log`、`workspace-tests.log` 和两轮 `bench-*.log`。[上游实现 c9923871](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/c9923871ca7fd2220322efe47600834ead1f29af)

12 月 1 日再查，VIctory-NVIDIA 主线为 `5fabb46e`。从 `f5c3d243` 起的两笔提交都只改 README，其中补全了光照与反射选项的默认值。正式版仍为 `v2026.11.30.03`（`e1251c31`），其预热修正会保留旧版本记录的游戏管线清单，并在帧生成关闭时执行首次预热。[主线变更](https://github.com/trustno1-coder/VIctory-NVIDIA/compare/f5c3d243...5fabb46e) · [正式版说明](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.30.03)

未合入的 #4693 在开启光追时优先选择已有的硬件 DXR 1.1 路径。作者以 RTX 5080 16 GB、Series X、原生 1440p、关闭帧生成跑两轮对照，软件 BVH 为 16.3／12.1 FPS，硬件 DXR 为 28.3／27.7 FPS。WTF 当前引擎只有游戏原有的 BVH 路径。#4693 依赖已在上游合入的 #3706，#4337 仍在处理硬件 DXR 的设备丢失。需用隔离引擎对照关闭光追与硬件 DXR，按本机设定验证阴影细节、实显帧率与 8 GB 显存预算。[DXR 选择](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4693) · [硬件转译与构建](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3706) · [设备丢失修正](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4337)

Foxhound 主线 `297f58a` 和发布版 `v0.8.2` 默认关闭光追。实验开关 `VICTORY_BVH_BUILDER=1` 把游戏的 BVH 构建和遍历转译成计算着色器，使用 DXIL 模拟主机的节点相交指令。说明记录监舍的 GPU 忙碌时间由 34 ms 增至 75 ms，较新 README 报告约 3 FPS 及渲染缺陷。日常「Dark areas」调节利用前一帧场景辐射和本帧深度、法线估算的间接漫反射。[Foxhound 光照实现](https://github.com/readmet3xt-lab/foxhound/blob/297f58aee64f5141e6601909702ffeaf264565fc/docs/fork-ray-tracing.md) · [发布说明](https://github.com/readmet3xt-lab/foxhound/releases/tag/v0.8.2)

RTX 5060 Laptop（621.01）实测 D3D12 `OPTIONS5` 返回 DXR 1.2，并能取得 ID3D12Device5 和 Shader Model 6.5，满足上游硬件路径的基础条件。#3706 用本机 BLAS/TLAS 重建场景，将可识别的射线遍历转成内联 `RayQuery`，并按游戏结构地址绑定。37 文件的上游补丁在 WTF 上做了只读应用检查，描述符、命令提交、着色器转译和缓存均有差异。首测使用独立上游构建，固定 Series S、720p → 1080p DLSS Quality、关闭帧生成，分别记录关光追和开硬件 DXR 的暗部纹理、间接漫反射、帧时间、BLAS/TLAS 占用与驱逐。15–20 基础 FPS 对应平均 50–66.7 ms。先确认地面、墙面和衣物阴影的细节改善，并且主要测试机位帧率及稳定性达到要求，再接入 WTF。商店回忆段仍以主机参考的直射高光为准。能力查询和补丁检查见 `repo-baked-material-20261130/hardware-dxr-capability-20261201`。[硬件 DXR 实现](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/3706)

已在隔离目录准备上游正式版 `v2026.11.30.03`，SHA-256 前缀为 `D178C927`，与发布记录一致。已核实二进制包含硬件光追开关。前台日常实例仍在运行，本次只做能力和构建核验。[正式版](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.30.03)

隔离上游源码以 `e1251c31` 为基线，加入与 WTF 路线相同的桌面帧标记及 Present 计数。两侧沿用同一存档副本与显示设置，关闭帧生成及独立呈现队列。预热清单合并 3,071 个原路线 PSO 与本机管线簿中含 BVH 遍历的 64 个 PSO，其中 14 个已在原清单内，合计 3,121 个。上游预热 `Warm-UpstreamDXR.ps1 -Hardware 0/1` 分别核对实际可创建、已创建及重复项。采集用 `Measure-ToneLutDisplay.ps1 -Current -UpstreamDXR 0/1`，加 `-UpstreamFullRoute` 记录到检查点。源清单计数见 `hardware-dxr-capability-20261201/selected-counts.json`。

按本机 Wave32 配置离线转译上述 64 份程序。55 份完整转为 `RayQuery`，6 份只转译了部分遍历循环，61 份新 DXIL 全部通过 Windows DXIL 验证。另有 2 份未转为 `RayQuery`，1 份因跨 lane 掩码读取拒绝转译。按容器中可识别的名称，8 份屏幕探针、4 份辐照度缓存、2 份主探针、6 份反射均完整转译。此结果覆盖离线转译和 DXIL 验证，实际宿主 PSO、游戏调度与暗部结果待独占显卡时采集。见 `hardware-dxr-capability-20261201/ray-wave32-dxil.log`、`ray-wave32-by-role.json`。

隔离诊断引擎构建通过，SHA-256 前缀为 `68AF5E89`，已确认二进制包含硬件 DXR 和实显帧标记入口。日常游戏仍占用同一张卡，采样为 7,586 MiB、99% GPU 利用率，待该实例退出后执行两侧 PSO 预热及前台对照。见 `runtime-upstream-dxr-traced-20261201` 与 `hardware-dxr-capability-20261201/upstream-traced-build.log`。

日常实例退出后用 RTX 5060 Laptop 的 D3D12 驱动创建 3 个实际着色器的根签名及计算管线。屏幕探针 `9ac4b1d124bf5473`、辐照度缓存 `5f13c9550dc4ab39` 和反射 `0fa0a1fcb90a8d21` 均通过，三个调用都报告 DXR 1.2。同一屏幕探针在 WARP DXR 1.1 上根签名成功，计算管线返回参数错误。上述测试未提交游戏的加速结构或调度。见 `hardware-dxr-capability-20261201/ray-rtx-pso-debug.log` 和 `ray-warp-tier-and-pso.log`。

核对发现，上游 `warm` 会补入启动器默认环境，直接 `run` 原先没有这一步。隔离候选让两处复用同一默认值，明确采用 Series S、关闭帧生成并保留面部处理着色器。两份暖缓存的清单只差硬件光追开关。3,121 条 PSO 引用的 3,025 份着色器已打包供 CPU 单线程预转译。CPU 路径使用已测的 Wave32 和描述符上限 999,999，无需打开 D3D12 设备。驱动实际复用率以预热日志为准。

已有的无光追完整路线有 160 条进程 DXGI 本地预算采样，预算余量中位数为 -13.5 MiB。固定室外步行段的七条采样中位数为 47 MiB，最低为 -6 MiB。上游 DXR 以本地预算的 10% 作为 BLAS 管理额度，仅按该路线同期预算折算即约 683–695 MiB。额度是管理目标，实际占用还取决于几何、TLAS 及暂存。复测须同步核对实际 BLAS 驱逐和纹理缺失。见 `hardware-dxr-capability-20261201/baseline-dxgi-headroom.json`。

参考未合入的 #4756，WTF 新增默认关闭的 `VICTORY_TEXTURE_FAST_QUEUE=1`，可从两个 PowerShell 启动入口用 `-TextureFastQueue` 选择。存在本轮待上传纹理时，将已上传且无原地改写记录的内容复查排在后面。现有的 mip 优先额度、已知动态纹理复查、上传预算及纹理摘要保持原策略。上游单项固定路线试验报告待服务数量由 9,433 降至 2,951。本机隔离 128 列表轮曾采到 7,715 个到期待处理项。需用手机和货架相同机位核对重入镜细节，用室外系列实显帧核对 P95。[纹理上传顺序](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4756)

57 项宿主描述符测试通过，包含上传与复查争用额度、已知动态纹理优先保留、可用额度有余时服务复查，以及仅剩复查时恢复原先排序。实显采集入口为 `Measure-ToneLutDisplay.ps1 -Current -TextureRecheckFast 0 -WideDetileCandidate -SamplerOrder 1 -TextureFastQueue 0/1`，加上 `-SamplerFullRoute` 可跑到检查点。两侧使用同一引擎与缓存种子。单元测试记录见 `repo-baked-material-20261130/victory-4756-descriptor-tests.log`。

隔离构建 `EDEEAD61` 的关闭和开启两侧均识别指纹 `f14059ea3208e503` 下的 3,071 条已建 PSO，无待建项和拒绝项。见 `runtime-texture-fast-queue-20261201/cache-check-*.log`。

隔离候选 `979B5424` 与 `B39D5B81` 的 285 个源码和构建文件逐字节比对，仅 `victory-formats/src/texture.rs` 有差异。候选在同一缓存指纹 `e5093c888df0bb23` 下命中 3,071 条 PSO，无待编译项。使用 `Measure-ToneLutDisplay.ps1 -Current -TextureRecheckFast 0` 做基线，在同一配置添加 `-WideDetileCandidate` 选择候选。两侧固定 8 MiB 写监视、关闭纹理提前复查及 GPU 回读。验收以固定路线和检查点证据为准。见 `runtime-wide-detile-20261201/recheck-0-cache-check.log`。

Foxhound 作为独立参考项目核对，主线为 `297f58a`，正式版 `v0.8.2` 指向 `2602512`。WTF 已接入 David Valor 的 #201 原位范围合并。它沿用重叠及相邻区间的合并条件，复用提交时原有的数组。10 万组本机生成样本包含相邻、嵌套、空区间及地址上界，旧版和新版结果逐项相同，预留足够的数组在新版中没有换址。实显帧时间待测。见 `repo-baked-material-20261130/foxhound-range-merge-20261201/compare.log`。[Foxhound v0.8.2](https://github.com/readmet3xt-lab/foxhound/releases/tag/v0.8.2) · [原位范围合并](https://github.com/readmet3xt-lab/foxhound/pull/201)

Foxhound 固定静态采样器的设备创建顺序，并把顺序纳入 PSO 预热指纹。WTF 当前默认绕开带静态采样器的应用管线库条目，仍会在本进程中向驱动创建这些管线。Foxhound #68 的 RTX 4070 Laptop 8 GB 报告中，纹理外溢在 37 分钟内占用约 15.1 GB 系统内存。WTF 的较佳完整路线采到的系统余量低点为 598 MiB，直接启用大范围外溢的成本需先分离评估。[静态采样器顺序](https://github.com/readmet3xt-lab/foxhound/blob/297f58aee64f5141e6601909702ffeaf264565fc/crates/victory-gpu/src/pipeline/samplers.rs) · [8 GB 实测反馈](https://github.com/readmet3xt-lab/foxhound/issues/68)

隔离构建 `93983745` 在 RTX 5060 Laptop 上用独立进程正序和反序创建同一批 120 条实走路线 PSO，包含 38 条开场关键管线。普通模式正序初次 29.81 秒，随后反序初次 14.26 秒。固定采样器模式首先登记 16 种采样器，之后两次正序为 1.04／1.00 秒，两次反序为 1.06／1.01 秒，清单指纹始终一致。普通模式重复各自顺序后也约 1.0 秒。各轮均成功创建完整的 120 条管线，计时包含进程启动。固定顺序消除了此样本中首次换序的额外开销。此前的实验移植会让未开启时的转译指纹一并改变，后续构建将采样器登记移到管线和离线预热入口，使着色器缓存实现与旧版逐字节一致。见 `static-sampler-order-evidence/samples.json`。

隔离构建 `2D030025` 在关闭开关时保留原指纹 `e5093c888df0bb23`，验证 3,071 条已有 PSO 均可复用。开启侧预处理同一组路线 PSO 引用的 2,975 个着色器，登记 23 种静态采样器，再以 3 个工作进程在 306 秒内完成全部 3,071 条 PSO。开启侧指纹为 `f14059ea3208e503`，核对无待编译项、拒绝项或子进程崩溃。采样器清单在预热和开场短测前后逐字节一致。见 `static-sampler-order-evidence/ordered-route-cache.json` 及 `runtime-static-sampler-reuse-20261201/sampler-*-cache-check.log`。

同一引擎、隔离存档及 Series S 720p → 1080p DLSS Quality 开场 A/B 先开后关，两轮关闭帧生成和 GPU 回读，在启动后约 4 秒进入前台，均正常退出且无稳定性事件。首次 DLSS 实显后 29 秒，关闭／开启侧平均为 3.10／14.76 FPS，P95 为 583.67／149.57 ms，一秒峰值为 4／28 FPS。逆光 6 秒分别为 3.17／15.00 FPS，餐厅 4 秒为 3.25／17.00 FPS。待建 PSO 的 6 次采样在关闭侧中位数为 319.5，开启侧全为 0。逆光双人关闭侧第 2313 帧有明显低模，开启侧第 2311、2341 帧可辨人脸和衣纹，镜头进度有差异。相近的餐厅机位在两侧都保留面部特征。短测支持固定顺序改善开场管线就绪和帧时间，室外稳态与重复性需在全路线验证。见 `static-sampler-order-evidence/opening-ab.json`、`opening-frame-pairs.jpg`、两轮 `display-cues/`。

手机侧脸连续对照中，关闭侧第 2327、2329、2331 帧有大块几何遮挡，开启侧第 2402、2409、2420、2431 帧保留面部轮廓、手臂与衣物。切到手机正面后，关闭侧第 2334 帧屏幕无裂纹且被异常几何遮挡，开启侧第 2441、2449 帧可见玻璃裂纹、手部与桌面。见 `static-sampler-order-evidence/phone-window-review.jpg`。

`p34-static-sampler-formal-route-1-20261201-130850-813` 使用 `2D030025` 与开启侧缓存，关闭纹理提前复查、帧生成和 GPU 回读。暖启动后 98.36 秒，第 2445 帧可辨认人物与 3D 场景。从第 2463 帧跑到新检查点，825.72 秒全程前台 3D 实显平均 18.11 FPS、一秒峰值 32 FPS、P50／P95 为 50.08／99.91 ms。最长间隔 3.12 秒落在监舍段。取第 15940 帧的步行提示至第 16337 帧警员入镜前，397 个实显帧／38.32 秒，平均 10.36 FPS、P95 133.21 ms；同区间只计宿主 draw 与 DLSS 求值都增加的帧为 9.03 FPS。整段与室外段的实显门槛均通过。

进程写入新的隔离 `SARC0015/v2` 后 10 秒继续显示 295 个前台 3D 帧，正常退出。Windows 事件查询和渲染日志无匹配的稳定性故障。采集区间整卡显存峰值 7,830 MiB，进程 DXGI 本地峰值 6,862 MiB，系统可用物理内存最低 494 MiB。全路线前后采样器清单一致。连续画面中可辨逆光双人面部和衣纹、监舍头发与床架、门口警员徽章、商店衣物与柜台。商店保留回忆段直射高光。室外平台的背光卫衣仍近剪影，第 15940、15948、15955 帧均可见。首轮于 3D 开始前失焦并主动关窗，复跑启用空闲时恢复窗口的采集脚本，本次没有失焦记录。

实机入口为 `Measure-ToneLutDisplay.ps1 -Current -TextureRecheckFast 0 -WideDetileCandidate -SamplerOrder 1 -SamplerFullRoute`。见同一运行目录的 `route-results.json`、`checkpoint-display.json`、`route-continuous-review.jpg`、`outdoor-start-review.jpg`。

同一引擎与配置的第二轮 `p34-static-sampler-formal-route-1-20261201-133027-872` 在室外步行提示第 16845 帧至警员入镜第 17251 帧前保持前台，实显平均 10.43 FPS、P95 117.92 ms。抓捕后的室内过场最后保存到第 17998 帧，随后发生 D3D12 GPU 挂起 `0x887A0006`，进程以设备移除 `0x887A0005` 退出，未写入新检查点。Windows 记录三条 `nvlddmkm` 153 和同分钟的 `LiveKernelEvent 141`。首条驱动错误前最近一笔内存采样为整卡显存 7,805 MiB、可用物理内存 2,126 MiB、提交余量 4,443 MiB，根因尚未确定。运行清单为 Relay 2，旧故障文字把模式固定写成 1。源码已改为报告实际模式，采集脚本可用 `-DeviceRemovalTrace light` 记录 DRED 命令进度。见该轮的 `outdoor-before-device-removal.json`、`crash.log`、`windows-stability-events.json`。

冷启动 `p34-sampler-cold-start-20261201-134644-049` 只复用程序镜像，着色器与 PSO 工作缓存从空目录开始，使用同一隔离引擎和 Series S 配置，保留驱动已有的磁盘缓存。84.85 秒的第 2272 帧已执行 DLSS，但画面为黑；160.18 秒第 2499 帧可辨认监舍与人物，175.13 秒第 2549 帧的发型、制服和床架已清楚可辨。本机采样满足 180 秒启动门槛，早期低细节和缺件仍可见。3D 开始前远程桌面曾短暂取得焦点，一次恢复后各选定帧均为前台。进程正常退出，Windows 稳定性查询无事件。见 `Measure-ColdStartup.ps1` 及运行目录的 `cold-start-selected-frames.json`、`cold-start-review.jpg`、`test-stop.json`。

固定采样器顺序已接入 WTF 源码，`Play-SeriesS-DLSS.ps1` 和 `PlayWithSave.ps1` 可用 `-OrderedStaticSamplers` 开启。预热和游玩应使用相同缓存副本及开关状态。仓库构建 `EA98BC60` 通过，关闭／开启分别识别 `e5093c888df0bb23`、`f14059ea3208e503` 下各 3,071 条已有 PSO。开启侧在 DRED 轻量模式成功创建 120 条路线 PSO，确认驱动已登记清单的 23 种采样器。实显路线与冷启动数字来自前述 `2D030025`。见 `runtime-static-sampler-integrated-20261201/cache-check-*.log`、`ordered-real-psos.log`。

同一隔离引擎的 DRED 轻量诊断轮 `p34-static-sampler-dred-light-1-20261201-135736-437` 正常写入新检查点，之后 10 秒实显 288 个前台 3D 帧，正常退出，Windows 稳定性查询无事件。这次未复现挂起。该轮较早曾短暂失焦，启用 DRED 的结果也不计入正式性能验收。见 `checkpoint-display.json` 和 `windows-stability-events.json`。

继续用同一隔离引擎与暖缓存，将在途命令列表上限从 256 调到 128。运行 `p34-static-sampler-lists-128-1-20261201-141908-174` 写入新检查点，随后 10 秒实显 221 个前台 3D 帧，正常退出，Windows 稳定性查询无事件。较早的失焦使本轮无法计入全程前台验收。室外前台区间取有跑步提示的首个已保存画面第 21281 帧，到已保存警员入镜第 21640 帧之前，359 帧／38.70 秒，平均 9.28 FPS、P95 133.76 ms。室外平均低于 10 FPS 门槛，逆光开场仍可见卫衣暗成剪影。见 `outdoor-128-results.json`、`outdoor-128-candidate.jpg`、`checkpoint-display.json` 与 `windows-stability-events.json`。

Foxhound `84c5514` 针对两个水光着色器修正 Wave32 下瓦片缺失写入，配合本地灯光瓦片列表的调整，可以作为「去钓鱼」暗块的独立对照。`9b11fac` 使用保留位级结果的浮点指令降低重灯光通道的 GPU 开销，发布记录报告重城市夜景回放用时减少 8–10 ms。它的「Dark areas」仅控制间接光估算强度，和 WTF 已有的 `VICTORY_AMBIENT` 对应。实显比较固定本机使用的 720p → 1080p DLSS Quality，关闭帧生成。[水光修正](https://github.com/readmet3xt-lab/foxhound/commit/84c5514076b1a460124ea994f23722e41583b23b) · [浮点转译](https://github.com/readmet3xt-lab/foxhound/commit/9b11fac550b125502e131fd871c2dfeebec5779d)

隔离水光候选用本机 RTX 5060 Laptop 的 Wave32 测试两条光照程序和生成瓦片列表的程序。原路径、仅放宽写入掩码、再启用逐 lane 分配，以及将本地灯光瓦片交给普通路径四种组合，共 12 次 DXIL 验证和 D3D12 PSO 创建均通过。逐步对照签名后的 DXIL，写入掩码只改变两条光照程序，后两项分别只改变瓦片列表生成程序。普通路径方案会省去本地灯光的体积光贡献，保留为对照项。实际调度、暗块、反射和 GPU 代价待「去钓鱼」机位验证。输出与日志见 `repo-baked-material-20261130/water-wave32-check-20261201`。

cool_fox 的 4 GiB 启动器设置 `VICTORY_WAVE_WIDE=last`，其转译器在其他形式失败后重试，并保留原有场景着色器的特例。WTF 当前转译器将显式值 `1` 作为启用条件，场景着色器白名单使用未设置时的默认路径。直接照搬 `last` 会关闭这条默认路径，评估时需连同转译策略核对并用同一着色器的 GPU 输出验证。[4 GiB Wave64 开关](https://github.com/DoubleGhosty/cool_fox/commit/5328a1956637d0f60202c34c4f92ccb89d2054c7) · [WTF Wave64 决策](../victory-nvidia/crates/victory-shader/src/emit/mod.rs)

VIctory-NVIDIA 未合并的 #4643 缩短已上传纹理的前几次内容复查间隔。本机 512 KiB 提交扫描轮的 200 条采样日志中，12 条距最近一次上传至少 150 帧，最长 573 帧。这是上传到发现变化的间隔，纹理实际写入时刻没有记录。已将早期复查接成默认关闭的 `VICTORY_TEXTURE_RECHECK_FAST`。开启后首次复查由第 4 帧提前至第 2 帧，并在前 100 帧内安排 5 次复查，沿用写入通知和旧描述符核验。暂沿用已有重复写入复查策略。实显对照需要同步记录重新入镜的清晰度、纹理准备耗时和室外 P95。#4602 的 `VICTORY_KEEP_SHOWN=2` 已由 WTF 支持，可在闪烁机位单独测旧纹理保持时间。#4644 的高水位缓冲预分配仅在上游 RTX 5090 32 GB 样本中验证，本机显存压力下先测等待来自纹理还是普通缓冲。[提前复查](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4643) · [延迟切换纹理](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4602) · [流送停顿](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4644)

纹理复查候选 `B39D5B81` 的诊断构建和 4 项绘制模块测试通过。两种间隔均验证了累计帧号，以及只有检测到原地改写的纹理才继续保留最后一个复查周期。两份隔离缓存均识别指纹 `e5093c888df0bb23` 下的 3,071 条已有管线，无待建或拒绝记录。采集入口为 `Measure-ToneLutDisplay.ps1 -Current -TextureRecheckFast 0/1`，默认固定写监视为 8 MiB。候选的重新入镜画质及帧时间待实显对照。见 `repo-baked-material-20261130/texture-recheck-tests.log` 与 `runtime-texture-recheck-20261201/recheck-*-cache-check.log`。

开启提前复查的 `p3-texture-recheck-fast-1-gap-8192-20261201-085718-722` 使用 `B39D5B81` 和 8 MiB 写监视。838.08 秒全程前台 3D 平均 16.81 FPS、一秒峰值 32 FPS、P50／P95 为 50.09／100.09 ms。首个步行提示第 14671 帧至第 15072 帧警员入镜前，401 帧／39.453 秒，实显平均 10.16 FPS、P95 133.02 ms。只计同区间增加 draw 和 DLSS 求值的实显时，整段为 15.80 FPS、室外为 9.63 FPS。两个正式实显帧率门槛均通过。新写入首个检查点后 10 秒继续显示 295 个前台 3D 帧，进程正常退出，Windows 稳定性查询无事件。整卡显存峰值为 7,783 MiB，进程本地显存峰值 7,111 MiB，系统可用物理内存最低 598 MiB。见 `route-results.json`、`checkpoint-display.json` 和 `outdoor-exact-review.jpg`。

第 2299 帧在启动后 106.61 秒可辨认手机、人物和桌面。候选的监舍连续帧可见头发、制服字样及墙面照片，商店保留直射高光；室外卫衣暗部仍接近剪影。在最接近的手机机位，旧轮玻璃裂纹可见，候选的三张相邻画面中屏幕发黑。旧轮与候选的构建不同，首次 DLSS 后 40 秒待建管线中位数分别为 0 与 467.5。两轮纹理日志中最近一次上传到发现变化的中位数为 4 与 2 帧，至少 150 帧的样本分别为 28／189 与 6／200。纹理实际写入的时刻和手机屏幕内容仍需在同构建关闭侧核对。候选保持默认关闭，画质及同构建对照待完成。见 `opening-texture-recheck-diagnostics.json` 和 `texture-recheck-continuous-review.jpg`。

同构建关闭侧 `p3-texture-recheck-fast-0-gap-8192-20261201-094032-097` 的第 2524、2566、2594 帧可见手机玻璃裂纹，开启侧的对应机位屏幕发黑。运行清单唯一的配置差别为 `VICTORY_TEXTURE_RECHECK_FAST`。关闭侧首次 DLSS 后 40 秒的 8 次日志采样均无待建管线，开启侧中位数为 467.5。关闭／开启侧的上传到发现变化间隔中位数为 4／2 帧，至少 150 帧的样本为 14／151 和 6／200。关闭侧的室外路线偏离到驾车段，未观测到要求的新 `SARC0015/v2`，进程正常退出。这次可作为开场画面对照，尚不足以把手机差异归因给复查间隔或比较完整路线 FPS。见 `texture-recheck-same-binary-observations.json` 和两侧的 `phone-*-review.jpg`。

解平铺候选 `979B5424` 关闭提前复查，前台第 2286、2290 帧的手机仍是黑屏，相近机位的旧关闭侧第 2538、2566 帧可见裂纹。候选首次 DLSS 后 40 秒的 7 次采样中，待建 PSO 中位数为 849，旧关闭侧为 0。黑屏在关闭提前复查时也能出现，纹理和管线就绪的影响仍需同构建隔离。本轮较晚多次失焦，保留开场画面对照。见 `p2-wide-detile-gap-8192-20261201-120354-105/phone-detile-recheck-off.jpg` 和 `matched-baseline-opening.json`。

同一轮曾切出前台，恢复后新写入隔离检查点，随后连续 10 秒记录到 248 个前台 3D 帧。写入后约 18 秒，进程报告 GPU 挂起 `0x887A0006` 并以设备移除 `0x887A0005` 退出。延长事件查询至 GPU 退出时间后，记录到三条 `nvlddmkm` 153 错误。整卡显存峰值为 7,854 MiB，系统可用物理内存最低 502 MiB。日志缺少能定位到具体命令的 DRED 面包屑，暂不能将挂起归因于解平铺。采集脚本已按引擎实际退出时间查询稳定性事件，覆盖关窗阶段。见 `checkpoint-display.json`、`crash.log` 和 `device-removal-tail-events.json`。

隔离构建 `4AEA54A0` 在游戏进程创建设备后，将 36 条人物材质以及头部形变、三角重定位各 1 条管线排入构建队列。只有键吻合且已经创建成功的对象可在游戏首次使用时复用，其余继续走常规创建路径。离线检查仍识别 `e5093c888df0bb23` 下 3,071 条已有管线，无待建或拒绝项。开场实显对照用 `Measure-ToneLutDisplay.ps1 -Current -TextureRecheckFast 0 -WideDetileCandidate -OpeningPreload 0/1`。两侧使用同一引擎和各自的暖缓存副本。名单及检查日志见 `repo-baked-material-20261130/opening-inprocess-verified-keys.txt`、`runtime-opening-pso-preload-20261201/recheck-0-cache-check.log`。

同构建开场短测先开后关，两轮均在首次 DLSS 实显前进入前台并正常退出，Windows 未记录稳定性事件。开启轮在游戏中复用全部 38 条提前创建的管线，第 2378 帧的逆光双人仍有低模和缺失材质，两侧的手机近景仍黑屏。首次 DLSS 实显后 30 秒，关闭／开启实显为 5.13／3.23 FPS，待建 PSO 中位数为 235.5／369。逆光 6 秒两轮同为 3.33 FPS，餐厅 5 秒分别为 12.0／3.4 FPS。两轮启动时开始占据前台的时刻相差约 53 秒，管线就绪程度也有差异。这组数据验证了进程内复用，未显示开场画质或实显速度的收益，候选仍放在隔离构建中。见 `opening-inprocess-preload-ab.json` 与 `opening-inprocess-preload-ab.jpg`。

独立的 cool_fox #188 对应 WTF 已有的动态描述符引用快速路径。#186 复用提交线程的临时数组，作者报告映射时间下降，平均帧率持平。本轮已有的提交对照先用于评估 CPU 提交开销。#151 使用估算间接光替换近处的探针结果，主要针对人物马赛克光块。在估算输入相同的情况下，替换模式最多等于旧通道逐通道取最大值的输出。暗部过暗继续追踪实际写入场景颜色的光照和材质输入。铁丝网机位暂缓。[描述符引用](https://github.com/DoubleGhosty/cool_fox/pull/188) · [提交临时数组](https://github.com/DoubleGhosty/cool_fox/pull/186) · [探针光块](https://github.com/DoubleGhosty/cool_fox/pull/151)

cool_fox #190 的补充反馈在 RX 9070 XT、Series X 的两段短途驾驶中，合并页映射后由 12–13 升至 15–20 FPS，原地停留时持平。WTF 已有同一请求内合并物理页的 `VICTORY_MAP_RUNS`。当前对照使用 `VICTORY_SOFT_VIEWS=copies`，走按页记录的延迟视图路径。#190 还尝试合并相邻请求，评估移植前先用 `VICTORY_DSTORAGE_LOG` 的 `M` 行对齐映射、拆分和重映射耗时与实显长帧。[页映射代码](../victory-nvidia/crates/victory-hle/src/modules/xmem.rs) · [上游驾驶复测](https://github.com/DoubleGhosty/cool_fox/pull/190)

WTF 已适配 cool_fox `6f633e4` 的着色器转译索引。在每次转译中按需建立数值读取及读取指令索引，保留沿移动指令追踪的规则。Wave32 离线交替复测中，开场着色器 `39f0e9aeb156a61c` 的单份转译由 5.64／6.69 秒降至 0.534／0.527 秒。开场 2,297 份同源着色器的 DXIL 和宿主绑定元数据均逐字节一致。开启日常使用的早期深度测试后，代表性的四份着色器输出也一致。着色器库测试通过 292 项，跳过 4 项。源码指纹随本次改动变化，新构建的启动和实显帧率需在对应缓存上计时。见 `repo-baked-material-20261130/cool-fox-lowering-index`。[转译索引提交](https://github.com/DoubleGhosty/cool_fox/commit/6f633e47695e7f34b802d04673dbcc7b9a049481)

逆光对照进一步核对了底色绘制。脸部底色读零的第 2399 帧记录到 106 次因 PSO 尚未建成而跳过的操作，未出现 `PS_DeferredPedTexturedNC` 底色写入。脸部有细节的第 2453 帧中，该程序的九个变体合计记录 65 次绘制，且无待建 PSO 跳过。两帧姿态有差异。管线目录中九个变体对应 36 个 PSO，现有暖缓存只覆盖其中 16 个。新增 `VICTORY_OPENING_MATERIAL_PRIORITY=1` 候选，将九个变体提早排队并沿用普通几何绘制的等待预算。诊断抓帧记录因待建而跳过的 PSO 键和着色器，供后续同机位定位。见 `repo-baked-material-20261130/backlit-basecolor-pixel-writers.json`、`backlit-material-drop-causes.json`、`backlit-ped-pso-coverage.json`。

在 `warm-opening-material-20261201-024829-405` 的隔离缓存中补编了 20 条人物材质 PSO，全部 36 条均有当前指纹 `963368b66597c2ce` 的成功记录。两次预编译共用约 12 秒，另补齐旧清单中 1 条 PSO。游戏生成的应用管线库与原副本哈希一致。队列相关的 8 项单元测试均通过。见 `opening-material-warm-result.json` 和 `opening-material-priority-test.log`。

`590D4D3A` 识别同一指纹下的 3,071 条预编译记录。使用同一构建、存档和 36 条材质 PSO 均已补齐的应用缓存，按关闭／开启 `VICTORY_OPENING_MATERIAL_PRIORITY` 的顺序跑两轮开场。首个 DLSS 后 37 秒均保持前台，实显平均为 3.30／10.68 FPS，P95 为 500.48／200.16 ms，餐馆 8 秒为 3.63／14.50 FPS。首 30 秒的日志采样中，每帧因 PSO 尚未就绪而跳过的操作中位数为 819.5／39.5。两轮正常退出，系统提交余量最低 190／317 MiB。见 `packed-opening-material-priority-ab.json`。

最接近的手机机位第 2439／2563 帧中，开启组可见屏幕裂纹。逆光第 2429／2543 帧中，开启组白雾较少，背光袖子仍很暗。餐馆第 2493／2767 帧中，开启组可辨认人物背后墙面的纹理。相邻间采样姿态仍有差异，室外未在该开关下复跑。见 `packed-opening-material-priority-poses.json` 和 `packed-opening-material-priority-review.jpg`。

反序复测仍用 `590D4D3A` 和同一应用缓存，先开启再关闭。首个 DLSS 后 37 秒前台实显平均为 5.22／15.46 FPS，P95 为 499.64／116.93 ms，餐馆 8 秒为 8.00／17.75 FPS。首 30 秒每帧因 PSO 尚未就绪而跳过的操作中位数为 233.5／0。后跑的关闭组在手机第 2518 帧和餐馆第 2682 帧也恢复了裂纹和墙面纹理。四次运行均读到相同大小的应用管线库，两组都是后跑的一轮更快。当前决定保留开关默认关闭。见 `packed-opening-material-priority-reverse.json` 和 `packed-opening-material-priority-reverse-review.jpg`。

平台诊断 `p4-terrace-gbuffer-material-20261201-030719-297` 使用 `40BC9060`，保持 720p → 1080p DLSS Quality 和关闭帧生成，沿固定路线在翻栏后采集三个前台触发帧。第 14344 帧同帧 G-buffer 的蓝红挎包、卫衣轮廓和铺地纹理可辨认。背光卫衣的底色图亮度中位数约 127.9，最终画面约 35.3。背光和日照铺地在最终画面分别约 20.4 和 157.1。数值均为 8 位图像统计。该帧底色附件有实际写入，路面过暗需继续在光照合成及曝光链路定位。第 14288 与第 14508 帧中，间接光探针读取同一张 1280 × 720 深度纹理。三帧主深度模板的 bit 3 像素数为 15、6、0。第 14344 帧没有完整的灯光阶段绑定记录，三帧的 16 位线性色彩输入尚待补采。

该轮写入隔离 SARC0015/v2，写入后 10 秒有 297 个前台 3D 实显帧，正常退出，Windows 稳定性查询无事件。平台对照见 `p34-stage-capture-20261128/p4-terrace-gbuffer-material-20261201-030719-213/terrace-frame-14344-compare.jpg` 及 `terrace-gbuffer-binding-comparison.json`。渲染帧率的基准仍取无 GPU 回读的固定路线。

补采 `p4-terrace-linear-stages-20261201-032624-631` 用 `426E65EA`，固定 720p → 1080p DLSS Quality，关闭帧生成，翻栏后获得三个前台触发帧。第 15686 帧背光路面的亮度中位数为 DLSS 输入 0.04869、DLSS 输出及调色输入 0.05467、最终 10 位码值 23.58。选区内 95.90% 的最终像素低于或等于 32。该帧日照与背光路面的中位数比为 DLSS 输入 27.33、调色输入 26.62、调色输出 26.88。过强的路面反差已经出现在超分前，第 15735、15888 帧的该比值也在超分前先下降到 12.98、5.06。取样点会随镜头前进而变化。

三个采样帧的间接光校正输出与灯光合成读取的颜色资源逐字一致，另一光照历史输入与 `Resolve2` 写入也逐字一致。DLSS 输出与调色输入的 RGB 分别有 99.9992%、100%、100% 像素逐位相同。第 15686 帧背光路面的间接光资源亮度中位数为 0.452，最终大反差优先继续从超分前的光照合成排查。见对应采集目录 `p4-terrace-linear-stages-20261201-032624-577` 的 `terrace-linear-stage-review.jpg`、`terrace-linear-stage-metrics.json`。该轮中途曾短暂失焦，平台采样保持前台。隔离检查点写入后 10 秒有 259 个前台 3D 帧，正常退出且 Windows 稳定性查询无事件。

对第 15686、15735 帧，将调色输出亮度 ≤32（10 位）的中央区域映射回 720p，两帧分别包含 28,063、6,409 个采样点。游戏原探针到校正后的线性亮度中位数分别为 0.455→0.543、0.491→0.547，亮度被压低至少四分之一的点占 1.53%、0.08%。校正结果与灯光合成读取的 RGB 一致。逐通道检查发现多数点仍有至少一个通道低于 `VICTORY_AMBIENT_FLOOR=0.4` 的最大候选值，实际影响取决于开敞度和材质权重。这组数据把整体发暗的优先排查点放在间接光进入场景颜色的权重和更早的写入阶段。见 `repo-baked-material-20261130/terrace-indirect-source-correction.json`。

同一引擎 `426E65EA` 以单变量将 `VICTORY_AMBIENT` 从 0.8 调到 1.2。新版第 16698 帧的背光卫衣仍接近剪影。两组线性回读的路面未能按几何配准，调高强度后的光影差异无法量化。两轮各取第二次回读完成后间隔 2 秒的 10 秒平台窗口，实显平均为 9.0／10.2 FPS，P95 为 133.67／116.99 ms。1.2 轮写入隔离检查点后 10 秒继续显示 291 个前台 3D 帧，正常退出且 Windows 稳定性查询无事件。见 `p4-terrace-ambient-1p2-20261201-034702-997/ambient-ab.json`。

首轮绑定回读用尚未纳入固定循环修正的诊断构建 `1B3431F5`。开场第 2336、2399 帧中，光照合成 `1cd9bc634417a981` 在 `s0+1056` 读取的两张 256 × 256 FP16 表与着色器 `a467d848ace5810d` 的旧版离屏回读逐字节相同。这个通道用表的第三分量给间接光加权。整张表的该分量中位数在旧版为 0.417，在完整循环的离屏结果为 0.822。对画面的影响仍需用当前转译器实际绑定的表复核。该轮正常退出。见 `p4-bound-brdf-opening-20261201-040832-868/bound-brdf-comparison.json`。

同一绑定探针接入 WTF 当前转译器后，构建 `017DFE58` 的第 2401、2407 帧均与 `a467d848ace5810d` 完整循环的离屏回读逐字节一致，确认实际光照合成读到了修正值。当前轮前台第 2396 帧手机近景仍缺脸，第 2463 帧餐厅保留人物和衣料，背景灯具和墙面细节缺失。餐厅回读条件未匹配，两轮开场使用同一缓存种子，转译器指纹不同，管线就绪未对齐。进程正常退出。见 `p4-bound-brdf-current-opening-20261201-041637-854/bound-brdf-comparison.json` 和 `foreground-pose-matches.json`。

用同一个 `017DFE58` 建立指纹 `1249dc655558d783` 的隔离暖缓存。三个工作进程在 306 秒内成功创建路线清单的 3,071 条宿主管线，涵盖 36 条人物材质 PSO，以及头部形变、三角裁剪和四条光照相关管线。以同一隔离存档和画面设置重跑开场，首次 DLSS 求值为 97.9／89.2 秒（旧种子／补编后）。取首次 DLSS 后的逆光 6 秒，前台实显为 3.17／3.50 FPS，P95 为 517.17／566.77 ms。餐厅 8 秒为 3.63／18.63 FPS，P95 为 350.37／100.35 ms。两轮物理内存余量的中位数为 5,774.5／9,322 MiB，不能把单轮差额完全归因于预热。

补编轮第 2334 帧约在启动后 102.4 秒，手机近景的脸、头发和卫衣可辨认。餐厅第 2557 帧恢复浅灰卫衣和衣料纹理，逆光双人在第 2306 帧仍呈低细节轮廓。补编轮两次读取的 BRDF 表与完整循环的离屏样本逐字节一致，两轮进程均正常退出。短对照保留选帧回读，正式路线关闭回读。见 `p4-bound-brdf-current-warm-opening-20261201-043223-031/verified-warm-opening-review.jpg`、`verified-warm-metrics.json` 和 `bound-brdf-comparison.json`。

当前源码加入实显帧记录后构建为 `CCD88518`。它的 `Cargo.lock` 包含诊断探针副本缺少的启动器依赖，导致缓存指纹不同。四个工作进程在 260 秒内为 `e5093c888df0bb23` 成功创建 3,071 条 PSO，核对通过 36 条人物材质以及头部形变、三角裁剪和灯光管线。验证轮 `p34-current-warm-formal-route-20261201-043925-293` 固定 Series S、720p → 1080p DLSS Quality、标准 Streamline 呈现和关闭帧生成，关闭 GPU 回读。首次 DLSS 求值在启动后 92.92 秒，第 2462 帧在 118.75 秒可辨认餐厅人物、材质和 3D 场景。更早的第 2401 帧仍有低细节人物模型。

从第 2393 帧到写入新检查点，896.53 秒内实显平均 14.34 FPS、一秒峰值 32 FPS、P95 为 116.69 ms。翻栏后步行提示第 13479 帧至警员首次入镜第 13862 帧的 38.25 秒保持前台，实显为 10.01 FPS，P95 为 133.46 ms。只计对应宿主 draw 与 DLSS 求值都增加的显示帧，该段为 9.67 FPS。翻栏前远程桌面窗口取得前台约 3.9 秒，整轮平均也低于 15 FPS，保留为诊断数据。

该轮新写入隔离 `SARC0015/v2`，写入后 10 秒有 300 个前台 3D 帧，进程以代码 0 退出。整卡显存峰值 7,790 MiB，进程 DXGI 本地用量峰值 6,980 MiB，系统可用物理内存最低 353 MiB。渲染日志未命中设备丢失或分配失败，系统日志查询无匹配项。应用日志在同一时段登记了 50 条 `LiveKernelEvent`，其中记录的 WATCHDOG 转储文件名均早于这轮启动，原始报告随运行保留。

监舍、走廊和商店的相邻实显帧保留制服印花、头发、徽章及柜台纹理，商店直射光斑仍在。室外第 13472、13479、13487 帧的背光卫衣仍近剪影。见本轮 `route-results.json`、`checkpoint-display.json`、`windows-event-date-review.json` 和 `route-appearance-review.jpg`。

进一步核对 `1cd9bc634417a981` 的实际输入，底色为 `s0+584`，材质参数为 `s0+752`，八面体编码法线使用 `s0+1168` 的 G、B、A。旧预览 PNG 只保留 RGB。第 2399 帧黑脸颊选区的底色 98.05% 为零，材质参数纹理的 RGB 全为零。第 2453 帧对应脸颊的底色中位数为 RGB (149, 91, 72)，材质参数为 (27, 27, 27)。这是光照合成所绑定的资源在帧末的预览，无法从旧 PNG 完整解码法线，也不能确认不同姿态之间的强度变化。见 `repo-baked-material-20261130/archived-local-light-inputs.json`。

在本机 RTX 5060 Laptop 上测试一张合成的 `R32_UINT` 三维纹理。着色器按浮点加载再转回整数位，与按整数加载的 8 个样本逐位一致，覆盖零、光源区间字段、全 1 哨兵以及其他位模式。开启 GPU 验证后结果相同。游戏内构建 `FBB460E4` 对第 2567、2611 帧只回读光照合成所绑定的几项输入及 DLSS 输入。两帧的 `s1+80` 为 160 × 90 × 13 的整数光源分组纹理，所有有效区间的起止索引均为 0，余项是空分组。两帧均无需触及 128 次循环保护。解码原始 GBA 后，手机和餐厅样本的面部、衣物法线连续，底色可辨。短测正常退出。见 `light-tiles-typed-load-20261201-050638-068/hardware.log` 和 `p4-local-light-inputs-opening-20261201-051242-379/local-light-inputs.json`。

同一诊断构建在室外平台取得第 14304、14353 帧的完整输入。实显画面背光卫衣接近剪影，衣料选区底色中位数仍为约 125–127（8 位），法线连续，传入光照合成的间接光纹理也有数据。在第 14304 帧相邻的日照和阴影地砖选区，底色亮度中位数为 150.59／147.01，材质参数的 RGB 中位数均为 (36, 36, 36)，平均法线方向只差 0.68°，间接光输入亮度为 1.79／1.77。到 720p FP16 DLSS 输入，亮度已相差约 7 倍（3.830／0.545）。第 14353 帧另一对地砖选区同样约 7.4 倍。发暗在超分前已出现。该对比描述了实际光照差异，地砖的理想直射光与间接光比例仍缺同机位主机参考。两个样本的光源分组至多遍历 2、3 层，未触及 128 次循环保护。下一步核对间接漫反射进入最终合成时的权重和深度遮蔽。见 `p4-local-light-inputs-terrace-20261201-051722-261/local-light-inputs.json`。

平台诊断轮为 `p4-local-light-inputs-terrace-20261201-051722-343`，保持 Series S、720p → 1080p DLSS Quality、关闭帧生成。该轮新写入隔离 `SARC0015/v2`，随后 10 秒内有 248 个前台 3D 帧，正常退出。渲染日志和 Windows 稳定性查询未记录设备丢失或分配失败。该构建启用 GPU 回读，用于光照诊断。实显帧率继续以关闭回读的固定路线验收。见 `checkpoint-display.json` 与 `windows-stability-events.json`。

隔离诊断构建 `2E8A6B1B` 在 `1cd9bc634417a981` 的同一条命令列表中回读绘制前后的 FP16 颜色目标，以及 `s0+168` 所指向的 GPU 缓冲区。第 2268、2289、2337 帧的两个系数相乘均与 1 相差不到 0.000001，CPU 快照的数值与 GPU 回读不同。三个样本读取的 256 × 256 BRDF 查找表逐字一致，蓝通道有效。第 2289 帧选取的脸颊和袖口在该次绘制前后的颜色相同，窗框选区则有变化。第 2337 帧整个 FP16 颜色目标在这次绘制前后逐字节一致。见 `p4-local-light-composite-20261201-054147-630` 的 `measured-light-weights.json`、`local-light-inputs.json` 及 `local-inputs-2289.jpg`。

回溯第 2399、2453 帧的命令清单，两帧分别有多次相邻的绘制写入同一个光照目标。离线转译核对 `1cd9bc634417a981` 与 `48e74d16cbfa45e3` 是普通材质的方向光及无方向光变体。二者均读相同槽位的间接光纹理、BRDF 查找表和成对系数，并输出同样格式的两个目标。还存在湿润、清漆和水下材质变体。定位暗部时，需要确认角色或地砖实际由哪个变体写入。见 `repo-baked-material-20261130/local-light-neighboring-passes.json` 和 `light-composite-variants/translated`。

室外平台第 14785 和 14839 帧复现背光卫衣发黑。这次对同一绘制前后的 FP16 目标逐像素比对，两帧背部选区各 900 个像素的 RGB 均逐位一致。选区亮度中位数在绘制前已为 0.246／0.394，超分输入为 0.248／0.397。第 14839 帧相邻的阴影和日照地砖，底色亮度为 146.8／151.9，平均法线相差 1.30°，间接光输入为 1.645／1.643，方向光变体绘制前亮度已为 0.512／3.267，绘制后为 0.473／3.391。两帧 GPU 系数的乘积仍约为 1。这把卫衣和主要反差的排查范围推到该次绘制之前，后续沿同一 FP16 目标找更早的写入者。见 `p4-local-light-composite-20261201-054147-630/measured-light-weights.json`。

该诊断轮在两次回读之间留出 10 秒前台样本，实显为 9.50 FPS，P95 为 149.89 ms。提交准备中位数为 96.65 ms，其中 GPU 在提交线程工作时仍空闲约 33.35 ms。该轮在平台采样结束后有约 3.8 秒失焦，恢复前台后新写入隔离检查点，写入后 10 秒有 277 个前台 3D 帧。正常退出，Windows 稳定性查询无匹配事件。证据见采集目录的 `terrace-frame-window.json`、`terrace-submit-window.json` 和运行目录 `p4-local-light-composite-20261201-054147-693/checkpoint-display.json`。

从 cool_fox #188 适配 `VICTORY_LIST_KEEP_FAST=1`，在命令列表复用动态描述符视图时先比较宿主资源标识。已有同一资源时避开一次加锁与 COM 引用的增减，资源替换与清空仍在原槽位锁下同步更新标识。开关默认关闭。262,144 个动态槽在开启时每个视图堆增加约 2 MiB 主机内存，持久视图槽无需增加空间。两种配置的描述符测试各通过 64 项、跳过 1 项，覆盖资源替换、再次绑定和清空。隔离构建 `2F3F1761` 的两种配置均识别同一个键下的 3,071 条预编译管线，键为 `e5093c888df0bb23`。固定分辨率和渲染参数后，在相同暖缓存上单独比较开关前后的帧时间及纹理重新入镜。证据见 `repo-baked-material-20261130/list-keep-fast-descriptor-*-tests.log` 与 `list-keep-fast-cache-check-20261201`。 [cool_fox #188](https://github.com/DoubleGhosty/cool_fox/pull/188)

构建 `7A58FA0B` 对一个 624 × 352 的同帧 FP16 区域采样。每一对图像在同一命令列表上分别取自相关绘制或调度前后。第 13915、13967 帧室外卫衣选区各 900 个像素，在普通材质方向光、无方向光及已采到的湿润、水下变体前后 RGB 均逐位一致。`CS_ApplyCombinedDeferred` 将该选区的线性亮度中位数从 0.28445／0.41776 提至 0.29032／0.42297。旧第 14508 帧命令清单确认四个 `PS_ResolveDeferred` 变体与角色前向材质使用同一颜色目标，后续优先核对这些变体的实际写入以及前置间接光。命令清单的记录顺序会跨列表交错，回读对按同一列表及同一姿态核对。见 `p4-scene-writers-20261201-060418-024/scene-writers.json` 和 `repo-baked-material-20261130/terrace-earlier-writer-names.json`。

`p4-scene-writers-20261201-060418-088` 正常退出，Windows 稳定性查询无匹配事件。新检查点写入后 10 秒有 184 个前台 3D 帧。平台两次回读之间的 10 秒前台样本为 9.20 FPS，P95 为 149.74 ms。该轮在较早的室内移动时出现约四秒失焦，用于光照诊断。性能开关的收益另以无回读前台路线测量。

对第 14508 帧命令清单与重新转译的 DXIL 逐条核对，四个 `PS_ResolveDeferred` 变体读到相同的 `s0+832` 深度、`s0+984` RGBA8 材质纹理、`s0+464` 共享指数纹理及 `s1+72`、`s1+88`。四个程序都读取材质纹理 alpha 的 bit 7。其中 `2de553a08b3f5873` 还按深度和 `s1+112` 常量决定是否读取间接光输入。它们在同一命令列表写入同一张 FP16 目标，后续需要对齐每次写入与衣料、地砖处的材质掩码。证据见 `repo-baked-material-20261130/resolve-deferred-bindings-14508.json` 和 `resolve-deferred-offline`。

独立诊断构建 `B0FCC068` 记录上述四个变体与两个角色前向着色器写入同一 FP16 目标前后的选区。它还采集首个延迟光照变体的深度、材质标志和光照输入，以及 `s0+96` 的 GPU 数据和 `s1+112` 常量的 CPU 快照。铁丝网机位本轮暂缓实测。

该构建的开场第 2235 帧，720p DLSS 输入中右侧人物的脸呈多边形轮廓，浅色衬衫仅有大块明暗，左侧人物的针织纹理可见。前台实显第 2234 帧仍有浅色无图案衬衫，第 2236、2237 帧同一镜头已能辨认衬衫花纹、头发和饰物。首个查看到清楚花纹的实显距第 2234 帧 0.617 秒。该轮启用了 GPU 回读，这个时间不能作为正式恢复时限。异常在超分前即存在，仍需对齐相关几何、纹理上传与 PSO 的就绪时序。见 `p4-resolve-writers-20261201-071134-384/opening-material-evidence.jpg` 和 `opening-material-evidence.json`。

室外平台第 14867 和 15033 帧，四个 `PS_ResolveDeferred` 变体每个在 624 × 352 FP16 选区内的 RGBA 均逐位不变。首个变体之前的 720p `R32` 深度和 `R11G11B10` 回读两帧均全零，RGBA8 材质分别仅有 23 和 28 个字节非零。旧第 14508 帧的四个变体均录制了使用同一参数地址的间接 draw，读取 `R32` 深度，写入另一张主 G-buffer 用的深度，PSO 的颜色写掩码为 `0xf`。实际有效顶点数、实例数和绑定深度为何为空仍待验证。当前第 14867 帧的卫衣选区在 `CS_ApplyCombinedDeferred` 前后的线性亮度中位数为 0.45930 和 0.46403，后者与同帧 DLSS 输入一致。第 15033 帧只有阶段回读，未取得同帧 DLSS 输入。这次启动的日志缺少 `draw` 模块，当前帧的绑定标识和 CPU 常量未保存。诊断入口已补上该日志过滤项。见 `p4-resolve-writers-20261201-071134-258/resolve-surface-evidence.json` 和 `scene-writers.json`。

平台两次回读之间的 10 秒前台样本为 9.80 FPS，P95 为 133.51 ms，作为诊断轮记录。进程正常退出，系统事件查询为空。新检查点写入后 10 秒有 286 个前台 3D 帧。见运行目录 `checkpoint-display.json` 和采集目录 `terrace-frame-window.json`。

隔离构建 `55B09FE4` 额外回读这四个间接 draw 经夹紧后实际交给 GPU 的参数。采集时恢复参数缓冲的 `INDIRECT_ARGUMENT` 状态，并在同帧记录传入计数地址及写入的深度资源。见 `repo-baked-material-20261130/resolve-indirect-build.log`。

`55B09FE4` 的平台第 14103 帧记录四个变体共用同一参数地址，实际送给 GPU 的记录均为 360 个顶点、0 个实例，未覆盖像素。第 14269 帧取得第一个变体的同样记录。这两帧的 `s0+832` 读取同一张 `R32` 深度，整张回读全零。四个变体在第 14103 帧使用相同输入，录制时 CPU 常量的间接光门限为 0。GPU 夹紧因预算拒绝时会同时清零顶点数和实例数，这次保留的 360 个顶点将排查范围缩到实例数的源值及批处理读取时序。旧帧的固定表记录没有找到覆盖该参数范围的 UAV，动态索引和 CPU 写入仍需追踪。深色衣料斑块在第 14269 帧的首个变体前已可见。该帧余下三个变体和 DLSS 输入未完成回读。证据见 `p4-resolve-indirect-20261201-073437-141/deferred-resolve-inputs.json`、`scene-writers.json` 和 `terrace-deferred-resolve-review.jpg`。

本轮在两次平台回读之间的 10 秒前台样本为 9.80 FPS，P95 为 133.14 ms。进程正常退出，稳定性查询为空，新检查点写入后 10 秒有 274 个前台 3D 帧。独立构建 `FE5E31FA` 已编译，可在同一绘制前并列采集宿主源缓冲和夹紧结果，并记录批处理分支及录制时 CPU 快照。待用同机位判定源缓冲与批量读取是否一致。见 `p4-resolve-indirect-20261201-073437-305/terrace-frame-window.json` 和 `repo-baked-material-20261130/resolve-raw-draw-build.log`。

`FE5E31FA` 在第 14440 和 14502 帧取得五组三方对照。录制时的 CPU 参数、对应绘制前的宿主源缓冲和 GPU 实际使用的参数逐字相同，均为 `(360, 0, 0, 0)`。这些绘制实际走了批处理分支，零实例值已经出现在源数据中。两帧回读的 `R32` 深度、RGB9E5 和 `R11G11B10` 均全零。还核对了顶点着色器 `24abbd85477b8da6`，每个瓦片对应六个顶点，从 `s0+544`、`s1+32`、`s1+80` 读取三个 2 × 2 的掩码来决定是否输出。旧第 14508 帧清单中这些具体资源只在该顶点着色器的 SRV 表出现。当前证据把调查推进到源数据和瓦片启用条件。见 `p4-resolve-raw-20261201-075758-248/raw-argument-consistency.json` 与 `repo-baked-material-20261130/deferred-tile-vertex-offline`。

本轮平台两次回读间的 10 秒窗口为 9.70 FPS，P95 为 133.43 ms。正常到达并写入首个检查点，此后 10 秒记录到 286 个前台 3D 帧，正常退出。此轮有回读，仅用于定位光照。见 `p4-resolve-raw-20261201-075758-337/checkpoint-display.json` 和 `terrace-frame-window.json`。

复核旧平台第 14508 帧，278 个录制绘制把同一张 720p FP16 场景颜色设为首个输出。两组 `PS_Textured_Eight` 变体共 206 个绘制，主要分布在两个列表。其 `s0+832` 绑定主深度，`s0+1440`、`s0+1848` 均绑定前述 `PS_ResolveDeferred` 读取的辅助深度。同一帧包含主、辅助深度，后续只在有效场景颜色绘制前后读取这两张图和选区，核对辅助深度是否进入实际着色分支。提取的四个变体和 `PS_DistantLights` 共五份均完成离线 DXIL 输出。帧清单只证明录制和绑定，画面覆盖待同帧回读确认。见 `repo-baked-material-20261130/front-scene-shaders-offline-20261201/archived-screen-srvs.json` 与 `offline-translate.log`。

原生指令确认四个 `PS_Textured_Eight` 变体均有四个纹理读取点。`s0+1440` 的深度在部分模式下参与像素剔除，`s0+1848` 与 `s0+1120` 的值参与后续着色分支。旧第 14508 帧的 206 个绘制在 `s0+1120` 均绑定同一张 1 × 1 纹理。分支模式来自 `s1+0` 的 128 字节缓冲区 SRV，读取字节偏移 `0x7c`，其值与逐像素条件共同决定是否读取辅助深度。隔离探针每个触发帧记录一条命令列表，采集首个匹配绘制前的深度和模式、列表结束时的 FP16 场景颜色，并汇总列表中匹配调用的录制期模式。列表前后结果可定位色差与深度输入，具体着色器的独立贡献需结合绘制覆盖。见 `repo-baked-material-20261130/front-scene-shaders-offline-20261201/forward-depth-usage.json`。

隔离构建 `5B4A3A3E` 的缓存复验识别 `1249dc655558d783` 下的 3,071 条预编译管线。开场第 2302、2317、2365 帧在同列表取得颜色前后及主深度。前三个列表分别改变 844、0、115 个选区像素。第 2302 帧的变化集中在背景车辆，人物低模和缺少脸部细节在列表执行前已经存在，并继续进入 DLSS 输入。第 2317 帧的手机侧脸已有眼眉、头发和衣料细节。三个样本的 `s0+1440`、`s0+1848` 均绑定 1 × 1 备用纹理。此构建的模式采集按常量描述符处理，没有读到实际使用的缓冲区 SRV，诊断源码已改用缓冲区范围并只读所需的四字节。见 `p4-forward-scene-lists-20261201-091628-022/forward-scene-depth.json` 和 `scene-writers-2302.jpg`。

同一构建的室外平台第 14088、14145、14308 帧取得同列表的主深度、辅助深度和 FP16 颜色前后。三帧主深度均有大量非零值，辅助深度的 921,600 个像素均为零。三个列表在 624 × 352 选区内只改变 11、129、5 个 RGB 像素，且这些变化均保留到了同帧 DLSS 输入。卫衣和日照路面选区 RGB 在列表执行前、列表结束及 DLSS 输入三个阶段均逐位一致。三帧中卫衣／路面线性亮度中位数分别为 0.346／2.024、0.496／2.362、0.869／6.620。背光反差在采样列表执行前已经存在。这些结果覆盖实际采到的三个列表，辅助深度为何为空仍待结合材质分支确认。见 `forward-scene-depth.json`、`scene-writers.json` 和三个 `scene-writers-*.jpg`。

旧帧的固定绑定清单中，`CS_GenerateMaterialMasks` 也把同一 FP16 目标绑作 UAV。旧第 14807、14867、15033 帧，该调度前后的卫衣、阴影边缘与亮路面选区均逐位一致。新探针保留对这一调度的入口，可与前向列表在同一触发帧比较，确定断点后继续沿更早的颜色、材质或间接光生产者追溯。本轮诊断正常写入新检查点，之后 10 秒有 256 个前台 3D 帧，正常退出，Windows 稳定性查询无匹配事件。见 `p4-forward-scene-lists-20261201-091628-123/checkpoint-display.json`。

修正后的隔离构建 `532CE2E6` 复用同指纹下 3,071 条预建管线，开场短测正常结束。第 2536、2543、2600 帧首个匹配绘制的录制期值和 GPU 缓冲回读均为模式 3。三个列表分别记录 13、10、72 个匹配调用，录制期读值也均为 3。第 2536 帧的 `CS_GenerateMaterialMasks` 改变了约 9.07% 的选区，主要是窗框及人物之间的背景；其输入与同触发帧的前向列表及 DLSS 输入画面姿态不同。追溯跨列表颜色时需要记录直接队列的实际 GPU 执行顺序，并核对颜色是否属于同一画面。室外模式以及较早颜色通道仍待验证。见 `p4-forward-scene-modes-opening-20261201-093632-895/forward-scene-depth.json` 和 `scene-writers-2536.jpg`。

隔离构建 `7C81BA5D` 用直接队列 GPU 时间戳排列第 2381 帧的 11 份颜色回读。全部来自同一宿主纹理，手机侧脸在各次回读中姿势一致。材质掩码、局部光、延迟光照合成及前向列表依次位于 DLSS 输入前。该前向列表前后选区的 219,648 个 RGB 像素逐字相同。首个匹配绘制为模式 3，剔除开关位未启用，掩码绑定格式与探针预期不符，本帧没有掩码回读。餐厅机位未捕获，采集后段发生失焦，进程正常退出。结果验证了颜色回读的排序方法，阴影过暗的目标机位仍需测。见 `p4-scene-gpu-order-opening-20261201-100136-932/scene-gpu-order.json`、`scene-gpu-order-2381.jpg` 和 `forward-scene-depth.json`。

第 2381 帧的侧脸、卫衣及窗户选区单独核对亮度。卫衣从无方向局部光后 0.07342 降到延迟光照合成前 0.04143，合成后回升到 0.04464，并与同帧 DLSS 输入的中位数一致。期间侧脸从 0.16413 上升到 0.16914。卫衣降幅约 44% 的区间位于 DLSS 前约 5.49 至 2.42 ms。该区间尚缺直接回读。旧开场命令记录中，扩散与散射程序、天空程序和皮肤次表面散射曾绑定同一 FP16 颜色输出，录制记录不能证明它们写入了第 2381 帧的卫衣。见 `scene-writer-2381-regions.jpg` 和 `repo-baked-material-20261130/opening-scene-bound-writers.json`。

开场排序诊断改用画面匹配确认「九个月前」和餐厅服务员，取消按秒数兜底触发，并在触发前校验 WTF 窗口仍在前台。回放六轮历史实显截图，含餐厅前台截图的五轮均正确匹配，最早在首次 DLSS 后 23.03 秒出现，早于旧窗口的 25 秒下限。失焦轮仅匹配到逆光双人，未标记餐厅。PowerShell 和 Python 语法核验通过，前台触发改动需实机复验。见 `repo-baked-material-20261130/scene-order-cue-replay.json` 和 `scene-order-cue-replay.jpg`。

隔离构建 `C5336848` 把扩散与散射 `731a39171b568298`、天空 `348e1e8c414c7eca` 和次表面散射 `e070816c3b889df0` 加入时间戳及颜色回读。构建通过，同一指纹 `1249dc655558d783` 的 3,071 条 PSO 均已就绪，无新编译项。新版开场诊断使用 `runtime-scene-gpu-order-lighting-20261201`，先核对两处固定镜头的阴影来源。该构建新增回读尚无前台结果。见运行时的 `engine-sha256.txt`、`cache-check.log` 及 `repo-baked-material-20261130/scene-gpu-order-lighting-build.log`。

回溯旧构建的第 2396 帧，同姿势的卫衣在无方向局部光之后为 0.16219，天空绘制之前为 0.06832。天空绘制及扩散散射各自前后，选区的 2,450 个 RGB 像素逐位不变，延迟光照合成后为 0.08601，并与超分输入一致。这组旧回读缺跨列表 GPU 时间戳，和第 2381 帧共同缩小调查范围至两个取样点之间。餐厅第 2298 帧，无方向局部光将天花板选区从 0.18494 降至 0.14710，同次绘制前后服务员上衣与 Lucia 脸颊的 RGB 逐位一致，延迟合成后该天花板为 0.1743，DLSS 输入为 0.1767。已采到的次表面散射单次绘制在这些选区均无变化，其他同着色器绘制仍待核对。选区与逐次结果见 `repo-baked-material-20261130/archived-scene-writer-shadow-regions.jpg` 和 `archived-scene-writer-shadow-evidence.json`。

`p4-scene-gpu-order-lighting-opening-20261201-120044-726` 以 `C5336848` 在前台抓到逆光双人第 2330 帧及餐厅第 2393 帧，进程及采集脚本均正常退出。第 2330 帧从第一份回读到 DLSS 输入均可见低细节多边形人脸。方向局部光令左右所选脸部亮度中位数各降约 19% 和 9%，延迟合成只小幅回补。天空、扩散散射、采到的次表面散射及前向列表未恢复面部细节。开场首次 DLSS 附近日志报告 599 条 PSO 仍待建，另记录因管线待建跳过约 142.5 次操作／帧。这组计数不能定位第 2330 帧缺少的具体绘制。

同一构建第 2393 帧中，天空绘制前服务员面部已可辨认。延迟合成将天花板选区从线性亮度 0 补至 0.02816，DLSS 输入为 0.02968。远处灯光和扩散散射记录在这次 DLSS 前。材质掩码及有方向／无方向局部光的六份回读实际位于这次 DLSS 后 55–63 ms，无方向局部光随后清黑了相同天花板选区。跨阶段对照需核对 GPU 时间戳，单靠帧号会把这次清黑误归因给已捕获的 DLSS 输入。两处首个前向绘制均为模式 3，剔除标志位关闭。见 `p4-scene-gpu-order-lighting-opening-20261201-120044-551/scene-gpu-order.json`、`scene-gpu-order-2330.jpg` 与 `scene-gpu-order-2393.jpg`。

描述符开关实显对照使用带帧追踪的隔离构建 `828F4C5E`。两种开关状态均识别 `e5093c888df0bb23` 下的 3,071 条预编译管线。第一次误用了无帧编号的 `2F3F1761`，正常提前结束该轮，未纳入实显统计。匹配路线的启动入口现在在打开游戏前检查帧追踪支持。

开启轮 `p2-list-keep-fast-1-20261201-063158-527` 全段前台 3D 测量为 850.28 秒，平均 15.97 FPS、一秒峰值 32 FPS、P95 为 100.33 ms。翻栏恢复步行首个提示帧为第 14149 帧，首个抓捕警员可见帧为第 14543 帧。该段为 394 帧／39.403 秒，平均 9.9992 FPS，P95 为 133.31 ms。只计宿主 draw 与 DLSS 求值都增加的实显，整段为 15.11 FPS，室外为 9.52 FPS。检查点写入后 10 秒有 292 个前台 3D 帧，正常退出。整卡显存峰值 7,500 MiB，进程 DXGI 本地使用峰值 6,873 MiB，系统可用物理内存最低 537 MiB。见 `route-results.json` 及 `checkpoint-display.json`。

开启轮第 2316 帧在启动后 102.41 秒显示可辨认的手机近景、面部及衣料。手机、餐厅、监舍和商店均留有相邻样本，商店仍保留回忆段的直射高光。平台第 14168、14175、14181 帧的背光卫衣仍接近剪影。见 `keep-fast-1-continuous-scene-review.jpg`。

关闭轮 `p2-list-keep-fast-0-20261201-065029-615` 全段前台 3D 测量为 873.85 秒，平均 15.17 FPS、一秒峰值 31 FPS、P95 为 116.48 ms。第 13944 帧为已保存全图中首次出现移动提示，第 14315 帧为首个警员入镜。室外段为 371 帧／39.286 秒，平均 9.44 FPS、P95 为 133.99 ms。只计 draw 和 DLSS 求值都增加的实显，整段为 14.41 FPS，室外为 9.19 FPS。开场第 2369 帧在启动后 102.30 秒显示可辨认的人物和场景。测量区间开始前曾失焦约 3.65 秒。检查点写入后 10 秒内有 266 个前台 3D 帧，正常退出，Windows 稳定性查询无对应事件。室外开端第 13944 帧卫衣仍接近剪影。

两个运行清单在排除每轮独有的路径、时间与 PID 后，唯一差别为描述符开关。开启轮室外提交准备的中位数从 100.40 降至 95.50 ms，GPU 在提交线程工作时空闲的中位数从 36.10 降至 32.30 ms。关闭轮整卡显存峰值为 7,796 MiB，进程 DXGI 本地用量峰值为 7,067 MiB，系统可用物理内存最低 289 MiB。两轮的内存余量不同，当前仅完成先开后关的一组对照，保留开关默认关闭。两轮均通过全路线的平均帧率和峰值门槛，室外低于 10 FPS。见 `repo-baked-material-20261130/list-keep-fast-route-ab.json` 和两轮各自的 `route-results.json`。

`victory warm` 现在只把编译成功的管线记入 `warm-done.txt`。用一个管线记录和缺失着色器容器构造的失败用例中，旧构建第二次报告已完成并跳过，构建 `FACA6FC4` 的两次运行都重新尝试且完成记录为空。另在隔离缓存测试应用管线库持久化，36 条人物材质 PSO 两轮均创建成功，但空库未产生磁盘文件。阴影遮罩清理计算 PSO 创建后保存 2,506 字节，第二次从该文件加载。实验没有改变静态采样器的缓存规则，也不足以证明已消除开场加载顺序差异。证据见 `upstream-4003-runtime/app-library-probe-20261201-032836-017` 的 `refused-*` 日志和 `application-probe-result.json`。

`v2026.11.29.02` 默认关闭该版本的物理页渲染目标别名，并恢复立即建立深度纹理的彩色副本，以处理移动时的方块残影。`v2026.11.29.03` 则调整 Wave64 计算转译顺序，在简单转译路径不可用时优先尝试双半波折叠。上游在空着色器缓存的 Series X 植被场景验证了闪烁修复。WTF 若采用这组转译顺序，用空缓存核对实际 dispatch 与画面，再用暖缓存记录 GPU 帧时间。[方块残影修复](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.29.02) · [Wave64 热修](https://github.com/trustno1-coder/VIctory-NVIDIA/releases/tag/v2026.11.29.03)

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

参照 `880ccb5` 修正两处 `slDLSSGGetState` 读取。返回警告 39 时使用已经填好的状态，设置倍率时仍按 SDK 报告的生成上限裁剪，呈现后累加 SDK 报告的实际呈现帧及状态。其他错误沿用 2× 保守上限和跳过统计。12 项 Streamline 测试通过，新增的 ABI 模拟测试覆盖返回 0／39 时的生成上限 5、呈现帧数 2 和状态值，以及返回错误时忽略缓冲区数据。见 `repo-baked-material-20261130/dlssg-vram-warning-tests.log`。[上游修正](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/880ccb56fc357b0050cbbe8906510b9b0894da20)

包含修正的独立诊断引擎 `063FB7B4` 构建通过，位于 `runtime-dlssg-vram-warning-20261201`。RTX 5060 Laptop 真正超出预算时的 SDK 呈现统计仍待同一机位复核。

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

后续复跑使用同一 `260B0C77` 引擎和相同隔离存档、缓存及设置，依次关闭与开启无深度反射估算。各轮 13 个日志汇总窗口分别记录 0 和 2,463 次无深度估算调度。手机与正脸样本均通过前台及宿主帧对齐，画面均可辨认手机、面部和衣领。手机匹配片段约 2 秒，关闭轮 44 帧，实显 **21.12 FPS、P95 66.54 ms**，开启轮 38 帧，实显 **18.69 FPS、P95 116.10 ms**。正脸片段约 1 秒，分别为 12.80 与 13.12 FPS。手机实显帧范围为关闭轮第 2630 帧至第 2674 帧前、开启轮第 2632 帧至第 2673 帧前。开启轮开场曾失焦，手机和正脸统计区间的两轮均保持前台。短样本中的 PSO 就绪与内存压力未做逐帧控制。保留无深度反射估算默认关闭。运行目录为 `p4-reflection-bound-0-standard-20261129-183432-232` 和 `p4-reflection-bound-1-standard-20261129-185548-685`，指标见 `p4-reflection-bound-validation/opening-display-rerun.json`。

上游 `5986a64` 记录了 RTX 5080 同时关闭 `THIN` 和 `JOIN_PARTS` 后，人物头部恢复、帧率从约 14 提升到 21–28 FPS。WTF 的启动配置仍使用 `THIN=1` 和 `JOIN_PARTS=8`。本机先把 `JOIN_PARTS` 降为 `1`，再单独关闭 `THIN` 并显式保留 `ASYNC_SUBMIT=1`，用同一隔离存档、镜头、缓存来源及实际渲染尺寸复测。对齐深度和 G-buffer 中的面部轮廓、首次 PSO 就绪、描述符用量和前台实显帧时间。[提交 5986a64](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/5986a64dd766702cc3dea146ad29bf5e4331c196)

已移植 `1d3b414` 的描述符回收修复。按列表拆分等待的提交路径现在会在同步执行返回后归还已完成部分的动态描述符槽。定向验证使用 `THIN=0`、`ASYNC_SUBMIT=0`、`QUEUE_WAIT=1`、`SPLIT_WAITS=1`、`CUT_WAITS=0`（均为 `VICTORY_` 开头的环境变量），用诊断记录核对存在先执行的列表，再比较动态描述符用量。该配置单独验证同步路径，性能比较仍使用日常异步路径。[提交 1d3b414](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/1d3b4143abea2a3835cb55b4b657d1f0f5e8da9b)

已移植 `74d6f240` 的纹理别名生命周期修复。宿主准备别名复制时，会在资源表锁内持有源纹理引用，直到复制命令录制完毕。原有命令列表继续持有宿主资源供 GPU 执行。该路径也用于部分光照贴图。纹理引用生命周期测试和六项启动参数测试通过，合并候选的发行构建留在隔离目录。实际缺纹理和黑阴影需按相同镜头复测。[提交 74d6f240](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/74d6f2408bd9f0a6b99fb72b6583623f95e7e5d9)

另已移植 `d8b258a`。对于按需 mip 纹理，调整 SRV 起始级别后保留以资源 mip 0 为原点的 `ResourceMinLODClamp`。2D 和 2D 数组描述符测试通过。本机 D3D12 硬件采样测试也通过，最低级别为 3 时，调整前后的视图均采到该级别的值。日常配置关闭按需 mip，手机和货架模糊继续按相同镜头排查。本轮隔离发行构建前缀为 `B888D3BD`，同源实显采集构建为 `5C541513`。[提交 d8b258a](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/d8b258a)

来自上游 PR #58 的 `4eead678` 和 `144aca0f` 已接入 placed SRV/UAV 的创建路径。资源结构填充和视图类型未使用的字段统一置零，使语义相同的视图复用记录。有效字段、客体地址、控制台扩展字段和未知视图类型的原始字段均保留。描述符测试 60 项通过、1 项跳过。固定手机近景、监舍转身和货架重入镜时，记录描述符表增长、进程私有提交量、P95 和缺失部位。上游报告提及开场面部彩块，仍需在本机核对缺头及纹理细节。[上游 PR #58](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/58)

上游 `3f6ba011` 在提交时复查纹理是否已被宿主写入，针对迟到的上传覆盖已烘焙皮肤。上游 RTX 5080 的酒馆样本中，异常由约 5/10 轮降到 0/5 轮，同段仍为 24–25 FPS。WTF 已启用提交前上传。移植前需核对同一列表中先上传、再局部复制的顺序，以及游戏资源释放后地址复用的情况。该样本用于排查面部材质错乱，缺头仍按深度、G-buffer 和 PSO 就绪时间排查。[烘焙纹理修正](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/3f6ba0116fd1bce95f78e66b5ad00558768a0501)

水下的 `926c46bab3b86bd6` 与体积光的 `5dc3b25986622949`、`6f225b641c5b0708` 分别验证。后两条管线仍见于本机室外路线的跳过统计。上游 `64d4931b` 引入的 Wave64 循环和组共享内存初始化可作为水体体积光对照。在「去钓鱼」同一机位核对实际调度、暗块、反射连续性和 GPU 帧时间。旧路径单开水光时曾出现暗块，并增加约 15 ms 的 GPU 帧时间。[上游提交 64d4931b](https://github.com/trustno1-coder/VIctory-NVIDIA/commit/64d4931b)

`C5336848` 在 Wave32 离线验证三份归档程序。默认宽波分支分别合并 4、7、29 处分支，三份均生成 DXIL 并通过验证。单独设置 `VICTORY_WAVE_WIDE=0` 后三份均未生成 DXIL。旧 cool_fox 构建 `3DEFDF47` 在 Wave32 上也通过三份 DXIL 验证，`VICTORY_WAVE64_PAIRED` 两侧的输出哈希逐项相同，单靠该开关无法得到新的水光对照。#4496 依赖 WTF 当前转译器尚未接入的折叠路径。故障是否改善仍须用「去钓鱼」的实际画面和 GPU 帧时间验证。见 `repo-baked-material-20261130/water-wave32-check-20261201`。[上游折叠候选](https://github.com/trustno1-coder/VIctory-NVIDIA/pull/4496)

室外复跑 `p2-card-range-accept-20261129-183827-141` 的第 14509、14754、14837 帧可见店内兜帽、衣物与柜台的直射高光，对照[商店回忆段主机画面参考](#商店回忆段主机画面参考)检查其分布和相邻暗部。第 14926 至第 15096 帧的栏前机位可见街面亮斑与近处暗部。原始桌面帧在该轮 `desktop` 目录，前台标记可用 `displayed-frames.csv` 核对。下一次同机位对照补采调色前、超分输入和输出。

`p4-paired-exposure-checkpoint-20261130-113223-609/cue-outdoor-alley.jpg` 拍摄于翻栏后的室外平台。用户提供的狭窄巷道镜头以铁丝网、墙面和落在路面上的树影定位，须补采该处的连续帧。

在门外步行样本 `p4-exposure-transition-control-20261130-065334-926` 第 16748 帧，背光路面选区与日照路面选区的超分输入线性亮度中位数为 0.183 与 4.537，最终 10 位亮度中位数为 130 与 954。背光路面选区对应的间接光读取纹理全部有非零数据，且第 16748 帧的整张该纹理与校正阶段输出逐像素一致。历史光照读取纹理也与其写入端逐像素一致。这组回读验证了资源内容，下一步需要同时记录实际绑定槽。翻栏后的第 18166 帧只保留了调色阶段资源，围网窄巷需另采光照与材质阶段。见 `repo-baked-material-20261130/outdoor-16748-light-inputs.json` 和该轮 `outdoor-grid-16748.jpg`。

隔离诊断构建 `6803D58D` 已加入灯光采样视图记录。只在选定帧记录间接光、反射和灯光合成着色器固定表项的客体视图、宿主槽、所属纹理尺寸和格式，包括命令列表复制后的动态表槽。记录反映命令录制时的描述符状态，需结合对应帧的 GPU 阶段数据判断。该构建通过发行诊断编译，识别原键 `326d5cdb2b9b0cb0` 下的 3,047 条预编译管线。可用 `repo-baked-material-20261130/Measure-MaterialInputs.ps1 -LightingSlots` 做开场采集，配套编译和缓存核对日志为 `build-lighting-slot-probe.log` 和 `lighting-slot-diagnostic-cache.log`。围网窄巷异常帧和无探针的正式帧率仍待实机验证。

复核固定路线 `p4-brdf-traced-candidate-262144-current-route-20261130-192755-320` 第 15191 至 15581 帧，角色从翻栏后一直在平台区域，脚本的最后一条输入为翻栏。平台第 15390 至 15402 帧还能看到从灰暗到暖色的过渡，期间 DLSS 连续求值。旧 `outdoor-alley` 画面命中点是第 15413 帧的平台，不能作为围网机位。见 `repo-baked-material-20261130/outdoor-walk-15184-15581.jpg` 和 `outdoor-platform-transition-15378-15424.jpg`。

独立诊断路线 `Measure-ExposureRoute.ps1 -LightingSlots -MatchedOpening` 在平台识别到移动提示后按画面提示前进并双按左摇杆，保存沿途编号帧，按铁丝网、墙面及树影逐帧核对机位。构建 `40BC9060` 额外记录客体 SRV 是 1D、2D、3D 或立方体，可用 `Analyze-LightingSlots.py` 筛出没有宿主纹理的 3D 或立方体槽位。已核对诊断脚本使用 Series S、1080p 输出上限、DLSS Quality、标准呈现和关闭帧生成，构建识别原缓存键的 3,047 条管线。诊断路线的跑步输入与固定帧率路线有差异。是否进到窄巷及其采样槽位仍待前台实测。

#### 超分阶段回读

DLSS 诊断轮 `stage-dlss-20261128-231652-330` 使用引擎 SHA-256 前缀 67F493FE、Streamline 2.14.16 和关闭帧生成的 Quality 设置。第 2692 帧的 G-buffer 与深度能看到脸、头发和衣物轮廓。柜台与衣物的大片暗区已出现在 720p 超分输入，线性亮度中位数从输入的 0.00242 到输出的 0.00245。商店阴影、门口曝光和缺脸帧需按对应机位补采。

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

以同一运行基线对照纹理、光影和室外帧时间，每轮只切换待验证的改动。先追踪阴影里的细节在哪个阶段丢失，同时用固定室外段采样定位慢帧。每处画质异常对齐输出帧、上游通道输入及对应的资源更新，确认缺陷最早出现的阶段后再改代码。优先采用已有清晰画面的同机位、同动作样本，供最终构建复测。

1. **P4 阴影细节、门口曝光和反射。** 先固定「九个月前」逆光双人、餐厅服务员及铁丝网旁巷道的机位，检查连续帧中的面部、头发、衣料和路面细节。用少量同帧回读对齐 G-buffer、调色前颜色及超分输入、输出，定位阴影细节首次丢失的位置。分别对照间接光的深度绑定与资源状态修正，以及默认关闭的 `-SdrToneCurve`，同步测帧时间。商店回忆段用主机图核对高光分布，验收柜台、货架和地砖的背光材质。门口另采连续帧，记录曝光收敛时间。

   DLSS Quality 与游戏原生 FidelityFX 均按 720p 输入、1080p 输出和关闭帧生成对照，同机位验证水面反射连续性。单次反馈和 `VICTORY_AMBIENT_SETTLE=250,3`（独立 `cool_fox-fork` 的 `53f23cf`）的旧画面可用于阶段定位。眼部另查材质输入和 `CS_RayMiss` 替代输出。反射通道 `06bb6e728c7c99bf` 日志报告找不到射线图或深度。先核对表 1 偏移 96 的 640 × 360 `R32_FLOAT` 输入、深度语义、投影和资源状态，再用玻璃和湿表面的连续帧验证。当前基线关闭 BVH 构建，单独开启曾以 `0xc0000005` 退出。先验证间接光和反射替代路径，再定位 BVH 失效阶段并测其画面、帧时间和显存影响。另见 [RTX 2070 SUPER 渲染对照](#rtx-2070-super-渲染对照)。

2. **P3 缺头、缺纹理和模糊。** 固定手机近景、监舍转身和商店货架的机位，采集静止及重新入镜的连续帧。先核对深度及 G-buffer，再对齐绘制跳过原因、PSO 就绪、描述符和 mip 上传，先隔离头部混合形状管线 `61e54e90adccaf6a` 的提前准备和首次调度，再核对三角裁剪堆重定位程序 `02384a60fda6f2d0` 的 GPU 输出和下游读取。用独立 `cool_fox-fork` 的 `c36f9f4` 与 `ca7e21a` 作为输出对照。保持同一机位、停留时长和输入，单独测试 `Told::Recheck`（`8c23f18`）和 2 GiB 与 3 GiB 渲染目标预留。追踪材质描述符、纹理内容版本、mip 上传与驻留，记录纹理重新入镜后的恢复时间。若确认可见纹理受 DXGI 动态预算限制，验证可见 mip 优先上传和驻留，并让因预算推迟的队列项随预算变化重试。用少量同帧回读比较 720p DLSS 输入和 1080p 输出。若细节在 DLSS 阶段丢失，再核对运动向量尺度、抖动、曝光和镜头切换时的历史重置。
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
