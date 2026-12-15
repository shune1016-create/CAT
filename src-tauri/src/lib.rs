mod db;

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Debug, Clone, Serialize)]
struct Notice {
    ok: bool,
    message: String,
}

struct AppState {
    /// 데이터베이스를 찾는 폴더들 (앞쪽이 우선)
    dirs: Vec<PathBuf>,
    /// 새 .CAT 를 넣을 폴더
    install_dir: PathBuf,
    /// 화면이 뜨면 보여 줄 알림 (더블클릭으로 들어온 .CAT 결과 등)
    notices: Mutex<Vec<Notice>>,
}

#[derive(Serialize)]
struct AppInfo {
    version: String,
    platform: &'static str,
    install_dir: String,
    databases: Vec<db::DbInfo>,
}

fn platform() -> &'static str {
    if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

/// 설치 폴더(= .exe 가 있는 폴더) 아래 database. 설치 마법사가 이 폴더를 사용자도 쓸 수 있게 열어 둔다.
fn exe_db_dir() -> Option<PathBuf> {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        return None;
    }
    std::env::current_exe().ok()?.parent().map(|p| p.join("database"))
}

fn resolve_dirs(app: &AppHandle) -> (Vec<PathBuf>, PathBuf) {
    let user_dir = app
        .path()
        .app_local_data_dir()
        .map(|p| p.join("database"))
        .unwrap_or_else(|_| std::env::temp_dir().join("CAT").join("database"));
    let mut dirs = Vec::new();
    let mut install = None;
    if let Some(d) = exe_db_dir() {
        if db::writable(&d) {
            install = Some(d.clone());
        }
        dirs.push(d);
    }
    dirs.push(user_dir.clone());
    (dirs, install.unwrap_or(user_dir))
}

fn install_bytes(state: &AppState, bytes: &[u8]) -> Result<db::Manifest, String> {
    db::install_bytes(bytes, &state.install_dir)
}

fn install_path(state: &AppState, path: &Path) -> Notice {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    match db::read_file(path).and_then(|b| install_bytes(state, &b)) {
        Ok(m) => Notice { ok: true, message: format!("{name} 적용됨: {} {}", display_name(&m), m.version) },
        Err(e) => Notice { ok: false, message: format!("{name} 을(를) 적용하지 못했어요. {e}") },
    }
}

fn display_name(m: &db::Manifest) -> String {
    if m.name.is_empty() {
        m.id.clone()
    } else {
        m.name.clone()
    }
}

/// 명령줄 인자 중 .CAT 파일들 (더블클릭하면 Windows 가 경로를 인자로 넘김)
fn cat_args<I: IntoIterator<Item = String>>(args: I, cwd: Option<&Path>) -> Vec<PathBuf> {
    args.into_iter()
        .skip(1)
        .map(PathBuf::from)
        .map(|p| match (p.is_absolute(), cwd) {
            (false, Some(c)) => c.join(p),
            _ => p,
        })
        .filter(|p| p.extension().map(|e| e.to_string_lossy().eq_ignore_ascii_case(db::EXT)).unwrap_or(false))
        .collect()
}

// ───────── 화면(JS)에서 부르는 명령 ─────────

#[tauri::command]
fn app_info(app: AppHandle, state: State<AppState>) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        platform: platform(),
        install_dir: state.install_dir.display().to_string(),
        databases: db::scan(&state.dirs).into_iter().map(|(i, _)| i).collect(),
    }
}

/// 번역 엔진이 쓸 기본(core) 데이터베이스를 읽어 돌려준다
#[tauri::command]
fn load_core(state: State<AppState>) -> Result<db::Loaded, String> {
    let mut cores: Vec<_> = db::scan(&state.dirs).into_iter().filter(|(i, _)| i.manifest.kind == "core").collect();
    // cat-core 를 먼저, 그다음 id 순
    cores.sort_by_key(|(i, _)| (i.manifest.id != "cat-core", i.manifest.id.clone()));
    if let Some((info, Some(path))) = cores.into_iter().next() {
        match db::read_file(&path).and_then(|b| db::load_bytes(&b, info.source.clone())) {
            Ok(l) => return Ok(l),
            Err(e) => state.notices.lock().unwrap().push(Notice {
                ok: false,
                message: format!("{} 을(를) 못 읽어서 앱 내장 데이터베이스를 써요. {e}", info.source),
            }),
        }
    }
    db::load_bytes(db::BUNDLED, "(앱 내장)".into())
}

/// 화면에서 고른 .CAT 파일의 바이트를 받아 설치 (raw body)
#[tauri::command]
fn install_database(request: tauri::ipc::Request, state: State<AppState>) -> Result<db::Manifest, String> {
    match request.body() {
        tauri::ipc::InvokeBody::Raw(bytes) => install_bytes(&state, bytes),
        _ => Err("파일 내용을 받지 못했어요".into()),
    }
}

#[tauri::command]
fn take_notices(state: State<AppState>) -> Vec<Notice> {
    std::mem::take(&mut *state.notices.lock().unwrap())
}

#[tauri::command]
fn open_database_dir(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let _ = std::fs::create_dir_all(&state.install_dir);
    app.opener()
        .open_path(state.install_dir.display().to_string(), None::<&str>)
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(desktop)]
    {
        // 이미 켜져 있을 때 .CAT 를 더블클릭하면, 새 창 대신 켜져 있는 앱이 받아서 적용
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
            let state = app.state::<AppState>();
            let files = cat_args(args, Some(Path::new(&cwd)));
            if !files.is_empty() {
                let notices: Vec<Notice> = files.iter().map(|p| install_path(&state, p)).collect();
                state.notices.lock().unwrap().extend(notices);
                let _ = app.emit("cat-notice", ());
            }
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }));
        builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    }

    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let (dirs, install_dir) = resolve_dirs(app.handle());
            let state = AppState { dirs, install_dir, notices: Mutex::new(Vec::new()) };
            #[cfg(desktop)]
            {
                let cwd = std::env::current_dir().ok();
                for p in cat_args(std::env::args(), cwd.as_deref()) {
                    let n = install_path(&state, &p);
                    state.notices.lock().unwrap().push(n);
                }
            }
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![app_info, load_core, install_database, take_notices, open_database_dir])
        .run(tauri::generate_context!())
        .expect("CAT 을 시작하지 못했어요");
}
