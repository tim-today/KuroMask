use crate::config::{generate_hex_seed, ProfileConfig};
use crate::fingerprint::validator::ValidationReport;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorTab {
    GeneralProxy,
    OsUa,
    HwScreen,
    GraphicsAudioFonts,
    LocaleGeoWebrtc,
    RawJson,
}

/// 统一完整指纹编辑器状态，同时复用于“新建环境（生成后微调）”与“编辑现有环境”。
#[derive(Debug, Clone)]
pub struct ProfileEditorState {
    pub is_create: bool,
    pub tab: EditorTab,
    // 新建模式的生成器控制项
    pub provider: String,
    pub preset_id: String,
    pub target_os_hint: String,
    pub generating: bool,

    // 完整 Profile 配置对象
    pub profile: ProfileConfig,

    // 字符串编辑缓冲区（支持逗号分隔列表与数值安全输入）
    pub tags_text: String,
    pub proxy_port_text: String,
    pub cores_text: String,
    pub memory_text: String,
    pub touch_points_text: String,
    pub screen_w_text: String,
    pub screen_h_text: String,
    pub avail_w_text: String,
    pub avail_h_text: String,
    pub avail_left_text: String,
    pub avail_top_text: String,
    pub win_w_text: String,
    pub win_h_text: String,
    pub color_depth_text: String,
    pub dpr_text: String,
    pub canvas_lsb_text: String,
    pub webgl_max_tex_text: String,
    pub audio_rate_text: String,
    pub audio_ch_text: String,
    pub audio_eps_text: String,
    pub allowed_fonts_text: String,
    pub cjk_fonts_text: String,
    pub text_jitter_text: String,
    pub nav_languages_text: String,
    pub geo_lat_text: String,
    pub geo_lon_text: String,
    pub geo_acc_text: String,
    pub raw_json: String,
}

impl ProfileEditorState {
    pub fn from_profile(p: ProfileConfig, is_create: bool) -> Self {
        let mut st = Self {
            is_create,
            tab: EditorTab::GeneralProxy,
            provider: if p.fingerprint_source.mode.is_empty() {
                "preset_pool".to_string()
            } else {
                p.fingerprint_source.mode.clone()
            },
            preset_id: p.fingerprint_source.preset_id.clone(),
            target_os_hint: p.os_and_ua.target_os.clone(),
            generating: false,
            profile: p,
            tags_text: String::new(),
            proxy_port_text: String::new(),
            cores_text: String::new(),
            memory_text: String::new(),
            touch_points_text: String::new(),
            screen_w_text: String::new(),
            screen_h_text: String::new(),
            avail_w_text: String::new(),
            avail_h_text: String::new(),
            avail_left_text: String::new(),
            avail_top_text: String::new(),
            win_w_text: String::new(),
            win_h_text: String::new(),
            color_depth_text: String::new(),
            dpr_text: String::new(),
            canvas_lsb_text: String::new(),
            webgl_max_tex_text: String::new(),
            audio_rate_text: String::new(),
            audio_ch_text: String::new(),
            audio_eps_text: String::new(),
            allowed_fonts_text: String::new(),
            cjk_fonts_text: String::new(),
            text_jitter_text: String::new(),
            nav_languages_text: String::new(),
            geo_lat_text: String::new(),
            geo_lon_text: String::new(),
            geo_acc_text: String::new(),
            raw_json: String::new(),
        };
        st.sync_profile_to_buffers();
        st
    }

    /// 用新生成的指纹替换当前指纹属性，同时保留用户已输入的名称/分组/标签/备注/代理/扩展/自动化设置。
    pub fn apply_generated_fingerprint(&mut self, mut generated: ProfileConfig) {
        self.sync_buffers_to_profile();
        if !self.profile.name.trim().is_empty() {
            generated.name = self.profile.name.clone();
        }
        if !self.profile.group.trim().is_empty() {
            generated.group = self.profile.group.clone();
        }
        if !self.profile.tags.is_empty() {
            generated.tags = self.profile.tags.clone();
        }
        if !self.profile.notes.is_empty() {
            generated.notes = self.profile.notes.clone();
        }
        if self.profile.network_and_proxy.proxy.enabled {
            generated.network_and_proxy.proxy = self.profile.network_and_proxy.proxy.clone();
        }
        generated.extension_preset = self.profile.extension_preset.clone();
        generated.automation = self.profile.automation.clone();
        self.profile = generated;
        self.generating = false;
        self.sync_profile_to_buffers();
    }

    pub fn regenerate_seed(&mut self) {
        self.profile.fingerprint_seed = generate_hex_seed();
        self.raw_json = serde_json::to_string_pretty(&self.profile).unwrap_or_default();
    }

    pub fn sync_profile_to_buffers(&mut self) {
        let p = &self.profile;
        self.tags_text = p.tags.join(", ");
        self.proxy_port_text = if p.network_and_proxy.proxy.port > 0 {
            p.network_and_proxy.proxy.port.to_string()
        } else {
            String::new()
        };
        self.cores_text = p.hardware.hardware_concurrency.to_string();
        self.memory_text = format!("{}", p.hardware.device_memory);
        self.touch_points_text = p.hardware.max_touch_points.to_string();
        self.screen_w_text = p.screen.width.to_string();
        self.screen_h_text = p.screen.height.to_string();
        self.avail_w_text = p.screen.avail_width.to_string();
        self.avail_h_text = p.screen.avail_height.to_string();
        self.avail_left_text = p.screen.avail_left.to_string();
        self.avail_top_text = p.screen.avail_top.to_string();
        self.win_w_text = p.screen.initial_window_width.to_string();
        self.win_h_text = p.screen.initial_window_height.to_string();
        self.color_depth_text = p.screen.color_depth.to_string();
        self.dpr_text = format!("{}", p.screen.device_scale_factor);
        self.canvas_lsb_text = p.graphics.canvas.lsb_noise_amplitude.to_string();
        self.webgl_max_tex_text = p
            .graphics
            .webgl
            .max_texture_size
            .unwrap_or(16384)
            .to_string();
        self.audio_rate_text = p.audio.sample_rate.to_string();
        self.audio_ch_text = p.audio.channel_count.to_string();
        self.audio_eps_text = format!("{}", p.audio.noise_epsilon);
        self.allowed_fonts_text = p.fonts.allowed_fonts.join(", ");
        self.cjk_fonts_text = p
            .fonts
            .host_cjk_fallback_policy
            .preserved_cjk_fonts
            .join(", ");
        self.text_jitter_text = format!("{}", p.fonts.text_metrics_subpixel_jitter);
        self.nav_languages_text = p.network_and_proxy.locale_and_timezone.languages.join(", ");
        self.geo_lat_text = format!("{}", p.network_and_proxy.geolocation.latitude);
        self.geo_lon_text = format!("{}", p.network_and_proxy.geolocation.longitude);
        self.geo_acc_text = format!("{}", p.network_and_proxy.geolocation.accuracy);
        self.raw_json = serde_json::to_string_pretty(p).unwrap_or_default();
    }

    pub fn sync_buffers_to_profile(&mut self) {
        let p = &mut self.profile;
        p.tags = split_csv(&self.tags_text);
        p.network_and_proxy.proxy.port = self.proxy_port_text.trim().parse().unwrap_or(0);
        p.network_and_proxy.proxy.enabled = p.network_and_proxy.proxy.protocol != "direct";

        // 同步 OS/Client Hints 架构与位数
        p.os_and_ua.client_hints.architecture = p.os_and_ua.arch.clone();
        p.os_and_ua.client_hints.bitness = p.os_and_ua.bitness.clone();
        // 自动同步 BrowserVersion 主版本到 Client Hints brands
        if let Some(major) = p.os_and_ua.browser_version.split('.').next() {
            if !major.is_empty() {
                for b in &mut p.os_and_ua.client_hints.brands {
                    if b.brand.contains("Chrom") {
                        b.version = major.to_string();
                    }
                }
                for b in &mut p.os_and_ua.client_hints.full_version_list {
                    if b.brand.contains("Chrom") {
                        b.version = p.os_and_ua.browser_version.clone();
                    }
                }
            }
        }

        if let Ok(v) = self.cores_text.trim().parse() {
            p.hardware.hardware_concurrency = v;
        }
        if let Ok(v) = self.memory_text.trim().parse() {
            p.hardware.device_memory = v;
        }
        if let Ok(v) = self.touch_points_text.trim().parse() {
            p.hardware.max_touch_points = v;
        }
        if let Ok(v) = self.screen_w_text.trim().parse() {
            p.screen.width = v;
        }
        if let Ok(v) = self.screen_h_text.trim().parse() {
            p.screen.height = v;
        }
        if let Ok(v) = self.avail_w_text.trim().parse() {
            p.screen.avail_width = v;
        }
        if let Ok(v) = self.avail_h_text.trim().parse() {
            p.screen.avail_height = v;
        }
        if let Ok(v) = self.avail_left_text.trim().parse() {
            p.screen.avail_left = v;
        }
        if let Ok(v) = self.avail_top_text.trim().parse() {
            p.screen.avail_top = v;
        }
        if let Ok(v) = self.win_w_text.trim().parse() {
            p.screen.initial_window_width = v;
        }
        if let Ok(v) = self.win_h_text.trim().parse() {
            p.screen.initial_window_height = v;
        }
        if let Ok(v) = self.color_depth_text.trim().parse() {
            p.screen.color_depth = v;
            p.screen.pixel_depth = v;
        }
        if let Ok(v) = self.dpr_text.trim().parse() {
            p.screen.device_scale_factor = v;
        }
        if let Ok(v) = self.canvas_lsb_text.trim().parse() {
            p.graphics.canvas.lsb_noise_amplitude = v;
        }
        if let Ok(v) = self.webgl_max_tex_text.trim().parse() {
            p.graphics.webgl.max_texture_size = Some(v);
        }
        if let Ok(v) = self.audio_rate_text.trim().parse() {
            p.audio.sample_rate = v;
        }
        if let Ok(v) = self.audio_ch_text.trim().parse() {
            p.audio.channel_count = v;
        }
        if let Ok(v) = self.audio_eps_text.trim().parse() {
            p.audio.noise_epsilon = v;
        }
        let fonts = split_csv(&self.allowed_fonts_text);
        if !fonts.is_empty() {
            p.fonts.allowed_fonts = fonts;
        }
        let cjk = split_csv(&self.cjk_fonts_text);
        if !cjk.is_empty() {
            p.fonts.host_cjk_fallback_policy.preserved_cjk_fonts = cjk;
        }
        if let Ok(v) = self.text_jitter_text.trim().parse() {
            p.fonts.text_metrics_subpixel_jitter = v;
        }
        let langs = split_csv(&self.nav_languages_text);
        if !langs.is_empty() {
            p.network_and_proxy.locale_and_timezone.languages = langs;
        }
        if let Ok(v) = self.geo_lat_text.trim().parse() {
            p.network_and_proxy.geolocation.latitude = v;
        }
        if let Ok(v) = self.geo_lon_text.trim().parse() {
            p.network_and_proxy.geolocation.longitude = v;
        }
        if let Ok(v) = self.geo_acc_text.trim().parse() {
            p.network_and_proxy.geolocation.accuracy = v;
        }
    }

    pub fn finalize_profile(&mut self) -> Result<ProfileConfig, String> {
        if self.tab == EditorTab::RawJson {
            serde_json::from_str(&self.raw_json).map_err(|e| format!("Invalid JSON: {}", e))
        } else {
            self.sync_buffers_to_profile();
            Ok(self.profile.clone())
        }
    }
}

fn split_csv(s: &str) -> Vec<String> {
    s.split(',')
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect()
}

#[derive(Debug, Clone)]
pub struct CookiesDraft {
    pub profile_id: String,
    pub profile_name: String,
    pub format: String,
    pub replace: bool,
    pub content: String,
}

#[derive(Debug, Clone)]
pub struct AutomationDraft {
    pub profile_id: String,
    pub profile_name: String,
    pub cdp_endpoint: String,
    pub engine: String,
    pub action: String,
    pub url: String,
    pub output: String,
    pub running: bool,
}

#[derive(Debug, Clone)]
pub struct SettingsDraft {
    pub chromium_path: String,
    pub listen_addr: String,
    pub data_dir: String,
}

#[derive(Debug, Clone)]
pub enum ActiveModal {
    None,
    Editor(Box<ProfileEditorState>),
    Cookies(CookiesDraft),
    Validation { title: String, report: ValidationReport },
    Automation(AutomationDraft),
    Settings(SettingsDraft),
    ConfirmDelete { profile_id: String, profile_name: String },
}
