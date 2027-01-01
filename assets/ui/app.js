(function () {
  "use strict";

  const I18N = {
    "en-US": {
      app_subtitle: "Isolated Multi-Profile Workspaces · Zero-MITM Native TLS · Instant Switching",
      status_local_only: "Local Only",
      status_chromium_fp_cpp: "C++ Fingerprint Kernel Ready (Default · Anti-Association)",
      status_chromium_ok: "Chromium Ready",
      status_chromium_limited: "Official Chrome (No Fingerprint Diff · Cookie/Storage/IP Only)",
      status_chromium_missing: "C++ Fingerprint Kernel Not Installed",
      btn_install_fp_chromium: "One-Click Install / Use C++ Fingerprint Kernel (Default Recommended · Zero JS Hooks)",
      btn_use_native_chrome: "Switch to Official Google Chrome (No Fingerprint Diff · Cookie / Storage / IP Only)",
      fp_cpp_active_desc: "Default C++ Fingerprint Kernel (fingerprint-chromium) active: Canvas / WebGL / Audio / Hardware / Brand / Platform are natively isolated in C++ per profile seed with ZERO --load-extension and ZERO JS prototype hooks.",
      branded_chrome_warn: "Official Google Chrome Mode active: NO fingerprint difference between profiles (isolates Cookie / Storage / IP only). Switch to C++ Fingerprint Kernel above for true multi-profile anti-association.",
      dl_stage_connecting: "Connecting to download source...",
      dl_stage_downloading: "Downloading browser kernel",
      dl_stage_extracting: "Extracting & configuring kernel...",
      dl_stage_done: "Download & installation complete",
      dl_stage_error: "Download failed",
      dl_eta_prefix: "ETA",
      btn_settings: "Settings",
      btn_about: "About",
      modal_about_title: "About KuroMask",
      about_intro: "KuroMask is a local-first, cross-platform multi-fingerprint & multi-profile isolated browser desktop studio built in Rust. It features a Multi-Version C++ Fingerprint Kernel Library (zero --load-extension, zero JS prototype hooks, zero Version Lie), Zero-MITM native TLS proxy bridge, built-in pure-Rust SSH Tunnel & 3-Step Remote Proxy Wizard, mandatory pre-launch exit IP/timezone/geo alignment, and cross-machine profile migration.",
      about_links_title: "Project & Open Source Links",
      about_btn_check_update: "Check for Updates",
      about_up_to_date: "You are on the latest version",
      about_update_found: "New version available",
      about_update_go: "Go to GitHub Release ↗",
      about_check_failed: "Unable to reach GitHub Releases right now",
      badge_update_prefix: "Update",
      upd_hot_btn: "Hot Update & Restart",
      upd_updating: "Updating...",
      upd_retry: "Retry Hot Update",
      upd_modal_title: "Update Available",
      upd_notes_title: "Release Notes",
      upd_stage_downloading: "Downloading update package...",
      upd_stage_verifying: "Verifying SHA-256 checksum...",
      upd_stage_extracting: "Extracting & preparing hot swap...",
      upd_stage_restarting: "Applying update & restarting KuroMask...",
      upd_stage_preparing: "Preparing update...",
      upd_stage_reloading: "Restarting with new version...",
      upd_toast_avail: "New version available — click \"↑ Update\" to upgrade",
      upd_toast_restarting: "Update installed! Restarting KuroMask...",
      sidebar_quick_switch: "Quick Switch",
      sidebar_all_profiles: "All Profiles",
      sidebar_running_only: "Running Only",
      sidebar_groups: "Groups",
      sidebar_running: "Running",
      tls_active: "Native TLS Active",
      tls_bridge: "Zero-MITM Bridge",
      kpi_total: "Total Profiles",
      kpi_running: "Active Running",
      kpi_proxied: "Proxy Protected",
      kpi_manual_pure: "Pure Manual Mode",
      search_placeholder: "Search name / ID / tags / GPU / timezone...",
      btn_stop_all: "Stop All",
      btn_import_zip: "Import ZIP",
      btn_new_profile: "New Profile",
      btn_launch: "Launch",
      btn_starting: "Preflighting IP...",
      btn_stop: "Stop",
      btn_edit_short: "Edit Full",
      btn_audit_short: "Audit (R01~R16)",
      btn_preflight: "IP Preflight",
      btn_delete: "Delete",
      btn_save: "Save & Validate",
      btn_create: "Create & Save",
      btn_cancel: "Cancel",
      btn_close: "Close",
      btn_execute: "Execute",
      btn_generate: "Generate & Populate",
      btn_regen_seed: "Regen Seed",
      btn_browse: "Browse...",
      btn_auto_detect: "Auto-Detect",
      card_env: "Environment",
      card_net: "Network & Exit IP",
      card_iso: "Isolation Mode",
      status_running: "Running",
      status_stopped: "Stopped",
      badge_translate_on: "Translator ON",
      badge_translate_off: "Translator OFF",
      badge_manual: "Pure Manual (No CDP)",
      commonness: "Commonness",
      direct: "Direct",
      not_checked: "Not checked",
      inspector_header: "Profile Inspector",
      insp_tab_fp: "Fingerprint",
      insp_tab_net: "Network",
      insp_tab_tools: "Tools",
      insp_select_hint: "Select a profile to inspect its full fingerprint vector and network route.",
      insp_hw_display: "Hardware & Display",
      insp_runtime: "Runtime",
      insp_screen: "Screen",
      insp_gpu: "GPU Renderer",
      insp_client_hints: "Client Hints",
      insp_fp_vector: "Fingerprint Vector",
      insp_seed_scope: "Seed / Scope",
      insp_fonts_cjk: "Fonts & Host CJK",
      insp_lang_geo_rtc: "Accept-Language / Geo / RTC",
      insp_proxy_route: "Proxy Route",
      insp_upstream: "Upstream Endpoint",
      insp_verified_exit: "Verified Exit IP",
      insp_locale_tz: "Locale & Timezone",
      tool_preflight: "Run IP Preflight Check",
      tool_audit: "Audit Fingerprint (R01~R16)",
      tool_cookies: "Manage Cookies",
      tool_automation: "L2 Remote Automation",
      tool_clone: "Clone Profile",
      tool_export: "Export Profile ZIP",
      empty_profiles: "No browser profiles yet. Click \"New Profile\" to create an isolated workspace.",
      modal_create_title: "Create Isolated Profile (Full Fingerprint)",
      modal_edit_title: "Edit Full Fingerprint Profile",
      modal_settings_title: "KuroMask Settings",
      modal_audit_title: "Anti-Association Consistency Audit (R01~R16)",
      modal_cookies_title: "Cookies Manager",
      modal_auto_title: "L2 Remote Automation Runner",
      modal_delete_title: "Confirm Delete Profile",
      modal_delete_msg: "Delete this profile and its entire isolated user-data-dir? This action cannot be undone.",
      tab_general: "General & Proxy",
      tab_os: "OS & UA",
      tab_hw: "Hardware & Screen",
      tab_gfx: "Graphics / Audio / Fonts",
      tab_locale: "Locale / Geo / WebRTC",
      tab_json: "Raw JSON",
      label_user_agent: "User-Agent",
      val_passed: "All R01~R16 consistency checks passed.",
      val_blocked: "Blocked by anti-association rules. Fix BLOCK items before launching.",
      val_clean: "No warnings or errors detected.",
      chromium_guide_title: "Chromium Download & Setup Guide",
      chromium_guide_desc: "KuroMask requires a local Chromium / Chrome binary. Recommended installs:",
      auto_guide_title: "Remote Automation & L1/L2 API Reference (127.0.0.1 only)",
      batch_select_all: "Select All",
      batch_selected: "selected",
      batch_clear: "Clear",
      batch_proxy: "Batch Proxy",
      batch_delete: "Batch Delete",
      batch_delete_title: "Batch Delete Profiles",
      batch_delete_desc: "Are you sure you want to permanently delete the selected profiles (including their cookies and local browser data)? Running profiles will be stopped first.",
      batch_export: "Export Selected ZIP",
      modal_batch_proxy_title: "Batch Configure Network Proxy",
      btn_apply_batch: "Apply to Selected",
      btn_test_proxy: "Test",
      btn_testing_proxy: "Testing...",
      btn_ssh_deploy: "Deploy / Uninstall Wizard",
      btn_ssh_detect: "Detect Existing Proxy",
      btn_ssh_detecting: "Detecting...",
      btn_ssh_reuse: "Reuse & Fill Form",
      btn_ssh_deploying: "Deploying...",
      btn_ssh_rescan: "Re-scan Server",
      btn_ssh_uninstall: "Uninstall",
      btn_ssh_uninstall_all: "Uninstall All & Clean Files",
      btn_ssh_apply_form: "Apply to Form",
      btn_ssh_back: "Back to Form",
      btn_ssh_deploy_now: "Deploy & Verify",
      btn_ssh_retry_test: "Retry Connectivity",
      btn_ssh_rollback: "Rollback & Uninstall",
      wiz_title: "SSH Remote Proxy Wizard (Detect / Deploy / Uninstall)",
      wiz_step1: "1. Detect Existing & Free Ports",
      wiz_step2: "2. Configure & Deploy",
      wiz_step3: "3. Verify & Apply",
      wiz_installed_title: "Detected Supported Proxies on Server",
      wiz_no_installed: "No reusable HTTPS or SOCKS5 proxy detected.",
      wiz_dup_warn: "Reuse an active HTTPS proxy if available. To keep an existing HTTP proxy, deploy HTTPS on a separate port.",
      wiz_add_https: "Keep existing services and set up HTTPS on a new port",
      wiz_https: "HTTPS · GOST (TLS, recommended)",
      wiz_save_hint: "Save the profile and restart any running browser to use the new proxy.",
      wiz_force_new: "I understand a proxy already exists on this server and still want to create another port",
      wiz_free_ports: "Verified Free Ports on Server (click to select)",
      ssh_deploy_title: "SSH proxy wizard · HTTPS recommended",
      ssh_deploy_desc: "Deploy GOST over TLS on a free port. HTTPS deployment stops if GOST is unavailable. You can also select SOCKS5.",
      ssh_key_label: "SSH Private Key Path (Optional)",
      ssh_key_hint: "Supports password auth, OpenSSH/PEM private key (put key passphrase in Password), or default ~/.ssh/id_ed25519. SSH requires a verified host key in ~/.ssh/known_hosts.",
      tls_pin: "HTTPS certificate SHA-256 (blank for public CA)",
      saved_config: "Saved",
      browser_mode: "Browser Mode",
      inherit_mode: "Default: C++ Fingerprint Kernel (Global Setting · Anti-Association)",
      system_mode: "Official Google Chrome (No Fingerprint Diff · Cookie / Storage / IP Only)",
      native_hint: "Fixed at creation. Default uses the C++ Fingerprint Kernel for true multi-profile anti-association. Official Chrome isolates Cookie / Storage / IP only with no fingerprint difference.",
      kernel_lib_title: "Multi-Version C++ Fingerprint Kernel Library",
      kernel_lib_desc: "Install multiple Chromium major versions and bind different profiles to different real engines for cross-version anti-association (zero Version Lie).",
      kernel_lib_intel_note: "macOS Intel x64 currently has v152 prebuilt; register local custom builds below to add more versions.",
      kernel_status_active: "Global Default",
      kernel_status_installed: "Installed",
      kernel_status_not_installed: "Not Installed",
      kernel_btn_install: "Install",
      kernel_btn_activate: "Set Default",
      kernel_btn_uninstall: "Remove",
      kernel_custom_title: "Register Custom Local C++ Kernel",
      kernel_custom_add: "Add Version",
      kernel_tab_local: "Local Installed",
      kernel_tab_remote: "Online Catalog (Download)",
      kernel_tab_custom: "Add Local File",
      kernel_remote_refresh: "Refresh Online List",
      kernel_remote_loading: "Fetching latest GitHub Releases...",
      kernel_btn_download_local: "Download to Local",
      kernel_incompatible_arch: "Incompatible Arch",
      kernel_empty_local: "No C++ Fingerprint Kernel installed locally yet. Switch to 'Online Catalog' to download one with a single click.",
      profile_kernel_label: "C++ Fingerprint Kernel Version (Multi-Version Anti-Association)",
      profile_kernel_global: "Follow Global Default Kernel",
      profile_kernel_auto: "Auto-Rotate Across Installed Versions (Recommended for Multi-Profile)",
      profile_kernel_hint: "Bind each profile to a distinct real Chromium major version (zero Version Lie). Existing profiles allow upgrades only (no downgrade).",
      at_launch: "At launch",
      last_check: "Last check",
      legacy_path: "Legacy data path",
      test_google: "Test Google via running proxy",
    },
    "zh-CN": {
      app_subtitle: "多 Profile 强隔离 · 零 MITM 原生指纹 · 一键快速切换",
      status_local_only: "纯本地模式",
      status_chromium_fp_cpp: "C++ 指纹内核就绪（默认首选 · 真防关联）",
      status_chromium_ok: "Chromium 就绪",
      status_chromium_limited: "官方 Chrome（无指纹差异 · 仅隔离 Cookie/存储/IP）",
      status_chromium_missing: "未安装 C++ 指纹内核",
      btn_install_fp_chromium: "一键安装 / 切换 C++ 指纹内核（默认首选 · 零扩展零 JS 注入 · 真防关联）",
      btn_use_native_chrome: "切换为官方 Google Chrome（无指纹差异 · 仅隔离 Cookie / 存储 / IP）",
      fp_cpp_active_desc: "已启用默认首选 C++ 指纹内核（fingerprint-chromium）：Canvas / WebGL / Audio / 硬件内存 / 品牌与系统平台全部在 Blink/Skia C++ 内核层按每环境独立 Seed 生效，彻底告别 --load-extension 与 JS 注入痕迹。",
      branded_chrome_warn: "当前为「官方 Google Chrome 模式」：同机多环境无指纹差异（仅隔离 Cookie / 本地存储 / IP）。如需多账号强防关联，请点击上方主按钮一键安装 C++ 指纹内核。",
      dl_stage_connecting: "正在连接下载镜像源...",
      dl_stage_downloading: "正在下载浏览器内核",
      dl_stage_extracting: "正在解压并配置内核（请稍候）...",
      dl_stage_done: "下载并安装完成",
      dl_stage_error: "下载失败",
      dl_eta_prefix: "剩余",
      btn_settings: "设置",
      btn_about: "关于",
      modal_about_title: "关于 KuroMask",
      about_intro: "KuroMask 是一款基于 Rust 构建的本地优先、跨平台多指纹多环境防关联隔离浏览器桌面工作台。内置多版本 C++ 指纹内核版本库（零 --load-extension、零 JS 原型注入、零 Version Lie）、零 MITM 原生 TLS 代理桥、纯 Rust SSH 隧道与 3 步远端代理一键部署向导、启动前强制出口 IP/时区/位置对齐以及跨机完整迁移能力。",
      about_links_title: "项目开源与发布链接",
      about_btn_check_update: "立即检查更新",
      about_up_to_date: "当前已是最新版本",
      about_update_found: "发现新版本可升级",
      about_update_go: "前往 GitHub 下载更新 ↗",
      about_check_failed: "暂无法连接 GitHub 检查最新版本",
      badge_update_prefix: "有新版本",
      upd_hot_btn: "立即热更新并重启",
      upd_updating: "正在更新...",
      upd_retry: "重试热更新",
      upd_modal_title: "发现可用更新",
      upd_notes_title: "更新说明",
      upd_stage_downloading: "正在下载更新包...",
      upd_stage_verifying: "正在校验 SHA-256 完整性...",
      upd_stage_extracting: "正在解压并准备热替换...",
      upd_stage_restarting: "正在应用更新并重启 KuroMask...",
      upd_stage_preparing: "正在准备更新...",
      upd_stage_reloading: "正在重启新版本...",
      upd_toast_avail: "发现新版本可升级，点击顶部「↑ 有新版本」立即更新",
      upd_toast_restarting: "热更新已就绪，正在重启 KuroMask...",
      sidebar_quick_switch: "快速切换",
      sidebar_all_profiles: "全部环境",
      sidebar_running_only: "仅看运行中",
      sidebar_groups: "分组导航",
      sidebar_running: "运行中",
      tls_active: "原生 TLS 已保护",
      tls_bridge: "零 MITM 本地桥接",
      kpi_total: "环境总数",
      kpi_running: "运行中实例",
      kpi_proxied: "已配代理环境",
      kpi_manual_pure: "纯净手工模式",
      search_placeholder: "搜索环境名 / ID / 标签 / 显卡 / 时区...",
      btn_stop_all: "全部停止",
      btn_import_zip: "导入 ZIP",
      btn_new_profile: "新建环境",
      btn_launch: "启动",
      btn_starting: "预检 IP 并启动中...",
      btn_stop: "停止",
      btn_edit_short: "编辑全部指纹",
      btn_audit_short: "自检 (R01~R16)",
      btn_preflight: "预检 IP",
      btn_delete: "删除",
      btn_save: "保存并校验",
      btn_create: "创建并保存",
      btn_cancel: "取消",
      btn_close: "关闭",
      btn_execute: "执行任务",
      btn_generate: "随机生成指纹并带出",
      btn_regen_seed: "重算 Seed",
      btn_browse: "浏览...",
      btn_auto_detect: "自动探测",
      card_env: "运行环境",
      card_net: "网络与出口 IP",
      card_iso: "隔离模式",
      status_running: "运行中",
      status_stopped: "已停止",
      badge_translate_on: "内置翻译 ON",
      badge_translate_off: "内置翻译 OFF",
      badge_manual: "纯净手工（无调试口）",
      commonness: "常见度",
      direct: "直连 (Direct)",
      not_checked: "未预检",
      inspector_header: "环境指纹检视器",
      insp_tab_fp: "指纹向量",
      insp_tab_net: "网络路由",
      insp_tab_tools: "诊断工具",
      insp_select_hint: "点击左侧任意环境卡片，在此检视完整指纹参数与网络路由。",
      insp_hw_display: "硬件与显示",
      insp_runtime: "运行时",
      insp_screen: "屏幕分辨率",
      insp_gpu: "GPU 渲染器",
      insp_client_hints: "Client Hints",
      insp_fp_vector: "完整指纹向量",
      insp_seed_scope: "确定性 Seed / 隔离域",
      insp_fonts_cjk: "字体与宿主机 CJK",
      insp_lang_geo_rtc: "语言 / 地理 / WebRTC",
      insp_proxy_route: "代理出口路由",
      insp_upstream: "上游代理节点",
      insp_verified_exit: "已校验出口 IP",
      insp_locale_tz: "默认语言与时区",
      tool_preflight: "运行出口 IP 预检与时区对齐",
      tool_audit: "防关联一致性自检 (R01~R16)",
      tool_cookies: "管理 Cookies (JSON / Netscape)",
      tool_automation: "L2 远程自动化执行器",
      tool_clone: "克隆环境（重算 Seed）",
      tool_export: "导出环境备份 ZIP",
      empty_profiles: "当前暂无浏览器环境，请点击右上角「新建环境」创建强隔离指纹工作区。",
      modal_create_title: "新建隔离环境（完整指纹配置）",
      modal_edit_title: "编辑全部指纹属性",
      modal_settings_title: "KuroMask 全局设置",
      modal_audit_title: "防关联一致性自检报告 (R01~R16)",
      modal_cookies_title: "Cookies 导入导出管理",
      modal_auto_title: "L2 远程自动化执行器",
      modal_delete_title: "确认删除环境",
      modal_delete_msg: "确定彻底删除该环境及其独立 user-data-dir 目录吗？此操作不可撤销。",
      tab_general: "基础与代理",
      tab_os: "系统与 UA",
      tab_hw: "硬件与屏幕",
      tab_gfx: "图形 / 音频 / 字体",
      tab_locale: "语言 / 地理 / WebRTC",
      tab_json: "原始 JSON",
      label_user_agent: "User-Agent",
      val_passed: "全部 R01~R16 防关联一致性校验通过。",
      val_blocked: "存在防关联阻断项，请先修复 BLOCK 规则后再启动。",
      val_clean: "未发现告警或阻断项。",
      chromium_guide_title: "Chromium 下载与安装说明",
      chromium_guide_desc: "KuroMask 需要本地 Chromium / Chrome 内核，推荐安装方式：",
      auto_guide_title: "远程自动化与 L1/L2 本地 API 参考（仅限 127.0.0.1）",
      batch_select_all: "全选",
      batch_selected: "个已选",
      batch_clear: "取消选择",
      batch_proxy: "批量配置代理",
      batch_delete: "批量删除",
      batch_delete_title: "批量删除环境",
      batch_delete_desc: "确定永久删除以下已选环境（含独立 Cookie 与浏览数据）吗？运行中的环境将先自动停止，此操作不可恢复。",
      batch_export: "导出所选 ZIP",
      modal_batch_proxy_title: "批量配置网络代理",
      btn_apply_batch: "应用到所选环境",
      btn_test_proxy: "测试",
      btn_testing_proxy: "测试中...",
      btn_ssh_deploy: "一键部署 / 卸载向导",
      btn_ssh_detect: "检测已有代理",
      btn_ssh_detecting: "检测中...",
      btn_ssh_reuse: "直接复用并回填",
      btn_ssh_deploying: "正在部署...",
      btn_ssh_rescan: "重新探测",
      btn_ssh_uninstall: "一键卸载",
      btn_ssh_uninstall_all: "全部卸载并清理文件",
      btn_ssh_apply_form: "应用到当前表单",
      btn_ssh_back: "返回表单",
      btn_ssh_deploy_now: "开始部署并验证",
      btn_ssh_retry_test: "重新测试连通性",
      btn_ssh_rollback: "回滚卸载此端口",
      wiz_title: "SSH 远端代理向导（检测已有代理 / 自动选端口 / 一键部署卸载）",
      wiz_step1: "1. 检测已有代理与端口",
      wiz_step2: "2. 配置与部署",
      wiz_step3: "3. 验证并回填",
      wiz_installed_title: "服务器上已检测到的可用代理服务",
      wiz_no_installed: "未检测到可复用的 HTTPS 或 SOCKS5 代理。",
      wiz_dup_warn: "优先复用运行中的 HTTPS 代理。若只有 HTTP 代理，可保留原服务，在独立端口部署 HTTPS。",
      wiz_add_https: "保留原服务，另建 HTTPS 代理",
      wiz_https: "HTTPS · GOST（TLS 加密，推荐）",
      wiz_save_hint: "回填后请保存配置。已运行的环境需要重启浏览器才能使用新代理。",
      wiz_force_new: "我已知晓该服务器已有代理服务，仍需额外创建一个独立端口",
      wiz_free_ports: "远端确认未被占用的空闲端口（点击一键填入）",
      ssh_deploy_title: "SSH 代理部署向导（推荐 HTTPS）",
      ssh_deploy_desc: "默认在空闲端口部署 GOST 加密代理。若无法安装 GOST，HTTPS 部署会停止。也可手动选择 SOCKS5。",
      ssh_key_label: "SSH 私钥文件路径（可选）",
      ssh_key_hint: "支持 SSH 密码登录、OpenSSH/PEM 私钥登录（私钥口令填在密码栏），留空则自动尝试本机 ~/.ssh/id_ed25519。 SSH 连接前请核对主机密钥并加入 ~/.ssh/known_hosts。",
      tls_pin: "HTTPS 证书 SHA-256（公有 CA 证书可留空）",
      saved_config: "已保存",
      browser_mode: "浏览器模式",
      inherit_mode: "默认：C++ 指纹内核（跟随全局设置 · 多环境防关联）",
      system_mode: "官方 Google Chrome（无指纹差异 · 仅隔离 Cookie / 存储 / IP）",
      native_hint: "创建后固定。默认首选 C++ 指纹内核实现多环境独立防关联；官方 Chrome 无指纹差异，仅隔离 Cookie / 本地存储 / 代理 IP。",
      kernel_lib_title: "多版本 C++ 指纹内核版本库",
      kernel_lib_desc: "支持同时安装多个真实 Chromium 大版本内核，并在不同环境中分别绑定，从内核/TLS/JS 层彻底实现跨大版本真防关联（零 Version Lie）。",
      kernel_lib_intel_note: "提示：macOS Intel x64 目前官方预编译提供 v152，可通过下方「添加自定义本地内核」自由扩展更多大版本。",
      kernel_status_active: "全局默认",
      kernel_status_installed: "已安装",
      kernel_status_not_installed: "未安装",
      kernel_btn_install: "下载安装",
      kernel_btn_activate: "设为默认",
      kernel_btn_uninstall: "卸载",
      kernel_custom_title: "添加自定义本地 C++ 内核版本",
      kernel_custom_add: "登记版本",
      kernel_tab_local: "本地已安装",
      kernel_tab_remote: "网络版本清单（点击下载）",
      kernel_tab_custom: "添加本地内核",
      kernel_remote_refresh: "刷新网络清单",
      kernel_remote_loading: "正在从 GitHub Releases 获取最新可用版本清单...",
      kernel_btn_download_local: "下载到本地",
      kernel_incompatible_arch: "不兼容当前架构",
      kernel_empty_local: "本地暂未安装 C++ 指纹内核，请切换到「网络版本清单」一键下载安装。",
      profile_kernel_label: "C++ 指纹内核版本（多版本跨大版本防关联）",
      profile_kernel_global: "跟随全局默认内核",
      profile_kernel_auto: "自动轮换已安装版本（多环境跨大版本差异化推荐）",
      profile_kernel_hint: "为不同环境绑定不同真实 Chromium 大版本，彻底消除版本同质化且零 Version Lie；已有数据环境仅允许升级不允许降级。",
      at_launch: "启动时",
      last_check: "上次检测",
      legacy_path: "历史数据目录",
      test_google: "通过运行中的代理测试 Google",
    },
    "ja-JP": {
      app_subtitle: "独立マルチプロファイル · Zero-MITM ネイティブ TLS · 即時切替",
      status_local_only: "ローカル専用",
      status_chromium_fp_cpp: "C++ 指紋カーネル準備完了（デフォルト推奨）",
      status_chromium_ok: "Chromium 準備完了",
      status_chromium_limited: "公式 Chrome（指紋差なし・Cookie/ストレージ/IP 隔離のみ）",
      status_chromium_missing: "C++ 指紋カーネル未導入",
      btn_install_fp_chromium: "C++ 指紋カーネルをワンクリック導入 / 切替（デフォルト推奨・ゼロ JS フック）",
      btn_use_native_chrome: "公式 Google Chrome に切替（指紋差なし・Cookie / ストレージ / IP 隔離のみ）",
      fp_cpp_active_desc: "デフォルト推奨 C++ 指紋カーネル（fingerprint-chromium）有効：Canvas / WebGL / Audio / ハードウェア / OS 情報を C++ 層で独立分離し、--load-extension や JS フックを一切使用しません。",
      branded_chrome_warn: "公式 Chrome モード：同一端末で指紋差はありません（Cookie / ストレージ / IP 隔離のみ）。複数環境の指紋分離には上の C++ 指紋カーネルを推奨します。",
      dl_stage_connecting: "ダウンロード元へ接続中...",
      dl_stage_downloading: "ブラウザカーネルをダウンロード中",
      dl_stage_extracting: "展開・セットアップ中...",
      dl_stage_done: "ダウンロードおよび導入完了",
      dl_stage_error: "ダウンロード失敗",
      dl_eta_prefix: "残り",
      btn_settings: "設定",
      btn_about: "概要",
      modal_about_title: "KuroMask について",
      about_intro: "KuroMask は Rust 製のローカルファースト・クロスプラットフォーム対応マルチ指紋分離ブラウザスタジオです。マルチバージョン C++ 指紋カーネルライブラリ（ゼロ拡張・ゼロ JS フック・ゼロ Version Lie）、Zero-MITM ネイティブ TLS プロキシブリッジ、純 Rust SSH トンネル＆自動プロキシ構築ウィザード、起動前出口 IP/タイムゾーン整合、別マシン移行機能を備えています。",
      about_links_title: "プロジェクト・GitHub リンク",
      about_btn_check_update: "アップデート確認",
      about_up_to_date: "最新バージョンを使用中です",
      about_update_found: "新しいバージョンが利用可能",
      about_update_go: "GitHub リリースへ移動 ↗",
      about_check_failed: "GitHub への接続に失敗しました",
      badge_update_prefix: "更新あり",
      upd_hot_btn: "今すぐホットアップデート＆再起動",
      upd_updating: "アップデート中...",
      upd_retry: "再試行",
      upd_modal_title: "アップデートが利用可能",
      upd_notes_title: "リリースノート",
      upd_stage_downloading: "アップデートパッケージをダウンロード中...",
      upd_stage_verifying: "SHA-256 チェックサムを検証中...",
      upd_stage_extracting: "展開およびホットスワップを準備中...",
      upd_stage_restarting: "更新を適用して KuroMask を再起動中...",
      upd_stage_preparing: "アップデートを準備中...",
      upd_stage_reloading: "新バージョンで再起動中...",
      upd_toast_avail: "新しいバージョンが利用可能です。上部の「↑ 更新あり」から更新できます",
      upd_toast_restarting: "更新を適用しました。KuroMask を再起動します...",
      sidebar_quick_switch: "クイック切替",
      sidebar_all_profiles: "すべて",
      sidebar_running_only: "起動中のみ",
      sidebar_groups: "グループ",
      sidebar_running: "起動中",
      tls_active: "ネイティブ TLS 保護中",
      tls_bridge: "Zero-MITM ブリッジ",
      kpi_total: "総プロファイル数",
      kpi_running: "起動中セッション",
      kpi_proxied: "プロキシ保護済み",
      kpi_manual_pure: "純手動モード",
      search_placeholder: "名前 / ID / タグ / GPU / タイムゾーンを検索...",
      btn_stop_all: "すべて停止",
      btn_import_zip: "ZIP インポート",
      btn_new_profile: "新規作成",
      btn_launch: "起動",
      btn_starting: "IP 検証・起動中...",
      btn_stop: "停止",
      btn_edit_short: "詳細編集",
      btn_audit_short: "整合性チェック",
      btn_preflight: "IP 事前確認",
      btn_delete: "削除",
      btn_save: "保存して検証",
      btn_create: "作成して保存",
      btn_cancel: "キャンセル",
      btn_close: "閉じる",
      btn_execute: "実行",
      btn_generate: "指紋を生成して反映",
      btn_regen_seed: "Seed 再生成",
      btn_browse: "参照...",
      btn_auto_detect: "自動検出",
      card_env: "実行環境",
      card_net: "ネットワーク / 出口 IP",
      card_iso: "分離モード",
      status_running: "起動中",
      status_stopped: "停止",
      badge_translate_on: "内蔵翻訳 ON",
      badge_translate_off: "内蔵翻訳 OFF",
      badge_manual: "純手動 (CDP なし)",
      commonness: "一般度",
      direct: "直接接続 (Direct)",
      not_checked: "未検証",
      inspector_header: "プロファイル検査",
      insp_tab_fp: "フィンガープリント",
      insp_tab_net: "ネットワーク",
      insp_tab_tools: "ツール",
      insp_select_hint: "プロファイルを選択すると詳細な指紋ベクトルとネットワーク経路が表示されます。",
      insp_hw_display: "ハードウェアとディスプレイ",
      insp_runtime: "ランタイム",
      insp_screen: "画面解像度",
      insp_gpu: "GPU レンダラー",
      insp_client_hints: "Client Hints",
      insp_fp_vector: "フィンガープリントベクトル",
      insp_seed_scope: "Seed / スコープ",
      insp_fonts_cjk: "フォント & ホスト CJK",
      insp_lang_geo_rtc: "言語 / 位置情報 / WebRTC",
      insp_proxy_route: "プロキシ経路",
      insp_upstream: "アップストリーム",
      insp_verified_exit: "検証済み出口 IP",
      insp_locale_tz: "ロケールとタイムゾーン",
      tool_preflight: "出口 IP 事前検証を実行",
      tool_audit: "整合性チェック (R01~R16)",
      tool_cookies: "Cookie 管理",
      tool_automation: "L2 リモート自動化",
      tool_clone: "プロファイル複製",
      tool_export: "ZIP エクスポート",
      empty_profiles: "プロファイルがまだありません。「新規作成」から隔離環境を作成してください。",
      modal_create_title: "新規隔離プロファイル作成",
      modal_edit_title: "フィンガープリント詳細編集",
      modal_settings_title: "KuroMask 設定",
      modal_audit_title: "整合性チェック結果 (R01~R16)",
      modal_cookies_title: "Cookie マネージャー",
      modal_auto_title: "L2 リモート自動化ランナー",
      modal_delete_title: "プロファイル削除の確認",
      modal_delete_msg: "このプロファイルと独立 user-data-dir を完全に削除しますか？",
      tab_general: "基本・プロキシ",
      tab_os: "OS・UA",
      tab_hw: "ハードウェア・画面",
      tab_gfx: "GPU・音声・フォント",
      tab_locale: "言語・位置・WebRTC",
      tab_json: "JSON 編集",
      label_user_agent: "User-Agent",
      val_passed: "すべての R01~R16 整合性チェックに合格しました。",
      val_blocked: "整合性ルールによりブロックされました。BLOCK 項目を修正してください。",
      val_clean: "警告やエラーはありません。",
      chromium_guide_title: "Chromium ダウンロード・導入ガイド",
      chromium_guide_desc: "KuroMask にはローカルの Chromium / Chrome が必要です：",
      auto_guide_title: "リモート自動化 & L1/L2 ローカル API (127.0.0.1 専用)",
      batch_select_all: "すべて選択",
      batch_selected: "件選択中",
      batch_clear: "選択解除",
      batch_proxy: "プロキシ一括設定",
      batch_delete: "一括削除",
      batch_delete_title: "プロファイル一括削除",
      batch_delete_desc: "選択中のプロファイル（Cookie・ローカルデータ含む）を完全に削除しますか？起動中の環境は自動で停止されます。",
      batch_export: "選択を ZIP 出力",
      modal_batch_proxy_title: "ネットワークプロキシ一括設定",
      btn_apply_batch: "選択プロファイルへ適用",
      btn_test_proxy: "テスト",
      btn_testing_proxy: "テスト中...",
      btn_ssh_deploy: "構築・削除ウィザード",
      btn_ssh_detect: "既存プロキシを検出",
      btn_ssh_detecting: "検出中...",
      btn_ssh_reuse: "そのまま再利用",
      btn_ssh_deploying: "構築中...",
      btn_ssh_rescan: "再スキャン",
      btn_ssh_uninstall: "削除",
      btn_ssh_uninstall_all: "すべて削除してクリーンアップ",
      btn_ssh_apply_form: "フォームに反映",
      btn_ssh_back: "フォームに戻る",
      btn_ssh_deploy_now: "構築して疎通確認",
      btn_ssh_retry_test: "再テスト",
      btn_ssh_rollback: "このポートを削除",
      wiz_title: "SSH リモートプロキシウィザード（既存検出 / 空きポート / 構築・削除）",
      wiz_step1: "1. 既存検出・空きポート",
      wiz_step2: "2. 設定と構築",
      wiz_step3: "3. 確認と反映",
      wiz_installed_title: "サーバーで検出された対応プロキシ",
      wiz_no_installed: "再利用できる HTTPS または SOCKS5 プロキシはありません。",
      wiz_dup_warn: "稼働中の HTTPS を優先して再利用してください。既存の HTTP を残して別ポートに HTTPS を追加できます。",
      wiz_add_https: "既存のサービスを残して別ポートに HTTPS を設定",
      wiz_https: "HTTPS · GOST（TLS 暗号化、推奨）",
      wiz_save_hint: "反映後に設定を保存し、起動中のブラウザーを再起動してください。",
      wiz_force_new: "既存プロキシがあることを理解した上で追加ポートを作成する",
      wiz_free_ports: "検出された未使用ポート（クリックで選択）",
      ssh_deploy_title: "SSH プロキシ構築（HTTPS 推奨）",
      ssh_deploy_desc: "空きポートに GOST を構築します。GOST を導入できない場合は HTTPS の構築を停止します。SOCKS5 も選べます。",
      ssh_key_label: "SSH 秘密鍵パス（任意）",
      ssh_key_hint: "パスワード認証・OpenSSH/PEM 秘密鍵（パスフレーズはパスワード欄）および ~/.ssh/id_ed25519 に対応。 SSH 接続前にホスト鍵を検証し ~/.ssh/known_hosts に登録してください。",
      tls_pin: "HTTPS 証明書 SHA-256（公開 CA の場合は空欄）",
      saved_config: "保存済み",
      browser_mode: "ブラウザモード",
      inherit_mode: "デフォルト：C++ 指紋カーネル（全体設定・マルチ指紋分離）",
      system_mode: "公式 Google Chrome（指紋差なし・Cookie / ストレージ / IP 隔離のみ）",
      native_hint: "作成後は変更できません。デフォルトは C++ 指紋カーネルによる指紋分離を使用します。公式 Chrome は指紋差がなく Cookie / ストレージ / IP のみ隔離します。",
      kernel_lib_title: "マルチバージョン C++ 指紋カーネルライブラリ",
      kernel_lib_desc: "複数の実 Chromium メジャーバージョンを共存導入し、環境ごとに異なる実エンジンを割り当てることで Version Lie ゼロの強力な分離を実現します。",
      kernel_lib_intel_note: "macOS Intel x64 の公式プリビルドは現在 v152 のみです。下からローカルビルドを追加登録できます。",
      kernel_status_active: "デフォルト",
      kernel_status_installed: "導入済",
      kernel_status_not_installed: "未導入",
      kernel_btn_install: "導入",
      kernel_btn_activate: "既定にする",
      kernel_btn_uninstall: "削除",
      kernel_custom_title: "カスタムローカル C++ カーネルを登録",
      kernel_custom_add: "登録",
      kernel_tab_local: "ローカル導入済み",
      kernel_tab_remote: "オンライン一覧（DL）",
      kernel_tab_custom: "ローカル追加",
      kernel_remote_refresh: "一覧を更新",
      kernel_remote_loading: "GitHub Releases から最新バージョン一覧を取得中...",
      kernel_btn_download_local: "ローカルへDL",
      kernel_incompatible_arch: "非対応アーキテクチャ",
      kernel_empty_local: "ローカルに導入済みの C++ カーネルがありません。「オンライン一覧」からワンクリックで導入できます。",
      profile_kernel_label: "C++ 指紋カーネルバージョン（マルチバージョン分離）",
      profile_kernel_global: "全体デフォルトに従う",
      profile_kernel_auto: "導入済みバージョンを自動ローテーション（推奨）",
      profile_kernel_hint: "環境ごとに異なる実 Chromium メジャーバージョンを割り当てます。既存データのある環境はダウングレード不可です。",
      at_launch: "起動時",
      last_check: "前回の確認",
      legacy_path: "旧データの場所",
      test_google: "稼働中のプロキシで Google への接続を確認",
    }
  };

  const state = {
    locale: "en-US",
    health: null,
    settings: null,
    presets: [],
    kernels: [],
    updateInfo: null,
    profiles: [], // [{ profile, status }]
    selectedId: null,
    sidebarOpen: false,
    inspectorOpen: false,
    selectedIds: new Set(),
    startingIds: new Set(),
    filterGroup: null,
    runningOnly: false,
    searchQuery: "",
    inspTab: "fingerprint",
    editor: null,
    activeModal: null,
  };

  const $ = (id) => document.getElementById(id);

  function t(key) {
    const dict = I18N[state.locale] || I18N["en-US"];
    return dict[key] || I18N["en-US"][key] || key;
  }

  function esc(str) {
    return String(str == null ? "" : str)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;")
      .replace(/'/g, "&#39;");
  }

  function toast(msg, isError) {
    const container = $("toast-container");
    const el = document.createElement("div");
    el.className = "toast " + (isError ? "err" : "ok");
    el.textContent = msg;
    container.appendChild(el);
    setTimeout(() => {
      el.style.opacity = "0";
      setTimeout(() => el.remove(), 200);
    }, 3800);
  }

  async function api(url, opts) {
    const res = await fetch(url, opts);
    const ct = res.headers.get("content-type") || "";
    let data = null;
    if (ct.includes("application/json")) {
      data = await res.json();
    } else {
      data = await res.text();
    }
    if (!res.ok) {
      const err = new Error((data && data.error) || (typeof data === "string" ? data : "Request failed (" + res.status + ")"));
      err.status = res.status;
      err.data = data;
      throw err;
    }
    return data;
  }

  async function openExternalUrl(url) {
    try {
      await api("/api/v1/open-url", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ url }),
      });
    } catch (e) {
      toast(e.message, true);
    }
  }

  function applyStaticI18n() {
    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const k = el.getAttribute("data-i18n");
      el.textContent = t(k);
    });
    const search = $("input-search");
    if (search) search.placeholder = t("search_placeholder");
    const sel = $("select-locale");
    if (sel) sel.value = state.locale;
  }

  function shortGpu(renderer) {
    if (!renderer) return "—";
    const idx = renderer.indexOf("Renderer:");
    if (idx !== -1) {
      return renderer.slice(idx + 9).split(",")[0].trim();
    }
    if (renderer.startsWith("ANGLE (")) {
      const parts = renderer.slice(7).split(",");
      if (parts.length >= 2) return parts[1].split("(")[0].trim();
    }
    return renderer.slice(0, 44);
  }

  function getSelectedItem() {
    if (!state.selectedId) return null;
    return state.profiles.find((it) => it.profile.profile_id === state.selectedId) || null;
  }

  function getFilteredItems() {
    const q = state.searchQuery.trim().toLowerCase();
    return state.profiles.filter(({ profile: p, status: st }) => {
      if (state.runningOnly && !st.running) return false;
      if (state.filterGroup && (p.group || "default") !== state.filterGroup) return false;
      if (q) {
        const hay = [
          p.name,
          p.profile_id,
          p.group,
          (p.tags || []).join(" "),
          p.notes,
          p.os_and_ua?.target_os,
          p.graphics?.webgl?.unmasked_renderer,
          p.network_and_proxy?.locale_and_timezone?.timezone,
          p.network_and_proxy?.locale_and_timezone?.intl_locale,
          p.network_and_proxy?.ip_preflight?.last_exit_ip,
        ]
          .filter(Boolean)
          .join(" ")
          .toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    });
  }

  function renderTopbar() {
    if (!state.health) return;
    const h = state.health;
    const verBadge = $("app-version-badge");
    if (verBadge && h.version) {
      verBadge.textContent = `v${h.version} Studio`;
    }
    $("badge-local-api").textContent = `${t("status_local_only")} · ${h.listen_addr}`;
    renderUpdateBadge();
    const btn = $("btn-chromium-status");
    const dot = $("dot-chromium-status");
    const txt = $("txt-chromium-status");
    if (h.browser_engine_kind === "android_webview" || typeof window.KuroMaskAndroid !== "undefined") {
      btn.className = "pill pill-success";
      dot.className = "dot dot-success";
      txt.textContent = "Android Built-in";
    } else if (h.chromium_detected && h.browser_engine_kind === "fingerprint_chromium") {
      btn.className = "pill pill-success";
      dot.className = "dot dot-success";
      txt.textContent = t("status_chromium_fp_cpp");
    } else if (h.chromium_detected && h.chromium_supports_fp_ext !== false) {
      btn.className = "pill pill-success";
      dot.className = "dot dot-success";
      txt.textContent = t("status_chromium_ok");
    } else if (h.chromium_detected && h.chromium_is_branded_chrome) {
      btn.className = "pill pill-info";
      dot.className = "dot dot-info";
      txt.textContent = t("status_chromium_limited");
    } else {
      btn.className = "pill pill-warning";
      dot.className = "dot dot-warning";
      txt.textContent = t("status_chromium_missing");
    }
  }

  function renderSidebar() {
    const grid = $("workspace-grid");
    if (grid) grid.classList.toggle("sidebar-open", state.sidebarOpen);
    const togIcon = $("icon-sidebar-toggle");
    if (togIcon) {
      togIcon.innerHTML = state.sidebarOpen
        ? `<rect x="3" y="3" width="18" height="18" rx="2"/><line x1="9" y1="3" x2="9" y2="21"/><path d="m16 9-3 3 3 3"/>`
        : `<rect x="3" y="3" width="18" height="18" rx="2"/><line x1="9" y1="3" x2="9" y2="21"/><path d="m13 9 3 3-3 3"/>`;
    }

    const total = state.profiles.length;
    const runningItems = state.profiles.filter((x) => x.status.running);
    $("count-all").textContent = String(total);
    $("count-running").textContent = String(runningItems.length);
    const miniAll = $("mini-count-all");
    if (miniAll) {
      miniAll.textContent = String(total);
      miniAll.style.display = !state.sidebarOpen && total > 0 ? "flex" : "none";
    }
    const miniRun = $("mini-count-running");
    if (miniRun) {
      miniRun.textContent = String(runningItems.length);
      miniRun.style.display = !state.sidebarOpen && runningItems.length > 0 ? "flex" : "none";
    }
    $("sidebar-running-title").textContent = `${t("sidebar_running")} (${runningItems.length})`;

    $("nav-all").classList.toggle("active", !state.runningOnly && !state.filterGroup);
    $("nav-running").classList.toggle("active", state.runningOnly);

    const groupCounts = new Map();
    for (const { profile: p } of state.profiles) {
      const g = p.group || "default";
      groupCounts.set(g, (groupCounts.get(g) || 0) + 1);
    }
    const groupsEl = $("sidebar-groups-list");
    groupsEl.replaceChildren();
    Array.from(groupCounts.keys())
      .sort()
      .forEach((g) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "nav-item" + (state.filterGroup === g && !state.runningOnly ? " active" : "");
        btn.innerHTML = `<span class="nav-item-left"><span class="nav-item-label"># ${esc(g)}</span></span><span class="nav-count">${groupCounts.get(g)}</span>`;
        btn.addEventListener("click", () => {
          state.runningOnly = false;
          state.filterGroup = state.filterGroup === g ? null : g;
          renderAll();
        });
        groupsEl.appendChild(btn);
      });

    const runEl = $("sidebar-running-list");
    runEl.replaceChildren();
    runningItems.forEach(({ profile: p, status: st }) => {
      const tile = document.createElement("div");
      tile.className = "running-tile";
      tile.innerHTML = `
        <div class="running-tile-info">
          <div class="running-tile-name"><span class="dot dot-success" style="display:inline-block;margin-right:6px;"></span>${esc(p.name)}</div>
          <div class="running-tile-pid">PID ${st.pid || 0}</div>
        </div>
        <button type="button" class="btn btn-xs btn-danger">${esc(t("btn_stop"))}</button>
      `;
      tile.addEventListener("click", (e) => {
        if (e.target.closest("button")) return;
        state.selectedId = p.profile_id;
        state.inspectorOpen = true;
        renderAll();
      });
      tile.querySelector("button").addEventListener("click", (e) => {
        e.stopPropagation();
        stopProfile(p.profile_id, p.name);
      });
      runEl.appendChild(tile);
    });
  }

  function renderKpis() {
    const total = state.profiles.length;
    const running = state.profiles.filter((x) => x.status.running).length;
    const proxied = state.profiles.filter(
      (x) => x.profile.network_and_proxy?.proxy?.enabled && x.profile.network_and_proxy?.proxy?.protocol !== "direct"
    ).length;
    const manual = state.profiles.filter((x) => !x.profile.automation?.enabled).length;
    $("kpi-total").textContent = String(total);
    $("kpi-running").textContent = String(running);
    const mobBadge = $("mob-running-badge");
    if (mobBadge) {
      mobBadge.textContent = String(running);
      mobBadge.classList.toggle("hidden", running <= 0);
    }
    $("kpi-proxied").textContent = String(proxied);
    $("kpi-manual").textContent = String(manual);
    $("btn-stop-all").disabled = running === 0;
  }

  function renderBatchBar() {
    const filtered = getFilteredItems();
    const validIds = new Set(state.profiles.map((x) => x.profile.profile_id));
    for (const id of Array.from(state.selectedIds)) {
      if (!validIds.has(id)) state.selectedIds.delete(id);
    }

    const totalSel = state.selectedIds.size;
    const allFilteredChecked =
      filtered.length > 0 && filtered.every((x) => state.selectedIds.has(x.profile.profile_id));
    const someFilteredChecked =
      filtered.some((x) => state.selectedIds.has(x.profile.profile_id));

    const chkAll = $("chk-select-all");
    if (chkAll) {
      chkAll.checked = allFilteredChecked;
      chkAll.indeterminate = someFilteredChecked && !allFilteredChecked;
      chkAll.disabled = filtered.length === 0;
    }

    const bar = $("batch-bar");
    if (bar) bar.classList.toggle("has-selection", totalSel > 0);
    const summary = $("txt-select-summary");
    if (summary) {
      summary.textContent =
        totalSel > 0 ? `${totalSel} ${t("batch_selected")}` : t("batch_select_all");
    }
    const btnClear = $("btn-clear-select");
    if (btnClear) btnClear.classList.toggle("hidden", totalSel === 0);
    const actions = $("batch-actions");
    if (actions) actions.classList.toggle("hidden", totalSel === 0);
  }

  function renderProfileList() {
    const listEl = $("profile-list");
    const items = getFilteredItems();
    renderBatchBar();

    if (state.selectedId && !state.profiles.some((x) => x.profile.profile_id === state.selectedId)) {
      state.selectedId = null;
      state.inspectorOpen = false;
    }

    if (items.length === 0) {
      listEl.innerHTML = `<div class="empty-state"><div>${esc(t("empty_profiles"))}</div></div>`;
      return;
    }

    listEl.replaceChildren();
    items.forEach(({ profile: p, status: st }) => {
      const selected = state.inspectorOpen && p.profile_id === state.selectedId;
      const checked = state.selectedIds.has(p.profile_id);
      const os = p.os_and_ua || {};
      const px = p.network_and_proxy?.proxy || {};
      const pf = p.network_and_proxy?.ip_preflight || {};
      const trOn = p.extension_preset?.builtin_translate?.enabled;
      const autoOn = p.automation?.enabled;
      const commonPct = Math.round((p.fingerprint_source?.commonness_score || 0.9) * 100);
      const chromeMajor = (os.browser_version || "131").split(".")[0];

      const osTitle = `${os.target_os === "macos" ? "macOS" : os.target_os === "windows" ? "Windows" : "Linux"} ${os.os_version || ""} (${os.arch || ""}/${os.bitness || ""})`;
      const netLine1 =
        px.enabled && px.protocol !== "direct"
          ? `${(px.protocol || "").toUpperCase()} · ${pf.last_exit_ip || px.host || "—"}`
          : `${t("direct")} · ${pf.last_exit_ip || t("not_checked")}`;
      const cc = pf.last_country_code || pf.last_country || "";
      const geoText = cc ? `${cc}${pf.last_city ? ", " + pf.last_city : ""}` : t("not_checked");
      const bridgeText = px.enabled && px.protocol !== "direct" ? ` (Bridge:${px.local_bridge_enabled ? "ON" : "OFF"})` : "";

      const isStarting = !!st.starting || state.startingIds.has(p.profile_id);
      const card = document.createElement("article");
      card.className = "profile-card" + (selected ? " selected" : "");
      card.innerHTML = `
        <div class="profile-card-header">
          <div class="profile-card-title-group">
            <input type="checkbox" class="card-checkbox" data-action="check-card" ${checked ? "checked" : ""} aria-label="Select ${esc(p.name)}" />
            <h3 class="profile-card-name">${esc(p.name)}</h3>
            <span class="pill pill-sm pill-secondary">${esc(p.group || "default")}</span>
            ${
              st.running
                ? `<span class="pill pill-sm pill-success"><span class="dot dot-success"></span>${esc(t("status_running"))} · PID ${st.pid || 0}</span>`
                : isStarting
                ? `<span class="pill pill-sm pill-warning"><span class="dot dot-warning"></span>${esc(t("btn_starting"))}</span>`
                : `<span class="pill pill-sm pill-neutral">${esc(t("status_stopped"))}</span>`
            }
          </div>
          <button type="button" class="btn btn-sm ${st.running ? "btn-danger" : isStarting ? "btn-secondary" : "btn-success"}" data-action="toggle-run" ${isStarting ? "disabled" : ""}>
            ${esc(st.running ? t("btn_stop") : isStarting ? t("btn_starting") : t("btn_launch"))}
          </button>
        </div>
        <div class="profile-card-grid">
          <div class="meta-col">
            <span class="meta-label">${esc(t("card_env"))}</span>
            <span class="meta-primary">${esc(osTitle)}</span>
            <span class="meta-mono text-info">${
              state.health?.browser_engine_kind === "android_webview" || typeof window.KuroMaskAndroid !== "undefined"
                ? `Android Built-in · ${esc(t("commonness"))} ${commonPct}%`
                : p.browser_mode === "system_chrome"
                ? "Official Chrome (Cookie/IP Only)"
                : p.kernel_version
                ? `C++ Kernel v${esc(p.kernel_version.split(".")[0])} (${esc(p.kernel_version)})`
                : state.health?.active_kernel_version
                ? `C++ Kernel v${esc(state.health.active_kernel_version.split(".")[0])} · ${esc(t("commonness"))} ${commonPct}%`
                : `Chrome ${esc(chromeMajor)} · ${esc(t("commonness"))} ${commonPct}%`
            }</span>
          </div>
          <div class="meta-col">
            <span class="meta-label">${esc(t("card_net"))}</span>
            <span class="meta-mono">${esc(netLine1)}</span>
            <span class="meta-sub">${esc(geoText + bridgeText)}</span>
          </div>
          <div class="meta-col">
            <span class="meta-label">${esc(t("card_iso"))}</span>
            <div class="meta-chips">
              <span class="chip ${trOn ? "pill-success" : "pill-neutral"}">${esc(trOn ? t("badge_translate_on") : t("badge_translate_off"))}</span>
              ${
                autoOn
                  ? `<span class="chip pill-secondary">L2: ${esc(p.automation?.engine || "patchright")}</span>`
                  : `<span class="chip pill-info">${esc(t("badge_manual"))}</span>`
              }
            </div>
          </div>
        </div>
      `;

      card.querySelector("[data-action='check-card']").addEventListener("click", (e) => {
        e.stopPropagation();
        if (e.target.checked) {
          state.selectedIds.add(p.profile_id);
        } else {
          state.selectedIds.delete(p.profile_id);
        }
        renderBatchBar();
      });

      card.addEventListener("click", (e) => {
        if (e.target.closest("[data-action='toggle-run']") || e.target.closest("[data-action='check-card']")) return;
        state.selectedId = p.profile_id;
        state.inspectorOpen = true;
        renderProfileList();
        renderInspector();
      });

      card.querySelector("[data-action='toggle-run']").addEventListener("click", (e) => {
        e.stopPropagation();
        if (st.running) {
          stopProfile(p.profile_id, p.name);
        } else {
          startProfile(p.profile_id, p.name);
        }
      });

      listEl.appendChild(card);
    });
  }

  function renderInspector() {
    const item = getSelectedItem();
    const has = !!item;
    const show = has && state.inspectorOpen;
    const grid = $("workspace-grid");
    if (grid) grid.classList.toggle("inspector-open", show);

    $("insp-empty").classList.toggle("hidden", has);
    $("btn-insp-edit").disabled = !has;
    $("btn-foot-audit").disabled = !has;
    $("btn-foot-preflight").disabled = !has;
    $("btn-foot-delete").disabled = !has;

    ["fingerprint", "network", "tools"].forEach((tab) => {
      const panel = $("insp-panel-" + tab);
      panel.classList.toggle("hidden", !has || state.inspTab !== tab);
    });
    document.querySelectorAll("[data-insp-tab]").forEach((btn) => {
      btn.classList.toggle("active", btn.getAttribute("data-insp-tab") === state.inspTab);
    });

    if (!item) {
      $("insp-title").textContent = "—";
      $("insp-subtitle").textContent = "—";
      $("insp-subtitle").className = "inspector-subtitle text-muted";
      return;
    }

    const { profile: p, status: st } = item;
    const os = p.os_and_ua || {};
    const hw = p.hardware || {};
    const sc = p.screen || {};
    const gl = p.graphics?.webgl || {};
    const gpu = p.graphics?.webgpu || {};
    const cv = p.graphics?.canvas || {};
    const au = p.audio || {};
    const ft = p.fonts || {};
    const lt = p.network_and_proxy?.locale_and_timezone || {};
    const geo = p.network_and_proxy?.geolocation || {};
    const rtc = p.network_and_proxy?.webrtc || {};
    const px = p.network_and_proxy?.proxy || {};
    const pf = p.network_and_proxy?.ip_preflight || {};

    $("insp-title").textContent = p.name;
    if (st.running) {
      $("insp-subtitle").textContent = `${t("status_running")} · PID ${st.pid || 0} · ${p.group || "default"}`;
      $("insp-subtitle").className = "inspector-subtitle text-success";
    } else {
      $("insp-subtitle").textContent = `${t("status_stopped")} · ${p.group || "default"} · ${p.profile_id}`;
      $("insp-subtitle").className = "inspector-subtitle text-muted";
    }

    $("insp-runtime").textContent = `Chrome ${os.browser_version || ""} · ${os.navigator_platform || ""} · ${hw.hardware_concurrency || 0}C / ${hw.device_memory || 0}GB · Touch ${hw.max_touch_points || 0}`;
    $("insp-screen").textContent = `${sc.width}×${sc.height} (Avail ${sc.avail_width}×${sc.avail_height}, Win ${sc.initial_window_width}×${sc.initial_window_height}, DPR ${sc.device_scale_factor}, ${sc.color_depth}bit)`;
    $("insp-gpu").textContent = `${gl.unmasked_renderer || "—"} (${gl.unmasked_vendor || ""})`;
    const ch = os.client_hints || {};
    $("insp-ch").textContent = `${ch.platform || ""} ${ch.platform_version || ""} · ${ch.architecture || ""}/${ch.bitness || ""} · ${(ch.brands || []).map((b) => `${b.brand} v${b.version}`).join(", ")}`;

    $("insp-seed").textContent = `${p.fingerprint_seed || ""} (${p.farbling_scope || "seed_plus_etld1"})`;
    $("insp-ua").textContent = os.user_agent || "—";
    $("insp-webgpu").textContent = `WebGPU: ${gpu.enabled ? "ON" : "OFF"} (${gpu.vendor || ""}/${gpu.architecture || ""}) | Canvas: ${cv.mode || ""} (±${cv.lsb_noise_amplitude || 0}, W:${!!cv.sync_workers}, I:${!!cv.sync_iframes}) | Audio: ${au.sample_rate || 48000}Hz/${au.channel_count || 2}ch`;
    $("insp-fonts").textContent = `Pack=${ft.target_os_font_pack || ""} | Jitter=${ft.text_metrics_subpixel_jitter || 0}px | HostCJK=[${(ft.host_cjk_fallback_policy?.preserved_cjk_fonts || []).join(", ")}] | Allowed=${(ft.allowed_fonts || []).length}`;
    $("insp-rtc").textContent = `${lt.accept_language || ""} | Geo=${geo.mode || ""} (${geo.latitude || 0}, ${geo.longitude || 0}) | WebRTC=${rtc.ip_handling_policy || ""} (ICE Replace ${rtc.replace_public_ip_in_ice ? "ON" : "OFF"})`;

    $("insp-proxy").textContent =
      px.enabled && px.protocol !== "direct"
        ? `${(px.protocol || "").toUpperCase()} ${px.username ? px.username + "@" : ""}${px.host}:${px.port} (Bridge:${px.local_bridge_enabled ? "ON" : "OFF"}, RemoteDNS:${px.remote_dns ? "ON" : "OFF"})`
        : t("direct");
    const button = $("insp-google");
    const result = $("insp-google-result");
    const session = [p.profile_id, st.started_at, st.proxy_bridge_addr].join("/");
    $("insp-google-wrap").classList.toggle("hidden", !st.running || !st.proxy_bridge_addr);
    if (button.dataset.session !== session) {
      button.dataset.session = session;
      result.textContent = "";
      button.disabled = false;
    }
    button.onclick = async () => {
      button.disabled = true;
      result.textContent = t("btn_testing_proxy");
      try {
        const r = await api(`/api/v1/profiles/${encodeURIComponent(p.profile_id)}/test-google`, { method: "POST" });
        if (button.dataset.session === session) result.textContent = `HTTP ${r.status} · ${r.latency_ms} ms`;
      } catch (e) {
        if (button.dataset.session === session) result.textContent = e.message;
      } finally {
        if (button.dataset.session === session) button.disabled = false;
      }
    };
    const saved = $("insp-proxy").textContent;
    const runtime = st.running && st.launch_proxy
      ? [st.launch_engine, st.launch_proxy, st.proxy_bridge_addr, st.launch_storage].filter(Boolean).join(" · ")
      : "";
    const path = p.storage?.user_data_dir_rel;
    $("insp-proxy").textContent = [
      `${t("saved_config")} · ${saved}`,
      runtime && `${t("at_launch")} · ${runtime}`,
      path && path !== `profiles/${p.profile_id}/user_data` && `⚠ ${t("legacy_path")} · ${path}`,
    ].filter(Boolean).join(" | ");
    const exitCc = pf.last_country_code || pf.last_country || "";
    $("insp-exit").textContent = pf.last_exit_ip
      ? `${pf.last_exit_ip} (${exitCc}${pf.last_city ? ", " + pf.last_city : ""})`
      : t("not_checked");
    if (st.running && st.preflight?.exit_ip) {
      $("insp-exit").textContent = [t("at_launch"), st.preflight.exit_ip, st.preflight.city, st.preflight.checked_at].filter(Boolean).join(" · ");
    } else if (pf.last_exit_ip) {
      $("insp-exit").textContent = t("last_check") + " · " + $("insp-exit").textContent;
    }
    $("insp-tz").textContent = `${lt.intl_locale || ""} · [${(lt.languages || []).join(", ")}] · ${lt.timezone || ""} (${lt.timezone_enforcement || ""})`;
    $("insp-net-rtc").textContent = `WebRTC=${rtc.ip_handling_policy || ""} · SpoofIP=${rtc.spoofed_public_ip || "auto"} · Geo=${geo.mode || ""} (${geo.latitude || 0}, ${geo.longitude || 0}, ±${geo.accuracy || 50}m)`;
  }

  function renderAll() {
    applyStaticI18n();
    renderTopbar();
    renderSidebar();
    renderKpis();
    renderProfileList();
    renderInspector();
  }

  async function refreshData(silent) {
    try {
      const [h, list, kRes] = await Promise.all([
        api("/api/v1/health"),
        api("/api/v1/profiles"),
        api("/api/v1/chromium/kernels").catch(() => ({ kernels: [] })),
      ]);
      state.health = h;
      state.kernels = kRes.kernels || [];
      if (h.locale && !silent && state.locale !== h.locale) {
        state.locale = h.locale;
      }
      state.profiles = list.items || [];
      renderAll();
    } catch (e) {
      if (!silent) toast(e.message, true);
    }
  }

  async function startProfile(id, name) {
    if (state.startingIds.has(id)) return;
    state.startingIds.add(id);
    renderProfileList();
    try {
      const st = await api(`/api/v1/profiles/${encodeURIComponent(id)}/start`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({}),
      });
      const pf = st.preflight;
      const pfInfo = pf && pf.exit_ip ? ` · ${pf.exit_ip} (${pf.timezone || pf.country_code || ""})` : "";
      if (window.KuroMaskAndroid && typeof window.KuroMaskAndroid.openIsolatedBrowser === "function") {
        const found = state.profiles.find((x) => x.profile.profile_id === id);
        const prof = found ? found.profile : null;
        const ua = (prof && prof.os_and_ua && prof.os_and_ua.user_agent) || "";
        const acceptLang = (prof && prof.network_and_proxy && prof.network_and_proxy.locale_and_timezone && prof.network_and_proxy.locale_and_timezone.accept_language) || "";
        const bridge = st.proxy_bridge_addr || "";
        toast(`${name} ready${pfInfo}`, false);
        await refreshData(true);
        window.KuroMaskAndroid.openIsolatedBrowser(id, name, ua, "https://pixelscan.net", bridge, acceptLang);
      } else {
        toast(`${name} launched (PID ${st.pid || 0}${pfInfo})`, false);
        await refreshData(true);
      }
    } catch (e) {
      if (e.data && e.data.status && e.data.status.validation) {
        openAuditModal(`Launch Blocked — ${name}`, e.data.status.validation);
      }
      toast(e.message, true);
    } finally {
      state.startingIds.delete(id);
      renderProfileList();
    }
  }

  async function stopProfile(id, name) {
    try {
      await api(`/api/v1/profiles/${encodeURIComponent(id)}/stop`, { method: "POST" });
      toast(`${name} stopped`, false);
      await refreshData(true);
    } catch (e) {
      toast(e.message, true);
    }
  }

  async function stopAllProfiles() {
    try {
      await api("/api/v1/profiles/stop-all", { method: "POST" });
      toast("All running profiles stopped", false);
      await refreshData(true);
    } catch (e) {
      toast(e.message, true);
    }
  }

  async function runPreflightFor(item) {
    if (!item) return;
    const { profile: p } = item;
    toast(`Checking exit IP for ${p.name}...`, false);
    try {
      const res = await api(`/api/v1/profiles/${encodeURIComponent(p.profile_id)}/preflight`, { method: "POST" });
      const pf = res.preflight || {};
      toast(`${p.name}: ${pf.exit_ip || "—"} (${pf.country_code || pf.country || ""}) · ${pf.timezone || ""} (${pf.latency_ms || 0}ms)`, false);
      await refreshData(true);
    } catch (e) {
      toast(e.message, true);
    }
  }

  async function runAuditFor(item) {
    if (!item) return;
    try {
      const rep = await api(`/api/v1/profiles/${encodeURIComponent(item.profile.profile_id)}/validate`, { method: "POST" });
      openAuditModal(`${t("modal_audit_title")} — ${item.profile.name}`, rep);
    } catch (e) {
      toast(e.message, true);
    }
  }

  async function cloneProfile(item) {
    if (!item) return;
    try {
      const res = await api(`/api/v1/profiles/${encodeURIComponent(item.profile.profile_id)}/clone`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({}),
      });
      if (res.profile) state.selectedId = res.profile.profile_id;
      toast(`Cloned: ${res.profile?.name || item.profile.name}`, false);
      await refreshData(true);
    } catch (e) {
      toast(e.message, true);
    }
  }

  async function importZip() {
    try {
      const res = await api("/api/v1/dialog/import-zip", { method: "POST" });
      if (res.cancelled) return;
      const cnt = res.count || (res.profiles ? res.profiles.length : 1);
      if (res.profile) {
        state.selectedId = res.profile.profile_id;
      }
      toast(cnt > 1 ? `Imported ${cnt} profiles` : `Imported: ${res.profile?.name || "profile"}`, false);
      await refreshData(true);
    } catch (e) {
      if (e.status === 501) {
        $("fallback-zip-input").click();
      } else {
        toast(e.message, true);
      }
    }
  }

  async function exportBatchZip() {
    const ids = Array.from(state.selectedIds);
    if (ids.length === 0) return;
    try {
      const res = await api("/api/v1/dialog/export-batch", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ profile_ids: ids }),
      });
      if (res.cancelled) return;
      toast(`Exported ${res.count || ids.length} profile(s) to ${res.path}`, false);
    } catch (e) {
      if (e.status === 501) {
        try {
          const resp = await fetch("/api/v1/profiles/export-batch", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ profile_ids: ids }),
          });
          if (!resp.ok) {
            const errJson = await resp.json().catch(() => ({}));
            throw new Error(errJson.error || "Batch export failed");
          }
          const blob = await resp.blob();
          const url = URL.createObjectURL(blob);
          const a = document.createElement("a");
          a.href = url;
          a.download = ids.length === 1 ? `${ids[0]}-backup.zip` : `kuromask-bundle-${ids.length}-profiles.zip`;
          document.body.appendChild(a);
          a.click();
          a.remove();
          URL.revokeObjectURL(url);
          toast(`Exported ${ids.length} profile(s)`, false);
        } catch (err2) {
          toast(err2.message, true);
        }
      } else {
        toast(e.message, true);
      }
    }
  }

  async function runProxyFormTest(proxy, btnEl, wrapEl, resEl) {
    if (!btnEl || !resEl) return;
    btnEl.disabled = true;
    btnEl.textContent = t("btn_testing_proxy");
    if (wrapEl) wrapEl.classList.remove("hidden");
    resEl.className = "proxy-test-result pending";
    resEl.textContent = `${t("btn_testing_proxy")} (${(proxy.protocol || "direct").toUpperCase()}${proxy.host ? " " + proxy.host + ":" + proxy.port : ""})`;
    try {
      const data = await api("/api/v1/proxy/test", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(proxy),
      });
      const pf = data.preflight || {};
      const cc = pf.country_code || pf.country || "";
      const loc = [cc, pf.city].filter(Boolean).join(", ");
      const parts = [
        `✓ ${pf.exit_ip || "OK"}`,
        loc ? `(${loc})` : "",
        pf.timezone ? `· ${pf.timezone}` : "",
        pf.isp ? `· ${pf.isp}` : "",
        `· ${pf.latency_ms ?? 0}ms`,
      ].filter(Boolean);
      resEl.className = "proxy-test-result ok";
      resEl.textContent = parts.join(" ");
    } catch (e) {
      resEl.className = "proxy-test-result err";
      resEl.textContent = `✕ ${e.message || "Proxy test failed"}`;
    } finally {
      btnEl.disabled = false;
      btnEl.textContent = t("btn_test_proxy");
    }
  }

  function canReuseSshProxy(item) {
    return item.active && (item.protocol === "https" || item.protocol === "socks5");
  }

  function buildReusedProxyConfig(host, item) {
    return {
      enabled: true,
      protocol: item.protocol,
      tls_cert_sha256: item.tls_cert_sha256 || "",
      host: host,
      port: item.port,
      username: item.username || "",
      password: item.password || "",
      ssh_private_key_path: "",
      local_bridge_enabled: true,
      tls_mitm_forbidden: true,
      remote_dns: true,
    };
  }

  async function runQuickSshDetect(sshProxy, btnEl, boxEl, onReuse) {
    if (!sshProxy.host || !sshProxy.username) {
      toast("Please fill SSH Host and Username first", true);
      return;
    }
    if (!btnEl || !boxEl) return;
    btnEl.disabled = true;
    btnEl.textContent = t("btn_ssh_detecting");
    boxEl.classList.remove("hidden");
    boxEl.innerHTML = `<div class="proxy-test-result pending">${esc(t("btn_ssh_detecting"))} (${esc(sshProxy.username)}@${esc(sshProxy.host)}:${esc(sshProxy.port || 22)})</div>`;
    try {
      const res = await api("/api/v1/proxy/ssh-inspect", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ ssh: sshProxy }),
      });
      const list = (res.installed_proxies || []).filter(canReuseSshProxy);
      if (list.length === 0) {
        boxEl.innerHTML = `<div class="proxy-test-result ok">✓ ${esc(t("wiz_no_installed"))} ${res.suggested_ports?.length ? "(Free ports: " + esc(res.suggested_ports.join(", ")) + ")" : ""}</div>`;
      } else {
        const rows = list
          .map(
            (it, idx) => `
          <div class="installed-proxy-row">
            <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
              <span class="pill pill-sm ${it.active ? "pill-success" : "pill-warning"}">${it.active ? "Active" : "Stopped"}</span>
              <span class="pill pill-sm ${it.kuromask_managed ? "pill-secondary" : "pill-info"}">${it.kuromask_managed ? "KuroMask" : "Existing"}</span>
              <span class="meta-mono"><strong>${esc(it.protocol.toUpperCase())} :${it.port}</strong></span>
              <span class="text-muted">${esc(it.engine)}${it.username ? " · " + esc(it.username) : ""}</span>
            </div>
            <button type="button" class="btn btn-sm btn-primary" data-quick-reuse="${idx}">${esc(t("btn_ssh_reuse"))}</button>
          </div>`
          )
          .join("");
        boxEl.innerHTML = `
          <div class="proxy-test-result warn" style="margin-bottom:6px;">⚠ ${esc(t("wiz_dup_warn"))}</div>
          <div class="installed-proxy-list">${rows}</div>
        `;
        boxEl.querySelectorAll("[data-quick-reuse]").forEach((b) => {
          b.addEventListener("click", () => {
            const it = list[Number(b.getAttribute("data-quick-reuse"))];
            if (it && canReuseSshProxy(it) && typeof onReuse === "function") {
              onReuse(buildReusedProxyConfig(sshProxy.host, it), it);
            }
          });
        });
      }
    } catch (e) {
      boxEl.innerHTML = `<div class="proxy-test-result err">✕ ${esc(e.message || "SSH detection failed")}</div>`;
    } finally {
      btnEl.disabled = false;
      btnEl.textContent = t("btn_ssh_detect");
    }
  }

  function openSshProxyWizard(sshProxy, onBack, onApply) {
    if (!sshProxy.host || !sshProxy.username) {
      toast("Please fill SSH Host and Username first", true);
      return;
    }

    const wiz = {
      step: 1,
      scanning: false,
      deploying: false,
      uninstalling: false,
      inspect: null,
      inspectErr: "",
      targetProto: "https",
      port: "",
      user: "",
      pass: "",
      forceNew: false,
      deployRes: null,
      deployErr: "",
      statusMsg: "",
      statusKind: "",
    };

    const renderWizard = () => {
      const s1Cls = wiz.step > 1 ? "done" : "active";
      const s2Cls = wiz.step === 2 ? "active" : wiz.step > 2 ? "done" : "";
      const s3Cls = wiz.step === 3 ? "active" : "";

      const stepsBar = `
        <div class="wiz-steps">
          <div class="wiz-step ${s1Cls}">${esc(t("wiz_step1"))}</div>
          <div class="wiz-step ${s2Cls}">${esc(t("wiz_step2"))}</div>
          <div class="wiz-step ${s3Cls}">${esc(t("wiz_step3"))}</div>
        </div>
      `;

      const instList = wiz.inspect?.installed_proxies || [];
      const hasActiveExisting = instList.some((x) => x.active);

      let serverSection = "";
      if (wiz.scanning) {
        serverSection = `
          <div class="wiz-section">
            <div class="wiz-section-title">
              <span>SSH: <span class="meta-mono">${esc(sshProxy.username)}@${esc(sshProxy.host)}:${esc(sshProxy.port || 22)}</span></span>
              <span class="pill pill-sm pill-info">Scanning...</span>
            </div>
            <div class="proxy-test-result pending">Connecting via SSH to detect existing proxies, OS, and free TCP ports...</div>
          </div>
        `;
      } else if (wiz.inspectErr) {
        serverSection = `
          <div class="wiz-section">
            <div class="wiz-section-title">
              <span>SSH: <span class="meta-mono">${esc(sshProxy.username)}@${esc(sshProxy.host)}:${esc(sshProxy.port || 22)}</span></span>
              <button type="button" class="btn btn-sm btn-secondary" id="wiz-rescan">${esc(t("btn_ssh_rescan"))}</button>
            </div>
            <div class="proxy-test-result err">✕ ${esc(wiz.inspectErr)}</div>
          </div>
        `;
      } else if (wiz.inspect) {
        const ins = wiz.inspect;
        const chipsHtml = (ins.suggested_ports || [])
          .map((p) => {
            const active = String(p) === String(wiz.port) ? "active" : "";
            return `<button type="button" class="port-chip ${active}" data-wiz-port="${p}">${p}</button>`;
          })
          .join("");

        const dupBanner = hasActiveExisting
          ? `<div class="proxy-test-result warn">⚠ ${esc(t("wiz_dup_warn"))}</div>`
          : "";

        const instHtml =
          instList.length === 0
            ? `<div class="text-muted" style="font-size:12px;">${esc(t("wiz_no_installed"))}</div>`
            : `<div class="installed-proxy-list">${instList
                .map(
                  (it, idx) => `
                <div class="installed-proxy-row">
                  <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                    <span class="pill pill-sm ${it.active ? "pill-success" : "pill-warning"}">${it.active ? "Active" : "Stopped"}</span>
                    <span class="pill pill-sm ${it.kuromask_managed ? "pill-secondary" : "pill-info"}">${it.kuromask_managed ? "KuroMask" : "Existing"}</span>
                    <span class="meta-mono"><strong>${esc(it.protocol.toUpperCase())} :${it.port}</strong></span>
                    <span class="text-muted">${esc(it.engine)} · ${esc(it.service_manager)}${it.username ? " · " + esc(it.username) : ""}</span>
                  </div>
                  <div class="form-row-inline" style="gap:6px;flex-shrink:0;">
                    <button type="button" class="btn btn-sm btn-primary" data-wiz-reuse="${idx}" ${canReuseSshProxy(it) ? "" : "disabled"}>${esc(t("btn_ssh_reuse"))}</button>
                    ${
                      it.kuromask_managed
                        ? `<button type="button" class="btn btn-sm btn-danger" data-wiz-uninst="${it.port}" ${wiz.uninstalling ? "disabled" : ""}>${esc(t("btn_ssh_uninstall"))}</button>`
                        : ""
                    }
                  </div>
                </div>`
                )
                .join("")}</div>`;

        const hasKuroManaged = instList.some((x) => x.kuromask_managed) || ins.gost_installed;

        serverSection = `
          <div class="wiz-section">
            <div class="wiz-section-title">
              <span>${esc(ins.os_info || "Linux")} · <span class="meta-mono">${esc(ins.arch || "")}</span> · ${ins.has_systemd && ins.is_privileged ? "systemd" : "nohup"}${ins.gost_installed ? " · GOST Ready" : ""}</span>
              <button type="button" class="btn btn-sm btn-secondary" id="wiz-rescan" ${wiz.scanning ? "disabled" : ""}>${esc(t("btn_ssh_rescan"))}</button>
            </div>
            ${dupBanner}
            ${hasActiveExisting && !instList.some(canReuseSshProxy) && !wiz.forceNew && !wiz.deployRes
              ? `<button type="button" class="btn btn-sm btn-secondary" id="wiz-add-https" ${wiz.deploying || wiz.uninstalling ? "disabled" : ""}>${esc(t("wiz_add_https"))}</button>`
              : ""}
            <div>
              <div class="wiz-section-title" style="margin-bottom:6px;">
                <span>${esc(t("wiz_installed_title"))} (${instList.length})</span>
                ${
                  hasKuroManaged
                    ? `<button type="button" class="btn btn-sm btn-danger" id="wiz-uninst-all" ${wiz.uninstalling ? "disabled" : ""}>${esc(t("btn_ssh_uninstall_all"))}</button>`
                    : ""
                }
              </div>
              ${instHtml}
            </div>
            <div style="border-top:1px solid var(--outline-variant);padding-top:8px;">
              <div class="form-label" style="margin-bottom:6px;">${esc(t("wiz_free_ports"))}</div>
              <div class="port-chip-row">${chipsHtml || '<span class="text-muted" style="font-size:12px;">Auto on deploy</span>'}</div>
            </div>
          </div>
        `;
      }

      const deployBlockedByDup = hasActiveExisting && !wiz.forceNew;
      const configSection = `
        <div class="wiz-section">
          <div class="wiz-section-title"><span>${esc(t("wiz_step2"))}</span></div>
          <div class="form-grid">
            <div class="form-field">
              <label class="form-label">Target Proxy Protocol</label>
              <select class="form-select" id="wiz-proto" ${wiz.deploying ? "disabled" : ""}>
                <option value="https" ${wiz.targetProto === "https" ? "selected" : ""}>${esc(t("wiz_https"))}</option>
                <option value="socks5" ${wiz.targetProto === "socks5" ? "selected" : ""}>SOCKS5 Proxy</option>
              </select>
            </div>
            <div class="form-field">
              <label class="form-label">Remote Listening Port (Auto-verified Free)</label>
              <input class="form-input" id="wiz-port" value="${esc(wiz.port)}" placeholder="Auto free port (20000~55000)" />
            </div>
            <div class="form-field">
              <label class="form-label">Proxy Username (Optional)</label>
              <input class="form-input" id="wiz-user" value="${esc(wiz.user)}" placeholder="Auto-generate (km_xxxx)" />
            </div>
            <div class="form-field">
              <label class="form-label">Proxy Password (Optional)</label>
              <input class="form-input" id="wiz-pass" value="${esc(wiz.pass)}" placeholder="Auto-generate 20-char strong password" />
            </div>
          </div>
          ${
            hasActiveExisting
              ? `<label class="check-row"><input type="checkbox" id="wiz-force-new" ${wiz.forceNew ? "checked" : ""} /> ${esc(t("wiz_force_new"))}</label>`
              : ""
          }
          <div class="form-row-inline" style="justify-content:flex-end;">
            <button type="button" class="btn btn-primary" id="wiz-deploy-btn" ${wiz.deploying || wiz.scanning || wiz.uninstalling || deployBlockedByDup ? "disabled" : ""}>
              ${esc(wiz.deploying ? t("btn_ssh_deploying") : t("btn_ssh_deploy_now"))}
            </button>
          </div>
        </div>
      `;

      let resultSection = "";
      if (wiz.statusMsg) {
        resultSection += `<div class="proxy-test-result ${esc(wiz.statusKind || "pending")}" style="margin-bottom:10px;">${esc(wiz.statusMsg)}</div>`;
      }
      if (wiz.deployErr) {
        resultSection += `<div class="proxy-test-result err" style="margin-bottom:10px;">✕ ${esc(wiz.deployErr)}</div>`;
      }
      if (wiz.deployRes && wiz.deployRes.proxy) {
        const dp = wiz.deployRes.proxy;
        const pf = wiz.deployRes.preflight;
        const pfBanner = pf
          ? `<div class="proxy-test-result ok">✓ Verified Exit IP: ${esc(pf.exit_ip || "")} (${esc([pf.country_code || pf.country, pf.city].filter(Boolean).join(", "))}) · ${esc(pf.timezone || "")} · ${pf.latency_ms ?? 0}ms</div>`
          : `<div class="proxy-test-result warn">⚠ ${esc(wiz.deployRes.preflight_error || "Started on server, but external probe failed. Allow TCP " + dp.port + " in your VPS cloud firewall.")}</div>`;
        resultSection += `
          <div class="wiz-section">
            <div class="wiz-section-title">
              <span>${esc(t("wiz_step3"))} · ${esc(wiz.deployRes.engine)} / ${esc(wiz.deployRes.service_manager)}</span>
              <span class="pill pill-sm ${pf ? "pill-success" : "pill-warning"}">${pf ? "Verified" : "Check Firewall"}</span>
            </div>
            <div class="info-box-mono">${esc(dp.protocol.toUpperCase())}://${esc(dp.username)}:${esc(dp.password)}@${esc(dp.host)}:${esc(dp.port)}</div>
            ${dp.tls_cert_sha256 ? `<div class="info-box-mono">SHA-256 · ${esc(dp.tls_cert_sha256)}</div>` : ""}
            ${pfBanner}
            <div class="text-muted">${esc(t("wiz_save_hint"))}</div>
            <div class="form-row-inline" style="justify-content:flex-end;flex-wrap:wrap;">
              <button type="button" class="btn btn-sm btn-danger" id="wiz-rollback">${esc(t("btn_ssh_rollback"))}</button>
              <button type="button" class="btn btn-sm btn-secondary" id="wiz-retry-test">${esc(t("btn_ssh_retry_test"))}</button>
              <button type="button" class="btn btn-primary" id="wiz-apply-btn">${esc(t("btn_ssh_apply_form"))}</button>
            </div>
          </div>
        `;
      }

      const footer = `
        <span class="text-muted" style="font-size:11.5px;">${esc(sshProxy.username)}@${esc(sshProxy.host)}:${esc(sshProxy.port || 22)}</span>
        <div class="modal-footer-right">
          <button type="button" class="btn btn-secondary" id="wiz-back">${esc(t("btn_ssh_back"))}</button>
        </div>
      `;

      openModal(t("wiz_title"), "modal-md", stepsBar + serverSection + configSection + resultSection, footer);

      $("wiz-back").addEventListener("click", () => {
        if (typeof onBack === "function") onBack();
      });

      const rescanBtn = $("wiz-rescan");
      if (rescanBtn) rescanBtn.addEventListener("click", () => runInspect());

      $("modal-body").querySelectorAll("[data-wiz-port]").forEach((chip) => {
        chip.addEventListener("click", () => {
          wiz.port = chip.getAttribute("data-wiz-port") || "";
          wiz.step = Math.max(wiz.step, 2);
          renderWizard();
        });
      });

      $("modal-body").querySelectorAll("[data-wiz-reuse]").forEach((btn) => {
        btn.addEventListener("click", () => {
          const it = instList[Number(btn.getAttribute("data-wiz-reuse"))];
          if (it && canReuseSshProxy(it) && typeof onApply === "function") {
            onApply(buildReusedProxyConfig(sshProxy.host, it));
          }
        });
      });

      $("modal-body").querySelectorAll("[data-wiz-uninst]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const p = Number(btn.getAttribute("data-wiz-uninst") || 0);
          if (p > 0) await runUninstall(p, false);
        });
      });

      const uninstAllBtn = $("wiz-uninst-all");
      if (uninstAllBtn) {
        uninstAllBtn.addEventListener("click", () => runUninstall(null, true));
      }

      $("wiz-add-https")?.addEventListener("click", () => {
        wiz.targetProto = "https";
        wiz.port = String(wiz.inspect.suggested_ports?.[0] || "");
        wiz.forceNew = true;
        wiz.step = 2;
        renderWizard();
        $("wiz-deploy-btn").focus();
      });

      const forceChk = $("wiz-force-new");
      if (forceChk) {
        forceChk.addEventListener("change", () => {
          wiz.forceNew = forceChk.checked;
          renderWizard();
        });
      }

      $("wiz-proto").addEventListener("change", (e) => {
        wiz.targetProto = e.target.value;
      });
      $("wiz-port").addEventListener("input", (e) => {
        wiz.port = e.target.value.trim();
      });
      $("wiz-user").addEventListener("input", (e) => {
        wiz.user = e.target.value.trim();
      });
      $("wiz-pass").addEventListener("input", (e) => {
        wiz.pass = e.target.value.trim();
      });

      $("wiz-deploy-btn").addEventListener("click", () => runDeploy());

      const applyBtn = $("wiz-apply-btn");
      if (applyBtn && wiz.deployRes?.proxy) {
        applyBtn.addEventListener("click", () => {
          if (typeof onApply === "function") onApply(wiz.deployRes.proxy);
        });
      }

      const retryBtn = $("wiz-retry-test");
      if (retryBtn && wiz.deployRes?.proxy) {
        retryBtn.addEventListener("click", async () => {
          retryBtn.disabled = true;
          wiz.statusMsg = "Testing deployed proxy connectivity...";
          wiz.statusKind = "pending";
          renderWizard();
          try {
            const res = await api("/api/v1/proxy/test", {
              method: "POST",
              headers: { "Content-Type": "application/json" },
              body: JSON.stringify(wiz.deployRes.proxy),
            });
            wiz.deployRes.preflight = res.preflight;
            wiz.deployRes.preflight_error = null;
            wiz.statusMsg = "";
          } catch (e) {
            wiz.deployRes.preflight = null;
            wiz.deployRes.preflight_error = e.message;
            wiz.statusMsg = "";
          }
          renderWizard();
        });
      }

      const rollbackBtn = $("wiz-rollback");
      if (rollbackBtn && wiz.deployRes?.proxy?.port) {
        rollbackBtn.addEventListener("click", async () => {
          const p = wiz.deployRes.proxy.port;
          wiz.deployRes = null;
          wiz.step = 2;
          await runUninstall(p, false);
        });
      }
    };

    const runInspect = async () => {
      wiz.scanning = true;
      wiz.inspectErr = "";
      renderWizard();
      try {
        const res = await api("/api/v1/proxy/ssh-inspect", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ ssh: sshProxy }),
        });
        wiz.inspect = res;
        if (!wiz.port && res.suggested_ports && res.suggested_ports.length > 0) {
          wiz.port = String(res.suggested_ports[0]);
        }
        if (wiz.step < 2) wiz.step = 2;
      } catch (e) {
        wiz.inspectErr = e.message || "SSH inspection failed";
      } finally {
        wiz.scanning = false;
        renderWizard();
      }
    };

    const runDeploy = async () => {
      wiz.deploying = true;
      wiz.deployErr = "";
      wiz.deployRes = null;
      wiz.statusMsg = `Deploying ${wiz.targetProto.toUpperCase()} proxy on ${sshProxy.host}...`;
      wiz.statusKind = "pending";
      renderWizard();
      try {
        const portNum = Math.max(0, Math.round(Number(wiz.port || 0) || 0));
        const res = await api("/api/v1/proxy/ssh-deploy", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            ssh: sshProxy,
            target_protocol: wiz.targetProto,
            proxy_port: portNum > 0 ? portNum : null,
            proxy_username: wiz.user || null,
            proxy_password: wiz.pass || null,
            force_create_new: !!wiz.forceNew,
          }),
        });
        if (res.proxy?.protocol !== wiz.targetProto) {
          throw new Error("Unexpected proxy protocol. Check the deployed service before applying.");
        }
        wiz.deployRes = res;
        wiz.step = 3;
        wiz.statusMsg = "";
        wiz.forceNew = false;
        wiz.port = "";
        wiz.user = "";
        wiz.pass = "";
        // Refresh installed list quietly
        try {
          wiz.inspect = await api("/api/v1/proxy/ssh-inspect", {
            method: "POST",
            headers: { "Content-Type": "application/json" },
            body: JSON.stringify({ ssh: sshProxy }),
          });
        } catch (_) {}
      } catch (e) {
        wiz.deployErr = e.message || "Remote deployment failed";
        wiz.statusMsg = "";
      } finally {
        wiz.deploying = false;
        renderWizard();
      }
    };

    const runUninstall = async (port, removeBinaries) => {
      wiz.uninstalling = true;
      wiz.statusMsg = port
        ? `Uninstalling remote proxy on port ${port}...`
        : "Uninstalling all KuroMask proxies and cleaning remote files...";
      wiz.statusKind = "pending";
      renderWizard();
      try {
        const res = await api("/api/v1/proxy/ssh-uninstall", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            ssh: sshProxy,
            port: port || null,
            remove_binaries: !!removeBinaries,
          }),
        });
        const removed = (res.removed_ports || []).join(", ");
        wiz.statusMsg = `✓ Uninstalled${removed ? " port(s): " + removed : ""}${res.removed_binaries ? " + removed remote binaries" : ""}.`;
        wiz.statusKind = "ok";
        toast("Remote proxy uninstalled", false);
        wiz.inspect = await api("/api/v1/proxy/ssh-inspect", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ ssh: sshProxy }),
        });
      } catch (e) {
        wiz.statusMsg = `✕ Uninstall failed: ${e.message}`;
        wiz.statusKind = "err";
        toast(e.message, true);
      } finally {
        wiz.uninstalling = false;
        renderWizard();
      }
    };

    runInspect();
  }

  function openBatchDeleteModal() {
    const ids = Array.from(state.selectedIds);
    if (!ids.length) return;
    const names = ids.map((id) => {
      const found = state.profiles.find((it) => it.profile.profile_id === id);
      return found ? `${found.profile.name} (${id})` : id;
    });
    const listHtml = names
      .map((n) => `<div class="info-box-mono" style="margin-top:4px;">• ${esc(n)}</div>`)
      .join("");
    const body = `
      <div class="issue-card" style="border-color:rgba(255,180,171,0.55);background:rgba(147,0,10,0.18);">
        <div class="issue-head text-danger">${esc(t("batch_delete_title"))} (${ids.length})</div>
        <div style="font-size:12.5px;color:var(--on-surface);line-height:1.5;">${esc(t("batch_delete_desc"))}</div>
      </div>
      <div class="info-box" style="max-height:220px;overflow-y:auto;">${listHtml}</div>
    `;
    const footer = `
      <div></div>
      <div class="modal-footer-right">
        <button type="button" class="btn btn-secondary" id="m-cancel">${esc(t("btn_cancel"))}</button>
        <button type="button" class="btn btn-danger" id="m-confirm-batch-del">${esc(t("batch_delete"))} (${ids.length})</button>
      </div>
    `;
    openModal(`${t("batch_delete_title")} (${ids.length})`, "modal-sm", body, footer);
    $("m-cancel").addEventListener("click", closeModal);
    $("m-confirm-batch-del").addEventListener("click", async () => {
      const btn = $("m-confirm-batch-del");
      btn.disabled = true;
      try {
        const res = await api("/api/v1/profiles/batch-delete", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ profile_ids: ids }),
        });
        const delIds = new Set(res.deleted || []);
        delIds.forEach((id) => state.selectedIds.delete(id));
        if (state.selectedId && delIds.has(state.selectedId)) {
          state.selectedId = null;
          state.inspectorOpen = false;
        }
        const failCnt = (res.failed || []).length;
        toast(
          failCnt > 0
            ? `Deleted ${delIds.size} profiles (${failCnt} failed)`
            : `Deleted ${delIds.size} profiles`,
          failCnt > 0
        );
        closeModal();
        await refreshData(true);
      } catch (e) {
        toast(e.message, true);
        btn.disabled = false;
      }
    });
  }

  function openBatchProxyModal(initialProxy) {
    const ids = Array.from(state.selectedIds);
    if (ids.length === 0) return;
    const init = initialProxy || {};
    const initProto = init.protocol || "socks5";
    const body = `
      <div class="info-box">
        <div class="info-box-line">Applying proxy configuration to <strong>${ids.length}</strong> selected profile(s).</div>
        <div class="info-box-line">${esc(t("ssh_key_hint"))}</div>
      </div>
      <div class="form-grid">
        <div class="form-field">
          <label class="form-label">Proxy Protocol</label>
          <select class="form-select" id="bp-proto">
            <option value="socks5" ${initProto === "socks5" ? "selected" : ""}>socks5</option>
            <option value="http" ${initProto === "http" ? "selected" : ""}>http</option>
            <option value="https" ${initProto === "https" ? "selected" : ""}>https</option>
            <option value="ssh" ${initProto === "ssh" ? "selected" : ""}>ssh (SSH Tunnel)</option>
            <option value="direct" ${initProto === "direct" ? "selected" : ""}>direct (No Proxy)</option>
          </select>
        </div>
        <div class="form-field">
          <label class="form-label">Host &amp; Port</label>
          <div class="form-row-inline">
            <input class="form-input" id="bp-host" value="${esc(init.host || "")}" placeholder="proxy.example.com" />
            <input class="form-input" id="bp-port" value="${esc(init.port || "")}" placeholder="10808" style="width:82px;" />
            <button type="button" class="btn btn-secondary" id="bp-btn-test-proxy" style="flex-shrink:0;">${esc(t("btn_test_proxy"))}</button>
          </div>
        </div>
        <div class="form-field">
          <label class="form-label">Username</label>
          <input class="form-input" id="bp-user" value="${esc(init.username || "")}" placeholder="root / user" />
        </div>
        <div class="form-field">
          <label class="form-label">Password / Key Passphrase</label>
          <input type="password" class="form-input" id="bp-pass" value="${esc(init.password || "")}" />
        </div>
        <div class="form-field full ${init.protocol === "https" ? "" : "hidden"}" id="bp-pin-wrap">
          <label class="form-label" for="bp-pin">${esc(t("tls_pin"))}</label>
          <input class="form-input" id="bp-pin" autocomplete="off" spellcheck="false" value="${esc(init.tls_cert_sha256 || "")}" />
        </div>
        <div class="form-field full hidden" id="bp-ssh-key-wrap">
          <label class="form-label">${esc(t("ssh_key_label"))}</label>
          <div class="form-row-inline">
            <input class="form-input" id="bp-ssh-key" value="${esc(init.ssh_private_key_path || "")}" placeholder="~/.ssh/id_ed25519" />
            <button type="button" class="btn btn-secondary" id="bp-pick-key">${esc(t("btn_browse"))}</button>
          </div>
          <div class="ssh-deploy-bar">
            <div class="form-row-inline" style="justify-content:space-between;flex-wrap:wrap;">
              <div style="flex:1;min-width:220px;">
                <div class="ssh-deploy-bar-head">${esc(t("ssh_deploy_title"))}</div>
                <div class="ssh-deploy-bar-desc">${esc(t("ssh_deploy_desc"))}</div>
              </div>
              <div class="form-row-inline" style="gap:6px;flex-shrink:0;">
                <button type="button" class="btn btn-secondary" id="bp-btn-ssh-detect">${esc(t("btn_ssh_detect"))}</button>
                <button type="button" class="btn btn-primary" id="bp-btn-ssh-deploy">${esc(t("btn_ssh_deploy"))}</button>
              </div>
            </div>
            <div id="bp-ssh-detected" class="hidden"></div>
          </div>
        </div>
        <div class="form-field full hidden" id="bp-proxy-test-res-wrap">
          <div class="proxy-test-result" id="bp-proxy-test-res"></div>
        </div>
      </div>
      <div class="form-row-inline" style="flex-wrap:wrap;gap:16px;">
        <label class="check-row"><input type="checkbox" id="bp-rdns" checked /> Remote DNS over Proxy</label>
        <label class="check-row"><input type="checkbox" id="bp-bridge" checked /> Zero-MITM Local Auth Bridge</label>
      </div>
    `;
    const footer = `
      <div></div>
      <div class="modal-footer-right">
        <button type="button" class="btn btn-secondary" id="m-cancel">${esc(t("btn_cancel"))}</button>
        <button type="button" class="btn btn-primary" id="bp-submit">${esc(t("btn_apply_batch"))}</button>
      </div>
    `;
    openModal(`${t("modal_batch_proxy_title")} (${ids.length})`, "modal-md", body, footer);

    const syncSshVis = () => {
      const isSsh = $("bp-proto").value === "ssh";
      $("bp-pin-wrap").classList.toggle("hidden", $("bp-proto").value !== "https");
      $("bp-ssh-key-wrap").classList.toggle("hidden", !isSsh);
      if (isSsh && !$("bp-port").value.trim()) {
        $("bp-port").value = "22";
      }
      if (isSsh) {
        $("bp-port").placeholder = "22";
        $("bp-bridge").checked = true;
        $("bp-rdns").checked = true;
      } else {
        $("bp-port").placeholder = "10808";
      }
    };
    $("bp-proto").addEventListener("change", syncSshVis);
    syncSshVis();

    $("bp-pick-key").addEventListener("click", async () => {
      try {
        const r = await api("/api/v1/dialog/pick-ssh-key", { method: "POST" });
        if (!r.cancelled && r.path) $("bp-ssh-key").value = r.path;
      } catch (e) {
        toast(e.message, true);
      }
    });

    const readBatchProxy = () => {
      const proto = $("bp-proto").value;
      const portNum = Math.max(0, Math.round(Number($("bp-port").value || (proto === "ssh" ? 22 : 0)) || 0));
      return {
        enabled: proto !== "direct",
        protocol: proto,
        host: $("bp-host").value.trim(),
        port: portNum,
        username: $("bp-user").value.trim(),
        password: $("bp-pass").value,
        tls_cert_sha256: proto === "https" ? $("bp-pin").value.trim() : "",
        ssh_private_key_path: proto === "ssh" ? $("bp-ssh-key").value.trim() : "",
        remote_dns: $("bp-rdns").checked,
        local_bridge_enabled: proto === "ssh" || (proto === "https" && $("bp-pin").value.trim()) ? true : $("bp-bridge").checked,
        tls_mitm_forbidden: true,
      };
    };

    $("bp-btn-test-proxy").addEventListener("click", () => {
      runProxyFormTest(readBatchProxy(), $("bp-btn-test-proxy"), $("bp-proxy-test-res-wrap"), $("bp-proxy-test-res"));
    });

    $("bp-btn-ssh-detect").addEventListener("click", () => {
      runQuickSshDetect(readBatchProxy(), $("bp-btn-ssh-detect"), $("bp-ssh-detected"), (reused) => {
        openBatchProxyModal(reused);
        toast(`Reused ${reused.protocol.toUpperCase()} :${reused.port} into Batch Proxy form`, false);
      });
    });

    $("bp-btn-ssh-deploy").addEventListener("click", () => {
      const draft = readBatchProxy();
      openSshProxyWizard(
        draft,
        () => openBatchProxyModal(draft),
        (deployed) => {
          openBatchProxyModal(deployed);
          toast(`Proxy ${deployed.protocol.toUpperCase()} :${deployed.port} filled into Batch Proxy form`, false);
        }
      );
    });

    $("m-cancel").addEventListener("click", closeModal);
    $("bp-submit").addEventListener("click", async () => {
      const proxy = readBatchProxy();
      try {
        const res = await api("/api/v1/profiles/batch-proxy", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ profile_ids: ids, proxy }),
        });
        toast(`Updated proxy on ${res.updated} profile(s)`, false);
        closeModal();
        await refreshData(true);
      } catch (e) {
        toast(e.message, true);
      }
    });
  }

  async function exportZip(item) {
    if (!item) return;
    try {
      const res = await api(`/api/v1/dialog/export-zip/${encodeURIComponent(item.profile.profile_id)}`, { method: "POST" });
      if (res.cancelled) return;
      toast(`Exported ZIP: ${res.path}`, false);
    } catch (e) {
      if (e.status === 501) {
        window.location.href = `/api/v1/profiles/${encodeURIComponent(item.profile.profile_id)}/export`;
      } else {
        toast(e.message, true);
      }
    }
  }

  /* ==================== MODAL FRAMEWORK (Native Top-Layer <dialog>) ==================== */
  function openModal(title, sizeClass, bodyHtml, footerHtml) {
    const dlg = $("modal-dialog");
    dlg.className = "modal-dialog" + (sizeClass ? " " + sizeClass : "");
    $("modal-title").textContent = title;
    $("modal-body").innerHTML = bodyHtml;
    $("modal-footer").innerHTML = footerHtml;
    if (!dlg.open) dlg.showModal();
  }

  function closeModal() {
    const dlg = $("modal-dialog");
    if (dlg.open) {
      dlg.close();
    } else {
      state.editor = null;
      state.activeModal = null;
    }
  }

  function openAuditModal(title, report) {
    const issues = report.issues || [];
    const banner = report.blocked
      ? `<div class="issue-card" style="border-color:var(--error);background:#2D1519;"><div class="issue-head text-danger">${esc(t("val_blocked"))}</div></div>`
      : `<div class="issue-card" style="border-color:var(--success);background:#072E23;"><div class="issue-head text-success">${esc(t("val_passed"))}</div></div>`;

    const listHtml =
      issues.length === 0
        ? `<div class="text-muted" style="padding:8px 2px;">${esc(t("val_clean"))}</div>`
        : issues
            .map((iss) => {
              const sev = String(iss.severity || "INFO").toUpperCase();
              const cls = sev === "BLOCK" ? "pill-error" : sev === "WARN" ? "pill-warning" : "pill-info";
              return `
                <div class="issue-card">
                  <div class="issue-head">
                    <span class="pill pill-sm ${cls}">${esc(sev)}</span>
                    <span class="meta-mono">${esc(iss.rule_id || "")}</span>
                    ${iss.field ? `<span class="text-muted" style="font-weight:400;">(${esc(iss.field)})</span>` : ""}
                  </div>
                  <div style="font-size:12.5px;color:var(--on-surface);">${esc(iss.message || "")}</div>
                </div>
              `;
            })
            .join("");

    openModal(
      title,
      "modal-md",
      banner + listHtml,
      `<div></div><div class="modal-footer-right"><button type="button" class="btn btn-primary" id="m-ok">${esc(t("btn_close"))}</button></div>`
    );
    $("m-ok").addEventListener("click", closeModal);
  }

  function openDeleteModal(item) {
    if (!item) return;
    openModal(
      t("modal_delete_title"),
      "modal-sm",
      `<div style="font-size:13px;line-height:1.6;"><strong>${esc(item.profile.name)}</strong><br/>${esc(t("modal_delete_msg"))}</div>`,
      `<div></div>
       <div class="modal-footer-right">
         <button type="button" class="btn btn-secondary" id="m-cancel">${esc(t("btn_cancel"))}</button>
         <button type="button" class="btn btn-danger" id="m-confirm-del">${esc(t("btn_delete"))}</button>
       </div>`
    );
    $("m-cancel").addEventListener("click", closeModal);
    $("m-confirm-del").addEventListener("click", async () => {
      try {
        await api(`/api/v1/profiles/${encodeURIComponent(item.profile.profile_id)}?force=true`, { method: "DELETE" });
        toast(`Deleted: ${item.profile.name}`, false);
        if (state.selectedId === item.profile.profile_id) state.selectedId = null;
        closeModal();
        await refreshData(true);
      } catch (e) {
        toast(e.message, true);
      }
    });
  }

  function renderUpdateBadge() {
    const el = $("badge-update-avail");
    if (!el) return;
    const u = state.updateInfo;
    if (u && u.has_update && u.latest_version) {
      el.textContent = `↑ ${t("badge_update_prefix")} v${u.latest_version}`;
      el.title = `${t("about_update_found")}: v${u.latest_version} — ${u.release_url}`;
      el.classList.remove("hidden");
    } else {
      el.classList.add("hidden");
    }
  }

  let updatePromptedVersion = "";
  async function checkForAppUpdate(force) {
    try {
      const info = await api(`/api/v1/update/check${force ? "?refresh=true" : ""}`);
      state.updateInfo = info;
      renderUpdateBadge();
      if (!force && info.has_update && info.latest_version && updatePromptedVersion !== info.latest_version) {
        updatePromptedVersion = info.latest_version;
        toast(`${t("upd_toast_avail")} (v${info.latest_version})`, false);
      }
      return info;
    } catch (_) {
      return null;
    }
  }

  function openHotUpdateModal() {
    const u = state.updateInfo;
    if (!u || !u.has_update) {
      openAboutModal();
      return;
    }
    const isDesktopHot = !!u.hot_update_supported && !!(u.download_url || "").trim();
    const sizeMb = u.asset_size ? `${(u.asset_size / (1024 * 1024)).toFixed(1)} MB` : "—";
    const notes = (u.release_notes || "").trim() || `KuroMask v${u.latest_version}`;

    const body = `
      <div class="issue-card" style="border-color:rgba(105,96,252,0.5);background:rgba(105,96,252,0.12);">
        <div class="issue-head text-primary">↑ ${esc(t("about_update_found"))}: v${esc(u.latest_version)} ${u.published_at ? `(${esc(u.published_at)})` : ""}</div>
        <div style="font-size:12px;color:var(--on-surface);margin-top:4px;">
          Current: <strong>v${esc(u.current_version)}</strong> → Latest: <strong>v${esc(u.latest_version)}</strong>
          ${u.asset_name ? ` · <span class="meta-mono">${esc(u.asset_name)} (${esc(sizeMb)})</span>` : ""}
        </div>
      </div>

      <div class="info-box">
        <div class="info-box-title">${esc(t("upd_notes_title"))}</div>
        <pre style="margin:0;white-space:pre-wrap;font-family:var(--font-sans);font-size:12px;color:var(--on-surface-variant);max-height:180px;overflow:auto;">${esc(notes)}</pre>
        ${u.sha256 ? `<div class="info-box-mono selectable" style="margin-top:6px;">SHA-256: ${esc(u.sha256)}</div>` : ""}
      </div>

      <div id="upd-progress-card" class="dl-progress-card hidden">
        <div class="dl-progress-head">
          <span id="upd-progress-title" class="dl-progress-title">${esc(t("upd_stage_downloading"))}</span>
          <span id="upd-progress-pct" class="dl-progress-pct">0%</span>
        </div>
        <div class="dl-progress-track">
          <div id="upd-progress-fill" class="dl-progress-fill"></div>
        </div>
        <div class="dl-progress-meta">
          <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
            <span id="upd-progress-bytes">0 MB</span>
            <span id="upd-progress-source" class="dl-progress-source hidden"></span>
          </div>
          <div id="upd-progress-speed"></div>
        </div>
      </div>
    `;

    const footer = `
      <button type="button" class="btn btn-secondary" id="upd-open-web">${esc(t("about_update_go"))}</button>
      <div class="modal-footer-right">
        <button type="button" class="btn btn-secondary" id="m-cancel">${esc(t("btn_close"))}</button>
        ${
          isDesktopHot
            ? `<button type="button" class="btn btn-primary" id="upd-install-now">${esc(t("upd_hot_btn"))}</button>`
            : ""
        }
      </div>
    `;

    openModal(`${t("upd_modal_title")} — v${u.latest_version}`, "modal-md", body, footer);
    $("m-cancel").addEventListener("click", closeModal);
    $("upd-open-web").addEventListener("click", () => {
      openExternalUrl(u.release_url || "https://github.com/tim-today/KuroMask/releases");
    });

    const installBtn = $("upd-install-now");
    if (installBtn) {
      installBtn.addEventListener("click", async () => {
        installBtn.disabled = true;
        installBtn.textContent = t("upd_updating");
        const card = $("upd-progress-card");
        card.classList.remove("hidden");

        let pollTimer = null;
        const fmtB = (n) => (!n || n <= 0 ? "0 MB" : `${(n / (1024 * 1024)).toFixed(1)} MB`);
        const pollOnce = async () => {
          try {
            const p = await api("/api/v1/update/progress");
            const pct = Math.max(0, Math.min(100, Number(p.percent || 0)));
            $("upd-progress-pct").textContent = `${pct.toFixed(0)}%`;
            $("upd-progress-fill").style.width = `${pct}%`;
            const stageMap = {
              downloading: t("upd_stage_downloading"),
              verifying: t("upd_stage_verifying"),
              extracting: t("upd_stage_extracting"),
              restarting: t("upd_stage_restarting"),
              error: p.error || "Update failed",
            };
            $("upd-progress-title").textContent = stageMap[p.stage] || t("upd_stage_preparing");
            $("upd-progress-bytes").textContent = p.total_bytes
              ? `${fmtB(p.downloaded_bytes)} / ${fmtB(p.total_bytes)}`
              : fmtB(p.downloaded_bytes);
            if (p.source) {
              $("upd-progress-source").textContent = p.source;
              $("upd-progress-source").classList.remove("hidden");
            }
            if (p.speed_bps > 0 && p.stage === "downloading") {
              const spd = `${(p.speed_bps / (1024 * 1024)).toFixed(2)} MB/s`;
              $("upd-progress-speed").textContent = p.eta_sec > 0 ? `${spd} · ETA ${p.eta_sec}s` : spd;
            } else {
              $("upd-progress-speed").textContent = "";
            }
          } catch (_) {}
        };
        pollTimer = setInterval(pollOnce, 300);

        try {
          await api("/api/v1/update/install", { method: "POST" });
          clearInterval(pollTimer);
          $("upd-progress-pct").textContent = "100%";
          $("upd-progress-fill").style.width = "100%";
          $("upd-progress-title").textContent = t("upd_stage_reloading");
          toast(t("upd_toast_restarting"), false);
          setTimeout(() => {
            window.location.reload();
          }, 2600);
        } catch (e) {
          clearInterval(pollTimer);
          installBtn.disabled = false;
          installBtn.textContent = t("upd_retry");
          toast(e.message, true);
        }
      });
    }
  }

  async function openAboutModal() {
    const h = state.health || {};
    const curVer = h.version || state.updateInfo?.current_version || "";
    const repoUrl = "https://github.com/tim-today/KuroMask";
    const releasesUrl = "https://github.com/tim-today/KuroMask/releases";
    const issuesUrl = "https://github.com/tim-today/KuroMask/issues";

    const buildUpdateBox = (u) => {
      if (!u) {
        return `<div class="info-box"><div class="info-box-line">Checking GitHub Releases...</div></div>`;
      }
      if (u.has_update) {
        return `
          <div class="issue-card" style="border-color:rgba(52,211,153,0.6);background:rgba(16,185,129,0.12);">
            <div class="issue-head text-success">↑ ${esc(t("about_update_found"))}: v${esc(u.latest_version)} ${u.published_at ? `(${esc(u.published_at)})` : ""}</div>
            <div style="display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;margin-top:4px;">
              <span style="font-size:12px;color:var(--on-surface);">Current: v${esc(u.current_version)} → Latest: v${esc(u.latest_version)}</span>
              <div style="display:flex;gap:8px;flex-wrap:wrap;">
                ${
                  u.hot_update_supported && u.download_url
                    ? `<button type="button" class="btn btn-sm btn-primary" id="about-hot-update">${esc(t("upd_hot_btn"))}</button>`
                    : ""
                }
                <button type="button" class="btn btn-sm btn-secondary" id="about-go-release">${esc(t("about_update_go"))}</button>
              </div>
            </div>
          </div>
        `;
      }
      if (u.checked) {
        return `
          <div class="issue-card" style="border-color:rgba(56,189,248,0.4);background:rgba(56,189,248,0.08);">
            <div class="issue-head text-info">✓ ${esc(t("about_up_to_date"))} (v${esc(u.current_version)})</div>
          </div>
        `;
      }
      return `
        <div class="info-box">
          <div class="info-box-line text-muted">${esc(t("about_check_failed"))}</div>
        </div>
      `;
    };

    const body = `
      <div class="about-hero">
        <img src="/assets/app_icon.png" alt="KuroMask" />
        <div style="min-width:0;flex:1;">
          <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap;">
            <strong style="font-size:18px;">KuroMask Studio</strong>
            <span class="pill pill-sm pill-info">v${esc(curVer)}</span>
            <span class="pill pill-sm pill-neutral">Non-Commercial</span>
          </div>
          <div style="font-size:12px;color:var(--on-surface-variant);margin-top:4px;">
            ${esc(h.os || "")} / ${esc(h.arch || "")} · Local-First Multi-Fingerprint Browser Studio
          </div>
        </div>
      </div>

      <div class="info-box">
        <p class="about-desc">${esc(t("about_intro"))}</p>
      </div>

      <div id="about-update-slot">${buildUpdateBox(state.updateInfo)}</div>

      <div class="info-box">
        <div class="info-box-title">${esc(t("about_links_title"))}</div>
        <div class="info-box-mono selectable">${esc(repoUrl)}</div>
        <div class="link-row" style="margin-top:6px;">
          <a class="ext-link" data-ext-url="${esc(repoUrl)}">GitHub Repository ↗</a>
          <a class="ext-link" data-ext-url="${esc(releasesUrl)}">GitHub Releases ↗</a>
          <a class="ext-link" data-ext-url="${esc(issuesUrl)}">Feedback &amp; Issues ↗</a>
        </div>
      </div>
    `;
    const footer = `
      <button type="button" class="btn btn-secondary" id="about-check-btn">${esc(t("about_btn_check_update"))}</button>
      <div class="modal-footer-right">
        <button type="button" class="btn btn-primary" id="m-cancel">${esc(t("btn_close"))}</button>
      </div>
    `;
    openModal(t("modal_about_title"), "modal-md", body, footer);

    const bindReleaseBtn = () => {
      const hotBtn = $("about-hot-update");
      if (hotBtn) {
        hotBtn.addEventListener("click", () => {
          closeModal();
          openHotUpdateModal();
        });
      }
      const goBtn = $("about-go-release");
      if (goBtn) {
        goBtn.addEventListener("click", () => {
          openExternalUrl(state.updateInfo?.release_url || releasesUrl);
        });
      }
    };
    bindReleaseBtn();

    $("modal-body").querySelectorAll("[data-ext-url]").forEach((a) => {
      a.addEventListener("click", (e) => {
        e.preventDefault();
        openExternalUrl(a.getAttribute("data-ext-url"));
      });
    });

    $("about-check-btn").addEventListener("click", async () => {
      const btn = $("about-check-btn");
      btn.disabled = true;
      const slot = $("about-update-slot");
      if (slot) slot.innerHTML = buildUpdateBox(null);
      const info = await checkForAppUpdate(true);
      if (slot) slot.innerHTML = buildUpdateBox(info);
      bindReleaseBtn();
      btn.disabled = false;
    });

    $("m-cancel").addEventListener("click", closeModal);

    if (!state.updateInfo || !state.updateInfo.checked) {
      const info = await checkForAppUpdate(false);
      const slot = $("about-update-slot");
      if (slot && $("about-check-btn")) {
        slot.innerHTML = buildUpdateBox(info);
        bindReleaseBtn();
      }
    }
  }

  async function openSettingsModal() {
    let cfg;
    try {
      cfg = await api("/api/v1/settings");
    } catch (e) {
      toast(e.message, true);
      return;
    }
    const isAndroid = cfg.os === "android" || typeof window.KuroMaskAndroid !== "undefined";
    if (isAndroid) {
      const aBody = `
        <div class="info-box">
          <div class="info-box-line"><strong>Data Dir:</strong> <span class="selectable">${esc(cfg.data_dir)}</span></div>
          <div class="info-box-line"><strong>L1 Loopback API:</strong> <span class="selectable">http://${esc(cfg.listen_addr)}</span></div>
          <div class="info-box-line"><strong>Host OS:</strong> Android / ${esc(cfg.arch)}</div>
        </div>
        <div class="issue-card" style="border-color:rgba(52,211,153,0.5);background:rgba(16,185,129,0.12);">
          <div class="issue-head text-success">✓ Android Built-in Isolated Engine Active</div>
          <div style="font-size:12px;color:var(--on-surface);line-height:1.55;">
            Android edition uses the built-in isolated WebView container paired with KuroMask's Rust Zero-MITM Local Proxy Bridge (HTTP / HTTPS / SOCKS5 / SSH). No desktop Chromium kernel download is required — create a profile and tap Launch directly.
          </div>
        </div>
        <div style="display:grid;grid-template-columns:1fr 1fr;gap:8px;">
          <button type="button" class="btn btn-secondary" id="mob-set-import">${esc(t("btn_import_zip"))}</button>
          <button type="button" class="btn btn-danger" id="mob-set-stop-all">${esc(t("btn_stop_all"))}</button>
        </div>
      `;
      const aFooter = `
        <button type="button" class="btn btn-surface" id="mob-set-about">${esc(t("btn_about") || "About")}</button>
        <div class="modal-footer-right">
          <button type="button" class="btn btn-primary" id="m-cancel">${esc(t("btn_close") || "Close")}</button>
        </div>
      `;
      openModal(t("modal_settings_title"), "modal-md", aBody, aFooter);
      $("m-cancel").addEventListener("click", closeModal);
      $("mob-set-import").addEventListener("click", () => { closeModal(); importZip(); });
      $("mob-set-stop-all").addEventListener("click", () => { closeModal(); stopAllProfiles(); });
      $("mob-set-about").addEventListener("click", () => { closeModal(); openAboutModal(); });
      return;
    }
    const body = `
      <div class="info-box">
        <div class="info-box-line"><strong>Data Dir:</strong> <span class="selectable">${esc(cfg.data_dir)}</span></div>
        <div class="info-box-line"><strong>L1 Loopback API:</strong> <span class="selectable">http://${esc(cfg.listen_addr)}</span></div>
        <div class="info-box-line"><strong>Host OS:</strong> ${esc(cfg.os)} / ${esc(cfg.arch)}</div>
      </div>

      ${
        cfg.chromium_is_fp_chromium
          ? `<div class="issue-card" style="border-color:rgba(52,211,153,0.5);background:rgba(16,185,129,0.12);">
               <div class="issue-head text-success">✓ C++ Fingerprint Kernel Active (v${esc(cfg.active_kernel_version || cfg.recommended_fp_chromium_version || "")} · ${Number(cfg.installed_fp_kernels_count || 0)} installed)</div>
               <div style="font-size:12px;color:var(--on-surface);line-height:1.5;">${esc(t("fp_cpp_active_desc"))}</div>
             </div>`
          : cfg.chromium_is_branded_chrome
          ? `<div class="issue-card" style="border-color:rgba(56,189,248,0.45);background:rgba(56,189,248,0.10);">
               <div class="issue-head text-info">ℹ Official Google Chrome Mode (No Fingerprint Diff · Cookie/Storage/IP Only)</div>
               <div style="font-size:12px;color:var(--on-surface);line-height:1.5;">${esc(t("branded_chrome_warn"))}</div>
             </div>`
          : ""
      }

      <div class="form-field">
        <label class="form-label">Browser Engine Executable Path</label>
        <div class="form-row-inline">
          <input type="text" class="form-input" id="set-chromium" value="${esc(cfg.chromium_path || "")}" placeholder="${esc(cfg.detected_chromium || "/Applications/Chromium.app/Contents/MacOS/Chromium")}" />
          <button type="button" class="btn btn-secondary" id="set-browse">${esc(t("btn_browse"))}</button>
          <button type="button" class="btn btn-surface" id="set-detect">${esc(t("btn_auto_detect"))}</button>
        </div>

        <div class="kernel-lib-box">
          <div class="kernel-lib-head">
            <span>${esc(t("kernel_lib_title"))}</span>
            <span class="pill pill-sm pill-info" id="kernel-installed-badge">${Number(cfg.installed_fp_kernels_count || 0)} ${esc(t("kernel_status_installed"))}</span>
          </div>
          <div style="font-size:11.5px;color:var(--on-surface-variant);line-height:1.45;">${esc(t("kernel_lib_desc"))}</div>

          <div class="kernel-tabs" role="tablist">
            <button type="button" class="kernel-tab active" data-k-tab="local">${esc(t("kernel_tab_local"))}</button>
            <button type="button" class="kernel-tab" data-k-tab="remote">${esc(t("kernel_tab_remote"))}</button>
            <button type="button" class="kernel-tab" data-k-tab="custom">${esc(t("kernel_tab_custom"))}</button>
          </div>

          <div id="kernel-pane-local" class="kernel-lib-list"></div>

          <div id="kernel-pane-remote" class="kernel-lib-list hidden">
            <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
              <span style="font-size:11.5px;color:var(--on-surface-variant);">
                ${
                  cfg.os === "macos" && cfg.arch === "amd64"
                    ? esc(t("kernel_lib_intel_note"))
                    : "GitHub Releases · China Mirror Auto-Fallback"
                }
              </span>
              <button type="button" class="btn btn-xs btn-secondary" id="k-remote-refresh">${esc(t("kernel_remote_refresh"))}</button>
            </div>
            <div id="kernel-remote-list" class="kernel-lib-list"></div>
          </div>

          <div id="kernel-pane-custom" class="kernel-custom-bar hidden" style="margin-top:0;padding-top:0;border-top:none;">
            <div style="font-size:11.5px;color:var(--on-surface-variant);">${esc(t("kernel_custom_title"))}</div>
            <div class="kernel-custom-inputs">
              <input type="text" class="form-input" id="k-custom-ver" placeholder="e.g. 148.0.7778.215" style="width:155px;flex:none;" />
              <input type="text" class="form-input" id="k-custom-path" placeholder="/path/to/Chromium" style="flex:1;min-width:140px;" />
              <button type="button" class="btn btn-sm btn-secondary" id="k-custom-browse">${esc(t("btn_browse"))}</button>
              <button type="button" class="btn btn-sm btn-primary" id="k-custom-add">${esc(t("kernel_custom_add"))}</button>
            </div>
          </div>

          <div id="dl-progress-card" class="dl-progress-card hidden">
            <div class="dl-progress-head">
              <span id="dl-progress-title" class="dl-progress-title"></span>
              <span id="dl-progress-pct" class="dl-progress-pct">0%</span>
            </div>
            <div class="dl-progress-track">
              <div id="dl-progress-fill" class="dl-progress-fill"></div>
            </div>
            <div class="dl-progress-meta">
              <div style="display:flex;align-items:center;gap:6px;flex-wrap:wrap;">
                <span id="dl-progress-bytes">0 MB</span>
                <span id="dl-progress-source" class="dl-progress-source hidden"></span>
              </div>
              <div id="dl-progress-speed"></div>
            </div>
          </div>
        </div>

        ${
          cfg.system_branded_chrome
            ? `<div style="margin-top:8px;">
                 <button type="button" class="btn btn-secondary" id="set-use-native-chrome" style="width:100%;height:auto;min-height:36px;padding:8px 12px;white-space:normal;line-height:1.35;">${esc(t("btn_use_native_chrome"))}</button>
               </div>`
            : ""
        }
      </div>

      <div class="info-box">
        <div class="info-box-title">${esc(t("chromium_guide_title"))}</div>
        <div class="info-box-line">${esc(t("chromium_guide_desc"))}</div>
        <div class="info-box-mono">macOS: brew install --cask chromium  (.app/Contents/MacOS/Chromium)</div>
        <div class="info-box-mono">Windows: winget install Hibbiki.Chromium  (select chrome.exe)</div>
        <div class="link-row">
          <a class="ext-link" data-ext-url="https://github.com/adryfish/fingerprint-chromium">fingerprint-chromium (macOS ARM64 / Win / Linux) ↗</a>
          <a class="ext-link" data-ext-url="https://github.com/pocchian/fingerprint-chromium-macos-x86_64">fingerprint-chromium (macOS Intel x64) ↗</a>
          <a class="ext-link" data-ext-url="https://github.com/ungoogled-software/ungoogled-chromium">Ungoogled Chromium ↗</a>
        </div>
      </div>
    `;
    const footer = `
      <div></div>
      <div class="modal-footer-right">
        <button type="button" class="btn btn-secondary" id="m-cancel">${esc(t("btn_cancel"))}</button>
        <button type="button" class="btn btn-primary" id="m-save-set">${esc(t("btn_save"))}</button>
      </div>
    `;
    openModal(t("modal_settings_title"), "modal-md", body, footer);

    $("modal-body").querySelectorAll("[data-ext-url]").forEach((a) => {
      a.addEventListener("click", (e) => {
        e.preventDefault();
        openExternalUrl(a.getAttribute("data-ext-url"));
      });
    });

    $("set-browse").addEventListener("click", async () => {
      try {
        const r = await api("/api/v1/dialog/pick-chromium", { method: "POST" });
        if (!r.cancelled && r.path) $("set-chromium").value = r.path;
      } catch (e) {
        toast(e.message, true);
      }
    });

    $("set-detect").addEventListener("click", async () => {
      try {
        const r = await api("/api/v1/chromium/detect", { method: "POST" });
        if (r.path) {
          $("set-chromium").value = r.path;
          toast(`Detected: ${r.path}`, false);
        }
      } catch (e) {
        toast("No Chromium binary auto-detected; click One-Click Install or browse.", true);
      }
    });

    const fmtBytes = (n) => {
      if (!n || n <= 0) return "0 MB";
      if (n >= 1024 * 1024 * 1024) return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
      if (n >= 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
      if (n >= 1024) return `${(n / 1024).toFixed(0)} KB`;
      return `${n} B`;
    };
    const fmtSpeed = (bps) => {
      if (!bps || bps <= 0) return "";
      if (bps >= 1024 * 1024) return `${(bps / (1024 * 1024)).toFixed(2)} MB/s`;
      if (bps >= 1024) return `${(bps / 1024).toFixed(0)} KB/s`;
      return `${bps} B/s`;
    };
    const fmtEta = (secs) => {
      if (secs === null || secs === undefined || secs < 0) return "";
      if (secs < 60) return `${secs}s`;
      const m = Math.floor(secs / 60);
      const s = secs % 60;
      return `${m}m ${s}s`;
    };

    const setInstallButtonsDisabled = (disabled) => {
      document.querySelectorAll("#kernel-pane-local button, #kernel-remote-list button").forEach((b) => {
        if (!b.hasAttribute("data-k-incompat")) b.disabled = disabled;
      });
    };

    const renderDownloadProgress = (p) => {
      const card = $("dl-progress-card");
      if (!card || !p) return;
      card.classList.remove("hidden", "is-done", "is-error");

      const titleEl = $("dl-progress-title");
      const pctEl = $("dl-progress-pct");
      const fillEl = $("dl-progress-fill");
      const bytesEl = $("dl-progress-bytes");
      const srcEl = $("dl-progress-source");
      const speedEl = $("dl-progress-speed");

      const kindName =
        p.kind === "fingerprint_chromium"
          ? `C++ Fingerprint Kernel${p.version ? ` v${p.version}` : ""}`
          : "";

      fillEl.classList.remove("indeterminate");

      if (p.stage === "connecting") {
        titleEl.textContent = `${t("dl_stage_connecting")}${kindName ? ` (${kindName})` : ""}`;
        pctEl.textContent = "...";
        fillEl.classList.add("indeterminate");
        bytesEl.textContent = "0 MB";
        speedEl.textContent = "";
      } else if (p.stage === "downloading") {
        titleEl.textContent = `${t("dl_stage_downloading")}${kindName ? ` · ${kindName}` : ""}`;
        if (p.total_bytes > 0) {
          const pct = Math.max(0, Math.min(99.9, Number(p.percent) || 0));
          pctEl.textContent = `${pct.toFixed(1)}%`;
          fillEl.style.width = `${pct.toFixed(1)}%`;
          bytesEl.textContent = `${fmtBytes(p.downloaded_bytes)} / ${fmtBytes(p.total_bytes)}`;
        } else {
          pctEl.textContent = fmtBytes(p.downloaded_bytes);
          fillEl.classList.add("indeterminate");
          bytesEl.textContent = fmtBytes(p.downloaded_bytes);
        }
        const parts = [];
        const sp = fmtSpeed(p.speed_bps);
        if (sp) parts.push(sp);
        const eta = fmtEta(p.eta_secs);
        if (eta && p.total_bytes > 0) parts.push(`${t("dl_eta_prefix")} ${eta}`);
        speedEl.textContent = parts.join(" · ");
      } else if (p.stage === "extracting") {
        titleEl.textContent = `${t("dl_stage_extracting")}${kindName ? ` (${kindName})` : ""}`;
        pctEl.textContent = `${(Number(p.percent) || 95).toFixed(0)}%`;
        fillEl.style.width = `${(Number(p.percent) || 95).toFixed(0)}%`;
        bytesEl.textContent = p.total_bytes > 0 ? `${fmtBytes(p.downloaded_bytes)} / ${fmtBytes(p.total_bytes)}` : fmtBytes(p.downloaded_bytes);
        speedEl.textContent = "";
      } else if (p.stage === "done") {
        card.classList.add("is-done");
        titleEl.textContent = `✓ ${t("dl_stage_done")}${kindName ? ` · ${kindName}` : ""}`;
        pctEl.textContent = "100%";
        fillEl.style.width = "100%";
        bytesEl.textContent = p.total_bytes > 0 ? fmtBytes(p.total_bytes) : "";
        speedEl.textContent = "";
      } else if (p.stage === "error") {
        card.classList.add("is-error");
        titleEl.textContent = `✕ ${t("dl_stage_error")}`;
        pctEl.textContent = "ERR";
        fillEl.style.width = "100%";
        bytesEl.textContent = p.message || "";
        speedEl.textContent = "";
      }

      if (p.source) {
        srcEl.textContent = p.source;
        srcEl.classList.remove("hidden");
      } else {
        srcEl.classList.add("hidden");
      }
    };

    let dlPollTimer = null;
    const stopProgressPoll = () => {
      if (dlPollTimer) {
        clearInterval(dlPollTimer);
        dlPollTimer = null;
      }
    };
    const startProgressPoll = (onFinished) => {
      stopProgressPoll();
      const tick = async () => {
        if (!$("dl-progress-card")) {
          stopProgressPoll();
          return;
        }
        try {
          const p = await api("/api/v1/chromium/install-progress");
          if (p && p.stage && p.stage !== "idle") {
            renderDownloadProgress(p);
          }
          if (p && !p.active && (p.stage === "done" || p.stage === "error")) {
            stopProgressPoll();
            if (typeof onFinished === "function") onFinished(p);
          }
        } catch (_) {}
      };
      tick();
      dlPollTimer = setInterval(tick, 300);
    };

    let kernelsData = Array.isArray(cfg.fp_kernels) ? cfg.fp_kernels : [];
    let remoteKernels = [];
    let remoteLoaded = false;
    let activeKernelPath = cfg.chromium_path || cfg.detected_chromium || "";
    let currentKernelTab = kernelsData.some((k) => k.installed) ? "local" : "remote";

    const switchKernelTab = (tab) => {
      currentKernelTab = tab;
      document.querySelectorAll("[data-k-tab]").forEach((btn) => {
        btn.classList.toggle("active", btn.getAttribute("data-k-tab") === tab);
      });
      $("kernel-pane-local")?.classList.toggle("hidden", tab !== "local");
      $("kernel-pane-remote")?.classList.toggle("hidden", tab !== "remote");
      $("kernel-pane-custom")?.classList.toggle("hidden", tab !== "custom");
      if (tab === "remote" && !remoteLoaded) {
        loadRemoteKernelCatalog(false);
      }
    };

    document.querySelectorAll("[data-k-tab]").forEach((btn) => {
      btn.addEventListener("click", () => switchKernelTab(btn.getAttribute("data-k-tab")));
    });

    const renderLocalKernels = () => {
      const box = $("kernel-pane-local");
      const badge = $("kernel-installed-badge");
      if (!box) return;
      const installedList = kernelsData.filter((k) => k.installed);
      if (badge) badge.textContent = `${installedList.length} ${t("kernel_status_installed")}`;
      if (!installedList.length) {
        box.innerHTML = `
          <div style="font-size:12px;color:var(--on-surface-variant);padding:6px 2px;display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;">
            <span>${esc(t("kernel_empty_local"))}</span>
            <button type="button" class="btn btn-sm btn-primary" id="btn-go-remote-tab">${esc(t("kernel_tab_remote"))}</button>
          </div>
        `;
        $("btn-go-remote-tab")?.addEventListener("click", () => switchKernelTab("remote"));
        return;
      }
      box.innerHTML = installedList
        .map((k) => {
          const isActive = k.executable_path && k.executable_path === activeKernelPath;
          const statusPill = isActive
            ? `<span class="pill pill-sm pill-success">${esc(t("kernel_status_active"))}</span>`
            : `<span class="pill pill-sm pill-info">${esc(t("kernel_status_installed"))}</span>`;
          const recPill = k.recommended ? `<span class="pill pill-sm pill-secondary">Recommended</span>` : "";
          const customPill = k.custom ? `<span class="pill pill-sm pill-warning">Custom</span>` : "";
          const actions = `
            ${
              isActive
                ? ""
                : `<button type="button" class="btn btn-sm btn-secondary" data-k-act="activate" data-k-ver="${esc(k.version)}">${esc(t("kernel_btn_activate"))}</button>`
            }
            <button type="button" class="btn btn-sm btn-danger" data-k-act="uninstall" data-k-ver="${esc(k.version)}">${esc(t("kernel_btn_uninstall"))}</button>
          `;
          return `
            <div class="kernel-row ${isActive ? "is-active" : ""}">
              <div class="kernel-row-main">
                <div class="kernel-row-title">
                  <span>Chrome ${esc(String(k.major || ""))}</span>
                  <span style="font-family:var(--font-mono);font-size:11.5px;color:var(--on-surface-variant);">v${esc(k.version)}</span>
                  ${recPill}${customPill}${statusPill}
                </div>
                <div class="kernel-row-sub">${esc(k.executable_path)}</div>
              </div>
              <div class="kernel-row-actions">${actions}</div>
            </div>
          `;
        })
        .join("");

      box.querySelectorAll("[data-k-act]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const act = btn.getAttribute("data-k-act");
          const ver = btn.getAttribute("data-k-ver");
          if (act === "activate") {
            try {
              const r = await api("/api/v1/chromium/kernels/activate", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ version: ver }),
              });
              if (r.path) {
                activeKernelPath = r.path;
                if ($("set-chromium")) $("set-chromium").value = r.path;
              }
              toast(`Default kernel switched to v${ver}`, false);
              await reloadKernelLibrary();
              await refreshData(true);
            } catch (e) {
              toast(e.message, true);
            }
          } else if (act === "uninstall") {
            try {
              await api("/api/v1/chromium/kernels/uninstall", {
                method: "POST",
                headers: { "Content-Type": "application/json" },
                body: JSON.stringify({ version: ver }),
              });
              toast(`Removed kernel v${ver}`, false);
              await reloadKernelLibrary();
              if (remoteLoaded) await loadRemoteKernelCatalog(false);
              await refreshData(true);
            } catch (e) {
              toast(e.message, true);
            }
          }
        });
      });
    };

    const renderRemoteKernels = () => {
      const box = $("kernel-remote-list");
      if (!box) return;
      if (!remoteKernels.length) {
        box.innerHTML = `<div style="font-size:12px;color:var(--on-surface-variant);padding:4px 2px;">No online releases available.</div>`;
        return;
      }
      box.innerHTML = remoteKernels
        .map((k, idx) => {
          const sizeTxt = k.size_bytes > 0 ? fmtBytes(k.size_bytes) : "";
          const metaParts = [k.arch_note, sizeTxt, k.published_at, k.source_repo].filter(Boolean).join(" · ");
          const recPill = k.recommended ? `<span class="pill pill-sm pill-secondary">Recommended</span>` : "";
          const statusPill = k.installed
            ? `<span class="pill pill-sm pill-success">${esc(t("kernel_status_installed"))}</span>`
            : !k.compatible
            ? `<span class="pill pill-sm pill-warning">${esc(t("kernel_incompatible_arch"))}</span>`
            : "";
          const actionBtn = k.installed
            ? `<button type="button" class="btn btn-sm btn-secondary" data-r-use="${esc(k.version)}">${esc(t("kernel_btn_activate"))}</button>`
            : k.compatible
            ? `<button type="button" class="btn btn-sm btn-primary" data-r-dl="${idx}">${esc(t("kernel_btn_download_local"))}</button>`
            : `<button type="button" class="btn btn-sm btn-surface" data-k-incompat="1" disabled>${esc(t("kernel_incompatible_arch"))}</button>`;
          return `
            <div class="kernel-row ${k.compatible ? "" : "is-incompatible"}">
              <div class="kernel-row-main">
                <div class="kernel-row-title">
                  <span>Chrome ${esc(String(k.major || ""))}</span>
                  <span style="font-family:var(--font-mono);font-size:11.5px;color:var(--on-surface-variant);">v${esc(k.version)}</span>
                  ${recPill}${statusPill}
                </div>
                <div class="kernel-row-sub">${esc(metaParts)}</div>
              </div>
              <div class="kernel-row-actions">${actionBtn}</div>
            </div>
          `;
        })
        .join("");

      box.querySelectorAll("[data-r-dl]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const item = remoteKernels[Number(btn.getAttribute("data-r-dl"))];
          if (item) await installKernelVersion(item.version, item.asset_name, item.direct_url);
        });
      });
      box.querySelectorAll("[data-r-use]").forEach((btn) => {
        btn.addEventListener("click", async () => {
          const ver = btn.getAttribute("data-r-use");
          try {
            const r = await api("/api/v1/chromium/kernels/activate", {
              method: "POST",
              headers: { "Content-Type": "application/json" },
              body: JSON.stringify({ version: ver }),
            });
            if (r.path) {
              activeKernelPath = r.path;
              if ($("set-chromium")) $("set-chromium").value = r.path;
            }
            toast(`Default kernel switched to v${ver}`, false);
            await reloadKernelLibrary();
            await refreshData(true);
            switchKernelTab("local");
          } catch (e) {
            toast(e.message, true);
          }
        });
      });
    };

    const loadRemoteKernelCatalog = async (forceRefresh) => {
      const box = $("kernel-remote-list");
      if (box) {
        box.innerHTML = `<div style="font-size:12px;color:var(--on-surface-variant);padding:8px 2px;">${esc(t("kernel_remote_loading"))}</div>`;
      }
      try {
        const res = await api(`/api/v1/chromium/kernels/remote${forceRefresh ? "?refresh=true" : ""}`);
        remoteKernels = res.items || [];
        remoteLoaded = true;
        renderRemoteKernels();
      } catch (e) {
        if (box) box.innerHTML = `<div style="font-size:12px;color:var(--error);padding:6px 2px;">${esc(e.message)}</div>`;
      }
    };

    $("k-remote-refresh")?.addEventListener("click", () => loadRemoteKernelCatalog(true));

    const reloadKernelLibrary = async () => {
      try {
        const res = await api("/api/v1/chromium/kernels");
        kernelsData = res.kernels || [];
        state.kernels = kernelsData;
        activeKernelPath = res.active_path || activeKernelPath;
        if ($("set-chromium") && res.active_path) {
          $("set-chromium").value = res.active_path;
        }
        renderLocalKernels();
        if (remoteLoaded) {
          const instSet = new Set(kernelsData.filter((k) => k.installed).map((k) => k.version));
          remoteKernels = remoteKernels.map((r) => ({ ...r, installed: instSet.has(r.version) }));
          renderRemoteKernels();
        }
      } catch (_) {}
    };

    const installKernelVersion = async (ver, assetName, directUrl) => {
      setInstallButtonsDisabled(true);
      renderDownloadProgress({
        active: true,
        kind: "fingerprint_chromium",
        version: ver || "",
        stage: "connecting",
        source: "",
        downloaded_bytes: 0,
        total_bytes: 0,
        percent: 0,
      });
      startProgressPoll();
      try {
        const r = await api("/api/v1/chromium/install-fp", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            version: ver || "",
            asset_name: assetName || "",
            direct_url: directUrl || "",
          }),
        });
        stopProgressPoll();
        if (r.path) {
          if (r.activated) {
            activeKernelPath = r.path;
            if ($("set-chromium")) $("set-chromium").value = r.path;
          }
          renderDownloadProgress({
            active: false,
            kind: "fingerprint_chromium",
            version: r.version || ver || "",
            stage: "done",
            source: "",
            downloaded_bytes: 0,
            total_bytes: 0,
            percent: 100,
          });
          toast(`C++ Fingerprint Kernel v${r.version} installed!`, false);
          await reloadKernelLibrary();
          await refreshData(true);
          switchKernelTab("local");
        }
      } catch (e) {
        stopProgressPoll();
        renderDownloadProgress({
          active: false,
          kind: "fingerprint_chromium",
          version: ver || "",
          stage: "error",
          message: e.message,
        });
        toast(e.message, true);
      } finally {
        setInstallButtonsDisabled(false);
      }
    };

    renderLocalKernels();
    switchKernelTab(currentKernelTab);

    // 若关闭弹窗前已有后台下载正在进行，重开设置弹窗时自动恢复显示实时进度条
    api("/api/v1/chromium/install-progress")
      .then((p) => {
        if (p && p.active && $("dl-progress-card")) {
          setInstallButtonsDisabled(true);
          renderDownloadProgress(p);
          startProgressPoll(async (doneP) => {
            setInstallButtonsDisabled(false);
            if (doneP.stage === "done") {
              await reloadKernelLibrary();
              await refreshData(true);
            }
          });
        }
      })
      .catch(() => {});

    $("k-custom-browse").addEventListener("click", async () => {
      try {
        const r = await api("/api/v1/dialog/pick-chromium", { method: "POST" });
        if (!r.cancelled && r.path) {
          $("k-custom-path").value = r.path;
          if (r.guessed_version && !$("k-custom-ver").value.trim()) {
            $("k-custom-ver").value = r.guessed_version;
          }
        }
      } catch (e) {
        toast(e.message, true);
      }
    });

    $("k-custom-add").addEventListener("click", async () => {
      const ver = $("k-custom-ver").value.trim();
      const path = $("k-custom-path").value.trim();
      if (!ver || !path) {
        toast("Please enter kernel version and executable path", true);
        return;
      }
      try {
        await api("/api/v1/chromium/kernels/register-custom", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ version: ver, path }),
        });
        $("k-custom-ver").value = "";
        $("k-custom-path").value = "";
        toast(`Registered custom C++ kernel v${ver}`, false);
        await reloadKernelLibrary();
        await refreshData(true);
        switchKernelTab("local");
      } catch (e) {
        toast(e.message, true);
      }
    });

    const useNativeBtn = $("set-use-native-chrome");
    if (useNativeBtn && cfg.system_branded_chrome) {
      useNativeBtn.addEventListener("click", () => {
        $("set-chromium").value = cfg.system_branded_chrome;
        activeKernelPath = cfg.system_branded_chrome;
        renderLocalKernels();
        toast("Switched to Official Google Chrome — No Fingerprint Diff, Cookie/Storage/IP Only (click Save to apply)", false);
      });
    }

    $("m-cancel").addEventListener("click", () => {
      stopProgressPoll();
      closeModal();
    });
    $("m-save-set").addEventListener("click", async () => {
      try {
        await api("/api/v1/settings", {
          method: "PUT",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ chromium_path: $("set-chromium").value.trim() }),
        });
        toast("Settings saved", false);
        closeModal();
        await refreshData(true);
      } catch (e) {
        toast(e.message, true);
      }
    });
  }

  async function openCookiesModal(item) {
    if (!item) return;
    const pid = item.profile.profile_id;
    let initialText = "[]";
    try {
      const resp = await fetch(`/api/v1/profiles/${encodeURIComponent(pid)}/cookies?format=json`);
      if (resp.ok) initialText = await resp.text();
    } catch (_) {}

    const body = `
      <div class="form-row-inline" style="justify-content:space-between;flex-wrap:wrap;">
        <div class="form-row-inline">
          <label class="form-label" style="margin:0;">Format:</label>
          <select class="form-select" id="ck-format" style="width:190px;">
            <option value="json">Cookie-Editor JSON</option>
            <option value="netscape">Netscape cookies.txt</option>
          </select>
        </div>
        <label class="check-row"><input type="checkbox" id="ck-replace" /> Replace existing cookies</label>
      </div>
      <textarea class="form-textarea" id="ck-text" rows="14">${esc(initialText)}</textarea>
    `;
    const footer = `
      <button type="button" class="btn btn-secondary" id="ck-export">Export to File</button>
      <div class="modal-footer-right">
        <button type="button" class="btn btn-secondary" id="m-cancel">${esc(t("btn_close"))}</button>
        <button type="button" class="btn btn-primary" id="ck-import">Import &amp; Save</button>
      </div>
    `;
    openModal(`${t("modal_cookies_title")} — ${item.profile.name}`, "modal-md", body, footer);

    $("ck-format").addEventListener("change", async () => {
      const fmt = $("ck-format").value;
      const resp = await fetch(`/api/v1/profiles/${encodeURIComponent(pid)}/cookies?format=${fmt}`);
      if (resp.ok) $("ck-text").value = await resp.text();
    });

    $("ck-export").addEventListener("click", async () => {
      const fmt = $("ck-format").value;
      try {
        const res = await api(`/api/v1/dialog/export-cookies/${encodeURIComponent(pid)}?format=${fmt}`, { method: "POST" });
        if (!res.cancelled) toast(`Cookies exported: ${res.path}`, false);
      } catch (e) {
        if (e.status === 501) {
          window.location.href = `/api/v1/profiles/${encodeURIComponent(pid)}/cookies?format=${fmt}`;
        } else {
          toast(e.message, true);
        }
      }
    });

    $("ck-import").addEventListener("click", async () => {
      const fmt = $("ck-format").value;
      const replace = $("ck-replace").checked;
      try {
        const res = await api(`/api/v1/profiles/${encodeURIComponent(pid)}/cookies?format=${fmt}&replace=${replace}`, {
          method: "POST",
          body: $("ck-text").value,
        });
        toast(`Imported ${res.imported} cookies (total ${res.total})`, false);
      } catch (e) {
        toast(e.message, true);
      }
    });

    $("m-cancel").addEventListener("click", closeModal);
  }

  function openAutomationModal(item) {
    if (!item) return;
    const p = item.profile;
    const listen = state.health?.listen_addr || "127.0.0.1:17980";
    const body = `
      <div class="info-box">
        <div class="info-box-title">${esc(t("auto_guide_title"))}</div>
        <div class="info-box-mono">POST http://${esc(listen)}/api/v1/profiles/${esc(p.profile_id)}/automation/run</div>
        <div class="info-box-line">Install Python engines: <code>pip install patchright nodriver zendriver</code></div>
        <div class="link-row">
          <a class="ext-link" data-ext-url="https://github.com/Kaliiiiiiiiii-Vinyzu/patchright-python">Patchright Docs ↗</a>
          <a class="ext-link" data-ext-url="https://github.com/ultrafunkamsterdam/nodriver">nodriver Docs ↗</a>
          <a class="ext-link" data-ext-url="https://github.com/cdpdriver/zendriver">Zendriver Docs ↗</a>
          <a class="ext-link" data-ext-url="https://chromedevtools.github.io/devtools-protocol/">CDP Spec ↗</a>
        </div>
      </div>

      <div class="form-grid">
        <div class="form-field">
          <label class="form-label">Automation Engine</label>
          <select class="form-select" id="auto-engine">
            <option value="patchright" ${p.automation?.engine === "patchright" ? "selected" : ""}>patchright</option>
            <option value="nodriver" ${p.automation?.engine === "nodriver" ? "selected" : ""}>nodriver</option>
            <option value="zendriver" ${p.automation?.engine === "zendriver" ? "selected" : ""}>zendriver</option>
          </select>
        </div>
        <div class="form-field">
          <label class="form-label">Action</label>
          <select class="form-select" id="auto-action">
            <option value="probe">probe (verify navigator.webdriver &amp; CDP)</option>
            <option value="open">open (navigate to target URL)</option>
          </select>
        </div>
        <div class="form-field full">
          <label class="form-label">Target URL</label>
          <input type="text" class="form-input" id="auto-url" value="https://example.com" />
        </div>
      </div>

      <div class="form-field">
        <label class="form-label">Execution Output</label>
        <textarea class="form-textarea" id="auto-output" rows="9" readonly placeholder="Output JSON will appear here..."></textarea>
      </div>
    `;
    const footer = `
      <span class="pill pill-sm ${p.automation?.enabled ? "pill-secondary" : "pill-warning"}">
        ${p.automation?.enabled ? "Automation Enabled" : "Pure Manual Mode (Enable L2 in Edit Full first)"}
      </span>
      <div class="modal-footer-right">
        <button type="button" class="btn btn-secondary" id="m-cancel">${esc(t("btn_close"))}</button>
        <button type="button" class="btn btn-primary" id="auto-run">${esc(t("btn_execute"))}</button>
      </div>
    `;
    openModal(`${t("modal_auto_title")} — ${p.name}`, "modal-md", body, footer);

    $("modal-body").querySelectorAll("[data-ext-url]").forEach((a) => {
      a.addEventListener("click", (e) => {
        e.preventDefault();
        openExternalUrl(a.getAttribute("data-ext-url"));
      });
    });

    $("m-cancel").addEventListener("click", closeModal);
    $("auto-run").addEventListener("click", async () => {
      const btn = $("auto-run");
      btn.disabled = true;
      $("auto-output").value = "Running...";
      try {
        const res = await api(`/api/v1/profiles/${encodeURIComponent(p.profile_id)}/automation/run`, {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({
            engine: $("auto-engine").value,
            action: $("auto-action").value,
            url: $("auto-url").value.trim(),
          }),
        });
        $("auto-output").value = JSON.stringify(res, null, 2);
      } catch (e) {
        $("auto-output").value = JSON.stringify(e.data || { error: e.message }, null, 2);
        toast(e.message, true);
      } finally {
        btn.disabled = false;
      }
    });
  }

  /* ==================== 6-TAB FULL FINGERPRINT EDITOR ==================== */
  async function openCreateProfileModal() {
    // 不写死 state.presets[0]，交由后端按当前宿主机 OS 自动匹配同系统真实预设并生成独立随机 Seed，
    // 防止直接点创建时在 Windows/Linux 误选 macOS 预设或固定同一模板
    try {
      const res = await api("/api/v1/fingerprint/generate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          provider: "preset_pool",
          preset_id: "",
          name: `Profile-${String(state.profiles.length + 1).padStart(2, "0")}`,
          group: "default",
        }),
      });
      openProfileEditorModal(res.profile, true);
    } catch (e) {
      toast(e.message, true);
    }
  }

  function openProfileEditorModal(profileObj, isCreate) {
    state.editor = {
      isCreate,
      tab: "general",
      provider: profileObj.fingerprint_source?.mode || "preset_pool",
      presetId: profileObj.fingerprint_source?.preset_id || state.presets[0]?.preset_id || "",
      targetOsHint: profileObj.os_and_ua?.target_os || "macos",
      profile: structuredClone(profileObj),
    };
    renderEditorModal();
  }

  function syncCurrentEditorTabToProfile() {
    const ed = state.editor;
    if (!ed) return true;
    const p = ed.profile;
    const val = (id) => {
      const el = $(id);
      return el ? el.value : null;
    };
    const chk = (id) => {
      const el = $(id);
      return el ? el.checked : null;
    };
    const num = (id, fallback) => {
      const v = val(id);
      if (v == null || v.trim() === "") return fallback;
      const n = Number(v);
      return Number.isFinite(n) ? n : fallback;
    };
    const csv = (id) =>
      (val(id) || "")
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);

    if (ed.tab === "general") {
      p.browser_mode = val("ed-browser-mode") ?? p.browser_mode ?? "inherit";
      p.kernel_version = p.browser_mode === "system_chrome" ? "" : (val("ed-kernel-version") ?? p.kernel_version ?? "");
      p.name = val("ed-name") ?? p.name;
      p.group = val("ed-group") ?? p.group;
      p.tags = csv("ed-tags");
      p.notes = val("ed-notes") ?? p.notes;
      p.fingerprint_seed = val("ed-seed") ?? p.fingerprint_seed;
      p.farbling_scope = val("ed-scope") ?? p.farbling_scope;
      const px = p.network_and_proxy.proxy;
      px.protocol = val("ed-px-proto") ?? px.protocol;
      px.enabled = px.protocol !== "direct";
      px.host = val("ed-px-host") ?? px.host;
      px.port = Math.max(0, Math.round(num("ed-px-port", px.port || (px.protocol === "ssh" ? 22 : 0))));
      px.username = val("ed-px-user") ?? px.username;
      px.password = val("ed-px-pass") ?? px.password;
      px.tls_cert_sha256 = px.protocol === "https" ? (val("ed-pin") ?? px.tls_cert_sha256 ?? "").trim() : "";
      px.ssh_private_key_path = val("ed-px-ssh-key") ?? (px.ssh_private_key_path || "");
      px.remote_dns = chk("ed-px-rdns") ?? px.remote_dns;
      px.local_bridge_enabled = px.protocol === "ssh" || px.tls_cert_sha256 ? true : (chk("ed-px-bridge") ?? px.local_bridge_enabled);
      p.extension_preset.builtin_translate.enabled = chk("ed-translate") ?? p.extension_preset.builtin_translate.enabled;
      p.automation.enabled = chk("ed-auto-en") ?? p.automation.enabled;
      p.automation.engine = val("ed-auto-eng") ?? p.automation.engine;
    } else if (ed.tab === "os") {
      const os = p.os_and_ua;
      os.target_os = val("ed-os-type") ?? os.target_os;
      os.os_version = val("ed-os-ver") ?? os.os_version;
      os.arch = val("ed-os-arch") ?? os.arch;
      os.bitness = val("ed-os-bit") ?? os.bitness;
      os.browser_version = val("ed-browser-ver") ?? os.browser_version;
      os.navigator_platform = val("ed-nav-plat") ?? os.navigator_platform;
      os.user_agent = val("ed-ua") ?? os.user_agent;
      os.client_hints.platform = val("ed-ch-plat") ?? os.client_hints.platform;
      os.client_hints.platform_version = val("ed-ch-ver") ?? os.client_hints.platform_version;
      os.client_hints.architecture = os.arch;
      os.client_hints.bitness = os.bitness;
      const major = (os.browser_version || "").split(".")[0];
      if (major && Array.isArray(os.client_hints.brands)) {
        os.client_hints.brands.forEach((b) => {
          if (b.brand && b.brand.includes("Chrom")) b.version = major;
        });
      }
      if (Array.isArray(os.client_hints.full_version_list)) {
        os.client_hints.full_version_list.forEach((b) => {
          if (b.brand && b.brand.includes("Chrom")) b.version = os.browser_version;
        });
      }
    } else if (ed.tab === "hw") {
      p.hardware.hardware_concurrency = Math.round(num("ed-cores", p.hardware.hardware_concurrency));
      p.hardware.device_memory = num("ed-mem", p.hardware.device_memory);
      p.hardware.max_touch_points = Math.round(num("ed-touch", p.hardware.max_touch_points));
      p.screen.width = Math.round(num("ed-sw", p.screen.width));
      p.screen.height = Math.round(num("ed-sh", p.screen.height));
      p.screen.avail_width = Math.round(num("ed-aw", p.screen.avail_width));
      p.screen.avail_height = Math.round(num("ed-ah", p.screen.avail_height));
      p.screen.avail_left = Math.round(num("ed-al", p.screen.avail_left));
      p.screen.avail_top = Math.round(num("ed-at", p.screen.avail_top));
      p.screen.initial_window_width = Math.round(num("ed-ww", p.screen.initial_window_width));
      p.screen.initial_window_height = Math.round(num("ed-wh", p.screen.initial_window_height));
      p.screen.color_depth = Math.round(num("ed-depth", p.screen.color_depth));
      p.screen.pixel_depth = p.screen.color_depth;
      p.screen.device_scale_factor = num("ed-dpr", p.screen.device_scale_factor);
    } else if (ed.tab === "gfx") {
      p.graphics.canvas.mode = val("ed-cv-mode") ?? p.graphics.canvas.mode;
      p.graphics.canvas.lsb_noise_amplitude = Math.round(num("ed-cv-lsb", p.graphics.canvas.lsb_noise_amplitude));
      p.graphics.canvas.sync_workers = chk("ed-cv-w") ?? p.graphics.canvas.sync_workers;
      p.graphics.canvas.sync_iframes = chk("ed-cv-i") ?? p.graphics.canvas.sync_iframes;
      p.graphics.webgl.unmasked_vendor = val("ed-gl-vendor") ?? p.graphics.webgl.unmasked_vendor;
      p.graphics.webgl.unmasked_renderer = val("ed-gl-renderer") ?? p.graphics.webgl.unmasked_renderer;
      p.graphics.webgl.max_texture_size = Math.round(num("ed-gl-tex", p.graphics.webgl.max_texture_size || 16384));
      p.graphics.webgl.read_pixels_farbling = chk("ed-gl-read") ?? p.graphics.webgl.read_pixels_farbling;
      p.graphics.webgpu.enabled = chk("ed-gpu-en") ?? p.graphics.webgpu.enabled;
      p.graphics.webgpu.vendor = val("ed-gpu-vendor") ?? p.graphics.webgpu.vendor;
      p.graphics.webgpu.architecture = val("ed-gpu-arch") ?? p.graphics.webgpu.architecture;
      p.graphics.webgpu.limits_profile = val("ed-gpu-prof") ?? p.graphics.webgpu.limits_profile;
      p.audio.mode = val("ed-au-mode") ?? p.audio.mode;
      p.audio.sample_rate = Math.round(num("ed-au-rate", p.audio.sample_rate));
      p.audio.channel_count = Math.round(num("ed-au-ch", p.audio.channel_count));
      p.audio.noise_epsilon = num("ed-au-eps", p.audio.noise_epsilon);
      p.fonts.target_os_font_pack = val("ed-ft-pack") ?? p.fonts.target_os_font_pack;
      p.fonts.text_metrics_subpixel_jitter = num("ed-ft-jitter", p.fonts.text_metrics_subpixel_jitter);
      p.fonts.allowed_fonts = csv("ed-ft-allowed");
      p.fonts.host_cjk_fallback_policy.preserved_cjk_fonts = csv("ed-ft-cjk");
    } else if (ed.tab === "locale") {
      const lt = p.network_and_proxy.locale_and_timezone;
      lt.intl_locale = val("ed-intl") ?? lt.intl_locale;
      lt.accept_language = val("ed-acclang") ?? lt.accept_language;
      lt.languages = csv("ed-langs");
      lt.timezone = val("ed-tz") ?? lt.timezone;
      lt.timezone_enforcement = val("ed-tz-enf") ?? lt.timezone_enforcement;
      lt.auto_align_with_exit_ip = chk("ed-tz-auto") ?? lt.auto_align_with_exit_ip;
      const geo = p.network_and_proxy.geolocation;
      geo.mode = val("ed-geo-mode") ?? geo.mode;
      geo.latitude = num("ed-geo-lat", geo.latitude);
      geo.longitude = num("ed-geo-lon", geo.longitude);
      geo.accuracy = num("ed-geo-acc", geo.accuracy);
      const rtc = p.network_and_proxy.webrtc;
      rtc.ip_handling_policy = val("ed-rtc-pol") ?? rtc.ip_handling_policy;
      rtc.replace_public_ip_in_ice = chk("ed-rtc-ice") ?? rtc.replace_public_ip_in_ice;
      rtc.spoofed_public_ip = val("ed-rtc-pub") ?? rtc.spoofed_public_ip;
      rtc.spoofed_local_ip = val("ed-rtc-loc") ?? rtc.spoofed_local_ip;
    } else if (ed.tab === "json") {
      try {
        ed.profile = JSON.parse(val("ed-raw-json"));
      } catch (e) {
        toast("Invalid JSON: " + e.message, true);
        return false;
      }
    }
    return true;
  }

  function renderEditorModal() {
    const ed = state.editor;
    if (!ed) return;
    const p = ed.profile;
    const title = ed.isCreate ? t("modal_create_title") : `${t("modal_edit_title")} — ${p.name}`;

    const presetOptions = state.presets
      .map((pr) => `<option value="${esc(pr.preset_id)}" ${pr.preset_id === ed.presetId ? "selected" : ""}>${esc(pr.label)}</option>`)
      .join("");

    const genBar = `
      <div class="gen-bar">
        <span class="form-label" style="margin:0;">Provider</span>
        <select class="form-select" id="ed-provider" style="width:130px;">
          <option value="preset_pool" ${ed.provider === "preset_pool" ? "selected" : ""}>preset_pool</option>
          <option value="browserforge" ${ed.provider === "browserforge" ? "selected" : ""}>browserforge</option>
          <option value="fpgen" ${ed.provider === "fpgen" ? "selected" : ""}>fpgen</option>
        </select>
        ${
          ed.provider === "preset_pool"
            ? `<select class="form-select" id="ed-preset" style="flex:1;min-width:210px;">${presetOptions}</select>`
            : `<select class="form-select" id="ed-target-os-hint" style="width:120px;">
                 <option value="macos" ${ed.targetOsHint === "macos" ? "selected" : ""}>macOS</option>
                 <option value="windows" ${ed.targetOsHint === "windows" ? "selected" : ""}>Windows</option>
               </select>`
        }
        <button type="button" class="btn btn-sm btn-primary" id="ed-btn-gen">${esc(t("btn_generate"))}</button>
        <button type="button" class="btn btn-sm btn-secondary" id="ed-btn-seed">${esc(t("btn_regen_seed"))}</button>
      </div>
    `;

    const tabs = [
      ["general", t("tab_general")],
      ["os", t("tab_os")],
      ["hw", t("tab_hw")],
      ["gfx", t("tab_gfx")],
      ["locale", t("tab_locale")],
      ["json", t("tab_json")],
    ];

    const tabsHtml = `<div class="editor-tabs">${tabs
      .map(([k, lbl]) => `<button type="button" class="editor-tab ${ed.tab === k ? "active" : ""}" data-ed-tab="${k}">${esc(lbl)}</button>`)
      .join("")}</div>`;

    let tabBody = "";
    if (ed.tab === "general") {
      const px = p.network_and_proxy.proxy;
      const listen = state.health?.listen_addr || "127.0.0.1:17980";
      tabBody = `
        <div class="form-grid">
          <div class="form-field"><label class="form-label">Profile Name</label><input class="form-input" id="ed-name" value="${esc(p.name)}" /></div>
          <div class="form-field"><label class="form-label">Group</label><input class="form-input" id="ed-group" value="${esc(p.group)}" /></div>
          <div class="form-field"><label class="form-label">Tags (comma-separated)</label><input class="form-input" id="ed-tags" value="${esc((p.tags || []).join(", "))}" /></div>
          <div class="form-field"><label class="form-label">Notes</label><input class="form-input" id="ed-notes" value="${esc(p.notes || "")}" /></div>
          <div class="form-field" style="grid-column:1/-1">
            <label class="form-label" for="ed-browser-mode">${esc(t("browser_mode"))}</label>
            <select class="form-select" id="ed-browser-mode" ${ed.isCreate ? "" : "disabled"}>
              <option value="inherit">${esc(t("inherit_mode"))}</option>
              <option value="system_chrome" ${p.browser_mode === "system_chrome" ? "selected" : ""}>${esc(t("system_mode"))}</option>
            </select>
            <small>${esc(t("native_hint"))}</small>
          </div>
          ${(() => {
            const installedKernels = (state.kernels || []).filter((k) => k.installed);
            const curKv = p.kernel_version || "";
            const isSysChrome = p.browser_mode === "system_chrome";
            const hasCurInInstalled = !curKv || curKv === "auto" || installedKernels.some((k) => k.version === curKv);
            const kvOpts = [
              `<option value="" ${curKv === "" ? "selected" : ""}>${esc(t("profile_kernel_global"))}${state.health?.active_kernel_version ? ` (v${esc(state.health.active_kernel_version)})` : ""}</option>`,
              ...(ed.isCreate && installedKernels.length >= 2
                ? [`<option value="auto" ${curKv === "auto" ? "selected" : ""}>${esc(t("profile_kernel_auto"))}</option>`]
                : []),
              ...installedKernels.map(
                (k) =>
                  `<option value="${esc(k.version)}" ${curKv === k.version ? "selected" : ""}>Chrome ${esc(String(k.major || ""))} (v${esc(k.version)})${k.custom ? " · Custom" : ""}</option>`
              ),
              ...(!hasCurInInstalled
                ? [`<option value="${esc(curKv)}" selected>v${esc(curKv)} (${esc(t("kernel_status_not_installed"))})</option>`]
                : []),
            ].join("");
            return `
              <div class="form-field" style="grid-column:1/-1">
                <label class="form-label" for="ed-kernel-version">${esc(t("profile_kernel_label"))}</label>
                <select class="form-select" id="ed-kernel-version" ${isSysChrome ? "disabled" : ""}>${kvOpts}</select>
                <small>${esc(t("profile_kernel_hint"))}</small>
              </div>
            `;
          })()}
          <div class="form-field"><label class="form-label">Deterministic Seed</label><input class="form-input" id="ed-seed" value="${esc(p.fingerprint_seed)}" style="font-family:var(--font-mono);" /></div>
          <div class="form-field">
            <label class="form-label">Farbling Scope</label>
            <select class="form-select" id="ed-scope">
              <option value="seed_plus_etld1" ${p.farbling_scope === "seed_plus_etld1" ? "selected" : ""}>seed_plus_etld1</option>
              <option value="seed_only" ${p.farbling_scope === "seed_only" ? "selected" : ""}>seed_only</option>
            </select>
          </div>
          <div class="form-field">
            <label class="form-label">Proxy Protocol</label>
            <select class="form-select" id="ed-px-proto">
              <option value="direct" ${px.protocol === "direct" ? "selected" : ""}>direct</option>
              <option value="socks5" ${px.protocol === "socks5" ? "selected" : ""}>socks5</option>
              <option value="http" ${px.protocol === "http" ? "selected" : ""}>http</option>
              <option value="https" ${px.protocol === "https" ? "selected" : ""}>https</option>
              <option value="ssh" ${px.protocol === "ssh" ? "selected" : ""}>ssh (SSH Tunnel)</option>
            </select>
          </div>
          <div class="form-field">
            <label class="form-label">Proxy / SSH Host &amp; Port</label>
            <div class="form-row-inline">
              <input class="form-input" id="ed-px-host" value="${esc(px.host || "")}" placeholder="127.0.0.1" />
              <input class="form-input" id="ed-px-port" value="${esc(px.port || "")}" placeholder="${px.protocol === "ssh" ? "22" : "10808"}" style="width:82px;" />
              <button type="button" class="btn btn-secondary" id="ed-btn-test-proxy" style="flex-shrink:0;">${esc(t("btn_test_proxy"))}</button>
            </div>
          </div>
          <div class="form-field"><label class="form-label">Username</label><input class="form-input" id="ed-px-user" value="${esc(px.username || "")}" /></div>
          <div class="form-field"><label class="form-label">Password / Key Passphrase</label><input type="password" class="form-input" id="ed-px-pass" value="${esc(px.password || "")}" /></div>
          <div class="form-field full ${px.protocol === "https" ? "" : "hidden"}" id="ed-pin-wrap">
            <label class="form-label" for="ed-pin">${esc(t("tls_pin"))}</label>
            <input class="form-input" id="ed-pin" autocomplete="off" spellcheck="false" value="${esc(px.tls_cert_sha256 || "")}" />
          </div>
          <div class="form-field full ${px.protocol === "ssh" ? "" : "hidden"}" id="ed-ssh-key-wrap">
            <label class="form-label">${esc(t("ssh_key_label"))}</label>
            <div class="form-row-inline">
              <input class="form-input" id="ed-px-ssh-key" value="${esc(px.ssh_private_key_path || "")}" placeholder="~/.ssh/id_ed25519" />
              <button type="button" class="btn btn-secondary" id="ed-btn-pick-ssh">${esc(t("btn_browse"))}</button>
            </div>
            <div class="info-box-line" style="margin-top:2px;">${esc(t("ssh_key_hint"))}</div>
            <div class="ssh-deploy-bar">
              <div class="form-row-inline" style="justify-content:space-between;flex-wrap:wrap;">
                <div style="flex:1;min-width:220px;">
                  <div class="ssh-deploy-bar-head">${esc(t("ssh_deploy_title"))}</div>
                  <div class="ssh-deploy-bar-desc">${esc(t("ssh_deploy_desc"))}</div>
                </div>
                <div class="form-row-inline" style="gap:6px;flex-shrink:0;">
                  <button type="button" class="btn btn-secondary" id="ed-btn-ssh-detect">${esc(t("btn_ssh_detect"))}</button>
                  <button type="button" class="btn btn-primary" id="ed-btn-ssh-deploy">${esc(t("btn_ssh_deploy"))}</button>
                </div>
              </div>
              <div id="ed-ssh-detected" class="hidden"></div>
            </div>
          </div>
          <div class="form-field full hidden" id="ed-proxy-test-res-wrap">
            <div class="proxy-test-result" id="ed-proxy-test-res"></div>
          </div>
        </div>
        <div class="form-row-inline" style="flex-wrap:wrap;gap:16px;padding-top:4px;">
          <label class="check-row"><input type="checkbox" id="ed-px-rdns" ${px.remote_dns ? "checked" : ""} /> Remote DNS over Proxy</label>
          <label class="check-row"><input type="checkbox" id="ed-px-bridge" ${px.local_bridge_enabled ? "checked" : ""} /> Zero-MITM Local Auth Bridge</label>
          <label class="check-row"><input type="checkbox" id="ed-translate" ${p.extension_preset.builtin_translate.enabled ? "checked" : ""} /> Built-in Translator Extension</label>
          <label class="check-row"><input type="checkbox" id="ed-auto-en" ${p.automation.enabled ? "checked" : ""} /> Enable L2 Remote Automation</label>
        </div>
        <div id="ed-auto-box" class="${p.automation.enabled ? "" : "hidden"} info-box">
          <div class="form-row-inline" style="justify-content:space-between;">
            <span class="info-box-title">${esc(t("auto_guide_title"))}</span>
            <select class="form-select" id="ed-auto-eng" style="width:140px;">
              <option value="patchright" ${p.automation.engine === "patchright" ? "selected" : ""}>patchright</option>
              <option value="nodriver" ${p.automation.engine === "nodriver" ? "selected" : ""}>nodriver</option>
              <option value="zendriver" ${p.automation.engine === "zendriver" ? "selected" : ""}>zendriver</option>
            </select>
          </div>
          <div class="info-box-mono">POST http://${esc(listen)}/api/v1/profiles/${esc(p.profile_id)}/automation/run</div>
          <div class="info-box-line">Install Python engines: <code>pip install patchright nodriver zendriver</code></div>
          <div class="link-row">
            <a class="ext-link" data-ext-url="https://github.com/Kaliiiiiiiiii-Vinyzu/patchright-python">Patchright Docs ↗</a>
            <a class="ext-link" data-ext-url="https://github.com/ultrafunkamsterdam/nodriver">nodriver Docs ↗</a>
            <a class="ext-link" data-ext-url="https://github.com/cdpdriver/zendriver">Zendriver Docs ↗</a>
            <a class="ext-link" data-ext-url="https://chromedevtools.github.io/devtools-protocol/">CDP Spec ↗</a>
          </div>
        </div>
      `;
    } else if (ed.tab === "os") {
      const os = p.os_and_ua;
      tabBody = `
        <div class="form-grid">
          <div class="form-field">
            <label class="form-label">Target OS</label>
            <select class="form-select" id="ed-os-type">
              <option value="macos" ${os.target_os === "macos" ? "selected" : ""}>macos</option>
              <option value="windows" ${os.target_os === "windows" ? "selected" : ""}>windows</option>
              <option value="linux" ${os.target_os === "linux" ? "selected" : ""}>linux</option>
            </select>
          </div>
          <div class="form-field"><label class="form-label">OS Version</label><input class="form-input" id="ed-os-ver" value="${esc(os.os_version)}" /></div>
          <div class="form-field">
            <label class="form-label">CPU Architecture</label>
            <select class="form-select" id="ed-os-arch">
              <option value="arm" ${os.arch === "arm" ? "selected" : ""}>arm</option>
              <option value="x86" ${os.arch === "x86" ? "selected" : ""}>x86</option>
            </select>
          </div>
          <div class="form-field">
            <label class="form-label">Bitness</label>
            <select class="form-select" id="ed-os-bit">
              <option value="64" ${os.bitness === "64" ? "selected" : ""}>64</option>
              <option value="32" ${os.bitness === "32" ? "selected" : ""}>32</option>
            </select>
          </div>
          <div class="form-field"><label class="form-label">Browser Version</label><input class="form-input" id="ed-browser-ver" value="${esc(os.browser_version)}" /></div>
          <div class="form-field">
            <label class="form-label">navigator.platform</label>
            <select class="form-select" id="ed-nav-plat">
              <option value="MacIntel" ${os.navigator_platform === "MacIntel" ? "selected" : ""}>MacIntel</option>
              <option value="Win32" ${os.navigator_platform === "Win32" ? "selected" : ""}>Win32</option>
              <option value="Linux x86_64" ${os.navigator_platform === "Linux x86_64" ? "selected" : ""}>Linux x86_64</option>
              <option value="Linux aarch64" ${os.navigator_platform === "Linux aarch64" ? "selected" : ""}>Linux aarch64</option>
            </select>
          </div>
          <div class="form-field">
            <label class="form-label">Client Hints Platform</label>
            <select class="form-select" id="ed-ch-plat">
              <option value="macOS" ${os.client_hints.platform === "macOS" ? "selected" : ""}>macOS</option>
              <option value="Windows" ${os.client_hints.platform === "Windows" ? "selected" : ""}>Windows</option>
              <option value="Linux" ${os.client_hints.platform === "Linux" ? "selected" : ""}>Linux</option>
            </select>
          </div>
          <div class="form-field"><label class="form-label">Client Hints Platform Version</label><input class="form-input" id="ed-ch-ver" value="${esc(os.client_hints.platform_version)}" /></div>
          <div class="form-field full"><label class="form-label">User-Agent</label><input class="form-input" id="ed-ua" value="${esc(os.user_agent)}" style="font-family:var(--font-mono);" /></div>
        </div>
      `;
    } else if (ed.tab === "hw") {
      const hw = p.hardware;
      const sc = p.screen;
      tabBody = `
        <div class="form-grid">
          <div class="form-field"><label class="form-label">CPU Cores (hardwareConcurrency)</label><input class="form-input" id="ed-cores" value="${esc(hw.hardware_concurrency)}" /></div>
          <div class="form-field"><label class="form-label">Device Memory (GB)</label><input class="form-input" id="ed-mem" value="${esc(hw.device_memory)}" /></div>
          <div class="form-field"><label class="form-label">Max Touch Points</label><input class="form-input" id="ed-touch" value="${esc(hw.max_touch_points)}" /></div>
          <div class="form-field"><label class="form-label">Color Depth / DPR</label><div class="form-row-inline"><input class="form-input" id="ed-depth" value="${esc(sc.color_depth)}" /><input class="form-input" id="ed-dpr" value="${esc(sc.device_scale_factor)}" /></div></div>
          <div class="form-field"><label class="form-label">Screen Width × Height</label><div class="form-row-inline"><input class="form-input" id="ed-sw" value="${esc(sc.width)}" /><input class="form-input" id="ed-sh" value="${esc(sc.height)}" /></div></div>
          <div class="form-field"><label class="form-label">Avail Width × Height</label><div class="form-row-inline"><input class="form-input" id="ed-aw" value="${esc(sc.avail_width)}" /><input class="form-input" id="ed-ah" value="${esc(sc.avail_height)}" /></div></div>
          <div class="form-field"><label class="form-label">Avail Left / Top Offset</label><div class="form-row-inline"><input class="form-input" id="ed-al" value="${esc(sc.avail_left)}" /><input class="form-input" id="ed-at" value="${esc(sc.avail_top)}" /></div></div>
          <div class="form-field"><label class="form-label">Initial Window Width × Height</label><div class="form-row-inline"><input class="form-input" id="ed-ww" value="${esc(sc.initial_window_width)}" /><input class="form-input" id="ed-wh" value="${esc(sc.initial_window_height)}" /></div></div>
        </div>
      `;
    } else if (ed.tab === "gfx") {
      const cv = p.graphics.canvas;
      const gl = p.graphics.webgl;
      const gpu = p.graphics.webgpu;
      const au = p.audio;
      const ft = p.fonts;
      tabBody = `
        <div class="form-grid">
          <div class="form-field"><label class="form-label">Canvas Mode</label><select class="form-select" id="ed-cv-mode"><option value="farbling" ${cv.mode === "farbling" ? "selected" : ""}>farbling</option><option value="native" ${cv.mode === "native" ? "selected" : ""}>native</option></select></div>
          <div class="form-field"><label class="form-label">Canvas LSB Noise Amplitude</label><input class="form-input" id="ed-cv-lsb" value="${esc(cv.lsb_noise_amplitude)}" /></div>
          <div class="form-field"><label class="form-label">WebGL Unmasked Vendor</label><input class="form-input" id="ed-gl-vendor" value="${esc(gl.unmasked_vendor)}" /></div>
          <div class="form-field"><label class="form-label">WebGL Max Texture Size</label><input class="form-input" id="ed-gl-tex" value="${esc(gl.max_texture_size || 16384)}" /></div>
          <div class="form-field full"><label class="form-label">WebGL Unmasked Renderer</label><input class="form-input" id="ed-gl-renderer" value="${esc(gl.unmasked_renderer)}" style="font-family:var(--font-mono);" /></div>
          <div class="form-field"><label class="form-label">WebGPU Vendor / Arch</label><div class="form-row-inline"><input class="form-input" id="ed-gpu-vendor" value="${esc(gpu.vendor)}" /><input class="form-input" id="ed-gpu-arch" value="${esc(gpu.architecture)}" /></div></div>
          <div class="form-field"><label class="form-label">WebGPU Limits Profile</label><input class="form-input" id="ed-gpu-prof" value="${esc(gpu.limits_profile)}" /></div>
          <div class="form-field"><label class="form-label">Audio Mode / Epsilon</label><div class="form-row-inline"><select class="form-select" id="ed-au-mode"><option value="farbling" ${au.mode === "farbling" ? "selected" : ""}>farbling</option><option value="native" ${au.mode === "native" ? "selected" : ""}>native</option></select><input class="form-input" id="ed-au-eps" value="${esc(au.noise_epsilon)}" /></div></div>
          <div class="form-field"><label class="form-label">Audio Sample Rate / Channels</label><div class="form-row-inline"><input class="form-input" id="ed-au-rate" value="${esc(au.sample_rate)}" /><input class="form-input" id="ed-au-ch" value="${esc(au.channel_count)}" /></div></div>
          <div class="form-field"><label class="form-label">Font Pack</label><input class="form-input" id="ed-ft-pack" value="${esc(ft.target_os_font_pack)}" /></div>
          <div class="form-field"><label class="form-label">Text Metrics Subpixel Jitter</label><input class="form-input" id="ed-ft-jitter" value="${esc(ft.text_metrics_subpixel_jitter)}" /></div>
          <div class="form-field full"><label class="form-label">Allowed Fonts (comma-separated)</label><input class="form-input" id="ed-ft-allowed" value="${esc((ft.allowed_fonts || []).join(", "))}" /></div>
          <div class="form-field full"><label class="form-label">Preserved Host CJK Fallback Fonts</label><input class="form-input" id="ed-ft-cjk" value="${esc((ft.host_cjk_fallback_policy?.preserved_cjk_fonts || []).join(", "))}" /></div>
        </div>
        <div class="form-row-inline" style="flex-wrap:wrap;gap:16px;">
          <label class="check-row"><input type="checkbox" id="ed-cv-w" ${cv.sync_workers ? "checked" : ""} /> Sync Workers</label>
          <label class="check-row"><input type="checkbox" id="ed-cv-i" ${cv.sync_iframes ? "checked" : ""} /> Sync Iframes</label>
          <label class="check-row"><input type="checkbox" id="ed-gl-read" ${gl.read_pixels_farbling ? "checked" : ""} /> WebGL readPixels Farbling</label>
          <label class="check-row"><input type="checkbox" id="ed-gpu-en" ${gpu.enabled ? "checked" : ""} /> WebGPU Enabled</label>
        </div>
      `;
    } else if (ed.tab === "locale") {
      const lt = p.network_and_proxy.locale_and_timezone;
      const geo = p.network_and_proxy.geolocation;
      const rtc = p.network_and_proxy.webrtc;
      tabBody = `
        <div class="form-grid">
          <div class="form-field"><label class="form-label">Browser Default Locale (Intl / UI)</label><input class="form-input" id="ed-intl" value="${esc(lt.intl_locale)}" placeholder="en-US / ja-JP / zh-CN" /></div>
          <div class="form-field"><label class="form-label">Accept-Language Header</label><input class="form-input" id="ed-acclang" value="${esc(lt.accept_language)}" /></div>
          <div class="form-field full"><label class="form-label">navigator.languages (comma-separated)</label><input class="form-input" id="ed-langs" value="${esc((lt.languages || []).join(", "))}" /></div>
          <div class="form-field"><label class="form-label">IANA Timezone</label><input class="form-input" id="ed-tz" value="${esc(lt.timezone)}" placeholder="Asia/Tokyo" /></div>
          <div class="form-field">
            <label class="form-label">Timezone Enforcement</label>
            <select class="form-select" id="ed-tz-enf">
              <option value="env_and_icu_flag" ${lt.timezone_enforcement === "env_and_icu_flag" ? "selected" : ""}>env_and_icu_flag</option>
              <option value="env_only" ${lt.timezone_enforcement === "env_only" ? "selected" : ""}>env_only</option>
            </select>
          </div>
          <div class="form-field">
            <label class="form-label">Geolocation Mode</label>
            <select class="form-select" id="ed-geo-mode">
              <option value="auto_from_ip" ${geo.mode === "auto_from_ip" ? "selected" : ""}>auto_from_ip</option>
              <option value="custom" ${geo.mode === "custom" ? "selected" : ""}>custom</option>
              <option value="block" ${geo.mode === "block" ? "selected" : ""}>block</option>
            </select>
          </div>
          <div class="form-field"><label class="form-label">Latitude / Longitude / Accuracy (m)</label><div class="form-row-inline"><input class="form-input" id="ed-geo-lat" value="${esc(geo.latitude)}" /><input class="form-input" id="ed-geo-lon" value="${esc(geo.longitude)}" /><input class="form-input" id="ed-geo-acc" value="${esc(geo.accuracy)}" style="width:82px;" /></div></div>
          <div class="form-field">
            <label class="form-label">WebRTC Policy</label>
            <select class="form-select" id="ed-rtc-pol">
              <option value="disable_non_proxied_udp" ${rtc.ip_handling_policy === "disable_non_proxied_udp" ? "selected" : ""}>disable_non_proxied_udp</option>
              <option value="default_public_interface_only" ${rtc.ip_handling_policy === "default_public_interface_only" ? "selected" : ""}>default_public_interface_only</option>
              <option value="default" ${rtc.ip_handling_policy === "default" ? "selected" : ""}>default</option>
            </select>
          </div>
          <div class="form-field"><label class="form-label">Spoofed Public / Local IP</label><div class="form-row-inline"><input class="form-input" id="ed-rtc-pub" value="${esc(rtc.spoofed_public_ip || "")}" placeholder="Auto from IP" /><input class="form-input" id="ed-rtc-loc" value="${esc(rtc.spoofed_local_ip || "")}" placeholder="192.168.1.x" /></div></div>
        </div>
        <div class="form-row-inline" style="flex-wrap:wrap;gap:16px;">
          <label class="check-row"><input type="checkbox" id="ed-tz-auto" ${lt.auto_align_with_exit_ip ? "checked" : ""} /> Auto-align Timezone &amp; Geo with Exit IP</label>
          <label class="check-row"><input type="checkbox" id="ed-rtc-ice" ${rtc.replace_public_ip_in_ice ? "checked" : ""} /> Replace Public IP in ICE Candidates</label>
        </div>
      `;
    } else if (ed.tab === "json") {
      tabBody = `<textarea class="form-textarea" id="ed-raw-json" rows="20">${esc(JSON.stringify(p, null, 2))}</textarea>`;
    }

    const commonPct = Math.round((p.fingerprint_source?.commonness_score || 0.9) * 100);
    const footer = `
      <span class="text-muted" style="font-size:11.5px;">Source: ${esc(p.fingerprint_source?.mode || "preset_pool")} · ${esc(t("commonness"))} ${commonPct}%</span>
      <div class="modal-footer-right">
        <button type="button" class="btn btn-secondary" id="m-cancel">${esc(t("btn_cancel"))}</button>
        <button type="button" class="btn btn-primary" id="ed-submit">${esc(ed.isCreate ? t("btn_create") : t("btn_save"))}</button>
      </div>
    `;

    openModal(title, "", genBar + tabsHtml + tabBody, footer);

    $("modal-body").querySelectorAll("[data-ext-url]").forEach((a) => {
      a.addEventListener("click", (e) => {
        e.preventDefault();
        openExternalUrl(a.getAttribute("data-ext-url"));
      });
    });

    const autoChk = $("ed-auto-en");
    if (autoChk) {
      autoChk.addEventListener("change", () => {
        $("ed-auto-box").classList.toggle("hidden", !autoChk.checked);
      });
    }

    const pxProto = $("ed-px-proto");
    if (pxProto) {
      pxProto.addEventListener("change", () => {
        const isSsh = pxProto.value === "ssh";
        $("ed-pin-wrap").classList.toggle("hidden", pxProto.value !== "https");
        const wrap = $("ed-ssh-key-wrap");
        if (wrap) wrap.classList.toggle("hidden", !isSsh);
        const portEl = $("ed-px-port");
        if (isSsh && portEl && !portEl.value.trim()) {
          portEl.value = "22";
        }
        if (portEl) portEl.placeholder = isSsh ? "22" : "10808";
        if (isSsh) {
          const br = $("ed-px-bridge");
          const rd = $("ed-px-rdns");
          if (br) br.checked = true;
          if (rd) rd.checked = true;
        }
      });
    }

    const pickSsh = $("ed-btn-pick-ssh");
    if (pickSsh) {
      pickSsh.addEventListener("click", async () => {
        try {
          const r = await api("/api/v1/dialog/pick-ssh-key", { method: "POST" });
          if (!r.cancelled && r.path) $("ed-px-ssh-key").value = r.path;
        } catch (e) {
          toast(e.message, true);
        }
      });
    }

    const testProxyBtn = $("ed-btn-test-proxy");
    if (testProxyBtn) {
      const readEditorProxy = () => {
        const proto = $("ed-px-proto").value;
        const portNum = Math.max(0, Math.round(Number($("ed-px-port").value || (proto === "ssh" ? 22 : 0)) || 0));
        return {
          enabled: proto !== "direct",
          protocol: proto,
          host: $("ed-px-host").value.trim(),
          port: portNum,
          username: $("ed-px-user").value.trim(),
          password: $("ed-px-pass").value,
          tls_cert_sha256: proto === "https" ? $("ed-pin").value.trim() : "",
          ssh_private_key_path: proto === "ssh" ? ($("ed-px-ssh-key")?.value.trim() || "") : "",
          remote_dns: $("ed-px-rdns").checked,
          local_bridge_enabled: proto === "ssh" || (proto === "https" && $("ed-pin").value.trim()) ? true : $("ed-px-bridge").checked,
          tls_mitm_forbidden: true,
        };
      };

      testProxyBtn.addEventListener("click", () => {
        runProxyFormTest(readEditorProxy(), testProxyBtn, $("ed-proxy-test-res-wrap"), $("ed-proxy-test-res"));
      });

      const sshDetectBtn = $("ed-btn-ssh-detect");
      if (sshDetectBtn) {
        sshDetectBtn.addEventListener("click", () => {
          syncCurrentEditorTabToProfile();
          runQuickSshDetect(readEditorProxy(), sshDetectBtn, $("ed-ssh-detected"), (reused) => {
            if (state.editor && state.editor.profile) {
              state.editor.profile.network_and_proxy.proxy = reused;
              state.editor.tab = "general";
            }
            renderEditorModal();
            toast(`Reused ${reused.protocol.toUpperCase()} :${reused.port} into form`, false);
          });
        });
      }

      const sshDeployBtn = $("ed-btn-ssh-deploy");
      if (sshDeployBtn) {
        sshDeployBtn.addEventListener("click", () => {
          syncCurrentEditorTabToProfile();
          const sshDraft = readEditorProxy();
          openSshProxyWizard(
            sshDraft,
            () => renderEditorModal(),
            (deployed) => {
              if (state.editor && state.editor.profile) {
                state.editor.profile.network_and_proxy.proxy = deployed;
                state.editor.tab = "general";
              }
              renderEditorModal();
              toast(`Proxy ${deployed.protocol.toUpperCase()} :${deployed.port} filled into form`, false);
            }
          );
        });
      }
    }

    const bModeSel = $("ed-browser-mode");
    if (bModeSel) {
      bModeSel.addEventListener("change", (e) => {
        const kvSel = $("ed-kernel-version");
        if (kvSel) {
          kvSel.disabled = e.target.value === "system_chrome";
          if (kvSel.disabled) kvSel.value = "";
        }
      });
    }

    $("ed-provider").addEventListener("change", (e) => {
      syncCurrentEditorTabToProfile();
      ed.provider = e.target.value;
      renderEditorModal();
    });

    const presetSel = $("ed-preset");
    if (presetSel) {
      presetSel.addEventListener("change", async (e) => {
        syncCurrentEditorTabToProfile();
        ed.presetId = e.target.value;
        await triggerGenerateInEditor();
      });
    }
    const osHint = $("ed-target-os-hint");
    if (osHint) {
      osHint.addEventListener("change", (e) => {
        ed.targetOsHint = e.target.value;
      });
    }

    $("ed-btn-gen").addEventListener("click", async () => {
      if (!syncCurrentEditorTabToProfile()) return;
      await triggerGenerateInEditor();
    });

    $("ed-btn-seed").addEventListener("click", async () => {
      if (!syncCurrentEditorTabToProfile()) return;
      try {
        const res = await api("/api/v1/fingerprint/seed", { method: "POST" });
        ed.profile.fingerprint_seed = res.fingerprint_seed;
        renderEditorModal();
      } catch (e) {
        toast(e.message, true);
      }
    });

    $("modal-body").querySelectorAll("[data-ed-tab]").forEach((btn) => {
      btn.addEventListener("click", () => {
        if (!syncCurrentEditorTabToProfile()) return;
        ed.tab = btn.getAttribute("data-ed-tab");
        renderEditorModal();
      });
    });

    $("m-cancel").addEventListener("click", closeModal);
    $("ed-submit").addEventListener("click", submitEditorModal);
  }

  async function triggerGenerateInEditor() {
    const ed = state.editor;
    if (!ed) return;
    const btn = $("ed-btn-gen");
    if (btn) btn.disabled = true;
    try {
      const res = await api("/api/v1/fingerprint/generate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          provider: ed.provider,
          preset_id: ed.provider === "preset_pool" ? ed.presetId : "",
          target_os: ed.provider === "preset_pool" ? "" : ed.targetOsHint,
        }),
      });
      const prev = ed.profile;
      const gen = res.profile;
      gen.browser_mode = prev.browser_mode || "inherit";
      gen.kernel_version = prev.kernel_version || "";
      if (!ed.isCreate) {
        gen.profile_id = prev.profile_id;
        gen.storage = prev.storage;
        gen.created_at = prev.created_at;
      }
      if (prev.name) gen.name = prev.name;
      if (prev.group) gen.group = prev.group;
      if (prev.tags && prev.tags.length) gen.tags = prev.tags;
      if (prev.notes) gen.notes = prev.notes;
      if (prev.network_and_proxy?.proxy?.enabled) gen.network_and_proxy.proxy = prev.network_and_proxy.proxy;
      gen.extension_preset = prev.extension_preset;
      gen.automation = prev.automation;
      ed.profile = gen;
      toast("Fingerprint generated and populated", false);
      renderEditorModal();
    } catch (e) {
      toast(e.message, true);
    } finally {
      if (btn) btn.disabled = false;
    }
  }

  async function submitEditorModal() {
    const ed = state.editor;
    if (!ed) return;
    if (!syncCurrentEditorTabToProfile()) return;
    const p = ed.profile;
    try {
      if (ed.isCreate) {
        const res = await api("/api/v1/profiles", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(p),
        });
        state.selectedId = res.profile.profile_id;
        toast(`Created: ${res.profile.name}`, false);
      } else {
        const res = await api(`/api/v1/profiles/${encodeURIComponent(p.profile_id)}`, {
          method: "PUT",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(p),
        });
        toast(`Saved: ${res.profile.name}`, false);
      }
      closeModal();
      await refreshData(true);
    } catch (e) {
      if (e.data && e.data.validation) {
        openAuditModal(`Blocked — ${p.name}`, e.data.validation);
      }
      toast(e.message, true);
    }
  }

  /* ==================== EVENT WIRING ==================== */
  function wireEvents() {
    $("select-locale").addEventListener("change", async (e) => {
      state.locale = e.target.value;
      renderAll();
      try {
        await api("/api/v1/settings", {
          method: "PUT",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ locale: state.locale }),
        });
      } catch (_) {}
    });

    $("btn-open-settings").addEventListener("click", openSettingsModal);
    $("btn-open-about").addEventListener("click", openAboutModal);
    $("app-version-badge").addEventListener("click", openAboutModal);
    $("badge-update-avail").addEventListener("click", () => {
      openHotUpdateModal();
    });
    $("btn-chromium-status").addEventListener("click", openSettingsModal);
    $("btn-refresh").addEventListener("click", () => refreshData(false));
    $("btn-stop-all").addEventListener("click", stopAllProfiles);
    $("btn-import-zip").addEventListener("click", importZip);
    $("btn-new-profile").addEventListener("click", openCreateProfileModal);

    // Mobile-native FAB & Bottom Navigation wiring
    const mobFab = $("mob-fab-new");
    if (mobFab) mobFab.addEventListener("click", openCreateProfileModal);
    const setMobActive = (activeId) => {
      ["mob-tab-all", "mob-tab-running", "mob-tab-groups", "mob-tab-settings"].forEach((id) => {
        const el = $(id);
        if (el) el.classList.toggle("active", id === activeId);
      });
    };
    const mobAll = $("mob-tab-all");
    if (mobAll) {
      mobAll.addEventListener("click", () => {
        state.filterGroup = "";
        state.onlyRunning = false;
        state.sidebarOpen = false;
        state.inspectorOpen = false;
        setMobActive("mob-tab-all");
        renderSidebar();
        renderProfileList();
        renderInspector();
      });
    }
    const mobRun = $("mob-tab-running");
    if (mobRun) {
      mobRun.addEventListener("click", () => {
        state.filterGroup = "";
        state.onlyRunning = true;
        state.sidebarOpen = false;
        state.inspectorOpen = false;
        setMobActive("mob-tab-running");
        renderSidebar();
        renderProfileList();
        renderInspector();
      });
    }
    const mobGroups = $("mob-tab-groups");
    if (mobGroups) {
      mobGroups.addEventListener("click", () => {
        state.sidebarOpen = !state.sidebarOpen;
        setMobActive(state.sidebarOpen ? "mob-tab-groups" : "mob-tab-all");
        renderSidebar();
      });
    }
    const mobSettings = $("mob-tab-settings");
    if (mobSettings) {
      mobSettings.addEventListener("click", () => {
        state.sidebarOpen = false;
        renderSidebar();
        openSettingsModal();
      });
    }

    $("btn-toggle-sidebar").addEventListener("click", () => {
      state.sidebarOpen = !state.sidebarOpen;
      renderSidebar();
    });
    $("nav-expand-groups").addEventListener("click", () => {
      state.sidebarOpen = true;
      renderSidebar();
    });

    $("nav-all").addEventListener("click", () => {
      state.runningOnly = false;
      state.filterGroup = null;
      renderAll();
    });
    $("nav-running").addEventListener("click", () => {
      state.runningOnly = true;
      state.filterGroup = null;
      renderAll();
    });

    $("input-search").addEventListener("input", (e) => {
      state.searchQuery = e.target.value;
      renderProfileList();
    });

    document.querySelectorAll("[data-insp-tab]").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.inspTab = btn.getAttribute("data-insp-tab");
        renderInspector();
      });
    });

    $("btn-insp-edit").addEventListener("click", () => {
      const it = getSelectedItem();
      if (it) openProfileEditorModal(it.profile, false);
    });
    $("btn-insp-close").addEventListener("click", () => {
      state.inspectorOpen = false;
      renderProfileList();
      renderInspector();
    });

    $("chk-select-all").addEventListener("change", (e) => {
      const filtered = getFilteredItems();
      if (e.target.checked) {
        filtered.forEach((x) => state.selectedIds.add(x.profile.profile_id));
      } else {
        filtered.forEach((x) => state.selectedIds.delete(x.profile.profile_id));
      }
      renderProfileList();
    });
    $("btn-clear-select").addEventListener("click", () => {
      state.selectedIds.clear();
      renderProfileList();
    });
    $("btn-batch-export").addEventListener("click", exportBatchZip);
    $("btn-batch-proxy").addEventListener("click", openBatchProxyModal);
    $("btn-batch-delete").addEventListener("click", openBatchDeleteModal);
    $("btn-net-preflight").addEventListener("click", () => runPreflightFor(getSelectedItem()));
    $("btn-tool-preflight").addEventListener("click", () => runPreflightFor(getSelectedItem()));
    $("btn-foot-preflight").addEventListener("click", () => runPreflightFor(getSelectedItem()));
    $("btn-tool-audit").addEventListener("click", () => runAuditFor(getSelectedItem()));
    $("btn-foot-audit").addEventListener("click", () => runAuditFor(getSelectedItem()));
    $("btn-tool-cookies").addEventListener("click", () => openCookiesModal(getSelectedItem()));
    $("btn-tool-automation").addEventListener("click", () => openAutomationModal(getSelectedItem()));
    $("btn-tool-clone").addEventListener("click", () => cloneProfile(getSelectedItem()));
    $("btn-tool-export").addEventListener("click", () => exportZip(getSelectedItem()));
    $("btn-foot-delete").addEventListener("click", () => openDeleteModal(getSelectedItem()));

    $("modal-close").addEventListener("click", closeModal);
    const modalDlg = $("modal-dialog");
    modalDlg.addEventListener("close", () => {
      modalDlg.returnValue = "";
      state.editor = null;
      state.activeModal = null;
    });
    if (!("closedBy" in HTMLDialogElement.prototype)) {
      let pressedOutside = false;
      const isOutside = (e) => {
        const r = modalDlg.getBoundingClientRect();
        return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
      };
      modalDlg.addEventListener("pointerdown", (e) => { pressedOutside = isOutside(e); });
      modalDlg.addEventListener("pointerup", (e) => { if (pressedOutside && isOutside(e)) closeModal(); });
    }

    $("fallback-zip-input").addEventListener("change", async (e) => {
      const file = e.target.files?.[0];
      if (!file) return;
      try {
        const buf = await file.arrayBuffer();
        const res = await api("/api/v1/profiles/import", {
          method: "POST",
          headers: { "Content-Type": "application/zip" },
          body: buf,
        });
        const cnt = res.count || (res.profiles ? res.profiles.length : 1);
        if (res.profile) state.selectedId = res.profile.profile_id;
        toast(cnt > 1 ? `Imported ${cnt} profiles` : `Imported: ${res.profile?.name || file.name}`, false);
        await refreshData(true);
      } catch (err) {
        toast(err.message, true);
      } finally {
        e.target.value = "";
      }
    });
  }

  async function boot() {
    wireEvents();
    try {
      const [h, presetsRes, listRes, kernelsRes] = await Promise.all([
        api("/api/v1/health"),
        api("/api/v1/presets"),
        api("/api/v1/profiles"),
        api("/api/v1/chromium/kernels").catch(() => ({ kernels: [] })),
      ]);
      state.health = h;
      state.locale = h.locale || "en-US";
      state.presets = presetsRes.presets || [];
      state.kernels = kernelsRes.kernels || [];
      state.profiles = listRes.items || [];
      renderAll();
      // 后台静默检查 GitHub 最新版本，若有新版本自动在左上角版本号旁提示升级
      checkForAppUpdate(false);
    } catch (e) {
      toast("Failed to connect to KuroMask local API: " + e.message, true);
    }

    setInterval(() => refreshData(true), 2500);
  }

  boot();
})();
