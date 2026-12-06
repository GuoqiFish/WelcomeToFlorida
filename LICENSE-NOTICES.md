# 许可证说明

本仓库包含多个源码项目和外部材料。根目录 LICENSE 中的 Unlicense 仅适用于
WelcomeToFlorida 自有的兼容性探针、构建和测试脚本、项目文档，以及没有其他
授权声明的根目录自有文件。它不会重新授权导入组件或历史运行记录中的材料。

## 组件范围

- kelvaroq/ 适用 GPL-3.0-or-later，见 kelvaroq/LICENSE。其中 kelvaroq/research/
  适用 GPL-2.0-or-later，见 kelvaroq/research/LICENSE。Kelvaroq 名称和标识按
  其 README 中的上游说明使用。
- cool_fox/ 适用 GPL-3.0-or-later，见 cool_fox/LICENSE。
  cool_fox/crates/victory-formats/src/bcpack-tables.bin 的权利状态按
  cool_fox/docs/asset-policy.md 中的例外说明处理，该文件未获得该许可授权。
- victory-nvidia/ 适用 GPL-3.0-or-later，见 victory-nvidia/LICENSE。
  victory-nvidia/crates/victory-formats/src/bcpack-tables.bin 的权利状态按
  victory-nvidia/docs/asset-policy.md 中的例外说明处理，该文件未获得该许可授权。
  静态采样器排序模块改编自 readmet3xt-lab/foxhound 的 297f58a，适用 GPL-3.0-or-later。
  纹理上传优先策略参考 trustno1-coder/VIctory-NVIDIA 的 #4756，适用 GPL-3.0-or-later。
  回写任务分批参考 DoubleGhosty/cool_fox 的 #195，适用 GPL-3.0-or-later。
  动态描述符归还时释放资源引用的实现参考 DoubleGhosty/cool_fox 的 #203，适用 GPL-3.0-or-later。
  管线完成通知和慢任务并发参考 ProjectLeonida/mandy 的 #3132，适用 GPL-3.0-or-later。
  离线保存宿主管线库参考 trustno1-coder/VIctory-NVIDIA 的 9232da79，适用 GPL-3.0-or-later。
  网格着色器输出插值参考 trustno1-coder/VIctory-NVIDIA 的 #1979，适用 GPL-3.0-or-later。
  只读深度绑定顺序修正参考 ProjectLeonida/mandy 的 #2965，适用 GPL-3.0-or-later。
  线性渲染目标的回写参考 ProjectLeonida/mandy 的 #2915，适用 GPL-3.0-or-later。
  BCPack BC7 字典索引修正参考 VIctory-NVIDIA 的 f9de61c5 和 ProjectLeonida/mandy 的 b589e0fe，适用 GPL-3.0-or-later。
  烘焙写入范围及纹理页计数修正参考 ProjectLeonida/mandy 的 #3048、#3046 和它们注明的 TaynanGT/Vice-Tay af7a9ed，适用 GPL-3.0-or-later。
  纹理池的分配冷却和空闲区间计数参考 readmet3xt-lab/foxhound 的 #499、#510，适用 GPL-3.0-or-later。
  烘焙前全堆纹理扫描的耗时上限参考 readmet3xt-lab/foxhound 的 #525，适用 GPL-3.0-or-later。
  保留仍被视图引用的旧纹理副本及无格式的 XG 布局查询分别参考 TrustNo1/Darner 的 3b2560f4 和 7778ff29，适用 GPL-3.0-or-later。
  描述符分两阶段归还参考 TrustNo1/Darner 的 65fd27b7，适用 GPL-3.0-or-later。
  自适应合并写监视查询参考 TrustNo1/Darner 的 askcost 模块及 58a9c07a，适用 GPL-3.0-or-later。
  间接光 GPU 就绪检查参考 TrustNo1/Darner 的 a080db6（hamb），适用 GPL-3.0-or-later。
  整数纹理的空描述符处理参考 readmet3xt-lab/foxhound 的 8e6b4c24，适用 GPL-3.0-or-later。
  纹理等待上传时的旧视图兼容性检查参考同一提交，适用 GPL-3.0-or-later。
  后台纹理上传失败时的回退参考同一提交，适用 GPL-3.0-or-later。
  保留部分映射目标中已提交页面的写回参考 readmet3xt-lab/foxhound 的 de5ac0d1，适用 GPL-3.0-or-later。
  小型 UAV 纹理随描述符分配的行为参考 seabed-dev 对 VIctory-NVIDIA 的 cfa18bfb，适用 GPL-3.0-or-later。
  缓冲区区间索引参考 TrustNo1/Darner 的 1f84fae5，适用 GPL-3.0-or-later。
  原位复制的提交顺序修正参考 TrustNo1/Darner 的 8b04e88e，适用 GPL-3.0-or-later。
  并行录制时索引纹理上传与材质缓冲刷新的提交顺序参考 TrustNo1/Darner 的 623f1763，适用 GPL-3.0-or-later。
  同一命令列表内相同描述符表的复用参考 readmet3xt-lab/foxhound 的 8ac66342，适用 GPL-3.0-or-later。
  每个描述符堆独立接收纹理重映射通知的实现改编自 trustno1-coder/VIctory-NVIDIA 的 6affb2ea（CwWwWwW），
  上游注明来自 fxceless/victory-fork #1333、Kamil Ojdana 的 Kamiloj9/victory-dlss 2023d5c8b
  和 PastiiJay/klbf-lab 74315e7，适用 GPL-3.0-or-later。
- NVIDIA Streamline 和 DLSS 运行时由使用者从 NVIDIA 获取，适用随附的 NVIDIA 许可条款。
  启动时从用户指定的本地目录加载。
- Larp 启动包中的 Microsoft Direct3D 12 Agility SDK 1.620.2 运行时仅包括
  `D3D12Core.dll` 和 `d3d12SDKLayers.dll`。随启动包附带 NuGet 包中的
  `LICENSE.txt` 和 `LICENSE-CODE.txt`。
- 根目录 Play-3D.cmd 改编自 cool_fox/Play-VIctory.cmd，适用 GPL-3.0-or-later，
  并保留了上游归属和修改说明。
- vendor/directstorage-1.3.0/ 和
  vendor/microsoft.direct3d.directstorage.1.3.0.nupkg 受随附的 Microsoft
  DirectStorage 条款、MIT 代码许可证和第三方声明约束。请保留 LICENSE.txt、
  LICENSE-CODE.txt 和 NOTICES.txt。
- runs/ 中的历史日志、截帧和运行时文件可能包含用户提供或第三方材料，不在
  Unlicense 授权范围内。再次分发前，请确认相应权利并保留适用声明。
- docs/screenshots/ 的实测 PNG 截图及历史 ZIP 内的截图含游戏画面，游戏画面的
  权利归相应权利人。这些画面作为本项目的渲染记录展示，不适用项目源码的许可证。

分发 GPL 组件或由其构成的二进制时，请按对应版本的 GPL 提供完整对应源码，
并保留许可证、版权和第三方声明。
- victory-nvidia/larp/ is imported from gamingwithhomie/larp v1.1.6 at commit c048b3a54c9539a79e781dd6c46a09a08603256f and is licensed under GPL-3.0-or-later; see victory-nvidia/larp/LICENSE. The upstream shaders/replace/ directory is excluded from the repository because it contains game-derived replacement shaders. Matching shader replacements and FSR runtime files remain outside the repository in local runtime data.
