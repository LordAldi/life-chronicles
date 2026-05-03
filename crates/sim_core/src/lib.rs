use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use indexmap::IndexMap;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

pub const CURRENT_SAVE_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("data root does not exist: {path}")]
    DataRootMissing { path: String },
    #[error("duplicate {kind} `{id}` in {new_path} (first seen in {first_path})")]
    Duplicate {
        kind: &'static str,
        id: String,
        first_path: String,
        new_path: String,
    },
    #[error("unresolved Location.parentID `{parent_id}` on entity `{def_name}`")]
    UnresolvedParent { def_name: String, parent_id: String },
    #[error(
        "unresolved Connections.exits target `{target_def_name}` on entity `{def_name}` exit `{exit}`"
    )]
    UnresolvedConnectionTarget {
        def_name: String,
        exit: String,
        target_def_name: String,
    },
    #[error(
        "Connections.exits target `{target_def_name}` on entity `{def_name}` exit `{exit}` must have TravelNode"
    )]
    ConnectionTargetMissingTravelNode {
        def_name: String,
        exit: String,
        target_def_name: String,
    },
    #[error("invalid Connections.exits on entity `{def_name}` exit `{exit}`: {reason}")]
    InvalidConnection {
        def_name: String,
        exit: String,
        reason: String,
    },
    #[error("action `{action_id}` uses unknown travelPolicy `{travel_policy}`")]
    UnknownTravelPolicy {
        action_id: String,
        travel_policy: String,
    },
    #[error("invalid travel config: {message}")]
    InvalidTravelConfig { message: String },
    #[error("invalid TravelScope on entity `{def_name}`: {message}")]
    InvalidTravelScope { def_name: String, message: String },
    #[error("action `{action_id}` uses unregistered effect type `{effect_type}`")]
    UnregisteredEffect {
        action_id: String,
        effect_type: String,
    },
    #[error("effect `{effect_type}` uses unknown engine primitive")]
    UnknownEngineEffectPrimitive { effect_type: String },
    #[error("effect `{effect_type}` uses unsupported executor `{executor}`")]
    UnknownEffectExecutor {
        effect_type: String,
        executor: String,
    },
    #[error("action `{action_id}` emits unregistered event type `{event_type}`")]
    UnregisteredEvent {
        action_id: String,
        event_type: String,
    },
    #[error("action `{action_id}` uses unregistered requirement type `{requirement_type}`")]
    UnregisteredRequirement {
        action_id: String,
        requirement_type: String,
    },
    #[error("requirement `{requirement_type}` uses unknown engine primitive")]
    UnknownEngineRequirementPrimitive { requirement_type: String },
    #[error("requirement `{requirement_type}` uses unsupported executor `{executor}`")]
    UnknownRequirementExecutor {
        requirement_type: String,
        executor: String,
    },
    #[error("template `{template_id}` has duplicate variant `{variant_id}`")]
    DuplicateTemplateVariant {
        template_id: String,
        variant_id: String,
    },
    #[error("template `{template_id}` must define at least one variant")]
    EmptyTemplateVariants { template_id: String },
    #[error("template `{template_id}` must have a positive total variant weight")]
    ZeroTemplateWeight { template_id: String },
    #[error("reaction `{reaction_id}` references unknown event type `{event_type}`")]
    ReactionUnknownEventType {
        reaction_id: String,
        event_type: String,
    },
    #[error("reaction `{reaction_id}` uses unknown timing `{timing}`")]
    ReactionInvalidTiming { reaction_id: String, timing: String },
    #[error("reaction `{reaction_id}` uses unknown observer scope `{scope}`")]
    ReactionInvalidObserverScope { reaction_id: String, scope: String },
    #[error("reaction `{reaction_id}` uses unregistered effect type `{effect_type}`")]
    ReactionUnregisteredEffect {
        reaction_id: String,
        effect_type: String,
    },
    #[error("reaction `{reaction_id}` uses unsupported effect `{effect_type}`")]
    ReactionUnsupportedEffect {
        reaction_id: String,
        effect_type: String,
    },
    #[error("knowledge topic `{knowledge_id}` references unknown rumor `{rumor_def_name}`")]
    KnowledgeUnknownRumor {
        knowledge_id: String,
        rumor_def_name: String,
    },
    #[error("knowledge topic `{knowledge_id}` has invalid redaction: {message}")]
    KnowledgeInvalidRedaction {
        knowledge_id: String,
        message: String,
    },
    #[error("knowledge topic `{knowledge_id}` redacts unknown entity `{entity_def_name}`")]
    KnowledgeRedactionUnknownEntity {
        knowledge_id: String,
        entity_def_name: String,
    },
    #[error("knowledge topic `{knowledge_id}` redacts unknown action `{action_id}`")]
    KnowledgeRedactionUnknownAction {
        knowledge_id: String,
        action_id: String,
    },
    #[error("action `{action_id}` uses unknown knowledgeGate `{knowledge_id}`")]
    UnknownKnowledgeGate {
        action_id: String,
        knowledge_id: String,
    },
}

#[derive(Debug, Error)]
pub enum AffordanceError {
    #[error("unknown actor `{def_name}`")]
    UnknownActor { def_name: String },
    #[error("unknown target `{def_name}`")]
    UnknownTarget { def_name: String },
}

#[derive(Debug, Error)]
pub enum SaveLoadError {
    #[error("unsupported saveVersion {save_version}; supported saveVersion is {supported_version}")]
    UnsupportedSaveVersion {
        save_version: u32,
        supported_version: u32,
    },
    #[error("malformed save: {message}")]
    MalformedSave { message: String },
    #[error("duplicate saved entity id {id}")]
    DuplicateEntityId { id: u64 },
    #[error("duplicate saved entity defName `{def_name}`")]
    DuplicateEntityDefName { def_name: String },
    #[error("unresolved saved Location.parentID `{parent_id}` on entity `{def_name}`")]
    UnresolvedParent { def_name: String, parent_id: String },
    #[error(
        "unresolved saved Connections.exits target `{target_def_name}` on entity `{def_name}` exit `{exit}`"
    )]
    UnresolvedConnectionTarget {
        def_name: String,
        exit: String,
        target_def_name: String,
    },
    #[error(
        "saved Connections.exits target `{target_def_name}` on entity `{def_name}` exit `{exit}` must have TravelNode"
    )]
    ConnectionTargetMissingTravelNode {
        def_name: String,
        exit: String,
        target_def_name: String,
    },
    #[error("invalid saved Connections.exits on entity `{def_name}` exit `{exit}`: {reason}")]
    InvalidConnection {
        def_name: String,
        exit: String,
        reason: String,
    },
    #[error("unresolved saved Relationship.{field} `{target_def_name}` on entity `{def_name}`")]
    UnresolvedRelationshipEndpoint {
        def_name: String,
        field: String,
        target_def_name: String,
    },
    #[error("invalid saved Relationship on entity `{def_name}`: {message}")]
    InvalidRelationship { def_name: String, message: String },
    #[error("failed to load base data: {message}")]
    BaseLoad { message: String },
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigDefinition {
    pub id: String,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(flatten)]
    pub data: IndexMap<String, Value>,
}

impl ConfigDefinition {
    pub fn display_label(&self) -> &str {
        self.display_name.as_deref().unwrap_or(&self.id)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentRegistryEntry {
    pub component_name: String,
    #[serde(default)]
    pub storage: Option<String>,
    #[serde(default)]
    pub schema: Option<String>,
    #[serde(default)]
    pub indexed_fields: Vec<String>,
    #[serde(default)]
    pub script_access: Option<Value>,
    #[serde(default)]
    pub default_value: Option<Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectDefinition {
    #[serde(rename = "effectType")]
    pub effect_type: String,
    pub display_name: String,
    pub executor: String,
    #[serde(default)]
    pub schema: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub script: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventDefinition {
    #[serde(rename = "eventType")]
    pub event_type: String,
    pub display_name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub default_tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RequirementDefinition {
    #[serde(rename = "requirementType")]
    pub requirement_type: String,
    pub display_name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub schema: Option<String>,
    pub executor: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateDefinition {
    #[serde(rename = "templateID")]
    pub template_id: String,
    pub display_name: String,
    pub variants: Vec<TemplateVariant>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateVariant {
    #[serde(rename = "variantID")]
    pub variant_id: String,
    pub weight: u64,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactionDefinition {
    #[serde(rename = "reactionID")]
    pub reaction_id: String,
    pub display_name: String,
    #[serde(default)]
    pub trigger: ReactionTrigger,
    pub timing: String,
    #[serde(default)]
    pub observer_query: ReactionObserverQuery,
    #[serde(default)]
    pub relationship_requirements: Vec<ReactionRelationshipRequirement>,
    #[serde(default)]
    pub effects: Vec<ActionEffect>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeTopicDefinition {
    #[serde(rename = "knowledgeID")]
    pub knowledge_id: String,
    pub display_name: String,
    pub component: String,
    pub field: String,
    pub minimum: i64,
    #[serde(default)]
    pub related_rumor: Option<String>,
    #[serde(default)]
    pub redactions: Vec<KnowledgeRedaction>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeRedaction {
    #[serde(default)]
    pub entity: Option<String>,
    #[serde(default)]
    pub action: Option<String>,
    #[serde(default)]
    pub component: Option<String>,
    #[serde(default)]
    pub field: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactionTrigger {
    #[serde(default)]
    pub event_types: Vec<String>,
    #[serde(default)]
    pub action_ids: Vec<String>,
    #[serde(default)]
    pub all_tags: Vec<String>,
    #[serde(default)]
    pub any_tags: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactionObserverQuery {
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub share_with: Option<String>,
    #[serde(default)]
    pub all_tags: Vec<String>,
    #[serde(default)]
    pub any_tags: Vec<String>,
    #[serde(default)]
    pub all_components: Vec<String>,
    #[serde(default)]
    pub exclude_source: bool,
    #[serde(default)]
    pub exclude_target: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactionRelationshipRequirement {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub field: String,
    #[serde(default)]
    pub min: Option<i64>,
    #[serde(default)]
    pub max: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityDefinition {
    pub def_name: String,
    pub components: IndexMap<String, Value>,
}

impl EntityDefinition {
    pub fn display_label(&self) -> &str {
        self.components
            .get("Description")
            .and_then(|description| description.get("name"))
            .and_then(Value::as_str)
            .unwrap_or(&self.def_name)
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDefinition {
    #[serde(rename = "actionID")]
    pub action_id: String,
    pub display_name: String,
    #[serde(default)]
    pub category: Option<String>,
    pub cost: Value,
    pub valid_target_query: TargetQuery,
    #[serde(default)]
    pub travel_policy: Option<String>,
    #[serde(default)]
    pub requirements: Vec<ActionRequirement>,
    #[serde(default)]
    pub effects: Vec<ActionEffect>,
    #[serde(default)]
    pub knowledge_gate: Option<String>,
    #[serde(default)]
    pub ai_scoring: Option<Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActionRequirement {
    #[serde(rename = "type")]
    pub requirement_type: String,
    #[serde(flatten)]
    pub data: IndexMap<String, Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActionEffect {
    #[serde(rename = "type")]
    pub effect_type: String,
    #[serde(flatten)]
    pub data: IndexMap<String, Value>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TargetQuery {
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub all_components: Vec<String>,
    #[serde(default)]
    pub all_tags: Vec<String>,
    #[serde(default)]
    pub any_tags: Vec<String>,
    #[serde(default)]
    pub allow_self: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActionAffordance {
    pub action_id: String,
    pub display_name: String,
    pub category: Option<String>,
    pub cost: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActionMenu {
    pub actor_def_name: String,
    pub target_def_name: String,
    pub entries: Vec<ActionMenuEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActionMenuEntry {
    pub action_id: String,
    pub display_name: String,
    pub category: Option<String>,
    pub cost: Value,
    pub is_available: bool,
    pub locked_reasons: Vec<LockedReason>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LockedReason {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Error)]
pub enum InspectionError {
    #[error("unknown entity `{def_name}`")]
    UnknownEntity { def_name: String },
    #[error("unknown actor context `{def_name}`")]
    UnknownActorContext { def_name: String },
    #[error("failed to build action menu for `{actor_def_name}` -> `{target_def_name}`: {message}")]
    ActionMenu {
        actor_def_name: String,
        target_def_name: String,
        message: String,
    },
    #[error(
        "entity `{entity_def_name}` is hidden from `{observer_def_name}` by unknown topic `{knowledge_id}`"
    )]
    HiddenEntity {
        entity_def_name: String,
        observer_def_name: String,
        knowledge_id: String,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoadSummaryView {
    pub configs: Vec<SummaryItemView>,
    pub components: Vec<SummaryItemView>,
    pub effects: Vec<SummaryItemView>,
    pub events: Vec<SummaryItemView>,
    pub requirements: Vec<SummaryItemView>,
    pub templates: Vec<SummaryItemView>,
    pub reactions: Vec<SummaryItemView>,
    pub knowledge: Vec<SummaryItemView>,
    pub entities: Vec<SummaryItemView>,
    pub actions: Vec<SummaryItemView>,
    pub entity_count: usize,
    pub action_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeTopicView {
    pub knowledge_id: String,
    pub display_name: String,
    pub is_known: bool,
    pub related_rumor: Option<EntityReferenceView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SummaryItemView {
    pub id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityInspectionView {
    pub entity_id: EntityId,
    pub def_name: String,
    pub display_name: String,
    pub kind: String,
    pub tags: Vec<String>,
    pub parent_location: Option<EntityReferenceView>,
    pub children: Vec<EntityReferenceView>,
    pub relationships: Vec<RelationshipInspectionView>,
    pub components: Vec<ComponentInspectionView>,
    pub action_menu: Option<ActionMenuInspectionView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityReferenceView {
    pub entity_id: Option<EntityId>,
    pub def_name: String,
    pub display_name: String,
    pub kind: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityDirectoryEntryView {
    pub entity: EntityReferenceView,
    pub parent_location: Option<EntityReferenceView>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComponentInspectionView {
    pub component_name: String,
    pub data: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipInspectionView {
    pub relationship: EntityReferenceView,
    pub direction: String,
    pub source: EntityReferenceView,
    pub target: EntityReferenceView,
    pub fields: IndexMap<String, Value>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionMenuInspectionView {
    pub actor: EntityReferenceView,
    pub target: EntityReferenceView,
    pub entries: Vec<ActionMenuEntryInspectionView>,
    pub available_count: usize,
    pub locked_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionMenuEntryInspectionView {
    pub action_id: String,
    pub display_name: String,
    pub category: Option<String>,
    pub cost: Value,
    pub is_available: bool,
    pub locked_reasons: Vec<LockedReason>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityPanelRequest {
    pub entity_def_name: String,
    #[serde(default)]
    pub actor_context: Option<String>,
    #[serde(default)]
    pub known_only: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityDirectoryRequest {
    #[serde(default)]
    pub actor_context: Option<String>,
    #[serde(default)]
    pub known_only: bool,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub kinds: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionMenuRequest {
    pub actor_def_name: String,
    pub target_def_name: String,
    #[serde(default)]
    pub known_only: bool,
    #[serde(default)]
    pub available_only: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeRequest {
    pub actor_def_name: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanPreviewRequest {
    pub actor_def_name: String,
    #[serde(default)]
    pub picks: Vec<PlanPickInput>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanActionMenuRequest {
    pub actor_def_name: String,
    pub target_def_name: String,
    #[serde(default)]
    pub prior_picks: Vec<PlanPickInput>,
    #[serde(default)]
    pub known_only: bool,
    #[serde(default)]
    pub available_only: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NpcPlanRequest {
    #[serde(default)]
    pub actor_def_name: Option<String>,
    #[serde(default)]
    pub show_candidates: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvePlanRequest {
    pub actor_def_name: String,
    #[serde(default)]
    pub picks: Vec<PlanPickInput>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveWeekRequest {
    pub actor_def_name: String,
    #[serde(default)]
    pub picks: Vec<PlanPickInput>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiErrorView {
    pub code: String,
    pub message: String,
    pub details: Value,
}

impl std::fmt::Display for ApiErrorView {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for ApiErrorView {}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSummaryView {
    pub clock: SaveClock,
    pub configs: Vec<SummaryItemView>,
    pub components: Vec<SummaryItemView>,
    pub effects: Vec<SummaryItemView>,
    pub events: Vec<SummaryItemView>,
    pub requirements: Vec<SummaryItemView>,
    pub templates: Vec<SummaryItemView>,
    pub reactions: Vec<SummaryItemView>,
    pub knowledge: Vec<SummaryItemView>,
    pub entity_count: usize,
    pub action_count: usize,
    pub playable_actors: Vec<EntityReferenceView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityPanelView {
    pub entity: EntityInspectionView,
    pub perspective: Option<EntityReferenceView>,
    pub known_only: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityDirectoryView {
    pub perspective: Option<EntityReferenceView>,
    pub known_only: bool,
    pub entries: Vec<EntityDirectoryEntryView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionMenuPanelView {
    pub actor: EntityReferenceView,
    pub target: EntityReferenceView,
    pub known_only: bool,
    pub available_only: bool,
    pub entries: Vec<ActionMenuEntryInspectionView>,
    pub available_count: usize,
    pub locked_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgePanelView {
    pub actor: EntityReferenceView,
    pub topics: Vec<KnowledgeTopicView>,
    pub known_count: usize,
    pub unknown_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyPlanReportView {
    pub actor: EntityReferenceView,
    pub budget: u64,
    pub used: u64,
    pub remaining: i64,
    pub is_valid: bool,
    pub entries: Vec<WeeklyPlanEntryReportView>,
    pub errors: Vec<ApiErrorView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyPlanEntryReportView {
    pub slot: usize,
    pub action_id: String,
    pub display_name: String,
    pub target: EntityReferenceView,
    pub weekly_action_cost: u64,
    pub action_weekly_cost: u64,
    pub travel_weekly_cost: u64,
    pub total_weekly_cost: u64,
    pub travel: Option<TravelReportView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TravelReportView {
    pub from: EntityReferenceView,
    pub to: EntityReferenceView,
    pub path: Vec<EntityReferenceView>,
    pub weekly_action_cost: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NpcPlanReportView {
    pub actor: EntityReferenceView,
    pub picks: Vec<PlanPickInput>,
    pub plan: WeeklyPlanReportView,
    pub selected_candidate_scores: Vec<NpcPlanSelection>,
    pub considered_candidate_count: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanResolutionReportView {
    pub plan: WeeklyPlanReportView,
    pub commands: Vec<Command>,
    pub event_log: EventLogView,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text_log: RenderedTextLogView,
    pub errors: Vec<ApiErrorView>,
    pub final_clock: SaveClock,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekResolutionReportView {
    pub schedule: WeeklyScheduleReportView,
    pub rounds: Vec<RoundResolutionReportView>,
    pub commands: Vec<Command>,
    pub event_log: EventLogView,
    pub reactions: Vec<ReactionRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text_log: RenderedTextLogView,
    pub errors: Vec<ApiErrorView>,
    pub final_clock: SaveClock,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyScheduleReportView {
    pub player_plan: WeeklyPlanReportView,
    pub npc_plans: Vec<NpcPlanReportView>,
    pub actor_plans: Vec<ScheduledActorPlanReportView>,
    pub round_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduledActorPlanReportView {
    pub actor: EntityReferenceView,
    pub source: ScheduledPlanSource,
    pub picks: Vec<PlanPickInput>,
    pub plan: WeeklyPlanReportView,
    pub selected_candidate_scores: Vec<NpcPlanSelection>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundResolutionReportView {
    pub round: usize,
    pub actor_results: Vec<ActorRoundReportView>,
    pub commands: Vec<Command>,
    pub event_log: EventLogView,
    pub reactions: Vec<ReactionRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text_log: RenderedTextLogView,
    pub errors: Vec<ApiErrorView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActorRoundReportView {
    pub actor: EntityReferenceView,
    pub source: ScheduledPlanSource,
    pub slot: usize,
    pub entry: WeeklyPlanEntryReportView,
    pub commands: Vec<Command>,
    pub event_log: EventLogView,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text_log: RenderedTextLogView,
    pub errors: Vec<ApiErrorView>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventLogView {
    pub events: Vec<EventRecord>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedTextLogView {
    pub rendered_text: Vec<RenderedText>,
}

#[derive(Debug, Copy, Clone, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveClock {
    pub tick: u64,
    pub week: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveModSaveEntry {
    pub mod_id: String,
    pub version: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveData {
    pub save_version: u32,
    pub engine_version: String,
    pub clock: SaveClock,
    pub active_mods: Vec<ActiveModSaveEntry>,
    pub entities: Vec<RuntimeEntity>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSummaryView {
    pub path: Option<String>,
    pub save_version: u32,
    pub engine_version: String,
    pub clock: SaveClock,
    pub active_mods: Vec<ActiveModSaveEntry>,
    pub entity_count: usize,
}

#[derive(Debug, Clone)]
struct TravelRules {
    same_node_weekly_actions: u64,
    default_edge_weekly_actions: u64,
    hierarchy_rules: Vec<HierarchyTravelRule>,
    max_path_edges: usize,
    policies: IndexMap<String, TravelPolicyMode>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum HierarchyMatch {
    SameAncestor,
    DifferentAncestor,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
struct HierarchyTravelRule {
    match_kind: HierarchyMatch,
    level: u64,
    weekly_actions: u64,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum TravelPolicyMode {
    AllowTravelCost,
    LocalOnly,
    NoTravelRequired,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum ReactionObserverScope {
    SameLocation,
    Participants,
    HasTag,
    SharesAnyTagWith,
}

#[derive(Debug, Clone)]
struct TravelEdge {
    exit_name: String,
    target_def_name: String,
    weekly_action_cost: Option<u64>,
}

#[derive(Debug, Clone)]
struct TravelPlanResult {
    travel: Option<TravelEstimate>,
    next_travel_node: Option<String>,
}

#[derive(Debug, Clone)]
struct NpcCandidate {
    action_id: String,
    display_name: String,
    target_def_name: String,
    target_name: String,
    score: i64,
    total_weekly_cost: u64,
}

#[derive(Debug, Clone, Default)]
struct NpcAiScoring {
    base_score: i64,
    repeat_penalty: i64,
    target_tag_scores: IndexMap<String, i64>,
    target_def_name_scores: IndexMap<String, i64>,
    actor_field_scores: Vec<NpcActorFieldScore>,
}

#[derive(Debug, Clone)]
struct NpcActorFieldScore {
    component: String,
    field: String,
    min: Option<i64>,
    max: Option<i64>,
    score: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PlanPickInput {
    pub action_id: String,
    pub target_def_name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NpcWeeklyPlan {
    pub actor_def_name: String,
    pub actor_name: String,
    pub picks: Vec<PlanPickInput>,
    pub plan: WeeklyPlan,
    pub considered_candidate_count: usize,
    pub selected_candidate_scores: Vec<NpcPlanSelection>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NpcPlanSelection {
    pub slot: usize,
    pub action_id: String,
    pub display_name: String,
    pub target_def_name: String,
    pub target_name: String,
    pub score: i64,
    pub total_weekly_cost: u64,
}

#[derive(Debug, Error)]
pub enum NpcPlanningError {
    #[error("unknown NPC actor `{actor_def_name}`")]
    UnknownActor { actor_def_name: String },
    #[error("actor `{actor_def_name}` is not an NPC student")]
    NonNpcActor { actor_def_name: String },
    #[error("action `{action_id}` has invalid aiScoring: {message}")]
    InvalidAiScoring { action_id: String, message: String },
    #[error("NPC planner failed for `{actor_def_name}`: {message}")]
    PlannerFailed {
        actor_def_name: String,
        message: String,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeeklyPlan {
    pub actor_def_name: String,
    pub budget: u64,
    pub used: u64,
    pub remaining: i64,
    pub entries: Vec<WeeklyPlanEntry>,
    pub is_valid: bool,
    pub errors: Vec<PlanValidationError>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeeklyPlanEntry {
    pub slot: usize,
    pub action_id: String,
    pub display_name: String,
    pub target_def_name: String,
    pub target_name: String,
    pub weekly_action_cost: u64,
    pub action_weekly_cost: u64,
    pub travel_weekly_cost: u64,
    pub total_weekly_cost: u64,
    pub travel: Option<TravelEstimate>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TravelEstimate {
    pub from_def_name: String,
    pub to_def_name: String,
    pub path: Vec<String>,
    pub weekly_action_cost: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PlanResolution {
    pub plan: WeeklyPlan,
    pub commands: Vec<Command>,
    pub events: Vec<EventRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text: Vec<RenderedText>,
    pub errors: Vec<ResolutionError>,
    pub resolved_game: LoadedGame,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeeklySchedule {
    pub player_plan: WeeklyPlan,
    pub npc_plans: Vec<NpcWeeklyPlan>,
    pub actor_plans: Vec<ScheduledActorPlan>,
    pub round_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ScheduledActorPlan {
    pub actor_def_name: String,
    pub actor_name: String,
    pub source: ScheduledPlanSource,
    pub picks: Vec<PlanPickInput>,
    pub plan: WeeklyPlan,
    pub selected_candidate_scores: Vec<NpcPlanSelection>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ScheduledPlanSource {
    Player,
    Npc,
}

#[derive(Debug, Error)]
pub enum WeeklyScheduleError {
    #[error("player weekly plan is invalid")]
    InvalidPlayerPlan { plan: WeeklyPlan },
    #[error("NPC planning failed: {source}")]
    NpcPlanning { source: NpcPlanningError },
}

#[derive(Debug, Error)]
pub enum WeekResolutionFailure {
    #[error(transparent)]
    Schedule(#[from] WeeklyScheduleError),
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WeekResolution {
    pub schedule: WeeklySchedule,
    pub rounds: Vec<RoundResolution>,
    pub commands: Vec<Command>,
    pub events: Vec<EventRecord>,
    pub reactions: Vec<ReactionRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text: Vec<RenderedText>,
    pub errors: Vec<ResolutionError>,
    pub resolved_game: LoadedGame,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RoundResolution {
    pub round: usize,
    pub actor_results: Vec<ActorRoundResolution>,
    pub commands: Vec<Command>,
    pub events: Vec<EventRecord>,
    pub reactions: Vec<ReactionRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text: Vec<RenderedText>,
    pub errors: Vec<ResolutionError>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActorRoundResolution {
    pub actor_def_name: String,
    pub actor_name: String,
    pub source: ScheduledPlanSource,
    pub slot: usize,
    pub entry: WeeklyPlanEntry,
    pub commands: Vec<Command>,
    pub events: Vec<EventRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text: Vec<RenderedText>,
    pub errors: Vec<ResolutionError>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum Command {
    ModifyComponentField {
        slot: usize,
        action_id: String,
        entity_def_name: String,
        component: String,
        field: String,
        delta: i64,
    },
    ModifyRelationshipField {
        slot: usize,
        action_id: String,
        source_def_name: String,
        target_def_name: String,
        field: String,
        delta: i64,
        create_if_missing: bool,
    },
    CreateOutputRequest {
        slot: usize,
        action_id: String,
        template_id: String,
        bindings: IndexMap<String, String>,
        audience: String,
    },
    EmitEvent {
        slot: usize,
        action_id: String,
        event_type: String,
        source_def_name: String,
        target_def_name: String,
        location_ref_def_name: String,
        tags: Vec<String>,
        payload: Value,
    },
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StateChange {
    pub entity_def_name: String,
    pub component: String,
    pub field: String,
    pub before: Value,
    pub after: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct OutputRequest {
    pub slot: usize,
    pub action_id: String,
    pub template_id: String,
    pub bindings: IndexMap<String, String>,
    pub audience: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RenderedText {
    pub slot: usize,
    pub action_id: String,
    pub template_id: String,
    pub variant_id: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct EventRecord {
    pub sequence: usize,
    pub slot: usize,
    pub action_id: String,
    pub event_type: String,
    pub source: String,
    pub target: String,
    pub location: String,
    pub tags: Vec<String>,
    pub payload: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReactionRecord {
    pub sequence: usize,
    pub round: usize,
    pub timing: ReactionTiming,
    pub reaction_id: String,
    pub event_sequence: usize,
    pub observer_def_name: String,
    pub source_def_name: String,
    pub target_def_name: String,
    pub commands: Vec<Command>,
    pub changes: Vec<StateChange>,
    pub errors: Vec<ResolutionError>,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ReactionTiming {
    SameRoundPost,
    NextRoundStart,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum ResolutionError {
    InvalidEffectDelta {
        slot: usize,
        action_id: String,
    },
    UnknownEffectEntity {
        slot: usize,
        action_id: String,
        entity_ref: String,
    },
    MissingRelationship {
        slot: usize,
        action_id: String,
        source_def_name: String,
        target_def_name: String,
    },
    InvalidEffectData {
        slot: usize,
        action_id: String,
        effect_type: String,
        field: String,
    },
    UnsupportedEffectExecutor {
        slot: usize,
        action_id: String,
        effect_type: String,
        executor: String,
    },
    MissingTemplate {
        slot: usize,
        action_id: String,
        template_id: String,
    },
    UnknownTemplateBinding {
        slot: usize,
        action_id: String,
        template_id: String,
        binding: String,
    },
    UnknownOutputEntity {
        slot: usize,
        action_id: String,
        template_id: String,
        binding: String,
        entity_def_name: String,
    },
    UnsupportedPlaceholder {
        slot: usize,
        action_id: String,
        template_id: String,
        placeholder: String,
    },
    InvalidComponentShape {
        entity_def_name: String,
        component: String,
    },
    NonNumericField {
        entity_def_name: String,
        component: String,
        field: String,
    },
}

impl std::fmt::Display for ResolutionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidEffectDelta { slot, action_id } => write!(
                formatter,
                "Slot {slot}: action {action_id} has an invalid non-integer effect delta."
            ),
            Self::UnknownEffectEntity {
                slot,
                action_id,
                entity_ref,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} references unknown effect entity `{entity_ref}`."
            ),
            Self::MissingRelationship {
                slot,
                action_id,
                source_def_name,
                target_def_name,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} could not find relationship {source_def_name} -> {target_def_name}."
            ),
            Self::InvalidEffectData {
                slot,
                action_id,
                effect_type,
                field,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} effect {effect_type} has invalid or missing field `{field}`."
            ),
            Self::UnsupportedEffectExecutor {
                slot,
                action_id,
                effect_type,
                executor,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} effect {effect_type} uses unsupported executor `{executor}`."
            ),
            Self::MissingTemplate {
                slot,
                action_id,
                template_id,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} references missing template `{template_id}`."
            ),
            Self::UnknownTemplateBinding {
                slot,
                action_id,
                template_id,
                binding,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} template {template_id} references unknown binding `{binding}`."
            ),
            Self::UnknownOutputEntity {
                slot,
                action_id,
                template_id,
                binding,
                entity_def_name,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} template {template_id} binding `{binding}` references unknown entity `{entity_def_name}`."
            ),
            Self::UnsupportedPlaceholder {
                slot,
                action_id,
                template_id,
                placeholder,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} template {template_id} has unsupported placeholder `{placeholder}`."
            ),
            Self::InvalidComponentShape {
                entity_def_name,
                component,
            } => write!(
                formatter,
                "{entity_def_name}.{component} is not an object component."
            ),
            Self::NonNumericField {
                entity_def_name,
                component,
                field,
            } => write!(
                formatter,
                "{entity_def_name}.{component}.{field} is not an integer field."
            ),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum PlanValidationError {
    UnknownActor {
        actor_def_name: String,
    },
    UnknownTarget {
        slot: usize,
        target_def_name: String,
    },
    UnknownAction {
        slot: usize,
        action_id: String,
    },
    UnavailableActionTarget {
        slot: usize,
        action_id: String,
        actor_def_name: String,
        actor_name: String,
        target_def_name: String,
        target_name: String,
        locked_reason: Option<String>,
    },
    InvalidWeeklyActionCost {
        slot: usize,
        action_id: String,
    },
    BudgetExceeded {
        budget: u64,
        used: u64,
    },
    MissingActorLocation {
        actor_def_name: String,
    },
    NoTravelPath {
        slot: usize,
        from_def_name: String,
        to_def_name: String,
    },
    BlockedTravelPolicy {
        slot: usize,
        action_id: String,
        travel_policy: String,
        from_def_name: String,
        to_def_name: String,
        weekly_action_cost: u64,
    },
    InvalidTravelConfig {
        message: String,
    },
    UnknownTravelPolicy {
        slot: usize,
        action_id: String,
        travel_policy: String,
    },
}

impl std::fmt::Display for PlanValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownActor { actor_def_name } => {
                write!(formatter, "Unknown actor {actor_def_name}.")
            }
            Self::UnknownTarget {
                slot,
                target_def_name,
            } => write!(formatter, "Slot {slot}: unknown target {target_def_name}."),
            Self::UnknownAction { slot, action_id } => {
                write!(formatter, "Slot {slot}: unknown action {action_id}.")
            }
            Self::UnavailableActionTarget {
                action_id,
                actor_name,
                target_name,
                locked_reason,
                ..
            } => {
                if let Some(reason) = locked_reason {
                    let has_terminal_punctuation =
                        matches!(reason.chars().last(), Some('.') | Some('!') | Some('?'));
                    if has_terminal_punctuation {
                        write!(
                            formatter,
                            "Action {action_id} is not available for {actor_name} -> {target_name}: {reason}"
                        )
                    } else {
                        write!(
                            formatter,
                            "Action {action_id} is not available for {actor_name} -> {target_name}: {reason}."
                        )
                    }
                } else {
                    write!(
                        formatter,
                        "Action {action_id} is not available for {actor_name} -> {target_name}."
                    )
                }
            }
            Self::InvalidWeeklyActionCost { slot, action_id } => write!(
                formatter,
                "Slot {slot}: action {action_id} has invalid or missing cost.weeklyActions."
            ),
            Self::BudgetExceeded { budget, used } => {
                write!(
                    formatter,
                    "Plan uses {used} actions but budget is {budget}."
                )
            }
            Self::MissingActorLocation { actor_def_name } => write!(
                formatter,
                "Actor {actor_def_name} does not have a travel location."
            ),
            Self::NoTravelPath {
                slot,
                from_def_name,
                to_def_name,
            } => write!(
                formatter,
                "Slot {slot}: no travel path from {from_def_name} to {to_def_name}."
            ),
            Self::BlockedTravelPolicy {
                slot,
                action_id,
                travel_policy,
                from_def_name,
                to_def_name,
                weekly_action_cost,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} travelPolicy {travel_policy} blocks travel from {from_def_name} to {to_def_name} costing {weekly_action_cost} actions."
            ),
            Self::InvalidTravelConfig { message } => {
                write!(formatter, "Invalid travel config: {message}.")
            }
            Self::UnknownTravelPolicy {
                slot,
                action_id,
                travel_policy,
            } => write!(
                formatter,
                "Slot {slot}: action {action_id} uses unknown travelPolicy {travel_policy}."
            ),
        }
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash, Deserialize, Serialize)]
pub struct EntityId(pub u64);

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeEntity {
    pub id: EntityId,
    pub def_name: String,
    pub components: IndexMap<String, Value>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct World {
    pub entities: Vec<RuntimeEntity>,
    pub def_name_index: IndexMap<String, EntityId>,
    pub component_index: IndexMap<String, Vec<EntityId>>,
    pub tag_index: IndexMap<String, Vec<EntityId>>,
    pub location_children_index: IndexMap<String, Vec<EntityId>>,
}

impl World {
    fn instantiate(entity_definitions: &IndexMap<String, EntityDefinition>) -> Self {
        let mut world = Self::default();

        for (index, definition) in entity_definitions.values().enumerate() {
            let id = EntityId(index as u64 + 1);
            world.def_name_index.insert(definition.def_name.clone(), id);

            for component_name in definition.components.keys() {
                world
                    .component_index
                    .entry(component_name.clone())
                    .or_default()
                    .push(id);
            }

            for tag in tag_values(&definition.components) {
                world.tag_index.entry(tag.to_owned()).or_default().push(id);
            }

            if let Some(parent_id) = location_parent_id(definition) {
                world
                    .location_children_index
                    .entry(parent_id.to_owned())
                    .or_default()
                    .push(id);
            }

            world.entities.push(RuntimeEntity {
                id,
                def_name: definition.def_name.clone(),
                components: definition.components.clone(),
            });
        }

        world
    }

    pub fn entity_id_for_def(&self, def_name: &str) -> Option<EntityId> {
        self.def_name_index.get(def_name).copied()
    }

    pub fn entity(&self, entity_id: EntityId) -> Option<&RuntimeEntity> {
        let index = entity_id.0.checked_sub(1)? as usize;
        self.entities.get(index)
    }

    pub fn entity_mut(&mut self, entity_id: EntityId) -> Option<&mut RuntimeEntity> {
        let index = entity_id.0.checked_sub(1)? as usize;
        self.entities.get_mut(index)
    }

    pub fn entity_for_def(&self, def_name: &str) -> Option<&RuntimeEntity> {
        self.entity_id_for_def(def_name)
            .and_then(|entity_id| self.entity(entity_id))
    }

    pub fn entities_with_component(&self, component_name: &str) -> &[EntityId] {
        self.component_index
            .get(component_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn entities_with_tag(&self, tag: &str) -> &[EntityId] {
        self.tag_index.get(tag).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn children_of(&self, parent_def_name: &str) -> &[EntityId] {
        self.location_children_index
            .get(parent_def_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn rebuild_indexes(&mut self) {
        self.def_name_index.clear();
        self.component_index.clear();
        self.tag_index.clear();
        self.location_children_index.clear();

        for entity in &self.entities {
            self.def_name_index
                .insert(entity.def_name.clone(), entity.id);

            for component_name in entity.components.keys() {
                self.component_index
                    .entry(component_name.clone())
                    .or_default()
                    .push(entity.id);
            }

            for tag in tag_values(&entity.components) {
                self.tag_index
                    .entry(tag.to_owned())
                    .or_default()
                    .push(entity.id);
            }

            if let Some(parent_id) = location_parent_id_from_components(&entity.components) {
                self.location_children_index
                    .entry(parent_id.to_owned())
                    .or_default()
                    .push(entity.id);
            }
        }
    }

    pub fn matches_target_query(
        &self,
        actor_id: EntityId,
        target_id: EntityId,
        query: &TargetQuery,
    ) -> bool {
        if actor_id == target_id && query.allow_self == Some(false) {
            return false;
        }

        let Some(target) = self.entity(target_id) else {
            return false;
        };

        if let Some(target_kind) = query.target.as_deref() {
            if target_kind == "self" {
                if actor_id != target_id {
                    return false;
                }
            } else if target.def_name != target_kind {
                return false;
            }
        }

        if !query
            .all_components
            .iter()
            .all(|component_name| target.components.contains_key(component_name))
        {
            return false;
        }

        let target_tags = tag_values(&target.components);

        if !query
            .all_tags
            .iter()
            .all(|required_tag| target_tags.contains(&required_tag.as_str()))
        {
            return false;
        }

        if !query.any_tags.is_empty()
            && !query
                .any_tags
                .iter()
                .any(|accepted_tag| target_tags.contains(&accepted_tag.as_str()))
        {
            return false;
        }

        true
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct LoadedGame {
    pub configs: IndexMap<String, ConfigDefinition>,
    pub components: IndexMap<String, ComponentRegistryEntry>,
    pub effect_definitions: IndexMap<String, EffectDefinition>,
    pub event_definitions: IndexMap<String, EventDefinition>,
    pub requirement_definitions: IndexMap<String, RequirementDefinition>,
    pub templates: IndexMap<String, TemplateDefinition>,
    pub reaction_definitions: IndexMap<String, ReactionDefinition>,
    pub knowledge_definitions: IndexMap<String, KnowledgeTopicDefinition>,
    pub entity_definitions: IndexMap<String, EntityDefinition>,
    pub actions: IndexMap<String, ActionDefinition>,
    pub world: World,
    pub clock: SaveClock,
}

impl LoadedGame {
    pub fn to_save_data(&self) -> SaveData {
        SaveData {
            save_version: CURRENT_SAVE_VERSION,
            engine_version: env!("CARGO_PKG_VERSION").to_owned(),
            clock: self.clock,
            active_mods: vec![ActiveModSaveEntry {
                mod_id: "core".to_owned(),
                version: env!("CARGO_PKG_VERSION").to_owned(),
            }],
            entities: self.world.entities.clone(),
        }
    }

    pub fn save_summary_view(&self, path: Option<String>) -> SaveSummaryView {
        let save = self.to_save_data();
        SaveSummaryView {
            path,
            save_version: save.save_version,
            engine_version: save.engine_version,
            clock: save.clock,
            active_mods: save.active_mods,
            entity_count: save.entities.len(),
        }
    }

    pub fn from_save_data(
        mut base_game: LoadedGame,
        save: SaveData,
    ) -> std::result::Result<LoadedGame, SaveLoadError> {
        if save.save_version != CURRENT_SAVE_VERSION {
            return Err(SaveLoadError::UnsupportedSaveVersion {
                save_version: save.save_version,
                supported_version: CURRENT_SAVE_VERSION,
            });
        }

        validate_saved_entities(&save.entities)?;

        base_game.clock = save.clock;
        base_game.world = World {
            entities: save.entities,
            ..World::default()
        };
        base_game.world.rebuild_indexes();

        Ok(base_game)
    }

    pub fn load_summary_view(&self) -> LoadSummaryView {
        LoadSummaryView {
            configs: self
                .configs
                .values()
                .map(|config| SummaryItemView {
                    id: config.id.clone(),
                    display_name: config.display_label().to_owned(),
                })
                .collect(),
            components: self
                .components
                .values()
                .map(|component| SummaryItemView {
                    id: component.component_name.clone(),
                    display_name: component.component_name.clone(),
                })
                .collect(),
            effects: self
                .effect_definitions
                .values()
                .map(|effect| SummaryItemView {
                    id: effect.effect_type.clone(),
                    display_name: effect.display_name.clone(),
                })
                .collect(),
            events: self
                .event_definitions
                .values()
                .map(|event| SummaryItemView {
                    id: event.event_type.clone(),
                    display_name: event.display_name.clone(),
                })
                .collect(),
            requirements: self
                .requirement_definitions
                .values()
                .map(|requirement| SummaryItemView {
                    id: requirement.requirement_type.clone(),
                    display_name: requirement.display_name.clone(),
                })
                .collect(),
            templates: self
                .templates
                .values()
                .map(|template| SummaryItemView {
                    id: template.template_id.clone(),
                    display_name: template.display_name.clone(),
                })
                .collect(),
            reactions: self
                .reaction_definitions
                .values()
                .map(|reaction| SummaryItemView {
                    id: reaction.reaction_id.clone(),
                    display_name: reaction.display_name.clone(),
                })
                .collect(),
            knowledge: self
                .knowledge_definitions
                .values()
                .map(|knowledge| SummaryItemView {
                    id: knowledge.knowledge_id.clone(),
                    display_name: knowledge.display_name.clone(),
                })
                .collect(),
            entities: self
                .world
                .entities
                .iter()
                .map(|entity| SummaryItemView {
                    id: entity.def_name.clone(),
                    display_name: description_field(entity, "name"),
                })
                .collect(),
            actions: self
                .actions
                .values()
                .map(|action| SummaryItemView {
                    id: action.action_id.clone(),
                    display_name: action.display_name.clone(),
                })
                .collect(),
            entity_count: self.world.entities.len(),
            action_count: self.actions.len(),
        }
    }

    pub fn api_game_summary(&self) -> GameSummaryView {
        let summary = self.load_summary_view();
        let playable_actors = self
            .world
            .entities
            .iter()
            .filter(|entity| tag_values(&entity.components).contains(&"player"))
            .map(|entity| self.entity_reference_view(&entity.def_name))
            .collect();

        GameSummaryView {
            clock: self.clock,
            configs: summary.configs,
            components: summary.components,
            effects: summary.effects,
            events: summary.events,
            requirements: summary.requirements,
            templates: summary.templates,
            reactions: summary.reactions,
            knowledge: summary.knowledge,
            entity_count: summary.entity_count,
            action_count: summary.action_count,
            playable_actors,
        }
    }

    pub fn api_entity_panel(
        &self,
        request: EntityPanelRequest,
    ) -> std::result::Result<EntityPanelView, ApiErrorView> {
        let entity = if request.known_only {
            let observer = request.actor_context.as_deref().ok_or_else(|| {
                api_error(
                    "missing_actor_context",
                    "known-only entity panels require actorContext",
                    serde_json::json!({ "entityDefName": request.entity_def_name }),
                )
            })?;
            self.inspect_entity_known_to(&request.entity_def_name, observer)
        } else {
            self.inspect_entity(&request.entity_def_name, request.actor_context.as_deref())
        }
        .map_err(api_error_from_inspection)?;

        let perspective = request
            .actor_context
            .as_deref()
            .map(|actor_def_name| self.entity_reference_view(actor_def_name));

        Ok(EntityPanelView {
            entity,
            perspective,
            known_only: request.known_only,
        })
    }

    pub fn api_entity_directory(
        &self,
        request: EntityDirectoryRequest,
    ) -> std::result::Result<EntityDirectoryView, ApiErrorView> {
        let observer = if request.known_only {
            Some(request.actor_context.as_deref().ok_or_else(|| {
                api_error(
                    "missing_actor_context",
                    "known-only entity directories require actorContext",
                    serde_json::json!({}),
                )
            })?)
        } else {
            request.actor_context.as_deref()
        };

        if let Some(observer_def_name) = observer {
            if self.world.entity_for_def(observer_def_name).is_none() {
                return Err(api_error(
                    "unknown_actor",
                    format!("unknown actor `{observer_def_name}`"),
                    serde_json::json!({ "actorDefName": observer_def_name }),
                ));
            }
        }

        let entries = self
            .world
            .entities
            .iter()
            .filter(|entity| {
                if let Some(observer_def_name) = observer {
                    if request.known_only
                        && self.is_entity_hidden_from(&entity.def_name, observer_def_name)
                    {
                        return false;
                    }
                }

                let reference = self.entity_reference_view(&entity.def_name);
                if !request.kinds.is_empty()
                    && !request.kinds.iter().any(|kind| kind == &reference.kind)
                {
                    return false;
                }
                if !request.tags.is_empty()
                    && !reference
                        .tags
                        .iter()
                        .any(|tag| request.tags.iter().any(|requested| requested == tag))
                {
                    return false;
                }
                true
            })
            .map(|entity| self.entity_directory_entry_view(&entity.def_name))
            .collect();

        Ok(EntityDirectoryView {
            perspective: observer.map(|def_name| self.entity_reference_view(def_name)),
            known_only: request.known_only,
            entries,
        })
    }

    pub fn api_action_menu(
        &self,
        request: ActionMenuRequest,
    ) -> std::result::Result<ActionMenuPanelView, ApiErrorView> {
        let menu = if request.known_only {
            self.action_menu_known_to(&request.actor_def_name, &request.target_def_name)
        } else {
            self.action_menu(&request.actor_def_name, &request.target_def_name)
        }
        .map_err(api_error_from_anyhow)?;

        Ok(self.action_menu_panel_from_menu(menu, request.known_only, request.available_only))
    }

    pub fn api_knowledge(
        &self,
        request: KnowledgeRequest,
    ) -> std::result::Result<KnowledgePanelView, ApiErrorView> {
        if self.world.entity_for_def(&request.actor_def_name).is_none() {
            return Err(api_error(
                "unknown_actor",
                format!("unknown actor `{}`", request.actor_def_name),
                serde_json::json!({ "actorDefName": request.actor_def_name }),
            ));
        }

        let topics = self
            .known_topics_for_actor(&request.actor_def_name)
            .map_err(api_error_from_anyhow)?;
        let known_count = topics.iter().filter(|topic| topic.is_known).count();
        let unknown_count = topics.len().saturating_sub(known_count);

        Ok(KnowledgePanelView {
            actor: self.entity_reference_view(&request.actor_def_name),
            topics,
            known_count,
            unknown_count,
        })
    }

    pub fn api_plan_preview(&self, request: PlanPreviewRequest) -> WeeklyPlanReportView {
        let plan = self.build_weekly_plan(&request.actor_def_name, &request.picks);
        self.weekly_plan_report(&plan)
    }

    pub fn api_plan_action_menu(
        &self,
        request: PlanActionMenuRequest,
    ) -> std::result::Result<ActionMenuPanelView, ApiErrorView> {
        let validation_game =
            self.validation_game_after_plan_prefix(&request.actor_def_name, &request.prior_picks);

        validation_game.api_action_menu(ActionMenuRequest {
            actor_def_name: request.actor_def_name,
            target_def_name: request.target_def_name,
            known_only: request.known_only,
            available_only: request.available_only,
        })
    }

    pub fn api_npc_plans(
        &self,
        request: NpcPlanRequest,
    ) -> std::result::Result<Vec<NpcPlanReportView>, ApiErrorView> {
        let plans = if let Some(actor_def_name) = request.actor_def_name.as_deref() {
            vec![
                self.build_npc_weekly_plan(actor_def_name)
                    .map_err(api_error_from_npc_planning)?,
            ]
        } else {
            self.build_npc_weekly_plans()
                .map_err(api_error_from_npc_planning)?
        };

        Ok(plans
            .iter()
            .map(|plan| self.npc_plan_report(plan, request.show_candidates))
            .collect())
    }

    pub fn api_resolve_plan(
        &self,
        request: ResolvePlanRequest,
    ) -> std::result::Result<PlanResolutionReportView, ApiErrorView> {
        match self.resolve_weekly_plan(&request.actor_def_name, &request.picks) {
            Ok(resolution) => Ok(resolution.resolved_game.plan_resolution_report(&resolution)),
            Err(plan) => Err(api_error(
                "invalid_plan",
                "weekly plan is invalid",
                serde_json::to_value(self.weekly_plan_report(&plan)).unwrap_or(Value::Null),
            )),
        }
    }

    pub fn api_resolve_week(
        &self,
        request: ResolveWeekRequest,
    ) -> std::result::Result<WeekResolutionReportView, ApiErrorView> {
        self.api_resolve_week_with_resolved_game(request)
            .map(|(report, _)| report)
    }

    pub fn api_resolve_week_with_resolved_game(
        &self,
        request: ResolveWeekRequest,
    ) -> std::result::Result<(WeekResolutionReportView, LoadedGame), ApiErrorView> {
        match self.resolve_week(&request.actor_def_name, &request.picks) {
            Ok(resolution) => {
                let report = resolution.resolved_game.week_resolution_report(&resolution);
                Ok((report, resolution.resolved_game))
            }
            Err(WeekResolutionFailure::Schedule(WeeklyScheduleError::InvalidPlayerPlan {
                plan,
            })) => Err(api_error(
                "invalid_player_plan",
                "player weekly plan is invalid",
                serde_json::to_value(self.weekly_plan_report(&plan)).unwrap_or(Value::Null),
            )),
            Err(WeekResolutionFailure::Schedule(WeeklyScheduleError::NpcPlanning { source })) => {
                Err(api_error_from_npc_planning(source))
            }
        }
    }

    pub fn inspect_entity(
        &self,
        entity_def_name: &str,
        actor_context: Option<&str>,
    ) -> std::result::Result<EntityInspectionView, InspectionError> {
        let entity = self.world.entity_for_def(entity_def_name).ok_or_else(|| {
            InspectionError::UnknownEntity {
                def_name: entity_def_name.to_owned(),
            }
        })?;

        if let Some(actor_def_name) = actor_context {
            if self.world.entity_for_def(actor_def_name).is_none() {
                return Err(InspectionError::UnknownActorContext {
                    def_name: actor_def_name.to_owned(),
                });
            }
        }

        let parent_location = location_parent_id_from_components(&entity.components)
            .map(|parent_def_name| self.entity_reference_view(parent_def_name));
        let children = self
            .world
            .children_of(entity_def_name)
            .iter()
            .filter_map(|entity_id| self.world.entity(*entity_id))
            .map(|child| self.entity_reference_view(&child.def_name))
            .collect();
        let components = entity
            .components
            .iter()
            .map(|(component_name, data)| ComponentInspectionView {
                component_name: component_name.clone(),
                data: data.clone(),
            })
            .collect();
        let relationships = self.relationship_views_for(entity_def_name);
        let action_menu = actor_context
            .map(|actor_def_name| self.action_menu_inspection_view(actor_def_name, entity_def_name))
            .transpose()?;

        Ok(EntityInspectionView {
            entity_id: entity.id,
            def_name: entity.def_name.clone(),
            display_name: description_field(entity, "name"),
            kind: self.entity_kind(entity).to_owned(),
            tags: tag_values(&entity.components)
                .into_iter()
                .map(str::to_owned)
                .collect(),
            parent_location,
            children,
            relationships,
            components,
            action_menu,
        })
    }

    pub fn actor_knows_topic(&self, actor_def_name: &str, knowledge_id: &str) -> Result<bool> {
        let Some(topic) = self.knowledge_definitions.get(knowledge_id) else {
            return Err(anyhow::anyhow!("unknown knowledge topic `{knowledge_id}`"));
        };
        if self.world.entity_for_def(actor_def_name).is_none() {
            return Err(anyhow::anyhow!("unknown actor `{actor_def_name}`"));
        }

        Ok(self.entity_field_at_least(
            actor_def_name,
            &topic.component,
            &topic.field,
            topic.minimum,
        ))
    }

    pub fn known_topics_for_actor(&self, actor_def_name: &str) -> Result<Vec<KnowledgeTopicView>> {
        if self.world.entity_for_def(actor_def_name).is_none() {
            return Err(anyhow::anyhow!("unknown actor `{actor_def_name}`"));
        }

        self.knowledge_definitions
            .values()
            .map(|topic| {
                Ok(KnowledgeTopicView {
                    knowledge_id: topic.knowledge_id.clone(),
                    display_name: topic.display_name.clone(),
                    is_known: self.actor_knows_topic(actor_def_name, &topic.knowledge_id)?,
                    related_rumor: topic
                        .related_rumor
                        .as_deref()
                        .map(|def_name| self.entity_reference_view(def_name)),
                })
            })
            .collect()
    }

    pub fn inspect_entity_known_to(
        &self,
        entity_def_name: &str,
        observer_def_name: &str,
    ) -> std::result::Result<EntityInspectionView, InspectionError> {
        if self.world.entity_for_def(observer_def_name).is_none() {
            return Err(InspectionError::UnknownActorContext {
                def_name: observer_def_name.to_owned(),
            });
        }

        for topic in self.unknown_topics_for_actor(observer_def_name) {
            if topic.related_rumor.as_deref() == Some(entity_def_name) {
                return Err(InspectionError::HiddenEntity {
                    entity_def_name: entity_def_name.to_owned(),
                    observer_def_name: observer_def_name.to_owned(),
                    knowledge_id: topic.knowledge_id.clone(),
                });
            }
        }

        let mut view = self.inspect_entity(entity_def_name, Some(observer_def_name))?;
        self.apply_known_inspection_redactions(&mut view, observer_def_name)?;
        view.action_menu =
            Some(self.action_menu_inspection_view_known_to(observer_def_name, entity_def_name)?);

        Ok(view)
    }

    pub fn action_menu_known_to(
        &self,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> Result<ActionMenu> {
        let mut menu = self.action_menu(actor_def_name, target_def_name)?;
        let hidden_actions = self.hidden_action_ids_for_actor(actor_def_name);
        menu.entries.retain(|entry| {
            !hidden_actions
                .iter()
                .any(|action_id| action_id == &entry.action_id)
        });
        Ok(menu)
    }

    fn is_entity_hidden_from(&self, entity_def_name: &str, observer_def_name: &str) -> bool {
        self.unknown_topics_for_actor(observer_def_name)
            .iter()
            .any(|topic| topic.related_rumor.as_deref() == Some(entity_def_name))
    }

    fn action_menu_inspection_view_known_to(
        &self,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> std::result::Result<ActionMenuInspectionView, InspectionError> {
        let menu = self
            .action_menu_known_to(actor_def_name, target_def_name)
            .map_err(|error| InspectionError::ActionMenu {
                actor_def_name: actor_def_name.to_owned(),
                target_def_name: target_def_name.to_owned(),
                message: error.to_string(),
            })?;
        let available_count = menu
            .entries
            .iter()
            .filter(|entry| entry.is_available)
            .count();
        let locked_count = menu.entries.len().saturating_sub(available_count);

        Ok(ActionMenuInspectionView {
            actor: self.entity_reference_view(actor_def_name),
            target: self.entity_reference_view(target_def_name),
            entries: menu
                .entries
                .into_iter()
                .map(|entry| ActionMenuEntryInspectionView {
                    action_id: entry.action_id,
                    display_name: entry.display_name,
                    category: entry.category,
                    cost: entry.cost,
                    is_available: entry.is_available,
                    locked_reasons: entry.locked_reasons,
                })
                .collect(),
            available_count,
            locked_count,
        })
    }

    fn apply_known_inspection_redactions(
        &self,
        view: &mut EntityInspectionView,
        observer_def_name: &str,
    ) -> std::result::Result<(), InspectionError> {
        let unknown_topics = self.unknown_topics_for_actor(observer_def_name);
        view.components = view
            .components
            .drain(..)
            .filter_map(|mut component| {
                if component.component_name == "Knowledge" && view.def_name != observer_def_name {
                    return None;
                }
                if component.component_name == "Knowledge" {
                    self.redact_unknown_knowledge_fields(&mut component, observer_def_name);
                }
                for topic in &unknown_topics {
                    for redaction in &topic.redactions {
                        if redaction.entity.as_deref() != Some(&view.def_name) {
                            continue;
                        }
                        if redaction.component.as_deref() != Some(&component.component_name) {
                            continue;
                        }
                        if let Some(field) = redaction.field.as_deref() {
                            if let Some(object) = component.data.as_object_mut() {
                                object.remove(field);
                            }
                        } else {
                            return None;
                        }
                    }
                }
                Some(component)
            })
            .collect();

        for relationship in &mut view.relationships {
            for topic in &unknown_topics {
                for redaction in &topic.redactions {
                    if redaction.entity.as_deref() != Some(&relationship.relationship.def_name) {
                        continue;
                    }
                    if redaction
                        .component
                        .as_deref()
                        .is_some_and(|component| component != "Relationship")
                    {
                        continue;
                    }
                    if let Some(field) = redaction.field.as_deref() {
                        relationship.fields.shift_remove(field);
                    } else {
                        relationship.fields.clear();
                    }
                }
            }
        }

        Ok(())
    }

    fn redact_unknown_knowledge_fields(
        &self,
        component: &mut ComponentInspectionView,
        observer_def_name: &str,
    ) {
        let Some(object) = component.data.as_object_mut() else {
            return;
        };

        let known_fields = self
            .knowledge_definitions
            .values()
            .filter(|topic| {
                self.actor_knows_topic(observer_def_name, &topic.knowledge_id)
                    .unwrap_or(false)
            })
            .map(|topic| topic.field.clone())
            .collect::<Vec<_>>();
        object.retain(|field, _| known_fields.iter().any(|known_field| known_field == field));
    }

    fn unknown_topics_for_actor(&self, actor_def_name: &str) -> Vec<&KnowledgeTopicDefinition> {
        self.knowledge_definitions
            .values()
            .filter(|topic| {
                !self
                    .actor_knows_topic(actor_def_name, &topic.knowledge_id)
                    .unwrap_or(false)
            })
            .collect()
    }

    fn hidden_action_ids_for_actor(&self, actor_def_name: &str) -> Vec<String> {
        let mut action_ids = Vec::new();
        for action in self.actions.values() {
            if action.knowledge_gate.as_deref().is_some_and(|gate| {
                !self
                    .actor_knows_topic(actor_def_name, gate)
                    .unwrap_or(false)
            }) {
                action_ids.push(action.action_id.clone());
            }
        }
        for topic in self.unknown_topics_for_actor(actor_def_name) {
            for redaction in &topic.redactions {
                if let Some(action_id) = &redaction.action {
                    if !action_ids.iter().any(|existing| existing == action_id) {
                        action_ids.push(action_id.clone());
                    }
                }
            }
        }
        action_ids
    }

    fn action_menu_inspection_view(
        &self,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> std::result::Result<ActionMenuInspectionView, InspectionError> {
        let menu = self
            .action_menu(actor_def_name, target_def_name)
            .map_err(|error| InspectionError::ActionMenu {
                actor_def_name: actor_def_name.to_owned(),
                target_def_name: target_def_name.to_owned(),
                message: error.to_string(),
            })?;
        let available_count = menu
            .entries
            .iter()
            .filter(|entry| entry.is_available)
            .count();
        let locked_count = menu.entries.len().saturating_sub(available_count);

        Ok(ActionMenuInspectionView {
            actor: self.entity_reference_view(actor_def_name),
            target: self.entity_reference_view(target_def_name),
            entries: menu
                .entries
                .into_iter()
                .map(|entry| ActionMenuEntryInspectionView {
                    action_id: entry.action_id,
                    display_name: entry.display_name,
                    category: entry.category,
                    cost: entry.cost,
                    is_available: entry.is_available,
                    locked_reasons: entry.locked_reasons,
                })
                .collect(),
            available_count,
            locked_count,
        })
    }

    fn action_menu_panel_from_menu(
        &self,
        menu: ActionMenu,
        known_only: bool,
        available_only: bool,
    ) -> ActionMenuPanelView {
        let entries = menu
            .entries
            .into_iter()
            .filter(|entry| !available_only || entry.is_available)
            .map(|entry| ActionMenuEntryInspectionView {
                action_id: entry.action_id,
                display_name: entry.display_name,
                category: entry.category,
                cost: entry.cost,
                is_available: entry.is_available,
                locked_reasons: entry.locked_reasons,
            })
            .collect::<Vec<_>>();
        let available_count = entries.iter().filter(|entry| entry.is_available).count();
        let locked_count = entries.len().saturating_sub(available_count);

        ActionMenuPanelView {
            actor: self.entity_reference_view(&menu.actor_def_name),
            target: self.entity_reference_view(&menu.target_def_name),
            known_only,
            available_only,
            entries,
            available_count,
            locked_count,
        }
    }

    fn weekly_plan_report(&self, plan: &WeeklyPlan) -> WeeklyPlanReportView {
        WeeklyPlanReportView {
            actor: self.entity_reference_view(&plan.actor_def_name),
            budget: plan.budget,
            used: plan.used,
            remaining: plan.remaining,
            is_valid: plan.is_valid,
            entries: plan
                .entries
                .iter()
                .map(|entry| self.weekly_plan_entry_report(entry))
                .collect(),
            errors: plan
                .errors
                .iter()
                .map(api_error_from_plan_validation)
                .collect(),
        }
    }

    fn weekly_plan_entry_report(&self, entry: &WeeklyPlanEntry) -> WeeklyPlanEntryReportView {
        WeeklyPlanEntryReportView {
            slot: entry.slot,
            action_id: entry.action_id.clone(),
            display_name: entry.display_name.clone(),
            target: self.entity_reference_view(&entry.target_def_name),
            weekly_action_cost: entry.weekly_action_cost,
            action_weekly_cost: entry.action_weekly_cost,
            travel_weekly_cost: entry.travel_weekly_cost,
            total_weekly_cost: entry.total_weekly_cost,
            travel: entry.travel.as_ref().map(|travel| TravelReportView {
                from: self.entity_reference_view(&travel.from_def_name),
                to: self.entity_reference_view(&travel.to_def_name),
                path: travel
                    .path
                    .iter()
                    .map(|def_name| self.entity_reference_view(def_name))
                    .collect(),
                weekly_action_cost: travel.weekly_action_cost,
            }),
        }
    }

    fn npc_plan_report(&self, plan: &NpcWeeklyPlan, show_candidates: bool) -> NpcPlanReportView {
        NpcPlanReportView {
            actor: self.entity_reference_view(&plan.actor_def_name),
            picks: plan.picks.clone(),
            plan: self.weekly_plan_report(&plan.plan),
            selected_candidate_scores: plan.selected_candidate_scores.clone(),
            considered_candidate_count: show_candidates.then_some(plan.considered_candidate_count),
        }
    }

    fn plan_resolution_report(&self, resolution: &PlanResolution) -> PlanResolutionReportView {
        PlanResolutionReportView {
            plan: self.weekly_plan_report(&resolution.plan),
            commands: resolution.commands.clone(),
            event_log: EventLogView {
                events: resolution.events.clone(),
            },
            changes: resolution.changes.clone(),
            output_requests: resolution.output_requests.clone(),
            rendered_text_log: RenderedTextLogView {
                rendered_text: resolution.rendered_text.clone(),
            },
            errors: resolution
                .errors
                .iter()
                .map(api_error_from_resolution)
                .collect(),
            final_clock: self.clock,
        }
    }

    fn week_resolution_report(&self, resolution: &WeekResolution) -> WeekResolutionReportView {
        WeekResolutionReportView {
            schedule: self.weekly_schedule_report(&resolution.schedule),
            rounds: resolution
                .rounds
                .iter()
                .map(|round| self.round_resolution_report(round))
                .collect(),
            commands: resolution.commands.clone(),
            event_log: EventLogView {
                events: resolution.events.clone(),
            },
            reactions: resolution.reactions.clone(),
            changes: resolution.changes.clone(),
            output_requests: resolution.output_requests.clone(),
            rendered_text_log: RenderedTextLogView {
                rendered_text: resolution.rendered_text.clone(),
            },
            errors: resolution
                .errors
                .iter()
                .map(api_error_from_resolution)
                .collect(),
            final_clock: self.clock,
        }
    }

    fn weekly_schedule_report(&self, schedule: &WeeklySchedule) -> WeeklyScheduleReportView {
        WeeklyScheduleReportView {
            player_plan: self.weekly_plan_report(&schedule.player_plan),
            npc_plans: schedule
                .npc_plans
                .iter()
                .map(|plan| self.npc_plan_report(plan, false))
                .collect(),
            actor_plans: schedule
                .actor_plans
                .iter()
                .map(|plan| ScheduledActorPlanReportView {
                    actor: self.entity_reference_view(&plan.actor_def_name),
                    source: plan.source,
                    picks: plan.picks.clone(),
                    plan: self.weekly_plan_report(&plan.plan),
                    selected_candidate_scores: plan.selected_candidate_scores.clone(),
                })
                .collect(),
            round_count: schedule.round_count,
        }
    }

    fn round_resolution_report(&self, round: &RoundResolution) -> RoundResolutionReportView {
        RoundResolutionReportView {
            round: round.round,
            actor_results: round
                .actor_results
                .iter()
                .map(|result| ActorRoundReportView {
                    actor: self.entity_reference_view(&result.actor_def_name),
                    source: result.source,
                    slot: result.slot,
                    entry: self.weekly_plan_entry_report(&result.entry),
                    commands: result.commands.clone(),
                    event_log: EventLogView {
                        events: result.events.clone(),
                    },
                    changes: result.changes.clone(),
                    output_requests: result.output_requests.clone(),
                    rendered_text_log: RenderedTextLogView {
                        rendered_text: result.rendered_text.clone(),
                    },
                    errors: result
                        .errors
                        .iter()
                        .map(api_error_from_resolution)
                        .collect(),
                })
                .collect(),
            commands: round.commands.clone(),
            event_log: EventLogView {
                events: round.events.clone(),
            },
            reactions: round.reactions.clone(),
            changes: round.changes.clone(),
            output_requests: round.output_requests.clone(),
            rendered_text_log: RenderedTextLogView {
                rendered_text: round.rendered_text.clone(),
            },
            errors: round.errors.iter().map(api_error_from_resolution).collect(),
        }
    }

    fn relationship_views_for(&self, entity_def_name: &str) -> Vec<RelationshipInspectionView> {
        self.world
            .entities
            .iter()
            .filter_map(|relationship_entity| {
                let relationship = relationship_entity.components.get("Relationship")?;
                let source_def_name = relationship.get("sourceID").and_then(Value::as_str)?;
                let target_def_name = relationship.get("targetID").and_then(Value::as_str)?;

                let direction = if source_def_name == entity_def_name {
                    "outgoing"
                } else if target_def_name == entity_def_name {
                    "incoming"
                } else {
                    return None;
                };

                Some(RelationshipInspectionView {
                    relationship: self.entity_reference_view(&relationship_entity.def_name),
                    direction: direction.to_owned(),
                    source: self.entity_reference_view(source_def_name),
                    target: self.entity_reference_view(target_def_name),
                    fields: relationship
                        .as_object()
                        .map(|fields| {
                            fields
                                .iter()
                                .map(|(field, value)| (field.clone(), value.clone()))
                                .collect()
                        })
                        .unwrap_or_default(),
                    tags: tag_values(&relationship_entity.components)
                        .into_iter()
                        .map(str::to_owned)
                        .collect(),
                })
            })
            .collect()
    }

    fn entity_directory_entry_view(&self, def_name: &str) -> EntityDirectoryEntryView {
        let entity = self.entity_reference_view(def_name);
        EntityDirectoryEntryView {
            parent_location: self.parent_location_reference_for(def_name),
            tags: entity.tags.clone(),
            entity,
        }
    }

    fn entity_reference_view(&self, def_name: &str) -> EntityReferenceView {
        if let Some(entity) = self.world.entity_for_def(def_name) {
            EntityReferenceView {
                entity_id: Some(entity.id),
                def_name: entity.def_name.clone(),
                display_name: description_field(entity, "name"),
                kind: self.entity_kind(entity).to_owned(),
                tags: tag_values(&entity.components)
                    .into_iter()
                    .map(str::to_owned)
                    .collect(),
            }
        } else {
            EntityReferenceView {
                entity_id: None,
                def_name: def_name.to_owned(),
                display_name: def_name.to_owned(),
                kind: "unknown".to_owned(),
                tags: Vec::new(),
            }
        }
    }

    fn parent_location_reference_for(&self, def_name: &str) -> Option<EntityReferenceView> {
        let parent_def_name = self
            .world
            .entity_for_def(def_name)?
            .components
            .get("Location")?
            .get("parentID")?
            .as_str()?;
        Some(self.entity_reference_view(parent_def_name))
    }

    fn entity_kind<'a>(&self, entity: &'a RuntimeEntity) -> &'a str {
        let tags = tag_values(&entity.components);
        if tags.contains(&"player") {
            "player"
        } else if entity.components.contains_key("Relationship") || tags.contains(&"relationship") {
            "relationship"
        } else if entity.components.contains_key("Rumor") || tags.contains(&"rumor") {
            "rumor"
        } else if tags.contains(&"subject") {
            "subject"
        } else if tags.contains(&"student") {
            "student"
        } else if tags.contains(&"location")
            || entity.components.contains_key("TravelNode")
            || entity.components.contains_key("Connections")
            || entity.components.contains_key("TravelScope")
        {
            "location"
        } else {
            "generic"
        }
    }

    pub fn available_actions(
        &self,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> Result<Vec<ActionAffordance>> {
        let menu = self.action_menu(actor_def_name, target_def_name)?;

        Ok(menu
            .entries
            .into_iter()
            .filter(|entry| entry.is_available)
            .map(|entry| ActionAffordance {
                action_id: entry.action_id,
                display_name: entry.display_name,
                category: entry.category,
                cost: entry.cost,
            })
            .collect())
    }

    pub fn action_menu(&self, actor_def_name: &str, target_def_name: &str) -> Result<ActionMenu> {
        let actor_id = self
            .world
            .entity_id_for_def(actor_def_name)
            .ok_or_else(|| AffordanceError::UnknownActor {
                def_name: actor_def_name.to_owned(),
            })?;
        let target_id = self
            .world
            .entity_id_for_def(target_def_name)
            .ok_or_else(|| AffordanceError::UnknownTarget {
                def_name: target_def_name.to_owned(),
            })?;

        let entries = self
            .actions
            .values()
            .map(|action| {
                let mut locked_reasons = Vec::new();

                if !self
                    .world
                    .matches_target_query(actor_id, target_id, &action.valid_target_query)
                {
                    locked_reasons.push(LockedReason {
                        code: "target_query".to_owned(),
                        message: "Target does not match action target query.".to_owned(),
                    });
                } else {
                    locked_reasons.extend(self.requirement_locked_reasons(
                        action,
                        actor_def_name,
                        target_def_name,
                    ));
                }

                ActionMenuEntry {
                    action_id: action.action_id.clone(),
                    display_name: action.display_name.clone(),
                    category: action.category.clone(),
                    cost: action.cost.clone(),
                    is_available: locked_reasons.is_empty(),
                    locked_reasons,
                }
            })
            .collect();

        Ok(ActionMenu {
            actor_def_name: actor_def_name.to_owned(),
            target_def_name: target_def_name.to_owned(),
            entries,
        })
    }

    pub fn npc_actor_def_names(&self) -> Vec<String> {
        self.world
            .entities
            .iter()
            .filter(|entity| {
                let tags = tag_values(&entity.components);
                tags.contains(&"student") && !tags.contains(&"player")
            })
            .map(|entity| entity.def_name.clone())
            .collect()
    }

    pub fn build_npc_weekly_plans(
        &self,
    ) -> std::result::Result<Vec<NpcWeeklyPlan>, NpcPlanningError> {
        self.npc_actor_def_names()
            .into_iter()
            .map(|actor_def_name| self.build_npc_weekly_plan(&actor_def_name))
            .collect()
    }

    pub fn build_npc_weekly_plan(
        &self,
        actor_def_name: &str,
    ) -> std::result::Result<NpcWeeklyPlan, NpcPlanningError> {
        let actor = self.world.entity_for_def(actor_def_name).ok_or_else(|| {
            NpcPlanningError::UnknownActor {
                actor_def_name: actor_def_name.to_owned(),
            }
        })?;
        let actor_tags = tag_values(&actor.components);
        if !actor_tags.contains(&"student") || actor_tags.contains(&"player") {
            return Err(NpcPlanningError::NonNpcActor {
                actor_def_name: actor_def_name.to_owned(),
            });
        }

        let mut picks = Vec::new();
        let mut selected_candidate_scores = Vec::new();
        let mut considered_candidate_count = 0;
        let max_slots = self.weekly_action_budget() as usize;
        let scored_actions = self
            .actions
            .values()
            .map(|action| NpcAiScoring::from_action(action).map(|scoring| (action, scoring)))
            .collect::<std::result::Result<Vec<_>, _>>()?;

        for _ in 0..max_slots {
            let mut best_candidate = None::<NpcCandidate>;

            for (action, scoring) in &scored_actions {
                for target in &self.world.entities {
                    let menu =
                        self.action_menu(actor_def_name, &target.def_name)
                            .map_err(|error| NpcPlanningError::PlannerFailed {
                                actor_def_name: actor_def_name.to_owned(),
                                message: error.to_string(),
                            })?;
                    let Some(menu_entry) = menu
                        .entries
                        .iter()
                        .find(|entry| entry.action_id == action.action_id)
                    else {
                        continue;
                    };
                    if !menu_entry.is_available {
                        continue;
                    }

                    considered_candidate_count += 1;
                    let score = self.score_npc_candidate(
                        &scoring,
                        &action.action_id,
                        actor_def_name,
                        &target.def_name,
                        &picks,
                    );
                    let mut tentative_picks = picks.clone();
                    tentative_picks.push(PlanPickInput {
                        action_id: action.action_id.clone(),
                        target_def_name: target.def_name.clone(),
                    });
                    let tentative_plan = self.build_weekly_plan(actor_def_name, &tentative_picks);
                    if !tentative_plan.is_valid {
                        continue;
                    }
                    let Some(plan_entry) = tentative_plan.entries.last() else {
                        continue;
                    };
                    let candidate = NpcCandidate {
                        action_id: action.action_id.clone(),
                        display_name: action.display_name.clone(),
                        target_def_name: target.def_name.clone(),
                        target_name: self.entity_label(&target.def_name).to_owned(),
                        score,
                        total_weekly_cost: plan_entry.total_weekly_cost,
                    };

                    if best_candidate
                        .as_ref()
                        .is_none_or(|best| npc_candidate_is_better(&candidate, best))
                    {
                        best_candidate = Some(candidate);
                    }
                }
            }

            let Some(best_candidate) = best_candidate else {
                break;
            };

            let slot = picks.len() + 1;
            picks.push(PlanPickInput {
                action_id: best_candidate.action_id.clone(),
                target_def_name: best_candidate.target_def_name.clone(),
            });
            selected_candidate_scores.push(NpcPlanSelection {
                slot,
                action_id: best_candidate.action_id,
                display_name: best_candidate.display_name,
                target_def_name: best_candidate.target_def_name,
                target_name: best_candidate.target_name,
                score: best_candidate.score,
                total_weekly_cost: best_candidate.total_weekly_cost,
            });
        }

        let plan = self.build_weekly_plan(actor_def_name, &picks);
        if !plan.is_valid {
            return Err(NpcPlanningError::PlannerFailed {
                actor_def_name: actor_def_name.to_owned(),
                message: "generated weekly plan did not validate".to_owned(),
            });
        }

        Ok(NpcWeeklyPlan {
            actor_def_name: actor_def_name.to_owned(),
            actor_name: self.entity_label(actor_def_name).to_owned(),
            picks,
            plan,
            considered_candidate_count,
            selected_candidate_scores,
        })
    }

    pub fn build_weekly_schedule(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
    ) -> std::result::Result<WeeklySchedule, WeeklyScheduleError> {
        let player_plan = self.build_weekly_plan(player_actor_def_name, player_picks);
        if !player_plan.is_valid {
            return Err(WeeklyScheduleError::InvalidPlayerPlan { plan: player_plan });
        }

        let npc_plans = self
            .build_npc_weekly_plans()
            .map_err(|source| WeeklyScheduleError::NpcPlanning { source })?;
        let mut actor_plans = vec![ScheduledActorPlan {
            actor_def_name: player_actor_def_name.to_owned(),
            actor_name: self.entity_label(player_actor_def_name).to_owned(),
            source: ScheduledPlanSource::Player,
            picks: player_picks.to_vec(),
            plan: player_plan.clone(),
            selected_candidate_scores: Vec::new(),
        }];

        for npc_plan in &npc_plans {
            actor_plans.push(ScheduledActorPlan {
                actor_def_name: npc_plan.actor_def_name.clone(),
                actor_name: npc_plan.actor_name.clone(),
                source: ScheduledPlanSource::Npc,
                picks: npc_plan.picks.clone(),
                plan: npc_plan.plan.clone(),
                selected_candidate_scores: npc_plan.selected_candidate_scores.clone(),
            });
        }

        let round_count = actor_plans
            .iter()
            .filter_map(|actor_plan| actor_plan.plan.entries.last().map(|entry| entry.slot))
            .max()
            .unwrap_or(0);

        Ok(WeeklySchedule {
            player_plan,
            npc_plans,
            actor_plans,
            round_count,
        })
    }

    pub fn resolve_week(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
    ) -> std::result::Result<WeekResolution, WeekResolutionFailure> {
        let schedule = self.build_weekly_schedule(player_actor_def_name, player_picks)?;
        let mut resolved_game = self.clone();
        let mut rounds = Vec::new();
        let mut commands = Vec::new();
        let mut events = Vec::new();
        let mut reactions = Vec::new();
        let mut changes = Vec::new();
        let mut output_requests = Vec::new();
        let mut rendered_text = Vec::new();
        let mut errors = Vec::new();
        let mut next_event_sequence = 1;
        let mut next_reaction_sequence = 1;
        let mut next_round_start_events = Vec::<EventRecord>::new();

        for round_number in 1..=schedule.round_count {
            let mut round = RoundResolution {
                round: round_number,
                actor_results: Vec::new(),
                commands: Vec::new(),
                events: Vec::new(),
                reactions: Vec::new(),
                changes: Vec::new(),
                output_requests: Vec::new(),
                rendered_text: Vec::new(),
                errors: Vec::new(),
            };

            if !next_round_start_events.is_empty() {
                let mut start_reactions = resolved_game.reaction_records_for_events(
                    round_number,
                    ReactionTiming::NextRoundStart,
                    &next_round_start_events,
                    &mut next_reaction_sequence,
                );
                resolved_game.apply_reaction_records(&mut start_reactions);
                append_reactions_to_round(&mut round, start_reactions);
                if !round.errors.is_empty() {
                    commands.extend(round.commands.clone());
                    reactions.extend(round.reactions.clone());
                    changes.extend(round.changes.clone());
                    errors.extend(round.errors.clone());
                    rounds.push(round);
                    break;
                }
                next_round_start_events.clear();
            }

            for actor_plan in &schedule.actor_plans {
                let Some(entry) = actor_plan
                    .plan
                    .entries
                    .iter()
                    .find(|entry| entry.slot == round_number)
                else {
                    continue;
                };
                let (actor_commands, actor_errors) =
                    resolved_game.commands_for_plan_entry(&actor_plan.actor_def_name, entry);
                round.actor_results.push(ActorRoundResolution {
                    actor_def_name: actor_plan.actor_def_name.clone(),
                    actor_name: actor_plan.actor_name.clone(),
                    source: actor_plan.source,
                    slot: entry.slot,
                    entry: entry.clone(),
                    commands: actor_commands,
                    events: Vec::new(),
                    changes: Vec::new(),
                    output_requests: Vec::new(),
                    rendered_text: Vec::new(),
                    errors: actor_errors,
                });
            }

            for actor_result in &round.actor_results {
                round.commands.extend(actor_result.commands.clone());
                round.errors.extend(actor_result.errors.clone());
            }

            if !round.errors.is_empty() {
                commands.extend(round.commands.clone());
                errors.extend(round.errors.clone());
                rounds.push(round);
                break;
            }

            let actor_count = round.actor_results.len();
            let mut round_game = resolved_game.clone();
            let mut local_event_sequence = next_event_sequence;
            let mut actor_events = vec![Vec::<EventRecord>::new(); actor_count];
            let mut actor_changes = vec![Vec::<StateChange>::new(); actor_count];
            let mut actor_output_requests = vec![Vec::<OutputRequest>::new(); actor_count];
            let mut actor_rendered_text = vec![Vec::<RenderedText>::new(); actor_count];
            let mut round_errors = Vec::new();

            for (actor_index, actor_result) in round.actor_results.iter().enumerate() {
                for command in &actor_result.commands {
                    if let Some(output_request) = command.output_request() {
                        actor_output_requests[actor_index].push(output_request);
                    } else if matches!(command, Command::EmitEvent { .. }) {
                        match round_game.event_record_for_command(command, local_event_sequence) {
                            Ok(event) => {
                                actor_events[actor_index].push(event);
                                local_event_sequence += 1;
                            }
                            Err(error) => round_errors.push(error),
                        }
                    } else {
                        match round_game.apply_command(command) {
                            Ok(command_changes) => {
                                actor_changes[actor_index].extend(command_changes);
                            }
                            Err(error) => round_errors.push(error),
                        }
                    }
                }
            }

            if round_errors.is_empty() {
                for actor_index in 0..actor_count {
                    for output_request in &actor_output_requests[actor_index] {
                        match round_game.render_output_request(output_request) {
                            Ok(rendered) => actor_rendered_text[actor_index].push(rendered),
                            Err(error) => round_errors.push(error),
                        }
                    }
                }
            }

            if round_errors.is_empty() {
                for actor_index in 0..actor_count {
                    let actor_result = &mut round.actor_results[actor_index];
                    actor_result.events = actor_events[actor_index].clone();
                    actor_result.changes = actor_changes[actor_index].clone();
                    actor_result.output_requests = actor_output_requests[actor_index].clone();
                    actor_result.rendered_text = actor_rendered_text[actor_index].clone();
                }

                for actor_result in &round.actor_results {
                    round.events.extend(actor_result.events.clone());
                    round.changes.extend(actor_result.changes.clone());
                    round
                        .output_requests
                        .extend(actor_result.output_requests.clone());
                    round
                        .rendered_text
                        .extend(actor_result.rendered_text.clone());
                }

                next_event_sequence = local_event_sequence;
                resolved_game = round_game;
                next_round_start_events = round.events.clone();

                let mut same_round_reactions = resolved_game.reaction_records_for_events(
                    round_number,
                    ReactionTiming::SameRoundPost,
                    &round.events,
                    &mut next_reaction_sequence,
                );
                resolved_game.apply_reaction_records(&mut same_round_reactions);
                append_reactions_to_round(&mut round, same_round_reactions);

                commands.extend(round.commands.clone());
                events.extend(round.events.clone());
                reactions.extend(round.reactions.clone());
                changes.extend(round.changes.clone());
                output_requests.extend(round.output_requests.clone());
                rendered_text.extend(round.rendered_text.clone());
                errors.extend(round.errors.clone());
                rounds.push(round);
                if !errors.is_empty() {
                    break;
                }
            } else {
                round.errors.extend(round_errors.clone());
                commands.extend(round.commands.clone());
                reactions.extend(round.reactions.clone());
                errors.extend(round.errors.clone());
                rounds.push(round);
                break;
            }
        }

        if errors.is_empty() && !next_round_start_events.is_empty() {
            let mut cleanup_round = RoundResolution {
                round: schedule.round_count + 1,
                actor_results: Vec::new(),
                commands: Vec::new(),
                events: Vec::new(),
                reactions: Vec::new(),
                changes: Vec::new(),
                output_requests: Vec::new(),
                rendered_text: Vec::new(),
                errors: Vec::new(),
            };
            let mut cleanup_reactions = resolved_game.reaction_records_for_events(
                cleanup_round.round,
                ReactionTiming::NextRoundStart,
                &next_round_start_events,
                &mut next_reaction_sequence,
            );
            if !cleanup_reactions.is_empty() {
                resolved_game.apply_reaction_records(&mut cleanup_reactions);
                append_reactions_to_round(&mut cleanup_round, cleanup_reactions);
                commands.extend(cleanup_round.commands.clone());
                reactions.extend(cleanup_round.reactions.clone());
                changes.extend(cleanup_round.changes.clone());
                errors.extend(cleanup_round.errors.clone());
                rounds.push(cleanup_round);
            }
        }

        if errors.is_empty() {
            resolved_game.clock.tick = resolved_game.clock.tick.saturating_add(1);
            resolved_game.clock.week = resolved_game.clock.week.saturating_add(1);
        }

        Ok(WeekResolution {
            schedule,
            rounds,
            commands,
            events,
            reactions,
            changes,
            output_requests,
            rendered_text,
            errors,
            resolved_game,
        })
    }

    pub fn build_weekly_plan(&self, actor_def_name: &str, picks: &[PlanPickInput]) -> WeeklyPlan {
        let budget = self.weekly_action_budget();
        let actor_id = self.world.entity_id_for_def(actor_def_name);
        let actor_name = self.entity_label(actor_def_name).to_owned();
        let mut used = 0;
        let mut entries = Vec::new();
        let mut errors = Vec::new();
        let mut validation_game = self.clone();
        let travel_rules = match self.travel_rules() {
            Ok(travel_rules) => Some(travel_rules),
            Err(message) => {
                if self.configs.contains_key("core.travel_rules") {
                    errors.push(PlanValidationError::InvalidTravelConfig { message });
                    None
                } else {
                    Some(default_travel_rules())
                }
            }
        };
        let mut current_travel_node =
            actor_id.and_then(|_| self.travel_node_for_entity(actor_def_name));

        if actor_id.is_none() {
            errors.push(PlanValidationError::UnknownActor {
                actor_def_name: actor_def_name.to_owned(),
            });
        }

        for (index, pick) in picks.iter().enumerate() {
            let slot = index + 1;
            let action = self.actions.get(&pick.action_id);
            let target_id = self.world.entity_id_for_def(&pick.target_def_name);

            if action.is_none() {
                errors.push(PlanValidationError::UnknownAction {
                    slot,
                    action_id: pick.action_id.clone(),
                });
            }

            if target_id.is_none() {
                errors.push(PlanValidationError::UnknownTarget {
                    slot,
                    target_def_name: pick.target_def_name.clone(),
                });
            }

            let Some(action) = action else {
                continue;
            };
            let Some(_actor_id) = actor_id else {
                continue;
            };
            let Some(_target_id) = target_id else {
                continue;
            };

            let Some(weekly_action_cost) = weekly_action_cost(action) else {
                errors.push(PlanValidationError::InvalidWeeklyActionCost {
                    slot,
                    action_id: pick.action_id.clone(),
                });
                continue;
            };

            let target_name = self.entity_label(&pick.target_def_name).to_owned();

            let menu_entry = validation_game
                .action_menu(actor_def_name, &pick.target_def_name)
                .ok()
                .and_then(|menu| {
                    menu.entries
                        .into_iter()
                        .find(|entry| entry.action_id == pick.action_id)
                });
            let locked_reason = menu_entry
                .as_ref()
                .and_then(|entry| entry.locked_reasons.first())
                .map(|reason| reason.message.clone());

            if !menu_entry.is_some_and(|entry| entry.is_available) {
                errors.push(PlanValidationError::UnavailableActionTarget {
                    slot,
                    action_id: pick.action_id.clone(),
                    actor_def_name: actor_def_name.to_owned(),
                    actor_name: actor_name.clone(),
                    target_def_name: pick.target_def_name.clone(),
                    target_name,
                    locked_reason,
                });
                continue;
            }

            let Some(travel_rules) = travel_rules.as_ref() else {
                continue;
            };
            let travel_result = self.travel_for_plan_entry(
                slot,
                action,
                actor_def_name,
                &pick.target_def_name,
                current_travel_node.as_deref(),
                travel_rules,
            );
            let travel_plan = match travel_result {
                Ok(travel_plan) => travel_plan,
                Err(error) => {
                    errors.push(error);
                    continue;
                }
            };
            if let Some(next_travel_node) = travel_plan.next_travel_node.clone() {
                current_travel_node = Some(next_travel_node);
            }

            let travel_weekly_cost = travel_plan
                .travel
                .as_ref()
                .map(|travel| travel.weekly_action_cost)
                .unwrap_or(0);
            let total_weekly_cost = weekly_action_cost + travel_weekly_cost;

            used += total_weekly_cost;
            let entry = WeeklyPlanEntry {
                slot,
                action_id: action.action_id.clone(),
                display_name: action.display_name.clone(),
                target_def_name: pick.target_def_name.clone(),
                target_name,
                weekly_action_cost,
                action_weekly_cost: weekly_action_cost,
                travel_weekly_cost,
                total_weekly_cost,
                travel: travel_plan.travel,
            };
            entries.push(entry.clone());
            validation_game.apply_plan_entry_state_for_future_validation(actor_def_name, &entry);
        }

        if used > budget {
            errors.push(PlanValidationError::BudgetExceeded { budget, used });
        }

        WeeklyPlan {
            actor_def_name: actor_def_name.to_owned(),
            budget,
            used,
            remaining: budget as i64 - used as i64,
            entries,
            is_valid: errors.is_empty(),
            errors,
        }
    }

    fn apply_plan_entry_state_for_future_validation(
        &mut self,
        actor_def_name: &str,
        entry: &WeeklyPlanEntry,
    ) {
        let (commands, errors) = self.commands_for_plan_entry(actor_def_name, entry);
        if !errors.is_empty() {
            return;
        }

        for command in commands {
            if matches!(
                command,
                Command::ModifyComponentField { .. } | Command::ModifyRelationshipField { .. }
            ) {
                let _ = self.apply_command(&command);
            }
        }
    }

    fn validation_game_after_plan_prefix(
        &self,
        actor_def_name: &str,
        picks: &[PlanPickInput],
    ) -> LoadedGame {
        let plan = self.build_weekly_plan(actor_def_name, picks);
        let mut validation_game = self.clone();
        for entry in &plan.entries {
            validation_game.apply_plan_entry_state_for_future_validation(actor_def_name, entry);
        }
        validation_game
    }

    pub fn weekly_action_budget(&self) -> u64 {
        self.configs
            .get("core.weekly_action_economy")
            .and_then(|config| {
                config
                    .data
                    .get("baseActionBudget")
                    .and_then(|base| base.get("defaultWeeklyActions"))
                    .or_else(|| config.data.get("defaultWeeklyActions"))
            })
            .and_then(Value::as_u64)
            .unwrap_or(0)
    }

    fn travel_rules(&self) -> std::result::Result<TravelRules, String> {
        travel_rules_from_configs(&self.configs)
    }

    fn travel_for_plan_entry(
        &self,
        slot: usize,
        action: &ActionDefinition,
        actor_def_name: &str,
        target_def_name: &str,
        current_travel_node: Option<&str>,
        travel_rules: &TravelRules,
    ) -> std::result::Result<TravelPlanResult, PlanValidationError> {
        let Some(travel_policy) = action.travel_policy.as_deref() else {
            return Ok(TravelPlanResult {
                travel: None,
                next_travel_node: None,
            });
        };
        let Some(policy) = travel_rules.policies.get(travel_policy).copied() else {
            return Err(PlanValidationError::UnknownTravelPolicy {
                slot,
                action_id: action.action_id.clone(),
                travel_policy: travel_policy.to_owned(),
            });
        };

        if policy == TravelPolicyMode::NoTravelRequired {
            return Ok(TravelPlanResult {
                travel: None,
                next_travel_node: None,
            });
        }

        let Some(target_travel_node) = self.travel_node_for_entity(target_def_name) else {
            return Ok(TravelPlanResult {
                travel: None,
                next_travel_node: None,
            });
        };
        let Some(from_travel_node) = current_travel_node else {
            return Err(PlanValidationError::MissingActorLocation {
                actor_def_name: actor_def_name.to_owned(),
            });
        };

        let travel = self
            .shortest_travel_path(from_travel_node, &target_travel_node, travel_rules)
            .map_err(|message| PlanValidationError::InvalidTravelConfig { message })?;
        let Some(travel) = travel else {
            return Err(PlanValidationError::NoTravelPath {
                slot,
                from_def_name: from_travel_node.to_owned(),
                to_def_name: target_travel_node,
            });
        };

        if policy == TravelPolicyMode::LocalOnly && travel.weekly_action_cost > 0 {
            return Err(PlanValidationError::BlockedTravelPolicy {
                slot,
                action_id: action.action_id.clone(),
                travel_policy: travel_policy.to_owned(),
                from_def_name: travel.from_def_name.clone(),
                to_def_name: travel.to_def_name.clone(),
                weekly_action_cost: travel.weekly_action_cost,
            });
        }

        Ok(TravelPlanResult {
            next_travel_node: Some(travel.to_def_name.clone()),
            travel: Some(travel),
        })
    }

    fn travel_node_for_entity(&self, entity_def_name: &str) -> Option<String> {
        let mut current = entity_def_name.to_owned();
        let mut visited = Vec::<String>::new();

        loop {
            if visited.iter().any(|visited| visited == &current) {
                return None;
            }
            visited.push(current.clone());

            let entity = self.world.entity_for_def(&current)?;
            if entity.components.contains_key("TravelNode") {
                return Some(current);
            }

            let parent = location_parent_id_from_components(&entity.components)?;
            current = parent.to_owned();
        }
    }

    fn shortest_travel_path(
        &self,
        from_def_name: &str,
        to_def_name: &str,
        travel_rules: &TravelRules,
    ) -> std::result::Result<Option<TravelEstimate>, String> {
        if from_def_name == to_def_name {
            return Ok(Some(TravelEstimate {
                from_def_name: from_def_name.to_owned(),
                to_def_name: to_def_name.to_owned(),
                path: vec![from_def_name.to_owned()],
                weekly_action_cost: travel_rules.same_node_weekly_actions,
            }));
        }

        let mut frontier = vec![(
            from_def_name.to_owned(),
            0_u64,
            vec![from_def_name.to_owned()],
        )];
        let mut best_costs = IndexMap::<String, u64>::new();
        best_costs.insert(from_def_name.to_owned(), 0);

        while !frontier.is_empty() {
            let mut best_index = 0;
            for index in 1..frontier.len() {
                if frontier[index].1 < frontier[best_index].1 {
                    best_index = index;
                }
            }
            let (current, cost, path) = frontier.swap_remove(best_index);

            if current == to_def_name {
                return Ok(Some(TravelEstimate {
                    from_def_name: from_def_name.to_owned(),
                    to_def_name: to_def_name.to_owned(),
                    path,
                    weekly_action_cost: cost,
                }));
            }

            let edge_count = path.len().saturating_sub(1);
            if edge_count >= travel_rules.max_path_edges {
                continue;
            }

            for edge in self.travel_edges_for_node(&current) {
                let edge_cost = if let Some(weekly_action_cost) = edge.weekly_action_cost {
                    weekly_action_cost
                } else {
                    self.derived_travel_edge_cost(&current, &edge.target_def_name, travel_rules)?
                };
                let next_cost = cost.saturating_add(edge_cost);
                if best_costs
                    .get(&edge.target_def_name)
                    .is_some_and(|best_cost| *best_cost <= next_cost)
                {
                    continue;
                }

                let mut next_path = path.clone();
                next_path.push(edge.target_def_name.clone());
                best_costs.insert(edge.target_def_name.clone(), next_cost);
                frontier.push((edge.target_def_name, next_cost, next_path));
            }
        }

        Ok(None)
    }

    fn travel_edges_for_node(&self, node_def_name: &str) -> Vec<TravelEdge> {
        self.world
            .entity_for_def(node_def_name)
            .and_then(|entity| connection_edges_from_components(&entity.components).ok())
            .unwrap_or_default()
    }

    fn derived_travel_edge_cost(
        &self,
        from_def_name: &str,
        to_def_name: &str,
        travel_rules: &TravelRules,
    ) -> std::result::Result<u64, String> {
        let from_scopes = self.travel_scopes_for_node(from_def_name)?;
        let to_scopes = self.travel_scopes_for_node(to_def_name)?;

        let mut same_rules = travel_rules
            .hierarchy_rules
            .iter()
            .filter(|rule| rule.match_kind == HierarchyMatch::SameAncestor)
            .collect::<Vec<_>>();
        same_rules.sort_by(|left, right| right.level.cmp(&left.level));
        for rule in same_rules {
            if from_scopes
                .get(&rule.level)
                .zip(to_scopes.get(&rule.level))
                .is_some_and(|(from_scope, to_scope)| from_scope == to_scope)
            {
                return Ok(rule.weekly_actions);
            }
        }

        let mut different_rules = travel_rules
            .hierarchy_rules
            .iter()
            .filter(|rule| rule.match_kind == HierarchyMatch::DifferentAncestor)
            .collect::<Vec<_>>();
        different_rules.sort_by_key(|rule| rule.level);
        for rule in different_rules {
            if from_scopes
                .get(&rule.level)
                .zip(to_scopes.get(&rule.level))
                .is_some_and(|(from_scope, to_scope)| from_scope != to_scope)
            {
                return Ok(rule.weekly_actions);
            }
        }

        Ok(travel_rules.default_edge_weekly_actions)
    }

    fn travel_scopes_for_node(
        &self,
        node_def_name: &str,
    ) -> std::result::Result<IndexMap<u64, String>, String> {
        let mut scopes = IndexMap::new();
        let mut current = node_def_name.to_owned();
        let mut visited = Vec::<String>::new();

        loop {
            if visited.iter().any(|visited| visited == &current) {
                return Err(format!(
                    "Location hierarchy contains a cycle while resolving {node_def_name}: {current}"
                ));
            }
            visited.push(current.clone());

            let Some(entity) = self.world.entity_for_def(&current) else {
                return Err(format!(
                    "Location hierarchy references unknown entity {current} while resolving {node_def_name}"
                ));
            };

            if let Some(level) = travel_scope_level_from_components(&entity.components)? {
                if scopes.contains_key(&level) {
                    return Err(format!(
                        "Location hierarchy contains duplicate TravelScope.level {level} while resolving {node_def_name}"
                    ));
                }
                scopes.insert(level, current.clone());
            }

            let Some(parent) = location_parent_id_from_components(&entity.components) else {
                break;
            };
            current = parent.to_owned();
        }

        Ok(scopes)
    }

    pub fn entity_label<'a>(&'a self, def_name: &'a str) -> &'a str {
        self.entity_definitions
            .get(def_name)
            .map(EntityDefinition::display_label)
            .unwrap_or(def_name)
    }

    fn requirement_locked_reasons(
        &self,
        action: &ActionDefinition,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> Vec<LockedReason> {
        action
            .requirements
            .iter()
            .filter_map(|requirement| {
                self.requirement_locked_reason(requirement, actor_def_name, target_def_name)
            })
            .collect()
    }

    fn requirement_locked_reason(
        &self,
        requirement: &ActionRequirement,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> Option<LockedReason> {
        let Some(definition) = self
            .requirement_definitions
            .get(&requirement.requirement_type)
        else {
            return Some(LockedReason {
                code: "unregistered_requirement".to_owned(),
                message: format!(
                    "Requirement {} is not registered.",
                    requirement.requirement_type
                ),
            });
        };

        match definition.executor.as_str() {
            "engine" => {
                self.engine_requirement_locked_reason(requirement, actor_def_name, target_def_name)
            }
            executor => Some(LockedReason {
                code: "unsupported_requirement_executor".to_owned(),
                message: format!(
                    "Requirement {} uses unsupported executor `{executor}`.",
                    requirement.requirement_type
                ),
            }),
        }
    }

    fn engine_requirement_locked_reason(
        &self,
        requirement: &ActionRequirement,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> Option<LockedReason> {
        match requirement.requirement_type.as_str() {
            "actorHasComponent" => {
                let component = match requirement_string(requirement, "component") {
                    Ok(component) => component,
                    Err(reason) => return Some(reason),
                };
                self.entity_has_component(actor_def_name, &component)
                    .then_some(())
                    .map_or_else(
                        || {
                            Some(LockedReason {
                                code: "actor_missing_component".to_owned(),
                                message: format!(
                                    "{} needs component {component}.",
                                    self.entity_label(actor_def_name)
                                ),
                            })
                        },
                        |_| None,
                    )
            }
            "actorHasTag" => {
                let tag = match requirement_string(requirement, "tag") {
                    Ok(tag) => tag,
                    Err(reason) => return Some(reason),
                };
                self.entity_has_tag(actor_def_name, &tag)
                    .then_some(())
                    .map_or_else(
                        || {
                            Some(LockedReason {
                                code: "actor_missing_tag".to_owned(),
                                message: format!(
                                    "{} needs tag {tag}.",
                                    self.entity_label(actor_def_name)
                                ),
                            })
                        },
                        |_| None,
                    )
            }
            "targetHasComponent" => {
                let component = match requirement_string(requirement, "component") {
                    Ok(component) => component,
                    Err(reason) => return Some(reason),
                };
                self.entity_has_component(target_def_name, &component)
                    .then_some(())
                    .map_or_else(
                        || {
                            Some(LockedReason {
                                code: "target_missing_component".to_owned(),
                                message: format!(
                                    "{} needs component {component}.",
                                    self.entity_label(target_def_name)
                                ),
                            })
                        },
                        |_| None,
                    )
            }
            "targetHasTag" => {
                let tag = match requirement_string(requirement, "tag") {
                    Ok(tag) => tag,
                    Err(reason) => return Some(reason),
                };
                self.entity_has_tag(target_def_name, &tag)
                    .then_some(())
                    .map_or_else(
                        || {
                            Some(LockedReason {
                                code: "target_missing_tag".to_owned(),
                                message: format!(
                                    "{} needs tag {tag}.",
                                    self.entity_label(target_def_name)
                                ),
                            })
                        },
                        |_| None,
                    )
            }
            "actorFieldAtLeast" => {
                let component = match requirement_string(requirement, "component") {
                    Ok(component) => component,
                    Err(reason) => return Some(reason),
                };
                let field = match requirement_string(requirement, "field") {
                    Ok(field) => field,
                    Err(reason) => return Some(reason),
                };
                let value = match requirement_i64(requirement, "value") {
                    Ok(value) => value,
                    Err(reason) => return Some(reason),
                };
                self.entity_field_at_least(actor_def_name, &component, &field, value)
                    .then_some(())
                    .map_or_else(
                        || {
                            Some(LockedReason {
                                code: "actor_field_below_minimum".to_owned(),
                                message: format!(
                                    "{} needs {component}.{field} at least {value}.",
                                    self.entity_label(actor_def_name)
                                ),
                            })
                        },
                        |_| None,
                    )
            }
            "relationshipFieldAtLeast" => {
                let source = requirement
                    .data
                    .get("source")
                    .and_then(Value::as_str)
                    .unwrap_or("actor");
                let target = requirement
                    .data
                    .get("target")
                    .and_then(Value::as_str)
                    .unwrap_or("target");
                let Some(source_def_name) =
                    resolve_effect_entity_ref(source, actor_def_name, target_def_name)
                else {
                    return Some(invalid_requirement(&requirement.requirement_type, "source"));
                };
                let Some(target_def_name) =
                    resolve_effect_entity_ref(target, actor_def_name, target_def_name)
                else {
                    return Some(invalid_requirement(&requirement.requirement_type, "target"));
                };
                let field = match requirement_string(requirement, "field") {
                    Ok(field) => field,
                    Err(reason) => return Some(reason),
                };
                let value = match requirement_i64(requirement, "value") {
                    Ok(value) => value,
                    Err(reason) => return Some(reason),
                };

                self.relationship_field_at_least(&source_def_name, &target_def_name, &field, value)
                    .then_some(())
                    .map_or_else(
                        || {
                            Some(LockedReason {
                                code: "relationship_field_below_minimum".to_owned(),
                                message: format!(
                                    "Relationship {} -> {} needs {field} at least {value}.",
                                    self.entity_label(&source_def_name),
                                    self.entity_label(&target_def_name)
                                ),
                            })
                        },
                        |_| None,
                    )
            }
            _ => Some(LockedReason {
                code: "unsupported_requirement".to_owned(),
                message: format!(
                    "Requirement {} is not implemented.",
                    requirement.requirement_type
                ),
            }),
        }
    }

    fn entity_has_component(&self, entity_def_name: &str, component: &str) -> bool {
        self.world
            .entity_for_def(entity_def_name)
            .is_some_and(|entity| entity.components.contains_key(component))
    }

    fn entity_has_tag(&self, entity_def_name: &str, tag: &str) -> bool {
        self.world
            .entity_for_def(entity_def_name)
            .is_some_and(|entity| tag_values(&entity.components).contains(&tag))
    }

    fn entity_field_at_least(
        &self,
        entity_def_name: &str,
        component: &str,
        field: &str,
        minimum: i64,
    ) -> bool {
        self.world
            .entity_for_def(entity_def_name)
            .and_then(|entity| entity.components.get(component))
            .and_then(|component| component.get(field))
            .and_then(Value::as_i64)
            .is_some_and(|value| value >= minimum)
    }

    fn score_npc_candidate(
        &self,
        scoring: &NpcAiScoring,
        action_id: &str,
        actor_def_name: &str,
        target_def_name: &str,
        previous_picks: &[PlanPickInput],
    ) -> i64 {
        let mut score = scoring.base_score;
        let repeat_count = previous_picks
            .iter()
            .filter(|pick| pick.action_id == action_id && pick.target_def_name == target_def_name)
            .count() as i64;
        score -= repeat_count * scoring.repeat_penalty;

        if let Some(target) = self.world.entity_for_def(target_def_name) {
            let target_tags = tag_values(&target.components);
            for (tag, tag_score) in &scoring.target_tag_scores {
                if target_tags.contains(&tag.as_str()) {
                    score += *tag_score;
                }
            }
        }

        if let Some(def_name_score) = scoring.target_def_name_scores.get(target_def_name) {
            score += *def_name_score;
        }

        for field_score in &scoring.actor_field_scores {
            let value = self
                .world
                .entity_for_def(actor_def_name)
                .and_then(|entity| entity.components.get(&field_score.component))
                .and_then(|component| component.get(&field_score.field))
                .and_then(Value::as_i64);

            if value.is_some_and(|value| {
                field_score.min.is_none_or(|min| value >= min)
                    && field_score.max.is_none_or(|max| value <= max)
            }) {
                score += field_score.score;
            }
        }

        score
    }

    fn relationship_field_at_least(
        &self,
        source_def_name: &str,
        target_def_name: &str,
        field: &str,
        minimum: i64,
    ) -> bool {
        self.find_relationship_entity(source_def_name, target_def_name)
            .and_then(|entity_id| self.world.entity(entity_id))
            .and_then(|entity| entity.components.get("Relationship"))
            .and_then(|relationship| relationship.get(field))
            .and_then(Value::as_i64)
            .is_some_and(|value| value >= minimum)
    }

    pub fn resolve_weekly_plan(
        &self,
        actor_def_name: &str,
        picks: &[PlanPickInput],
    ) -> std::result::Result<PlanResolution, WeeklyPlan> {
        let plan = self.build_weekly_plan(actor_def_name, picks);
        if !plan.is_valid {
            return Err(plan);
        }

        let mut resolved_game = self.clone();
        let mut commands = Vec::new();
        let mut errors = Vec::new();

        for entry in &plan.entries {
            let (entry_commands, entry_errors) =
                self.commands_for_plan_entry(actor_def_name, entry);
            commands.extend(entry_commands);
            errors.extend(entry_errors);
        }

        let mut events = Vec::new();
        let mut changes = Vec::new();
        let mut output_requests = Vec::new();
        let mut rendered_text = Vec::new();
        if errors.is_empty() {
            for command in &commands {
                if let Some(output_request) = command.output_request() {
                    output_requests.push(output_request);
                } else if matches!(command, Command::EmitEvent { .. }) {
                    match resolved_game.event_record_for_command(command, events.len() + 1) {
                        Ok(event) => events.push(event),
                        Err(error) => errors.push(error),
                    }
                } else {
                    match resolved_game.apply_command(command) {
                        Ok(command_changes) => changes.extend(command_changes),
                        Err(error) => errors.push(error),
                    }
                }
            }
        }

        if errors.is_empty() {
            for output_request in &output_requests {
                match resolved_game.render_output_request(output_request) {
                    Ok(rendered) => rendered_text.push(rendered),
                    Err(error) => errors.push(error),
                }
            }
        }

        Ok(PlanResolution {
            plan,
            commands,
            events,
            changes,
            output_requests,
            rendered_text,
            errors,
            resolved_game,
        })
    }

    fn commands_for_plan_entry(
        &self,
        actor_def_name: &str,
        entry: &WeeklyPlanEntry,
    ) -> (Vec<Command>, Vec<ResolutionError>) {
        let mut commands = Vec::new();
        let mut errors = Vec::new();
        let Some(action) = self.actions.get(&entry.action_id) else {
            return (commands, errors);
        };

        for effect in &action.effects {
            match effect_to_command(&self.effect_definitions, actor_def_name, entry, effect) {
                Ok(command) => commands.push(command),
                Err(error) => errors.push(error),
            }
        }

        (commands, errors)
    }

    fn apply_command(
        &mut self,
        command: &Command,
    ) -> std::result::Result<Vec<StateChange>, ResolutionError> {
        match command {
            Command::ModifyComponentField {
                entity_def_name,
                component,
                field,
                delta,
                ..
            } => self.modify_component_field(entity_def_name, component, field, *delta),
            Command::ModifyRelationshipField {
                source_def_name,
                target_def_name,
                field,
                delta,
                create_if_missing,
                slot,
                action_id,
            } => {
                let relationship_entity =
                    self.find_relationship_entity(source_def_name, target_def_name);
                let relationship_entity = if let Some(entity_id) = relationship_entity {
                    entity_id
                } else if *create_if_missing {
                    self.create_relationship_entity(source_def_name, target_def_name)
                } else {
                    return Err(ResolutionError::MissingRelationship {
                        slot: *slot,
                        action_id: action_id.clone(),
                        source_def_name: source_def_name.clone(),
                        target_def_name: target_def_name.clone(),
                    });
                };

                let relationship_def_name = self
                    .world
                    .entity(relationship_entity)
                    .map(|entity| entity.def_name.clone())
                    .unwrap_or_else(|| relationship_def_name(source_def_name, target_def_name));

                self.modify_component_field(&relationship_def_name, "Relationship", field, *delta)
            }
            Command::CreateOutputRequest { .. } => Ok(Vec::new()),
            Command::EmitEvent { .. } => Ok(Vec::new()),
        }
    }

    fn modify_component_field(
        &mut self,
        entity_def_name: &str,
        component: &str,
        field: &str,
        delta: i64,
    ) -> std::result::Result<Vec<StateChange>, ResolutionError> {
        let Some(entity_id) = self.world.entity_id_for_def(entity_def_name) else {
            return Err(ResolutionError::UnknownEffectEntity {
                slot: 0,
                action_id: "internal".to_owned(),
                entity_ref: entity_def_name.to_owned(),
            });
        };
        let entity = self.world.entity_mut(entity_id).ok_or_else(|| {
            ResolutionError::UnknownEffectEntity {
                slot: 0,
                action_id: "internal".to_owned(),
                entity_ref: entity_def_name.to_owned(),
            }
        })?;

        let component_value = entity
            .components
            .entry(component.to_owned())
            .or_insert_with(|| Value::Object(Default::default()));
        let Some(component_object) = component_value.as_object_mut() else {
            return Err(ResolutionError::InvalidComponentShape {
                entity_def_name: entity_def_name.to_owned(),
                component: component.to_owned(),
            });
        };

        let before = component_object
            .get(field)
            .cloned()
            .unwrap_or_else(|| Value::Number(0.into()));
        let Some(before_i64) = before.as_i64() else {
            return Err(ResolutionError::NonNumericField {
                entity_def_name: entity_def_name.to_owned(),
                component: component.to_owned(),
                field: field.to_owned(),
            });
        };
        let after_i64 = before_i64 + delta;
        let after = Value::Number(after_i64.into());
        component_object.insert(field.to_owned(), after.clone());

        Ok(vec![StateChange {
            entity_def_name: entity_def_name.to_owned(),
            component: component.to_owned(),
            field: field.to_owned(),
            before,
            after,
        }])
    }

    fn find_relationship_entity(
        &self,
        source_def_name: &str,
        target_def_name: &str,
    ) -> Option<EntityId> {
        self.world.entities.iter().find_map(|entity| {
            let relationship = entity.components.get("Relationship")?;
            let source_id = relationship.get("sourceID").and_then(Value::as_str)?;
            let target_id = relationship.get("targetID").and_then(Value::as_str)?;
            if source_id == source_def_name && target_id == target_def_name {
                Some(entity.id)
            } else {
                None
            }
        })
    }

    fn create_relationship_entity(
        &mut self,
        source_def_name: &str,
        target_def_name: &str,
    ) -> EntityId {
        let next_id = EntityId(self.world.entities.len() as u64 + 1);
        let def_name = relationship_def_name(source_def_name, target_def_name);
        let source_name = self.entity_label(source_def_name).to_owned();
        let target_name = self.entity_label(target_def_name).to_owned();
        let mut components = IndexMap::new();
        components.insert(
            "Description".to_owned(),
            serde_json::json!({
                "name": format!("{source_name} -> {target_name} relationship"),
                "pronouns": "it/it/its/its/itself"
            }),
        );
        components.insert(
            "Relationship".to_owned(),
            serde_json::json!({
                "sourceID": source_def_name,
                "targetID": target_def_name
            }),
        );
        components.insert(
            "Tags".to_owned(),
            serde_json::json!({
                "values": ["relationship"]
            }),
        );

        self.world.entities.push(RuntimeEntity {
            id: next_id,
            def_name,
            components,
        });
        self.world.rebuild_indexes();
        next_id
    }

    fn render_output_request(
        &self,
        output_request: &OutputRequest,
    ) -> std::result::Result<RenderedText, ResolutionError> {
        let Some(template) = self.templates.get(&output_request.template_id) else {
            return Err(ResolutionError::MissingTemplate {
                slot: output_request.slot,
                action_id: output_request.action_id.clone(),
                template_id: output_request.template_id.clone(),
            });
        };
        let variant = select_template_variant(template, output_request);
        let text = self.render_template_text(output_request, &variant.text)?;

        Ok(RenderedText {
            slot: output_request.slot,
            action_id: output_request.action_id.clone(),
            template_id: output_request.template_id.clone(),
            variant_id: variant.variant_id.clone(),
            text,
        })
    }

    fn render_template_text(
        &self,
        output_request: &OutputRequest,
        template_text: &str,
    ) -> std::result::Result<String, ResolutionError> {
        let mut rendered = String::new();
        let mut remainder = template_text;

        while let Some(open_index) = remainder.find('{') {
            rendered.push_str(&remainder[..open_index]);
            let after_open = &remainder[open_index + 1..];
            let Some(close_index) = after_open.find('}') else {
                return Err(ResolutionError::UnsupportedPlaceholder {
                    slot: output_request.slot,
                    action_id: output_request.action_id.clone(),
                    template_id: output_request.template_id.clone(),
                    placeholder: after_open.to_owned(),
                });
            };
            let placeholder = &after_open[..close_index];
            rendered.push_str(&self.render_placeholder(output_request, placeholder)?);
            remainder = &after_open[close_index + 1..];
        }

        rendered.push_str(remainder);
        Ok(rendered)
    }

    fn render_placeholder(
        &self,
        output_request: &OutputRequest,
        placeholder: &str,
    ) -> std::result::Result<String, ResolutionError> {
        let mut parts = placeholder.split('.');
        let Some(binding) = parts.next().filter(|binding| !binding.is_empty()) else {
            return Err(ResolutionError::UnsupportedPlaceholder {
                slot: output_request.slot,
                action_id: output_request.action_id.clone(),
                template_id: output_request.template_id.clone(),
                placeholder: placeholder.to_owned(),
            });
        };
        let Some(entity_def_name) = output_request.bindings.get(binding) else {
            return Err(ResolutionError::UnknownTemplateBinding {
                slot: output_request.slot,
                action_id: output_request.action_id.clone(),
                template_id: output_request.template_id.clone(),
                binding: binding.to_owned(),
            });
        };
        let Some(entity) = self.world.entity_for_def(entity_def_name) else {
            return Err(ResolutionError::UnknownOutputEntity {
                slot: output_request.slot,
                action_id: output_request.action_id.clone(),
                template_id: output_request.template_id.clone(),
                binding: binding.to_owned(),
                entity_def_name: entity_def_name.clone(),
            });
        };
        let remaining = parts.collect::<Vec<_>>();
        render_entity_placeholder(entity, &remaining).ok_or_else(|| {
            ResolutionError::UnsupportedPlaceholder {
                slot: output_request.slot,
                action_id: output_request.action_id.clone(),
                template_id: output_request.template_id.clone(),
                placeholder: placeholder.to_owned(),
            }
        })
    }

    fn event_record_for_command(
        &self,
        command: &Command,
        sequence: usize,
    ) -> std::result::Result<EventRecord, ResolutionError> {
        let Command::EmitEvent {
            slot,
            action_id,
            event_type,
            source_def_name,
            target_def_name,
            location_ref_def_name,
            tags,
            payload,
        } = command
        else {
            unreachable!("event_record_for_command only accepts event commands");
        };

        self.require_event_entity(*slot, action_id, source_def_name)?;
        self.require_event_entity(*slot, action_id, target_def_name)?;
        self.require_event_entity(*slot, action_id, location_ref_def_name)?;
        let location = self.event_location_for_def(*slot, action_id, location_ref_def_name)?;
        let event_definition = self.event_definitions.get(event_type);
        let mut merged_tags = Vec::new();

        if let Some(event_definition) = event_definition {
            append_unique_tags(&mut merged_tags, &event_definition.default_tags);
        }
        append_unique_tags(&mut merged_tags, tags);

        Ok(EventRecord {
            sequence,
            slot: *slot,
            action_id: action_id.clone(),
            event_type: event_type.clone(),
            source: source_def_name.clone(),
            target: target_def_name.clone(),
            location,
            tags: merged_tags,
            payload: payload.clone(),
        })
    }

    fn require_event_entity(
        &self,
        slot: usize,
        action_id: &str,
        entity_def_name: &str,
    ) -> std::result::Result<(), ResolutionError> {
        if self.world.entity_for_def(entity_def_name).is_some() {
            Ok(())
        } else {
            Err(ResolutionError::UnknownEffectEntity {
                slot,
                action_id: action_id.to_owned(),
                entity_ref: entity_def_name.to_owned(),
            })
        }
    }

    fn event_location_for_def(
        &self,
        slot: usize,
        action_id: &str,
        entity_def_name: &str,
    ) -> std::result::Result<String, ResolutionError> {
        let Some(entity) = self.world.entity_for_def(entity_def_name) else {
            return Err(ResolutionError::UnknownEffectEntity {
                slot,
                action_id: action_id.to_owned(),
                entity_ref: entity_def_name.to_owned(),
            });
        };

        Ok(location_parent_id_from_components(&entity.components)
            .unwrap_or(entity_def_name)
            .to_owned())
    }

    fn reaction_records_for_events(
        &self,
        round: usize,
        timing: ReactionTiming,
        events: &[EventRecord],
        next_sequence: &mut usize,
    ) -> Vec<ReactionRecord> {
        let mut records = Vec::new();

        for event in events {
            for reaction in self.reaction_definitions.values() {
                if reaction_timing(&reaction.timing) != Some(timing) {
                    continue;
                }
                if !reaction_trigger_matches(reaction, event) {
                    continue;
                }

                for observer_def_name in self.reaction_observers(reaction, event) {
                    if !self.reaction_relationship_requirements_match(
                        reaction,
                        event,
                        &observer_def_name,
                    ) {
                        continue;
                    }
                    let (commands, errors) =
                        self.commands_for_reaction(reaction, event, &observer_def_name, round);
                    records.push(ReactionRecord {
                        sequence: *next_sequence,
                        round,
                        timing,
                        reaction_id: reaction.reaction_id.clone(),
                        event_sequence: event.sequence,
                        observer_def_name,
                        source_def_name: event.source.clone(),
                        target_def_name: event.target.clone(),
                        commands,
                        changes: Vec::new(),
                        errors,
                    });
                    *next_sequence += 1;
                }
            }
        }

        records
    }

    fn reaction_observers(
        &self,
        reaction: &ReactionDefinition,
        event: &EventRecord,
    ) -> Vec<String> {
        let Some(scope) = reaction_observer_scope(&reaction.observer_query.scope) else {
            return Vec::new();
        };
        let mut observer_def_names = Vec::new();

        match scope {
            ReactionObserverScope::SameLocation => {
                for entity_id in self.world.children_of(&event.location) {
                    if let Some(entity) = self.world.entity(*entity_id) {
                        observer_def_names.push(entity.def_name.clone());
                    }
                }
            }
            ReactionObserverScope::Participants => {
                observer_def_names.push(event.source.clone());
                if event.target != event.source {
                    observer_def_names.push(event.target.clone());
                }
            }
            ReactionObserverScope::HasTag => {
                for tag in observer_scope_tags(&reaction.observer_query) {
                    if let Some(entity_ids) = self.world.tag_index.get(&tag) {
                        for entity_id in entity_ids {
                            if let Some(entity) = self.world.entity(*entity_id) {
                                observer_def_names.push(entity.def_name.clone());
                            }
                        }
                    }
                }
            }
            ReactionObserverScope::SharesAnyTagWith => {
                let share_with = reaction
                    .observer_query
                    .share_with
                    .as_deref()
                    .unwrap_or("source");
                let anchor_def_name = if share_with == "target" {
                    &event.target
                } else {
                    &event.source
                };
                let Some(anchor) = self.world.entity_for_def(anchor_def_name) else {
                    return Vec::new();
                };
                let anchor_tags = tag_values(&anchor.components);
                let configured_tags = observer_scope_tags(&reaction.observer_query);
                for entity in &self.world.entities {
                    let entity_tags = tag_values(&entity.components);
                    if configured_tags.iter().any(|tag| {
                        anchor_tags.contains(&tag.as_str()) && entity_tags.contains(&tag.as_str())
                    }) {
                        observer_def_names.push(entity.def_name.clone());
                    }
                }
            }
        }

        let mut deduped = Vec::new();
        for observer_def_name in observer_def_names {
            if deduped
                .iter()
                .any(|existing| existing == &observer_def_name)
            {
                continue;
            }
            if self.reaction_observer_matches_filters(reaction, event, &observer_def_name)
                && self.reaction_relationship_requirements_match(
                    reaction,
                    event,
                    &observer_def_name,
                )
            {
                deduped.push(observer_def_name);
            }
        }

        deduped
    }

    fn reaction_observer_matches_filters(
        &self,
        reaction: &ReactionDefinition,
        event: &EventRecord,
        observer_def_name: &str,
    ) -> bool {
        if reaction.observer_query.exclude_source && observer_def_name == event.source {
            return false;
        }
        if reaction.observer_query.exclude_target && observer_def_name == event.target {
            return false;
        }

        let Some(observer) = self.world.entity_for_def(observer_def_name) else {
            return false;
        };
        for component in &reaction.observer_query.all_components {
            if !observer.components.contains_key(component) {
                return false;
            }
        }

        let tags = tag_values(&observer.components);
        if !reaction
            .observer_query
            .all_tags
            .iter()
            .all(|tag| tags.contains(&tag.as_str()))
        {
            return false;
        }
        if !reaction.observer_query.any_tags.is_empty()
            && !reaction
                .observer_query
                .any_tags
                .iter()
                .any(|tag| tags.contains(&tag.as_str()))
        {
            return false;
        }

        true
    }

    fn reaction_relationship_requirements_match(
        &self,
        reaction: &ReactionDefinition,
        event: &EventRecord,
        observer_def_name: &str,
    ) -> bool {
        reaction
            .relationship_requirements
            .iter()
            .all(|requirement| {
                let Some(source_def_name) =
                    resolve_reaction_entity_ref(&requirement.source, observer_def_name, event)
                else {
                    return false;
                };
                let Some(target_def_name) =
                    resolve_reaction_entity_ref(&requirement.target, observer_def_name, event)
                else {
                    return false;
                };
                let Some(entity_id) =
                    self.find_relationship_entity(&source_def_name, &target_def_name)
                else {
                    return false;
                };
                let Some(value) = self
                    .world
                    .entity(entity_id)
                    .and_then(|entity| entity.components.get("Relationship"))
                    .and_then(|relationship| relationship.get(&requirement.field))
                    .and_then(Value::as_i64)
                else {
                    return false;
                };

                requirement.min.is_none_or(|min| value >= min)
                    && requirement.max.is_none_or(|max| value <= max)
            })
    }

    fn commands_for_reaction(
        &self,
        reaction: &ReactionDefinition,
        event: &EventRecord,
        observer_def_name: &str,
        round: usize,
    ) -> (Vec<Command>, Vec<ResolutionError>) {
        let mut commands = Vec::new();
        let mut errors = Vec::new();

        for effect in &reaction.effects {
            match reaction_effect_to_command(reaction, event, observer_def_name, round, effect) {
                Ok(command) => commands.push(command),
                Err(error) => errors.push(error),
            }
        }

        (commands, errors)
    }

    fn apply_reaction_records(&mut self, records: &mut [ReactionRecord]) {
        let mut scratch = self.clone();
        let mut record_changes = vec![Vec::<StateChange>::new(); records.len()];
        let mut has_error = records.iter().any(|record| !record.errors.is_empty());

        for (record_index, record) in records.iter_mut().enumerate() {
            if !record.errors.is_empty() {
                continue;
            }
            for command in &record.commands {
                match scratch.apply_command(command) {
                    Ok(changes) => record_changes[record_index].extend(changes),
                    Err(error) => {
                        record.errors.push(error);
                        has_error = true;
                    }
                }
            }
        }

        if !has_error {
            for (record, changes) in records.iter_mut().zip(record_changes) {
                record.changes = changes;
            }
            *self = scratch;
        }
    }
}

impl Command {
    fn output_request(&self) -> Option<OutputRequest> {
        match self {
            Self::CreateOutputRequest {
                slot,
                action_id,
                template_id,
                bindings,
                audience,
            } => Some(OutputRequest {
                slot: *slot,
                action_id: action_id.clone(),
                template_id: template_id.clone(),
                bindings: bindings.clone(),
                audience: audience.clone(),
            }),
            _ => None,
        }
    }
}

fn append_reactions_to_round(round: &mut RoundResolution, reaction_records: Vec<ReactionRecord>) {
    for reaction in reaction_records {
        round.commands.extend(reaction.commands.clone());
        round.changes.extend(reaction.changes.clone());
        round.errors.extend(reaction.errors.clone());
        round.reactions.push(reaction);
    }
}

fn reaction_timing(value: &str) -> Option<ReactionTiming> {
    match value {
        "sameRoundPost" => Some(ReactionTiming::SameRoundPost),
        "nextRoundStart" => Some(ReactionTiming::NextRoundStart),
        _ => None,
    }
}

fn reaction_observer_scope(value: &str) -> Option<ReactionObserverScope> {
    match value {
        "sameLocation" => Some(ReactionObserverScope::SameLocation),
        "participants" => Some(ReactionObserverScope::Participants),
        "hasTag" => Some(ReactionObserverScope::HasTag),
        "sharesAnyTagWith" => Some(ReactionObserverScope::SharesAnyTagWith),
        _ => None,
    }
}

fn observer_scope_tags(query: &ReactionObserverQuery) -> Vec<String> {
    let mut tags = Vec::new();
    if let Some(tag) = &query.tag {
        tags.push(tag.clone());
    }
    tags.extend(query.tags.clone());
    tags
}

fn reaction_trigger_matches(reaction: &ReactionDefinition, event: &EventRecord) -> bool {
    if !reaction.trigger.event_types.is_empty()
        && !reaction
            .trigger
            .event_types
            .iter()
            .any(|event_type| event_type == &event.event_type)
    {
        return false;
    }
    if !reaction.trigger.action_ids.is_empty()
        && !reaction
            .trigger
            .action_ids
            .iter()
            .any(|action_id| action_id == &event.action_id)
    {
        return false;
    }
    if !reaction
        .trigger
        .all_tags
        .iter()
        .all(|tag| event.tags.iter().any(|event_tag| event_tag == tag))
    {
        return false;
    }
    if !reaction.trigger.any_tags.is_empty()
        && !reaction
            .trigger
            .any_tags
            .iter()
            .any(|tag| event.tags.iter().any(|event_tag| event_tag == tag))
    {
        return false;
    }

    true
}

fn reaction_effect_to_command(
    reaction: &ReactionDefinition,
    event: &EventRecord,
    observer_def_name: &str,
    round: usize,
    effect: &ActionEffect,
) -> std::result::Result<Command, ResolutionError> {
    match effect.effect_type.as_str() {
        "modifyComponentField" => {
            let entity = reaction_effect_string(effect, round, &reaction.reaction_id, "entity")?;
            let component =
                reaction_effect_string(effect, round, &reaction.reaction_id, "component")?;
            let field = reaction_effect_string(effect, round, &reaction.reaction_id, "field")?;
            let delta = reaction_effect_delta(effect, round, &reaction.reaction_id)?;
            let entity_def_name = resolve_reaction_entity_ref(&entity, observer_def_name, event)
                .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                    slot: round,
                    action_id: reaction.reaction_id.clone(),
                    entity_ref: entity.clone(),
                })?;
            Ok(Command::ModifyComponentField {
                slot: round,
                action_id: reaction.reaction_id.clone(),
                entity_def_name,
                component,
                field,
                delta,
            })
        }
        "modifyRelationshipField" => {
            let source = reaction_effect_string(effect, round, &reaction.reaction_id, "source")?;
            let target = reaction_effect_string(effect, round, &reaction.reaction_id, "target")?;
            let field = reaction_effect_string(effect, round, &reaction.reaction_id, "field")?;
            let delta = reaction_effect_delta(effect, round, &reaction.reaction_id)?;
            let create_if_missing = effect
                .data
                .get("createIfMissing")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let source_def_name = resolve_reaction_entity_ref(&source, observer_def_name, event)
                .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                    slot: round,
                    action_id: reaction.reaction_id.clone(),
                    entity_ref: source.clone(),
                })?;
            let target_def_name = resolve_reaction_entity_ref(&target, observer_def_name, event)
                .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                    slot: round,
                    action_id: reaction.reaction_id.clone(),
                    entity_ref: target.clone(),
                })?;
            Ok(Command::ModifyRelationshipField {
                slot: round,
                action_id: reaction.reaction_id.clone(),
                source_def_name,
                target_def_name,
                field,
                delta,
                create_if_missing,
            })
        }
        _ => Err(ResolutionError::UnsupportedEffectExecutor {
            slot: round,
            action_id: reaction.reaction_id.clone(),
            effect_type: effect.effect_type.clone(),
            executor: "reaction".to_owned(),
        }),
    }
}

fn reaction_effect_string(
    effect: &ActionEffect,
    round: usize,
    reaction_id: &str,
    field: &str,
) -> std::result::Result<String, ResolutionError> {
    effect
        .data
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| ResolutionError::InvalidEffectData {
            slot: round,
            action_id: reaction_id.to_owned(),
            effect_type: effect.effect_type.clone(),
            field: field.to_owned(),
        })
}

fn reaction_effect_delta(
    effect: &ActionEffect,
    round: usize,
    reaction_id: &str,
) -> std::result::Result<i64, ResolutionError> {
    effect
        .data
        .get("delta")
        .and_then(Value::as_i64)
        .ok_or_else(|| ResolutionError::InvalidEffectDelta {
            slot: round,
            action_id: reaction_id.to_owned(),
        })
}

fn resolve_reaction_entity_ref(
    entity_ref: &str,
    observer_def_name: &str,
    event: &EventRecord,
) -> Option<String> {
    match entity_ref {
        "observer" => Some(observer_def_name.to_owned()),
        "source" => Some(event.source.clone()),
        "target" => Some(event.target.clone()),
        literal if !literal.is_empty() => Some(literal.to_owned()),
        _ => None,
    }
}

impl NpcAiScoring {
    fn from_action(action: &ActionDefinition) -> std::result::Result<Self, NpcPlanningError> {
        let Some(value) = action.ai_scoring.as_ref() else {
            return Ok(Self::default());
        };
        let object = value
            .as_object()
            .ok_or_else(|| invalid_ai_scoring(&action.action_id, "aiScoring must be an object"))?;

        let base_score = match object.get("baseScore") {
            Some(value) => scoring_i64(value).ok_or_else(|| {
                invalid_ai_scoring(&action.action_id, "baseScore must be an integer")
            })?,
            None => 0,
        };
        let repeat_penalty = match object.get("repeatPenalty") {
            Some(value) => {
                let penalty = scoring_i64(value).ok_or_else(|| {
                    invalid_ai_scoring(&action.action_id, "repeatPenalty must be an integer")
                })?;
                if penalty < 0 {
                    return Err(invalid_ai_scoring(
                        &action.action_id,
                        "repeatPenalty must be non-negative",
                    ));
                }
                penalty
            }
            None => 0,
        };
        let target_tag_scores = match object.get("targetTagScores") {
            Some(value) => scoring_map(value, &action.action_id, "targetTagScores")?,
            None => IndexMap::new(),
        };
        let target_def_name_scores = match object.get("targetDefNameScores") {
            Some(value) => scoring_map(value, &action.action_id, "targetDefNameScores")?,
            None => IndexMap::new(),
        };
        let actor_field_scores = match object.get("actorFieldScores") {
            Some(value) => scoring_actor_field_scores(value, &action.action_id)?,
            None => Vec::new(),
        };

        Ok(Self {
            base_score,
            repeat_penalty,
            target_tag_scores,
            target_def_name_scores,
            actor_field_scores,
        })
    }
}

fn npc_candidate_is_better(candidate: &NpcCandidate, best: &NpcCandidate) -> bool {
    candidate.score > best.score
        || (candidate.score == best.score && candidate.total_weekly_cost < best.total_weekly_cost)
        || (candidate.score == best.score
            && candidate.total_weekly_cost == best.total_weekly_cost
            && candidate.action_id < best.action_id)
        || (candidate.score == best.score
            && candidate.total_weekly_cost == best.total_weekly_cost
            && candidate.action_id == best.action_id
            && candidate.target_def_name < best.target_def_name)
}

fn scoring_map(
    value: &Value,
    action_id: &str,
    field_name: &str,
) -> std::result::Result<IndexMap<String, i64>, NpcPlanningError> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid_ai_scoring(action_id, format!("{field_name} must be an object")))?;
    let mut scores = IndexMap::new();
    for (key, value) in object {
        let score = scoring_i64(value).ok_or_else(|| {
            invalid_ai_scoring(action_id, format!("{field_name}.{key} must be an integer"))
        })?;
        scores.insert(key.clone(), score);
    }
    Ok(scores)
}

fn scoring_actor_field_scores(
    value: &Value,
    action_id: &str,
) -> std::result::Result<Vec<NpcActorFieldScore>, NpcPlanningError> {
    let entries = value
        .as_array()
        .ok_or_else(|| invalid_ai_scoring(action_id, "actorFieldScores must be an array"))?;
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let object = entry.as_object().ok_or_else(|| {
                invalid_ai_scoring(
                    action_id,
                    format!("actorFieldScores.{index} must be an object"),
                )
            })?;
            let component = object
                .get("component")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    invalid_ai_scoring(
                        action_id,
                        format!("actorFieldScores.{index}.component must be a string"),
                    )
                })?;
            let field = object.get("field").and_then(Value::as_str).ok_or_else(|| {
                invalid_ai_scoring(
                    action_id,
                    format!("actorFieldScores.{index}.field must be a string"),
                )
            })?;
            let score = object.get("score").and_then(scoring_i64).ok_or_else(|| {
                invalid_ai_scoring(
                    action_id,
                    format!("actorFieldScores.{index}.score must be an integer"),
                )
            })?;
            let min = optional_scoring_i64(object.get("min"), action_id, || {
                format!("actorFieldScores.{index}.min must be an integer")
            })?;
            let max = optional_scoring_i64(object.get("max"), action_id, || {
                format!("actorFieldScores.{index}.max must be an integer")
            })?;

            Ok(NpcActorFieldScore {
                component: component.to_owned(),
                field: field.to_owned(),
                min,
                max,
                score,
            })
        })
        .collect()
}

fn optional_scoring_i64(
    value: Option<&Value>,
    action_id: &str,
    message: impl FnOnce() -> String,
) -> std::result::Result<Option<i64>, NpcPlanningError> {
    value
        .map(|value| scoring_i64(value).ok_or_else(|| invalid_ai_scoring(action_id, message())))
        .transpose()
}

fn scoring_i64(value: &Value) -> Option<i64> {
    value.as_i64()
}

fn invalid_ai_scoring(action_id: &str, message: impl Into<String>) -> NpcPlanningError {
    NpcPlanningError::InvalidAiScoring {
        action_id: action_id.to_owned(),
        message: message.into(),
    }
}

fn api_error(code: &str, message: impl Into<String>, details: Value) -> ApiErrorView {
    ApiErrorView {
        code: code.to_owned(),
        message: message.into(),
        details,
    }
}

fn api_error_from_anyhow(error: anyhow::Error) -> ApiErrorView {
    if let Some(error) = error.downcast_ref::<AffordanceError>() {
        return api_error_from_affordance(error);
    }

    api_error("operation_failed", error.to_string(), serde_json::json!({}))
}

fn api_error_from_affordance(error: &AffordanceError) -> ApiErrorView {
    match error {
        AffordanceError::UnknownActor { def_name } => api_error(
            "unknown_actor",
            error.to_string(),
            serde_json::json!({ "actorDefName": def_name }),
        ),
        AffordanceError::UnknownTarget { def_name } => api_error(
            "unknown_target",
            error.to_string(),
            serde_json::json!({ "targetDefName": def_name }),
        ),
    }
}

fn api_error_from_inspection(error: InspectionError) -> ApiErrorView {
    match &error {
        InspectionError::UnknownEntity { def_name } => api_error(
            "unknown_entity",
            error.to_string(),
            serde_json::json!({ "entityDefName": def_name }),
        ),
        InspectionError::UnknownActorContext { def_name } => api_error(
            "unknown_actor",
            error.to_string(),
            serde_json::json!({ "actorDefName": def_name }),
        ),
        InspectionError::ActionMenu {
            actor_def_name,
            target_def_name,
            ..
        } => api_error(
            "action_menu_failed",
            error.to_string(),
            serde_json::json!({
                "actorDefName": actor_def_name,
                "targetDefName": target_def_name
            }),
        ),
        InspectionError::HiddenEntity {
            entity_def_name,
            observer_def_name,
            knowledge_id,
        } => api_error(
            "hidden_entity",
            error.to_string(),
            serde_json::json!({
                "entityDefName": entity_def_name,
                "observerDefName": observer_def_name,
                "knowledgeID": knowledge_id
            }),
        ),
    }
}

fn api_error_from_npc_planning(error: NpcPlanningError) -> ApiErrorView {
    match &error {
        NpcPlanningError::UnknownActor { actor_def_name } => api_error(
            "unknown_actor",
            error.to_string(),
            serde_json::json!({ "actorDefName": actor_def_name }),
        ),
        NpcPlanningError::NonNpcActor { actor_def_name } => api_error(
            "non_npc_actor",
            error.to_string(),
            serde_json::json!({ "actorDefName": actor_def_name }),
        ),
        NpcPlanningError::InvalidAiScoring { action_id, .. } => api_error(
            "invalid_ai_scoring",
            error.to_string(),
            serde_json::json!({ "actionID": action_id }),
        ),
        NpcPlanningError::PlannerFailed { actor_def_name, .. } => api_error(
            "npc_planner_failed",
            error.to_string(),
            serde_json::json!({ "actorDefName": actor_def_name }),
        ),
    }
}

fn api_error_from_plan_validation(error: &PlanValidationError) -> ApiErrorView {
    let code = match error {
        PlanValidationError::UnknownActor { .. } => "unknown_actor",
        PlanValidationError::UnknownTarget { .. } => "unknown_target",
        PlanValidationError::UnknownAction { .. } => "unknown_action",
        PlanValidationError::UnavailableActionTarget { .. } => "unavailable_action_target",
        PlanValidationError::InvalidWeeklyActionCost { .. } => "invalid_weekly_action_cost",
        PlanValidationError::BudgetExceeded { .. } => "budget_exceeded",
        PlanValidationError::MissingActorLocation { .. } => "missing_actor_location",
        PlanValidationError::NoTravelPath { .. } => "no_travel_path",
        PlanValidationError::BlockedTravelPolicy { .. } => "blocked_travel_policy",
        PlanValidationError::InvalidTravelConfig { .. } => "invalid_travel_config",
        PlanValidationError::UnknownTravelPolicy { .. } => "unknown_travel_policy",
    };

    api_error(
        code,
        error.to_string(),
        serde_json::to_value(error).unwrap_or(Value::Null),
    )
}

fn api_error_from_resolution(error: &ResolutionError) -> ApiErrorView {
    let code = match error {
        ResolutionError::InvalidEffectDelta { .. } => "invalid_effect_delta",
        ResolutionError::UnknownEffectEntity { .. } => "unknown_effect_entity",
        ResolutionError::MissingRelationship { .. } => "missing_relationship",
        ResolutionError::InvalidEffectData { .. } => "invalid_effect_data",
        ResolutionError::UnsupportedEffectExecutor { .. } => "unsupported_effect_executor",
        ResolutionError::MissingTemplate { .. } => "missing_template",
        ResolutionError::UnknownTemplateBinding { .. } => "unknown_template_binding",
        ResolutionError::UnknownOutputEntity { .. } => "unknown_output_entity",
        ResolutionError::UnsupportedPlaceholder { .. } => "unsupported_placeholder",
        ResolutionError::InvalidComponentShape { .. } => "invalid_component_shape",
        ResolutionError::NonNumericField { .. } => "non_numeric_field",
    };

    api_error(
        code,
        error.to_string(),
        serde_json::to_value(error).unwrap_or(Value::Null),
    )
}

pub fn load_core(data_root: impl AsRef<Path>) -> Result<LoadedGame> {
    let data_root = data_root.as_ref();
    if !data_root.is_dir() {
        return Err(LoadError::DataRootMissing {
            path: data_root.display().to_string(),
        }
        .into());
    }

    let configs = load_unique(
        &data_root.join("Config"),
        "config",
        |config: &ConfigDefinition| &config.id,
    )?;
    let components = load_unique(
        &data_root.join("Components"),
        "component",
        |component: &ComponentRegistryEntry| &component.component_name,
    )?;
    let effect_definitions = load_unique(
        &data_root.join("Effects"),
        "effect",
        |effect: &EffectDefinition| &effect.effect_type,
    )?;
    let event_definitions = load_unique(
        &data_root.join("Events"),
        "event",
        |event: &EventDefinition| &event.event_type,
    )?;
    let requirement_definitions = load_unique(
        &data_root.join("Requirements"),
        "requirement",
        |requirement: &RequirementDefinition| &requirement.requirement_type,
    )?;
    let templates = load_unique(
        &data_root.join("Templates"),
        "template",
        |template: &TemplateDefinition| &template.template_id,
    )?;
    let reaction_definitions = load_unique(
        &data_root.join("Reactions"),
        "reaction",
        |reaction: &ReactionDefinition| &reaction.reaction_id,
    )?;
    let knowledge_definitions = load_unique(
        &data_root.join("Knowledge"),
        "knowledge topic",
        |knowledge: &KnowledgeTopicDefinition| &knowledge.knowledge_id,
    )?;
    let entity_definitions = load_unique(
        &data_root.join("Defs"),
        "entity definition",
        |entity: &EntityDefinition| &entity.def_name,
    )?;
    let actions = load_unique(
        &data_root.join("Actions"),
        "action",
        |action: &ActionDefinition| &action.action_id,
    )?;

    validate_effect_registry(&effect_definitions)?;
    validate_requirement_registry(&requirement_definitions)?;
    validate_action_effects(&actions, &effect_definitions, &event_definitions)?;
    validate_action_requirements(&actions, &requirement_definitions)?;
    validate_templates(&templates)?;
    validate_reactions(
        &reaction_definitions,
        &event_definitions,
        &effect_definitions,
    )?;
    validate_knowledge_definitions(&knowledge_definitions, &entity_definitions, &actions)?;
    validate_action_knowledge_gates(&actions, &knowledge_definitions)?;
    validate_travel_config(&configs)?;
    validate_action_travel_policies(&actions, &configs)?;
    validate_travel_scopes(&entity_definitions)?;
    validate_location_references(&entity_definitions)?;
    validate_connection_references(&entity_definitions, &configs)?;

    let world = World::instantiate(&entity_definitions);

    Ok(LoadedGame {
        configs,
        components,
        effect_definitions,
        event_definitions,
        requirement_definitions,
        templates,
        reaction_definitions,
        knowledge_definitions,
        entity_definitions,
        actions,
        world,
        clock: SaveClock::default(),
    })
}

pub fn save_game_to_path(
    game: &LoadedGame,
    path: impl AsRef<Path>,
) -> std::result::Result<(), SaveLoadError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let text = serde_json::to_string_pretty(&game.to_save_data())?;
    fs::write(path, text)?;
    Ok(())
}

pub fn load_game_from_path(
    data_root: impl AsRef<Path>,
    save_path: impl AsRef<Path>,
) -> std::result::Result<LoadedGame, SaveLoadError> {
    let base_game = load_core(data_root).map_err(|error| SaveLoadError::BaseLoad {
        message: error.to_string(),
    })?;
    let text = fs::read_to_string(save_path)?;
    let save = serde_json::from_str(&text)?;
    LoadedGame::from_save_data(base_game, save)
}

fn load_unique<T, F>(dir: &Path, kind: &'static str, id_selector: F) -> Result<IndexMap<String, T>>
where
    T: DeserializeOwned,
    F: Fn(&T) -> &str,
{
    let mut loaded = IndexMap::new();
    let mut source_paths: IndexMap<String, PathBuf> = IndexMap::new();

    for path in json_paths(dir)? {
        let text = fs::read_to_string(&path)
            .with_context(|| format!("failed to read {}", path.display()))?;
        let item: T = serde_json::from_str(&text)
            .with_context(|| format!("failed to parse {}", path.display()))?;
        let id = id_selector(&item).to_owned();

        if let Some(first_path) = source_paths.get(&id) {
            return Err(LoadError::Duplicate {
                kind,
                id,
                first_path: first_path.display().to_string(),
                new_path: path.display().to_string(),
            }
            .into());
        }

        source_paths.insert(id.clone(), path);
        loaded.insert(id, item);
    }

    Ok(loaded)
}

fn json_paths(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut paths = Vec::new();
    collect_json_paths(dir, &mut paths)?;
    paths.sort();
    Ok(paths)
}

fn collect_json_paths(dir: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| format!("failed to read {}", dir.display()))? {
        let entry = entry.with_context(|| format!("failed to read entry in {}", dir.display()))?;
        let path = entry.path();

        if path.is_dir() {
            collect_json_paths(&path, paths)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "json")
        {
            paths.push(path);
        }
    }

    Ok(())
}

fn validate_location_references(
    entity_definitions: &IndexMap<String, EntityDefinition>,
) -> Result<()> {
    for definition in entity_definitions.values() {
        if let Some(parent_id) = location_parent_id(definition) {
            if !entity_definitions.contains_key(parent_id) {
                return Err(LoadError::UnresolvedParent {
                    def_name: definition.def_name.clone(),
                    parent_id: parent_id.to_owned(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_travel_config(configs: &IndexMap<String, ConfigDefinition>) -> Result<()> {
    if configs.contains_key("core.travel_rules") {
        travel_rules_from_configs(configs)
            .map(|_| ())
            .map_err(|message| LoadError::InvalidTravelConfig { message })?;
    }

    Ok(())
}

fn validate_action_travel_policies(
    actions: &IndexMap<String, ActionDefinition>,
    configs: &IndexMap<String, ConfigDefinition>,
) -> Result<()> {
    let has_travel_policy = actions
        .values()
        .any(|action| action.travel_policy.as_deref().is_some());
    if !has_travel_policy {
        return Ok(());
    }

    let travel_rules = travel_rules_from_configs(configs)
        .map_err(|message| LoadError::InvalidTravelConfig { message })?;
    for action in actions.values() {
        let Some(travel_policy) = action.travel_policy.as_deref() else {
            continue;
        };
        if !travel_rules.policies.contains_key(travel_policy) {
            return Err(LoadError::UnknownTravelPolicy {
                action_id: action.action_id.clone(),
                travel_policy: travel_policy.to_owned(),
            }
            .into());
        }
    }

    Ok(())
}

fn validate_travel_scopes(entity_definitions: &IndexMap<String, EntityDefinition>) -> Result<()> {
    for definition in entity_definitions.values() {
        travel_scope_level_from_components(&definition.components).map_err(|message| {
            LoadError::InvalidTravelScope {
                def_name: definition.def_name.clone(),
                message,
            }
        })?;
    }

    Ok(())
}

fn validate_connection_references(
    entity_definitions: &IndexMap<String, EntityDefinition>,
    configs: &IndexMap<String, ConfigDefinition>,
) -> Result<()> {
    let _ = configs;

    for definition in entity_definitions.values() {
        let edges = connection_edges_from_components(&definition.components).map_err(|reason| {
            LoadError::InvalidConnection {
                def_name: definition.def_name.clone(),
                exit: "*".to_owned(),
                reason,
            }
        })?;
        for edge in edges {
            let Some(target_definition) = entity_definitions.get(&edge.target_def_name) else {
                return Err(LoadError::UnresolvedConnectionTarget {
                    def_name: definition.def_name.clone(),
                    exit: edge.exit_name,
                    target_def_name: edge.target_def_name,
                }
                .into());
            };
            if !target_definition.components.contains_key("TravelNode") {
                return Err(LoadError::ConnectionTargetMissingTravelNode {
                    def_name: definition.def_name.clone(),
                    exit: edge.exit_name,
                    target_def_name: target_definition.def_name.clone(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_saved_entities(entities: &[RuntimeEntity]) -> std::result::Result<(), SaveLoadError> {
    let mut ids = IndexMap::<u64, ()>::new();
    let mut by_def_name = IndexMap::<String, &RuntimeEntity>::new();

    for (index, entity) in entities.iter().enumerate() {
        if entity.id.0 == 0 || entity.id.0 as usize != index + 1 {
            return Err(SaveLoadError::MalformedSave {
                message: format!(
                    "entity `{}` has id {}; saved entity IDs must be sequential starting at 1",
                    entity.def_name, entity.id.0
                ),
            });
        }

        if ids.insert(entity.id.0, ()).is_some() {
            return Err(SaveLoadError::DuplicateEntityId { id: entity.id.0 });
        }

        if by_def_name
            .insert(entity.def_name.clone(), entity)
            .is_some()
        {
            return Err(SaveLoadError::DuplicateEntityDefName {
                def_name: entity.def_name.clone(),
            });
        }
    }

    for entity in entities {
        if let Some(parent_id) = location_parent_id_from_components(&entity.components) {
            if !by_def_name.contains_key(parent_id) {
                return Err(SaveLoadError::UnresolvedParent {
                    def_name: entity.def_name.clone(),
                    parent_id: parent_id.to_owned(),
                });
            }
        }

        let edges = connection_edges_from_components(&entity.components).map_err(|reason| {
            SaveLoadError::InvalidConnection {
                def_name: entity.def_name.clone(),
                exit: "*".to_owned(),
                reason,
            }
        })?;
        for edge in edges {
            let Some(target) = by_def_name.get(&edge.target_def_name) else {
                return Err(SaveLoadError::UnresolvedConnectionTarget {
                    def_name: entity.def_name.clone(),
                    exit: edge.exit_name,
                    target_def_name: edge.target_def_name,
                });
            };
            if !target.components.contains_key("TravelNode") {
                return Err(SaveLoadError::ConnectionTargetMissingTravelNode {
                    def_name: entity.def_name.clone(),
                    exit: edge.exit_name,
                    target_def_name: target.def_name.clone(),
                });
            }
        }

        if let Some(relationship) = entity.components.get("Relationship") {
            let Some(relationship) = relationship.as_object() else {
                return Err(SaveLoadError::InvalidRelationship {
                    def_name: entity.def_name.clone(),
                    message: "Relationship must be an object".to_owned(),
                });
            };
            let source_id = relationship
                .get("sourceID")
                .and_then(Value::as_str)
                .ok_or_else(|| SaveLoadError::InvalidRelationship {
                    def_name: entity.def_name.clone(),
                    message: "Relationship.sourceID must be a string".to_owned(),
                })?;
            let target_id = relationship
                .get("targetID")
                .and_then(Value::as_str)
                .ok_or_else(|| SaveLoadError::InvalidRelationship {
                    def_name: entity.def_name.clone(),
                    message: "Relationship.targetID must be a string".to_owned(),
                })?;

            if !by_def_name.contains_key(source_id) {
                return Err(SaveLoadError::UnresolvedRelationshipEndpoint {
                    def_name: entity.def_name.clone(),
                    field: "sourceID".to_owned(),
                    target_def_name: source_id.to_owned(),
                });
            }
            if !by_def_name.contains_key(target_id) {
                return Err(SaveLoadError::UnresolvedRelationshipEndpoint {
                    def_name: entity.def_name.clone(),
                    field: "targetID".to_owned(),
                    target_def_name: target_id.to_owned(),
                });
            }
        }
    }

    Ok(())
}

fn validate_effect_registry(effect_definitions: &IndexMap<String, EffectDefinition>) -> Result<()> {
    for effect_definition in effect_definitions.values() {
        match effect_definition.executor.as_str() {
            "engine" => {
                if !is_supported_engine_effect(&effect_definition.effect_type) {
                    return Err(LoadError::UnknownEngineEffectPrimitive {
                        effect_type: effect_definition.effect_type.clone(),
                    }
                    .into());
                }
            }
            "wasm" => {}
            executor => {
                return Err(LoadError::UnknownEffectExecutor {
                    effect_type: effect_definition.effect_type.clone(),
                    executor: executor.to_owned(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_requirement_registry(
    requirement_definitions: &IndexMap<String, RequirementDefinition>,
) -> Result<()> {
    for requirement_definition in requirement_definitions.values() {
        match requirement_definition.executor.as_str() {
            "engine" => {
                if !is_supported_engine_requirement(&requirement_definition.requirement_type) {
                    return Err(LoadError::UnknownEngineRequirementPrimitive {
                        requirement_type: requirement_definition.requirement_type.clone(),
                    }
                    .into());
                }
            }
            "wasm" => {}
            executor => {
                return Err(LoadError::UnknownRequirementExecutor {
                    requirement_type: requirement_definition.requirement_type.clone(),
                    executor: executor.to_owned(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_action_effects(
    actions: &IndexMap<String, ActionDefinition>,
    effect_definitions: &IndexMap<String, EffectDefinition>,
    event_definitions: &IndexMap<String, EventDefinition>,
) -> Result<()> {
    for action in actions.values() {
        for effect in &action.effects {
            if !effect_definitions.contains_key(&effect.effect_type) {
                return Err(LoadError::UnregisteredEffect {
                    action_id: action.action_id.clone(),
                    effect_type: effect.effect_type.clone(),
                }
                .into());
            }

            if effect.effect_type == "emitEvent" {
                if let Some(event_type) = effect.data.get("eventType").and_then(Value::as_str) {
                    if !event_definitions.contains_key(event_type) {
                        return Err(LoadError::UnregisteredEvent {
                            action_id: action.action_id.clone(),
                            event_type: event_type.to_owned(),
                        }
                        .into());
                    }
                }
            }
        }
    }

    Ok(())
}

fn validate_action_requirements(
    actions: &IndexMap<String, ActionDefinition>,
    requirement_definitions: &IndexMap<String, RequirementDefinition>,
) -> Result<()> {
    for action in actions.values() {
        for requirement in &action.requirements {
            if !requirement_definitions.contains_key(&requirement.requirement_type) {
                return Err(LoadError::UnregisteredRequirement {
                    action_id: action.action_id.clone(),
                    requirement_type: requirement.requirement_type.clone(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_reactions(
    reaction_definitions: &IndexMap<String, ReactionDefinition>,
    event_definitions: &IndexMap<String, EventDefinition>,
    effect_definitions: &IndexMap<String, EffectDefinition>,
) -> Result<()> {
    for reaction in reaction_definitions.values() {
        if reaction_timing(&reaction.timing).is_none() {
            return Err(LoadError::ReactionInvalidTiming {
                reaction_id: reaction.reaction_id.clone(),
                timing: reaction.timing.clone(),
            }
            .into());
        }
        if reaction_observer_scope(&reaction.observer_query.scope).is_none() {
            return Err(LoadError::ReactionInvalidObserverScope {
                reaction_id: reaction.reaction_id.clone(),
                scope: reaction.observer_query.scope.clone(),
            }
            .into());
        }
        for event_type in &reaction.trigger.event_types {
            if !event_definitions.contains_key(event_type) {
                return Err(LoadError::ReactionUnknownEventType {
                    reaction_id: reaction.reaction_id.clone(),
                    event_type: event_type.clone(),
                }
                .into());
            }
        }
        for effect in &reaction.effects {
            let Some(effect_definition) = effect_definitions.get(&effect.effect_type) else {
                return Err(LoadError::ReactionUnregisteredEffect {
                    reaction_id: reaction.reaction_id.clone(),
                    effect_type: effect.effect_type.clone(),
                }
                .into());
            };
            if effect_definition.executor != "engine"
                || !matches!(
                    effect.effect_type.as_str(),
                    "modifyComponentField" | "modifyRelationshipField"
                )
            {
                return Err(LoadError::ReactionUnsupportedEffect {
                    reaction_id: reaction.reaction_id.clone(),
                    effect_type: effect.effect_type.clone(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_knowledge_definitions(
    knowledge_definitions: &IndexMap<String, KnowledgeTopicDefinition>,
    entity_definitions: &IndexMap<String, EntityDefinition>,
    actions: &IndexMap<String, ActionDefinition>,
) -> Result<()> {
    for topic in knowledge_definitions.values() {
        if topic.component.is_empty() || topic.field.is_empty() {
            return Err(LoadError::KnowledgeInvalidRedaction {
                knowledge_id: topic.knowledge_id.clone(),
                message: "component and field must be non-empty".to_owned(),
            }
            .into());
        }
        if let Some(rumor_def_name) = &topic.related_rumor {
            let is_rumor = entity_definitions
                .get(rumor_def_name)
                .is_some_and(|entity| entity.components.contains_key("Rumor"));
            if !is_rumor {
                return Err(LoadError::KnowledgeUnknownRumor {
                    knowledge_id: topic.knowledge_id.clone(),
                    rumor_def_name: rumor_def_name.clone(),
                }
                .into());
            }
        }
        for redaction in &topic.redactions {
            if redaction.entity.is_none() && redaction.action.is_none() {
                return Err(LoadError::KnowledgeInvalidRedaction {
                    knowledge_id: topic.knowledge_id.clone(),
                    message: "redaction must specify entity or action".to_owned(),
                }
                .into());
            }
            if redaction.field.is_some() && redaction.component.is_none() {
                return Err(LoadError::KnowledgeInvalidRedaction {
                    knowledge_id: topic.knowledge_id.clone(),
                    message: "redaction field requires component".to_owned(),
                }
                .into());
            }
            if let Some(entity_def_name) = &redaction.entity {
                if !entity_definitions.contains_key(entity_def_name) {
                    return Err(LoadError::KnowledgeRedactionUnknownEntity {
                        knowledge_id: topic.knowledge_id.clone(),
                        entity_def_name: entity_def_name.clone(),
                    }
                    .into());
                }
            }
            if let Some(action_id) = &redaction.action {
                if !actions.contains_key(action_id) {
                    return Err(LoadError::KnowledgeRedactionUnknownAction {
                        knowledge_id: topic.knowledge_id.clone(),
                        action_id: action_id.clone(),
                    }
                    .into());
                }
            }
        }
    }

    Ok(())
}

fn validate_action_knowledge_gates(
    actions: &IndexMap<String, ActionDefinition>,
    knowledge_definitions: &IndexMap<String, KnowledgeTopicDefinition>,
) -> Result<()> {
    for action in actions.values() {
        let Some(knowledge_id) = &action.knowledge_gate else {
            continue;
        };
        if !knowledge_definitions.contains_key(knowledge_id) {
            return Err(LoadError::UnknownKnowledgeGate {
                action_id: action.action_id.clone(),
                knowledge_id: knowledge_id.clone(),
            }
            .into());
        }
    }

    Ok(())
}

fn is_supported_engine_effect(effect_type: &str) -> bool {
    matches!(
        effect_type,
        "modifyComponentField" | "modifyRelationshipField" | "createOutputRequest" | "emitEvent"
    )
}

fn is_supported_engine_requirement(requirement_type: &str) -> bool {
    matches!(
        requirement_type,
        "actorHasComponent"
            | "actorHasTag"
            | "targetHasComponent"
            | "targetHasTag"
            | "actorFieldAtLeast"
            | "relationshipFieldAtLeast"
    )
}

fn validate_templates(templates: &IndexMap<String, TemplateDefinition>) -> Result<()> {
    for template in templates.values() {
        if template.variants.is_empty() {
            return Err(LoadError::EmptyTemplateVariants {
                template_id: template.template_id.clone(),
            }
            .into());
        }

        let mut variant_ids = IndexMap::<String, ()>::new();
        let mut total_weight = 0_u64;
        for variant in &template.variants {
            if variant_ids.contains_key(&variant.variant_id) {
                return Err(LoadError::DuplicateTemplateVariant {
                    template_id: template.template_id.clone(),
                    variant_id: variant.variant_id.clone(),
                }
                .into());
            }
            variant_ids.insert(variant.variant_id.clone(), ());
            total_weight = total_weight.saturating_add(variant.weight);
        }

        if total_weight == 0 {
            return Err(LoadError::ZeroTemplateWeight {
                template_id: template.template_id.clone(),
            }
            .into());
        }
    }

    Ok(())
}

fn location_parent_id(definition: &EntityDefinition) -> Option<&str> {
    location_parent_id_from_components(&definition.components)
}

fn location_parent_id_from_components(components: &IndexMap<String, Value>) -> Option<&str> {
    components
        .get("Location")
        .and_then(|location| {
            location
                .get("parentID")
                .or_else(|| location.get("parentId"))
        })
        .and_then(Value::as_str)
}

fn travel_scope_level_from_components(
    components: &IndexMap<String, Value>,
) -> std::result::Result<Option<u64>, String> {
    let Some(travel_scope) = components.get("TravelScope") else {
        return Ok(None);
    };
    let level = travel_scope
        .get("level")
        .and_then(Value::as_u64)
        .ok_or_else(|| "TravelScope.level must be a non-negative integer".to_owned())?;
    Ok(Some(level))
}

fn travel_rules_from_configs(
    configs: &IndexMap<String, ConfigDefinition>,
) -> std::result::Result<TravelRules, String> {
    let config = configs
        .get("core.travel_rules")
        .ok_or_else(|| "missing core.travel_rules".to_owned())?;
    let graph = config.data.get("graph");
    let same_node_weekly_actions = graph
        .and_then(|graph| graph.get("sameNodeWeeklyActions"))
        .or_else(|| config.data.get("sameNodeWeeklyActions"))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let default_edge_weekly_actions = graph
        .and_then(|graph| graph.get("defaultEdgeWeeklyActions"))
        .or_else(|| config.data.get("defaultEdgeWeeklyActions"))
        .and_then(Value::as_u64)
        .unwrap_or(1);
    let max_path_edges = graph
        .and_then(|graph| graph.get("maxPathEdges"))
        .or_else(|| config.data.get("maxPathEdges"))
        .and_then(Value::as_u64)
        .unwrap_or(32) as usize;

    if max_path_edges == 0 {
        return Err("core.travel_rules.graph.maxPathEdges must be greater than 0".to_owned());
    }

    let hierarchy_rules = config
        .data
        .get("hierarchyRules")
        .map(parse_hierarchy_travel_rules)
        .transpose()?
        .unwrap_or_default();

    let policies_value = config
        .data
        .get("policies")
        .ok_or_else(|| "core.travel_rules.policies must be an object".to_owned())?;
    let policies_object = policies_value
        .as_object()
        .ok_or_else(|| "core.travel_rules.policies must be an object".to_owned())?;
    let mut policies = IndexMap::new();
    for (policy_name, policy_value) in policies_object {
        let mode_text = policy_value
            .as_str()
            .or_else(|| policy_value.get("mode").and_then(Value::as_str))
            .ok_or_else(|| {
                format!("core.travel_rules.policies.{policy_name}.mode must be a string")
            })?;
        let mode = travel_policy_mode(mode_text).ok_or_else(|| {
            format!("core.travel_rules.policies.{policy_name}.mode `{mode_text}` is not supported")
        })?;
        policies.insert(policy_name.clone(), mode);
    }

    Ok(TravelRules {
        same_node_weekly_actions,
        default_edge_weekly_actions,
        hierarchy_rules,
        max_path_edges,
        policies,
    })
}

fn default_travel_rules() -> TravelRules {
    TravelRules {
        same_node_weekly_actions: 0,
        default_edge_weekly_actions: 1,
        hierarchy_rules: Vec::new(),
        max_path_edges: 32,
        policies: IndexMap::new(),
    }
}

fn parse_hierarchy_travel_rules(
    value: &Value,
) -> std::result::Result<Vec<HierarchyTravelRule>, String> {
    let rules = value
        .as_array()
        .ok_or_else(|| "core.travel_rules.hierarchyRules must be an array".to_owned())?;
    rules
        .iter()
        .enumerate()
        .map(|(index, rule)| {
            let rule_object = rule.as_object().ok_or_else(|| {
                format!("core.travel_rules.hierarchyRules.{index} must be an object")
            })?;
            let same_level = rule_object.get("sameLevel").and_then(Value::as_u64);
            let different_level = rule_object.get("differentLevel").and_then(Value::as_u64);
            let (match_kind, level) = match (same_level, different_level) {
                (Some(level), None) => (HierarchyMatch::SameAncestor, level),
                (None, Some(level)) => (HierarchyMatch::DifferentAncestor, level),
                (None, None) => {
                    let level = rule_object
                        .get("level")
                        .and_then(Value::as_u64)
                        .ok_or_else(|| {
                            format!(
                                "core.travel_rules.hierarchyRules.{index}.level must be a non-negative integer"
                            )
                        })?;
                    let match_text = rule_object
                        .get("match")
                        .and_then(Value::as_str)
                        .ok_or_else(|| {
                            format!("core.travel_rules.hierarchyRules.{index}.match must be a string")
                        })?;
                    let match_kind = match match_text {
                        "sameAncestor" | "same" => HierarchyMatch::SameAncestor,
                        "differentAncestor" | "different" => HierarchyMatch::DifferentAncestor,
                        _ => {
                            return Err(format!(
                                "core.travel_rules.hierarchyRules.{index}.match `{match_text}` is not supported"
                            ));
                        }
                    };
                    (match_kind, level)
                }
                (Some(_), Some(_)) => {
                    return Err(format!(
                        "core.travel_rules.hierarchyRules.{index} cannot define both sameLevel and differentLevel"
                    ));
                }
            };
            let weekly_actions = rule_object
                .get("weeklyActions")
                .and_then(Value::as_u64)
                .ok_or_else(|| {
                    format!(
                        "core.travel_rules.hierarchyRules.{index}.weeklyActions must be a non-negative integer"
                    )
                })?;

            Ok(HierarchyTravelRule {
                match_kind,
                level,
                weekly_actions,
            })
        })
        .collect()
}

fn travel_policy_mode(mode: &str) -> Option<TravelPolicyMode> {
    match mode {
        "allowTravelCost" | "allow_travel_cost" => Some(TravelPolicyMode::AllowTravelCost),
        "localOnly" | "local_only" => Some(TravelPolicyMode::LocalOnly),
        "noTravelRequired" | "no_travel_required" => Some(TravelPolicyMode::NoTravelRequired),
        _ => None,
    }
}

fn connection_edges_from_components(
    components: &IndexMap<String, Value>,
) -> std::result::Result<Vec<TravelEdge>, String> {
    let Some(connections) = components.get("Connections") else {
        return Ok(Vec::new());
    };
    let Some(exits) = connections.get("exits").and_then(Value::as_object) else {
        return Err("Connections.exits must be an object".to_owned());
    };

    let mut edges = Vec::new();
    for (exit_name, exit_value) in exits {
        let edge = if let Some(target_def_name) = exit_value.as_str() {
            TravelEdge {
                exit_name: exit_name.clone(),
                target_def_name: target_def_name.to_owned(),
                weekly_action_cost: None,
            }
        } else if let Some(exit_object) = exit_value.as_object() {
            let target_def_name = exit_object
                .get("target")
                .or_else(|| exit_object.get("targetID"))
                .or_else(|| exit_object.get("targetId"))
                .and_then(Value::as_str)
                .ok_or_else(|| format!("{exit_name}.target must be a string"))?;
            let weekly_action_cost = exit_object
                .get("weeklyActions")
                .map(|cost| {
                    cost.as_u64().ok_or_else(|| {
                        format!("{exit_name}.weeklyActions must be a non-negative integer")
                    })
                })
                .transpose()?;
            TravelEdge {
                exit_name: exit_name.clone(),
                target_def_name: target_def_name.to_owned(),
                weekly_action_cost,
            }
        } else {
            return Err(format!("{exit_name} must be a string or object"));
        };
        edges.push(edge);
    }

    Ok(edges)
}

fn requirement_string(
    requirement: &ActionRequirement,
    field: &str,
) -> std::result::Result<String, LockedReason> {
    requirement
        .data
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| invalid_requirement(&requirement.requirement_type, field))
}

fn requirement_i64(
    requirement: &ActionRequirement,
    field: &str,
) -> std::result::Result<i64, LockedReason> {
    requirement
        .data
        .get(field)
        .and_then(Value::as_i64)
        .ok_or_else(|| invalid_requirement(&requirement.requirement_type, field))
}

fn invalid_requirement(requirement_type: &str, field: &str) -> LockedReason {
    LockedReason {
        code: "invalid_requirement".to_owned(),
        message: format!("Requirement {requirement_type} has invalid or missing field `{field}`."),
    }
}

fn effect_to_command(
    effect_definitions: &IndexMap<String, EffectDefinition>,
    actor_def_name: &str,
    entry: &WeeklyPlanEntry,
    effect: &ActionEffect,
) -> std::result::Result<Command, ResolutionError> {
    let Some(effect_definition) = effect_definitions.get(&effect.effect_type) else {
        return Err(ResolutionError::UnsupportedEffectExecutor {
            slot: entry.slot,
            action_id: entry.action_id.clone(),
            effect_type: effect.effect_type.clone(),
            executor: "unregistered".to_owned(),
        });
    };

    match effect_definition.executor.as_str() {
        "engine" => engine_effect_to_command(actor_def_name, entry, effect),
        executor => Err(ResolutionError::UnsupportedEffectExecutor {
            slot: entry.slot,
            action_id: entry.action_id.clone(),
            effect_type: effect.effect_type.clone(),
            executor: executor.to_owned(),
        }),
    }
}

fn engine_effect_to_command(
    actor_def_name: &str,
    entry: &WeeklyPlanEntry,
    effect: &ActionEffect,
) -> std::result::Result<Command, ResolutionError> {
    match effect.effect_type.as_str() {
        "modifyComponentField" => {
            let entity = effect_string(effect, entry, "entity")?;
            let component = effect_string(effect, entry, "component")?;
            let field = effect_string(effect, entry, "field")?;
            let delta = effect_delta(effect, entry)?;
            let entity_def_name =
                resolve_effect_entity_ref(&entity, actor_def_name, &entry.target_def_name)
                    .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                        slot: entry.slot,
                        action_id: entry.action_id.clone(),
                        entity_ref: entity.clone(),
                    })?;
            Ok(Command::ModifyComponentField {
                slot: entry.slot,
                action_id: entry.action_id.clone(),
                entity_def_name,
                component,
                field,
                delta,
            })
        }
        "modifyRelationshipField" => {
            let source = effect_string(effect, entry, "source")?;
            let target = effect_string(effect, entry, "target")?;
            let field = effect_string(effect, entry, "field")?;
            let delta = effect_delta(effect, entry)?;
            let create_if_missing = effect
                .data
                .get("createIfMissing")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let source_def_name =
                resolve_effect_entity_ref(&source, actor_def_name, &entry.target_def_name)
                    .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                        slot: entry.slot,
                        action_id: entry.action_id.clone(),
                        entity_ref: source.clone(),
                    })?;
            let target_def_name =
                resolve_effect_entity_ref(&target, actor_def_name, &entry.target_def_name)
                    .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                        slot: entry.slot,
                        action_id: entry.action_id.clone(),
                        entity_ref: target.clone(),
                    })?;
            Ok(Command::ModifyRelationshipField {
                slot: entry.slot,
                action_id: entry.action_id.clone(),
                source_def_name,
                target_def_name,
                field,
                delta,
                create_if_missing,
            })
        }
        "createOutputRequest" => {
            let template_id = effect_string(effect, entry, "templateID")?;
            let audience = effect_string(effect, entry, "audience")?;
            let bindings = effect_bindings(effect, actor_def_name, entry)?;

            Ok(Command::CreateOutputRequest {
                slot: entry.slot,
                action_id: entry.action_id.clone(),
                template_id,
                bindings,
                audience,
            })
        }
        "emitEvent" => {
            let event_type = effect_string(effect, entry, "eventType")?;
            let source = effect_string(effect, entry, "source")?;
            let target = effect_string(effect, entry, "target")?;
            let location = effect_string(effect, entry, "location")?;
            let tags = effect_tags(effect, entry)?;
            let payload = effect.data.get("payload").cloned().unwrap_or(Value::Null);
            let source_def_name =
                resolve_effect_entity_ref(&source, actor_def_name, &entry.target_def_name)
                    .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                        slot: entry.slot,
                        action_id: entry.action_id.clone(),
                        entity_ref: source.clone(),
                    })?;
            let target_def_name =
                resolve_effect_entity_ref(&target, actor_def_name, &entry.target_def_name)
                    .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                        slot: entry.slot,
                        action_id: entry.action_id.clone(),
                        entity_ref: target.clone(),
                    })?;
            let location_ref_def_name =
                resolve_effect_entity_ref(&location, actor_def_name, &entry.target_def_name)
                    .ok_or_else(|| ResolutionError::UnknownEffectEntity {
                        slot: entry.slot,
                        action_id: entry.action_id.clone(),
                        entity_ref: location.clone(),
                    })?;

            Ok(Command::EmitEvent {
                slot: entry.slot,
                action_id: entry.action_id.clone(),
                event_type,
                source_def_name,
                target_def_name,
                location_ref_def_name,
                tags,
                payload,
            })
        }
        _ => Err(ResolutionError::UnsupportedEffectExecutor {
            slot: entry.slot,
            action_id: entry.action_id.clone(),
            effect_type: effect.effect_type.clone(),
            executor: "engine".to_owned(),
        }),
    }
}

fn effect_string(
    effect: &ActionEffect,
    entry: &WeeklyPlanEntry,
    field: &str,
) -> std::result::Result<String, ResolutionError> {
    effect
        .data
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| ResolutionError::InvalidEffectData {
            slot: entry.slot,
            action_id: entry.action_id.clone(),
            effect_type: effect.effect_type.clone(),
            field: field.to_owned(),
        })
}

fn effect_delta(
    effect: &ActionEffect,
    entry: &WeeklyPlanEntry,
) -> std::result::Result<i64, ResolutionError> {
    effect
        .data
        .get("delta")
        .and_then(Value::as_i64)
        .ok_or_else(|| ResolutionError::InvalidEffectDelta {
            slot: entry.slot,
            action_id: entry.action_id.clone(),
        })
}

fn effect_bindings(
    effect: &ActionEffect,
    actor_def_name: &str,
    entry: &WeeklyPlanEntry,
) -> std::result::Result<IndexMap<String, String>, ResolutionError> {
    let Some(bindings_object) = effect.data.get("bindings").and_then(Value::as_object) else {
        return Err(ResolutionError::InvalidEffectData {
            slot: entry.slot,
            action_id: entry.action_id.clone(),
            effect_type: effect.effect_type.clone(),
            field: "bindings".to_owned(),
        });
    };

    let mut bindings = IndexMap::new();
    for (binding_name, entity_ref) in bindings_object {
        let Some(entity_ref) = entity_ref.as_str() else {
            return Err(ResolutionError::InvalidEffectData {
                slot: entry.slot,
                action_id: entry.action_id.clone(),
                effect_type: effect.effect_type.clone(),
                field: format!("bindings.{binding_name}"),
            });
        };
        let Some(entity_def_name) =
            resolve_effect_entity_ref(entity_ref, actor_def_name, &entry.target_def_name)
        else {
            return Err(ResolutionError::UnknownEffectEntity {
                slot: entry.slot,
                action_id: entry.action_id.clone(),
                entity_ref: entity_ref.to_owned(),
            });
        };
        bindings.insert(binding_name.clone(), entity_def_name);
    }

    Ok(bindings)
}

fn effect_tags(
    effect: &ActionEffect,
    entry: &WeeklyPlanEntry,
) -> std::result::Result<Vec<String>, ResolutionError> {
    let Some(tags) = effect.data.get("tags") else {
        return Ok(Vec::new());
    };
    let Some(tags) = tags.as_array() else {
        return Err(ResolutionError::InvalidEffectData {
            slot: entry.slot,
            action_id: entry.action_id.clone(),
            effect_type: effect.effect_type.clone(),
            field: "tags".to_owned(),
        });
    };

    tags.iter()
        .enumerate()
        .map(|(index, tag)| {
            tag.as_str()
                .map(str::to_owned)
                .ok_or_else(|| ResolutionError::InvalidEffectData {
                    slot: entry.slot,
                    action_id: entry.action_id.clone(),
                    effect_type: effect.effect_type.clone(),
                    field: format!("tags.{index}"),
                })
        })
        .collect()
}

fn resolve_effect_entity_ref(
    entity_ref: &str,
    actor_def_name: &str,
    target_def_name: &str,
) -> Option<String> {
    match entity_ref {
        "actor" => Some(actor_def_name.to_owned()),
        "target" => Some(target_def_name.to_owned()),
        "" => None,
        literal => Some(literal.to_owned()),
    }
}

fn relationship_def_name(source_def_name: &str, target_def_name: &str) -> String {
    format!(
        "Relationship_{}_{}",
        sanitize_def_fragment(source_def_name),
        sanitize_def_fragment(target_def_name)
    )
}

fn sanitize_def_fragment(value: &str) -> String {
    value
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect()
}

fn tag_values(components: &IndexMap<String, Value>) -> Vec<&str> {
    components
        .get("Tags")
        .and_then(|tags| tags.get("values"))
        .and_then(Value::as_array)
        .map(|tags| tags.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

fn append_unique_tags(target: &mut Vec<String>, tags: &[String]) {
    for tag in tags {
        if !target.iter().any(|existing| existing == tag) {
            target.push(tag.clone());
        }
    }
}

fn weekly_action_cost(action: &ActionDefinition) -> Option<u64> {
    action.cost.get("weeklyActions").and_then(Value::as_u64)
}

fn select_template_variant<'a>(
    template: &'a TemplateDefinition,
    output_request: &OutputRequest,
) -> &'a TemplateVariant {
    let total_weight = template
        .variants
        .iter()
        .map(|variant| variant.weight)
        .sum::<u64>();
    let mut seed = String::new();
    seed.push_str(&output_request.template_id);
    seed.push('|');
    seed.push_str(&output_request.slot.to_string());
    seed.push('|');
    seed.push_str(&output_request.action_id);
    for (binding, entity_def_name) in &output_request.bindings {
        seed.push('|');
        seed.push_str(binding);
        seed.push('=');
        seed.push_str(entity_def_name);
    }

    let mut target = stable_hash(&seed) % total_weight;
    for variant in &template.variants {
        if variant.weight == 0 {
            continue;
        }
        if target < variant.weight {
            return variant;
        }
        target -= variant.weight;
    }

    template
        .variants
        .iter()
        .find(|variant| variant.weight > 0)
        .expect("template validation should require a positive total weight")
}

fn stable_hash(text: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325_u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn render_entity_placeholder(entity: &RuntimeEntity, path: &[&str]) -> Option<String> {
    match path {
        ["name"] => Some(description_field(entity, "name")),
        ["shortName"] => Some(description_field(entity, "shortName")),
        ["definiteName"] => Some(description_field(entity, "definiteName")),
        ["indefiniteName"] => Some(description_field(entity, "indefiniteName")),
        ["pronoun", pronoun_field] | ["pronouns", pronoun_field] => {
            pronoun_value(entity, pronoun_field).map(str::to_owned)
        }
        _ => None,
    }
}

fn description_field(entity: &RuntimeEntity, field: &str) -> String {
    let description = entity.components.get("Description");
    let name = description
        .and_then(|description| description.get("name"))
        .and_then(Value::as_str)
        .unwrap_or(&entity.def_name);

    description
        .and_then(|description| description.get(field))
        .and_then(Value::as_str)
        .unwrap_or(name)
        .to_owned()
}

fn pronoun_value<'a>(entity: &'a RuntimeEntity, field: &str) -> Option<&'a str> {
    let pronouns = entity
        .components
        .get("Description")
        .and_then(|description| description.get("pronouns"))
        .and_then(Value::as_str)
        .unwrap_or("it/it/its/its/itself");
    let parts = pronouns.split('/').collect::<Vec<_>>();
    if parts.len() != 5 {
        return None;
    }

    match field {
        "subject" => Some(parts[0]),
        "object" => Some(parts[1]),
        "possessiveAdjective" => Some(parts[2]),
        "possessivePronoun" => Some(parts[3]),
        "reflexive" => Some(parts[4]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TestRoot {
        path: PathBuf,
    }

    impl TestRoot {
        fn new() -> Result<Self> {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system clock should be after Unix epoch")
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "sim_core_test_{}_{}",
                std::process::id(),
                unique
            ));
            fs::create_dir_all(&path)?;
            Ok(Self { path })
        }

        fn write(&self, relative_path: &str, contents: &str) -> Result<()> {
            let path = self.path.join(relative_path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, contents)?;
            Ok(())
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn loads_bundled_seed_data() -> Result<()> {
        let data_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../game/Core");
        let loaded = load_core(data_root)?;

        assert_eq!(loaded.configs.len(), 2);
        assert_eq!(loaded.components.len(), 17);
        assert_eq!(loaded.effect_definitions.len(), 4);
        assert_eq!(loaded.event_definitions.len(), 13);
        assert_eq!(loaded.requirement_definitions.len(), 6);
        assert_eq!(loaded.templates.len(), 19);
        assert_eq!(loaded.reaction_definitions.len(), 2);
        assert_eq!(loaded.knowledge_definitions.len(), 3);
        assert_eq!(loaded.actions.len(), 19);

        assert!(loaded.configs.contains_key("core.weekly_action_economy"));
        assert!(loaded.configs.contains_key("core.travel_rules"));
        assert!(loaded.components.contains_key("Club"));
        assert!(loaded.components.contains_key("Connections"));
        assert!(loaded.components.contains_key("Description"));
        assert!(loaded.components.contains_key("ExamPressure"));
        assert!(loaded.components.contains_key("Knowledge"));
        assert!(loaded.components.contains_key("Rumor"));
        assert!(loaded.components.contains_key("SocialProfile"));
        assert!(loaded.components.contains_key("StaffProfile"));
        assert!(loaded.components.contains_key("StudentProfile"));
        assert!(loaded.components.contains_key("TravelNode"));
        assert!(loaded.components.contains_key("TravelScope"));
        assert!(
            loaded
                .effect_definitions
                .contains_key("modifyComponentField")
        );
        assert!(
            loaded
                .effect_definitions
                .contains_key("modifyRelationshipField")
        );
        assert!(
            loaded
                .effect_definitions
                .contains_key("createOutputRequest")
        );
        assert!(loaded.effect_definitions.contains_key("emitEvent"));
        assert!(loaded.event_definitions.contains_key("core.event.studied"));
        assert!(
            loaded
                .event_definitions
                .contains_key("core.event.socialized")
        );
        assert!(loaded.event_definitions.contains_key("core.event.rested"));
        assert!(
            loaded
                .event_definitions
                .contains_key("core.event.rumor_shared")
        );
        assert!(
            loaded
                .event_definitions
                .contains_key("core.event.rumor_confronted")
        );
        assert!(
            loaded
                .requirement_definitions
                .contains_key("actorHasComponent")
        );
        assert!(loaded.requirement_definitions.contains_key("actorHasTag"));
        assert!(
            loaded
                .requirement_definitions
                .contains_key("targetHasComponent")
        );
        assert!(loaded.requirement_definitions.contains_key("targetHasTag"));
        assert!(
            loaded
                .requirement_definitions
                .contains_key("actorFieldAtLeast")
        );
        assert!(
            loaded
                .requirement_definitions
                .contains_key("relationshipFieldAtLeast")
        );
        assert!(loaded.templates.contains_key("core.text.study"));
        assert!(loaded.templates.contains_key("core.text.hang_out"));
        assert!(loaded.templates.contains_key("core.text.rest"));
        assert!(loaded.templates.contains_key("core.text.look_for_rumors"));
        assert!(
            loaded
                .templates
                .contains_key("core.text.confront_kenji_argument")
        );
        assert!(
            loaded
                .reaction_definitions
                .contains_key("core.reaction.social_reciprocity")
        );
        assert!(
            loaded
                .reaction_definitions
                .contains_key("core.reaction.academic_respect")
        );
        assert!(
            loaded
                .knowledge_definitions
                .contains_key("core.knowledge.kenji_courtyard_argument")
        );
        assert!(loaded.actions.contains_key("core.social.hang_out"));
        assert!(loaded.actions.contains_key("core.rumor.look_for_rumors"));
        assert!(loaded.actions.contains_key("core.rumor.share_rumor"));
        assert!(
            loaded
                .actions
                .contains_key("core.rumor.confront_kenji_argument")
        );

        let student_count = loaded.world.entities_with_tag("student").len();
        let staff_count = loaded.world.entities_with_tag("staff").len();
        let playable_location_count = loaded.world.entities_with_tag("location").len();
        let club_count = loaded.world.entities_with_component("Club").len();
        let subject_count = loaded.world.entities_with_tag("subject").len();
        let rumor_count = loaded.world.entities_with_component("Rumor").len();
        assert_eq!(student_count, 20);
        assert_eq!(staff_count, 4);
        assert_eq!(playable_location_count, 6);
        assert_eq!(club_count, 4);
        assert_eq!(subject_count, 5);
        assert_eq!(rumor_count, 3);

        for entity_id in loaded.world.entities_with_tag("student") {
            let entity = loaded
                .world
                .entity(*entity_id)
                .expect("student should exist");
            assert!(
                entity
                    .components
                    .get("Knowledge")
                    .is_some_and(|knowledge| knowledge.get("akiLibraryStudyGroup").is_some()
                        && knowledge.get("sportsTryoutPractice").is_some())
            );
        }

        Ok(())
    }

    #[test]
    fn expanded_high_school_content_has_required_components() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        for entity_id in loaded.world.entities_with_tag("student") {
            let entity = loaded
                .world
                .entity(*entity_id)
                .expect("student should exist");
            for component in [
                "Description",
                "Location",
                "StudentState",
                "Academics",
                "SocialProfile",
                "Knowledge",
                "Tags",
            ] {
                assert!(
                    entity.components.contains_key(component),
                    "{} should have {component}",
                    entity.def_name
                );
            }
        }

        for entity_id in loaded.world.entities_with_tag("staff") {
            let entity = loaded.world.entity(*entity_id).expect("staff should exist");
            for component in ["Description", "Location", "StaffProfile", "Tags"] {
                assert!(
                    entity.components.contains_key(component),
                    "{} should have {component}",
                    entity.def_name
                );
            }
        }

        for entity_id in loaded.world.entities_with_component("Club") {
            let entity = loaded.world.entity(*entity_id).expect("club should exist");
            for component in ["Description", "Club", "Location", "Tags"] {
                assert!(
                    entity.components.contains_key(component),
                    "{} should have {component}",
                    entity.def_name
                );
            }
        }

        Ok(())
    }

    #[test]
    fn expanded_action_menus_cover_school_slice_targets() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let kenji_actions = action_names(loaded.available_actions("Actor_Player", "Actor_Kenji")?);
        assert!(kenji_actions.contains(&"Hang Out".to_owned()));
        assert!(kenji_actions.contains(&"Study Together".to_owned()));
        assert!(kenji_actions.contains(&"Help Classmate".to_owned()));

        let teacher_actions = action_names(loaded.available_actions("Actor_Player", "Staff_Ito")?);
        assert!(teacher_actions.contains(&"Talk To Teacher".to_owned()));

        let club_actions =
            action_names(loaded.available_actions("Actor_Player", "Club_Literature")?);
        assert!(club_actions.contains(&"Attend Club".to_owned()));

        let science_actions =
            action_names(loaded.available_actions("Actor_Player", "Subject_Science")?);
        assert!(science_actions.contains(&"Study Science".to_owned()));

        let cafeteria_actions =
            action_names(loaded.available_actions("Actor_Player", "Zone_Cafeteria")?);
        assert!(cafeteria_actions.contains(&"Eat Lunch".to_owned()));

        let sports_actions =
            action_names(loaded.available_actions("Actor_Player", "Zone_SportsField")?);
        assert!(sports_actions.contains(&"Practice Sport".to_owned()));

        let courtyard_actions =
            action_names(loaded.available_actions("Actor_Player", "Zone_Courtyard")?);
        assert!(courtyard_actions.contains(&"Look For Rumors".to_owned()));

        Ok(())
    }

    #[test]
    fn expanded_travel_graph_reaches_all_playable_locations() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let travel_rules = loaded.travel_rules().expect("travel rules should load");

        for location in [
            "Zone_Homeroom1A",
            "Zone_ClassroomWing",
            "Zone_Cafeteria",
            "Zone_Library",
            "Zone_Courtyard",
            "Zone_SportsField",
        ] {
            let path = loaded
                .shortest_travel_path("Zone_Homeroom1A", location, &travel_rules)
                .expect("travel graph should be valid");
            assert!(path.is_some(), "Homeroom should reach {location}");
        }

        Ok(())
    }

    #[test]
    fn rumor_actions_increment_knowledge_and_heat() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor lookup should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "Knowledge",
                "kenjiCourtyardArgument",
            ),
            Some(1)
        );
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Rumor_Kenji_Courtyard_Argument",
                "Rumor",
                "heat",
            ),
            Some(1)
        );
        assert!(
            resolution
                .events
                .iter()
                .any(|event| event.event_type == "core.event.rumor_found")
        );
        assert!(
            resolution
                .rendered_text
                .iter()
                .any(|text| text.template_id == "core.text.look_for_rumors")
        );

        Ok(())
    }

    #[test]
    fn share_rumor_locks_until_actor_knows_the_rumor() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let menu_before = loaded.action_menu("Actor_Player", "Actor_Aki")?;
        let share_before = menu_entry(&menu_before, "core.rumor.share_rumor");
        assert!(!share_before.is_available);
        assert!(!share_before.locked_reasons.is_empty());

        let after_lookup = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor lookup should resolve");
        let menu_after = after_lookup
            .resolved_game
            .action_menu("Actor_Player", "Actor_Aki")?;
        let share_after = menu_entry(&menu_after, "core.rumor.share_rumor");
        assert!(share_after.is_available);

        Ok(())
    }

    #[test]
    fn actor_knows_topic_before_and_after_discovery() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        assert!(
            !loaded.actor_knows_topic("Actor_Player", "core.knowledge.kenji_courtyard_argument")?
        );
        let topics = loaded.known_topics_for_actor("Actor_Player")?;
        assert_eq!(topics.len(), 3);
        assert!(topics.iter().all(|topic| !topic.is_known));

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor lookup should resolve");
        assert!(
            resolution
                .resolved_game
                .actor_knows_topic("Actor_Player", "core.knowledge.kenji_courtyard_argument")?
        );
        assert!(
            !resolution
                .resolved_game
                .actor_knows_topic("Actor_Player", "core.knowledge.aki_library_study_group")?
        );

        Ok(())
    }

    #[test]
    fn known_only_inspection_hides_unknown_rumors_then_reveals_them() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let hidden = loaded
            .inspect_entity_known_to("Rumor_Kenji_Courtyard_Argument", "Actor_Player")
            .expect_err("unknown rumor should be hidden");
        assert!(matches!(
            hidden,
            InspectionError::HiddenEntity {
                entity_def_name,
                observer_def_name,
                knowledge_id,
            } if entity_def_name == "Rumor_Kenji_Courtyard_Argument"
                && observer_def_name == "Actor_Player"
                && knowledge_id == "core.knowledge.kenji_courtyard_argument"
        ));

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor lookup should resolve");
        let inspection = resolution
            .resolved_game
            .inspect_entity_known_to("Rumor_Kenji_Courtyard_Argument", "Actor_Player")?;
        assert_eq!(inspection.kind, "rumor");
        assert!(
            inspection
                .components
                .iter()
                .any(|component| component.component_name == "Rumor")
        );

        Ok(())
    }

    #[test]
    fn known_only_inspection_redacts_knowledge_and_relationship_fields() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let player = loaded.inspect_entity_known_to("Actor_Player", "Actor_Player")?;
        let knowledge = player
            .components
            .iter()
            .find(|component| component.component_name == "Knowledge")
            .expect("player should keep a filtered Knowledge component");
        assert!(
            knowledge
                .data
                .as_object()
                .is_some_and(serde_json::Map::is_empty)
        );

        let kenji = loaded.inspect_entity_known_to("Actor_Kenji", "Actor_Player")?;
        let player_to_kenji = kenji
            .relationships
            .iter()
            .find(|relationship| {
                relationship.relationship.def_name == "Relationship_Actor_Player_Actor_Kenji"
            })
            .expect("Player -> Kenji relationship should be visible");
        assert!(!player_to_kenji.fields.contains_key("gossip"));

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor lookup should resolve");
        let known_kenji = resolution
            .resolved_game
            .inspect_entity_known_to("Actor_Kenji", "Actor_Player")?;
        let known_player_to_kenji = known_kenji
            .relationships
            .iter()
            .find(|relationship| {
                relationship.relationship.def_name == "Relationship_Actor_Player_Actor_Kenji"
            })
            .expect("Player -> Kenji relationship should be visible");
        assert!(known_player_to_kenji.fields.contains_key("gossip"));

        Ok(())
    }

    #[test]
    fn known_only_action_menu_hides_gated_rumor_actions_until_known() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let kenji_before = loaded.action_menu_known_to("Actor_Player", "Actor_Kenji")?;
        assert!(
            !kenji_before
                .entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.share_rumor")
        );
        assert!(
            !kenji_before
                .entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.confront_kenji_argument")
        );
        let rumor_before =
            loaded.action_menu_known_to("Actor_Player", "Rumor_Kenji_Courtyard_Argument")?;
        assert!(
            !rumor_before
                .entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.ignore_kenji_argument")
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor lookup should resolve");
        let kenji_after = resolution
            .resolved_game
            .action_menu_known_to("Actor_Player", "Actor_Kenji")?;
        assert!(menu_entry(&kenji_after, "core.rumor.share_rumor").is_available);
        assert!(menu_entry(&kenji_after, "core.rumor.confront_kenji_argument").is_available);
        let rumor_after = resolution
            .resolved_game
            .action_menu_known_to("Actor_Player", "Rumor_Kenji_Courtyard_Argument")?;
        assert!(menu_entry(&rumor_after, "core.rumor.ignore_kenji_argument").is_available);

        Ok(())
    }

    #[test]
    fn omniscient_apis_still_show_debug_data() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let rumor = loaded.inspect_entity("Rumor_Kenji_Courtyard_Argument", None)?;
        assert_eq!(rumor.kind, "rumor");
        assert!(
            rumor
                .components
                .iter()
                .any(|component| component.component_name == "Rumor")
        );

        let menu = loaded.action_menu("Actor_Player", "Actor_Kenji")?;
        assert!(
            menu.entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.share_rumor")
        );
        assert!(
            menu.entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.confront_kenji_argument")
        );

        Ok(())
    }

    #[test]
    fn save_load_preserves_discovered_knowledge_for_filtered_inspection() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor lookup should resolve");
        let reloaded = LoadedGame::from_save_data(
            load_bundled_seed_data()?,
            resolution.resolved_game.to_save_data(),
        )?;

        assert!(
            reloaded
                .actor_knows_topic("Actor_Player", "core.knowledge.kenji_courtyard_argument")?
        );
        assert!(
            reloaded
                .inspect_entity_known_to("Rumor_Kenji_Courtyard_Argument", "Actor_Player")
                .is_ok()
        );

        Ok(())
    }

    #[test]
    fn load_summary_view_includes_current_registries() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let summary = loaded.load_summary_view();

        assert_eq!(summary.configs.len(), loaded.configs.len());
        assert_eq!(summary.components.len(), loaded.components.len());
        assert_eq!(summary.effects.len(), loaded.effect_definitions.len());
        assert_eq!(summary.events.len(), loaded.event_definitions.len());
        assert_eq!(
            summary.requirements.len(),
            loaded.requirement_definitions.len()
        );
        assert_eq!(summary.templates.len(), loaded.templates.len());
        assert_eq!(summary.reactions.len(), loaded.reaction_definitions.len());
        assert_eq!(summary.knowledge.len(), loaded.knowledge_definitions.len());
        assert_eq!(summary.entity_count, loaded.world.entities.len());
        assert_eq!(summary.action_count, loaded.actions.len());
        assert!(
            summary
                .components
                .iter()
                .any(|component| component.id == "Description")
        );
        assert!(
            summary
                .actions
                .iter()
                .any(|action| action.id == "core.self.rest")
        );
        assert!(
            summary
                .knowledge
                .iter()
                .any(|knowledge| knowledge.id == "core.knowledge.kenji_courtyard_argument")
        );
        Ok(())
    }

    #[test]
    fn api_views_serialize_cleanly() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let picks = vec![pick("core.rumor.look_for_rumors", "Zone_Courtyard")];

        serde_json::to_value(loaded.api_game_summary())?;
        serde_json::to_value(loaded.api_entity_panel(EntityPanelRequest {
            entity_def_name: "Actor_Kenji".to_owned(),
            actor_context: Some("Actor_Player".to_owned()),
            known_only: true,
        })?)?;
        serde_json::to_value(loaded.api_entity_directory(EntityDirectoryRequest {
            actor_context: Some("Actor_Player".to_owned()),
            known_only: true,
            tags: vec!["student".to_owned()],
            kinds: vec!["student".to_owned()],
        })?)?;
        serde_json::to_value(loaded.api_action_menu(ActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            known_only: true,
            available_only: false,
        })?)?;
        serde_json::to_value(loaded.api_plan_action_menu(PlanActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            prior_picks: picks.clone(),
            known_only: true,
            available_only: false,
        })?)?;
        serde_json::to_value(loaded.api_knowledge(KnowledgeRequest {
            actor_def_name: "Actor_Player".to_owned(),
        })?)?;
        serde_json::to_value(loaded.api_plan_preview(PlanPreviewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks: picks.clone(),
        }))?;
        serde_json::to_value(loaded.api_npc_plans(NpcPlanRequest {
            actor_def_name: Some("Actor_Aki".to_owned()),
            show_candidates: true,
        })?)?;
        serde_json::to_value(loaded.api_resolve_plan(ResolvePlanRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks: picks.clone(),
        })?)?;
        serde_json::to_value(loaded.api_resolve_week(ResolveWeekRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks,
        })?)?;
        serde_json::to_value(loaded.save_summary_view(Some("saves/week1.json".to_owned())))?;

        Ok(())
    }

    #[test]
    fn api_game_summary_includes_clock_registries_counts_and_playable_actors() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let summary = loaded.api_game_summary();

        assert_eq!(summary.clock, SaveClock { tick: 0, week: 0 });
        assert_eq!(summary.entity_count, loaded.world.entities.len());
        assert_eq!(summary.action_count, loaded.actions.len());
        assert_eq!(summary.knowledge.len(), loaded.knowledge_definitions.len());
        assert_eq!(summary.effects.len(), loaded.effect_definitions.len());
        assert!(
            summary
                .playable_actors
                .iter()
                .any(|actor| actor.def_name == "Actor_Player")
        );
        Ok(())
    }

    #[test]
    fn save_summary_view_reports_runtime_metadata_without_entities() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let summary = loaded.save_summary_view(Some("saves/week1.json".to_owned()));
        let json = serde_json::to_value(&summary)?;

        assert_eq!(summary.path.as_deref(), Some("saves/week1.json"));
        assert_eq!(summary.save_version, CURRENT_SAVE_VERSION);
        assert_eq!(summary.clock, SaveClock { tick: 0, week: 0 });
        assert_eq!(summary.entity_count, loaded.world.entities.len());
        assert_eq!(summary.active_mods.len(), 1);
        assert!(json.get("entities").is_none());
        assert!(json.get("entityCount").is_some());
        Ok(())
    }

    #[test]
    fn api_entity_directory_filters_by_tags_and_kinds() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let students = loaded.api_entity_directory(EntityDirectoryRequest {
            actor_context: Some("Actor_Player".to_owned()),
            known_only: true,
            tags: vec!["student".to_owned()],
            kinds: vec!["student".to_owned(), "player".to_owned()],
        })?;
        assert!(
            students
                .entries
                .iter()
                .any(|entry| entry.entity.def_name == "Actor_Player")
        );
        assert!(
            students
                .entries
                .iter()
                .any(|entry| entry.entity.def_name == "Actor_Aki")
        );
        assert!(
            students
                .entries
                .iter()
                .all(|entry| entry.tags.iter().any(|tag| tag == "student"))
        );

        let places = loaded.api_entity_directory(EntityDirectoryRequest {
            actor_context: Some("Actor_Player".to_owned()),
            known_only: true,
            tags: vec!["location".to_owned()],
            kinds: vec!["location".to_owned()],
        })?;
        assert!(
            places
                .entries
                .iter()
                .any(|entry| entry.entity.def_name == "Zone_Courtyard")
        );
        assert!(
            places
                .entries
                .iter()
                .all(|entry| entry.entity.kind == "location")
        );
        assert!(
            places
                .entries
                .iter()
                .find(|entry| entry.entity.def_name == "Zone_Courtyard")
                .and_then(|entry| entry.parent_location.as_ref())
                .is_some_and(|parent| parent.def_name == "School_NorthbridgeHigh")
        );
        Ok(())
    }

    #[test]
    fn api_entity_directory_known_only_omits_hidden_rumors() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let omniscient = loaded.api_entity_directory(EntityDirectoryRequest {
            actor_context: None,
            known_only: false,
            tags: vec!["rumor".to_owned()],
            kinds: vec!["rumor".to_owned()],
        })?;
        assert!(
            omniscient
                .entries
                .iter()
                .any(|entry| entry.entity.def_name == "Rumor_Kenji_Courtyard_Argument")
        );

        let hidden = loaded.api_entity_directory(EntityDirectoryRequest {
            actor_context: Some("Actor_Player".to_owned()),
            known_only: true,
            tags: vec!["rumor".to_owned()],
            kinds: vec!["rumor".to_owned()],
        })?;
        assert!(
            hidden
                .entries
                .iter()
                .all(|entry| entry.entity.def_name != "Rumor_Kenji_Courtyard_Argument")
        );

        let resolved = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor discovery should resolve")
            .resolved_game;
        let known = resolved.api_entity_directory(EntityDirectoryRequest {
            actor_context: Some("Actor_Player".to_owned()),
            known_only: true,
            tags: vec!["rumor".to_owned()],
            kinds: vec!["rumor".to_owned()],
        })?;
        assert!(
            known
                .entries
                .iter()
                .any(|entry| entry.entity.def_name == "Rumor_Kenji_Courtyard_Argument")
        );
        Ok(())
    }

    #[test]
    fn api_entity_directory_errors_for_missing_or_unknown_known_only_actor() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let missing_actor = loaded
            .api_entity_directory(EntityDirectoryRequest {
                actor_context: None,
                known_only: true,
                tags: Vec::new(),
                kinds: Vec::new(),
            })
            .expect_err("known-only directory should require actor context");
        assert_eq!(missing_actor.code, "missing_actor_context");

        let unknown_actor = loaded
            .api_entity_directory(EntityDirectoryRequest {
                actor_context: Some("Actor_Missing".to_owned()),
                known_only: true,
                tags: Vec::new(),
                kinds: Vec::new(),
            })
            .expect_err("unknown actor context should fail");
        assert_eq!(unknown_actor.code, "unknown_actor");
        Ok(())
    }

    #[test]
    fn api_entity_panel_supports_omniscient_and_known_only_modes() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let omniscient = loaded.api_entity_panel(EntityPanelRequest {
            entity_def_name: "Rumor_Kenji_Courtyard_Argument".to_owned(),
            actor_context: None,
            known_only: false,
        })?;
        assert_eq!(omniscient.entity.kind, "rumor");
        assert!(!omniscient.known_only);

        let hidden = loaded
            .api_entity_panel(EntityPanelRequest {
                entity_def_name: "Rumor_Kenji_Courtyard_Argument".to_owned(),
                actor_context: Some("Actor_Player".to_owned()),
                known_only: true,
            })
            .expect_err("unknown rumor should be hidden from known-only panel");
        assert_eq!(hidden.code, "hidden_entity");

        let resolved = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor discovery should resolve")
            .resolved_game;
        let known = resolved.api_entity_panel(EntityPanelRequest {
            entity_def_name: "Rumor_Kenji_Courtyard_Argument".to_owned(),
            actor_context: Some("Actor_Player".to_owned()),
            known_only: true,
        })?;
        assert!(known.known_only);
        assert_eq!(
            known
                .perspective
                .as_ref()
                .map(|actor| actor.def_name.as_str()),
            Some("Actor_Player")
        );
        Ok(())
    }

    #[test]
    fn api_action_menu_panel_preserves_available_and_locked_entries() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let menu = loaded.api_action_menu(ActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            known_only: true,
            available_only: false,
        })?;

        assert_eq!(menu.actor.def_name, "Actor_Player");
        assert_eq!(menu.target.def_name, "Actor_Kenji");
        assert!(menu.available_count > 0);
        assert!(menu.locked_count > 0);
        assert!(
            menu.entries
                .iter()
                .any(|entry| entry.action_id == "core.social.hang_out" && entry.is_available)
        );
        assert!(
            !menu
                .entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.confront_kenji_argument")
        );

        let available_only = loaded.api_action_menu(ActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            known_only: false,
            available_only: true,
        })?;
        assert!(
            available_only
                .entries
                .iter()
                .all(|entry| entry.is_available)
        );
        assert_eq!(available_only.locked_count, 0);
        Ok(())
    }

    #[test]
    fn api_plan_action_menu_matches_normal_menu_without_prior_picks() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let normal = loaded.api_action_menu(ActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            known_only: true,
            available_only: false,
        })?;
        let draft = loaded.api_plan_action_menu(PlanActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            prior_picks: Vec::new(),
            known_only: true,
            available_only: false,
        })?;

        let normal_entries = normal
            .entries
            .iter()
            .map(|entry| (&entry.action_id, entry.is_available))
            .collect::<Vec<_>>();
        let draft_entries = draft
            .entries
            .iter()
            .map(|entry| (&entry.action_id, entry.is_available))
            .collect::<Vec<_>>();

        assert_eq!(draft.actor.def_name, normal.actor.def_name);
        assert_eq!(draft.target.def_name, normal.target.def_name);
        assert_eq!(draft_entries, normal_entries);
        Ok(())
    }

    #[test]
    fn api_plan_action_menu_uses_prior_picks_to_unlock_later_rumor_actions() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let before = loaded.api_plan_action_menu(PlanActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            prior_picks: Vec::new(),
            known_only: true,
            available_only: false,
        })?;
        assert!(
            !before
                .entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.confront_kenji_argument")
        );

        let after = loaded.api_plan_action_menu(PlanActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            prior_picks: vec![pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            known_only: true,
            available_only: false,
        })?;

        assert!(after.entries.iter().any(|entry| {
            entry.action_id == "core.rumor.confront_kenji_argument" && entry.is_available
        }));
        Ok(())
    }

    #[test]
    fn api_plan_action_menu_keeps_gated_rumor_actions_hidden_before_enabling_pick() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let menu = loaded.api_plan_action_menu(PlanActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            prior_picks: Vec::new(),
            known_only: true,
            available_only: false,
        })?;

        assert!(
            !menu
                .entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.share_rumor")
        );
        assert!(
            !menu
                .entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.confront_kenji_argument")
        );
        Ok(())
    }

    #[test]
    fn api_plan_action_menu_ignores_invalid_prior_picks() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let menu = loaded.api_plan_action_menu(PlanActionMenuRequest {
            actor_def_name: "Actor_Player".to_owned(),
            target_def_name: "Actor_Kenji".to_owned(),
            prior_picks: vec![
                pick("core.rumor.look_for_rumors", "Actor_Kenji"),
                pick("core.action.missing", "Zone_Courtyard"),
                pick("core.social.hang_out", "Subject_Math"),
            ],
            known_only: true,
            available_only: false,
        })?;

        assert!(
            menu.entries
                .iter()
                .any(|entry| entry.action_id == "core.social.hang_out" && entry.is_available)
        );
        assert!(
            !menu
                .entries
                .iter()
                .any(|entry| entry.action_id == "core.rumor.confront_kenji_argument")
        );
        Ok(())
    }

    #[test]
    fn api_plan_preview_matches_weekly_plan_validation() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let picks = vec![
            pick("core.rumor.look_for_rumors", "Zone_Courtyard"),
            pick("core.rumor.confront_kenji_argument", "Actor_Kenji"),
        ];
        let plan = loaded.build_weekly_plan("Actor_Player", &picks);
        let preview = loaded.api_plan_preview(PlanPreviewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks,
        });

        assert_eq!(preview.budget, plan.budget);
        assert_eq!(preview.used, plan.used);
        assert_eq!(preview.remaining, plan.remaining);
        assert_eq!(preview.is_valid, plan.is_valid);
        assert_eq!(preview.entries.len(), plan.entries.len());
        assert_eq!(preview.errors.len(), plan.errors.len());
        Ok(())
    }

    #[test]
    fn api_npc_plan_report_supports_one_actor_and_all_npcs() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let one = loaded.api_npc_plans(NpcPlanRequest {
            actor_def_name: Some("Actor_Aki".to_owned()),
            show_candidates: true,
        })?;
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].actor.def_name, "Actor_Aki");
        assert!(one[0].plan.is_valid);
        assert!(one[0].considered_candidate_count.is_some());

        let all = loaded.api_npc_plans(NpcPlanRequest {
            actor_def_name: None,
            show_candidates: false,
        })?;
        assert_eq!(all.len(), 19);
        assert!(
            all.iter()
                .all(|plan| plan.plan.is_valid && plan.considered_candidate_count.is_none())
        );
        Ok(())
    }

    #[test]
    fn api_week_resolution_report_omits_resolved_game_and_world_indexes() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let report = loaded.api_resolve_week(ResolveWeekRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks: vec![
                pick("core.rumor.look_for_rumors", "Zone_Courtyard"),
                pick("core.rumor.confront_kenji_argument", "Actor_Kenji"),
            ],
        })?;
        let json_text = serde_json::to_string(&report)?;

        assert_eq!(report.final_clock, SaveClock { tick: 1, week: 1 });
        assert!(!report.rounds.is_empty());
        assert!(!report.event_log.events.is_empty());
        assert!(!report.rendered_text_log.rendered_text.is_empty());
        assert!(!report.changes.is_empty());
        assert!(json_text.contains("\"schedule\""));
        assert!(!json_text.contains("resolvedGame"));
        assert!(!json_text.contains("defNameIndex"));
        assert!(!json_text.contains("componentIndex"));
        assert!(!json_text.contains("locationChildrenIndex"));
        Ok(())
    }

    #[test]
    fn api_week_resolution_can_return_compact_report_and_resolved_game() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let (report, resolved_game) =
            loaded.api_resolve_week_with_resolved_game(ResolveWeekRequest {
                actor_def_name: "Actor_Player".to_owned(),
                picks: vec![
                    pick("core.rumor.look_for_rumors", "Zone_Courtyard"),
                    pick("core.rumor.confront_kenji_argument", "Actor_Kenji"),
                ],
            })?;

        assert_eq!(loaded.clock, SaveClock { tick: 0, week: 0 });
        assert_eq!(report.final_clock, SaveClock { tick: 1, week: 1 });
        assert_eq!(resolved_game.clock, SaveClock { tick: 1, week: 1 });
        assert!(!report.rounds.is_empty());
        assert!(!resolved_game.world.entities.is_empty());
        Ok(())
    }

    #[test]
    fn api_error_codes_are_stable_for_common_failures() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let unknown_actor = loaded
            .api_action_menu(ActionMenuRequest {
                actor_def_name: "Actor_Missing".to_owned(),
                target_def_name: "Actor_Aki".to_owned(),
                known_only: false,
                available_only: false,
            })
            .expect_err("unknown actor should fail");
        assert_eq!(unknown_actor.code, "unknown_actor");

        let unknown_target = loaded
            .api_action_menu(ActionMenuRequest {
                actor_def_name: "Actor_Player".to_owned(),
                target_def_name: "Actor_Missing".to_owned(),
                known_only: false,
                available_only: false,
            })
            .expect_err("unknown target should fail");
        assert_eq!(unknown_target.code, "unknown_target");

        let hidden_entity = loaded
            .api_entity_panel(EntityPanelRequest {
                entity_def_name: "Rumor_Kenji_Courtyard_Argument".to_owned(),
                actor_context: Some("Actor_Player".to_owned()),
                known_only: true,
            })
            .expect_err("hidden entity should fail");
        assert_eq!(hidden_entity.code, "hidden_entity");

        let invalid_player_plan = loaded
            .api_resolve_week(ResolveWeekRequest {
                actor_def_name: "Actor_Player".to_owned(),
                picks: vec![pick("core.social.hang_out", "Subject_Math")],
            })
            .expect_err("invalid player plan should fail");
        assert_eq!(invalid_player_plan.code, "invalid_player_plan");

        let npc_error = loaded
            .api_npc_plans(NpcPlanRequest {
                actor_def_name: Some("Actor_Player".to_owned()),
                show_candidates: false,
            })
            .expect_err("player should not be accepted as NPC");
        assert_eq!(npc_error.code, "non_npc_actor");
        Ok(())
    }

    #[test]
    fn inspect_actor_returns_identity_location_components_and_relationships() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let inspection = loaded.inspect_entity("Actor_Aki", None)?;

        assert_eq!(inspection.def_name, "Actor_Aki");
        assert_eq!(inspection.display_name, "Aki");
        assert_eq!(inspection.kind, "student");
        assert!(inspection.tags.contains(&"student".to_owned()));
        assert_eq!(
            inspection
                .parent_location
                .as_ref()
                .map(|parent| parent.def_name.as_str()),
            Some("Zone_Homeroom1A")
        );
        assert!(
            inspection
                .components
                .iter()
                .any(|component| component.component_name == "Academics")
        );
        let player_to_aki = inspection
            .relationships
            .iter()
            .find(|relationship| {
                relationship.direction == "incoming"
                    && relationship.source.def_name == "Actor_Player"
                    && relationship.target.def_name == "Actor_Aki"
            })
            .expect("Player -> Aki relationship should be inspectable");
        assert_eq!(
            player_to_aki
                .fields
                .get("familiarity")
                .and_then(Value::as_i64),
            Some(10)
        );
        Ok(())
    }

    #[test]
    fn inspect_location_returns_travel_components_and_children() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let library = loaded.inspect_entity("Zone_Library", None)?;

        assert_eq!(library.kind, "location");
        assert_eq!(
            library
                .parent_location
                .as_ref()
                .map(|parent| parent.def_name.as_str()),
            Some("School_NorthbridgeHigh")
        );
        assert!(
            library
                .components
                .iter()
                .any(|component| component.component_name == "TravelNode")
        );
        assert!(
            library
                .components
                .iter()
                .any(|component| component.component_name == "Connections")
        );

        let school = loaded.inspect_entity("School_NorthbridgeHigh", None)?;
        let child_def_names = school
            .children
            .iter()
            .map(|child| child.def_name.as_str())
            .collect::<Vec<_>>();
        assert!(child_def_names.contains(&"Zone_Homeroom1A"));
        assert!(child_def_names.contains(&"Zone_Library"));
        Ok(())
    }

    #[test]
    fn inspect_with_actor_context_includes_action_menu() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let inspection = loaded.inspect_entity("Actor_Aki", Some("Actor_Player"))?;
        let menu = inspection
            .action_menu
            .expect("actor context should add an action menu");

        assert_eq!(menu.actor.def_name, "Actor_Player");
        assert_eq!(menu.target.def_name, "Actor_Aki");
        assert!(menu.available_count > 0);
        assert!(
            menu.entries
                .iter()
                .any(|entry| entry.action_id == "core.social.hang_out" && entry.is_available)
        );
        Ok(())
    }

    #[test]
    fn inspect_unknown_entity_and_actor_context_return_clear_errors() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let entity_error = loaded
            .inspect_entity("Actor_Missing", None)
            .expect_err("missing inspected entity should fail");
        assert!(matches!(
            entity_error,
            InspectionError::UnknownEntity { def_name } if def_name == "Actor_Missing"
        ));

        let actor_error = loaded
            .inspect_entity("Actor_Aki", Some("Actor_Missing"))
            .expect_err("missing actor context should fail");
        assert!(matches!(
            actor_error,
            InspectionError::UnknownActorContext { def_name } if def_name == "Actor_Missing"
        ));
        Ok(())
    }

    #[test]
    fn inspect_relationship_direction_is_correct_for_player_and_aki() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let player = loaded.inspect_entity("Actor_Player", None)?;
        let aki = loaded.inspect_entity("Actor_Aki", None)?;

        assert_eq!(player.relationships[0].direction, "outgoing");
        assert_eq!(player.relationships[0].target.def_name, "Actor_Aki");
        assert_eq!(aki.relationships[0].direction, "incoming");
        assert_eq!(aki.relationships[0].source.def_name, "Actor_Player");
        Ok(())
    }

    #[test]
    fn inspection_views_serialize_cleanly() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let summary = loaded.load_summary_view();
        let inspection = loaded.inspect_entity("Actor_Aki", Some("Actor_Player"))?;

        let summary_json = serde_json::to_value(summary)?;
        let inspection_json = serde_json::to_value(inspection)?;

        assert_eq!(summary_json["entityCount"], loaded.world.entities.len());
        assert_eq!(inspection_json["defName"], "Actor_Aki");
        assert!(inspection_json["actionMenu"].is_object());
        Ok(())
    }

    #[test]
    fn save_data_omits_indexes_and_includes_metadata() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let save = loaded.to_save_data();
        let json = serde_json::to_value(&save)?;

        assert_eq!(save.save_version, CURRENT_SAVE_VERSION);
        assert_eq!(save.clock, SaveClock { tick: 0, week: 0 });
        assert_eq!(save.active_mods[0].mod_id, "core");
        assert_eq!(save.entities.len(), loaded.world.entities.len());
        assert!(json.get("world").is_none());
        assert!(json.get("defNameIndex").is_none());
        assert!(json["entities"][0].get("defName").is_some());
        assert!(json["entities"][0].get("def_name").is_none());
        Ok(())
    }

    #[test]
    fn resolving_full_week_advances_save_clock() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let single_resolution = loaded
            .resolve_weekly_plan("Actor_Player", &[pick("core.self.rest", "Actor_Player")])
            .expect("single actor resolution should succeed");
        assert_eq!(single_resolution.resolved_game.clock, SaveClock::default());

        let week_resolution = loaded.resolve_week(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.self.rest", "Actor_Player"),
            ],
        )?;
        assert_eq!(
            week_resolution.resolved_game.clock,
            SaveClock { tick: 1, week: 1 }
        );
        assert_eq!(loaded.clock, SaveClock::default());
        Ok(())
    }

    #[test]
    fn loading_save_rebuilds_indexes_and_preserves_resolved_state() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.self.rest", "Actor_Player"),
            ],
        )?;
        let save = resolution.resolved_game.to_save_data();
        let reloaded = LoadedGame::from_save_data(load_bundled_seed_data()?, save)?;

        assert_eq!(reloaded.clock, SaveClock { tick: 1, week: 1 });
        assert!(reloaded.world.entity_id_for_def("Actor_Player").is_some());
        assert!(reloaded.world.entities_with_component("Relationship").len() > 1);
        assert!(
            reloaded
                .world
                .entities_with_tag("student")
                .contains(&reloaded.world.entity_id_for_def("Actor_Aki").unwrap())
        );
        assert!(
            reloaded
                .world
                .children_of("Zone_Homeroom1A")
                .contains(&reloaded.world.entity_id_for_def("Actor_Player").unwrap())
        );
        assert!(int_field(&reloaded, "Actor_Player", "Academics", "math").unwrap() > 50);
        assert!(
            relationship_field(&reloaded, "Actor_Aki", "Actor_Player", "familiarity")
                .is_some_and(|familiarity| familiarity > 0)
        );
        Ok(())
    }

    #[test]
    fn loaded_save_can_be_inspected() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution =
            loaded.resolve_week("Actor_Player", &[pick("core.social.hang_out", "Actor_Aki")])?;
        let reloaded = LoadedGame::from_save_data(
            load_bundled_seed_data()?,
            resolution.resolved_game.to_save_data(),
        )?;
        let inspection = reloaded.inspect_entity("Actor_Aki", Some("Actor_Player"))?;

        assert_eq!(inspection.def_name, "Actor_Aki");
        assert!(inspection.action_menu.is_some());
        assert!(
            inspection
                .relationships
                .iter()
                .any(|relationship| relationship.source.def_name == "Actor_Aki"
                    && relationship.target.def_name == "Actor_Player")
        );
        Ok(())
    }

    #[test]
    fn save_game_to_path_and_load_game_from_path_round_trip() -> Result<()> {
        let root = TestRoot::new()?;
        let loaded = load_bundled_seed_data()?;
        let resolution =
            loaded.resolve_week("Actor_Player", &[pick("core.social.hang_out", "Actor_Aki")])?;
        let save_path = root.path.join("saves/week1.json");

        save_game_to_path(&resolution.resolved_game, &save_path)?;
        let reloaded = load_game_from_path(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../game/Core"),
            &save_path,
        )?;

        assert_eq!(reloaded.clock, SaveClock { tick: 1, week: 1 });
        assert!(
            reloaded
                .world
                .entity_for_def("Relationship_Actor_Aki_Actor_Player")
                .is_some()
        );
        Ok(())
    }

    #[test]
    fn rejects_unsupported_save_version() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let mut save = loaded.to_save_data();
        save.save_version = CURRENT_SAVE_VERSION + 1;

        let error = LoadedGame::from_save_data(load_bundled_seed_data()?, save)
            .expect_err("future save version should fail");
        assert!(matches!(
            error,
            SaveLoadError::UnsupportedSaveVersion { save_version, .. }
                if save_version == CURRENT_SAVE_VERSION + 1
        ));
        Ok(())
    }

    #[test]
    fn rejects_duplicate_saved_entity_id_or_def_name() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let mut duplicate_id = loaded.to_save_data();
        duplicate_id.entities[1].id = duplicate_id.entities[0].id;
        let error = LoadedGame::from_save_data(load_bundled_seed_data()?, duplicate_id)
            .expect_err("duplicate entity id should fail");
        assert!(matches!(error, SaveLoadError::MalformedSave { .. }));

        let mut duplicate_def_name = loaded.to_save_data();
        duplicate_def_name.entities[1].def_name = duplicate_def_name.entities[0].def_name.clone();
        let error = LoadedGame::from_save_data(load_bundled_seed_data()?, duplicate_def_name)
            .expect_err("duplicate entity defName should fail");
        assert!(matches!(
            error,
            SaveLoadError::DuplicateEntityDefName { .. }
        ));
        Ok(())
    }

    #[test]
    fn rejects_saved_unresolved_location_parent() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let mut save = loaded.to_save_data();
        save.entities
            .iter_mut()
            .find(|entity| entity.def_name == "Actor_Aki")
            .unwrap()
            .components
            .get_mut("Location")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("parentID".to_owned(), serde_json::json!("Zone_Missing"));

        let error = LoadedGame::from_save_data(load_bundled_seed_data()?, save)
            .expect_err("unresolved saved parent should fail");
        assert!(matches!(
            error,
            SaveLoadError::UnresolvedParent { parent_id, .. } if parent_id == "Zone_Missing"
        ));
        Ok(())
    }

    #[test]
    fn rejects_saved_unresolved_or_invalid_connection_target() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let mut missing_target = loaded.to_save_data();
        set_saved_connection_target(&mut missing_target, "Zone_Missing");
        let error = LoadedGame::from_save_data(load_bundled_seed_data()?, missing_target)
            .expect_err("unresolved saved connection should fail");
        assert!(matches!(
            error,
            SaveLoadError::UnresolvedConnectionTarget { target_def_name, .. }
                if target_def_name == "Zone_Missing"
        ));

        let mut target_without_travel_node = loaded.to_save_data();
        set_saved_connection_target(&mut target_without_travel_node, "Actor_Aki");
        let error =
            LoadedGame::from_save_data(load_bundled_seed_data()?, target_without_travel_node)
                .expect_err("connection target without TravelNode should fail");
        assert!(matches!(
            error,
            SaveLoadError::ConnectionTargetMissingTravelNode { target_def_name, .. }
                if target_def_name == "Actor_Aki"
        ));
        Ok(())
    }

    #[test]
    fn rejects_saved_unresolved_relationship_endpoint() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let mut save = loaded.to_save_data();
        save.entities
            .iter_mut()
            .find(|entity| entity.def_name == "Relationship_Actor_Player_Actor_Aki")
            .unwrap()
            .components
            .get_mut("Relationship")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("sourceID".to_owned(), serde_json::json!("Actor_Missing"));

        let error = LoadedGame::from_save_data(load_bundled_seed_data()?, save)
            .expect_err("unresolved relationship endpoint should fail");
        assert!(matches!(
            error,
            SaveLoadError::UnresolvedRelationshipEndpoint { field, target_def_name, .. }
                if field == "sourceID" && target_def_name == "Actor_Missing"
        ));
        Ok(())
    }

    #[test]
    fn loads_registered_effect_definitions() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let component_effect = loaded
            .effect_definitions
            .get("modifyComponentField")
            .expect("component effect should be registered");
        let relationship_effect = loaded
            .effect_definitions
            .get("modifyRelationshipField")
            .expect("relationship effect should be registered");
        let output_effect = loaded
            .effect_definitions
            .get("createOutputRequest")
            .expect("output effect should be registered");
        let event_effect = loaded
            .effect_definitions
            .get("emitEvent")
            .expect("event effect should be registered");

        assert_eq!(component_effect.executor, "engine");
        assert_eq!(component_effect.display_name, "Modify Component Field");
        assert_eq!(relationship_effect.executor, "engine");
        assert_eq!(
            relationship_effect.display_name,
            "Modify Relationship Field"
        );
        assert_eq!(output_effect.executor, "engine");
        assert_eq!(output_effect.display_name, "Create Output Request");
        assert_eq!(event_effect.executor, "engine");
        assert_eq!(event_effect.display_name, "Emit Event");
        Ok(())
    }

    #[test]
    fn loads_bundled_event_definitions() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let studied = loaded
            .event_definitions
            .get("core.event.studied")
            .expect("studied event should be loaded");
        let socialized = loaded
            .event_definitions
            .get("core.event.socialized")
            .expect("socialized event should be loaded");
        let rested = loaded
            .event_definitions
            .get("core.event.rested")
            .expect("rested event should be loaded");

        assert_eq!(studied.display_name, "Studied");
        assert_eq!(studied.default_tags, vec!["academic"]);
        assert_eq!(socialized.default_tags, vec!["social"]);
        assert_eq!(rested.default_tags, vec!["personal"]);
        Ok(())
    }

    #[test]
    fn loads_bundled_reaction_definitions() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let social = loaded
            .reaction_definitions
            .get("core.reaction.social_reciprocity")
            .expect("social reciprocity reaction should be loaded");
        let academic = loaded
            .reaction_definitions
            .get("core.reaction.academic_respect")
            .expect("academic respect reaction should be loaded");

        assert_eq!(social.timing, "sameRoundPost");
        assert_eq!(social.observer_query.scope, "participants");
        assert_eq!(academic.timing, "nextRoundStart");
        assert_eq!(academic.observer_query.scope, "sameLocation");
        Ok(())
    }

    #[test]
    fn loads_bundled_template_definitions() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let study = loaded
            .templates
            .get("core.text.study")
            .expect("study template should be loaded");
        let hang_out = loaded
            .templates
            .get("core.text.hang_out")
            .expect("hang out template should be loaded");
        let rest = loaded
            .templates
            .get("core.text.rest")
            .expect("rest template should be loaded");

        assert_eq!(study.variants.len(), 2);
        assert_eq!(hang_out.variants.len(), 2);
        assert_eq!(rest.variants.len(), 2);
        assert_eq!(study.display_name, "Study");
        Ok(())
    }

    #[test]
    fn loads_bundled_requirement_definitions() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let actor_component = loaded
            .requirement_definitions
            .get("actorHasComponent")
            .expect("actorHasComponent should be registered");
        let relationship_field = loaded
            .requirement_definitions
            .get("relationshipFieldAtLeast")
            .expect("relationshipFieldAtLeast should be registered");

        assert_eq!(actor_component.executor, "engine");
        assert_eq!(actor_component.display_name, "Actor Has Component");
        assert_eq!(relationship_field.executor, "engine");
        assert_eq!(
            relationship_field.display_name,
            "Relationship Field At Least"
        );
        Ok(())
    }

    #[test]
    fn loads_bundled_knowledge_topic_definitions() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let kenji = loaded
            .knowledge_definitions
            .get("core.knowledge.kenji_courtyard_argument")
            .expect("Kenji rumor knowledge topic should be loaded");
        assert_eq!(kenji.component, "Knowledge");
        assert_eq!(kenji.field, "kenjiCourtyardArgument");
        assert_eq!(kenji.minimum, 1);
        assert_eq!(
            kenji.related_rumor.as_deref(),
            Some("Rumor_Kenji_Courtyard_Argument")
        );
        assert!(
            kenji
                .redactions
                .iter()
                .any(|redaction| redaction.action.as_deref()
                    == Some("core.rumor.confront_kenji_argument"))
        );
        Ok(())
    }

    #[test]
    fn rejects_duplicate_effect_type() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Effects/modify_component_field_a.json",
            r#"{
                "effectType": "modifyComponentField",
                "displayName": "Modify Component Field",
                "executor": "engine"
            }"#,
        )?;
        root.write(
            "Effects/modify_component_field_b.json",
            r#"{
                "effectType": "modifyComponentField",
                "displayName": "Duplicate Modify Component Field",
                "executor": "engine"
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("duplicate effectType should fail");
        assert!(error.to_string().contains("duplicate effect"));
        assert!(error.to_string().contains("modifyComponentField"));
        Ok(())
    }

    #[test]
    fn rejects_duplicate_or_invalid_knowledge_topics() -> Result<()> {
        let duplicate_root = valid_test_root()?;
        duplicate_root.write(
            "Knowledge/a.json",
            r#"{
                "knowledgeID": "core.knowledge.test",
                "displayName": "Test",
                "component": "Knowledge",
                "field": "test",
                "minimum": 1
            }"#,
        )?;
        duplicate_root.write(
            "Knowledge/b.json",
            r#"{
                "knowledgeID": "core.knowledge.test",
                "displayName": "Duplicate",
                "component": "Knowledge",
                "field": "test",
                "minimum": 1
            }"#,
        )?;
        let error = load_core(&duplicate_root.path).expect_err("duplicate knowledgeID should fail");
        assert!(error.to_string().contains("duplicate knowledge topic"));

        let missing_rumor_root = valid_test_root()?;
        missing_rumor_root.write(
            "Knowledge/test.json",
            r#"{
                "knowledgeID": "core.knowledge.test",
                "displayName": "Test",
                "component": "Knowledge",
                "field": "test",
                "minimum": 1,
                "relatedRumor": "Rumor_Missing"
            }"#,
        )?;
        let error =
            load_core(&missing_rumor_root.path).expect_err("unknown related rumor should fail");
        assert!(error.to_string().contains("Rumor_Missing"));

        let invalid_redaction_root = valid_test_root()?;
        invalid_redaction_root.write(
            "Knowledge/test.json",
            r#"{
                "knowledgeID": "core.knowledge.test",
                "displayName": "Test",
                "component": "Knowledge",
                "field": "test",
                "minimum": 1,
                "redactions": [
                    { "component": "Rumor" }
                ]
            }"#,
        )?;
        let error =
            load_core(&invalid_redaction_root.path).expect_err("invalid redaction should fail");
        assert!(
            error
                .to_string()
                .contains("redaction must specify entity or action")
        );

        Ok(())
    }

    #[test]
    fn rejects_unregistered_action_effect_type() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Actions/rest.json",
            r#"{
                "actionID": "core.self.rest",
                "displayName": "Rest",
                "cost": { "weeklyActions": 1 },
                "validTargetQuery": { "target": "self" },
                "effects": [
                    {
                        "type": "missingEffect"
                    }
                ]
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unregistered effect should fail");
        assert!(error.to_string().contains("unregistered effect type"));
        assert!(error.to_string().contains("missingEffect"));
        assert!(error.to_string().contains("core.self.rest"));
        Ok(())
    }

    #[test]
    fn rejects_unknown_engine_effect_primitive() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Effects/unknown_primitive.json",
            r#"{
                "effectType": "unknownPrimitive",
                "displayName": "Unknown Primitive",
                "executor": "engine"
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unknown engine primitive should fail");
        assert!(error.to_string().contains("unknown engine primitive"));
        assert!(error.to_string().contains("unknownPrimitive"));
        Ok(())
    }

    #[test]
    fn rejects_duplicate_requirement_type() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Requirements/a.json",
            r#"{
                "requirementType": "actorHasComponent",
                "displayName": "Actor Has Component",
                "executor": "engine"
            }"#,
        )?;
        root.write(
            "Requirements/b.json",
            r#"{
                "requirementType": "actorHasComponent",
                "displayName": "Duplicate Actor Has Component",
                "executor": "engine"
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("duplicate requirementType should fail");
        assert!(error.to_string().contains("duplicate requirement"));
        assert!(error.to_string().contains("actorHasComponent"));
        Ok(())
    }

    #[test]
    fn rejects_unregistered_action_requirement_type() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Actions/rest.json",
            r#"{
                "actionID": "core.self.rest",
                "displayName": "Rest",
                "cost": { "weeklyActions": 1 },
                "validTargetQuery": { "target": "self" },
                "requirements": [
                    {
                        "type": "missingRequirement"
                    }
                ]
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unregistered requirement should fail");
        assert!(error.to_string().contains("unregistered requirement type"));
        assert!(error.to_string().contains("missingRequirement"));
        assert!(error.to_string().contains("core.self.rest"));
        Ok(())
    }

    #[test]
    fn rejects_unknown_engine_requirement_primitive() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Requirements/unknown_primitive.json",
            r#"{
                "requirementType": "unknownRequirement",
                "displayName": "Unknown Requirement",
                "executor": "engine"
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unknown requirement primitive should fail");
        assert!(error.to_string().contains("unknown engine primitive"));
        assert!(error.to_string().contains("unknownRequirement"));
        Ok(())
    }

    #[test]
    fn registered_wasm_effect_can_load() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Effects/future_effect.json",
            r#"{
                "effectType": "futureWasmEffect",
                "displayName": "Future Wasm Effect",
                "executor": "wasm",
                "script": "Scripts/future_effect.wasm"
            }"#,
        )?;
        root.write(
            "Actions/future.json",
            r#"{
                "actionID": "core.test.future",
                "displayName": "Future",
                "cost": { "weeklyActions": 1 },
                "validTargetQuery": { "target": "self" },
                "effects": [
                    {
                        "type": "futureWasmEffect",
                        "payload": 1
                    }
                ]
            }"#,
        )?;

        let loaded = load_core(&root.path)?;
        assert!(loaded.effect_definitions.contains_key("futureWasmEffect"));
        assert!(loaded.actions.contains_key("core.test.future"));
        Ok(())
    }

    #[test]
    fn registered_wasm_requirement_loads_but_locks_action() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Requirements/future_requirement.json",
            r#"{
                "requirementType": "futureWasmRequirement",
                "displayName": "Future Wasm Requirement",
                "executor": "wasm",
                "schema": "Schemas/Requirements/future.schema.json"
            }"#,
        )?;
        root.write(
            "Actions/future.json",
            r#"{
                "actionID": "core.test.future_requirement",
                "displayName": "Future Requirement",
                "cost": { "weeklyActions": 1 },
                "validTargetQuery": { "target": "self" },
                "requirements": [
                    {
                        "type": "futureWasmRequirement"
                    }
                ]
            }"#,
        )?;

        let loaded = load_core(&root.path)?;
        let menu = loaded.action_menu("Actor_Player", "Actor_Player")?;
        let entry = menu_entry(&menu, "core.test.future_requirement");

        assert!(!entry.is_available);
        assert_eq!(
            entry.locked_reasons[0].code,
            "unsupported_requirement_executor"
        );
        Ok(())
    }

    #[test]
    fn rejects_duplicate_event_type() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Events/a.json",
            r#"{
                "eventType": "core.event.duplicate",
                "displayName": "Duplicate"
            }"#,
        )?;
        root.write(
            "Events/b.json",
            r#"{
                "eventType": "core.event.duplicate",
                "displayName": "Duplicate Again"
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("duplicate eventType should fail");
        assert!(error.to_string().contains("duplicate event"));
        assert!(error.to_string().contains("core.event.duplicate"));
        Ok(())
    }

    #[test]
    fn rejects_emit_event_with_unregistered_event_type() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Effects/emit_event.json",
            r#"{
                "effectType": "emitEvent",
                "displayName": "Emit Event",
                "executor": "engine"
            }"#,
        )?;
        root.write(
            "Actions/rest.json",
            r#"{
                "actionID": "core.self.rest",
                "displayName": "Rest",
                "cost": { "weeklyActions": 1 },
                "validTargetQuery": { "target": "self" },
                "effects": [
                    {
                        "type": "emitEvent",
                        "eventType": "core.event.missing",
                        "source": "actor",
                        "target": "target",
                        "location": "actor"
                    }
                ]
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unregistered event type should fail");
        assert!(error.to_string().contains("unregistered event type"));
        assert!(error.to_string().contains("core.event.missing"));
        assert!(error.to_string().contains("core.self.rest"));
        Ok(())
    }

    #[test]
    fn rejects_duplicate_reaction_id() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Reactions/a.json",
            r#"{
                "reactionID": "core.reaction.duplicate",
                "displayName": "Duplicate",
                "timing": "sameRoundPost",
                "observerQuery": { "scope": "participants" }
            }"#,
        )?;
        root.write(
            "Reactions/b.json",
            r#"{
                "reactionID": "core.reaction.duplicate",
                "displayName": "Duplicate Again",
                "timing": "sameRoundPost",
                "observerQuery": { "scope": "participants" }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("duplicate reactionID should fail");
        assert!(error.to_string().contains("duplicate reaction"));
        assert!(error.to_string().contains("core.reaction.duplicate"));
        Ok(())
    }

    #[test]
    fn rejects_reaction_with_unknown_trigger_event_type() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Reactions/missing_event.json",
            r#"{
                "reactionID": "core.reaction.missing_event",
                "displayName": "Missing Event",
                "trigger": { "eventTypes": ["core.event.missing"] },
                "timing": "sameRoundPost",
                "observerQuery": { "scope": "participants" }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unknown reaction event should fail");
        assert!(error.to_string().contains("unknown event type"));
        assert!(error.to_string().contains("core.event.missing"));
        Ok(())
    }

    #[test]
    fn rejects_reaction_with_invalid_timing_or_scope() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Reactions/bad_timing.json",
            r#"{
                "reactionID": "core.reaction.bad_timing",
                "displayName": "Bad Timing",
                "timing": "laterMaybe",
                "observerQuery": { "scope": "participants" }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("bad timing should fail");
        assert!(error.to_string().contains("unknown timing"));

        let root = valid_test_root()?;
        root.write(
            "Reactions/bad_scope.json",
            r#"{
                "reactionID": "core.reaction.bad_scope",
                "displayName": "Bad Scope",
                "timing": "sameRoundPost",
                "observerQuery": { "scope": "nearby-ish" }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("bad observer scope should fail");
        assert!(error.to_string().contains("unknown observer scope"));
        Ok(())
    }

    #[test]
    fn rejects_reaction_with_unregistered_or_unsupported_effect() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Reactions/unregistered_effect.json",
            r#"{
                "reactionID": "core.reaction.unregistered_effect",
                "displayName": "Unregistered Effect",
                "timing": "sameRoundPost",
                "observerQuery": { "scope": "participants" },
                "effects": [
                    { "type": "missingEffect" }
                ]
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unregistered reaction effect should fail");
        assert!(error.to_string().contains("unregistered effect"));
        assert!(error.to_string().contains("missingEffect"));

        let root = valid_test_root()?;
        root.write(
            "Effects/output.json",
            r#"{
                "effectType": "createOutputRequest",
                "displayName": "Create Output",
                "executor": "engine"
            }"#,
        )?;
        root.write(
            "Reactions/output_effect.json",
            r#"{
                "reactionID": "core.reaction.output_effect",
                "displayName": "Output Effect",
                "timing": "sameRoundPost",
                "observerQuery": { "scope": "participants" },
                "effects": [
                    { "type": "createOutputRequest" }
                ]
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unsupported reaction effect should fail");
        assert!(error.to_string().contains("unsupported effect"));
        assert!(error.to_string().contains("createOutputRequest"));
        Ok(())
    }

    #[test]
    fn rejects_duplicate_template_id() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Templates/a.json",
            r#"{
                "templateID": "core.text.duplicate",
                "displayName": "Duplicate",
                "variants": [
                    {
                        "variantID": "one",
                        "weight": 1,
                        "text": "{actor.name}"
                    }
                ]
            }"#,
        )?;
        root.write(
            "Templates/b.json",
            r#"{
                "templateID": "core.text.duplicate",
                "displayName": "Duplicate Again",
                "variants": [
                    {
                        "variantID": "two",
                        "weight": 1,
                        "text": "{actor.name}"
                    }
                ]
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("duplicate templateID should fail");
        assert!(error.to_string().contains("duplicate template"));
        assert!(error.to_string().contains("core.text.duplicate"));
        Ok(())
    }

    #[test]
    fn rejects_duplicate_template_variant_id() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Templates/duplicate_variant.json",
            r#"{
                "templateID": "core.text.bad_variants",
                "displayName": "Bad Variants",
                "variants": [
                    {
                        "variantID": "same",
                        "weight": 1,
                        "text": "{actor.name}"
                    },
                    {
                        "variantID": "same",
                        "weight": 1,
                        "text": "{target.name}"
                    }
                ]
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("duplicate variantID should fail");
        assert!(error.to_string().contains("duplicate variant"));
        assert!(error.to_string().contains("core.text.bad_variants"));
        assert!(error.to_string().contains("same"));
        Ok(())
    }

    #[test]
    fn rejects_empty_template_variants() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Templates/empty.json",
            r#"{
                "templateID": "core.text.empty",
                "displayName": "Empty",
                "variants": []
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("empty variants should fail");
        assert!(error.to_string().contains("at least one variant"));
        assert!(error.to_string().contains("core.text.empty"));
        Ok(())
    }

    #[test]
    fn rejects_zero_total_template_variant_weight() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Templates/zero_weight.json",
            r#"{
                "templateID": "core.text.zero_weight",
                "displayName": "Zero Weight",
                "variants": [
                    {
                        "variantID": "zero",
                        "weight": 0,
                        "text": "{actor.name}"
                    }
                ]
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("zero total variant weight should fail");
        assert!(error.to_string().contains("positive total variant weight"));
        assert!(error.to_string().contains("core.text.zero_weight"));
        Ok(())
    }

    #[test]
    fn rejects_duplicate_entity_def_name() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Defs/player_duplicate.json",
            r#"{
                "defName": "Actor_Player",
                "components": {
                    "Description": { "name": "Duplicate Player" }
                }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("duplicate defName should fail");
        assert!(error.to_string().contains("duplicate entity definition"));
        assert!(error.to_string().contains("Actor_Player"));

        Ok(())
    }

    #[test]
    fn rejects_unresolved_location_parent_id() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Defs/player.json",
            r#"{
                "defName": "Actor_Player",
                "components": {
                    "Description": { "name": "Player" },
                    "Location": { "parentID": "Zone_MissingRoom" }
                }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unresolved parent should fail");
        assert!(error.to_string().contains("unresolved Location.parentID"));
        assert!(error.to_string().contains("Zone_MissingRoom"));

        Ok(())
    }

    #[test]
    fn rejects_unresolved_connection_target() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Defs/homeroom.json",
            r#"{
                "defName": "Zone_Homeroom1A",
                "components": {
                    "Description": { "name": "Homeroom 1-A" },
                    "Location": { "parentID": "School_NorthbridgeHigh" },
                    "TravelNode": {},
                    "Connections": {
                        "exits": {
                            "Missing": { "target": "Zone_Missing", "weeklyActions": 1 }
                        }
                    }
                }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unresolved connection should fail");
        assert!(error.to_string().contains("Connections.exits target"));
        assert!(error.to_string().contains("Zone_Missing"));
        Ok(())
    }

    #[test]
    fn rejects_connection_target_without_travel_node() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Defs/homeroom.json",
            r#"{
                "defName": "Zone_Homeroom1A",
                "components": {
                    "Description": { "name": "Homeroom 1-A" },
                    "Location": { "parentID": "School_NorthbridgeHigh" },
                    "TravelNode": {},
                    "Connections": {
                        "exits": {
                            "Library": { "target": "Zone_Library", "weeklyActions": 1 }
                        }
                    }
                }
            }"#,
        )?;
        root.write(
            "Defs/library.json",
            r#"{
                "defName": "Zone_Library",
                "components": {
                    "Description": { "name": "Library" },
                    "Location": { "parentID": "School_NorthbridgeHigh" }
                }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("connection target needs TravelNode");
        assert!(error.to_string().contains("must have TravelNode"));
        assert!(error.to_string().contains("Zone_Library"));
        Ok(())
    }

    #[test]
    fn rejects_unknown_action_travel_policy() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Config/travel_rules.json",
            r#"{
                "id": "core.travel_rules",
                "displayName": "travel rules",
                "graph": {
                    "sameNodeWeeklyActions": 0,
                    "defaultEdgeWeeklyActions": 1,
                    "maxPathEdges": 8
                },
                "policies": {
                    "allow_travel_cost": { "mode": "allowTravelCost" }
                }
            }"#,
        )?;
        root.write(
            "Actions/rest.json",
            r#"{
                "actionID": "core.self.rest",
                "displayName": "Rest",
                "cost": { "weeklyActions": 1 },
                "validTargetQuery": { "target": "self" },
                "travelPolicy": "missing_policy"
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unknown travel policy should fail");
        assert!(error.to_string().contains("unknown travelPolicy"));
        assert!(error.to_string().contains("missing_policy"));
        Ok(())
    }

    #[test]
    fn rejects_invalid_travel_scope_level() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "Defs/school.json",
            r#"{
                "defName": "School_NorthbridgeHigh",
                "components": {
                    "Description": { "name": "Northbridge High" },
                    "TravelScope": { "level": "bad", "scopeType": "local_area" }
                }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("invalid TravelScope should fail");
        assert!(error.to_string().contains("invalid TravelScope"));
        assert!(error.to_string().contains("TravelScope.level"));
        Ok(())
    }

    #[test]
    fn builds_world_indexes() -> Result<()> {
        let root = valid_test_root()?;
        let loaded = load_core(&root.path)?;

        let school_id = loaded
            .world
            .entity_id_for_def("School_NorthbridgeHigh")
            .expect("school should be indexed by defName");
        let homeroom_id = loaded
            .world
            .entity_id_for_def("Zone_Homeroom1A")
            .expect("homeroom should be indexed by defName");

        assert!(
            loaded
                .world
                .entities_with_component("Description")
                .contains(&school_id)
        );
        assert!(
            loaded
                .world
                .children_of("School_NorthbridgeHigh")
                .contains(&homeroom_id)
        );

        Ok(())
    }

    #[test]
    fn builds_tag_index_from_tags_values() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let player_id = loaded
            .world
            .entity_id_for_def("Actor_Player")
            .expect("player should be indexed");
        let aki_id = loaded
            .world
            .entity_id_for_def("Actor_Aki")
            .expect("Aki should be indexed");

        let students = loaded.world.entities_with_tag("student");

        assert!(students.contains(&player_id));
        assert!(students.contains(&aki_id));
        Ok(())
    }

    #[test]
    fn all_components_and_all_tags_match_social_target() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let actions = action_names(loaded.available_actions("Actor_Player", "Actor_Aki")?);

        assert!(actions.contains(&"Hang Out".to_owned()));
        assert!(actions.contains(&"Study Together".to_owned()));
        assert!(actions.contains(&"Help Classmate".to_owned()));
        Ok(())
    }

    #[test]
    fn any_tags_match_subject_and_study_location() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let subject_actions =
            action_names(loaded.available_actions("Actor_Player", "Subject_Math")?);
        let library_actions =
            action_names(loaded.available_actions("Actor_Player", "Zone_Library")?);

        assert_eq!(subject_actions, vec!["Study"]);
        assert!(library_actions.contains(&"Study".to_owned()));
        assert!(library_actions.contains(&"Ask About Aki's Study Group".to_owned()));
        Ok(())
    }

    #[test]
    fn self_target_matches_rest() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let actions = action_names(loaded.available_actions("Actor_Player", "Actor_Player")?);

        assert_eq!(actions, vec!["Rest"]);
        Ok(())
    }

    #[test]
    fn allow_self_false_excludes_social_self_target() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let actions = action_names(loaded.available_actions("Actor_Aki", "Actor_Aki")?);

        assert!(!actions.contains(&"Hang Out".to_owned()));
        assert_eq!(actions, vec!["Rest"]);
        let menu = loaded.action_menu("Actor_Aki", "Actor_Aki")?;
        let rest = menu_entry(&menu, "core.self.rest");
        assert!(rest.is_available);
        Ok(())
    }

    #[test]
    fn action_menu_returns_available_and_locked_entries() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let menu = loaded.action_menu("Actor_Player", "Actor_Aki")?;
        let hang_out = menu_entry(&menu, "core.social.hang_out");
        let study = menu_entry(&menu, "core.academics.study");
        let rest = menu_entry(&menu, "core.self.rest");

        assert!(hang_out.is_available);
        assert!(!study.is_available);
        assert_eq!(study.locked_reasons[0].code, "target_query");
        assert!(!rest.is_available);
        assert_eq!(rest.locked_reasons[0].code, "target_query");
        Ok(())
    }

    #[test]
    fn available_actions_returns_only_available_menu_entries() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        remove_component(&mut loaded, "Actor_Aki", "Academics");
        let menu = loaded.action_menu("Actor_Aki", "Subject_Math")?;
        let study = menu_entry(&menu, "core.academics.study");
        let available = loaded.available_actions("Actor_Aki", "Subject_Math")?;

        assert!(!study.is_available);
        assert_eq!(study.locked_reasons[0].code, "actor_missing_component");
        assert!(available.is_empty());
        Ok(())
    }

    #[test]
    fn actor_has_component_requirement_matches() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        remove_component(&mut loaded, "Actor_Aki", "Academics");

        let player_study = menu_entry(
            &loaded.action_menu("Actor_Player", "Subject_Math")?,
            "core.academics.study",
        );
        let aki_study = menu_entry(
            &loaded.action_menu("Actor_Aki", "Subject_Math")?,
            "core.academics.study",
        );

        assert!(player_study.is_available);
        assert!(!aki_study.is_available);
        assert_eq!(aki_study.locked_reasons[0].code, "actor_missing_component");
        Ok(())
    }

    #[test]
    fn actor_has_tag_requirement_matches() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.player_only".to_owned(),
            ActionDefinition {
                action_id: "core.test.player_only".to_owned(),
                display_name: "Player Only".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: vec![requirement(
                    "actorHasTag",
                    vec![("tag", serde_json::json!("player"))],
                )],
                effects: Vec::new(),
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let player_entry = menu_entry(
            &loaded.action_menu("Actor_Player", "Actor_Player")?,
            "core.test.player_only",
        );
        let aki_entry = menu_entry(
            &loaded.action_menu("Actor_Aki", "Actor_Aki")?,
            "core.test.player_only",
        );

        assert!(player_entry.is_available);
        assert!(!aki_entry.is_available);
        assert_eq!(aki_entry.locked_reasons[0].code, "actor_missing_tag");
        Ok(())
    }

    #[test]
    fn target_has_component_requirement_matches() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.inspect_location".to_owned(),
            ActionDefinition {
                action_id: "core.test.inspect_location".to_owned(),
                display_name: "Inspect Location".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    any_tags: vec!["subject".to_owned(), "study_location".to_owned()],
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: vec![requirement(
                    "targetHasComponent",
                    vec![("component", serde_json::json!("Location"))],
                )],
                effects: Vec::new(),
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let library_entry = menu_entry(
            &loaded.action_menu("Actor_Player", "Zone_Library")?,
            "core.test.inspect_location",
        );
        let subject_entry = menu_entry(
            &loaded.action_menu("Actor_Player", "Subject_Math")?,
            "core.test.inspect_location",
        );

        assert!(library_entry.is_available);
        assert!(!subject_entry.is_available);
        assert_eq!(
            subject_entry.locked_reasons[0].code,
            "target_missing_component"
        );
        Ok(())
    }

    #[test]
    fn target_has_tag_requirement_matches() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.classmate_only".to_owned(),
            ActionDefinition {
                action_id: "core.test.classmate_only".to_owned(),
                display_name: "Classmate Only".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    all_components: vec!["Description".to_owned()],
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: vec![requirement(
                    "targetHasTag",
                    vec![("tag", serde_json::json!("classmate"))],
                )],
                effects: Vec::new(),
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let aki_entry = menu_entry(
            &loaded.action_menu("Actor_Player", "Actor_Aki")?,
            "core.test.classmate_only",
        );
        let subject_entry = menu_entry(
            &loaded.action_menu("Actor_Player", "Subject_Math")?,
            "core.test.classmate_only",
        );

        assert!(aki_entry.is_available);
        assert!(!subject_entry.is_available);
        assert_eq!(subject_entry.locked_reasons[0].code, "target_missing_tag");
        Ok(())
    }

    #[test]
    fn actor_field_at_least_requirement_matches() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.high_energy".to_owned(),
            ActionDefinition {
                action_id: "core.test.high_energy".to_owned(),
                display_name: "High Energy".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: vec![requirement(
                    "actorFieldAtLeast",
                    vec![
                        ("component", serde_json::json!("StudentState")),
                        ("field", serde_json::json!("energy")),
                        ("value", serde_json::json!(50)),
                    ],
                )],
                effects: Vec::new(),
                knowledge_gate: None,
                ai_scoring: None,
            },
        );
        loaded.actions.insert(
            "core.test.too_tired".to_owned(),
            ActionDefinition {
                action_id: "core.test.too_tired".to_owned(),
                display_name: "Too Tired".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: vec![requirement(
                    "actorFieldAtLeast",
                    vec![
                        ("component", serde_json::json!("StudentState")),
                        ("field", serde_json::json!("energy")),
                        ("value", serde_json::json!(60)),
                    ],
                )],
                effects: Vec::new(),
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let menu = loaded.action_menu("Actor_Player", "Actor_Player")?;
        let high_energy = menu_entry(&menu, "core.test.high_energy");
        let too_tired = menu_entry(&menu, "core.test.too_tired");

        assert!(high_energy.is_available);
        assert!(!too_tired.is_available);
        assert_eq!(
            too_tired.locked_reasons[0].code,
            "actor_field_below_minimum"
        );
        Ok(())
    }

    #[test]
    fn relationship_field_at_least_requirement_matches() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.close_friend".to_owned(),
            ActionDefinition {
                action_id: "core.test.close_friend".to_owned(),
                display_name: "Close Friend".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    all_tags: vec!["student".to_owned()],
                    allow_self: Some(false),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: vec![requirement(
                    "relationshipFieldAtLeast",
                    vec![
                        ("source", serde_json::json!("actor")),
                        ("target", serde_json::json!("target")),
                        ("field", serde_json::json!("familiarity")),
                        ("value", serde_json::json!(10)),
                    ],
                )],
                effects: Vec::new(),
                knowledge_gate: None,
                ai_scoring: None,
            },
        );
        loaded.actions.insert(
            "core.test.best_friend".to_owned(),
            ActionDefinition {
                action_id: "core.test.best_friend".to_owned(),
                display_name: "Best Friend".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    all_tags: vec!["student".to_owned()],
                    allow_self: Some(false),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: vec![requirement(
                    "relationshipFieldAtLeast",
                    vec![
                        ("source", serde_json::json!("actor")),
                        ("target", serde_json::json!("target")),
                        ("field", serde_json::json!("familiarity")),
                        ("value", serde_json::json!(11)),
                    ],
                )],
                effects: Vec::new(),
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let menu = loaded.action_menu("Actor_Player", "Actor_Aki")?;
        let close_friend = menu_entry(&menu, "core.test.close_friend");
        let best_friend = menu_entry(&menu, "core.test.best_friend");

        assert!(close_friend.is_available);
        assert!(!best_friend.is_available);
        assert_eq!(
            best_friend.locked_reasons[0].code,
            "relationship_field_below_minimum"
        );
        Ok(())
    }

    #[test]
    fn unknown_actor_returns_clear_error() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let error = loaded
            .available_actions("Actor_Missing", "Actor_Aki")
            .expect_err("unknown actor should fail");

        assert!(error.to_string().contains("unknown actor"));
        assert!(error.to_string().contains("Actor_Missing"));
        Ok(())
    }

    #[test]
    fn unknown_target_returns_clear_error() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let error = loaded
            .available_actions("Actor_Player", "Actor_Missing")
            .expect_err("unknown target should fail");

        assert!(error.to_string().contains("unknown target"));
        assert!(error.to_string().contains("Actor_Missing"));
        Ok(())
    }

    #[test]
    fn reads_default_weekly_budget_from_config() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        assert_eq!(loaded.weekly_action_budget(), 5);
        Ok(())
    }

    #[test]
    fn loads_travel_config_and_graph_components() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let travel_rules = loaded
            .travel_rules()
            .expect("bundled travel rules should parse");

        assert_eq!(travel_rules.same_node_weekly_actions, 0);
        assert_eq!(travel_rules.default_edge_weekly_actions, 1);
        assert!(travel_rules.hierarchy_rules.contains(&HierarchyTravelRule {
            match_kind: HierarchyMatch::SameAncestor,
            level: 3,
            weekly_actions: 0,
        }));
        assert!(travel_rules.hierarchy_rules.contains(&HierarchyTravelRule {
            match_kind: HierarchyMatch::DifferentAncestor,
            level: 2,
            weekly_actions: 1,
        }));
        assert!(travel_rules.hierarchy_rules.contains(&HierarchyTravelRule {
            match_kind: HierarchyMatch::DifferentAncestor,
            level: 1,
            weekly_actions: 2,
        }));
        assert!(travel_rules.hierarchy_rules.contains(&HierarchyTravelRule {
            match_kind: HierarchyMatch::DifferentAncestor,
            level: 0,
            weekly_actions: 4,
        }));
        assert_eq!(travel_rules.max_path_edges, 8);
        assert_eq!(
            travel_rules.policies.get("allow_travel_cost"),
            Some(&TravelPolicyMode::AllowTravelCost)
        );
        assert_eq!(
            travel_rules.policies.get("local_only"),
            Some(&TravelPolicyMode::LocalOnly)
        );
        assert_eq!(
            travel_rules.policies.get("no_travel_required"),
            Some(&TravelPolicyMode::NoTravelRequired)
        );

        let homeroom = loaded
            .world
            .entity_for_def("Zone_Homeroom1A")
            .expect("homeroom should exist");
        let library = loaded
            .world
            .entity_for_def("Zone_Library")
            .expect("library should exist");
        assert!(homeroom.components.contains_key("TravelNode"));
        assert!(homeroom.components.contains_key("Connections"));
        assert!(library.components.contains_key("TravelNode"));
        assert!(library.components.contains_key("Connections"));
        assert_eq!(
            int_field_u64(&loaded, "World_Earth", "TravelScope", "level"),
            Some(0)
        );
        assert_eq!(
            int_field_u64(&loaded, "Country_Fictional", "TravelScope", "level"),
            Some(1)
        );
        assert_eq!(
            int_field_u64(&loaded, "City_Northbridge", "TravelScope", "level"),
            Some(2)
        );
        assert_eq!(
            int_field_u64(
                &loaded,
                "LocalArea_NorthbridgeCampus",
                "TravelScope",
                "level"
            ),
            Some(3)
        );
        Ok(())
    }

    #[test]
    fn builds_valid_three_action_weekly_plan() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.self.rest", "Actor_Player"),
            ],
        );

        assert!(plan.is_valid);
        assert_eq!(plan.budget, 5);
        assert_eq!(plan.used, 3);
        assert_eq!(plan.remaining, 2);
        assert_eq!(plan.entries.len(), 3);
        assert!(plan.errors.is_empty());
        assert_eq!(plan.entries[0].display_name, "Study");
        assert_eq!(plan.entries[1].display_name, "Hang Out");
        assert_eq!(plan.entries[2].display_name, "Rest");
        Ok(())
    }

    #[test]
    fn npc_actor_discovery_includes_aki_and_excludes_player() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let npc_actor_def_names = loaded.npc_actor_def_names();

        assert_eq!(npc_actor_def_names.len(), 19);
        assert_eq!(
            npc_actor_def_names.first().map(String::as_str),
            Some("Actor_Aki")
        );
        assert!(npc_actor_def_names.contains(&"Actor_Kenji".to_owned()));
        assert!(!npc_actor_def_names.contains(&"Actor_Player".to_owned()));
        Ok(())
    }

    #[test]
    fn builds_all_npc_weekly_plans() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plans = loaded.build_npc_weekly_plans()?;

        assert_eq!(plans.len(), 19);
        assert_eq!(plans[0].actor_def_name, "Actor_Aki");
        assert!(plans.iter().all(|plan| plan.plan.is_valid));
        Ok(())
    }

    #[test]
    fn builds_valid_aki_npc_plan_within_budget() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let npc_plan = loaded.build_npc_weekly_plan("Actor_Aki")?;

        assert_eq!(npc_plan.actor_name, "Aki");
        assert_eq!(npc_plan.picks.len(), 5);
        assert_eq!(npc_plan.plan.used, 5);
        assert_eq!(npc_plan.plan.remaining, 0);
        assert!(npc_plan.plan.is_valid);
        assert!(npc_plan.plan.errors.is_empty());
        assert_eq!(npc_plan.selected_candidate_scores.len(), 5);
        assert!(npc_plan.plan.used <= npc_plan.plan.budget);
        assert!(npc_plan.considered_candidate_count > 0);
        Ok(())
    }

    #[test]
    fn npc_scoring_can_use_extra_component_to_change_base_behavior() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let pressure_plan = loaded.build_npc_weekly_plan("Actor_Aki")?;
        let mut no_pressure = loaded.clone();
        remove_component(&mut no_pressure, "Actor_Aki", "ExamPressure");
        let no_pressure_plan = no_pressure.build_npc_weekly_plan("Actor_Aki")?;

        assert_eq!(
            pressure_plan.selected_candidate_scores[0].action_id,
            "core.academics.study"
        );
        assert!(
            pressure_plan.selected_candidate_scores[0].score
                > no_pressure_plan.selected_candidate_scores[0].score,
            "ExamPressure should increase the top Study score"
        );
        Ok(())
    }

    #[test]
    fn npc_planning_uses_action_menu_and_skips_locked_actions() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        remove_component(&mut loaded, "Actor_Aki", "Academics");

        let npc_plan = loaded.build_npc_weekly_plan("Actor_Aki")?;

        assert!(npc_plan.plan.is_valid);
        assert!(
            npc_plan
                .picks
                .iter()
                .all(|pick| pick.action_id != "core.academics.study")
        );
        Ok(())
    }

    #[test]
    fn npc_scoring_uses_base_targets_actor_fields_and_repeat_penalty() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        for action in loaded.actions.values_mut() {
            action.ai_scoring = Some(serde_json::json!({ "baseScore": -100 }));
        }
        loaded
            .actions
            .get_mut("core.academics.study")
            .expect("study action should exist")
            .ai_scoring = Some(serde_json::json!({
            "baseScore": 10,
            "repeatPenalty": 100,
            "targetTagScores": {
                "study_location": 15
            },
            "targetDefNameScores": {
                "Subject_Math": 20
            },
            "actorFieldScores": [
                {
                    "component": "Academics",
                    "field": "math",
                    "min": 40,
                    "max": 50,
                    "score": 5
                }
            ]
        }));
        loaded
            .actions
            .get_mut("core.social.hang_out")
            .expect("hang out action should exist")
            .ai_scoring = Some(serde_json::json!({ "baseScore": 0 }));
        loaded
            .actions
            .get_mut("core.self.rest")
            .expect("rest action should exist")
            .ai_scoring = Some(serde_json::json!({ "baseScore": -100 }));

        let npc_plan = loaded.build_npc_weekly_plan("Actor_Aki")?;

        assert_eq!(
            npc_plan.selected_candidate_scores[0].action_id,
            "core.academics.study"
        );
        assert_eq!(
            npc_plan.selected_candidate_scores[0].target_def_name,
            "Subject_Math"
        );
        assert_eq!(npc_plan.selected_candidate_scores[0].score, 35);
        assert_eq!(
            npc_plan.selected_candidate_scores[1].action_id,
            "core.academics.study"
        );
        assert_eq!(
            npc_plan.selected_candidate_scores[1].target_def_name,
            "Zone_ClassroomWing"
        );
        assert_eq!(npc_plan.selected_candidate_scores[1].score, 30);
        Ok(())
    }

    #[test]
    fn npc_planning_tie_breaking_is_deterministic() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        for action in loaded.actions.values_mut() {
            action.ai_scoring = Some(serde_json::json!({ "baseScore": 0 }));
        }

        let npc_plan = loaded.build_npc_weekly_plan("Actor_Aki")?;

        assert_eq!(
            npc_plan.picks.first().map(|pick| pick.action_id.as_str()),
            Some("core.academics.study")
        );
        assert_eq!(
            npc_plan
                .picks
                .first()
                .map(|pick| pick.target_def_name.as_str()),
            Some("Subject_History")
        );
        Ok(())
    }

    #[test]
    fn npc_planning_reports_unknown_actor() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let error = loaded
            .build_npc_weekly_plan("Actor_Missing")
            .expect_err("unknown actor should fail");

        assert!(matches!(
            error,
            NpcPlanningError::UnknownActor { actor_def_name }
                if actor_def_name == "Actor_Missing"
        ));
        Ok(())
    }

    #[test]
    fn npc_planning_rejects_player_actor() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let error = loaded
            .build_npc_weekly_plan("Actor_Player")
            .expect_err("player actor should not be planned as NPC");

        assert!(matches!(
            error,
            NpcPlanningError::NonNpcActor { actor_def_name }
                if actor_def_name == "Actor_Player"
        ));
        Ok(())
    }

    #[test]
    fn npc_planning_reports_invalid_ai_scoring() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded
            .actions
            .get_mut("core.self.rest")
            .expect("rest action should exist")
            .ai_scoring = Some(serde_json::json!("bad"));

        let error = loaded
            .build_npc_weekly_plan("Actor_Aki")
            .expect_err("invalid aiScoring should fail planning");

        assert!(matches!(
            error,
            NpcPlanningError::InvalidAiScoring { action_id, message }
                if action_id == "core.self.rest" && message.contains("object")
        ));
        Ok(())
    }

    #[test]
    fn reaction_trigger_matches_event_action_all_tags_and_any_tags() {
        let mut reaction =
            reaction_definition("core.reaction.trigger", "sameRoundPost", "participants");
        reaction.trigger.event_types = vec!["core.event.socialized".to_owned()];
        reaction.trigger.action_ids = vec!["core.social.hang_out".to_owned()];
        reaction.trigger.all_tags = vec!["social".to_owned()];
        reaction.trigger.any_tags = vec!["relationship".to_owned()];

        let matching = event_record(
            1,
            "core.event.socialized",
            "core.social.hang_out",
            "Actor_Player",
            "Actor_Aki",
            "Zone_Homeroom1A",
            vec!["social", "relationship"],
        );
        let wrong_action = event_record(
            1,
            "core.event.socialized",
            "core.academics.study",
            "Actor_Player",
            "Actor_Aki",
            "Zone_Homeroom1A",
            vec!["social", "relationship"],
        );
        let missing_any_tag = event_record(
            1,
            "core.event.socialized",
            "core.social.hang_out",
            "Actor_Player",
            "Actor_Aki",
            "Zone_Homeroom1A",
            vec!["social"],
        );

        assert!(reaction_trigger_matches(&reaction, &matching));
        assert!(!reaction_trigger_matches(&reaction, &wrong_action));
        assert!(!reaction_trigger_matches(&reaction, &missing_any_tag));
    }

    #[test]
    fn reaction_observer_scopes_and_exclusions_match() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let event = event_record(
            1,
            "core.event.socialized",
            "core.social.hang_out",
            "Actor_Player",
            "Actor_Aki",
            "Zone_Homeroom1A",
            vec!["social", "relationship"],
        );

        let mut same_location = reaction_definition(
            "core.reaction.same_location",
            "sameRoundPost",
            "sameLocation",
        );
        same_location.observer_query.all_tags = vec!["student".to_owned()];
        same_location.observer_query.exclude_source = true;
        let same_location_observers = loaded.reaction_observers(&same_location, &event);
        assert!(same_location_observers.contains(&"Actor_Aki".to_owned()));
        assert!(!same_location_observers.contains(&"Actor_Player".to_owned()));

        let mut participants = reaction_definition(
            "core.reaction.participants",
            "sameRoundPost",
            "participants",
        );
        participants.observer_query.exclude_target = true;
        assert_eq!(
            loaded.reaction_observers(&participants, &event),
            vec!["Actor_Player"]
        );

        let mut has_tag = reaction_definition("core.reaction.has_tag", "sameRoundPost", "hasTag");
        has_tag.observer_query.tag = Some("player".to_owned());
        assert_eq!(
            loaded.reaction_observers(&has_tag, &event),
            vec!["Actor_Player"]
        );

        let mut shares_tag = reaction_definition(
            "core.reaction.shares_tag",
            "sameRoundPost",
            "sharesAnyTagWith",
        );
        shares_tag.observer_query.tags = vec!["student".to_owned()];
        shares_tag.observer_query.share_with = Some("source".to_owned());
        shares_tag.observer_query.exclude_source = true;
        let shared_tag_observers = loaded.reaction_observers(&shares_tag, &event);
        assert!(shared_tag_observers.contains(&"Actor_Aki".to_owned()));
        assert!(!shared_tag_observers.contains(&"Actor_Player".to_owned()));
        Ok(())
    }

    #[test]
    fn reaction_relationship_requirements_filter_observers() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let event = event_record(
            1,
            "core.event.socialized",
            "core.social.hang_out",
            "Actor_Player",
            "Actor_Aki",
            "Zone_Homeroom1A",
            vec!["social", "relationship"],
        );
        let mut reaction = reaction_definition(
            "core.reaction.relationship",
            "sameRoundPost",
            "participants",
        );
        reaction.observer_query.all_tags = vec!["student".to_owned()];
        reaction
            .relationship_requirements
            .push(ReactionRelationshipRequirement {
                source: "observer".to_owned(),
                target: "target".to_owned(),
                field: "familiarity".to_owned(),
                min: Some(10),
                max: None,
            });

        assert_eq!(
            loaded.reaction_observers(&reaction, &event),
            vec!["Actor_Player"]
        );
        Ok(())
    }

    #[test]
    fn builds_weekly_schedule_with_player_then_aki() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let schedule = loaded.build_weekly_schedule(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.self.rest", "Actor_Player"),
            ],
        )?;

        assert_eq!(schedule.player_plan.actor_def_name, "Actor_Player");
        assert_eq!(schedule.npc_plans.len(), 19);
        assert_eq!(schedule.round_count, 5);
        assert_eq!(schedule.actor_plans.len(), 20);
        assert_eq!(schedule.actor_plans[0].actor_def_name, "Actor_Player");
        assert_eq!(schedule.actor_plans[0].source, ScheduledPlanSource::Player);
        assert_eq!(schedule.actor_plans[1].actor_def_name, "Actor_Aki");
        assert_eq!(schedule.actor_plans[1].source, ScheduledPlanSource::Npc);
        Ok(())
    }

    #[test]
    fn resolve_week_groups_actions_by_round_in_player_first_order() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.self.rest", "Actor_Player"),
            ],
        )?;

        assert!(resolution.errors.is_empty());
        assert_eq!(resolution.rounds.len(), 6);
        assert_eq!(
            resolution.rounds[0]
                .actor_results
                .iter()
                .map(|result| result.actor_def_name.as_str())
                .take(2)
                .collect::<Vec<_>>(),
            vec!["Actor_Player", "Actor_Aki"]
        );
        assert_eq!(
            resolution.rounds[0]
                .actor_results
                .iter()
                .map(|result| result.entry.slot)
                .collect::<Vec<_>>(),
            vec![1; 20]
        );
        assert_eq!(
            resolution.rounds[1]
                .actor_results
                .iter()
                .map(|result| result.entry.slot)
                .collect::<Vec<_>>(),
            vec![2; 20]
        );
        assert!(
            resolution
                .rounds
                .last()
                .expect("cleanup round should exist")
                .actor_results
                .is_empty()
        );
        Ok(())
    }

    #[test]
    fn resolve_week_accumulates_state_events_and_text_without_mutating_original() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.self.rest", "Actor_Player"),
            ],
        )?;

        assert!(resolution.errors.is_empty());
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "Academics",
                "math"
            ),
            Some(55)
        );
        assert!(
            int_field(&resolution.resolved_game, "Actor_Aki", "Academics", "math")
                .is_some_and(|math| math >= 65)
        );
        assert_eq!(
            int_field(&loaded, "Actor_Player", "Academics", "math"),
            Some(50)
        );
        assert_eq!(
            int_field(&loaded, "Actor_Aki", "Academics", "math"),
            Some(45)
        );
        assert_eq!(
            resolution
                .events
                .iter()
                .map(|event| event.sequence)
                .collect::<Vec<_>>(),
            (1..=resolution.events.len()).collect::<Vec<_>>()
        );
        assert!(resolution.rendered_text.len() >= 8);
        assert_eq!(resolution.rounds[0].events.len(), 20);
        assert_eq!(resolution.rounds[0].rendered_text.len(), 20);
        Ok(())
    }

    #[test]
    fn same_round_post_reaction_applies_social_reciprocity() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution =
            loaded.resolve_week("Actor_Player", &[pick("core.social.hang_out", "Actor_Aki")])?;

        assert!(resolution.errors.is_empty());
        assert!(resolution.rounds[0].reactions.iter().any(|reaction| {
            reaction.reaction_id == "core.reaction.social_reciprocity"
                && reaction.timing == ReactionTiming::SameRoundPost
                && reaction.observer_def_name == "Actor_Aki"
        }));
        let before = relationship_field(&loaded, "Actor_Aki", "Actor_Player", "familiarity")
            .unwrap_or_default();
        let after = relationship_field(
            &resolution.resolved_game,
            "Actor_Aki",
            "Actor_Player",
            "familiarity",
        )
        .unwrap_or_default();
        assert!(after > before);
        Ok(())
    }

    #[test]
    fn next_round_start_reaction_applies_academic_respect_before_primary_round() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.self.rest", "Actor_Player"),
            ],
        )?;

        assert!(resolution.errors.is_empty());
        let round_two = resolution
            .rounds
            .iter()
            .find(|round| round.round == 2)
            .expect("round two should exist");
        assert!(
            round_two
                .reactions
                .iter()
                .any(
                    |reaction| reaction.reaction_id == "core.reaction.academic_respect"
                        && reaction.timing == ReactionTiming::NextRoundStart
                )
        );
        let first_change = round_two
            .changes
            .first()
            .expect("round two should include reaction changes before primary changes");
        assert_eq!(first_change.component, "Relationship");
        assert_eq!(first_change.field, "respect");
        assert!(
            relationship_field(
                &resolution.resolved_game,
                "Actor_Player",
                "Actor_Aki",
                "respect"
            )
            .is_some()
        );
        Ok(())
    }

    #[test]
    fn final_round_next_start_reactions_create_cleanup_round() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        let aki_id = loaded
            .world
            .entity_id_for_def("Actor_Aki")
            .expect("Aki should exist");
        loaded
            .world
            .entity_mut(aki_id)
            .expect("Aki should be mutable")
            .components
            .insert(
                "Tags".to_owned(),
                serde_json::json!({ "values": ["student", "classmate", "player"] }),
            );
        loaded.world.rebuild_indexes();

        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[pick("core.academics.study", "Subject_Math")],
        )?;

        assert!(resolution.errors.is_empty());
        assert!(resolution.rounds.len() >= 2);
        assert!(
            resolution
                .rounds
                .last()
                .expect("cleanup round should exist")
                .actor_results
                .is_empty()
        );
        assert!(
            resolution
                .rounds
                .last()
                .expect("cleanup round should exist")
                .reactions
                .iter()
                .any(|reaction| reaction.timing == ReactionTiming::NextRoundStart)
        );
        Ok(())
    }

    #[test]
    fn reaction_records_are_flattened_in_deterministic_order() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.self.rest", "Actor_Player"),
            ],
        )?;

        assert!(resolution.errors.is_empty());
        assert_eq!(
            resolution
                .reactions
                .iter()
                .map(|reaction| reaction.sequence)
                .collect::<Vec<_>>(),
            (1..=resolution.reactions.len()).collect::<Vec<_>>()
        );
        assert!(resolution.commands.iter().any(
            |command| matches!(command, Command::ModifyRelationshipField {
                    action_id,
                    ..
                } if action_id == "core.reaction.social_reciprocity")
        ));
        Ok(())
    }

    #[test]
    fn invalid_player_plan_prevents_week_resolution() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let error = loaded
            .resolve_week(
                "Actor_Player",
                &[pick("core.social.hang_out", "Subject_Math")],
            )
            .expect_err("invalid player plan should fail before resolution");

        assert!(matches!(
            error,
            WeekResolutionFailure::Schedule(WeeklyScheduleError::InvalidPlayerPlan { .. })
        ));
        Ok(())
    }

    #[test]
    fn npc_planning_errors_are_reported_by_week_schedule() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded
            .actions
            .get_mut("core.self.rest")
            .expect("rest action should exist")
            .ai_scoring = Some(serde_json::json!("bad"));

        let error = loaded
            .build_weekly_schedule("Actor_Player", &[pick("core.self.rest", "Actor_Player")])
            .expect_err("invalid NPC scoring should fail schedule construction");

        assert!(matches!(
            error,
            WeeklyScheduleError::NpcPlanning {
                source: NpcPlanningError::InvalidAiScoring { .. }
            }
        ));
        Ok(())
    }

    #[test]
    fn resolve_week_reports_effect_errors_without_committing_the_failed_round() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.bad_week_effect".to_owned(),
            ActionDefinition {
                action_id: "core.test.bad_week_effect".to_owned(),
                display_name: "Bad Week Effect".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "modifyComponentField",
                    vec![
                        ("entity", serde_json::json!("actor")),
                        ("component", serde_json::json!("StudentState")),
                        ("field", serde_json::json!("stress")),
                        ("delta", serde_json::json!("bad")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[pick("core.test.bad_week_effect", "Actor_Player")],
        )?;

        assert!(resolution.errors.iter().any(|error| matches!(
            error,
            ResolutionError::InvalidEffectDelta {
                action_id,
                ..
            } if action_id == "core.test.bad_week_effect"
        )));
        assert_eq!(resolution.rounds.len(), 1);
        assert!(resolution.rounds[0].changes.is_empty());
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "StudentState",
                "stress"
            ),
            Some(20)
        );
        assert_eq!(
            int_field(&resolution.resolved_game, "Actor_Aki", "Academics", "math"),
            Some(45)
        );
        Ok(())
    }

    #[test]
    fn same_location_travel_cost_is_zero() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan =
            loaded.build_weekly_plan("Actor_Player", &[pick("core.social.hang_out", "Actor_Aki")]);

        assert!(plan.is_valid);
        assert_eq!(plan.used, 1);
        assert_eq!(plan.entries[0].action_weekly_cost, 1);
        assert_eq!(plan.entries[0].travel_weekly_cost, 0);
        assert_eq!(plan.entries[0].total_weekly_cost, 1);
        let travel = plan.entries[0]
            .travel
            .as_ref()
            .expect("same-node travel estimate should exist");
        assert_eq!(travel.path, vec!["Zone_Homeroom1A"]);
        assert_eq!(travel.weekly_action_cost, 0);
        Ok(())
    }

    #[test]
    fn same_level_three_ancestor_travel_cost_is_zero() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(plan.is_valid);
        assert_eq!(plan.used, 1);
        assert_eq!(plan.remaining, 4);
        assert_eq!(plan.entries[0].action_weekly_cost, 1);
        assert_eq!(plan.entries[0].travel_weekly_cost, 0);
        assert_eq!(plan.entries[0].total_weekly_cost, 1);
        let travel = plan.entries[0]
            .travel
            .as_ref()
            .expect("library study should include travel");
        assert_eq!(travel.from_def_name, "Zone_Homeroom1A");
        assert_eq!(travel.to_def_name, "Zone_Library");
        assert_eq!(travel.path, vec!["Zone_Homeroom1A", "Zone_Library"]);
        Ok(())
    }

    #[test]
    fn different_level_two_ancestor_travel_adds_one_weekly_action() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        move_library_to_different_city(&mut loaded);

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(plan.is_valid);
        assert_eq!(plan.used, 2);
        assert_eq!(plan.remaining, 3);
        assert_eq!(plan.entries[0].action_weekly_cost, 1);
        assert_eq!(plan.entries[0].travel_weekly_cost, 1);
        assert_eq!(plan.entries[0].total_weekly_cost, 2);
        Ok(())
    }

    #[test]
    fn different_level_one_ancestor_travel_adds_two_weekly_actions() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        move_library_to_different_country(&mut loaded);

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(plan.is_valid);
        assert_eq!(plan.used, 3);
        assert_eq!(plan.remaining, 2);
        assert_eq!(plan.entries[0].action_weekly_cost, 1);
        assert_eq!(plan.entries[0].travel_weekly_cost, 2);
        assert_eq!(plan.entries[0].total_weekly_cost, 3);
        Ok(())
    }

    #[test]
    fn explicit_edge_weekly_actions_overrides_hierarchy_cost() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        set_connection_cost(&mut loaded, "Zone_Homeroom1A", "Library", 3);
        retain_single_exit(&mut loaded, "Zone_Homeroom1A", "Library");

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(plan.is_valid);
        assert_eq!(plan.used, 4);
        assert_eq!(plan.entries[0].travel_weekly_cost, 3);
        assert_eq!(plan.entries[0].total_weekly_cost, 4);
        Ok(())
    }

    #[test]
    fn missing_hierarchy_match_falls_back_to_default_edge_cost() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        remove_travel_scope(&mut loaded, "LocalArea_NorthbridgeCampus");

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(plan.is_valid);
        assert_eq!(plan.used, 2);
        assert_eq!(plan.entries[0].travel_weekly_cost, 1);
        assert_eq!(plan.entries[0].total_weekly_cost, 2);
        Ok(())
    }

    #[test]
    fn abstract_targets_do_not_require_travel() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Subject_Math")],
        );

        assert!(plan.is_valid);
        assert_eq!(plan.used, 1);
        assert_eq!(plan.entries[0].travel_weekly_cost, 0);
        assert!(plan.entries[0].travel.is_none());
        Ok(())
    }

    #[test]
    fn sequential_planning_updates_virtual_current_location() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[
                pick("core.academics.study", "Zone_Library"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.self.rest", "Actor_Player"),
            ],
        );

        assert!(plan.is_valid);
        assert_eq!(plan.used, 3);
        assert_eq!(plan.remaining, 2);
        assert_eq!(plan.entries[0].travel_weekly_cost, 0);
        assert_eq!(plan.entries[1].travel_weekly_cost, 0);
        assert_eq!(plan.entries[2].travel_weekly_cost, 0);
        assert_eq!(
            plan.entries[1]
                .travel
                .as_ref()
                .expect("return travel should exist")
                .path,
            vec!["Zone_Library", "Zone_Homeroom1A"]
        );
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_budget_exceeded() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let picks = vec![
            pick("core.self.rest", "Actor_Player"),
            pick("core.self.rest", "Actor_Player"),
            pick("core.self.rest", "Actor_Player"),
            pick("core.self.rest", "Actor_Player"),
            pick("core.self.rest", "Actor_Player"),
            pick("core.self.rest", "Actor_Player"),
        ];
        let plan = loaded.build_weekly_plan("Actor_Player", &picks);

        assert!(!plan.is_valid);
        assert_eq!(plan.used, 6);
        assert_eq!(plan.remaining, -1);
        assert_eq!(plan.entries.len(), 6);
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::BudgetExceeded { budget: 5, used: 6 }
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_budget_includes_travel_cost() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        move_library_to_different_city(&mut loaded);

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[
                pick("core.academics.study", "Zone_Library"),
                pick("core.social.hang_out", "Actor_Aki"),
                pick("core.academics.study", "Zone_Library"),
            ],
        );

        assert!(!plan.is_valid);
        assert_eq!(plan.used, 6);
        assert_eq!(plan.remaining, -1);
        assert_eq!(plan.entries.len(), 3);
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::BudgetExceeded { budget: 5, used: 6 }
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_no_travel_path() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        let homeroom_id = loaded
            .world
            .entity_id_for_def("Zone_Homeroom1A")
            .expect("homeroom should exist");
        loaded
            .world
            .entity_mut(homeroom_id)
            .expect("homeroom should be mutable")
            .components
            .shift_remove("Connections");

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::NoTravelPath {
                slot: 1,
                from_def_name,
                to_def_name,
            } if from_def_name == "Zone_Homeroom1A" && to_def_name == "Zone_Library"
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_local_only_blocked_travel() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        move_library_to_different_city(&mut loaded);
        loaded
            .actions
            .get_mut("core.academics.study")
            .expect("study action should exist")
            .travel_policy = Some("local_only".to_owned());

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::BlockedTravelPolicy {
                slot: 1,
                action_id,
                travel_policy,
                weekly_action_cost: 1,
                ..
            } if action_id == "core.academics.study" && travel_policy == "local_only"
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_cyclic_location_hierarchy() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        set_entity_location_parent(&mut loaded, "World_Earth", "LocalArea_NorthbridgeCampus");

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::InvalidTravelConfig { message }
                if message.contains("cycle")
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_missing_actor_travel_location() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        let player_id = loaded
            .world
            .entity_id_for_def("Actor_Player")
            .expect("player should exist");
        loaded
            .world
            .entity_mut(player_id)
            .expect("player should be mutable")
            .components
            .shift_remove("Location");

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::MissingActorLocation { actor_def_name }
                if actor_def_name == "Actor_Player"
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_unknown_runtime_travel_policy() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded
            .actions
            .get_mut("core.academics.study")
            .expect("study action should exist")
            .travel_policy = Some("missing_policy".to_owned());

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::UnknownTravelPolicy {
                slot: 1,
                action_id,
                travel_policy
            } if action_id == "core.academics.study" && travel_policy == "missing_policy"
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_invalid_runtime_travel_config() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        let travel_config = loaded
            .configs
            .get_mut("core.travel_rules")
            .expect("travel config should exist");
        travel_config
            .data
            .insert("policies".to_owned(), serde_json::json!("bad"));

        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.academics.study", "Zone_Library")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::InvalidTravelConfig { message }
                if message.contains("policies")
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_unknown_actor() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan = loaded.build_weekly_plan(
            "Actor_Missing",
            &[pick("core.social.hang_out", "Actor_Aki")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::UnknownActor { actor_def_name }
                if actor_def_name == "Actor_Missing"
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_unknown_target() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.social.hang_out", "Actor_Missing")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::UnknownTarget {
                slot: 1,
                target_def_name
            } if target_def_name == "Actor_Missing"
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_unknown_action() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan =
            loaded.build_weekly_plan("Actor_Player", &[pick("core.missing.action", "Actor_Aki")]);

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::UnknownAction {
                slot: 1,
                action_id
            } if action_id == "core.missing.action"
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_unavailable_action_target_pair() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let plan = loaded.build_weekly_plan(
            "Actor_Player",
            &[pick("core.social.hang_out", "Subject_Math")],
        );

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::UnavailableActionTarget {
                slot: 1,
                action_id,
                target_def_name,
                ..
            } if action_id == "core.social.hang_out" && target_def_name == "Subject_Math"
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_action_locked_by_requirements() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        remove_component(&mut loaded, "Actor_Aki", "Academics");
        let plan =
            loaded.build_weekly_plan("Actor_Aki", &[pick("core.academics.study", "Subject_Math")]);

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::UnavailableActionTarget {
                slot: 1,
                action_id,
                locked_reason: Some(reason),
                ..
            } if action_id == "core.academics.study" && reason.contains("Academics")
        )));
        Ok(())
    }

    #[test]
    fn weekly_plan_reports_invalid_or_missing_weekly_action_cost() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.bad_cost".to_owned(),
            ActionDefinition {
                action_id: "core.bad_cost".to_owned(),
                display_name: "Bad Cost".to_owned(),
                category: None,
                cost: serde_json::json!({ "energy": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: Vec::new(),
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let plan =
            loaded.build_weekly_plan("Actor_Player", &[pick("core.bad_cost", "Actor_Player")]);

        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        assert!(plan.errors.iter().any(|error| matches!(
            error,
            PlanValidationError::InvalidWeeklyActionCost {
                slot: 1,
                action_id
            } if action_id == "core.bad_cost"
        )));
        Ok(())
    }

    #[test]
    fn resolving_study_modifies_player_math() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.academics.study", "Subject_Math")],
            )
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "Academics",
                "math"
            ),
            Some(55)
        );
        Ok(())
    }

    #[test]
    fn resolving_rest_modifies_player_stress_and_energy() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan("Actor_Player", &[pick("core.self.rest", "Actor_Player")])
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "StudentState",
                "stress"
            ),
            Some(10)
        );
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "StudentState",
                "energy"
            ),
            Some(60)
        );
        Ok(())
    }

    #[test]
    fn resolving_hang_out_modifies_relationship() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan("Actor_Player", &[pick("core.social.hang_out", "Actor_Aki")])
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            relationship_field(
                &resolution.resolved_game,
                "Actor_Player",
                "Actor_Aki",
                "familiarity"
            ),
            Some(15)
        );
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "StudentState",
                "stress"
            ),
            Some(18)
        );
        Ok(())
    }

    #[test]
    fn resolving_plan_does_not_mutate_original_loaded_game() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[
                    pick("core.academics.study", "Subject_Math"),
                    pick("core.social.hang_out", "Actor_Aki"),
                    pick("core.self.rest", "Actor_Player"),
                ],
            )
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            int_field(&loaded, "Actor_Player", "Academics", "math"),
            Some(50)
        );
        assert_eq!(
            int_field(&loaded, "Actor_Player", "StudentState", "stress"),
            Some(20)
        );
        assert_eq!(
            relationship_field(&loaded, "Actor_Player", "Actor_Aki", "familiarity"),
            Some(10)
        );
        Ok(())
    }

    #[test]
    fn resolving_seed_actions_produces_rendered_weekly_text() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[
                    pick("core.academics.study", "Subject_Math"),
                    pick("core.social.hang_out", "Actor_Aki"),
                    pick("core.self.rest", "Actor_Player"),
                ],
            )
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(resolution.output_requests.len(), 3);
        assert_eq!(resolution.rendered_text.len(), 3);
        assert!(
            resolution
                .rendered_text
                .iter()
                .any(|rendered| rendered.template_id == "core.text.study"
                    && rendered.text.contains("Player")
                    && rendered.text.contains("Math"))
        );
        assert!(
            resolution
                .rendered_text
                .iter()
                .any(|rendered| rendered.template_id == "core.text.hang_out"
                    && rendered.text.contains("Aki"))
        );
        assert!(
            resolution
                .rendered_text
                .iter()
                .any(|rendered| rendered.template_id == "core.text.rest"
                    && rendered.text.contains("Player"))
        );
        Ok(())
    }

    #[test]
    fn resolving_seed_actions_emits_events_in_deterministic_order() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[
                    pick("core.academics.study", "Subject_Math"),
                    pick("core.social.hang_out", "Actor_Aki"),
                    pick("core.self.rest", "Actor_Player"),
                ],
            )
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(resolution.events.len(), 3);
        assert_eq!(resolution.events[0].sequence, 1);
        assert_eq!(resolution.events[0].event_type, "core.event.studied");
        assert_eq!(resolution.events[1].sequence, 2);
        assert_eq!(resolution.events[1].event_type, "core.event.socialized");
        assert_eq!(resolution.events[2].sequence, 3);
        assert_eq!(resolution.events[2].event_type, "core.event.rested");
        Ok(())
    }

    #[test]
    fn resolving_study_emits_studied_event() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.academics.study", "Subject_Math")],
            )
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(resolution.events.len(), 1);
        let event = &resolution.events[0];
        assert_eq!(event.event_type, "core.event.studied");
        assert_eq!(event.source, "Actor_Player");
        assert_eq!(event.target, "Subject_Math");
        assert_eq!(event.location, "Zone_Homeroom1A");
        assert_eq!(event.tags, vec!["academic"]);
        assert_eq!(event.payload, serde_json::json!({ "subject": "target" }));
        Ok(())
    }

    #[test]
    fn resolving_hang_out_emits_socialized_event() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan("Actor_Player", &[pick("core.social.hang_out", "Actor_Aki")])
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(resolution.events.len(), 1);
        let event = &resolution.events[0];
        assert_eq!(event.event_type, "core.event.socialized");
        assert_eq!(event.source, "Actor_Player");
        assert_eq!(event.target, "Actor_Aki");
        assert_eq!(event.location, "Zone_Homeroom1A");
        assert_eq!(event.tags, vec!["social", "relationship"]);
        assert_eq!(
            event.payload,
            serde_json::json!({ "interaction": "hang_out" })
        );
        Ok(())
    }

    #[test]
    fn resolving_rest_emits_rested_event() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let resolution = loaded
            .resolve_weekly_plan("Actor_Player", &[pick("core.self.rest", "Actor_Player")])
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(resolution.events.len(), 1);
        let event = &resolution.events[0];
        assert_eq!(event.event_type, "core.event.rested");
        assert_eq!(event.source, "Actor_Player");
        assert_eq!(event.target, "Actor_Player");
        assert_eq!(event.location, "Zone_Homeroom1A");
        assert_eq!(event.tags, vec!["personal", "recovery"]);
        assert_eq!(event.payload, serde_json::json!({ "recovery": true }));
        Ok(())
    }

    #[test]
    fn invalid_event_entity_ref_returns_resolution_error_without_mutating_original() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.bad_event_ref".to_owned(),
            ActionDefinition {
                action_id: "core.test.bad_event_ref".to_owned(),
                display_name: "Bad Event Ref".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "emitEvent",
                    vec![
                        ("eventType", serde_json::json!("core.event.rested")),
                        ("source", serde_json::json!("Actor_Missing")),
                        ("target", serde_json::json!("target")),
                        ("location", serde_json::json!("actor")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.bad_event_ref", "Actor_Player")],
            )
            .expect("valid plan should reach resolution");

        assert!(resolution.events.is_empty());
        assert!(resolution.errors.iter().any(|error| matches!(
            error,
            ResolutionError::UnknownEffectEntity { entity_ref, .. } if entity_ref == "Actor_Missing"
        )));
        assert_eq!(
            int_field(&loaded, "Actor_Player", "StudentState", "stress"),
            Some(20)
        );
        Ok(())
    }

    #[test]
    fn non_array_event_tags_return_resolution_error() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.bad_event_tags".to_owned(),
            ActionDefinition {
                action_id: "core.test.bad_event_tags".to_owned(),
                display_name: "Bad Event Tags".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "emitEvent",
                    vec![
                        ("eventType", serde_json::json!("core.event.rested")),
                        ("source", serde_json::json!("actor")),
                        ("target", serde_json::json!("target")),
                        ("location", serde_json::json!("actor")),
                        ("tags", serde_json::json!("bad")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.bad_event_tags", "Actor_Player")],
            )
            .expect("valid plan should reach resolution");

        assert!(resolution.events.is_empty());
        assert!(resolution.errors.iter().any(|error| matches!(
            error,
            ResolutionError::InvalidEffectData { effect_type, field, .. }
                if effect_type == "emitEvent" && field == "tags"
        )));
        Ok(())
    }

    #[test]
    fn grammar_renders_entity_names_and_pronouns() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.templates.insert(
            "core.text.pronoun_check".to_owned(),
            TemplateDefinition {
                template_id: "core.text.pronoun_check".to_owned(),
                display_name: "Pronoun Check".to_owned(),
                variants: vec![TemplateVariant {
                    variant_id: "only".to_owned(),
                    weight: 1,
                    text: "{actor.name} checked {actor.pronoun.possessiveAdjective} notes with {target.definiteName}, then reminded {actor.pronoun.reflexive} to breathe.".to_owned(),
                }],
            },
        );
        loaded.actions.insert(
            "core.test.pronoun_check".to_owned(),
            ActionDefinition {
                action_id: "core.test.pronoun_check".to_owned(),
                display_name: "Pronoun Check".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    any_tags: vec!["subject".to_owned()],
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "createOutputRequest",
                    vec![
                        ("templateID", serde_json::json!("core.text.pronoun_check")),
                        (
                            "bindings",
                            serde_json::json!({
                                "actor": "actor",
                                "target": "target"
                            }),
                        ),
                        ("audience", serde_json::json!("player")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.pronoun_check", "Subject_Math")],
            )
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            resolution.rendered_text[0].text,
            "Player checked their notes with Math, then reminded themselves to breathe."
        );
        Ok(())
    }

    #[test]
    fn create_output_request_resolves_actor_target_and_literal_bindings() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.templates.insert(
            "core.text.literal_binding".to_owned(),
            TemplateDefinition {
                template_id: "core.text.literal_binding".to_owned(),
                display_name: "Literal Binding".to_owned(),
                variants: vec![TemplateVariant {
                    variant_id: "only".to_owned(),
                    weight: 1,
                    text: "{actor.name} brought {target.name} back to {school.definiteName}."
                        .to_owned(),
                }],
            },
        );
        loaded.actions.insert(
            "core.test.literal_binding".to_owned(),
            ActionDefinition {
                action_id: "core.test.literal_binding".to_owned(),
                display_name: "Literal Binding".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    any_tags: vec!["subject".to_owned()],
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "createOutputRequest",
                    vec![
                        ("templateID", serde_json::json!("core.text.literal_binding")),
                        (
                            "bindings",
                            serde_json::json!({
                                "actor": "actor",
                                "target": "target",
                                "school": "School_NorthbridgeHigh"
                            }),
                        ),
                        ("audience", serde_json::json!("player")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.literal_binding", "Subject_Math")],
            )
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            resolution.output_requests[0].bindings["actor"],
            "Actor_Player"
        );
        assert_eq!(
            resolution.output_requests[0].bindings["target"],
            "Subject_Math"
        );
        assert_eq!(
            resolution.output_requests[0].bindings["school"],
            "School_NorthbridgeHigh"
        );
        assert_eq!(
            resolution.rendered_text[0].text,
            "Player brought Math back to Northbridge High."
        );
        Ok(())
    }

    #[test]
    fn missing_template_returns_resolution_error_without_mutating_original() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.missing_template".to_owned(),
            ActionDefinition {
                action_id: "core.test.missing_template".to_owned(),
                display_name: "Missing Template".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "createOutputRequest",
                    vec![
                        ("templateID", serde_json::json!("core.text.missing")),
                        (
                            "bindings",
                            serde_json::json!({
                                "actor": "actor"
                            }),
                        ),
                        ("audience", serde_json::json!("player")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.missing_template", "Actor_Player")],
            )
            .expect("valid plan should reach resolution");

        assert!(resolution.rendered_text.is_empty());
        assert!(resolution.errors.iter().any(|error| matches!(
            error,
            ResolutionError::MissingTemplate { template_id, .. } if template_id == "core.text.missing"
        )));
        assert_eq!(
            int_field(&loaded, "Actor_Player", "StudentState", "stress"),
            Some(20)
        );
        Ok(())
    }

    #[test]
    fn unsupported_placeholder_returns_resolution_error() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.templates.insert(
            "core.text.bad_placeholder".to_owned(),
            TemplateDefinition {
                template_id: "core.text.bad_placeholder".to_owned(),
                display_name: "Bad Placeholder".to_owned(),
                variants: vec![TemplateVariant {
                    variant_id: "only".to_owned(),
                    weight: 1,
                    text: "{actor.mood}".to_owned(),
                }],
            },
        );
        loaded.actions.insert(
            "core.test.bad_placeholder".to_owned(),
            ActionDefinition {
                action_id: "core.test.bad_placeholder".to_owned(),
                display_name: "Bad Placeholder".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "createOutputRequest",
                    vec![
                        ("templateID", serde_json::json!("core.text.bad_placeholder")),
                        (
                            "bindings",
                            serde_json::json!({
                                "actor": "actor"
                            }),
                        ),
                        ("audience", serde_json::json!("player")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.bad_placeholder", "Actor_Player")],
            )
            .expect("valid plan should reach resolution");

        assert!(resolution.errors.iter().any(|error| matches!(
            error,
            ResolutionError::UnsupportedPlaceholder { placeholder, .. } if placeholder == "actor.mood"
        )));
        Ok(())
    }

    #[test]
    fn unknown_template_binding_returns_resolution_error() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.templates.insert(
            "core.text.unknown_binding".to_owned(),
            TemplateDefinition {
                template_id: "core.text.unknown_binding".to_owned(),
                display_name: "Unknown Binding".to_owned(),
                variants: vec![TemplateVariant {
                    variant_id: "only".to_owned(),
                    weight: 1,
                    text: "{missing.name}".to_owned(),
                }],
            },
        );
        loaded.actions.insert(
            "core.test.unknown_binding".to_owned(),
            ActionDefinition {
                action_id: "core.test.unknown_binding".to_owned(),
                display_name: "Unknown Binding".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "createOutputRequest",
                    vec![
                        ("templateID", serde_json::json!("core.text.unknown_binding")),
                        (
                            "bindings",
                            serde_json::json!({
                                "actor": "actor"
                            }),
                        ),
                        ("audience", serde_json::json!("player")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.unknown_binding", "Actor_Player")],
            )
            .expect("valid plan should reach resolution");

        assert!(resolution.errors.iter().any(|error| matches!(
            error,
            ResolutionError::UnknownTemplateBinding { binding, .. } if binding == "missing"
        )));
        Ok(())
    }

    #[test]
    fn invalid_weekly_plan_does_not_resolve() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let result = loaded.resolve_weekly_plan(
            "Actor_Player",
            &[pick("core.social.hang_out", "Subject_Math")],
        );

        let plan = result.expect_err("invalid plan should return Err(plan)");
        assert!(!plan.is_valid);
        assert!(plan.entries.is_empty());
        Ok(())
    }

    #[test]
    fn resolving_effect_creates_missing_numeric_field_from_zero() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.focus".to_owned(),
            ActionDefinition {
                action_id: "core.test.focus".to_owned(),
                display_name: "Focus".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "modifyComponentField",
                    vec![
                        ("entity", serde_json::json!("actor")),
                        ("component", serde_json::json!("StudentState")),
                        ("field", serde_json::json!("focus")),
                        ("delta", serde_json::json!(4)),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan("Actor_Player", &[pick("core.test.focus", "Actor_Player")])
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "StudentState",
                "focus"
            ),
            Some(4)
        );
        Ok(())
    }

    #[test]
    fn resolving_missing_relationship_with_create_if_missing_creates_runtime_relationship()
    -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.relate_subject".to_owned(),
            ActionDefinition {
                action_id: "core.test.relate_subject".to_owned(),
                display_name: "Relate Subject".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    any_tags: vec!["subject".to_owned()],
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "modifyRelationshipField",
                    vec![
                        ("source", serde_json::json!("actor")),
                        ("target", serde_json::json!("target")),
                        ("field", serde_json::json!("interest")),
                        ("delta", serde_json::json!(3)),
                        ("createIfMissing", serde_json::json!(true)),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.relate_subject", "Subject_Math")],
            )
            .expect("valid plan should resolve");

        assert!(resolution.errors.is_empty());
        assert_eq!(
            relationship_field(
                &resolution.resolved_game,
                "Actor_Player",
                "Subject_Math",
                "interest"
            ),
            Some(3)
        );
        assert!(
            resolution
                .resolved_game
                .world
                .entities_with_component("Relationship")
                .iter()
                .any(|entity_id| {
                    resolution
                        .resolved_game
                        .world
                        .entity(*entity_id)
                        .is_some_and(|entity| {
                            entity.def_name == "Relationship_Actor_Player_Subject_Math"
                        })
                })
        );
        Ok(())
    }

    #[test]
    fn invalid_effect_data_returns_resolution_error_without_mutating_original() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.actions.insert(
            "core.test.bad_effect".to_owned(),
            ActionDefinition {
                action_id: "core.test.bad_effect".to_owned(),
                display_name: "Bad Effect".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "modifyComponentField",
                    vec![
                        ("entity", serde_json::json!("actor")),
                        ("component", serde_json::json!("StudentState")),
                        ("field", serde_json::json!("stress")),
                        ("delta", serde_json::json!("bad")),
                    ],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.test.bad_effect", "Actor_Player")],
            )
            .expect("valid plan should reach resolution");

        assert!(
            resolution
                .errors
                .iter()
                .any(|error| matches!(error, ResolutionError::InvalidEffectDelta { .. }))
        );
        assert_eq!(
            int_field(&loaded, "Actor_Player", "StudentState", "stress"),
            Some(20)
        );
        assert_eq!(
            int_field(
                &resolution.resolved_game,
                "Actor_Player",
                "StudentState",
                "stress"
            ),
            Some(20)
        );
        Ok(())
    }

    #[test]
    fn resolving_registered_wasm_effect_reports_unsupported_executor() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.effect_definitions.insert(
            "futureWasmEffect".to_owned(),
            EffectDefinition {
                effect_type: "futureWasmEffect".to_owned(),
                display_name: "Future Wasm Effect".to_owned(),
                executor: "wasm".to_owned(),
                schema: None,
                description: None,
                script: Some("Scripts/future_effect.wasm".to_owned()),
            },
        );
        loaded.actions.insert(
            "core.test.future".to_owned(),
            ActionDefinition {
                action_id: "core.test.future".to_owned(),
                display_name: "Future".to_owned(),
                category: None,
                cost: serde_json::json!({ "weeklyActions": 1 }),
                valid_target_query: TargetQuery {
                    target: Some("self".to_owned()),
                    ..TargetQuery::default()
                },
                travel_policy: None,
                requirements: Vec::new(),
                effects: vec![effect(
                    "futureWasmEffect",
                    vec![("payload", serde_json::json!(1))],
                )],
                knowledge_gate: None,
                ai_scoring: None,
            },
        );

        let resolution = loaded
            .resolve_weekly_plan("Actor_Player", &[pick("core.test.future", "Actor_Player")])
            .expect("valid plan should reach resolution");

        assert!(resolution.commands.is_empty());
        assert!(resolution.changes.is_empty());
        assert!(resolution.errors.iter().any(|error| matches!(
            error,
            ResolutionError::UnsupportedEffectExecutor {
                effect_type,
                executor,
                ..
            } if effect_type == "futureWasmEffect" && executor == "wasm"
        )));
        Ok(())
    }

    fn valid_test_root() -> Result<TestRoot> {
        let root = TestRoot::new()?;
        root.write(
            "Config/turn_economy.json",
            r#"{
                "id": "core.weekly_action_economy",
                "displayName": "weekly action economy",
                "defaultWeeklyActions": 5
            }"#,
        )?;
        root.write(
            "Components/description.json",
            r#"{
                "componentName": "Description",
                "storage": "native"
            }"#,
        )?;
        root.write(
            "Components/location.json",
            r#"{
                "componentName": "Location",
                "storage": "native"
            }"#,
        )?;
        root.write(
            "Defs/school.json",
            r#"{
                "defName": "School_NorthbridgeHigh",
                "components": {
                    "Description": { "name": "Northbridge High" }
                }
            }"#,
        )?;
        root.write(
            "Defs/homeroom.json",
            r#"{
                "defName": "Zone_Homeroom1A",
                "components": {
                    "Description": { "name": "Homeroom 1-A" },
                    "Location": { "parentID": "School_NorthbridgeHigh" }
                }
            }"#,
        )?;
        root.write(
            "Defs/player.json",
            r#"{
                "defName": "Actor_Player",
                "components": {
                    "Description": { "name": "Player" },
                    "Location": { "parentID": "Zone_Homeroom1A" }
                }
            }"#,
        )?;
        root.write(
            "Actions/rest.json",
            r#"{
                "actionID": "core.self.rest",
                "displayName": "Rest",
                "cost": { "weeklyActions": 1 },
                "validTargetQuery": { "target": "self" }
            }"#,
        )?;
        Ok(root)
    }

    fn load_bundled_seed_data() -> Result<LoadedGame> {
        let data_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../game/Core");
        load_core(data_root)
    }

    fn action_names(actions: Vec<ActionAffordance>) -> Vec<String> {
        actions
            .into_iter()
            .map(|action| action.display_name)
            .collect()
    }

    fn menu_entry(menu: &ActionMenu, action_id: &str) -> ActionMenuEntry {
        menu.entries
            .iter()
            .find(|entry| entry.action_id == action_id)
            .cloned()
            .unwrap_or_else(|| panic!("menu should include action {action_id}"))
    }

    fn pick(action_id: &str, target_def_name: &str) -> PlanPickInput {
        PlanPickInput {
            action_id: action_id.to_owned(),
            target_def_name: target_def_name.to_owned(),
        }
    }

    fn requirement(requirement_type: &str, pairs: Vec<(&str, Value)>) -> ActionRequirement {
        let mut data = IndexMap::new();
        for (key, value) in pairs {
            data.insert(key.to_owned(), value);
        }

        ActionRequirement {
            requirement_type: requirement_type.to_owned(),
            data,
        }
    }

    fn effect(effect_type: &str, pairs: Vec<(&str, Value)>) -> ActionEffect {
        let mut data = IndexMap::new();
        for (key, value) in pairs {
            data.insert(key.to_owned(), value);
        }

        ActionEffect {
            effect_type: effect_type.to_owned(),
            data,
        }
    }

    fn reaction_definition(
        reaction_id: &str,
        timing: &str,
        observer_scope: &str,
    ) -> ReactionDefinition {
        ReactionDefinition {
            reaction_id: reaction_id.to_owned(),
            display_name: reaction_id.to_owned(),
            trigger: ReactionTrigger::default(),
            timing: timing.to_owned(),
            observer_query: ReactionObserverQuery {
                scope: observer_scope.to_owned(),
                ..ReactionObserverQuery::default()
            },
            relationship_requirements: Vec::new(),
            effects: Vec::new(),
        }
    }

    fn event_record(
        sequence: usize,
        event_type: &str,
        action_id: &str,
        source: &str,
        target: &str,
        location: &str,
        tags: Vec<&str>,
    ) -> EventRecord {
        EventRecord {
            sequence,
            slot: sequence,
            action_id: action_id.to_owned(),
            event_type: event_type.to_owned(),
            source: source.to_owned(),
            target: target.to_owned(),
            location: location.to_owned(),
            tags: tags.into_iter().map(str::to_owned).collect(),
            payload: Value::Null,
        }
    }

    fn int_field(
        loaded: &LoadedGame,
        entity_def_name: &str,
        component: &str,
        field: &str,
    ) -> Option<i64> {
        loaded
            .world
            .entity_for_def(entity_def_name)?
            .components
            .get(component)?
            .get(field)?
            .as_i64()
    }

    fn int_field_u64(
        loaded: &LoadedGame,
        entity_def_name: &str,
        component: &str,
        field: &str,
    ) -> Option<u64> {
        loaded
            .world
            .entity_for_def(entity_def_name)?
            .components
            .get(component)?
            .get(field)?
            .as_u64()
    }

    fn relationship_field(
        loaded: &LoadedGame,
        source_def_name: &str,
        target_def_name: &str,
        field: &str,
    ) -> Option<i64> {
        loaded.world.entities.iter().find_map(|entity| {
            let relationship = entity.components.get("Relationship")?;
            let source_id = relationship.get("sourceID").and_then(Value::as_str)?;
            let target_id = relationship.get("targetID").and_then(Value::as_str)?;
            if source_id == source_def_name && target_id == target_def_name {
                relationship.get(field).and_then(Value::as_i64)
            } else {
                None
            }
        })
    }

    fn set_saved_connection_target(save: &mut SaveData, target_def_name: &str) {
        save.entities
            .iter_mut()
            .find(|entity| entity.def_name == "Zone_Library")
            .unwrap()
            .components
            .get_mut("Connections")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .get_mut("exits")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .get_mut("Homeroom")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("target".to_owned(), serde_json::json!(target_def_name));
    }

    fn move_library_to_different_city(loaded: &mut LoadedGame) {
        insert_scope_entity(loaded, "City_Rivergate", Some("Country_Fictional"), 2);
        insert_scope_entity(
            loaded,
            "LocalArea_RivergateCampus",
            Some("City_Rivergate"),
            3,
        );
        set_entity_location_parent(loaded, "Zone_Library", "LocalArea_RivergateCampus");
    }

    fn move_library_to_different_country(loaded: &mut LoadedGame) {
        insert_scope_entity(loaded, "Country_Elsewhere", Some("World_Earth"), 1);
        insert_scope_entity(loaded, "City_Elsewhere", Some("Country_Elsewhere"), 2);
        insert_scope_entity(
            loaded,
            "LocalArea_ElsewhereCampus",
            Some("City_Elsewhere"),
            3,
        );
        set_entity_location_parent(loaded, "Zone_Library", "LocalArea_ElsewhereCampus");
    }

    fn insert_scope_entity(
        loaded: &mut LoadedGame,
        def_name: &str,
        parent_def_name: Option<&str>,
        level: u64,
    ) {
        let id = EntityId(loaded.world.entities.len() as u64 + 1);
        let mut components = IndexMap::new();
        components.insert(
            "Description".to_owned(),
            serde_json::json!({
                "name": def_name,
                "pronouns": "it/it/its/its/itself"
            }),
        );
        if let Some(parent_def_name) = parent_def_name {
            components.insert(
                "Location".to_owned(),
                serde_json::json!({ "parentID": parent_def_name }),
            );
        }
        components.insert(
            "TravelScope".to_owned(),
            serde_json::json!({
                "level": level,
                "scopeType": "test_scope"
            }),
        );

        loaded.world.entities.push(RuntimeEntity {
            id,
            def_name: def_name.to_owned(),
            components,
        });
        loaded.world.rebuild_indexes();
    }

    fn set_entity_location_parent(
        loaded: &mut LoadedGame,
        entity_def_name: &str,
        parent_def_name: &str,
    ) {
        let entity_id = loaded
            .world
            .entity_id_for_def(entity_def_name)
            .unwrap_or_else(|| panic!("{entity_def_name} should exist"));
        let entity = loaded
            .world
            .entity_mut(entity_id)
            .unwrap_or_else(|| panic!("{entity_def_name} should be mutable"));
        let location = entity
            .components
            .entry("Location".to_owned())
            .or_insert_with(|| serde_json::json!({}));
        if !location.is_object() {
            *location = serde_json::json!({});
        }
        location
            .as_object_mut()
            .expect("Location should be an object")
            .insert("parentID".to_owned(), serde_json::json!(parent_def_name));
        loaded.world.rebuild_indexes();
    }

    fn remove_travel_scope(loaded: &mut LoadedGame, entity_def_name: &str) {
        let entity_id = loaded
            .world
            .entity_id_for_def(entity_def_name)
            .unwrap_or_else(|| panic!("{entity_def_name} should exist"));
        loaded
            .world
            .entity_mut(entity_id)
            .expect("entity should be mutable")
            .components
            .shift_remove("TravelScope");
        loaded.world.rebuild_indexes();
    }

    fn remove_component(loaded: &mut LoadedGame, entity_def_name: &str, component: &str) {
        let entity_id = loaded
            .world
            .entity_id_for_def(entity_def_name)
            .unwrap_or_else(|| panic!("{entity_def_name} should exist"));
        loaded
            .world
            .entity_mut(entity_id)
            .expect("entity should be mutable")
            .components
            .shift_remove(component);
        loaded.world.rebuild_indexes();
    }

    fn set_connection_cost(
        loaded: &mut LoadedGame,
        node_def_name: &str,
        exit_name: &str,
        weekly_actions: u64,
    ) {
        let node_id = loaded
            .world
            .entity_id_for_def(node_def_name)
            .unwrap_or_else(|| panic!("{node_def_name} should exist"));
        let exit = loaded
            .world
            .entity_mut(node_id)
            .and_then(|entity| entity.components.get_mut("Connections"))
            .and_then(|connections| connections.get_mut("exits"))
            .and_then(|exits| exits.get_mut(exit_name))
            .and_then(Value::as_object_mut)
            .unwrap_or_else(|| panic!("{node_def_name}.{exit_name} should be an object exit"));
        exit.insert(
            "weeklyActions".to_owned(),
            serde_json::json!(weekly_actions),
        );
    }

    fn retain_single_exit(loaded: &mut LoadedGame, node_def_name: &str, exit_name: &str) {
        let node_id = loaded
            .world
            .entity_id_for_def(node_def_name)
            .unwrap_or_else(|| panic!("{node_def_name} should exist"));
        let exits = loaded
            .world
            .entity_mut(node_id)
            .and_then(|entity| entity.components.get_mut("Connections"))
            .and_then(|connections| connections.get_mut("exits"))
            .and_then(Value::as_object_mut)
            .unwrap_or_else(|| panic!("{node_def_name}.Connections.exits should be an object"));
        let retained = exits
            .get(exit_name)
            .cloned()
            .unwrap_or_else(|| panic!("{node_def_name}.{exit_name} should exist"));
        exits.clear();
        exits.insert(exit_name.to_owned(), retained);
    }
}
