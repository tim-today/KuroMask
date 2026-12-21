use axum::body::Body;
use axum::http::{Request, StatusCode};
use base64::Engine;
use kuromask::api::{build_router, AppState};
use kuromask::automation::{AutomationController, RunRequest};
use kuromask::config::{AppConfig, ProfileConfig, ProxyConfig};
use kuromask::extension::ExtensionManager;
use kuromask::fingerprint::validator::{validate, Severity, ValidationContext};
use kuromask::fingerprint::{GenerateOptions, Registry};
use kuromask::i18n::{tr, Locale};
use kuromask::platform::locks::clean_chromium_locks;
use kuromask::platform::new_adapter;
use kuromask::proxy::bridge::dial_upstream;
use kuromask::proxy::{apply_preflight_to_profile, run_preflight, ProxyBridge};
use kuromask::runtime::launcher::build_launch_plan;
use kuromask::runtime::{RuntimeManager, SessionStatus};
use kuromask::storage::cookies::{
    format_netscape_cookies, parse_cookie_editor_json, parse_netscape_cookies,
};
use kuromask::storage::Store;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, RwLock};
use tempfile::tempdir;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;
use tower::ServiceExt;

#[test]
fn test_i18n_locales_clean() {
    for loc in Locale::ALL {
        let t = tr(loc);
        assert!(!t.app_title.is_empty());
        assert!(!t.app_subtitle.is_empty());
        assert!(!t.app_title.contains("养号"));
        assert!(!t.app_subtitle.contains("养号"));
    }
    assert_eq!(Locale::from_code("en-US"), Locale::EnUs);
    assert_eq!(Locale::from_code("ja-JP"), Locale::JaJp);
    assert_eq!(Locale::from_code("zh-CN"), Locale::ZhCn);
    assert_eq!(Locale::from_code(""), Locale::EnUs);
    let def_cfg = AppConfig::default_with_dir(std::path::PathBuf::from("/tmp/km_test"));
    assert_eq!(def_cfg.locale, "en-US");
}

#[tokio::test]
async fn test_validator_presets_and_external_providers() {
    let reg = Registry::new(None, None).unwrap();
    let host_cjk = vec!["PingFang SC".to_string(), "Hiragino Sans GB".to_string()];

    // Preset pool + R01~R16 checks
    let cfg = reg
        .generate(
            "preset_pool",
            &GenerateOptions {
                name: "US-Work-01".into(),
                preset_id: "macos14_m2_chrome131_1440x900".into(),
                host_os: "macos".into(),
                host_cjk_fonts: host_cjk.clone(),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let rep = validate(
        &cfg,
        &ValidationContext {
            host_os: "macos",
            host_cjk_fonts: &host_cjk,
            ..Default::default()
        },
    );
    assert!(rep.valid && !rep.blocked, "issues: {:?}", rep.issues);

    // R03: macOS Direct3D must block
    let mut bad_gpu = cfg.clone();
    bad_gpu.graphics.webgl.unmasked_renderer = "ANGLE (NVIDIA, Direct3D11 vs_5_0, D3D11)".into();
    let r = validate(
        &bad_gpu,
        &ValidationContext {
            host_os: "macos",
            host_cjk_fonts: &host_cjk,
            ..Default::default()
        },
    );
    assert!(r
        .issues
        .iter()
        .any(|i| i.rule_id == "R03" && i.severity == Severity::Block));

    // R08: Duplicate seed must block
    let mut seeds = HashMap::new();
    seeds.insert(cfg.fingerprint_seed.clone(), "km_other_001".to_string());
    let r = validate(
        &cfg,
        &ValidationContext {
            host_os: "macos",
            host_cjk_fonts: &host_cjk,
            existing_seeds: Some(&seeds),
            ..Default::default()
        },
    );
    assert!(r
        .issues
        .iter()
        .any(|i| i.rule_id == "R08" && i.severity == Severity::Block));

    // R14: Unexpected remote-debugging-port in manual mode must block
    let bad_args = vec!["--remote-debugging-port=9222".to_string()];
    let r = validate(
        &cfg,
        &ValidationContext {
            host_os: "macos",
            host_cjk_fonts: &host_cjk,
            launch_args: &bad_args,
            ..Default::default()
        },
    );
    assert!(r
        .issues
        .iter()
        .any(|i| i.rule_id == "R14" && i.severity == Severity::Block));

    // External providers (browserforge / fpgen)
    for mode in ["browserforge", "fpgen"] {
        for os_name in ["macos", "windows"] {
            let g = reg
                .generate(
                    mode,
                    &GenerateOptions {
                        target_os: os_name.into(),
                        host_os: "macos".into(),
                        host_cjk_fonts: host_cjk.clone(),
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            let vr = validate(
                &g,
                &ValidationContext {
                    host_os: "macos",
                    host_cjk_fonts: &host_cjk,
                    ..Default::default()
                },
            );
            assert!(
                vr.valid && !vr.blocked,
                "mode={mode} os={os_name} issues={:?}",
                vr.issues
            );
        }
    }
}

#[tokio::test]
async fn test_storage_clone_zip_cookies_and_locks() {
    let tmp = tempdir().unwrap();
    let store = Store::new(tmp.path().to_path_buf()).unwrap();
    let reg = Registry::new(None, None).unwrap();
    let cfg = reg
        .generate(
            "preset_pool",
            &GenerateOptions {
                name: "Workspace-A".into(),
                group: "Team-A".into(),
                host_os: "macos".into(),
                host_cjk_fonts: vec!["PingFang SC".into(), "Hiragino Sans GB".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let created = store.create(&cfg).unwrap();
    let ud = store.resolve_user_data_dir(&created).unwrap();
    std::fs::write(ud.join("Preferences"), r#"{"ok":true}"#).unwrap();
    std::fs::write(ud.join("SingletonLock"), "stale").unwrap();

    let cleaned = clean_chromium_locks(&ud).unwrap();
    assert_eq!(cleaned, vec!["SingletonLock".to_string()]);

    let cloned = store.clone_profile(&created.profile_id, Some("Workspace-B")).unwrap();
    assert_ne!(cloned.profile_id, created.profile_id);
    assert_ne!(cloned.fingerprint_seed, created.fingerprint_seed);
    assert_ne!(cloned.storage.user_data_dir_rel, created.storage.user_data_dir_rel);

    // Cookies roundtrip
    let sample = r#"[{"domain":".example.com","name":"sid","value":"v123","path":"/","secure":true,"httpOnly":true,"hostOnly":false,"expirationDate":1893456000}]"#;
    let parsed = parse_cookie_editor_json(sample).unwrap();
    let ns = format_netscape_cookies(&parsed);
    let reparsed = parse_netscape_cookies(&ns).unwrap();
    assert_eq!(reparsed.len(), 1);
    assert!(reparsed[0].http_only);
    assert_eq!(reparsed[0].value, "v123");
    assert_eq!(
        store
            .save_profile_cookies(&created.profile_id, reparsed, true)
            .unwrap(),
        1
    );

    // ZIP backup export & import
    let zip_bytes = store.export_zip_bytes(&created.profile_id).unwrap();
    let imported = store.import_zip_bytes(&zip_bytes, true).unwrap();
    assert_ne!(imported.profile_id, created.profile_id);
    assert_ne!(imported.fingerprint_seed, created.fingerprint_seed);
    let imp_ud = store.resolve_user_data_dir(&imported).unwrap();
    assert!(imp_ud.join("Preferences").is_file());
}

#[tokio::test]
async fn test_launcher_purity_and_automation_guard() {
    let reg = Registry::new(None, None).unwrap();
    let mut cfg = reg
        .generate(
            "preset_pool",
            &GenerateOptions {
                name: "Manual-Profile".into(),
                host_os: "macos".into(),
                host_cjk_fonts: vec!["PingFang SC".into(), "Hiragino Sans GB".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    cfg.network_and_proxy.proxy.enabled = true;
    cfg.network_and_proxy.proxy.protocol = "socks5".into();
    cfg.network_and_proxy.proxy.host = "10.0.0.1".into();
    cfg.network_and_proxy.proxy.port = 1080;

    let plan = build_launch_plan(
        &cfg,
        Path::new("/tmp/ud"),
        Path::new("/tmp/fp.json"),
        Some("127.0.0.1:41234"),
        &[Path::new("/tmp/ext").to_path_buf()],
    )
    .unwrap();
    assert_eq!(plan.cdp_port, 0);
    let joined = plan.args.join(" ");
    assert!(!joined.contains("--remote-debugging"));
    assert!(!joined.contains("--enable-automation"));
    assert!(joined.contains("--proxy-server=http://127.0.0.1:41234"));
    assert!(!joined.contains("--host-resolver-rules="));

    // Guard check
    let auto_ctl = AutomationController::new(None);
    assert_eq!(auto_ctl.list_engines().len(), 3);
    let res = auto_ctl
        .run(
            &cfg,
            &SessionStatus {
                profile_id: cfg.profile_id.clone(),
                running: true,
                starting: false,
                pid: Some(1234),
                started_at: String::new(),
                proxy_bridge_addr: String::new(),
                launch_proxy: String::new(),
                launch_engine: String::new(),
                launch_kernel_version: String::new(),
                launch_storage: String::new(),
                automation_mode: false,
                automation_engine: String::new(),
                cdp_port: Some(9222),
                cdp_endpoint: String::new(),
                cleaned_locks: vec![],
                preflight: None,
                validation: None,
            },
            &RunRequest::default(),
        )
        .await;
    assert!(res.is_err());

    cfg.automation.enabled = true;
    let auto_plan = build_launch_plan(
        &cfg,
        Path::new("/tmp/ud"),
        Path::new("/tmp/fp.json"),
        None,
        &[],
    )
    .unwrap();
    assert!(auto_plan.cdp_port > 0);
    assert!(auto_plan
        .args
        .iter()
        .any(|a| a == "--remote-debugging-address=127.0.0.1"));

    // Verify locale launch args never inject stray positional URL arguments like "(en-US)"
    let adapter = new_adapter();
    let mut probe_cmd = std::process::Command::new("chromium");
    adapter.apply_locale_launch_args(&mut probe_cmd, "en-US");
    let extra_args: Vec<String> = probe_cmd
        .get_args()
        .map(|s| s.to_string_lossy().to_string())
        .collect();
    assert!(
        extra_args.is_empty(),
        "apply_locale_launch_args must not inject positional args that Chromium opens as URLs: {:?}",
        extra_args
    );

    // Verify Default/Preferences & Local State locale sync preserves existing keys and writes ja-JP
    let tmp = tempdir().unwrap();
    let def_dir = tmp.path().join("Default");
    std::fs::create_dir_all(&def_dir).unwrap();
    std::fs::write(def_dir.join("Preferences"), r#"{"bookmark_bar":{"show_on_all_tabs":true}}"#).unwrap();
    cfg.network_and_proxy.locale_and_timezone.intl_locale = "ja-JP".into();
    cfg.network_and_proxy.locale_and_timezone.languages = vec!["ja-JP".into(), "ja".into(), "en-US".into()];
    kuromask::runtime::launcher::sync_chromium_preferences_locale(tmp.path(), &cfg).unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(def_dir.join("Preferences")).unwrap()).unwrap();
    assert_eq!(saved["intl"]["accept_languages"], "ja-JP,ja,en-US");
    assert_eq!(saved["bookmark_bar"]["show_on_all_tabs"], true);
}

#[tokio::test]
async fn test_zero_mitm_bridge_socks5_http_and_preflight() {
    // Local Echo target
    let echo_ln = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let echo_addr = echo_ln.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = echo_ln.accept().await {
            tokio::spawn(async move {
                let mut buf = [0u8; 1024];
                if let Ok(n) = s.read(&mut buf).await {
                    let _ = s.write_all(&buf[..n]).await;
                }
            });
        }
    });

    // Mock upstream authenticated HTTP CONNECT proxy
    let http_up = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let http_up_addr = http_up.local_addr().unwrap();
    let want_auth = format!(
        "Basic {}",
        base64::engine::general_purpose::STANDARD.encode("u1:p1")
    );
    tokio::spawn(async move {
        while let Ok((s, _)) = http_up.accept().await {
            let want = want_auth.clone();
            tokio::spawn(async move {
                let mut br = BufReader::new(s);
                let mut line = String::new();
                if br.read_line(&mut line).await.unwrap_or(0) == 0 {
                    return;
                }
                let target = line.split_whitespace().nth(1).unwrap_or("").to_string();
                let mut authed = false;
                loop {
                    let mut h = String::new();
                    let n = br.read_line(&mut h).await.unwrap_or(0);
                    if n == 0 || h == "\r\n" || h == "\n" {
                        break;
                    }
                    if h.to_ascii_lowercase().starts_with("proxy-authorization:")
                        && h.contains(&want)
                    {
                        authed = true;
                    }
                }
                let mut c = br.into_inner();
                if !authed {
                    let _ = c
                        .write_all(b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n")
                        .await;
                    return;
                }
                if let Ok(mut dst) = tokio::net::TcpStream::connect(&target).await {
                    let _ = c
                        .write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")
                        .await;
                    let _ = tokio::io::copy_bidirectional(&mut c, &mut dst).await;
                }
            });
        }
    });

    // Bridge -> Authenticated HTTP CONNECT -> Echo
    let bridge = ProxyBridge::start(ProxyConfig {
        enabled: true,
        protocol: "http".into(),
        host: "127.0.0.1".into(),
        port: http_up_addr.port(),
        username: "u1".into(),
        password: "p1".into(),
        ssh_private_key_path: String::new(),
        tls_cert_sha256: String::new(),
        local_bridge_enabled: true,
        tls_mitm_forbidden: true,
        remote_dns: true,
    })
    .await
    .unwrap();

    // Connect as local no-auth SOCKS5 client (like Chromium)
    let mut stream = dial_upstream(
        &ProxyConfig {
            enabled: true,
            protocol: "socks5".into(),
            host: "127.0.0.1".into(),
            port: bridge.port(),
            username: String::new(),
            password: String::new(),
            ssh_private_key_path: String::new(),
            tls_cert_sha256: String::new(),
            local_bridge_enabled: true,
            tls_mitm_forbidden: true,
            remote_dns: true,
        },
        "127.0.0.1",
        echo_addr.port(),
    )
    .await
    .unwrap();

    stream.write_all(b"rust-zero-mitm").await.unwrap();
    let mut out = [0u8; 14];
    stream.read_exact(&mut out).await.unwrap();
    assert_eq!(&out, b"rust-zero-mitm");

    // Mock GeoIP preflight test
    let geo_ln = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let geo_addr = geo_ln.local_addr().unwrap();
    tokio::spawn(async move {
        if let Ok((mut s, _)) = geo_ln.accept().await {
            let mut req_buf = [0u8; 512];
            let _ = s.read(&mut req_buf).await;
            let body = r#"{"ip":"198.51.100.77","country":"JP","region":"Tokyo","city":"Minato","org":"NTT","timezone":"Asia/Tokyo","loc":"35.65,139.74"}"#;
            let resp = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = s.write_all(resp.as_bytes()).await;
        }
    });

    let mut pf = run_preflight(
        &ProxyConfig {
            enabled: false,
            protocol: "direct".into(),
            host: String::new(),
            port: 0,
            username: String::new(),
            password: String::new(),
            ssh_private_key_path: String::new(),
            tls_cert_sha256: String::new(),
            local_bridge_enabled: true,
            tls_mitm_forbidden: true,
            remote_dns: true,
        },
        &[format!("http://{}/json", geo_addr)],
        5,
    )
    .await
    .unwrap();
    assert_eq!(pf.exit_ip, "198.51.100.77");
    assert_eq!(pf.timezone, "Asia/Tokyo");

    let reg = Registry::new(None, None).unwrap();
    let mut cfg = reg
        .generate("preset_pool", &GenerateOptions::default())
        .await
        .unwrap();
    apply_preflight_to_profile(&mut cfg, &mut pf);
    assert_eq!(cfg.network_and_proxy.locale_and_timezone.timezone, "Asia/Tokyo");
    assert_eq!(cfg.network_and_proxy.webrtc.spoofed_public_ip, "198.51.100.77");
}

#[tokio::test]
async fn test_l1_rest_api_flow() {
    let tmp = tempdir().unwrap();
    let data_dir = tmp.path().to_path_buf();
    let adapter: Arc<dyn kuromask::platform::PlatformAdapter> = Arc::from(new_adapter());
    let app_cfg = Arc::new(RwLock::new(AppConfig::default_with_dir(data_dir.clone())));
    let store = Arc::new(Store::new(data_dir.clone()).unwrap());
    let ext_mgr = Arc::new(ExtensionManager::new(data_dir.clone()).unwrap());
    let fp_reg = Arc::new(Registry::new(None, None).unwrap());
    let auto_ctl = Arc::new(AutomationController::new(None));
    let rt_mgr = Arc::new(RuntimeManager::new(
        Arc::clone(&app_cfg),
        Arc::clone(&adapter),
        Arc::clone(&store),
        Arc::clone(&ext_mgr),
    ));

    let app = build_router(AppState {
        app_cfg,
        adapter,
        store,
        fp_reg,
        rt_mgr,
        auto_ctl,
    });

    // 1. Health
    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/api/v1/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 2. Create Profile
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/profiles")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"provider":"preset_pool","preset_id":"macos14_m2_chrome131_1440x900","name":"Studio-US-01","group":"US"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let created: ProfileConfig = serde_json::from_value(v["profile"].clone()).unwrap();

    // 3. Automation run must be 403 while automation.enabled=false
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/profiles/{}/automation/run", created.profile_id))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"action":"probe_stealth"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 4. Validate
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/profiles/{}/validate", created.profile_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // A stopped browser must not cause a direct request to a diagnostic target.
    let response = app.clone().oneshot(
        Request::builder()
            .method("POST")
            .uri(format!("/api/v1/profiles/{}/test-google", created.profile_id))
            .body(Body::empty()).unwrap()
    ).await.unwrap();
    assert_eq!(response.status(), StatusCode::CONFLICT);

    // 5. Embedded Stitch UI & Settings routes
    for uri in ["/", "/assets/app.css", "/assets/app.js", "/assets/app_icon.png"] {
        let resp = app
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "failed URI: {uri}");
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        assert!(!bytes.is_empty());
        if !uri.ends_with(".png") {
            let txt = String::from_utf8_lossy(&bytes);
            assert!(!txt.contains("养号"));
            assert!(!txt.contains("cdn.tailwindcss.com"));
            assert!(!txt.contains("fonts.googleapis.com"));
        }
    }

    let resp = app
        .clone()
        .oneshot(Request::builder().uri("/api/v1/settings").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/chromium/install-progress")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let dl_body = axum::body::to_bytes(resp.into_body(), 1024 * 1024)
        .await
        .unwrap();
    let dl_val: serde_json::Value = serde_json::from_slice(&dl_body).unwrap();
    assert_eq!(dl_val["active"], false);
    assert_eq!(dl_val["stage"], "idle");

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/profiles/stop-all")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 6. Batch proxy update with SSH protocol + validation
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/profiles/batch-proxy")
                .header("content-type", "application/json")
                .body(Body::from(format!(
                    r#"{{"profile_ids":["{}"],"proxy":{{"enabled":true,"protocol":"ssh","host":"198.51.100.10","port":0,"username":"ubuntu","password":"","ssh_private_key_path":"~/.ssh/id_ed25519","local_bridge_enabled":false,"tls_mitm_forbidden":true,"remote_dns":false}}}}"#,
                    created.profile_id
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // 6b. Proxy test endpoint validation (missing host / missing SSH username -> 400)
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/proxy/test")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"enabled":true,"protocol":"socks5","host":"","port":10808,"username":"","password":"","ssh_private_key_path":"","local_bridge_enabled":true,"tls_mitm_forbidden":true,"remote_dns":true}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/proxy/test")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"enabled":true,"protocol":"ssh","host":"127.0.0.1","port":22,"username":"","password":"","ssh_private_key_path":"","local_bridge_enabled":true,"tls_mitm_forbidden":true,"remote_dns":true}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 6c. SSH one-click remote proxy deploy API validation & script builder
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/proxy/ssh-deploy")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"ssh":{"enabled":true,"protocol":"ssh","host":"127.0.0.1","port":22,"username":"","password":"","ssh_private_key_path":"","local_bridge_enabled":true,"tls_mitm_forbidden":true,"remote_dns":true},"target_protocol":"http"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    for protocol in ["http", "ftp"] {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/proxy/ssh-deploy")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        serde_json::json!({
                            "ssh": { "enabled": true, "protocol": "ssh", "host": "127.0.0.1",
                                     "port": 22, "username": "root" },
                            "target_protocol": protocol
                        }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    let deploy_script = kuromask::proxy::ssh_deploy::build_remote_deploy_script(
        "socks5",
        31280,
        "km_testuser",
        "StrongPass1234",
    );
    assert!(deploy_script.contains("REQ_PORT=\"31280\""));
    assert!(deploy_script.contains("PROTO=\"socks5\""));
    assert!(deploy_script.contains("kuromask-gost"));
    assert!(deploy_script.contains("kuromask-pyproxy.py"));
    assert!(deploy_script.contains("KM_DEPLOY_OK=1"));
    assert!(deploy_script.contains("is_port_listening"));

    let deploy_script_tls = kuromask::proxy::ssh_deploy::build_remote_deploy_script(
        "https",
        31281,
        "km_tlsuser",
        "StrongPass5678",
    );
    assert!(deploy_script_tls.contains("PROTO=\"http+tls\""));
    assert!(deploy_script_tls.contains("PY_B64=\"\""));
    assert!(deploy_script_tls.contains("HTTPS requires GOST"));
    assert!(deploy_script_tls.contains("StartLimitIntervalSec=0"));
    assert!(deploy_script_tls.contains("OOMScoreAdjust=-500"));
    assert!(deploy_script_tls.contains("kuromask-watchdog-"));
    assert!(deploy_script_tls.contains("@reboot"));

    let inspect_script =
        kuromask::proxy::ssh_deploy::build_remote_inspect_script(&[23456, 34567]);
    assert!(inspect_script.contains("KM_INSPECT_FREE_PORTS="));
    assert!(inspect_script.contains("KM_INSPECT_OK=1"));
    assert!(inspect_script.contains("existing-${EXT_ENGINE}"));
    assert!(inspect_script.contains("squid"));
    assert!(inspect_script.contains("3proxy"));

    let uninstall_script =
        kuromask::proxy::ssh_deploy::build_remote_uninstall_script(Some(31280), true);
    assert!(uninstall_script.contains("TARGET_PORT=\"31280\""));
    assert!(uninstall_script.contains("RM_BINS=\"1\""));
    assert!(uninstall_script.contains("kuromask-watchdog-"));
    assert!(uninstall_script.contains("kuromask-keepalive-"));
    assert!(uninstall_script.contains("KM_UNINSTALL_OK=1"));

    // 6d. SSH inspect & uninstall validation
    for uri in ["/api/v1/proxy/ssh-inspect", "/api/v1/proxy/ssh-uninstall"] {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(uri)
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"ssh":{"enabled":true,"protocol":"ssh","host":"","port":22,"username":"root","password":"","ssh_private_key_path":"","local_bridge_enabled":true,"tls_mitm_forbidden":true,"remote_dns":true}}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST, "failed URI: {uri}");
    }

    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/v1/profiles/{}", created.profile_id))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = axum::body::to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(v["profile"]["network_and_proxy"]["proxy"]["protocol"], "ssh");
    assert_eq!(v["profile"]["network_and_proxy"]["proxy"]["port"], 22);
    assert_eq!(v["profile"]["network_and_proxy"]["proxy"]["local_bridge_enabled"], true);
    assert_eq!(v["profile"]["network_and_proxy"]["proxy"]["remote_dns"], true);
    assert_eq!(v["validation"]["blocked"], false);
}

#[tokio::test]
async fn test_session_restore_prefs_and_bundle_migration() {
    let src_dir = tempdir().unwrap();
    let dst_dir = tempdir().unwrap();
    let src_store = Store::new(src_dir.path().to_path_buf()).unwrap();
    let dst_store = Store::new(dst_dir.path().to_path_buf()).unwrap();
    let reg = Registry::new(None, None).unwrap();

    let mut p1 = reg
        .generate(
            "preset_pool",
            &GenerateOptions {
                name: "Migrate-A".into(),
                preset_id: "macos14_m2_chrome131_1440x900".into(),
                host_os: "macos".into(),
                host_cjk_fonts: vec!["PingFang SC".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    p1.network_and_proxy.locale_and_timezone.intl_locale = "ja-JP".into();
    p1.network_and_proxy.locale_and_timezone.languages = vec!["ja-JP".into(), "ja".into()];
    let p1 = src_store.create(&p1).unwrap();

    let p2 = reg
        .generate(
            "preset_pool",
            &GenerateOptions {
                name: "Migrate-B".into(),
                preset_id: "win11_rtx3060_chrome131_1920x1080".into(),
                host_os: "macos".into(),
                host_cjk_fonts: vec!["PingFang SC".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let p2 = src_store.create(&p2).unwrap();

    // Verify Chromium Preferences writes session.restore_on_startup=1 and locale
    let ud1 = src_store.resolve_user_data_dir(&p1).unwrap();
    kuromask::runtime::launcher::sync_chromium_preferences_locale(&ud1, &p1).unwrap();
    let prefs_raw = std::fs::read_to_string(ud1.join("Default").join("Preferences")).unwrap();
    let prefs_val: serde_json::Value = serde_json::from_str(&prefs_raw).unwrap();
    assert_eq!(prefs_val["session"]["restore_on_startup"], 1);
    assert_eq!(prefs_val["intl"]["accept_languages"], "ja-JP,ja");

    // Simulate saved open tabs in Default/Sessions & verify --restore-last-session flag
    std::fs::create_dir_all(ud1.join("Default").join("Sessions")).unwrap();
    let plan_with_sess = build_launch_plan(&p1, &ud1, &src_dir.path().join("fp.json"), None, &[]).unwrap();
    assert!(plan_with_sess.args.iter().any(|a| a == "--restore-last-session"));
    assert!(plan_with_sess.args.iter().any(|a| a == "--disable-infobars"));
    std::fs::write(
        ud1.join("Default").join("Sessions").join("Session_1337"),
        b"saved-tab-state",
    )
    .unwrap();

    // Export multi-profile bundle ZIP and import into brand new machine store
    let bundle_bytes = src_store
        .export_bundle_zip_bytes(&[p1.profile_id.clone(), p2.profile_id.clone()])
        .unwrap();
    let imported = dst_store.import_zip_all_bytes(&bundle_bytes, false).unwrap();
    assert_eq!(imported.len(), 2);
    assert_eq!(imported[0].name, "Migrate-A");
    assert_eq!(imported[0].fingerprint_seed, p1.fingerprint_seed);
    assert_eq!(imported[1].name, "Migrate-B");
    let dst_ud1 = dst_store.resolve_user_data_dir(&imported[0]).unwrap();
    let restored_tab = std::fs::read(dst_ud1.join("Default").join("Sessions").join("Session_1337")).unwrap();
    assert_eq!(restored_tab, b"saved-tab-state");
}

#[tokio::test]
async fn test_fp_guard_extension_and_branded_chrome_detection() {
    let tmp = tempdir().unwrap();
    let ext_mgr = ExtensionManager::new(tmp.path().to_path_buf()).unwrap();
    let reg = Registry::new(None, None).unwrap();

    let cfg = reg
        .generate(
            "preset_pool",
            &GenerateOptions {
                name: "Win11-RTX-Test".into(),
                preset_id: "win11_rtx3060_chrome131_1920x1080".into(),
                host_os: "macos".into(),
                host_cjk_fonts: vec!["PingFang SC".into()],
                ..Default::default()
            },
        )
        .await
        .unwrap();

    let dirs = ext_mgr.prepare_profile_extensions(&cfg).unwrap();
    assert!(!dirs.is_empty());
    let fp_dir = &dirs[0];
    assert!(fp_dir.join("manifest.json").is_file());
    assert!(fp_dir.join("header_rules.json").is_file());
    assert!(fp_dir.join("fp_config.js").is_file());
    assert!(fp_dir.join("fp_inject.js").is_file());
    assert!(fp_dir.join("session_saver.js").is_file());

    let rules_raw = std::fs::read_to_string(fp_dir.join("header_rules.json")).unwrap();
    let rules: serde_json::Value = serde_json::from_str(&rules_raw).unwrap();
    let hdrs = rules[0]["action"]["requestHeaders"].as_array().unwrap();
    assert!(hdrs.iter().any(|h| h["header"] == "sec-ch-ua-platform" && h["value"] == "\"Windows\""));
    assert!(hdrs.iter().any(|h| h["header"] == "sec-ch-ua"));
    // Ensure high-entropy headers are NOT sprayed unsolicited onto cold requests (avoids BotGuard/CORS anomalies)
    assert!(!hdrs.iter().any(|h| h["header"] == "sec-ch-ua-wow64"));
    assert!(!hdrs.iter().any(|h| h["header"] == "sec-ch-ua-arch"));

    // Verify branded official Chrome native mode strips all automation/extension flags while keeping proxy isolation
    let mut native_cfg = cfg.clone();
    native_cfg.network_and_proxy.proxy.enabled = true;
    native_cfg.network_and_proxy.proxy.protocol = "https".into();
    native_cfg.network_and_proxy.proxy.host = "198.51.100.10".into();
    native_cfg.network_and_proxy.proxy.port = 31280;
    let native_plan = kuromask::runtime::launcher::build_launch_plan_for_binary(
        &native_cfg,
        Path::new("/tmp/ud_native"),
        Path::new("/tmp/fp.json"),
        Some("127.0.0.1:41234"),
        &[fp_dir.clone()],
        true,
    )
    .unwrap();
    assert!(!native_plan.args.iter().any(|a| a.starts_with("--load-extension")));
    assert!(!native_plan.args.iter().any(|a| a.starts_with("--disable-infobars")));
    assert!(!native_plan.args.iter().any(|a| a.starts_with("--disable-blink-features")));
    assert!(native_plan.args.iter().any(|a| a == "--proxy-server=http://127.0.0.1:41234"));
    assert!(!native_plan.args.iter().any(|a| a.starts_with("--host-resolver-rules")));

    // Verify C++ fingerprint-chromium kernel mode uses pure native C++ flags with ZERO --load-extension / JS hooks
    let fp_cpp_plan = kuromask::runtime::launcher::build_launch_plan_for_engine(
        &native_cfg,
        Path::new("/tmp/ud_fpcpp"),
        Path::new("/tmp/fp.json"),
        Some("127.0.0.1:41234"),
        &[fp_dir.clone()],
        kuromask::runtime::chromium_dl::BrowserEngineKind::FingerprintChromium,
    )
    .unwrap();
    assert!(fp_cpp_plan.args.iter().any(|a| a.starts_with("--fingerprint=")));
    assert!(fp_cpp_plan.args.iter().any(|a| a == "--fingerprint-platform=windows"));
    assert!(fp_cpp_plan.args.iter().any(|a| a == "--fingerprint-brand=Chrome"));
    assert!(fp_cpp_plan.args.iter().any(|a| a == "--fingerprint-hardware-concurrency=12"));
    assert!(fp_cpp_plan.args.iter().any(|a| a == "--fingerprint-device-memory=8"));
    assert!(fp_cpp_plan.args.iter().any(|a| a == "--disable-non-proxied-udp"));
    assert!(fp_cpp_plan.args.iter().any(|a| a == "--proxy-server=http://127.0.0.1:41234"));
    assert!(!fp_cpp_plan.args.iter().any(|a| a.starts_with("--load-extension")));
    assert!(!fp_cpp_plan.args.iter().any(|a| a.starts_with("--disable-infobars")));
    assert!(!fp_cpp_plan.args.iter().any(|a| a.starts_with("--disable-blink-features")));
    assert!(!fp_cpp_plan.args.iter().any(|a| a.starts_with("--fingerprint-brand-version")));
    assert!(!fp_cpp_plan.args.iter().any(|a| a.starts_with("--fingerprint-platform-version")));
    assert!(!fp_cpp_plan.args.iter().any(|a| a.starts_with("--accept-lang")));
    assert_eq!(
        kuromask::runtime::chromium_dl::classify_browser_engine(Path::new(
            "/Users/tim/Library/Application Support/KuroMask/fingerprint-chromium/Chromium.app/Contents/MacOS/Chromium"
        )),
        kuromask::runtime::chromium_dl::BrowserEngineKind::FingerprintChromium
    );
    assert_ne!(
        kuromask::runtime::launcher::derive_u32_seed("00000000abcdef12"),
        0
    );
    // 防止超过 i32::MAX 导致 C++ base::StringToInt 溢出退化为 0
    for s in ["862ec831aaaaaaaa", "ffffffffbbbbbbbb", "9399d989cccccccc"] {
        let v = kuromask::runtime::launcher::derive_u32_seed(s);
        assert!(v >= 1 && v <= i32::MAX as u32, "seed {s} produced {v}");
    }

    let plan = build_launch_plan(
        &cfg,
        &tmp.path().join("ud"),
        &tmp.path().join("fp.json"),
        None,
        &dirs,
    )
    .unwrap();
    assert!(plan.args.iter().any(|a| a.starts_with("--user-agent=")));
    assert!(plan.args.iter().any(|a| a.starts_with("--force-device-scale-factor=")));

    assert!(kuromask::runtime::chromium_dl::is_branded_google_chrome(
        Path::new("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    ));
    assert!(!kuromask::runtime::chromium_dl::is_branded_google_chrome(
        Path::new("/Users/tim/Library/Application Support/KuroMask/chromium/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing")
    ));
    assert!(!kuromask::runtime::chromium_dl::is_branded_google_chrome(
        Path::new("/Applications/Chromium.app/Contents/MacOS/Chromium")
    ));

    // Verify browser version & GREASE brand diversity across generated profiles while keeping R01~R16 valid
    let mut distinct_versions = std::collections::HashSet::new();
    for i in 0..12 {
        let p = reg
            .generate(
                "preset_pool",
                &GenerateOptions {
                    name: format!("Div-{i}"),
                    preset_id: "macos14_m2_chrome131_1440x900".into(),
                    host_os: "macos".into(),
                    host_cjk_fonts: vec!["PingFang SC".into()],
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let rep = validate(
            &p,
            &ValidationContext {
                host_os: "macos",
                host_cjk_fonts: &vec!["PingFang SC".into()],
                ..Default::default()
            },
        );
        assert!(!rep.blocked, "diversified profile blocked: {:?}", rep.issues);
        assert!(
            p.os_and_ua.browser_version.starts_with("134.0.6998."),
            "expected same-major Chrome 134 build to prevent version-lie, got {}",
            p.os_and_ua.browser_version
        );
        assert!(p.os_and_ua.user_agent.contains("Chrome/134.0.0.0"));
        distinct_versions.insert(p.os_and_ua.browser_version.clone());
    }
    assert!(
        distinct_versions.len() >= 3,
        "expected diverse Chrome 134 patch builds across 12 profiles, got {:?}",
        distinct_versions
    );
}

#[tokio::test]
async fn test_launch_lock_prevents_concurrent_duplicate_start() {
    let tmp = tempdir().unwrap();
    let data_dir = tmp.path().to_path_buf();
    let adapter: Arc<dyn kuromask::platform::PlatformAdapter> = Arc::from(new_adapter());
    let app_cfg = Arc::new(RwLock::new(AppConfig::default_with_dir(data_dir.clone())));
    let store = Arc::new(Store::new(data_dir.clone()).unwrap());
    let ext_mgr = Arc::new(ExtensionManager::new(data_dir.clone()).unwrap());
    let fp_reg = Arc::new(Registry::new(None, None).unwrap());
    let rt_mgr = Arc::new(RuntimeManager::new(
        Arc::clone(&app_cfg),
        Arc::clone(&adapter),
        Arc::clone(&store),
        Arc::clone(&ext_mgr),
    ));

    // Point profile to a blackhole local port so start() stays inside preflight/bridge long enough for a second call to collide
    let ln = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let hang_port = ln.local_addr().unwrap().port();
    tokio::spawn(async move {
        if let Ok((_s, _)) = ln.accept().await {
            tokio::time::sleep(std::time::Duration::from_secs(3)).await;
        }
    });

    let mut cfg = fp_reg
        .generate("preset_pool", &GenerateOptions::default())
        .await
        .unwrap();
    cfg.network_and_proxy.proxy.enabled = true;
    cfg.network_and_proxy.proxy.protocol = "ssh".into();
    cfg.network_and_proxy.proxy.host = "127.0.0.1".into();
    cfg.network_and_proxy.proxy.port = hang_port;
    cfg.network_and_proxy.proxy.username = "root".into();
    cfg.network_and_proxy.proxy.password = "secret".into();
    cfg.network_and_proxy.ip_preflight.enabled = false;
    let created = store.create(&cfg).unwrap();

    let rt1 = Arc::clone(&rt_mgr);
    let pid1 = created.profile_id.clone();
    let t1 = tokio::spawn(async move {
        rt1.start(&pid1, kuromask::runtime::StartOptions { skip_preflight: true }).await
    });

    // Wait briefly until first start acquires the launch lock
    tokio::time::sleep(std::time::Duration::from_millis(120)).await;
    assert!(rt_mgr.status(&created.profile_id).starting);

    // Second concurrent start MUST be rejected immediately by the launch lock
    let second = rt_mgr
        .start(
            &created.profile_id,
            kuromask::runtime::StartOptions { skip_preflight: true },
        )
        .await;
    assert!(second.is_err());
    let err_msg = second.unwrap_err().0;
    assert!(
        err_msg.contains("already starting"),
        "expected launch lock error, got: {}",
        err_msg
    );

    t1.abort();
}

#[test]
fn ssh_wizard_defaults_to_tls_and_excludes_http() {
    use kuromask::proxy::ssh_deploy::{build_remote_deploy_script, DeployProxyRequest};

    let request: DeployProxyRequest = serde_json::from_value(serde_json::json!({
        "ssh": { "enabled": true, "protocol": "ssh", "host": "example.org",
                 "port": 22, "username": "test" }
    }))
    .unwrap();
    assert_eq!(request.target_protocol, "https");
    let rejected = build_remote_deploy_script("http", 0, "test", "dummy");
    assert!(rejected.contains("KM_DEPLOY_ERR="));
    assert!(!rejected.contains("ExecStart="));

    let js = include_str!("../assets/ui/app.js");
    let select = js.split_once("id=\"wiz-proto\"").unwrap().1.split_once("</select>").unwrap().0;
    assert!(select.contains("value=\"https\""));
    assert!(select.contains("value=\"socks5\""));
    assert_eq!(select.matches("<option ").count(), 2);
}

#[cfg(unix)]
#[test]
fn ssh_https_deployment_stops_before_changing_services() {
    use kuromask::proxy::ssh_deploy::build_remote_deploy_script;
    use std::process::Command;

    // Run only the selection phase with a fake non-root home, no network or system tools.
    let dir = tempdir().unwrap();
    let bin = dir.path().join(".local/bin");
    std::fs::create_dir_all(&bin).unwrap();
    let script = build_remote_deploy_script("https", 31281, "test", "dummy");
    let selection = script.split_once("SVC_NAME=").unwrap().0;
    let run = || {
        Command::new("/bin/sh")
            .env_clear()
            .env("HOME", dir.path())
            .env("PATH", &bin)
            .arg("-c")
            .arg(format!(
                "id() {{ echo 1000; }}\nmkdir() {{ :; }}\nuname() {{ echo test; }}\n{selection}\necho \"$EXEC_CMD\""
            ))
            .output()
            .unwrap()
    };
    let failed = run();
    assert!(!failed.status.success());
    assert!(String::from_utf8_lossy(&failed.stderr).contains("HTTPS requires GOST"));
    assert_eq!(std::fs::read_dir(&bin).unwrap().count(), 0);

    std::os::unix::fs::symlink("/bin/sh", bin.join("kuromask-gost")).unwrap();
    let ok = run();
    assert!(ok.status.success());
    assert!(String::from_utf8_lossy(&ok.stdout).contains("http+tls://test:dummy@:31281"));

    std::fs::write(bin.join("kuromask-keepalive-31281.sh"), "").unwrap();
    let occupied = run();
    assert!(!occupied.status.success());
    assert!(String::from_utf8_lossy(&occupied.stderr).contains("already assigned"));
}

#[tokio::test]
async fn browser_data_directory_survives_regeneration_and_rejects_sharing() {
    let tmp = tempdir().unwrap();
    let store = Store::new(tmp.path().to_owned()).unwrap();
    let reg = Registry::new(None, None).unwrap();
    let profile = reg.generate("preset_pool", &GenerateOptions::default()).await.unwrap();
    let original = store.create(&profile).unwrap();
    let mut other = store.clone_profile(&original.profile_id, None).unwrap();
    let mut edited = original.clone();
    edited.storage.user_data_dir_rel = other.storage.user_data_dir_rel.clone();
    assert!(store.resolve_user_data_dir(&edited).is_err());
    let saved = store.update(&edited).unwrap();
    assert_eq!(saved.storage.user_data_dir_rel, original.storage.user_data_dir_rel);

    let legacy = "profiles/km_orphaned/user_data";
    std::fs::create_dir_all(tmp.path().join(legacy)).unwrap();
    let save_legacy = |cfg: &ProfileConfig| {
        let path = store.profile_dir(&cfg.profile_id).unwrap().join("profile_config.json");
        std::fs::write(path, serde_json::to_vec(cfg).unwrap()).unwrap();
    };
    edited.storage.user_data_dir_rel = legacy.into();
    save_legacy(&edited);
    assert_eq!(store.resolve_user_data_dir(&edited).unwrap(), tmp.path().join(legacy));
    other.storage.user_data_dir_rel = legacy.into();
    save_legacy(&other);
    assert!(store.resolve_user_data_dir(&edited).is_err());
    assert!(store.export_zip_bytes(&other.profile_id).is_err());
    edited.storage.user_data_dir_rel = "../escape".into();
    assert!(store.resolve_user_data_dir(&edited).is_err());
}

#[tokio::test]
async fn malformed_https_pin_is_rejected_before_starting_bridge() {
    let px = ProxyConfig {
        enabled: true,
        protocol: "https".into(),
        host: "127.0.0.1".into(),
        port: 443,
        tls_mitm_forbidden: true,
        tls_cert_sha256: "not-a-pin".into(),
        ..Default::default()
    };
    assert!(ProxyBridge::start(px).await.is_err());
}

#[cfg(unix)]
#[tokio::test]
async fn self_signed_https_proxy_requires_matching_pin() {
    use rustls::pki_types::{CertificateDer, PrivateKeyDer};
    use tokio_rustls::TlsAcceptor;

    let dir = tempdir().unwrap();
    let output = std::process::Command::new("openssl")
        .current_dir(dir.path())
        .args(["req", "-new", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1",
               "-subj", "/CN=localhost", "-outform", "DER", "-out", "cert.der", "-keyout", "key.pem"])
        .output().unwrap();
    assert!(output.status.success());
    let cert = CertificateDer::from(std::fs::read(dir.path().join("cert.der")).unwrap());
    let pin = hex::encode(ring::digest::digest(&ring::digest::SHA256, &cert));
    use rustls::pki_types::pem::PemObject;
    let key = PrivateKeyDer::from_pem_file(dir.path().join("key.pem")).unwrap();
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    let server = rustls::ServerConfig::builder_with_provider(Arc::new(provider))
        .with_safe_default_protocol_versions().unwrap()
        .with_no_client_auth().with_single_cert(vec![cert], key).unwrap();
    let acceptor = TlsAcceptor::from(Arc::new(server));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut px = ProxyConfig {
        enabled: true,
        protocol: "https".into(),
        host: "127.0.0.1".into(),
        port: listener.local_addr().unwrap().port(),
        tls_mitm_forbidden: true,
        ..Default::default()
    };
    let task = tokio::spawn(async move {
        for _ in 0..3 {
            let (socket, _) = listener.accept().await.unwrap();
            if let Ok(mut tls) = acceptor.accept(socket).await {
                let mut buf = [0; 512];
                let n = tls.read(&mut buf).await.unwrap();
                assert!(buf[..n].starts_with(b"CONNECT example.org:443 "));
                tls.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await.unwrap();
            }
        }
    });
    assert!(dial_upstream(&px, "example.org", 443).await.is_err());
    px.tls_cert_sha256 = "00".repeat(32);
    assert!(dial_upstream(&px, "example.org", 443).await.is_err());
    px.tls_cert_sha256 = pin;
    dial_upstream(&px, "example.org", 443).await.unwrap();
    task.await.unwrap();
}

#[tokio::test]
async fn native_browser_mode_is_isolated_and_preserves_proxy() {
    use kuromask::config::BrowserMode;
    use kuromask::runtime::{chromium_dl::BrowserEngineKind, launcher::build_launch_plan_for_engine};
    let tmp = tempdir().unwrap();
    let store = Store::new(tmp.path().to_owned()).unwrap();
    let mut cfg = Registry::new(None, None).unwrap()
        .generate("preset_pool", &GenerateOptions {
            name: "Native".into(),
            preset_id: "macos14_m2_chrome131_1440x900".into(),
            host_os: "macos".into(),
            ..Default::default()
        }).await.unwrap();
    let mut legacy = serde_json::to_value(&cfg).unwrap();
    legacy.as_object_mut().unwrap().remove("browser_mode");
    assert_eq!(serde_json::from_value::<ProfileConfig>(legacy).unwrap().browser_mode, BrowserMode::Inherit);
    // 历史配置中的 chrome_for_testing 自动平滑回退到默认 Inherit（首选 C++ 指纹内核）
    let mut legacy_cft = serde_json::to_value(&cfg).unwrap();
    legacy_cft["browser_mode"] = serde_json::json!("chrome_for_testing");
    assert_eq!(serde_json::from_value::<ProfileConfig>(legacy_cft).unwrap().browser_mode, BrowserMode::Inherit);

    cfg.browser_mode = BrowserMode::SystemChrome;
    cfg.network_and_proxy.proxy.enabled = true;
    cfg.automation.enabled = false;
    let saved = store.create(&cfg).unwrap();
    let dir = store.resolve_user_data_dir(&saved).unwrap();
    let plan = |kind| build_launch_plan_for_engine(&saved, &dir, Path::new("unused"),
        Some("127.0.0.1:17891"), &["extension".into()], kind);
    assert!(plan(BrowserEngineKind::FingerprintChromium).is_err());
    let launch = plan(BrowserEngineKind::BrandedGoogleChrome).unwrap();
    assert_eq!(launch.cdp_port, 0);
    assert!(launch.args.iter().any(|a| a == "--proxy-server=http://127.0.0.1:17891"));
    for arg in launch.args {
        assert!(["--user-data-dir=", "--no-first-run", "--no-default-browser-check",
            "--proxy-server=", "--force-webrtc-ip-handling-policy="]
            .iter().any(|prefix| arg.starts_with(prefix)), "{arg}");
    }
    cfg.browser_mode = BrowserMode::Inherit;
    assert!(store.update(&cfg).is_err());
    assert_eq!(store.get(&cfg.profile_id).unwrap().browser_mode, BrowserMode::SystemChrome);
}

#[test]
fn missing_native_browser_does_not_use_global_binary() {
    let tmp = tempdir().unwrap();
    let data = tmp.path().to_owned();
    let mut app = AppConfig::default_with_dir(data.clone());
    app.chromium_path = std::env::current_exe().unwrap().display().to_string();
    let mgr = RuntimeManager::new(Arc::new(RwLock::new(app)), Arc::from(new_adapter()),
        Arc::new(Store::new(data.clone()).unwrap()), Arc::new(ExtensionManager::new(data).unwrap()));
    assert!(mgr.resolve_chromium_path().is_ok());
    // 若系统装了 Chrome 则 SystemChrome 解析到的绝不是全局自定义的 current_exe
    if let Ok(p) = mgr.resolve_profile_browser(kuromask::config::BrowserMode::SystemChrome) {
        assert_ne!(p, std::env::current_exe().unwrap());
    }
}

#[tokio::test]
async fn multi_version_fp_kernel_library_binding_rotation_and_downgrade_guard() {
    use kuromask::runtime::chromium_dl::{
        classify_browser_engine_with_data_dir, fp_chromium_catalog, list_fp_kernels,
        register_custom_fp_kernel, resolve_fp_kernel_by_version, uninstall_fp_chromium_version,
        BrowserEngineKind,
    };

    assert!(!fp_chromium_catalog().is_empty());

    let tmp = tempdir().unwrap();
    let data = tmp.path().to_owned();
    let k148 = tmp.path().join("fake_chromium_148");
    let k152 = tmp.path().join("fake_chromium_152");
    std::fs::write(&k148, b"bin148").unwrap();
    std::fs::write(&k152, b"bin152").unwrap();

    // 1. Register two custom C++ kernel versions
    register_custom_fp_kernel(&data, "148.0.7778.215", &k148).unwrap();
    register_custom_fp_kernel(&data, "152.0.7977.82", &k152).unwrap();

    let list = list_fp_kernels(&data);
    assert!(list.iter().any(|k| k.installed && k.version == "148.0.7778.215"));
    assert!(list.iter().any(|k| k.installed && k.version == "152.0.7977.82"));
    assert_eq!(resolve_fp_kernel_by_version(&data, "148"), Some(k148.clone()));
    assert_eq!(resolve_fp_kernel_by_version(&data, "152.0.7977.82"), Some(k152.clone()));
    assert_eq!(
        classify_browser_engine_with_data_dir(&data, &k148),
        BrowserEngineKind::FingerprintChromium
    );

    // 2. Per-profile resolution binds to the exact chosen kernel version
    let store = Store::new(data.clone()).unwrap();
    let mut app = AppConfig::default_with_dir(data.clone());
    app.chromium_path = k152.display().to_string();
    let mgr = RuntimeManager::new(
        Arc::new(RwLock::new(app)),
        Arc::from(new_adapter()),
        Arc::new(Store::new(data.clone()).unwrap()),
        Arc::new(ExtensionManager::new(data.clone()).unwrap()),
    );
    let mut cfg = Registry::new(None, None)
        .unwrap()
        .generate(
            "preset_pool",
            &GenerateOptions {
                name: "KernelBound".into(),
                preset_id: "macos14_m2_chrome131_1440x900".into(),
                host_os: "macos".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    cfg.kernel_version = "148.0.7778.215".into();
    let saved = store.create(&cfg).unwrap();
    let (bin, kind, ver) = mgr.resolve_profile_browser_for_config(&saved).unwrap();
    assert_eq!(bin, k148);
    assert_eq!(kind, BrowserEngineKind::FingerprintChromium);
    assert_eq!(ver, "148.0.7778.215");

    // 3. Upgrade 148 -> 152 succeeds; downgrade 152 -> 148 on existing profile DB is blocked
    let ud = store.resolve_user_data_dir(&saved).unwrap();
    std::fs::create_dir_all(ud.join("Default")).unwrap();
    let mut up = saved.clone();
    up.kernel_version = "152.0.7977.82".into();
    let upgraded = store.update(&up).unwrap();
    assert_eq!(upgraded.kernel_version, "152.0.7977.82");

    let mut down = upgraded.clone();
    down.kernel_version = "148.0.7778.215".into();
    assert!(store.update(&down).is_err());

    // 4. Uninstall removes the custom registration cleanly
    uninstall_fp_chromium_version(&data, "148.0.7778.215").unwrap();
    assert!(resolve_fp_kernel_by_version(&data, "148.0.7778.215").is_none());

    // 5. Auto-guess version from path / marker
    let marker_dir = tmp.path().join("custom_v146");
    std::fs::create_dir_all(&marker_dir).unwrap();
    std::fs::write(marker_dir.join(".kuromask-fp-chromium"), "146.0.7680.12").unwrap();
    let fake_bin = marker_dir.join("Chromium");
    std::fs::write(&fake_bin, b"bin").unwrap();
    assert_eq!(
        kuromask::runtime::chromium_dl::guess_version_from_binary_path(&fake_bin),
        Some("146.0.7680.12".to_string())
    );
}

#[tokio::test]
async fn batch_delete_api_removes_multiple_profiles() {
    use kuromask::platform::PlatformAdapter;
    use kuromask::storage::ListFilter;
    let tmp = tempdir().unwrap();
    let data = tmp.path().to_owned();
    let store = Arc::new(Store::new(data.clone()).unwrap());
    let fp_reg = Arc::new(Registry::new(None, None).unwrap());
    let adapter: Arc<dyn PlatformAdapter> = Arc::from(new_adapter());
    let app_cfg = Arc::new(RwLock::new(AppConfig::default_with_dir(data.clone())));
    let ext_mgr = Arc::new(ExtensionManager::new(data.clone()).unwrap());
    let rt_mgr = Arc::new(RuntimeManager::new(
        Arc::clone(&app_cfg),
        Arc::clone(&adapter),
        Arc::clone(&store),
        Arc::clone(&ext_mgr),
    ));
    let auto_ctl = Arc::new(AutomationController::new(None));
    let app = build_router(AppState {
        app_cfg,
        adapter,
        store: Arc::clone(&store),
        fp_reg: Arc::clone(&fp_reg),
        rt_mgr,
        auto_ctl,
    });

    let mut ids = Vec::new();
    for name in ["BatchDel-A", "BatchDel-B"] {
        let cfg = fp_reg
            .generate(
                "preset_pool",
                &GenerateOptions {
                    name: name.into(),
                    host_os: "macos".into(),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let saved = store.create(&cfg).unwrap();
        ids.push(saved.profile_id);
    }

    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/profiles/batch-delete")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::json!({ "profile_ids": ids }).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body = axum::body::to_bytes(resp.into_body(), 1024 * 1024).await.unwrap();
    let val: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(val["deleted_count"], 2);
    assert!(store.list(&ListFilter::default()).unwrap().is_empty());

    assert!(kuromask::api::is_newer_semver("v1.3.2", "1.3.1"));
    assert!(kuromask::api::is_newer_semver("1.10.0", "1.9.9"));
    assert!(!kuromask::api::is_newer_semver("1.3.2", "1.3.2"));
    assert!(!kuromask::api::is_newer_semver("1.2.9", "1.3.0"));
}
