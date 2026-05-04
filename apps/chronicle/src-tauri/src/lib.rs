use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use serde_json::json;
use sim_core::{
    ActionMenuPanelView, ActionMenuRequest, ActivityBoardView, ActivityBoardViewRequest,
    ApiErrorView, EntityDirectoryRequest, EntityDirectoryView, EntityPageView,
    EntityPageViewRequest, EntityPanelRequest, EntityPanelView, GameSummaryView,
    GenerateWorldProgress, GenerateWorldProgressPhase, GenerateWorldRequest,
    GeneratedWorldResultView, GenerationCatalogView, KnowledgePanelView, KnowledgeRequest,
    LoadedGame, NpcPlanReportView, NpcPlanRequest, PlanActionMenuRequest, PlanPreviewRequest,
    PlayerDirectoryView, PlayerDirectoryViewRequest, ResolveWeekProgress, ResolveWeekProgressPhase,
    ResolveWeekRequest, RumorPanelRequest, RumorPanelView, SaveSummaryView,
    StartProfileCatalogView, StoryFeedView, StoryFeedViewRequest, TodayView, TodayViewRequest,
    WeekPlanView, WeekPlanViewRequest, WeekResolutionReportView, WeeklyPlanReportView,
    generate_world_observed as generate_core_world_observed, load_core, load_game_from_path,
    load_generation_catalog, load_start_profile_catalog, save_game_to_path,
};
use tauri::{AppHandle, Emitter, State};

#[derive(Clone, Default)]
struct AppState {
    runtime: Arc<Mutex<Option<RuntimeState>>>,
    resolve_jobs: Arc<Mutex<ResolveWeekJobStore>>,
    generate_jobs: Arc<Mutex<GenerateWorldJobStore>>,
}

struct RuntimeState {
    game: LoadedGame,
    _data_root: PathBuf,
    save_path: Option<PathBuf>,
}

const RESOLVE_WEEK_PROGRESS_EVENT: &str = "resolve-week-progress";
const RESOLVE_WEEK_FINISHED_EVENT: &str = "resolve-week-finished";
const RESOLVE_WEEK_FAILED_EVENT: &str = "resolve-week-failed";
const GENERATE_WORLD_PROGRESS_EVENT: &str = "generate-world-progress";
const GENERATE_WORLD_FINISHED_EVENT: &str = "generate-world-finished";
const GENERATE_WORLD_FAILED_EVENT: &str = "generate-world-failed";

type ResolveWeekJobStore = JobStore<ResolveWeekProgressPayload, WeekResolutionReportView>;
type GenerateWorldJobStore = JobStore<GenerateWorldProgressPayload, GeneratedWorldResultView>;

struct JobStore<TProgress, TResult> {
    next_sequence: u64,
    active_job_id: Option<String>,
    jobs: HashMap<String, JobRecord<TProgress, TResult>>,
}

struct JobRecord<TProgress, TResult> {
    status: JobStatus,
    last_progress: Option<TProgress>,
    result: Option<TResult>,
    error: Option<ApiErrorView>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum JobStatus {
    Running,
    Completed,
    Failed,
}

#[derive(Clone, Copy)]
struct JobResultErrorCodes<'a> {
    missing: &'a str,
    running: &'a str,
    result_missing: &'a str,
    failed: &'a str,
}

impl<TProgress, TResult> Default for JobStore<TProgress, TResult> {
    fn default() -> Self {
        Self {
            next_sequence: 0,
            active_job_id: None,
            jobs: HashMap::new(),
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolveWeekJobStartedView {
    job_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolveWeekProgressPayload {
    job_id: String,
    phase: ResolveWeekProgressPhase,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    current: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<usize>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolveWeekFinishedPayload {
    job_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct ResolveWeekFailedPayload {
    job_id: String,
    error: ApiErrorView,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerateWorldJobStartedView {
    job_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerateWorldProgressPayload {
    job_id: String,
    phase: GenerateWorldProgressPhase,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    current: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    total: Option<usize>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerateWorldFinishedPayload {
    job_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct GenerateWorldFailedPayload {
    job_id: String,
    error: ApiErrorView,
}

impl<TProgress, TResult> JobRecord<TProgress, TResult> {
    fn running(progress: TProgress) -> Self {
        Self {
            status: JobStatus::Running,
            last_progress: Some(progress),
            result: None,
            error: None,
        }
    }
}

impl ResolveWeekProgressPayload {
    fn queued(job_id: String) -> Self {
        Self::from_progress(
            job_id,
            ResolveWeekProgress::new(
                ResolveWeekProgressPhase::Queued,
                "Queued week resolution...",
            ),
        )
    }

    fn from_progress(job_id: String, progress: ResolveWeekProgress) -> Self {
        Self {
            job_id,
            phase: progress.phase,
            message: progress.message,
            current: progress.current,
            total: progress.total,
        }
    }
}

impl GenerateWorldProgressPayload {
    fn queued(job_id: String) -> Self {
        Self::from_progress(
            job_id,
            GenerateWorldProgress::new(
                GenerateWorldProgressPhase::Queued,
                "Queued New Chronicle generation...",
            ),
        )
    }

    fn from_progress(job_id: String, progress: GenerateWorldProgress) -> Self {
        Self {
            job_id,
            phase: progress.phase,
            message: progress.message,
            current: progress.current,
            total: progress.total,
        }
    }
}

fn read_job_result<TProgress, TResult: Clone>(
    jobs: &JobStore<TProgress, TResult>,
    job_id: &str,
    label: &str,
    codes: JobResultErrorCodes<'_>,
) -> Result<TResult, ApiErrorView> {
    let Some(job) = jobs.jobs.get(job_id) else {
        return Err(command_error(
            codes.missing,
            format!("{label} job `{job_id}` was not found"),
            json!({ "jobId": job_id }),
        ));
    };

    match job.status {
        JobStatus::Running => Err(command_error(
            codes.running,
            format!("{label} job `{job_id}` is still running"),
            json!({ "jobId": job_id }),
        )),
        JobStatus::Completed => job.result.clone().ok_or_else(|| {
            command_error(
                codes.result_missing,
                format!("{label} job `{job_id}` completed without a result"),
                json!({ "jobId": job_id }),
            )
        }),
        JobStatus::Failed => Err(job.error.clone().unwrap_or_else(|| {
            command_error(
                codes.failed,
                format!("{label} job `{job_id}` failed"),
                json!({ "jobId": job_id }),
            )
        })),
    }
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
fn people_directory_view(
    state: State<'_, AppState>,
    request: PlayerDirectoryViewRequest,
) -> Result<PlayerDirectoryView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_people_directory_view(request)
}

#[tauri::command]
fn map_directory_view(
    state: State<'_, AppState>,
    request: PlayerDirectoryViewRequest,
) -> Result<PlayerDirectoryView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_map_directory_view(request)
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
fn rumors(
    state: State<'_, AppState>,
    request: RumorPanelRequest,
) -> Result<RumorPanelView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_rumors(request)
}

#[tauri::command]
fn today_view(
    state: State<'_, AppState>,
    request: TodayViewRequest,
) -> Result<TodayView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_today_view(request)
}

#[tauri::command]
fn activity_board_view(
    state: State<'_, AppState>,
    request: ActivityBoardViewRequest,
) -> Result<ActivityBoardView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_activity_board_view(request)
}

#[tauri::command]
fn entity_page_view(
    state: State<'_, AppState>,
    request: EntityPageViewRequest,
) -> Result<EntityPageView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_entity_page_view(request)
}

#[tauri::command]
fn week_plan_view(
    state: State<'_, AppState>,
    request: WeekPlanViewRequest,
) -> Result<WeekPlanView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    Ok(runtime.game.api_week_plan_view(request))
}

#[tauri::command]
fn story_feed_view(
    state: State<'_, AppState>,
    request: StoryFeedViewRequest,
) -> Result<StoryFeedView, ApiErrorView> {
    let mut guard = lock_runtime(&state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game.api_story_feed_view(request)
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
fn start_resolve_week(
    state: State<'_, AppState>,
    app: AppHandle,
    request: ResolveWeekRequest,
) -> Result<ResolveWeekJobStartedView, ApiErrorView> {
    let state = state.inner().clone();
    let (job_id, game, queued_progress) = prepare_resolve_week_job(&state)?;
    emit_resolve_week_progress(&app, queued_progress);

    let worker_state = state.clone();
    let worker_app = app.clone();
    let worker_job_id = job_id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        run_resolve_week_job(&worker_state, &worker_app, worker_job_id, game, request);
    });

    Ok(ResolveWeekJobStartedView { job_id })
}

#[tauri::command]
fn resolve_week_job_result(
    state: State<'_, AppState>,
    job_id: String,
) -> Result<WeekResolutionReportView, ApiErrorView> {
    let jobs = lock_resolve_jobs(state.inner())?;
    read_job_result(
        &jobs,
        &job_id,
        "resolve week",
        JobResultErrorCodes {
            missing: "resolve_week_job_missing",
            running: "resolve_week_job_running",
            result_missing: "resolve_week_job_result_missing",
            failed: "resolve_week_job_failed",
        },
    )
}

#[tauri::command]
async fn resolve_week(
    state: State<'_, AppState>,
    request: ResolveWeekRequest,
) -> Result<WeekResolutionReportView, ApiErrorView> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || resolve_week_blocking(&state, request))
        .await
        .map_err(|error| {
            command_error(
                "resolve_week_worker_failed",
                format!("resolve week worker failed: {error}"),
                json!({}),
            )
        })?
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

#[tauri::command]
fn generation_profiles(
    data_root: Option<String>,
    generation_mod_roots: Option<Vec<String>>,
) -> Result<GenerationCatalogView, ApiErrorView> {
    let data_root = data_root
        .map(PathBuf::from)
        .unwrap_or_else(default_data_root);
    let generation_mod_roots = resolve_workspace_paths(generation_mod_roots.unwrap_or_default());
    load_generation_catalog(&data_root, &generation_mod_roots)
        .map(|catalog| catalog.catalog_view())
        .map_err(|error| {
            command_error(
                "generation_catalog_failed",
                error.to_string(),
                json!({
                    "dataRoot": data_root.display().to_string(),
                    "generationModRoots": display_paths(&generation_mod_roots)
                }),
            )
        })
}

#[tauri::command]
fn start_profiles(
    data_root: Option<String>,
    generation_mod_roots: Option<Vec<String>>,
) -> Result<StartProfileCatalogView, ApiErrorView> {
    let data_root = data_root
        .map(PathBuf::from)
        .unwrap_or_else(default_data_root);
    let generation_mod_roots = resolve_workspace_paths(generation_mod_roots.unwrap_or_default());
    load_start_profile_catalog(&data_root, &generation_mod_roots).map_err(|error| {
        command_error(
            "start_profile_catalog_failed",
            error.to_string(),
            json!({
                "dataRoot": data_root.display().to_string(),
                "generationModRoots": display_paths(&generation_mod_roots)
            }),
        )
    })
}

#[tauri::command]
fn generate_world(
    state: State<'_, AppState>,
    request: GenerateWorldRequest,
) -> Result<GeneratedWorldResultView, ApiErrorView> {
    let (runtime, result) = generate_runtime_world(request)?;
    *lock_runtime(&state)? = Some(runtime);
    Ok(result)
}

#[tauri::command]
fn start_generate_world(
    state: State<'_, AppState>,
    app: AppHandle,
    request: GenerateWorldRequest,
) -> Result<GenerateWorldJobStartedView, ApiErrorView> {
    let state = state.inner().clone();
    let (job_id, queued_progress) = prepare_generate_world_job(&state)?;
    emit_generate_world_progress(&app, queued_progress);

    let worker_state = state.clone();
    let worker_app = app.clone();
    let worker_job_id = job_id.clone();
    tauri::async_runtime::spawn_blocking(move || {
        run_generate_world_job(&worker_state, &worker_app, worker_job_id, request);
    });

    Ok(GenerateWorldJobStartedView { job_id })
}

#[tauri::command]
fn generate_world_job_result(
    state: State<'_, AppState>,
    job_id: String,
) -> Result<GeneratedWorldResultView, ApiErrorView> {
    let jobs = lock_generate_jobs(state.inner())?;
    read_job_result(
        &jobs,
        &job_id,
        "generate world",
        JobResultErrorCodes {
            missing: "generate_world_job_missing",
            running: "generate_world_job_running",
            result_missing: "generate_world_job_result_missing",
            failed: "generate_world_job_failed",
        },
    )
}

fn lock_runtime<'a>(
    state: &'a State<'_, AppState>,
) -> Result<std::sync::MutexGuard<'a, Option<RuntimeState>>, ApiErrorView> {
    lock_runtime_state(state.inner())
}

fn lock_runtime_state<'a>(
    state: &'a AppState,
) -> Result<std::sync::MutexGuard<'a, Option<RuntimeState>>, ApiErrorView> {
    state.runtime.lock().map_err(|_| {
        command_error(
            "state_lock_failed",
            "failed to lock chronicle runtime state",
            json!({}),
        )
    })
}

fn lock_resolve_jobs<'a>(
    state: &'a AppState,
) -> Result<std::sync::MutexGuard<'a, ResolveWeekJobStore>, ApiErrorView> {
    state.resolve_jobs.lock().map_err(|_| {
        command_error(
            "resolve_week_jobs_lock_failed",
            "failed to lock resolve week job state",
            json!({}),
        )
    })
}

fn lock_generate_jobs<'a>(
    state: &'a AppState,
) -> Result<std::sync::MutexGuard<'a, GenerateWorldJobStore>, ApiErrorView> {
    state.generate_jobs.lock().map_err(|_| {
        command_error(
            "generate_world_jobs_lock_failed",
            "failed to lock generate world job state",
            json!({}),
        )
    })
}

fn prepare_resolve_week_job(
    state: &AppState,
) -> Result<(String, LoadedGame, ResolveWeekProgressPayload), ApiErrorView> {
    let mut jobs = lock_resolve_jobs(state)?;
    if let Some(active_job_id) = &jobs.active_job_id {
        return Err(command_error(
            "resolve_week_already_running",
            "a resolve week job is already running",
            json!({ "jobId": active_job_id }),
        ));
    }
    let generate_jobs = lock_generate_jobs(state)?;
    if let Some(active_job_id) = &generate_jobs.active_job_id {
        return Err(command_error(
            "generate_world_already_running",
            "a generate world job is already running",
            json!({ "jobId": active_job_id }),
        ));
    }

    let game = {
        let mut guard = lock_runtime_state(state)?;
        let runtime = ensure_runtime(&mut guard)?;
        runtime.game.clone()
    };

    jobs.next_sequence = jobs.next_sequence.saturating_add(1);
    let job_id = format!("resolve-week-{}", jobs.next_sequence);
    let queued_progress = ResolveWeekProgressPayload::queued(job_id.clone());
    jobs.active_job_id = Some(job_id.clone());
    jobs.jobs
        .insert(job_id.clone(), JobRecord::running(queued_progress.clone()));

    Ok((job_id, game, queued_progress))
}

fn prepare_generate_world_job(
    state: &AppState,
) -> Result<(String, GenerateWorldProgressPayload), ApiErrorView> {
    let resolve_jobs = lock_resolve_jobs(state)?;
    if let Some(active_job_id) = &resolve_jobs.active_job_id {
        return Err(command_error(
            "resolve_week_already_running",
            "a resolve week job is already running",
            json!({ "jobId": active_job_id }),
        ));
    }
    let mut jobs = lock_generate_jobs(state)?;
    if let Some(active_job_id) = &jobs.active_job_id {
        return Err(command_error(
            "generate_world_already_running",
            "a generate world job is already running",
            json!({ "jobId": active_job_id }),
        ));
    }

    jobs.next_sequence = jobs.next_sequence.saturating_add(1);
    let job_id = format!("generate-world-{}", jobs.next_sequence);
    let queued_progress = GenerateWorldProgressPayload::queued(job_id.clone());
    jobs.active_job_id = Some(job_id.clone());
    jobs.jobs
        .insert(job_id.clone(), JobRecord::running(queued_progress.clone()));

    Ok((job_id, queued_progress))
}

fn run_resolve_week_job(
    state: &AppState,
    app: &AppHandle,
    job_id: String,
    game: LoadedGame,
    request: ResolveWeekRequest,
) {
    let mut emit_progress = |progress: ResolveWeekProgress| {
        publish_resolve_week_progress(state, app, &job_id, progress);
    };

    let result = game.api_resolve_week_with_resolved_game_observed(request, &mut emit_progress);
    let completion = match result {
        Ok((report, resolved_game)) => match store_resolved_game(state, resolved_game) {
            Ok(()) => Ok(report),
            Err(error) => Err(error),
        },
        Err(error) => Err(error),
    };

    match completion {
        Ok(report) => match complete_resolve_week_job(state, &job_id, report) {
            Ok(payload) => {
                let _ = app.emit(RESOLVE_WEEK_FINISHED_EVENT, payload);
            }
            Err(error) => {
                let payload = fail_resolve_week_job(state, &job_id, error);
                let _ = app.emit(RESOLVE_WEEK_FAILED_EVENT, payload);
            }
        },
        Err(error) => {
            let payload = fail_resolve_week_job(state, &job_id, error);
            let _ = app.emit(RESOLVE_WEEK_FAILED_EVENT, payload);
        }
    }
}

fn run_generate_world_job(
    state: &AppState,
    app: &AppHandle,
    job_id: String,
    request: GenerateWorldRequest,
) {
    let mut emit_progress = |progress: GenerateWorldProgress| {
        publish_generate_world_progress(state, app, &job_id, progress);
    };

    let result = generate_runtime_world_observed(request, &mut emit_progress);
    let completion = match result {
        Ok((runtime, result)) => match store_runtime(state, runtime) {
            Ok(()) => Ok(result),
            Err(error) => Err(error),
        },
        Err(error) => Err(error),
    };

    match completion {
        Ok(result) => match complete_generate_world_job(state, &job_id, result) {
            Ok(payload) => {
                let _ = app.emit(GENERATE_WORLD_FINISHED_EVENT, payload);
            }
            Err(error) => {
                let payload = fail_generate_world_job(state, &job_id, error);
                let _ = app.emit(GENERATE_WORLD_FAILED_EVENT, payload);
            }
        },
        Err(error) => {
            let payload = fail_generate_world_job(state, &job_id, error);
            let _ = app.emit(GENERATE_WORLD_FAILED_EVENT, payload);
        }
    }
}

fn publish_resolve_week_progress(
    state: &AppState,
    app: &AppHandle,
    job_id: &str,
    progress: ResolveWeekProgress,
) {
    let payload = ResolveWeekProgressPayload::from_progress(job_id.to_owned(), progress);
    if let Ok(mut jobs) = lock_resolve_jobs(state) {
        if let Some(job) = jobs.jobs.get_mut(job_id) {
            job.last_progress = Some(payload.clone());
        }
    }
    emit_resolve_week_progress(app, payload);
}

fn publish_generate_world_progress(
    state: &AppState,
    app: &AppHandle,
    job_id: &str,
    progress: GenerateWorldProgress,
) {
    let payload = GenerateWorldProgressPayload::from_progress(job_id.to_owned(), progress);
    if let Ok(mut jobs) = lock_generate_jobs(state) {
        if let Some(job) = jobs.jobs.get_mut(job_id) {
            job.last_progress = Some(payload.clone());
        }
    }
    emit_generate_world_progress(app, payload);
}

fn emit_resolve_week_progress(app: &AppHandle, payload: ResolveWeekProgressPayload) {
    let _ = app.emit(RESOLVE_WEEK_PROGRESS_EVENT, payload);
}

fn emit_generate_world_progress(app: &AppHandle, payload: GenerateWorldProgressPayload) {
    let _ = app.emit(GENERATE_WORLD_PROGRESS_EVENT, payload);
}

fn store_resolved_game(state: &AppState, resolved_game: LoadedGame) -> Result<(), ApiErrorView> {
    let mut guard = lock_runtime_state(state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game = resolved_game;
    Ok(())
}

fn store_runtime(state: &AppState, runtime: RuntimeState) -> Result<(), ApiErrorView> {
    *lock_runtime_state(state)? = Some(runtime);
    Ok(())
}

fn complete_job<TProgress, TResult>(
    jobs: &mut JobStore<TProgress, TResult>,
    job_id: &str,
    result: TResult,
    missing_code: &str,
    label: &str,
) -> Result<(), ApiErrorView> {
    let Some(job) = jobs.jobs.get_mut(job_id) else {
        return Err(command_error(
            missing_code,
            format!("{label} job `{job_id}` was not found"),
            json!({ "jobId": job_id }),
        ));
    };

    job.status = JobStatus::Completed;
    job.result = Some(result);
    job.error = None;
    if jobs.active_job_id.as_deref() == Some(job_id) {
        jobs.active_job_id = None;
    }

    Ok(())
}

fn fail_job<TProgress, TResult>(
    jobs: &mut JobStore<TProgress, TResult>,
    job_id: &str,
    error: ApiErrorView,
) {
    if let Some(job) = jobs.jobs.get_mut(job_id) {
        job.status = JobStatus::Failed;
        job.result = None;
        job.error = Some(error);
    }
    if jobs.active_job_id.as_deref() == Some(job_id) {
        jobs.active_job_id = None;
    }
}

fn complete_resolve_week_job(
    state: &AppState,
    job_id: &str,
    report: WeekResolutionReportView,
) -> Result<ResolveWeekFinishedPayload, ApiErrorView> {
    let mut jobs = lock_resolve_jobs(state)?;
    complete_job(
        &mut jobs,
        job_id,
        report,
        "resolve_week_job_missing",
        "resolve week",
    )?;

    Ok(ResolveWeekFinishedPayload {
        job_id: job_id.to_owned(),
    })
}

fn complete_generate_world_job(
    state: &AppState,
    job_id: &str,
    result: GeneratedWorldResultView,
) -> Result<GenerateWorldFinishedPayload, ApiErrorView> {
    let mut jobs = lock_generate_jobs(state)?;
    complete_job(
        &mut jobs,
        job_id,
        result,
        "generate_world_job_missing",
        "generate world",
    )?;

    Ok(GenerateWorldFinishedPayload {
        job_id: job_id.to_owned(),
    })
}

fn fail_resolve_week_job(
    state: &AppState,
    job_id: &str,
    error: ApiErrorView,
) -> ResolveWeekFailedPayload {
    if let Ok(mut jobs) = lock_resolve_jobs(state) {
        fail_job(&mut jobs, job_id, error.clone());
    }

    ResolveWeekFailedPayload {
        job_id: job_id.to_owned(),
        error,
    }
}

fn fail_generate_world_job(
    state: &AppState,
    job_id: &str,
    error: ApiErrorView,
) -> GenerateWorldFailedPayload {
    if let Ok(mut jobs) = lock_generate_jobs(state) {
        fail_job(&mut jobs, job_id, error.clone());
    }

    GenerateWorldFailedPayload {
        job_id: job_id.to_owned(),
        error,
    }
}

fn resolve_week_blocking(
    state: &AppState,
    request: ResolveWeekRequest,
) -> Result<WeekResolutionReportView, ApiErrorView> {
    let game = {
        let mut guard = lock_runtime_state(state)?;
        let runtime = ensure_runtime(&mut guard)?;
        runtime.game.clone()
    };

    let (report, resolved_game) = game.api_resolve_week_with_resolved_game(request)?;

    let mut guard = lock_runtime_state(state)?;
    let runtime = ensure_runtime(&mut guard)?;
    runtime.game = resolved_game;
    Ok(report)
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

fn generate_runtime_world(
    request: GenerateWorldRequest,
) -> Result<(RuntimeState, GeneratedWorldResultView), ApiErrorView> {
    generate_runtime_world_observed(request, &mut |_| {})
}

fn generate_runtime_world_observed<F>(
    request: GenerateWorldRequest,
    progress: &mut F,
) -> Result<(RuntimeState, GeneratedWorldResultView), ApiErrorView>
where
    F: FnMut(GenerateWorldProgress),
{
    let data_root = request
        .data_root
        .map(PathBuf::from)
        .unwrap_or_else(default_data_root);
    let generation_mod_roots = resolve_workspace_paths(request.generation_mod_roots);
    let save_path_text = request
        .save_path
        .unwrap_or_else(|| default_generation_save_path(&request.profile_id, &request.seed));
    let save_path = resolve_workspace_path(&save_path_text);
    let generated = generate_core_world_observed(
        &data_root,
        &generation_mod_roots,
        &request.profile_id,
        &request.seed,
        progress,
    )
    .map_err(|error| {
        command_error(
            "generation_failed",
            error.to_string(),
            json!({
                "dataRoot": data_root.display().to_string(),
                "profileId": request.profile_id,
                "seed": request.seed,
                "generationModRoots": display_paths(&generation_mod_roots)
            }),
        )
    })?;

    progress(GenerateWorldProgress::new(
        GenerateWorldProgressPhase::Saving,
        "Saving generated Chronicle...",
    ));
    save_game_to_path(&generated.game, &save_path).map_err(|error| {
        command_error(
            "generated_save_failed",
            error.to_string(),
            json!({ "path": save_path.display().to_string() }),
        )
    })?;

    progress(GenerateWorldProgress::new(
        GenerateWorldProgressPhase::Finalizing,
        "Opening the generated Chronicle...",
    ));
    let summary = generated.game.api_game_summary();
    let save_summary = generated
        .game
        .save_summary_view(Some(save_path.display().to_string()));
    let result = GeneratedWorldResultView {
        summary,
        save_summary,
        report: generated.report.clone(),
    };
    let runtime = RuntimeState {
        game: generated.game,
        _data_root: data_root,
        save_path: Some(save_path),
    };
    Ok((runtime, result))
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

fn resolve_workspace_paths(paths: Vec<String>) -> Vec<PathBuf> {
    paths
        .into_iter()
        .map(|path| resolve_workspace_path(&path))
        .collect()
}

fn display_paths(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|path| path.display().to_string())
        .collect()
}

fn default_generation_save_path(profile_id: &str, seed: &str) -> String {
    let profile_slug = slugify_path_part(profile_id.rsplit('.').next().unwrap_or(profile_id));
    let seed_slug = slugify_path_part(seed);
    format!("saves/generated_{profile_slug}_{seed_slug}.json")
}

fn slugify_path_part(value: &str) -> String {
    let slug = value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim_matches('_')
        .to_owned();
    if slug.is_empty() {
        "world".to_owned()
    } else {
        slug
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

    #[test]
    fn generation_save_path_is_deterministic_and_safe() {
        assert_eq!(
            default_generation_save_path(
                "core.world_profile.northbridge_generated_small",
                "northbridge-001"
            ),
            "saves/generated_northbridge_generated_small_northbridge-001.json"
        );
        assert_eq!(
            default_generation_save_path("profile with spaces", "seed/with/slashes"),
            "saves/generated_profile_with_spaces_seed_with_slashes.json"
        );
    }

    #[test]
    fn prepare_resolve_week_job_reserves_running_job() {
        let state = AppState::default();
        let (job_id, game, progress) =
            prepare_resolve_week_job(&state).expect("resolve week job should start");

        assert_eq!(job_id, "resolve-week-1");
        assert!(!game.world.entities.is_empty());
        assert_eq!(progress.job_id, job_id);
        assert_eq!(progress.phase, ResolveWeekProgressPhase::Queued);

        let jobs = lock_resolve_jobs(&state).expect("job store should lock");
        assert_eq!(jobs.active_job_id.as_deref(), Some("resolve-week-1"));
        let job = jobs
            .jobs
            .get("resolve-week-1")
            .expect("job should be recorded");
        assert!(matches!(job.status, JobStatus::Running));
        assert!(job.last_progress.is_some());
    }

    #[test]
    fn prepare_resolve_week_job_rejects_second_active_job() {
        let state = AppState::default();
        prepare_resolve_week_job(&state).expect("first resolve week job should start");
        let error = match prepare_resolve_week_job(&state) {
            Ok(_) => panic!("second resolve week job should be rejected"),
            Err(error) => error,
        };

        assert_eq!(error.code, "resolve_week_already_running");
    }

    #[test]
    fn prepare_generate_world_job_reserves_running_job() {
        let state = AppState::default();
        let (job_id, progress) =
            prepare_generate_world_job(&state).expect("generate world job should start");

        assert_eq!(job_id, "generate-world-1");
        assert_eq!(progress.job_id, job_id);
        assert_eq!(progress.phase, GenerateWorldProgressPhase::Queued);

        let jobs = lock_generate_jobs(&state).expect("job store should lock");
        assert_eq!(jobs.active_job_id.as_deref(), Some("generate-world-1"));
        let job = jobs
            .jobs
            .get("generate-world-1")
            .expect("job should be recorded");
        assert!(matches!(job.status, JobStatus::Running));
        assert!(job.last_progress.is_some());
    }

    #[test]
    fn prepare_generate_world_job_rejects_second_active_job() {
        let state = AppState::default();
        prepare_generate_world_job(&state).expect("first generate world job should start");
        let error = match prepare_generate_world_job(&state) {
            Ok(_) => panic!("second generate world job should be rejected"),
            Err(error) => error,
        };

        assert_eq!(error.code, "generate_world_already_running");
    }

    #[test]
    fn prepare_resolve_week_job_rejects_active_generate_world_job() {
        let state = AppState::default();
        prepare_generate_world_job(&state).expect("generate world job should start");
        let error = match prepare_resolve_week_job(&state) {
            Ok(_) => panic!("resolve week job should wait for generation"),
            Err(error) => error,
        };

        assert_eq!(error.code, "generate_world_already_running");
    }

    #[test]
    fn prepare_generate_world_job_rejects_active_resolve_week_job() {
        let state = AppState::default();
        prepare_resolve_week_job(&state).expect("resolve week job should start");
        let error = match prepare_generate_world_job(&state) {
            Ok(_) => panic!("generate world job should wait for resolution"),
            Err(error) => error,
        };

        assert_eq!(error.code, "resolve_week_already_running");
    }

    #[test]
    fn generate_runtime_world_saves_and_returns_summary() {
        let save_path = temp_save_path("generated_world_success.json");
        let result = generate_runtime_world(GenerateWorldRequest {
            profile_id: "core.world_profile.northbridge_generated_small".to_owned(),
            seed: "northbridge-001".to_owned(),
            save_path: Some(save_path.display().to_string()),
            data_root: None,
            generation_mod_roots: Vec::new(),
        });

        let (runtime, view) = result.expect("generated world should save");
        assert!(save_path.exists());
        assert_eq!(view.report.seed, "northbridge-001");
        assert_eq!(
            view.report.profile_id,
            "core.world_profile.northbridge_generated_small"
        );
        assert_eq!(
            runtime.game.api_game_summary().entity_count,
            view.summary.entity_count
        );
        assert_eq!(runtime.save_path.as_deref(), Some(save_path.as_path()));
        assert!(view.save_summary.path.is_some());
        let _ = std::fs::remove_file(save_path);
    }

    #[test]
    fn generate_runtime_world_unknown_profile_does_not_write_save() {
        let save_path = temp_save_path("generated_world_failure.json");
        let result = generate_runtime_world(GenerateWorldRequest {
            profile_id: "core.world_profile.missing".to_owned(),
            seed: "northbridge-001".to_owned(),
            save_path: Some(save_path.display().to_string()),
            data_root: None,
            generation_mod_roots: Vec::new(),
        });

        assert!(result.is_err());
        let error = result.err().expect("unknown profile should fail");
        assert_eq!(error.code, "generation_failed");
        assert!(!save_path.exists());
    }

    fn temp_save_path(file_name: &str) -> PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();
        std::env::temp_dir()
            .join("life_chronicle_tests")
            .join(format!("{unique}_{file_name}"))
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
            people_directory_view,
            map_directory_view,
            action_menu,
            knowledge,
            rumors,
            today_view,
            activity_board_view,
            entity_page_view,
            week_plan_view,
            story_feed_view,
            plan_preview,
            plan_action_menu,
            npc_plans,
            start_resolve_week,
            resolve_week_job_result,
            resolve_week,
            save_game,
            load_save,
            start_profiles,
            generation_profiles,
            generate_world,
            start_generate_world,
            generate_world_job_result
        ])
        .run(tauri::generate_context!())
        .expect("error while running Life Chronicle");
}
