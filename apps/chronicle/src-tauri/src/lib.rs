use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::json;
use sim_core::{
    ActionMenuPanelView, ActionMenuRequest, ApiErrorView, EntityDirectoryRequest,
    EntityDirectoryView, EntityPanelRequest, EntityPanelView, GameSummaryView, KnowledgePanelView,
    KnowledgeRequest, LoadedGame, NpcPlanReportView, NpcPlanRequest, PlanActionMenuRequest,
    PlanPreviewRequest, ResolveWeekRequest, SaveSummaryView, WeekResolutionReportView,
    WeeklyPlanReportView, load_core, load_game_from_path, save_game_to_path,
};
use tauri::State;

#[derive(Default)]
struct AppState {
    runtime: Mutex<Option<RuntimeState>>,
}

struct RuntimeState {
    game: LoadedGame,
    _data_root: PathBuf,
    save_path: Option<PathBuf>,
}

#[tauri::command]
fn load_game(
    state: State<'_, AppState>,
    data_root: Option<String>,
) -> Result<GameSummaryView, ApiErrorView> {
    let data_root = data_root
        .map(PathBuf::from)
        .unwrap_or_else(default_data_root);
    let runtime = load_runtime(data_root)?;
    let summary = runtime.game.api_game_summary();
    *lock_runtime(&state)? = Some(runtime);
    Ok(summary)
}

#[tauri::command]
fn game_summary(state: State<'_, AppState>) -> Result<GameSummaryView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    Ok(runtime.game.api_game_summary())
}

#[tauri::command]
fn entity_panel(
    state: State<'_, AppState>,
    request: EntityPanelRequest,
) -> Result<EntityPanelView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_entity_panel(request)
}

#[tauri::command]
fn entity_directory(
    state: State<'_, AppState>,
    request: EntityDirectoryRequest,
) -> Result<EntityDirectoryView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_entity_directory(request)
}

#[tauri::command]
fn action_menu(
    state: State<'_, AppState>,
    request: ActionMenuRequest,
) -> Result<ActionMenuPanelView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_action_menu(request)
}

#[tauri::command]
fn knowledge(
    state: State<'_, AppState>,
    request: KnowledgeRequest,
) -> Result<KnowledgePanelView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_knowledge(request)
}

#[tauri::command]
fn plan_preview(
    state: State<'_, AppState>,
    request: PlanPreviewRequest,
) -> Result<WeeklyPlanReportView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    Ok(runtime.game.api_plan_preview(request))
}

#[tauri::command]
fn plan_action_menu(
    state: State<'_, AppState>,
    request: PlanActionMenuRequest,
) -> Result<ActionMenuPanelView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_plan_action_menu(request)
}

#[tauri::command]
fn npc_plans(
    state: State<'_, AppState>,
    request: NpcPlanRequest,
) -> Result<Vec<NpcPlanReportView>, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_npc_plans(request)
}

#[tauri::command]
fn resolve_week(
    state: State<'_, AppState>,
    request: ResolveWeekRequest,
) -> Result<WeekResolutionReportView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    let (report, resolved_game) = runtime.game.api_resolve_week_with_resolved_game(request)?;
    runtime.game = resolved_game;
    Ok(report)
}

#[tauri::command]
fn save_game(state: State<'_, AppState>, path: String) -> Result<SaveSummaryView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    let save_path = resolve_workspace_path(&path);
    save_game_to_path(&runtime.game, &save_path).map_err(|error| {
        command_error(
            "save_failed",
            error.to_string(),
            json!({ "path": save_path.display().to_string() }),
        )
    })?;
    runtime.save_path = Some(save_path.clone());
    Ok(runtime
        .game
        .save_summary_view(Some(save_path.display().to_string())))
}

#[tauri::command]
fn load_save(
    state: State<'_, AppState>,
    save_path: String,
    data_root: Option<String>,
) -> Result<GameSummaryView, ApiErrorView> {
    let data_root = data_root
        .map(PathBuf::from)
        .unwrap_or_else(default_data_root);
    let save_path = resolve_workspace_path(&save_path);
    let game = load_game_from_path(&data_root, &save_path).map_err(|error| {
        command_error(
            "load_save_failed",
            error.to_string(),
            json!({
                "dataRoot": data_root.display().to_string(),
                "savePath": save_path.display().to_string()
            }),
        )
    })?;
    let summary = game.api_game_summary();
    *lock_runtime(&state)? = Some(RuntimeState {
        game,
        _data_root: data_root,
        save_path: Some(save_path),
    });
    Ok(summary)
}

fn lock_runtime<'a>(
    state: &'a State<'_, AppState>,
) -> Result<std::sync::MutexGuard<'a, Option<RuntimeState>>, ApiErrorView> {
    state.runtime.lock().map_err(|_| {
        command_error(
            "state_lock_failed",
            "failed to lock chronicle runtime state",
            json!({}),
        )
    })
}

fn ensure_runtime(runtime: &mut Option<RuntimeState>) -> Result<&mut RuntimeState, ApiErrorView> {
    if runtime.is_none() {
        *runtime = Some(load_runtime(default_data_root())?);
    }
    runtime.as_mut().ok_or_else(|| {
        command_error(
            "state_unavailable",
            "chronicle runtime state is unavailable",
            json!({}),
        )
    })
}

fn load_runtime(data_root: PathBuf) -> Result<RuntimeState, ApiErrorView> {
    let game = load_core(&data_root).map_err(|error| {
        command_error(
            "load_core_failed",
            error.to_string(),
            json!({ "dataRoot": data_root.display().to_string() }),
        )
    })?;
    Ok(RuntimeState {
        game,
        _data_root: data_root,
        save_path: None,
    })
}

fn default_data_root() -> PathBuf {
    workspace_root().join("game/Core")
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

fn resolve_workspace_path(path: &str) -> PathBuf {
    let path = Path::new(path);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        workspace_root().join(path)
    }
}

fn command_error(
    code: &str,
    message: impl Into<String>,
    details: serde_json::Value,
) -> ApiErrorView {
    ApiErrorView {
        code: code.to_owned(),
        message: message.into(),
        details,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_save_paths_resolve_under_workspace_root() {
        let resolved = resolve_workspace_path("saves/week1.json");
        assert!(resolved.ends_with(Path::new("saves/week1.json")));
        assert!(resolved.starts_with(workspace_root()));
    }

    #[test]
    fn absolute_save_paths_are_preserved() {
        let absolute = workspace_root().join("saves/week1.json");
        assert_eq!(
            resolve_workspace_path(&absolute.display().to_string()),
            absolute
        );
    }
}

pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![
            load_game,
            game_summary,
            entity_panel,
            entity_directory,
            action_menu,
            knowledge,
            plan_preview,
            plan_action_menu,
            npc_plans,
            resolve_week,
            save_game,
            load_save
        ])
        .run(tauri::generate_context!())
        .expect("error while running Life Chronicle");
}
