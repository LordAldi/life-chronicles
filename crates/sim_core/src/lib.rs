use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use indexmap::IndexMap;
use rayon::prelude::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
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
    #[error("invalid simulation detail config: {message}")]
    InvalidSimulationDetailConfig { message: String },
    #[error("invalid calendar config: {message}")]
    InvalidCalendarConfig { message: String },
    #[error("invalid UI token config: {message}")]
    InvalidUiTokenConfig { message: String },
    #[error("invalid SimulationDetail on entity `{def_name}`: {message}")]
    InvalidSimulationDetail { def_name: String, message: String },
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
    #[error("rumor propagation rule `{rule_id}` references unknown event type `{event_type}`")]
    RumorPropagationUnknownEventType { rule_id: String, event_type: String },
    #[error(
        "rumor propagation rule `{rule_id}` references unknown knowledge topic `{knowledge_id}`"
    )]
    RumorPropagationUnknownKnowledge {
        rule_id: String,
        knowledge_id: String,
    },
    #[error("rumor propagation rule `{rule_id}` uses invalid recipient scope `{scope}`")]
    RumorPropagationInvalidScope { rule_id: String, scope: String },
    #[error("rumor propagation rule `{rule_id}` has invalid cap: {message}")]
    RumorPropagationInvalidCap { rule_id: String, message: String },
    #[error("rumor propagation rule `{rule_id}` has invalid trigger timing `{timing}`")]
    RumorPropagationInvalidTiming { rule_id: String, timing: String },
    #[error("rumor propagation rule `{rule_id}` has invalid relationship effect: {message}")]
    RumorPropagationInvalidRelationshipEffect { rule_id: String, message: String },
    #[error("aggregate update rule `{rule_id}` uses invalid timing `{timing}`")]
    AggregateUpdateInvalidTiming { rule_id: String, timing: String },
    #[error("aggregate update rule `{rule_id}` has invalid tier: {message}")]
    AggregateUpdateInvalidTier { rule_id: String, message: String },
    #[error("aggregate update rule `{rule_id}` has invalid target query: {message}")]
    AggregateUpdateInvalidTargetQuery { rule_id: String, message: String },
    #[error("aggregate update rule `{rule_id}` references unknown event type `{event_type}`")]
    AggregateUpdateUnknownEventType { rule_id: String, event_type: String },
    #[error("aggregate update rule `{rule_id}` uses unregistered effect type `{effect_type}`")]
    AggregateUpdateUnregisteredEffect {
        rule_id: String,
        effect_type: String,
    },
    #[error("aggregate update rule `{rule_id}` uses unsupported effect `{effect_type}`")]
    AggregateUpdateUnsupportedEffect {
        rule_id: String,
        effect_type: String,
    },
    #[error("aggregate update rule `{rule_id}` has invalid effect data: {message}")]
    AggregateUpdateInvalidEffect { rule_id: String, message: String },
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
    #[error("goal `{goal_id}` has invalid data: {message}")]
    InvalidGoal { goal_id: String, message: String },
    #[error("goal `{goal_id}` references unknown entity `{entity_def_name}`")]
    GoalUnknownEntity {
        goal_id: String,
        entity_def_name: String,
    },
    #[error("goal `{goal_id}` references unknown action `{action_id}`")]
    GoalUnknownAction { goal_id: String, action_id: String },
    #[error("goal `{goal_id}` references unknown knowledge topic `{knowledge_id}`")]
    GoalUnknownKnowledge {
        goal_id: String,
        knowledge_id: String,
    },
    #[error("action `{action_id}` has invalid npcCandidateProvider: {message}")]
    InvalidNpcCandidateProvider { action_id: String, message: String },
    #[error(
        "action `{action_id}` npcCandidateProvider references unknown target `{target_def_name}`"
    )]
    NpcCandidateUnknownFixedTarget {
        action_id: String,
        target_def_name: String,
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

#[derive(Debug, Error)]
pub enum GenerationError {
    #[error("generation root does not exist: {path}")]
    DataRootMissing { path: String },
    #[error("duplicate {kind} `{id}` in {new_path} (first seen in {first_path})")]
    Duplicate {
        kind: &'static str,
        id: String,
        first_path: String,
        new_path: String,
    },
    #[error("invalid generation data in `{id}`: {message}")]
    Invalid { id: String, message: String },
    #[error("unknown world generation profile `{profile_id}`")]
    UnknownProfile { profile_id: String },
    #[error("world generation profile `{profile_id}` requires unknown anchor `{def_name}`")]
    UnknownRequiredAnchor {
        profile_id: String,
        def_name: String,
    },
    #[error("world generation profile `{profile_id}` requires unknown recipe `{recipe_id}`")]
    UnknownRequiredRecipe {
        profile_id: String,
        recipe_id: String,
    },
    #[error("required recipe `{recipe_id}` could not run: {reason}")]
    RequiredRecipeSkipped { recipe_id: String, reason: String },
    #[error("generation failed: {message}")]
    Failed { message: String },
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

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDefinition {
    #[serde(rename = "goalID")]
    pub goal_id: String,
    pub display_name: String,
    pub kind: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    #[serde(default)]
    pub priority: i64,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub related_entities: Vec<String>,
    #[serde(default)]
    pub suggested_actions: Vec<String>,
    #[serde(default)]
    pub recommended_actions: Vec<GoalRecommendedActionDefinition>,
    #[serde(default)]
    pub deadline: Option<GoalDeadlineDefinition>,
    #[serde(default)]
    pub deadline_consequence: Option<GoalDeadlineConsequenceDefinition>,
    #[serde(default)]
    pub knowledge_gate: Option<String>,
    #[serde(default)]
    pub completion_knowledge: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalRecommendedActionDefinition {
    #[serde(rename = "actionID")]
    pub action_id: String,
    pub target_def_name: String,
    pub reason: String,
    #[serde(default)]
    pub priority: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDeadlineDefinition {
    pub due_week: u64,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default = "default_goal_warning_weeks")]
    pub warning_weeks: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDeadlineConsequenceDefinition {
    pub summary: String,
    #[serde(default)]
    pub timing: GoalDeadlineConsequenceTiming,
    #[serde(default)]
    pub primary_entity: Option<String>,
    #[serde(default)]
    pub effects: Vec<ActionEffect>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDeadlineConsequenceTiming {
    #[serde(default = "default_goal_consequence_timing_mode")]
    pub mode: String,
    #[serde(default)]
    pub delay_weeks: u64,
}

impl Default for GoalDeadlineConsequenceTiming {
    fn default() -> Self {
        Self {
            mode: default_goal_consequence_timing_mode(),
            delay_weeks: 0,
        }
    }
}

fn default_goal_warning_weeks() -> u64 {
    1
}

fn default_goal_consequence_timing_mode() -> String {
    "immediate".to_owned()
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorPropagationRuleDefinition {
    #[serde(rename = "ruleID")]
    pub rule_id: String,
    pub display_name: String,
    #[serde(default)]
    pub trigger: RumorPropagationTrigger,
    #[serde(default)]
    pub recipient_query: RumorRecipientQuery,
    #[serde(default)]
    pub scoring: RumorPropagationScoring,
    #[serde(default)]
    pub knowledge_effect: RumorKnowledgeEffect,
    #[serde(default)]
    pub rumor_effect: RumorEffect,
    #[serde(default)]
    pub relationship_effects: Vec<RumorRelationshipEffect>,
    #[serde(default)]
    pub output: RumorPropagationOutput,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorPropagationTrigger {
    #[serde(default = "default_rumor_propagation_timing")]
    pub timing: String,
    #[serde(default)]
    pub event_types: Vec<String>,
    #[serde(default)]
    pub action_ids: Vec<String>,
    #[serde(default)]
    pub all_tags: Vec<String>,
    #[serde(default)]
    pub any_tags: Vec<String>,
}

impl Default for RumorPropagationTrigger {
    fn default() -> Self {
        Self {
            timing: default_rumor_propagation_timing(),
            event_types: Vec::new(),
            action_ids: Vec::new(),
            all_tags: Vec::new(),
            any_tags: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorRecipientQuery {
    #[serde(default = "default_rumor_recipient_scope")]
    pub scope: String,
    #[serde(default)]
    pub anchor: Option<String>,
    #[serde(default)]
    pub relationship_direction: Option<String>,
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
    #[serde(default = "default_true")]
    pub only_missing_knowledge: bool,
    #[serde(default)]
    pub max_recipients_per_event: Option<usize>,
    #[serde(default)]
    pub max_recipients_per_week: Option<usize>,
}

impl Default for RumorRecipientQuery {
    fn default() -> Self {
        Self {
            scope: default_rumor_recipient_scope(),
            anchor: None,
            relationship_direction: None,
            all_tags: Vec::new(),
            any_tags: Vec::new(),
            all_components: Vec::new(),
            exclude_source: false,
            exclude_target: false,
            only_missing_knowledge: true,
            max_recipients_per_event: None,
            max_recipients_per_week: None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorPropagationScoring {
    #[serde(default)]
    pub base_score: i64,
    #[serde(default)]
    pub rumor_heat_weight: i64,
    #[serde(default)]
    pub rumor_credibility_weight: i64,
    #[serde(default)]
    pub same_location_score: i64,
    #[serde(default)]
    pub club_overlap_score: i64,
    #[serde(default)]
    pub relationship_field_scores: IndexMap<String, i64>,
    #[serde(default)]
    pub social_field_scores: IndexMap<String, i64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorKnowledgeEffect {
    #[serde(default)]
    pub knowledge_id: Option<String>,
    #[serde(default = "default_one_i64")]
    pub knowledge_delta: i64,
    #[serde(default = "default_one_i64")]
    pub max_knowledge_value: i64,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorEffect {
    #[serde(default)]
    pub heat_delta_on_transfer: i64,
    #[serde(default)]
    pub weekly_decay_delta: i64,
    #[serde(default)]
    pub min_heat: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorRelationshipEffect {
    pub source: String,
    pub target: String,
    pub field: String,
    pub delta: i64,
    #[serde(default)]
    pub create_if_missing: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorPropagationOutput {
    #[serde(default)]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateUpdateRuleDefinition {
    #[serde(rename = "ruleID")]
    pub rule_id: String,
    pub display_name: String,
    #[serde(default = "default_aggregate_update_timing")]
    pub timing: String,
    #[serde(default)]
    pub target_query: AggregateTargetQuery,
    #[serde(default)]
    pub detail_tiers: Vec<u8>,
    #[serde(default)]
    pub include_planned_actors: bool,
    #[serde(default)]
    pub conditions: Vec<AggregateCondition>,
    #[serde(default)]
    pub effects: Vec<ActionEffect>,
    #[serde(default)]
    pub event: Option<AggregateEventTemplate>,
    #[serde(default)]
    pub output: AggregateOutput,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateTargetQuery {
    #[serde(default)]
    pub kinds: Vec<String>,
    #[serde(default)]
    pub all_tags: Vec<String>,
    #[serde(default)]
    pub any_tags: Vec<String>,
    #[serde(default)]
    pub all_components: Vec<String>,
    #[serde(default)]
    pub population_groups: bool,
    #[serde(default)]
    pub named_actors: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateCondition {
    #[serde(rename = "type", default)]
    pub condition_type: String,
    #[serde(default)]
    pub component: Option<String>,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub min: Option<i64>,
    #[serde(default)]
    pub max: Option<i64>,
    #[serde(default)]
    pub tag: Option<String>,
    #[serde(default)]
    pub event_types: Vec<String>,
    #[serde(default)]
    pub event_tags: Vec<String>,
    #[serde(default)]
    pub min_count: Option<usize>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateEventTemplate {
    #[serde(rename = "eventType")]
    pub event_type: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub payload: Value,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AggregateOutput {
    #[serde(default)]
    pub message: Option<String>,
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
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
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
pub struct NamePoolDefinition {
    #[serde(rename = "poolID")]
    pub pool_id: String,
    pub name_type: String,
    #[serde(default)]
    pub entries: Vec<NameEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NameEntry {
    pub id: String,
    pub value: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_generation_weight")]
    pub weight: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorldGenerationProfile {
    #[serde(rename = "profileID")]
    pub profile_id: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    #[serde(default)]
    pub budgets: IndexMap<String, usize>,
    #[serde(default)]
    pub required_anchors: Vec<String>,
    #[serde(default)]
    pub required_recipes: Vec<String>,
    #[serde(default)]
    pub default_name_tags: Vec<String>,
    #[serde(default)]
    pub scale: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartProfileDefinition {
    #[serde(rename = "profileID")]
    pub profile_id: String,
    pub display_name: String,
    pub kind: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    #[serde(default)]
    pub default_actor_def_name: Option<String>,
    #[serde(default)]
    pub load_data_root: Option<String>,
    #[serde(default)]
    pub generation_profile_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationRecipe {
    #[serde(rename = "recipeID")]
    pub recipe_id: String,
    pub kind: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub count: GenerationCount,
    #[serde(default)]
    pub conditions: GenerationCondition,
    #[serde(default)]
    pub placement: GenerationPlacement,
    #[serde(default)]
    pub def_name_template: Option<String>,
    #[serde(default)]
    pub components: IndexMap<String, Value>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationCount {
    #[serde(default)]
    pub fixed: Option<usize>,
    #[serde(default)]
    pub fill_budget: Option<String>,
    #[serde(default)]
    pub min: Option<usize>,
    #[serde(default)]
    pub max: Option<usize>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationCondition {
    #[serde(default)]
    pub requires_entity: Vec<String>,
    #[serde(default)]
    pub requires_any_entity_with_tags: Vec<String>,
    #[serde(default)]
    pub requires_ancestor_tags: Vec<String>,
    #[serde(default)]
    pub forbids_ancestor_tags: Vec<String>,
    #[serde(default)]
    pub requires_population_at_least: Option<usize>,
    #[serde(default)]
    pub unique: bool,
    #[serde(default)]
    pub max_per_parent: Option<usize>,
    #[serde(default)]
    pub chance: Option<f64>,
    #[serde(default)]
    pub min_profile_scale: Option<usize>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationPlacement {
    #[serde(default)]
    pub parent_def_name: Option<String>,
    #[serde(default)]
    pub parent_query: Option<GenerationEntityQuery>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationEntityQuery {
    #[serde(default)]
    pub all_tags: Vec<String>,
    #[serde(default)]
    pub any_tags: Vec<String>,
    #[serde(default)]
    pub all_components: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationCatalog {
    pub name_pools: IndexMap<String, NamePoolDefinition>,
    pub profiles: IndexMap<String, WorldGenerationProfile>,
    pub recipes: IndexMap<String, GenerationRecipe>,
}

impl GenerationCatalog {
    pub fn catalog_view(&self) -> GenerationCatalogView {
        GenerationCatalogView {
            name_pool_count: self.name_pools.len(),
            profile_count: self.profiles.len(),
            recipe_count: self.recipes.len(),
            profiles: self
                .profiles
                .values()
                .map(|profile| GenerationProfileSummaryView {
                    profile_id: profile.profile_id.clone(),
                    display_name: profile.display_name.clone(),
                    presentation: profile.presentation.clone(),
                    scale: profile.scale,
                    budgets: profile.budgets.clone(),
                    required_anchors: profile.required_anchors.clone(),
                    required_recipes: profile.required_recipes.clone(),
                    default_name_tags: profile.default_name_tags.clone(),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationCatalogView {
    pub name_pool_count: usize,
    pub profile_count: usize,
    pub recipe_count: usize,
    pub profiles: Vec<GenerationProfileSummaryView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationProfileSummaryView {
    pub profile_id: String,
    pub display_name: String,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    pub scale: Option<usize>,
    pub budgets: IndexMap<String, usize>,
    pub required_anchors: Vec<String>,
    pub required_recipes: Vec<String>,
    pub default_name_tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartProfileCatalogView {
    pub profiles: Vec<StartProfileView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartProfileView {
    pub profile_id: String,
    pub display_name: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_actor_def_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub load_data_root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation_profile_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generation_profile: Option<GenerationProfileSummaryView>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedWorld {
    pub game: LoadedGame,
    pub report: GenerationReport,
}

impl GeneratedWorld {
    pub fn into_loaded_game(self) -> LoadedGame {
        self.game
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationReport {
    pub seed: String,
    pub profile_id: String,
    pub profile_display_name: String,
    #[serde(default)]
    pub created_counts: IndexMap<String, usize>,
    #[serde(default)]
    pub created_entities: Vec<GeneratedEntityReference>,
    #[serde(default)]
    pub skipped_recipes: Vec<GenerationSkippedRecipe>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GenerateWorldProgressPhase {
    Queued,
    LoadingCatalog,
    LoadingCore,
    ValidatingProfile,
    GeneratingRecipes,
    Saving,
    Finalizing,
}

#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateWorldProgress {
    pub phase: GenerateWorldProgressPhase,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
}

impl GenerateWorldProgress {
    pub fn new(phase: GenerateWorldProgressPhase, message: impl Into<String>) -> Self {
        Self {
            phase,
            message: message.into(),
            current: None,
            total: None,
        }
    }

    pub fn with_position(
        phase: GenerateWorldProgressPhase,
        message: impl Into<String>,
        current: usize,
        total: usize,
    ) -> Self {
        Self {
            phase,
            message: message.into(),
            current: Some(current),
            total: Some(total),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedEntityReference {
    pub def_name: String,
    pub kind: String,
    pub recipe_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerationSkippedRecipe {
    pub recipe_id: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateWorldRequest {
    pub profile_id: String,
    pub seed: String,
    #[serde(default)]
    pub save_path: Option<String>,
    #[serde(default)]
    pub data_root: Option<String>,
    #[serde(default)]
    pub generation_mod_roots: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionDefinition {
    #[serde(rename = "actionID")]
    pub action_id: String,
    pub display_name: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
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
    #[serde(default)]
    pub npc_candidate_provider: Option<NpcCandidateProvider>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NpcCandidateProvider {
    #[serde(default)]
    pub sources: Vec<NpcCandidateProviderSource>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NpcCandidateProviderSource {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub fixed_def_names: Vec<String>,
    #[serde(default)]
    pub all_tags: Vec<String>,
    #[serde(default)]
    pub any_tags: Vec<String>,
    #[serde(default)]
    pub all_components: Vec<String>,
    #[serde(default)]
    pub max_candidates: Option<usize>,
    #[serde(default)]
    pub max_weekly_travel_actions: Option<u64>,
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
    pub presentation: UiPresentation,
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
    pub rumor_propagation: Vec<SummaryItemView>,
    pub aggregate_updates: Vec<SummaryItemView>,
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
pub struct KnownRumorView {
    pub knowledge_id: String,
    pub display_name: String,
    pub rumor: EntityReferenceView,
    pub subject: Option<EntityReferenceView>,
    pub location: Option<EntityReferenceView>,
    pub heat: Option<i64>,
    pub credibility: Option<i64>,
    pub summary: Option<String>,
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
pub struct RumorPanelRequest {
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
    pub active_only: bool,
    #[serde(default)]
    pub actor_context: Option<String>,
    #[serde(default)]
    pub picks: Vec<PlanPickInput>,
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

#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ResolveWeekProgressPhase {
    Queued,
    ValidatingPlan,
    SelectingSimulationDetail,
    PlanningNpcs,
    ResolvingRound,
    Finalizing,
}

#[derive(Debug, Clone, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveWeekProgress {
    pub phase: ResolveWeekProgressPhase,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<usize>,
}

impl ResolveWeekProgress {
    pub fn new(phase: ResolveWeekProgressPhase, message: impl Into<String>) -> Self {
        Self {
            phase,
            message: message.into(),
            current: None,
            total: None,
        }
    }

    pub fn with_position(
        phase: ResolveWeekProgressPhase,
        message: impl Into<String>,
        current: usize,
        total: usize,
    ) -> Self {
        Self {
            phase,
            message: message.into(),
            current: Some(current),
            total: Some(total),
        }
    }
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
    pub calendar: CalendarClockView,
    pub configs: Vec<SummaryItemView>,
    pub components: Vec<SummaryItemView>,
    pub effects: Vec<SummaryItemView>,
    pub events: Vec<SummaryItemView>,
    pub requirements: Vec<SummaryItemView>,
    pub templates: Vec<SummaryItemView>,
    pub reactions: Vec<SummaryItemView>,
    pub knowledge: Vec<SummaryItemView>,
    pub rumor_propagation: Vec<SummaryItemView>,
    pub aggregate_updates: Vec<SummaryItemView>,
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
pub struct RumorPanelView {
    pub actor: EntityReferenceView,
    pub known_rumors: Vec<KnownRumorView>,
    pub known_count: usize,
    pub unknown_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiEntityLinkView {
    pub def_name: String,
    pub display_name: String,
    pub kind: String,
    pub tags: Vec<String>,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
}

#[derive(Debug, Clone, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiPresentation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sort_priority: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_subtitle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tagline: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub details: Vec<String>,
}

impl UiPresentation {
    fn is_empty(&self) -> bool {
        self.tone.is_none()
            && self.icon.is_none()
            && self.short_label.is_none()
            && self.category_label.is_none()
            && self.sort_priority.is_none()
            && self.page_subtitle.is_none()
            && self.tagline.is_none()
            && self.details.is_empty()
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum UiTone {
    Neutral,
    Good,
    Warning,
    Bad,
    Story,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceChipView {
    pub id: String,
    pub label: String,
    pub value: String,
    pub tone: UiTone,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeChipView {
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<String>,
    pub tone: UiTone,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionSignalView {
    pub id: String,
    pub label: String,
    pub value: i64,
    pub display_value: String,
    pub kind: String,
    pub tone: String,
    pub token: UiTokenView,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiActionCardView {
    pub action_id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub target: UiEntityLinkView,
    pub cost: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    pub is_available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub locked_reason: Option<String>,
    pub planned_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recommendation_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub signals: Vec<ActionSignalView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalHookView {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub kind: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    pub priority: i64,
    pub links: Vec<UiEntityLinkView>,
    pub actions: Vec<UiActionCardView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deadline: Option<GoalDeadlineView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub consequence: Option<GoalConsequenceView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDeadlineView {
    pub due_week: u64,
    pub weeks_remaining: i64,
    pub label: String,
    pub state: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalConsequenceView {
    pub summary: String,
    pub timing_label: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayViewRequest {
    pub actor_def_name: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityBoardViewRequest {
    pub actor_def_name: String,
    #[serde(default)]
    pub picks: Vec<PlanPickInput>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityPageViewRequest {
    pub actor_def_name: String,
    pub entity_def_name: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekPlanViewRequest {
    pub actor_def_name: String,
    #[serde(default)]
    pub picks: Vec<PlanPickInput>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryFeedViewRequest {
    pub actor_def_name: String,
    #[serde(default)]
    pub cursor: Option<String>,
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDirectoryViewRequest {
    pub actor_def_name: String,
    #[serde(default)]
    pub query: Option<String>,
    #[serde(default)]
    pub filter: String,
    #[serde(default)]
    pub cursor: Option<String>,
    #[serde(default)]
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryFacetView {
    pub id: String,
    pub label: String,
    pub count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerDirectoryView {
    pub actor: UiEntityLinkView,
    pub filter: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<String>,
    pub entries: Vec<EntityDirectoryEntryView>,
    pub total_count: usize,
    pub has_more: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
    pub facets: Vec<DirectoryFacetView>,
    pub spotlight: Vec<EntityDirectoryEntryView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodaySceneView {
    pub title: String,
    pub body: Vec<String>,
    pub links: Vec<UiEntityLinkView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayView {
    pub actor: UiEntityLinkView,
    pub clock: SaveClock,
    pub calendar: CalendarClockView,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<UiEntityLinkView>,
    pub resources: Vec<ResourceChipView>,
    pub scene: TodaySceneView,
    pub goals: Vec<GoalHookView>,
    pub choices: Vec<UiActionCardView>,
    pub recent_changes: Vec<ChangeChipView>,
    pub suggestions: Vec<UiActionCardView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiBudgetView {
    pub total: u64,
    pub used: u64,
    pub remaining: i64,
    pub is_valid: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiErrorView {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityCategoryView {
    pub id: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    pub actions: Vec<UiActionCardView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityBoardView {
    pub actor: UiEntityLinkView,
    pub calendar: CalendarClockView,
    pub budget: UiBudgetView,
    pub goals: Vec<GoalHookView>,
    pub categories: Vec<ActivityCategoryView>,
    pub suggested: Vec<UiActionCardView>,
    pub errors: Vec<UiErrorView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiTokenView {
    pub id: String,
    pub label: String,
    pub tone: String,
    pub color: String,
    pub icon: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UiTokenDefinition {
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub tone: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityPageHeaderView {
    pub entity: UiEntityLinkView,
    pub title: String,
    #[serde(default, skip_serializing_if = "UiPresentation::is_empty")]
    pub presentation: UiPresentation,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<UiEntityLinkView>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelValueView {
    pub label: String,
    pub value: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipSummaryView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trust: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub familiarity: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub respect: Option<i64>,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StatSignalView {
    pub id: String,
    pub label: String,
    pub value: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    pub tone: String,
    pub token: UiTokenView,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TraitSignalView {
    pub id: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub tone: String,
    pub token: UiTokenView,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipSignalView {
    pub id: String,
    pub label: String,
    pub value: i64,
    pub direction: String,
    pub tone: String,
    pub token: UiTokenView,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityActionGroupView {
    pub id: String,
    pub title: String,
    pub summary: String,
    pub tone: String,
    pub actions: Vec<UiActionCardView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonPageSectionView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relationship: Option<RelationshipSummaryView>,
    pub known_facts: Vec<LabelValueView>,
    pub memories: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_situation: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacePageSectionView {
    pub people_here: Vec<UiEntityLinkView>,
    pub activities: Vec<UiActionCardView>,
    pub local_hooks: Vec<String>,
    pub connected_places: Vec<UiEntityLinkView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorPageSectionView {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heat: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credibility: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<UiEntityLinkView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<UiEntityLinkView>,
    pub recent_spread: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupPageSectionView {
    pub members: Vec<UiEntityLinkView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_focus: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubjectPageSectionView {
    pub progress: Vec<LabelValueView>,
    pub related_people: Vec<UiEntityLinkView>,
    pub study_actions: Vec<UiActionCardView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenericPageSectionView {
    pub facts: Vec<LabelValueView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityPageView {
    pub page_kind: String,
    pub header: EntityPageHeaderView,
    pub summary: Vec<String>,
    pub primary_actions: Vec<UiActionCardView>,
    pub action_groups: Vec<EntityActionGroupView>,
    pub stats: Vec<StatSignalView>,
    pub traits: Vec<TraitSignalView>,
    pub relationship_signals: Vec<RelationshipSignalView>,
    pub goals: Vec<GoalHookView>,
    pub actions: Vec<UiActionCardView>,
    pub related: Vec<UiEntityLinkView>,
    pub debug_available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<PersonPageSectionView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<PlacePageSectionView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rumor: Option<RumorPageSectionView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<GroupPageSectionView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subject: Option<SubjectPageSectionView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generic: Option<GenericPageSectionView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekPlanSlotView {
    pub slot: usize,
    pub title: String,
    pub target: UiEntityLinkView,
    pub cost: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_consequence: Option<String>,
    pub travel: Vec<UiEntityLinkView>,
    pub is_valid: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekPlanView {
    pub actor: UiEntityLinkView,
    pub calendar: CalendarClockView,
    pub budget: UiBudgetView,
    pub slots: Vec<WeekPlanSlotView>,
    pub errors: Vec<UiErrorView>,
    pub can_resolve: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryFeedItemView {
    pub id: String,
    pub title: String,
    pub body: Vec<String>,
    pub links: Vec<UiEntityLinkView>,
    pub changes: Vec<ChangeChipView>,
    pub actions: Vec<UiActionCardView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StoryFeedView {
    pub actor: UiEntityLinkView,
    pub calendar: CalendarClockView,
    pub items: Vec<StoryFeedItemView>,
    pub goals: Vec<GoalHookView>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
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
    pub provider_diagnostics: Vec<NpcCandidateProviderDiagnostic>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationDetailReport {
    pub player: EntityReferenceView,
    pub npc_count: usize,
    pub planned_npc_count: usize,
    pub tier_counts: IndexMap<String, usize>,
    pub assignments: Vec<SimulationDetailAssignment>,
    pub estimated_candidate_workload: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationDetailAssignment {
    pub actor: EntityReferenceView,
    pub tier: u8,
    pub is_planned: bool,
    pub score: i64,
    pub reasons: Vec<SimulationDetailReason>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationDetailReason {
    pub code: String,
    pub message: String,
    pub score: i64,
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
    pub simulation_detail: SimulationDetailReport,
    pub rounds: Vec<RoundResolutionReportView>,
    pub command_count: usize,
    pub event_count: usize,
    pub reaction_count: usize,
    pub rumor_spread_count: usize,
    pub aggregate_update_count: usize,
    pub goal_deadline_count: usize,
    pub change_count: usize,
    pub output_request_count: usize,
    pub rendered_text_count: usize,
    pub commands: Vec<Command>,
    pub event_log: EventLogView,
    pub reactions: Vec<ReactionRecord>,
    pub rumor_spreads: Vec<RumorSpreadRecord>,
    pub aggregate_updates: Vec<AggregateUpdateRecord>,
    pub goal_deadlines: Vec<GoalDeadlineResolutionReportView>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text_log: RenderedTextLogView,
    pub errors: Vec<ApiErrorView>,
    pub final_clock: SaveClock,
    pub final_calendar: CalendarClockView,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeeklyScheduleReportView {
    pub player_plan: WeeklyPlanReportView,
    pub npc_plans: Vec<NpcPlanReportView>,
    pub actor_plans: Vec<ScheduledActorPlanReportView>,
    pub round_count: usize,
    pub simulation_detail: SimulationDetailReport,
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
    pub rumor_spreads: Vec<RumorSpreadRecord>,
    pub aggregate_updates: Vec<AggregateUpdateRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text_log: RenderedTextLogView,
    pub errors: Vec<ApiErrorView>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDeadlineResolutionReportView {
    pub goal_id: String,
    pub actor_def_name: String,
    pub title: String,
    pub due_week: u64,
    pub status: String,
    pub message: String,
    pub summary: String,
    pub commands: Vec<Command>,
    pub events: Vec<EventRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text: Vec<RenderedText>,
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

#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDateView {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub weekday: String,
    pub month_name: String,
    pub short_month: String,
    pub label: String,
    pub long_label: String,
}

#[derive(Debug, Clone, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalendarClockView {
    pub tick: u64,
    pub week: u64,
    pub week_number: u64,
    pub week_label: String,
    pub date: GameDateView,
    pub range_start: GameDateView,
    pub range_end: GameDateView,
    pub date_label: String,
    pub date_range_label: String,
    pub term_label: String,
    pub season_label: String,
    pub school_year_label: String,
    pub days_per_turn: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveModSaveEntry {
    pub mod_id: String,
    pub version: String,
}

#[derive(Debug, Clone, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalRuntimeState {
    #[serde(rename = "goalID")]
    pub goal_id: String,
    pub actor_def_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missed_at_week: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consequence_applied_at_week: Option<u64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveData {
    pub save_version: u32,
    pub engine_version: String,
    pub clock: SaveClock,
    pub active_mods: Vec<ActiveModSaveEntry>,
    pub entities: Vec<RuntimeEntity>,
    #[serde(default)]
    pub goal_states: Vec<GoalRuntimeState>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSummaryView {
    pub path: Option<String>,
    pub save_version: u32,
    pub engine_version: String,
    pub clock: SaveClock,
    pub calendar: CalendarClockView,
    pub active_mods: Vec<ActiveModSaveEntry>,
    pub entity_count: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeneratedWorldResultView {
    pub summary: GameSummaryView,
    pub save_summary: SaveSummaryView,
    pub report: GenerationReport,
}

#[derive(Debug, Clone)]
struct TravelRules {
    same_node_weekly_actions: u64,
    default_edge_weekly_actions: u64,
    hierarchy_rules: Vec<HierarchyTravelRule>,
    max_path_edges: usize,
    policies: IndexMap<String, TravelPolicyMode>,
}

#[derive(Debug, Clone)]
struct CalendarConfig {
    start_year: i32,
    start_month: u32,
    start_day: u32,
    days_per_turn: u64,
    start_week_number: u64,
    term_label: String,
    season_label: String,
    school_year_label: String,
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
    action_weekly_cost: u64,
    travel_weekly_cost: u64,
    total_weekly_cost: u64,
    travel: Option<TravelEstimate>,
    next_travel_node: Option<String>,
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
struct SimulationDetailRules {
    small_world_full_planning_npc_limit: usize,
    active_npc_limit: usize,
    focus_npc_limit: usize,
    scores: SimulationDetailScores,
    relationship_fields: Vec<String>,
    player_relationship_minimum: i64,
    high_relationship_minimum: i64,
    story_tags: Vec<String>,
}

#[derive(Debug, Clone)]
struct SimulationDetailScores {
    forced: i64,
    player_pick_target: i64,
    minimum_tier: i64,
    same_location: i64,
    player_relationship: i64,
    high_relationship: i64,
    story_tag: i64,
    club_overlap: i64,
    fallback: i64,
}

#[derive(Debug, Clone)]
struct SimulationDetailCandidate {
    actor_def_name: String,
    minimum_tier: u8,
    forced_planned: bool,
    forced_focus: bool,
    score: i64,
    estimated_candidate_workload: usize,
    reasons: Vec<SimulationDetailReason>,
}

#[derive(Debug, Clone)]
struct NpcActorFieldScore {
    component: String,
    field: String,
    min: Option<i64>,
    max: Option<i64>,
    score: i64,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum NpcCandidateProviderSourceKind {
    SelfTarget,
    FixedDefNames,
    ByTags,
    SameLocation,
    RelationshipTargets,
    NearbyTravel,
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
    #[serde(default)]
    pub provider_diagnostics: Vec<NpcCandidateProviderDiagnostic>,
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

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NpcCandidateProviderDiagnostic {
    pub action_id: String,
    pub source: String,
    pub candidate_count: usize,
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
    pub simulation_detail_report: SimulationDetailReport,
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
    pub rumor_spreads: Vec<RumorSpreadRecord>,
    pub aggregate_updates: Vec<AggregateUpdateRecord>,
    pub goal_deadlines: Vec<GoalDeadlineResolution>,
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
    pub rumor_spreads: Vec<RumorSpreadRecord>,
    pub aggregate_updates: Vec<AggregateUpdateRecord>,
    pub changes: Vec<StateChange>,
    pub output_requests: Vec<OutputRequest>,
    pub rendered_text: Vec<RenderedText>,
    pub errors: Vec<ResolutionError>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GoalDeadlineResolution {
    pub goal_id: String,
    pub actor_def_name: String,
    pub title: String,
    pub due_week: u64,
    pub status: String,
    pub message: String,
    pub summary: String,
    pub commands: Vec<Command>,
    pub events: Vec<EventRecord>,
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

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RumorSpreadRecord {
    pub sequence: usize,
    pub round: usize,
    pub rule_id: String,
    pub event_sequence: Option<usize>,
    pub rumor: Option<String>,
    pub knowledge_id: Option<String>,
    pub source: Option<String>,
    pub recipient: Option<String>,
    pub location: Option<String>,
    pub score: i64,
    pub reasons: Vec<RumorSpreadReason>,
    pub changes: Vec<StateChange>,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RumorSpreadReason {
    pub code: String,
    pub message: String,
    pub score: i64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AggregateUpdateRecord {
    pub sequence: usize,
    pub timing: AggregateUpdateTiming,
    pub rule_id: String,
    pub target: String,
    pub target_tier: Option<u8>,
    pub changes: Vec<StateChange>,
    pub events: Vec<AggregateEventRecord>,
    pub message: String,
    pub reasons: Vec<AggregateUpdateReason>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AggregateEventRecord {
    pub event_type: String,
    pub source: String,
    pub target: String,
    pub location: String,
    pub tags: Vec<String>,
    pub payload: Value,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AggregateUpdateReason {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum AggregateUpdateTiming {
    WeeklyEnd,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ReactionTiming {
    SameRoundPost,
    NextRoundStart,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum RumorPropagationTiming {
    Event,
    WeeklyEnd,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum RumorRecipientScope {
    SameLocation,
    RelationshipTargets,
    Clubmates,
    RumorSubject,
    RumorLocationChildren,
    AllNamedActors,
}

#[derive(Debug, Clone)]
struct RumorRecipientCandidate {
    recipient_def_name: String,
    score: i64,
    reasons: Vec<RumorSpreadReason>,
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
    #[serde(skip)]
    pub relationship_index: IndexMap<String, EntityId>,
    #[serde(skip)]
    pub relationship_source_index: IndexMap<String, Vec<EntityId>>,
    #[serde(skip)]
    pub relationship_target_index: IndexMap<String, Vec<EntityId>>,
}

impl World {
    fn instantiate(entity_definitions: &IndexMap<String, EntityDefinition>) -> Self {
        let mut world = Self::default();

        for (index, definition) in entity_definitions.values().enumerate() {
            let id = EntityId(index as u64 + 1);
            world.push_runtime_entity(RuntimeEntity {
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

    pub fn relationships_from(&self, source_def_name: &str) -> &[EntityId] {
        self.relationship_source_index
            .get(source_def_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn relationships_to(&self, target_def_name: &str) -> &[EntityId] {
        self.relationship_target_index
            .get(target_def_name)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    fn push_runtime_entity(&mut self, entity: RuntimeEntity) {
        let id = entity.id;
        let def_name = entity.def_name.clone();
        let component_names = entity.components.keys().cloned().collect::<Vec<_>>();
        let tags = tag_values(&entity.components)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let parent_id = location_parent_id_from_components(&entity.components).map(str::to_owned);
        let relationship_pair = relationship_pair_from_components(&entity.components)
            .map(|(source, target)| (source.to_owned(), target.to_owned()));
        let relationship_key = relationship_pair
            .as_ref()
            .map(|(source, target)| relationship_pair_key(source, target));

        self.entities.push(entity);
        self.def_name_index.insert(def_name, id);

        for component_name in component_names {
            self.component_index
                .entry(component_name)
                .or_default()
                .push(id);
        }

        for tag in tags {
            self.tag_index.entry(tag).or_default().push(id);
        }

        if let Some(parent_id) = parent_id {
            self.location_children_index
                .entry(parent_id)
                .or_default()
                .push(id);
        }

        if let Some(relationship_key) = relationship_key {
            self.relationship_index
                .entry(relationship_key)
                .or_insert(id);
        }
        if let Some((source_def_name, target_def_name)) = relationship_pair {
            self.relationship_source_index
                .entry(source_def_name)
                .or_default()
                .push(id);
            self.relationship_target_index
                .entry(target_def_name)
                .or_default()
                .push(id);
        }
    }

    pub fn rebuild_indexes(&mut self) {
        self.def_name_index.clear();
        self.component_index.clear();
        self.tag_index.clear();
        self.location_children_index.clear();
        self.relationship_index.clear();
        self.relationship_source_index.clear();
        self.relationship_target_index.clear();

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

            if let Some((source_def_name, target_def_name)) =
                relationship_pair_from_components(&entity.components)
            {
                self.relationship_index
                    .entry(relationship_pair_key(source_def_name, target_def_name))
                    .or_insert(entity.id);
                self.relationship_source_index
                    .entry(source_def_name.to_owned())
                    .or_default()
                    .push(entity.id);
                self.relationship_target_index
                    .entry(target_def_name.to_owned())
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
    pub goal_definitions: IndexMap<String, GoalDefinition>,
    pub rumor_propagation_rules: IndexMap<String, RumorPropagationRuleDefinition>,
    pub aggregate_update_rules: IndexMap<String, AggregateUpdateRuleDefinition>,
    pub entity_definitions: IndexMap<String, EntityDefinition>,
    pub actions: IndexMap<String, ActionDefinition>,
    pub world: World,
    pub clock: SaveClock,
    #[serde(default)]
    pub goal_states: Vec<GoalRuntimeState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generation_report: Option<GenerationReport>,
}

#[derive(Clone, Copy)]
enum DirectoryScreenKind {
    People,
    Map,
}

impl LoadedGame {
    pub fn calendar_clock_view(&self) -> CalendarClockView {
        self.calendar_clock_view_for(self.clock)
    }

    pub fn calendar_clock_view_for(&self, clock: SaveClock) -> CalendarClockView {
        let config = calendar_config_from_configs(&self.configs)
            .unwrap_or_else(|_| default_calendar_config());
        calendar_clock_view(clock, &config)
    }

    fn ui_token_view(
        &self,
        id: &str,
        fallback_label: &str,
        fallback_tone: &str,
        fallback_color: &str,
        fallback_icon: &str,
    ) -> UiTokenView {
        let definitions = ui_token_definitions_from_configs(&self.configs).unwrap_or_default();
        let definition = definitions.get(id);
        UiTokenView {
            id: id.to_owned(),
            label: definition
                .and_then(|token| token.label.clone())
                .unwrap_or_else(|| fallback_label.to_owned()),
            tone: definition
                .and_then(|token| token.tone.clone())
                .unwrap_or_else(|| fallback_tone.to_owned()),
            color: definition
                .and_then(|token| token.color.clone())
                .unwrap_or_else(|| fallback_color.to_owned()),
            icon: definition
                .and_then(|token| token.icon.clone())
                .unwrap_or_else(|| fallback_icon.to_owned()),
        }
    }

    pub fn generation_report_view(&self) -> Option<GenerationReport> {
        self.generation_report.clone()
    }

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
            goal_states: self.goal_states.clone(),
        }
    }

    pub fn save_summary_view(&self, path: Option<String>) -> SaveSummaryView {
        let save = self.to_save_data();
        SaveSummaryView {
            path,
            save_version: save.save_version,
            engine_version: save.engine_version,
            clock: save.clock,
            calendar: self.calendar_clock_view_for(save.clock),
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
        base_game.goal_states = save.goal_states;
        base_game.generation_report = None;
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
            rumor_propagation: self
                .rumor_propagation_rules
                .values()
                .map(|rule| SummaryItemView {
                    id: rule.rule_id.clone(),
                    display_name: rule.display_name.clone(),
                })
                .collect(),
            aggregate_updates: self
                .aggregate_update_rules
                .values()
                .map(|rule| SummaryItemView {
                    id: rule.rule_id.clone(),
                    display_name: rule.display_name.clone(),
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
            calendar: self.calendar_clock_view(),
            configs: summary.configs,
            components: summary.components,
            effects: summary.effects,
            events: summary.events,
            requirements: summary.requirements,
            templates: summary.templates,
            reactions: summary.reactions,
            knowledge: summary.knowledge,
            rumor_propagation: summary.rumor_propagation,
            aggregate_updates: summary.aggregate_updates,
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

    pub fn api_people_directory_view(
        &self,
        request: PlayerDirectoryViewRequest,
    ) -> std::result::Result<PlayerDirectoryView, ApiErrorView> {
        self.api_player_directory_view(request, DirectoryScreenKind::People)
    }

    pub fn api_map_directory_view(
        &self,
        request: PlayerDirectoryViewRequest,
    ) -> std::result::Result<PlayerDirectoryView, ApiErrorView> {
        self.api_player_directory_view(request, DirectoryScreenKind::Map)
    }

    fn api_player_directory_view(
        &self,
        request: PlayerDirectoryViewRequest,
        screen_kind: DirectoryScreenKind,
    ) -> std::result::Result<PlayerDirectoryView, ApiErrorView> {
        self.ensure_ui_actor(&request.actor_def_name)?;
        let filter = normalized_directory_filter(&request.filter, screen_kind);
        let query = request
            .query
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let normalized_query = query.as_deref().unwrap_or("").to_ascii_lowercase();
        let has_query = !normalized_query.is_empty();
        let limit = request.limit.unwrap_or(12).clamp(1, 50);
        let offset = request
            .cursor
            .as_deref()
            .and_then(|cursor| cursor.parse::<usize>().ok())
            .unwrap_or(0);

        let candidates = self
            .world
            .entities
            .iter()
            .filter(|entity| !self.is_entity_hidden_from(&entity.def_name, &request.actor_def_name))
            .map(|entity| self.entity_directory_entry_view(&entity.def_name))
            .filter(|entry| self.directory_entry_matches_screen(entry, screen_kind))
            .filter(|entry| directory_search_matches(entry, &normalized_query))
            .collect::<Vec<_>>();

        let facets = self.directory_facets_for(&candidates, screen_kind);
        let mut ranked = candidates
            .into_iter()
            .filter(|entry| {
                has_query || self.directory_entry_matches_filter(entry, screen_kind, &filter)
            })
            .map(|entry| {
                let rank = self.directory_entry_rank(
                    &request.actor_def_name,
                    &entry,
                    screen_kind,
                    &filter,
                    &normalized_query,
                );
                (rank, entry.entity.display_name.clone(), entry)
            })
            .collect::<Vec<_>>();
        ranked.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));

        let total_count = ranked.len();
        let spotlight = ranked
            .iter()
            .take(6)
            .map(|(_, _, entry)| entry.clone())
            .collect::<Vec<_>>();
        let entries = ranked
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|(_, _, entry)| entry)
            .collect::<Vec<_>>();
        let next_offset = offset.saturating_add(entries.len());
        let has_more = next_offset < total_count;

        Ok(PlayerDirectoryView {
            actor: self.ui_entity_link_view(&request.actor_def_name),
            filter,
            query,
            entries,
            total_count,
            has_more,
            next_cursor: has_more.then(|| next_offset.to_string()),
            facets,
            spotlight,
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

    pub fn api_rumors(
        &self,
        request: RumorPanelRequest,
    ) -> std::result::Result<RumorPanelView, ApiErrorView> {
        if self.world.entity_for_def(&request.actor_def_name).is_none() {
            return Err(api_error(
                "unknown_actor",
                format!("unknown actor `{}`", request.actor_def_name),
                serde_json::json!({ "actorDefName": request.actor_def_name }),
            ));
        }

        let mut known_rumors = Vec::new();
        let mut unknown_count = 0;
        for topic in self.knowledge_definitions.values() {
            let Some(rumor_def_name) = topic.related_rumor.as_deref() else {
                continue;
            };
            if !self
                .actor_knows_topic(&request.actor_def_name, &topic.knowledge_id)
                .map_err(api_error_from_anyhow)?
            {
                unknown_count += 1;
                continue;
            }
            if let Some(view) = self.known_rumor_view(topic, rumor_def_name) {
                known_rumors.push(view);
            }
        }

        Ok(RumorPanelView {
            actor: self.entity_reference_view(&request.actor_def_name),
            known_count: known_rumors.len(),
            unknown_count,
            known_rumors,
        })
    }

    pub fn api_today_view(
        &self,
        request: TodayViewRequest,
    ) -> std::result::Result<TodayView, ApiErrorView> {
        self.ensure_ui_actor(&request.actor_def_name)?;

        let location = self.parent_location_ui_link_for(&request.actor_def_name);
        let known_rumors = self.known_rumor_summaries_for_actor(&request.actor_def_name)?;
        let mut links = Vec::new();
        if let Some(location) = &location {
            links.push(location.clone());
        }
        for rumor in known_rumors.iter().take(2) {
            push_unique_ui_link(&mut links, self.ui_link_from_reference(&rumor.rumor));
            if let Some(subject) = &rumor.subject {
                push_unique_ui_link(&mut links, self.ui_link_from_reference(subject));
            }
            if let Some(location) = &rumor.location {
                push_unique_ui_link(&mut links, self.ui_link_from_reference(location));
            }
        }

        let place_name = location
            .as_ref()
            .map(|location| location.display_name.clone())
            .unwrap_or_else(|| "your world".to_owned());
        let mut body = vec![format!(
            "You are at {place_name}. Choose how to spend the next part of your life."
        )];
        if let Some(rumor) = known_rumors.first() {
            let rumor_line = rumor
                .summary
                .clone()
                .unwrap_or_else(|| format!("People are talking about {}.", rumor.display_name));
            body.push(rumor_line);
        } else {
            body.push("No major story hook is demanding attention yet.".to_owned());
        }

        let targets = self.ui_priority_targets(&request.actor_def_name, 12);
        let action_cards =
            self.ui_action_cards_for_targets(&request.actor_def_name, &targets, &[], true, 8)?;
        let choices = action_cards.iter().take(4).cloned().collect();
        let suggestions = action_cards.into_iter().skip(4).take(4).collect();
        let goals = self.ui_goal_hooks_for_actor(&request.actor_def_name, &[], None, 4)?;

        Ok(TodayView {
            actor: self.ui_entity_link_view(&request.actor_def_name),
            clock: self.clock,
            calendar: self.calendar_clock_view(),
            location,
            resources: self.ui_resource_chips_for_actor(&request.actor_def_name),
            scene: TodaySceneView {
                title: format!("Today at {place_name}"),
                body,
                links,
            },
            goals,
            choices,
            recent_changes: Vec::new(),
            suggestions,
        })
    }

    pub fn api_activity_board_view(
        &self,
        request: ActivityBoardViewRequest,
    ) -> std::result::Result<ActivityBoardView, ApiErrorView> {
        self.ensure_ui_actor(&request.actor_def_name)?;
        let validation_game =
            self.validation_game_after_plan_prefix(&request.actor_def_name, &request.picks);
        let plan = validation_game.build_weekly_plan(&request.actor_def_name, &request.picks);
        let targets = validation_game.ui_priority_targets(&request.actor_def_name, 60);
        let actions = validation_game.ui_action_cards_for_targets(
            &request.actor_def_name,
            &targets,
            &request.picks,
            false,
            120,
        )?;

        let mut grouped: IndexMap<String, ActivityCategoryView> = IndexMap::new();
        for action in actions {
            let category_label = action
                .presentation
                .category_label
                .clone()
                .or_else(|| action.category.clone())
                .unwrap_or_else(|| "Life".to_owned());
            let id = category_label.to_ascii_lowercase().replace(' ', "-");
            let presentation = UiPresentation {
                tone: action.presentation.tone.clone(),
                icon: action.presentation.icon.clone(),
                short_label: action.presentation.short_label.clone(),
                category_label: Some(category_label.clone()),
                sort_priority: action.presentation.sort_priority,
                page_subtitle: None,
                tagline: None,
                details: Vec::new(),
            };
            grouped
                .entry(id.clone())
                .or_insert_with(|| ActivityCategoryView {
                    id,
                    label: category_label,
                    presentation,
                    actions: Vec::new(),
                })
                .actions
                .push(action);
        }

        let mut categories = grouped.into_values().collect::<Vec<_>>();
        categories.sort_by(|left, right| {
            right
                .presentation
                .sort_priority
                .unwrap_or_default()
                .cmp(&left.presentation.sort_priority.unwrap_or_default())
                .then_with(|| left.label.cmp(&right.label))
        });
        let suggested = categories
            .iter()
            .flat_map(|category| category.actions.iter())
            .filter(|action| action.is_available)
            .take(5)
            .cloned()
            .collect();
        let goals = validation_game.ui_goal_hooks_for_actor(
            &request.actor_def_name,
            &request.picks,
            None,
            6,
        )?;

        Ok(ActivityBoardView {
            actor: self.ui_entity_link_view(&request.actor_def_name),
            calendar: self.calendar_clock_view(),
            budget: UiBudgetView {
                total: plan.budget,
                used: plan.used,
                remaining: plan.remaining,
                is_valid: plan.is_valid,
            },
            goals,
            categories,
            suggested,
            errors: plan
                .errors
                .iter()
                .map(api_error_from_plan_validation)
                .map(|error| UiErrorView {
                    code: error.code,
                    message: friendly_api_message(&error.message),
                })
                .collect(),
        })
    }

    pub fn api_entity_page_view(
        &self,
        request: EntityPageViewRequest,
    ) -> std::result::Result<EntityPageView, ApiErrorView> {
        self.ensure_ui_actor(&request.actor_def_name)?;
        let inspection = self
            .inspect_entity_known_to(&request.entity_def_name, &request.actor_def_name)
            .map_err(api_error_from_inspection)?;
        let page_kind = self.ui_page_kind_for_inspection(&inspection);
        let location = inspection
            .parent_location
            .as_ref()
            .map(|location| self.ui_link_from_reference(location));
        let mut actions = self.ui_action_cards_for_target(
            &request.actor_def_name,
            &inspection.def_name,
            &[],
            false,
            10,
        )?;

        let presentation = self.ui_presentation_for_entity(&inspection.def_name);
        let header = EntityPageHeaderView {
            entity: self.ui_entity_link_view(&inspection.def_name),
            title: inspection.display_name.clone(),
            presentation: presentation.clone(),
            subtitle: Some(
                presentation
                    .page_subtitle
                    .clone()
                    .unwrap_or_else(|| self.ui_subtitle_for_page(&inspection, &page_kind)),
            ),
            status: self.ui_status_for_page(&inspection, &page_kind),
            location,
            tags: inspection.tags.clone(),
        };
        let summary = self.ui_summary_for_page(&inspection, &page_kind);
        let related = self.ui_related_links_for_inspection(&inspection, &request.actor_def_name);
        let goals = self.ui_goal_hooks_for_actor(
            &request.actor_def_name,
            &[],
            Some(&inspection.def_name),
            4,
        )?;
        if page_kind == "rumor" {
            for goal in &goals {
                for action in &goal.actions {
                    push_unique_ui_action_card(&mut actions, action.clone());
                }
            }
        }
        sort_ui_action_cards(&mut actions);
        let primary_actions = self.ui_primary_entity_actions(&actions);
        let action_groups = self.ui_entity_action_groups(&page_kind, &actions);
        let stats = self.ui_stat_signals_for_page(&inspection, &page_kind);
        let traits = self.ui_trait_signals_for_page(&inspection, &page_kind);
        let relationship_signals =
            self.ui_relationship_signals(&request.actor_def_name, &inspection.def_name);

        let mut page = EntityPageView {
            page_kind: page_kind.clone(),
            header,
            summary,
            primary_actions,
            action_groups,
            stats,
            traits,
            relationship_signals,
            goals,
            actions: actions.clone(),
            related,
            debug_available: true,
            person: None,
            place: None,
            rumor: None,
            group: None,
            subject: None,
            generic: None,
        };

        match page_kind.as_str() {
            "person" => {
                page.person = Some(PersonPageSectionView {
                    relationship: self
                        .ui_relationship_summary(&request.actor_def_name, &inspection.def_name),
                    known_facts: self.ui_person_facts(&inspection),
                    memories: self.ui_memories_for_person(&request.actor_def_name, &inspection),
                    current_situation: self
                        .ui_current_situation_for_person(&request.actor_def_name, &inspection)?,
                });
            }
            "place" => {
                page.place = Some(PlacePageSectionView {
                    people_here: inspection
                        .children
                        .iter()
                        .filter(|child| self.ui_page_kind_for_reference(child) == "person")
                        .map(|child| self.ui_link_from_reference(child))
                        .collect(),
                    activities: actions
                        .iter()
                        .filter(|action| action.is_available)
                        .cloned()
                        .collect(),
                    local_hooks: self
                        .ui_local_hooks_for_place(&request.actor_def_name, &inspection)?,
                    connected_places: self.ui_connected_places_for(&inspection),
                });
            }
            "rumor" => {
                page.rumor = self.ui_rumor_section_for(&inspection);
            }
            "group" => {
                page.group = Some(GroupPageSectionView {
                    members: inspection
                        .children
                        .iter()
                        .filter(|child| self.ui_page_kind_for_reference(child) == "person")
                        .map(|child| self.ui_link_from_reference(child))
                        .collect(),
                    role: None,
                    current_focus: Some("A known social circle in your current life.".to_owned()),
                });
            }
            "subject" => {
                page.subject = Some(SubjectPageSectionView {
                    progress: self.ui_subject_progress(&request.actor_def_name, &inspection),
                    related_people: Vec::new(),
                    study_actions: actions
                        .iter()
                        .filter(|action| action.is_available)
                        .cloned()
                        .collect(),
                });
            }
            _ => {
                page.generic = Some(GenericPageSectionView {
                    facts: self.ui_generic_facts(&inspection),
                });
            }
        }

        Ok(page)
    }

    pub fn api_week_plan_view(&self, request: WeekPlanViewRequest) -> WeekPlanView {
        let plan = self.build_weekly_plan(&request.actor_def_name, &request.picks);
        WeekPlanView {
            actor: self.ui_entity_link_view(&request.actor_def_name),
            calendar: self.calendar_clock_view(),
            budget: UiBudgetView {
                total: plan.budget,
                used: plan.used,
                remaining: plan.remaining,
                is_valid: plan.is_valid,
            },
            slots: plan
                .entries
                .iter()
                .map(|entry| WeekPlanSlotView {
                    slot: entry.slot,
                    title: entry.display_name.clone(),
                    target: self.ui_entity_link_view(&entry.target_def_name),
                    cost: format!(
                        "{} moment{}",
                        entry.total_weekly_cost,
                        if entry.total_weekly_cost == 1 {
                            ""
                        } else {
                            "s"
                        }
                    ),
                    expected_consequence: Some(self.ui_expected_consequence_for_plan_entry(entry)),
                    travel: entry
                        .travel
                        .as_ref()
                        .map(|travel| {
                            travel
                                .path
                                .iter()
                                .map(|def_name| self.ui_entity_link_view(def_name))
                                .collect()
                        })
                        .unwrap_or_default(),
                    is_valid: plan.is_valid,
                })
                .collect(),
            errors: plan
                .errors
                .iter()
                .map(api_error_from_plan_validation)
                .map(|error| UiErrorView {
                    code: error.code,
                    message: friendly_api_message(&error.message),
                })
                .collect(),
            can_resolve: plan.is_valid && !plan.entries.is_empty(),
        }
    }

    pub fn api_story_feed_view(
        &self,
        request: StoryFeedViewRequest,
    ) -> std::result::Result<StoryFeedView, ApiErrorView> {
        self.ensure_ui_actor(&request.actor_def_name)?;
        let limit = request.limit.unwrap_or(12).clamp(1, 40);
        let mut items = Vec::new();
        items.extend(self.goal_deadline_story_items_for_actor(&request.actor_def_name, limit)?);
        for rumor in self
            .known_rumor_summaries_for_actor(&request.actor_def_name)?
            .into_iter()
            .take(limit.saturating_sub(items.len()))
        {
            let mut links = vec![self.ui_link_from_reference(&rumor.rumor)];
            if let Some(subject) = &rumor.subject {
                push_unique_ui_link(&mut links, self.ui_link_from_reference(subject));
            }
            if let Some(location) = &rumor.location {
                push_unique_ui_link(&mut links, self.ui_link_from_reference(location));
            }
            let actions = self.ui_action_cards_for_target(
                &request.actor_def_name,
                &rumor.rumor.def_name,
                &[],
                true,
                4,
            )?;
            items.push(StoryFeedItemView {
                id: rumor.knowledge_id,
                title: rumor.display_name,
                body: vec![
                    rumor
                        .summary
                        .unwrap_or_else(|| "You know a little about this rumor.".to_owned()),
                ],
                links,
                changes: rumor.heat.map_or_else(Vec::new, |heat| {
                    vec![ChangeChipView {
                        id: "rumor-heat".to_owned(),
                        label: "Rumor heat".to_owned(),
                        before: None,
                        after: Some(heat.to_string()),
                        delta: None,
                        tone: UiTone::Story,
                    }]
                }),
                actions,
            });
        }

        if items.is_empty() {
            items.push(StoryFeedItemView {
                id: "empty-story".to_owned(),
                title: "No major story yet".to_owned(),
                body: vec![
                    "Look around, talk to people, or follow local hooks to discover what matters."
                        .to_owned(),
                ],
                links: Vec::new(),
                changes: Vec::new(),
                actions: Vec::new(),
            });
        }
        let goals = self.ui_goal_hooks_for_actor(&request.actor_def_name, &[], None, 6)?;

        Ok(StoryFeedView {
            actor: self.ui_entity_link_view(&request.actor_def_name),
            calendar: self.calendar_clock_view(),
            items,
            goals,
            next_cursor: None,
        })
    }

    fn goal_deadline_story_items_for_actor(
        &self,
        actor_def_name: &str,
        limit: usize,
    ) -> std::result::Result<Vec<StoryFeedItemView>, ApiErrorView> {
        let mut states = self
            .goal_states
            .iter()
            .filter(|state| state.actor_def_name == actor_def_name)
            .filter(|state| {
                state.missed_at_week.is_some() || state.consequence_applied_at_week.is_some()
            })
            .collect::<Vec<_>>();
        states.sort_by(|left, right| {
            right
                .consequence_applied_at_week
                .or(right.missed_at_week)
                .cmp(&left.consequence_applied_at_week.or(left.missed_at_week))
                .then_with(|| left.goal_id.cmp(&right.goal_id))
        });

        let mut items = Vec::new();
        for state in states.into_iter().take(limit) {
            let Some(goal) = self.goal_definitions.get(&state.goal_id) else {
                continue;
            };
            let consequence = goal.deadline_consequence.as_ref();
            let consequence_summary = consequence
                .map(|consequence| consequence.summary.clone())
                .unwrap_or_else(|| "The missed deadline changed the situation.".to_owned());
            let (title, status_label, status_value, tone) =
                if let Some(week) = state.consequence_applied_at_week {
                    (
                        format!("{} fallout landed", goal.display_name),
                        "Failed".to_owned(),
                        format!("Week {week}"),
                        UiTone::Bad,
                    )
                } else {
                    (
                        format!("{} is overdue", goal.display_name),
                        "Missed".to_owned(),
                        format!("Week {}", state.missed_at_week.unwrap_or_default()),
                        UiTone::Warning,
                    )
                };
            let mut body = vec![consequence_summary];
            if let Some(consequence) = consequence {
                body.push(goal_consequence_timing_label(&consequence.timing));
            }
            let links = goal
                .related_entities
                .iter()
                .filter(|def_name| {
                    self.world.entity_for_def(def_name).is_some()
                        && !self.is_entity_hidden_from(def_name, actor_def_name)
                })
                .map(|def_name| self.ui_entity_link_view(def_name))
                .collect::<Vec<_>>();
            let actions = self.ui_goal_actions_for_actor(goal, actor_def_name, &[], 2)?;
            items.push(StoryFeedItemView {
                id: format!("goal-deadline:{}:{}", state.actor_def_name, state.goal_id),
                title,
                body,
                links,
                changes: vec![ChangeChipView {
                    id: "goal-deadline".to_owned(),
                    label: status_label,
                    before: None,
                    after: Some(status_value),
                    delta: None,
                    tone,
                }],
                actions,
            });
        }

        Ok(items)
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
        let mut plans = if request.active_only {
            let actor_context = request.actor_context.as_deref().ok_or_else(|| {
                api_error(
                    "missing_actor_context",
                    "active-only NPC plans require actorContext",
                    serde_json::json!({}),
                )
            })?;
            self.build_active_npc_weekly_plans(actor_context, &request.picks)
                .map_err(api_error_from_npc_planning)?
        } else if let Some(actor_def_name) = request.actor_def_name.as_deref() {
            vec![
                self.build_npc_weekly_plan(actor_def_name)
                    .map_err(api_error_from_npc_planning)?,
            ]
        } else {
            self.build_npc_weekly_plans()
                .map_err(api_error_from_npc_planning)?
        };
        if request.active_only {
            if let Some(actor_def_name) = request.actor_def_name.as_deref() {
                plans.retain(|plan| plan.actor_def_name == actor_def_name);
            }
        }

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
        self.api_resolve_week_with_resolved_game_observed(request, &mut |_| {})
    }

    pub fn api_resolve_week_with_resolved_game_observed<F>(
        &self,
        request: ResolveWeekRequest,
        progress: &mut F,
    ) -> std::result::Result<(WeekResolutionReportView, LoadedGame), ApiErrorView>
    where
        F: FnMut(ResolveWeekProgress),
    {
        match self.resolve_week_observed(&request.actor_def_name, &request.picks, progress) {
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
            provider_diagnostics: if show_candidates {
                plan.provider_diagnostics.clone()
            } else {
                Vec::new()
            },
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
            simulation_detail: resolution.schedule.simulation_detail_report.clone(),
            rounds: resolution
                .rounds
                .iter()
                .map(|round| self.round_resolution_report(round))
                .collect(),
            command_count: resolution.commands.len(),
            event_count: resolution.events.len(),
            reaction_count: resolution.reactions.len(),
            rumor_spread_count: resolution.rumor_spreads.len(),
            aggregate_update_count: resolution.aggregate_updates.len(),
            goal_deadline_count: resolution.goal_deadlines.len(),
            change_count: resolution.changes.len(),
            output_request_count: resolution.output_requests.len(),
            rendered_text_count: resolution.rendered_text.len(),
            commands: Vec::new(),
            event_log: EventLogView {
                events: resolution.events.iter().take(64).cloned().collect(),
            },
            reactions: reaction_records_for_report(&resolution.reactions, 64),
            rumor_spreads: resolution.rumor_spreads.iter().take(64).cloned().collect(),
            aggregate_updates: resolution
                .aggregate_updates
                .iter()
                .take(64)
                .cloned()
                .collect(),
            goal_deadlines: resolution
                .goal_deadlines
                .iter()
                .take(64)
                .map(|record| self.goal_deadline_resolution_report(record))
                .collect(),
            changes: resolution.changes.iter().take(64).cloned().collect(),
            output_requests: Vec::new(),
            rendered_text_log: RenderedTextLogView {
                rendered_text: resolution.rendered_text.clone(),
            },
            errors: resolution
                .errors
                .iter()
                .map(api_error_from_resolution)
                .collect(),
            final_clock: self.clock,
            final_calendar: self.calendar_clock_view(),
        }
    }

    fn goal_deadline_resolution_report(
        &self,
        record: &GoalDeadlineResolution,
    ) -> GoalDeadlineResolutionReportView {
        GoalDeadlineResolutionReportView {
            goal_id: record.goal_id.clone(),
            actor_def_name: record.actor_def_name.clone(),
            title: record.title.clone(),
            due_week: record.due_week,
            status: record.status.clone(),
            message: record.message.clone(),
            summary: record.summary.clone(),
            commands: record.commands.clone(),
            events: record.events.clone(),
            changes: record.changes.clone(),
            output_requests: record.output_requests.clone(),
            rendered_text: record.rendered_text.clone(),
            errors: record
                .errors
                .iter()
                .map(api_error_from_resolution)
                .collect(),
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
            simulation_detail: schedule.simulation_detail_report.clone(),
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
                    commands: Vec::new(),
                    event_log: EventLogView {
                        events: result.events.clone(),
                    },
                    changes: result.changes.iter().take(4).cloned().collect(),
                    output_requests: Vec::new(),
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
            commands: Vec::new(),
            event_log: EventLogView {
                events: round.events.clone(),
            },
            reactions: reaction_records_for_report(&round.reactions, 6),
            rumor_spreads: round.rumor_spreads.iter().take(8).cloned().collect(),
            aggregate_updates: round.aggregate_updates.iter().take(8).cloned().collect(),
            changes: round.changes.iter().take(8).cloned().collect(),
            output_requests: Vec::new(),
            rendered_text_log: RenderedTextLogView {
                rendered_text: round.rendered_text.clone(),
            },
            errors: round.errors.iter().map(api_error_from_resolution).collect(),
        }
    }

    fn ensure_ui_actor(&self, actor_def_name: &str) -> std::result::Result<(), ApiErrorView> {
        if self.world.entity_for_def(actor_def_name).is_some() {
            Ok(())
        } else {
            Err(api_error(
                "unknown_actor",
                format!("unknown actor `{actor_def_name}`"),
                serde_json::json!({ "actorDefName": actor_def_name }),
            ))
        }
    }

    fn ui_entity_link_view(&self, def_name: &str) -> UiEntityLinkView {
        let reference = self.entity_reference_view(def_name);
        self.ui_link_from_reference(&reference)
    }

    fn ui_link_from_reference(&self, reference: &EntityReferenceView) -> UiEntityLinkView {
        UiEntityLinkView {
            def_name: reference.def_name.clone(),
            display_name: reference.display_name.clone(),
            kind: reference.kind.clone(),
            tags: reference.tags.clone(),
            presentation: self.ui_presentation_for_entity(&reference.def_name),
        }
    }

    fn ui_presentation_for_entity(&self, def_name: &str) -> UiPresentation {
        self.entity_definitions
            .get(def_name)
            .map(|definition| definition.presentation.clone())
            .unwrap_or_default()
    }

    fn parent_location_ui_link_for(&self, def_name: &str) -> Option<UiEntityLinkView> {
        self.parent_location_reference_for(def_name)
            .map(|reference| self.ui_link_from_reference(&reference))
    }

    fn ui_resource_chips_for_actor(&self, actor_def_name: &str) -> Vec<ResourceChipView> {
        let mut chips = Vec::new();
        if let Some(energy) = self.component_i64(actor_def_name, "StudentState", "energy") {
            chips.push(ResourceChipView {
                id: "energy".to_owned(),
                label: "Energy".to_owned(),
                value: energy.to_string(),
                tone: if energy < 25 {
                    UiTone::Warning
                } else {
                    UiTone::Neutral
                },
            });
        }
        if let Some(stress) = self.component_i64(actor_def_name, "StudentState", "stress") {
            chips.push(ResourceChipView {
                id: "stress".to_owned(),
                label: "Stress".to_owned(),
                value: stress.to_string(),
                tone: if stress > 70 {
                    UiTone::Bad
                } else if stress > 40 {
                    UiTone::Warning
                } else {
                    UiTone::Good
                },
            });
        }
        for (field, label) in [
            ("math", "Math"),
            ("science", "Science"),
            ("literature", "Literature"),
        ] {
            if let Some(value) = self.component_i64(actor_def_name, "Academics", field) {
                chips.push(ResourceChipView {
                    id: field.to_owned(),
                    label: label.to_owned(),
                    value: value.to_string(),
                    tone: UiTone::Story,
                });
            }
        }
        chips
    }

    fn ui_priority_targets(&self, actor_def_name: &str, limit: usize) -> Vec<String> {
        let mut targets = Vec::new();
        push_unique_string(&mut targets, actor_def_name.to_owned());
        if let Some(parent) = self.parent_location_reference_for(actor_def_name) {
            push_unique_string(&mut targets, parent.def_name);
        }

        for relationship in self.relationship_views_for(actor_def_name) {
            if relationship.source.def_name == actor_def_name {
                push_unique_string(&mut targets, relationship.target.def_name);
            } else {
                push_unique_string(&mut targets, relationship.source.def_name);
            }
            if targets.len() >= limit {
                return targets;
            }
        }

        for entity in &self.world.entities {
            if self.is_entity_hidden_from(&entity.def_name, actor_def_name) {
                continue;
            }
            let reference = self.entity_reference_view(&entity.def_name);
            let page_kind = self.ui_page_kind_for_reference(&reference);
            if matches!(
                page_kind.as_str(),
                "person" | "place" | "rumor" | "group" | "subject"
            ) {
                push_unique_string(&mut targets, entity.def_name.clone());
            }
            if targets.len() >= limit {
                break;
            }
        }
        targets
    }

    fn ui_action_cards_for_targets(
        &self,
        actor_def_name: &str,
        targets: &[String],
        picks: &[PlanPickInput],
        available_only: bool,
        limit: usize,
    ) -> std::result::Result<Vec<UiActionCardView>, ApiErrorView> {
        let mut cards = Vec::new();
        let mut seen = Vec::new();
        for target_def_name in targets {
            let target_cards = self.ui_action_cards_for_target(
                actor_def_name,
                target_def_name,
                picks,
                available_only,
                limit.saturating_sub(cards.len()),
            )?;
            for card in target_cards {
                let key = format!("{}:{}", card.action_id, card.target.def_name);
                if seen.iter().any(|existing| existing == &key) {
                    continue;
                }
                seen.push(key);
                cards.push(card);
                if cards.len() >= limit {
                    return Ok(cards);
                }
            }
        }
        Ok(cards)
    }

    fn ui_action_cards_for_target(
        &self,
        actor_def_name: &str,
        target_def_name: &str,
        picks: &[PlanPickInput],
        available_only: bool,
        limit: usize,
    ) -> std::result::Result<Vec<UiActionCardView>, ApiErrorView> {
        let menu = self
            .action_menu_known_to(actor_def_name, target_def_name)
            .map_err(api_error_from_anyhow)?;
        let planned_counts = planned_action_counts(picks);
        let target = self.ui_entity_link_view(target_def_name);
        Ok(menu
            .entries
            .into_iter()
            .filter(|entry| !action_entry_is_target_mismatch(entry))
            .filter(|entry| !available_only || entry.is_available)
            .take(limit)
            .map(|entry| self.ui_action_card_from_entry(entry, &target, &planned_counts))
            .collect())
    }

    fn ui_action_card_from_entry(
        &self,
        entry: ActionMenuEntry,
        target: &UiEntityLinkView,
        planned_counts: &HashMap<String, usize>,
    ) -> UiActionCardView {
        let planned_key = format!("{}:{}", entry.action_id, target.def_name);
        UiActionCardView {
            action_id: entry.action_id.clone(),
            title: entry.display_name.clone(),
            presentation: entry.presentation.clone(),
            description: Some(self.ui_action_description(&entry, target)),
            category: entry.category.clone(),
            target: target.clone(),
            cost: ui_cost_text(&entry.cost),
            outcome: entry
                .presentation
                .category_label
                .as_ref()
                .or(entry.category.as_ref())
                .map(|category| {
                    format!(
                        "Likely to move your {} life forward.",
                        category.to_ascii_lowercase()
                    )
                }),
            is_available: entry.is_available,
            locked_reason: entry
                .locked_reasons
                .first()
                .map(|reason| friendly_api_message(&reason.message)),
            planned_count: planned_counts.get(&planned_key).copied().unwrap_or(0),
            recommendation_reason: None,
            signals: self.ui_action_signals_for_action(&entry.action_id, &entry.cost),
        }
    }

    fn ui_action_description(&self, entry: &ActionMenuEntry, target: &UiEntityLinkView) -> String {
        let category = entry
            .presentation
            .category_label
            .as_deref()
            .or(entry.category.as_deref())
            .unwrap_or("life")
            .to_ascii_lowercase();
        format!(
            "Spend time with {} through a {category} choice.",
            target.display_name
        )
    }

    fn ui_action_signals_for_action(&self, action_id: &str, cost: &Value) -> Vec<ActionSignalView> {
        let mut signals = Vec::new();
        if let Some(weekly_actions) = cost.get("weeklyActions").and_then(Value::as_i64) {
            self.push_action_signal(
                &mut signals,
                ActionSignalSpec {
                    id: "resource.time",
                    label: "Time",
                    value: -weekly_actions,
                    kind: "cost",
                    tone: "time",
                    fallback_color: "#4b6f8f",
                    fallback_icon: "TM",
                },
            );
        }

        let Some(action) = self.actions.get(action_id) else {
            return signals;
        };

        for effect in &action.effects {
            match effect.effect_type.as_str() {
                "modifyComponentField" => {
                    let Some(component) = effect.data.get("component").and_then(Value::as_str)
                    else {
                        continue;
                    };
                    let Some(field) = effect.data.get("field").and_then(Value::as_str) else {
                        continue;
                    };
                    let Some(delta) = effect.data.get("delta").and_then(Value::as_i64) else {
                        continue;
                    };
                    if let Some(spec) = action_component_signal_spec(component, field, delta) {
                        self.push_action_signal(&mut signals, spec);
                    }
                }
                "modifyRelationshipField" => {
                    let Some(field) = effect.data.get("field").and_then(Value::as_str) else {
                        continue;
                    };
                    let Some(delta) = effect.data.get("delta").and_then(Value::as_i64) else {
                        continue;
                    };
                    if let Some(spec) = action_relationship_signal_spec(field, delta) {
                        self.push_action_signal(&mut signals, spec);
                    }
                }
                _ => {}
            }
        }

        signals.truncate(6);
        signals
    }

    fn push_action_signal(&self, signals: &mut Vec<ActionSignalView>, spec: ActionSignalSpec) {
        if spec.value == 0 {
            return;
        }
        let token = self.ui_token_view(
            spec.id,
            spec.label,
            spec.tone,
            spec.fallback_color,
            spec.fallback_icon,
        );
        signals.push(ActionSignalView {
            id: spec.id.to_owned(),
            label: token.label.clone(),
            value: spec.value,
            display_value: action_signal_display_value(spec.value, spec.kind),
            kind: spec.kind.to_owned(),
            tone: token.tone.clone(),
            token,
        });
    }

    fn known_rumor_summaries_for_actor(
        &self,
        actor_def_name: &str,
    ) -> std::result::Result<Vec<KnownRumorView>, ApiErrorView> {
        let mut known = Vec::new();
        for topic in self.knowledge_definitions.values() {
            let Some(rumor_def_name) = topic.related_rumor.as_deref() else {
                continue;
            };
            if self
                .actor_knows_topic(actor_def_name, &topic.knowledge_id)
                .map_err(api_error_from_anyhow)?
            {
                if let Some(rumor) = self.known_rumor_view(topic, rumor_def_name) {
                    known.push(rumor);
                }
            }
        }
        Ok(known)
    }

    fn directory_entry_matches_screen(
        &self,
        entry: &EntityDirectoryEntryView,
        screen_kind: DirectoryScreenKind,
    ) -> bool {
        match screen_kind {
            DirectoryScreenKind::People => {
                self.ui_page_kind_for_reference(&entry.entity) == "person"
                    || entry
                        .tags
                        .iter()
                        .any(|tag| matches!(tag.as_str(), "club" | "group" | "team"))
            }
            DirectoryScreenKind::Map => self.ui_page_kind_for_reference(&entry.entity) == "place",
        }
    }

    fn directory_entry_matches_filter(
        &self,
        entry: &EntityDirectoryEntryView,
        screen_kind: DirectoryScreenKind,
        filter: &str,
    ) -> bool {
        let words = directory_entry_words(entry);
        match screen_kind {
            DirectoryScreenKind::People => match filter {
                "students" => {
                    entry.entity.kind == "player"
                        || entry.entity.kind == "student"
                        || entry.tags.iter().any(|tag| tag == "student")
                }
                "staff" => words_contains_any(&words, &["staff", "teacher", "counselor", "adult"]),
                "groups" => words_contains_any(&words, &["club", "group", "team", "faction"]),
                _ => true,
            },
            DirectoryScreenKind::Map => match filter {
                "school" => words_contains_any(
                    &words,
                    &[
                        "school",
                        "campus",
                        "class",
                        "library",
                        "cafeteria",
                        "gym",
                        "homeroom",
                    ],
                ),
                "hangouts" => {
                    words_contains_any(
                        &words,
                        &[
                            "courtyard",
                            "cafe",
                            "park",
                            "mall",
                            "home",
                            "hangout",
                            "arcade",
                            "lounge",
                            "market",
                        ],
                    ) || entry.tags.iter().any(|tag| tag == "public_place")
                }
                _ => true,
            },
        }
    }

    fn directory_entry_rank(
        &self,
        actor_def_name: &str,
        entry: &EntityDirectoryEntryView,
        screen_kind: DirectoryScreenKind,
        filter: &str,
        query: &str,
    ) -> i64 {
        let words = directory_entry_words(entry);
        let mut score = directory_query_rank(entry, query);
        if entry.entity.def_name == actor_def_name {
            score -= 1000;
        }
        if self
            .parent_location_reference_for(actor_def_name)
            .as_ref()
            .is_some_and(|location| {
                entry
                    .parent_location
                    .as_ref()
                    .is_some_and(|parent| parent.def_name == location.def_name)
                    || entry.entity.def_name == location.def_name
            })
        {
            score -= 260;
        }
        if self.goal_definitions.values().any(|goal| {
            self.goal_visible_to_actor(goal, actor_def_name)
                && goal
                    .related_entities
                    .iter()
                    .any(|def_name| def_name == &entry.entity.def_name)
        }) {
            score -= 240;
        }
        if self
            .ui_relationship_summary(actor_def_name, &entry.entity.def_name)
            .is_some()
        {
            score -= 210;
        }
        if !is_generated_def_name(&entry.entity.def_name) {
            score -= 120;
        } else if filter == "spotlight" {
            score += 40;
        }
        match screen_kind {
            DirectoryScreenKind::People => {
                if entry.entity.kind == "player" {
                    score -= 320;
                }
                if words_contains_any(&words, &["student", "classmate"]) {
                    score -= if filter == "students" { 90 } else { 34 };
                }
                if words_contains_any(&words, &["staff", "teacher", "counselor", "adult"]) {
                    score -= if filter == "staff" { 90 } else { 28 };
                }
                if words_contains_any(&words, &["club", "group", "team", "faction"]) {
                    score -= if filter == "groups" { 90 } else { 22 };
                }
            }
            DirectoryScreenKind::Map => {
                if words_contains_any(
                    &words,
                    &[
                        "school",
                        "campus",
                        "class",
                        "library",
                        "cafeteria",
                        "gym",
                        "homeroom",
                    ],
                ) {
                    score -= if filter == "school" { 90 } else { 32 };
                }
                if words_contains_any(
                    &words,
                    &[
                        "courtyard",
                        "cafe",
                        "park",
                        "mall",
                        "home",
                        "hangout",
                        "arcade",
                    ],
                ) {
                    score -= if filter == "hangouts" { 90 } else { 30 };
                }
                if entry.tags.iter().any(|tag| tag == "rumor_source") {
                    score -= 36;
                }
            }
        }
        if entry.parent_location.is_some() {
            score -= 12;
        }
        score
    }

    fn directory_facets_for(
        &self,
        candidates: &[EntityDirectoryEntryView],
        screen_kind: DirectoryScreenKind,
    ) -> Vec<DirectoryFacetView> {
        let ids = match screen_kind {
            DirectoryScreenKind::People => vec!["spotlight", "students", "staff", "groups", "all"],
            DirectoryScreenKind::Map => vec!["spotlight", "school", "hangouts", "all"],
        };
        ids.into_iter()
            .map(|id| DirectoryFacetView {
                id: id.to_owned(),
                label: ui_label(id),
                count: candidates
                    .iter()
                    .filter(|entry| self.directory_entry_matches_filter(entry, screen_kind, id))
                    .count(),
            })
            .collect()
    }

    fn goal_visible_to_actor(&self, goal: &GoalDefinition, actor_def_name: &str) -> bool {
        goal.knowledge_gate.as_deref().is_none_or(|knowledge_id| {
            self.actor_knows_topic(actor_def_name, knowledge_id)
                .unwrap_or(false)
        })
    }

    fn goal_completed_for_actor(&self, goal: &GoalDefinition, actor_def_name: &str) -> bool {
        goal.completion_knowledge
            .as_deref()
            .is_some_and(|knowledge_id| {
                self.actor_knows_topic(actor_def_name, knowledge_id)
                    .unwrap_or(false)
            })
    }

    fn goal_runtime_state(&self, goal_id: &str, actor_def_name: &str) -> Option<&GoalRuntimeState> {
        self.goal_states
            .iter()
            .find(|state| state.goal_id == goal_id && state.actor_def_name == actor_def_name)
    }

    fn goal_runtime_state_index(&self, goal_id: &str, actor_def_name: &str) -> Option<usize> {
        self.goal_states
            .iter()
            .position(|state| state.goal_id == goal_id && state.actor_def_name == actor_def_name)
    }

    fn ensure_goal_runtime_state(&mut self, goal_id: &str, actor_def_name: &str) -> usize {
        if let Some(index) = self.goal_runtime_state_index(goal_id, actor_def_name) {
            return index;
        }
        self.goal_states.push(GoalRuntimeState {
            goal_id: goal_id.to_owned(),
            actor_def_name: actor_def_name.to_owned(),
            missed_at_week: None,
            consequence_applied_at_week: None,
        });
        self.goal_states.len() - 1
    }

    fn goal_deadline_state_for_actor(
        &self,
        goal: &GoalDefinition,
        actor_def_name: &str,
    ) -> Option<String> {
        let deadline = goal.deadline.as_ref()?;
        if self.goal_completed_for_actor(goal, actor_def_name) {
            return Some("complete".to_owned());
        }
        if self
            .goal_runtime_state(&goal.goal_id, actor_def_name)
            .and_then(|state| state.consequence_applied_at_week)
            .is_some()
        {
            return Some("failed".to_owned());
        }
        if self.clock.week > deadline.due_week {
            return Some("overdue".to_owned());
        }
        if self.clock.week == deadline.due_week {
            return Some("dueNow".to_owned());
        }
        let weeks_remaining = deadline.due_week.saturating_sub(self.clock.week);
        if weeks_remaining <= deadline.warning_weeks {
            Some("dueSoon".to_owned())
        } else {
            Some("open".to_owned())
        }
    }

    fn goal_status_for_actor(&self, goal: &GoalDefinition, actor_def_name: &str) -> String {
        if let Some(state) = self.goal_deadline_state_for_actor(goal, actor_def_name) {
            state
        } else if self.goal_completed_for_actor(goal, actor_def_name) {
            "complete".to_owned()
        } else if goal.knowledge_gate.is_some() {
            "active".to_owned()
        } else {
            "open".to_owned()
        }
    }

    fn goal_deadline_view_for_actor(
        &self,
        goal: &GoalDefinition,
        actor_def_name: &str,
    ) -> Option<GoalDeadlineView> {
        let deadline = goal.deadline.as_ref()?;
        let state = self.goal_deadline_state_for_actor(goal, actor_def_name)?;
        let weeks_remaining = deadline.due_week as i64 - self.clock.week as i64;
        let label = match state.as_str() {
            "complete" => "Complete".to_owned(),
            "failed" => "Failed".to_owned(),
            "overdue" => "Overdue".to_owned(),
            "dueNow" => "Due now".to_owned(),
            _ => deadline
                .label
                .clone()
                .unwrap_or_else(|| format!("Due Week {}", deadline.due_week)),
        };
        Some(GoalDeadlineView {
            due_week: deadline.due_week,
            weeks_remaining,
            label,
            state,
        })
    }

    fn goal_consequence_view(&self, goal: &GoalDefinition) -> Option<GoalConsequenceView> {
        let consequence = goal.deadline_consequence.as_ref()?;
        let timing_label = goal_consequence_timing_label(&consequence.timing);
        Some(GoalConsequenceView {
            summary: consequence.summary.clone(),
            timing_label,
        })
    }

    fn ui_goal_hooks_for_actor(
        &self,
        actor_def_name: &str,
        picks: &[PlanPickInput],
        related_to: Option<&str>,
        limit: usize,
    ) -> std::result::Result<Vec<GoalHookView>, ApiErrorView> {
        let mut goals = self
            .goal_definitions
            .values()
            .filter(|goal| self.goal_visible_to_actor(goal, actor_def_name))
            .filter(|goal| {
                related_to.is_none_or(|def_name| {
                    goal.related_entities
                        .iter()
                        .any(|related| related == def_name)
                })
            })
            .map(|goal| {
                let links = goal
                    .related_entities
                    .iter()
                    .filter(|def_name| {
                        self.world.entity_for_def(def_name).is_some()
                            && !self.is_entity_hidden_from(def_name, actor_def_name)
                    })
                    .map(|def_name| self.ui_entity_link_view(def_name))
                    .collect::<Vec<_>>();
                let actions = self.ui_goal_actions_for_actor(goal, actor_def_name, picks, 4)?;
                Ok(GoalHookView {
                    id: goal.goal_id.clone(),
                    title: goal.display_name.clone(),
                    summary: goal.summary.clone(),
                    kind: goal.kind.clone(),
                    status: self.goal_status_for_actor(goal, actor_def_name),
                    presentation: goal.presentation.clone(),
                    priority: goal.priority,
                    links,
                    actions,
                    deadline: self.goal_deadline_view_for_actor(goal, actor_def_name),
                    consequence: self.goal_consequence_view(goal),
                })
            })
            .collect::<std::result::Result<Vec<_>, ApiErrorView>>()?;
        goals.sort_by(|left, right| {
            right
                .priority
                .cmp(&left.priority)
                .then_with(|| left.title.cmp(&right.title))
        });
        goals.truncate(limit);
        Ok(goals)
    }

    fn ui_goal_actions_for_actor(
        &self,
        goal: &GoalDefinition,
        actor_def_name: &str,
        picks: &[PlanPickInput],
        limit: usize,
    ) -> std::result::Result<Vec<UiActionCardView>, ApiErrorView> {
        let mut cards = Vec::new();
        let mut seen = Vec::new();
        let planned_counts = planned_action_counts(picks);
        if !goal.recommended_actions.is_empty() {
            let mut recommendations = goal.recommended_actions.iter().collect::<Vec<_>>();
            recommendations.sort_by(|left, right| {
                right
                    .priority
                    .cmp(&left.priority)
                    .then_with(|| left.action_id.cmp(&right.action_id))
                    .then_with(|| left.target_def_name.cmp(&right.target_def_name))
            });
            for recommendation in recommendations {
                let target_def_name = &recommendation.target_def_name;
                if self.is_entity_hidden_from(target_def_name, actor_def_name) {
                    continue;
                }
                let menu = self
                    .action_menu_known_to(actor_def_name, target_def_name)
                    .map_err(api_error_from_anyhow)?;
                if let Some(entry) = menu
                    .entries
                    .into_iter()
                    .find(|entry| entry.action_id == recommendation.action_id)
                {
                    if action_entry_is_target_mismatch(&entry) {
                        continue;
                    }
                    let key = format!("{}:{target_def_name}", recommendation.action_id);
                    if seen.iter().any(|existing| existing == &key) {
                        continue;
                    }
                    seen.push(key);
                    let target = self.ui_entity_link_view(target_def_name);
                    let mut card = self.ui_action_card_from_entry(entry, &target, &planned_counts);
                    card.recommendation_reason = Some(recommendation.reason.clone());
                    cards.push(card);
                }
            }
            sort_ui_action_cards(&mut cards);
            cards.truncate(limit);
            return Ok(cards);
        }
        for action_id in &goal.suggested_actions {
            for target_def_name in &goal.related_entities {
                if self.is_entity_hidden_from(target_def_name, actor_def_name) {
                    continue;
                }
                let menu = self
                    .action_menu_known_to(actor_def_name, target_def_name)
                    .map_err(api_error_from_anyhow)?;
                if let Some(entry) = menu
                    .entries
                    .into_iter()
                    .find(|entry| &entry.action_id == action_id)
                {
                    if action_entry_is_target_mismatch(&entry) {
                        continue;
                    }
                    let key = format!("{action_id}:{target_def_name}");
                    if seen.iter().any(|existing| existing == &key) {
                        continue;
                    }
                    seen.push(key);
                    let target = self.ui_entity_link_view(target_def_name);
                    cards.push(self.ui_action_card_from_entry(entry, &target, &planned_counts));
                }
            }
        }
        sort_ui_action_cards(&mut cards);
        cards.truncate(limit);
        Ok(cards)
    }

    fn ui_expected_consequence_for_plan_entry(&self, entry: &WeeklyPlanEntry) -> String {
        let target_name = self
            .world
            .entity_for_def(&entry.target_def_name)
            .map(|entity| description_field(entity, "name"))
            .unwrap_or_else(|| entry.target_name.clone());
        let category = self
            .actions
            .get(&entry.action_id)
            .and_then(|action| action.category.as_deref())
            .unwrap_or("life")
            .to_ascii_lowercase();

        let verb = if category.contains("academic") || category.contains("school") {
            "Build progress with"
        } else if category.contains("social") || category.contains("club") {
            "Deepen your connection to"
        } else if category.contains("sport") {
            "Push your momentum around"
        } else if category.contains("rumor") {
            "Move the thread around"
        } else if category.contains("self") {
            "Stabilize your week through"
        } else {
            "Spend focused time on"
        };
        format!("{verb} {target_name}.")
    }

    fn ui_page_kind_for_inspection(&self, inspection: &EntityInspectionView) -> String {
        if inspection.kind == "location" || inspection.tags.iter().any(|tag| tag == "location") {
            "place".to_owned()
        } else if inspection.kind == "rumor" || inspection.tags.iter().any(|tag| tag == "rumor") {
            "rumor".to_owned()
        } else if inspection.kind == "subject" || inspection.tags.iter().any(|tag| tag == "subject")
        {
            "subject".to_owned()
        } else if inspection
            .tags
            .iter()
            .any(|tag| tag == "club" || tag == "group")
        {
            "group".to_owned()
        } else if inspection.kind == "player"
            || inspection.kind == "student"
            || inspection
                .tags
                .iter()
                .any(|tag| tag == "student" || tag == "staff" || tag == "player")
        {
            "person".to_owned()
        } else {
            "generic".to_owned()
        }
    }

    fn ui_page_kind_for_reference(&self, reference: &EntityReferenceView) -> String {
        if reference.kind == "location" || reference.tags.iter().any(|tag| tag == "location") {
            "place".to_owned()
        } else if reference.kind == "rumor" || reference.tags.iter().any(|tag| tag == "rumor") {
            "rumor".to_owned()
        } else if reference.kind == "subject" || reference.tags.iter().any(|tag| tag == "subject") {
            "subject".to_owned()
        } else if reference
            .tags
            .iter()
            .any(|tag| tag == "club" || tag == "group")
        {
            "group".to_owned()
        } else if reference.kind == "player"
            || reference.kind == "student"
            || reference
                .tags
                .iter()
                .any(|tag| tag == "student" || tag == "staff" || tag == "player")
        {
            "person".to_owned()
        } else {
            "generic".to_owned()
        }
    }

    fn ui_subtitle_for_page(&self, inspection: &EntityInspectionView, page_kind: &str) -> String {
        match page_kind {
            "person" => inspection
                .tags
                .iter()
                .find(|tag| *tag == "student" || *tag == "staff" || *tag == "player")
                .map(|tag| ui_label(tag))
                .unwrap_or_else(|| "Person".to_owned()),
            "place" => "Place".to_owned(),
            "rumor" => "Rumor".to_owned(),
            "group" => "Group".to_owned(),
            "subject" => "Subject".to_owned(),
            _ => ui_label(&inspection.kind),
        }
    }

    fn ui_status_for_page(
        &self,
        inspection: &EntityInspectionView,
        page_kind: &str,
    ) -> Option<String> {
        match page_kind {
            "person" => {
                let stress = inspection_i64(inspection, "StudentState", "stress");
                let energy = inspection_i64(inspection, "StudentState", "energy");
                match (energy, stress) {
                    (Some(energy), _) if energy < 25 => Some("Tired".to_owned()),
                    (_, Some(stress)) if stress > 60 => Some("Stressed".to_owned()),
                    _ => Some("Steady".to_owned()),
                }
            }
            "rumor" => {
                inspection_i64(inspection, "Rumor", "heat").map(|heat| format!("Heat {heat}"))
            }
            "place" => Some("Somewhere you can act from".to_owned()),
            "subject" => Some("A path for growth".to_owned()),
            "group" => Some("A social circle".to_owned()),
            _ => None,
        }
    }

    fn ui_summary_for_page(
        &self,
        inspection: &EntityInspectionView,
        page_kind: &str,
    ) -> Vec<String> {
        if let Some(summary) = inspection_string(inspection, "Rumor", "summary") {
            return vec![summary];
        }
        let mut summary = Vec::new();
        if let Some(adjectives) = inspection_string_list(inspection, "Description", "adjectives") {
            if !adjectives.is_empty() {
                summary.push(format!(
                    "{} is known as {}.",
                    inspection.display_name,
                    adjectives.join(", ")
                ));
            }
        }
        if let Some(location) = &inspection.parent_location {
            summary.push(format!("Currently connected to {}.", location.display_name));
        }
        if summary.is_empty() {
            summary.push(format!(
                "{} is a known {} in your current life.",
                inspection.display_name, page_kind
            ));
        }
        summary
    }

    fn ui_related_links_for_inspection(
        &self,
        inspection: &EntityInspectionView,
        actor_def_name: &str,
    ) -> Vec<UiEntityLinkView> {
        let mut related = Vec::new();
        if let Some(parent) = &inspection.parent_location {
            push_unique_ui_link(&mut related, self.ui_link_from_reference(parent));
        }
        for child in &inspection.children {
            push_unique_ui_link(&mut related, self.ui_link_from_reference(child));
        }
        for relationship in &inspection.relationships {
            if relationship.source.def_name != inspection.def_name
                && !self.is_entity_hidden_from(&relationship.source.def_name, actor_def_name)
            {
                push_unique_ui_link(
                    &mut related,
                    self.ui_link_from_reference(&relationship.source),
                );
            }
            if relationship.target.def_name != inspection.def_name
                && !self.is_entity_hidden_from(&relationship.target.def_name, actor_def_name)
            {
                push_unique_ui_link(
                    &mut related,
                    self.ui_link_from_reference(&relationship.target),
                );
            }
        }
        if let Some(subject) = inspection_string(inspection, "Rumor", "subjectID") {
            push_unique_ui_link(&mut related, self.ui_entity_link_view(&subject));
        }
        if let Some(location) = inspection_string(inspection, "Rumor", "locationID") {
            push_unique_ui_link(&mut related, self.ui_entity_link_view(&location));
        }
        related
    }

    fn ui_primary_entity_actions(&self, actions: &[UiActionCardView]) -> Vec<UiActionCardView> {
        let mut primary: Vec<UiActionCardView> = actions
            .iter()
            .filter(|action| action.is_available)
            .take(4)
            .cloned()
            .collect();
        if primary.len() < 4 {
            for action in actions {
                if primary.iter().any(|existing| {
                    existing.action_id == action.action_id
                        && existing.target.def_name == action.target.def_name
                }) {
                    continue;
                }
                primary.push(action.clone());
                if primary.len() >= 4 {
                    break;
                }
            }
        }
        primary
    }

    fn ui_entity_action_groups(
        &self,
        page_kind: &str,
        actions: &[UiActionCardView],
    ) -> Vec<EntityActionGroupView> {
        let mut groups: IndexMap<String, Vec<UiActionCardView>> = IndexMap::new();
        for action in actions {
            let group_id = entity_action_group_id(page_kind, action);
            groups.entry(group_id).or_default().push(action.clone());
        }
        groups
            .into_iter()
            .map(|(id, actions)| {
                let (title, summary, tone) = entity_action_group_meta(&id);
                EntityActionGroupView {
                    id,
                    title: title.to_owned(),
                    summary: summary.to_owned(),
                    tone: tone.to_owned(),
                    actions,
                }
            })
            .collect()
    }

    fn ui_stat_signals_for_page(
        &self,
        inspection: &EntityInspectionView,
        page_kind: &str,
    ) -> Vec<StatSignalView> {
        let mut signals = Vec::new();
        if page_kind == "person" {
            for (component, field, token_id, label, tone, color, icon) in [
                (
                    "StudentState",
                    "energy",
                    "stat.energy",
                    "Energy",
                    "body",
                    "#1f8a70",
                    "EN",
                ),
                (
                    "StudentState",
                    "stress",
                    "stat.stress",
                    "Stress",
                    "pressure",
                    "#a44168",
                    "ST",
                ),
                (
                    "Academics",
                    "math",
                    "stat.math",
                    "Math",
                    "mind",
                    "#346fc4",
                    "MA",
                ),
                (
                    "Academics",
                    "science",
                    "stat.science",
                    "Science",
                    "mind",
                    "#2f7fa7",
                    "SC",
                ),
                (
                    "Academics",
                    "literature",
                    "stat.literature",
                    "Literature",
                    "story",
                    "#9b6a22",
                    "LT",
                ),
            ] {
                if let Some(value) = inspection_i64(inspection, component, field) {
                    signals.push(self.ui_stat_signal(
                        token_id,
                        label,
                        value,
                        Some(100),
                        tone,
                        color,
                        icon,
                    ));
                }
            }
        }
        if page_kind == "rumor" {
            if let Some(value) = inspection_i64(inspection, "Rumor", "heat") {
                signals.push(self.ui_stat_signal(
                    "stat.heat",
                    "Heat",
                    value,
                    Some(10),
                    "rumor",
                    "#b24b5d",
                    "HT",
                ));
            }
            if let Some(value) = inspection_i64(inspection, "Rumor", "credibility") {
                signals.push(self.ui_stat_signal(
                    "stat.credibility",
                    "Credibility",
                    value,
                    Some(10),
                    "truth",
                    "#66712f",
                    "CR",
                ));
            }
        }
        signals
    }

    fn ui_stat_signal(
        &self,
        token_id: &str,
        label: &str,
        value: i64,
        max: Option<i64>,
        tone: &str,
        color: &str,
        icon: &str,
    ) -> StatSignalView {
        StatSignalView {
            id: token_id.to_owned(),
            label: label.to_owned(),
            value,
            max,
            tone: tone.to_owned(),
            token: self.ui_token_view(token_id, label, tone, color, icon),
        }
    }

    fn ui_trait_signals_for_page(
        &self,
        inspection: &EntityInspectionView,
        page_kind: &str,
    ) -> Vec<TraitSignalView> {
        let mut traits = Vec::new();
        if page_kind == "person" {
            if let Some(values) = inspection_string_list(inspection, "StudentProfile", "traits") {
                for value in values {
                    self.push_trait_signal(&mut traits, &value, None);
                }
            }
        }
        for tag in &inspection.tags {
            if ui_tag_is_signal(tag) {
                self.push_trait_signal(&mut traits, tag, Some("Known signal from this page."));
            }
        }
        traits.truncate(6);
        traits
    }

    fn push_trait_signal(
        &self,
        traits: &mut Vec<TraitSignalView>,
        value: &str,
        summary: Option<&str>,
    ) {
        let id = format!(
            "trait.{}",
            value.to_ascii_lowercase().replace([' ', '-'], "_")
        );
        if traits.iter().any(|existing| existing.id == id) {
            return;
        }
        let label = ui_label(value);
        let fallback = self.ui_token_view("trait.default", "Trait", "identity", "#5d6b78", "TR");
        let token =
            self.ui_token_view(&id, &label, &fallback.tone, &fallback.color, &fallback.icon);
        traits.push(TraitSignalView {
            id,
            label,
            summary: summary.map(str::to_owned),
            tone: token.tone.clone(),
            token,
        });
    }

    fn ui_relationship_signals(
        &self,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> Vec<RelationshipSignalView> {
        if actor_def_name == target_def_name {
            return Vec::new();
        }
        let Some(relationship_id) = self
            .find_relationship_entity(actor_def_name, target_def_name)
            .or_else(|| self.find_relationship_entity(target_def_name, actor_def_name))
        else {
            return Vec::new();
        };
        let Some(data) = self
            .world
            .entity(relationship_id)
            .and_then(|entity| entity.components.get("Relationship"))
        else {
            return Vec::new();
        };
        let mut signals = Vec::new();
        for (field, label, tone, color, icon) in [
            ("trust", "Trust", "bond", "#1f8a70", "TR"),
            ("familiarity", "Familiarity", "social", "#2f7fa7", "FA"),
            ("respect", "Respect", "standing", "#9b6a22", "RP"),
        ] {
            if let Some(value) = data.get(field).and_then(Value::as_i64) {
                let token_id = format!("relationship.{field}");
                signals.push(RelationshipSignalView {
                    id: token_id.clone(),
                    label: label.to_owned(),
                    value,
                    direction: "Toward you".to_owned(),
                    tone: tone.to_owned(),
                    token: self.ui_token_view(&token_id, label, tone, color, icon),
                });
            }
        }
        signals
    }

    fn ui_relationship_summary(
        &self,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> Option<RelationshipSummaryView> {
        if actor_def_name == target_def_name {
            return None;
        }
        let relationship = self
            .find_relationship_entity(actor_def_name, target_def_name)
            .or_else(|| self.find_relationship_entity(target_def_name, actor_def_name))?;
        let data = self
            .world
            .entity(relationship)?
            .components
            .get("Relationship")?;
        let trust = data.get("trust").and_then(Value::as_i64);
        let familiarity = data.get("familiarity").and_then(Value::as_i64);
        let respect = data.get("respect").and_then(Value::as_i64);
        let best = [trust, familiarity, respect]
            .into_iter()
            .flatten()
            .max()
            .unwrap_or(0);
        let label = if best >= 60 {
            "Close".to_owned()
        } else if best >= 25 {
            "Familiar".to_owned()
        } else {
            "Distant".to_owned()
        };
        Some(RelationshipSummaryView {
            trust,
            familiarity,
            respect,
            label,
        })
    }

    fn ui_person_facts(&self, inspection: &EntityInspectionView) -> Vec<LabelValueView> {
        let mut facts = Vec::new();
        if let Some(traits) = inspection_string_list(inspection, "StudentProfile", "traits") {
            if !traits.is_empty() {
                facts.push(LabelValueView {
                    label: "Traits".to_owned(),
                    value: traits.join(", "),
                });
            }
        }
        for (component, field, label) in [
            ("StudentState", "energy", "Energy"),
            ("StudentState", "stress", "Stress"),
            ("Academics", "math", "Math"),
            ("Academics", "science", "Science"),
            ("Academics", "literature", "Literature"),
        ] {
            if let Some(value) = inspection_i64(inspection, component, field) {
                facts.push(LabelValueView {
                    label: label.to_owned(),
                    value: value.to_string(),
                });
            }
        }
        facts
    }

    fn ui_memories_for_person(
        &self,
        actor_def_name: &str,
        inspection: &EntityInspectionView,
    ) -> Vec<String> {
        let mut memories = Vec::new();
        if let Some(location) = &inspection.parent_location {
            memories.push(format!(
                "You know them from around {}.",
                location.display_name
            ));
        }
        if self
            .ui_relationship_summary(actor_def_name, &inspection.def_name)
            .is_some()
        {
            memories.push("You have a personal history with them.".to_owned());
        }
        memories
    }

    fn ui_current_situation_for_person(
        &self,
        actor_def_name: &str,
        inspection: &EntityInspectionView,
    ) -> std::result::Result<Option<String>, ApiErrorView> {
        for rumor in self.known_rumor_summaries_for_actor(actor_def_name)? {
            if rumor
                .subject
                .as_ref()
                .is_some_and(|subject| subject.def_name == inspection.def_name)
            {
                return Ok(Some(format!("Connected to {}.", rumor.display_name)));
            }
        }
        Ok(None)
    }

    fn ui_local_hooks_for_place(
        &self,
        actor_def_name: &str,
        inspection: &EntityInspectionView,
    ) -> std::result::Result<Vec<String>, ApiErrorView> {
        let mut hooks = Vec::new();
        for rumor in self.known_rumor_summaries_for_actor(actor_def_name)? {
            if rumor
                .location
                .as_ref()
                .is_some_and(|location| location.def_name == inspection.def_name)
            {
                hooks.push(format!("Rumor lead: {}", rumor.display_name));
            }
        }
        Ok(hooks)
    }

    fn ui_connected_places_for(&self, inspection: &EntityInspectionView) -> Vec<UiEntityLinkView> {
        let mut places = Vec::new();
        if let Some(parent) = &inspection.parent_location {
            push_unique_ui_link(&mut places, self.ui_link_from_reference(parent));
        }
        for child in &inspection.children {
            if self.ui_page_kind_for_reference(child) == "place" {
                push_unique_ui_link(&mut places, self.ui_link_from_reference(child));
            }
        }
        places
    }

    fn ui_rumor_section_for(
        &self,
        inspection: &EntityInspectionView,
    ) -> Option<RumorPageSectionView> {
        let heat = inspection_i64(inspection, "Rumor", "heat");
        let credibility = inspection_i64(inspection, "Rumor", "credibility");
        let subject = inspection_string(inspection, "Rumor", "subjectID")
            .map(|def_name| self.ui_entity_link_view(&def_name));
        let location = inspection_string(inspection, "Rumor", "locationID")
            .map(|def_name| self.ui_entity_link_view(&def_name));
        Some(RumorPageSectionView {
            heat,
            credibility,
            subject,
            location,
            recent_spread: Vec::new(),
        })
    }

    fn ui_subject_progress(
        &self,
        actor_def_name: &str,
        inspection: &EntityInspectionView,
    ) -> Vec<LabelValueView> {
        let subject_key = inspection
            .display_name
            .to_ascii_lowercase()
            .replace(' ', "_");
        self.component_i64(actor_def_name, "Academics", &subject_key)
            .map(|value| {
                vec![LabelValueView {
                    label: "Current progress".to_owned(),
                    value: value.to_string(),
                }]
            })
            .unwrap_or_default()
    }

    fn ui_generic_facts(&self, inspection: &EntityInspectionView) -> Vec<LabelValueView> {
        let mut facts = Vec::new();
        if !inspection.tags.is_empty() {
            facts.push(LabelValueView {
                label: "Known tags".to_owned(),
                value: inspection
                    .tags
                    .iter()
                    .map(|tag| ui_label(tag))
                    .collect::<Vec<_>>()
                    .join(", "),
            });
        }
        if let Some(location) = &inspection.parent_location {
            facts.push(LabelValueView {
                label: "Location".to_owned(),
                value: location.display_name.clone(),
            });
        }
        facts
    }

    fn component_value(
        &self,
        entity_def_name: &str,
        component_name: &str,
        field: &str,
    ) -> Option<&Value> {
        self.world
            .entity_for_def(entity_def_name)?
            .components
            .get(component_name)?
            .get(field)
    }

    fn component_i64(
        &self,
        entity_def_name: &str,
        component_name: &str,
        field: &str,
    ) -> Option<i64> {
        self.component_value(entity_def_name, component_name, field)
            .and_then(Value::as_i64)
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

    fn known_rumor_view(
        &self,
        topic: &KnowledgeTopicDefinition,
        rumor_def_name: &str,
    ) -> Option<KnownRumorView> {
        let rumor_entity = self.world.entity_for_def(rumor_def_name)?;
        let rumor = rumor_entity.components.get("Rumor")?;
        let subject = rumor
            .get("subjectID")
            .and_then(Value::as_str)
            .map(|def_name| self.entity_reference_view(def_name));
        let location = rumor
            .get("locationID")
            .and_then(Value::as_str)
            .map(|def_name| self.entity_reference_view(def_name));

        Some(KnownRumorView {
            knowledge_id: topic.knowledge_id.clone(),
            display_name: topic.display_name.clone(),
            rumor: self.entity_reference_view(rumor_def_name),
            subject,
            location,
            heat: rumor.get("heat").and_then(Value::as_i64),
            credibility: rumor.get("credibility").and_then(Value::as_i64),
            summary: rumor
                .get("summary")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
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
        } else if entity.components.contains_key("PopulationGroup")
            || tags.contains(&"population_group")
        {
            "population_group"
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
                self.action_menu_entry_for_action(
                    action,
                    actor_id,
                    target_id,
                    actor_def_name,
                    target_def_name,
                )
            })
            .collect();

        Ok(ActionMenu {
            actor_def_name: actor_def_name.to_owned(),
            target_def_name: target_def_name.to_owned(),
            entries,
        })
    }

    fn action_menu_entry_for_action(
        &self,
        action: &ActionDefinition,
        actor_id: EntityId,
        target_id: EntityId,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> ActionMenuEntry {
        let mut locked_reasons = Vec::new();

        if !self
            .world
            .matches_target_query(actor_id, target_id, &action.valid_target_query)
        {
            locked_reasons.push(LockedReason {
                code: "target_query".to_owned(),
                message: "This action is meant for a different kind of target.".to_owned(),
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
            presentation: action.presentation.clone(),
            cost: action.cost.clone(),
            is_available: locked_reasons.is_empty(),
            locked_reasons,
        }
    }

    fn action_is_available_for_action(
        &self,
        action: &ActionDefinition,
        actor_id: EntityId,
        target_id: EntityId,
        actor_def_name: &str,
        target_def_name: &str,
    ) -> bool {
        self.world
            .matches_target_query(actor_id, target_id, &action.valid_target_query)
            && action.requirements.iter().all(|requirement| {
                self.requirement_locked_reason(requirement, actor_def_name, target_def_name)
                    .is_none()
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

    pub fn simulation_detail_report(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
    ) -> std::result::Result<SimulationDetailReport, NpcPlanningError> {
        let player = self
            .world
            .entity_for_def(player_actor_def_name)
            .ok_or_else(|| NpcPlanningError::UnknownActor {
                actor_def_name: player_actor_def_name.to_owned(),
            })?;
        let player_tags = tag_values(&player.components);
        if !player_tags.contains(&"student") {
            return Err(NpcPlanningError::NonNpcActor {
                actor_def_name: player_actor_def_name.to_owned(),
            });
        }

        let rules =
            self.simulation_detail_rules()
                .map_err(|message| NpcPlanningError::PlannerFailed {
                    actor_def_name: player_actor_def_name.to_owned(),
                    message,
                })?;
        let npc_actor_def_names = self.npc_actor_def_names();
        let npc_count = npc_actor_def_names.len();
        let mut candidates = npc_actor_def_names
            .iter()
            .map(|actor_def_name| {
                self.simulation_detail_candidate(
                    actor_def_name,
                    player_actor_def_name,
                    player_picks,
                    &rules,
                )
            })
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|message| NpcPlanningError::PlannerFailed {
                actor_def_name: player_actor_def_name.to_owned(),
                message,
            })?;

        let small_world = npc_count <= rules.small_world_full_planning_npc_limit;
        let mut planned_def_names = IndexMap::<String, ()>::new();
        if small_world {
            for def_name in &npc_actor_def_names {
                planned_def_names.insert(def_name.clone(), ());
            }
        } else {
            let forced = candidates
                .iter()
                .filter(|candidate| candidate.forced_planned)
                .map(|candidate| candidate.actor_def_name.clone())
                .collect::<Vec<_>>();
            for def_name in forced {
                planned_def_names.insert(def_name, ());
            }

            let mut ranked = candidates
                .iter()
                .filter(|candidate| !planned_def_names.contains_key(&candidate.actor_def_name))
                .collect::<Vec<_>>();
            ranked.sort_by(|left, right| simulation_detail_candidate_cmp(left, right));
            for candidate in ranked {
                if planned_def_names.len() >= rules.active_npc_limit {
                    break;
                }
                planned_def_names.insert(candidate.actor_def_name.clone(), ());
            }
        }

        let mut planned_focus_def_names = IndexMap::<String, ()>::new();
        for candidate in &candidates {
            if candidate.forced_focus {
                planned_focus_def_names.insert(candidate.actor_def_name.clone(), ());
            }
        }
        let mut focus_ranked = candidates
            .iter()
            .filter(|candidate| {
                planned_def_names.contains_key(&candidate.actor_def_name)
                    && !planned_focus_def_names.contains_key(&candidate.actor_def_name)
            })
            .collect::<Vec<_>>();
        focus_ranked.sort_by(|left, right| simulation_detail_candidate_cmp(left, right));
        for candidate in focus_ranked {
            if planned_focus_def_names.len() >= rules.focus_npc_limit {
                break;
            }
            if candidate.score > rules.scores.fallback || small_world {
                planned_focus_def_names.insert(candidate.actor_def_name.clone(), ());
            }
        }

        let mut tier_counts = IndexMap::from_iter([
            ("0".to_owned(), 0usize),
            ("1".to_owned(), 0usize),
            ("2".to_owned(), 0usize),
            ("3".to_owned(), 0usize),
        ]);
        let mut estimated_candidate_workload = 0usize;
        let mut assignments = Vec::with_capacity(candidates.len());
        for candidate in candidates.drain(..) {
            let is_planned = planned_def_names.contains_key(&candidate.actor_def_name);
            let mut tier = if is_planned { 2 } else { 0 };
            if planned_focus_def_names.contains_key(&candidate.actor_def_name) {
                tier = 3;
            } else if !is_planned
                && (candidate.minimum_tier >= 1
                    || candidate.score > rules.scores.fallback
                    || candidate.reasons.len() > 1)
            {
                tier = 1;
            }
            tier = tier.max(candidate.minimum_tier);
            if is_planned {
                estimated_candidate_workload += candidate.estimated_candidate_workload;
            }
            if let Some(count) = tier_counts.get_mut(&tier.to_string()) {
                *count += 1;
            }
            assignments.push(SimulationDetailAssignment {
                actor: self.entity_reference_view(&candidate.actor_def_name),
                tier,
                is_planned,
                score: candidate.score,
                reasons: candidate.reasons,
            });
        }

        assignments.sort_by(|left, right| {
            right
                .tier
                .cmp(&left.tier)
                .then_with(|| right.score.cmp(&left.score))
                .then_with(|| left.actor.def_name.cmp(&right.actor.def_name))
        });

        Ok(SimulationDetailReport {
            player: self.entity_reference_view(player_actor_def_name),
            npc_count,
            planned_npc_count: planned_def_names.len(),
            tier_counts,
            assignments,
            estimated_candidate_workload,
        })
    }

    pub fn active_npc_actor_def_names(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
    ) -> std::result::Result<Vec<String>, NpcPlanningError> {
        let report = self.simulation_detail_report(player_actor_def_name, player_picks)?;
        let planned = report
            .assignments
            .iter()
            .filter(|assignment| assignment.is_planned)
            .map(|assignment| assignment.actor.def_name.as_str())
            .collect::<HashSet<_>>();

        Ok(self
            .npc_actor_def_names()
            .into_iter()
            .filter(|def_name| planned.contains(def_name.as_str()))
            .collect())
    }

    pub fn build_active_npc_weekly_plans(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
    ) -> std::result::Result<Vec<NpcWeeklyPlan>, NpcPlanningError> {
        let active_actor_def_names =
            self.active_npc_actor_def_names(player_actor_def_name, player_picks)?;
        let plans = active_actor_def_names
            .into_par_iter()
            .map(|actor_def_name| self.build_npc_weekly_plan(&actor_def_name))
            .collect::<Vec<_>>();

        plans.into_iter().collect()
    }

    fn npc_candidate_def_names_for_action(
        &self,
        action: &ActionDefinition,
        actor_def_name: &str,
        current_travel_node: Option<&str>,
        travel_rules: &TravelRules,
        target_travel_nodes: &IndexMap<String, Option<String>>,
        diagnostics: &mut Vec<NpcCandidateProviderDiagnostic>,
    ) -> Vec<String> {
        let sources = self.npc_candidate_provider_sources(action);
        let mut seen = IndexMap::<String, ()>::new();
        let mut candidates = Vec::new();

        for source in sources {
            let source_name = source.source.clone();
            let mut source_candidates = self.npc_candidate_source_def_names(
                actor_def_name,
                &source,
                current_travel_node,
                travel_rules,
                target_travel_nodes,
            );
            source_candidates.retain(|def_name| {
                self.world
                    .entity_for_def(def_name)
                    .is_some_and(|entity| npc_candidate_matches_source_filters(entity, &source))
            });
            if let Some(max_candidates) = source.max_candidates {
                source_candidates.truncate(max_candidates);
            }

            let mut added_count = 0;
            for def_name in source_candidates {
                if seen.contains_key(&def_name) {
                    continue;
                }
                seen.insert(def_name.clone(), ());
                candidates.push(def_name);
                added_count += 1;
            }

            record_npc_candidate_provider_diagnostic(
                diagnostics,
                &action.action_id,
                &source_name,
                added_count,
            );
        }

        candidates
    }

    fn npc_candidate_provider_sources(
        &self,
        action: &ActionDefinition,
    ) -> Vec<NpcCandidateProviderSource> {
        if let Some(provider) = &action.npc_candidate_provider {
            return provider.sources.clone();
        }

        if action.valid_target_query.target.as_deref() == Some("self") {
            return vec![NpcCandidateProviderSource {
                source: "self".to_owned(),
                ..NpcCandidateProviderSource::default()
            }];
        }

        if let Some(target_def_name) = action
            .valid_target_query
            .target
            .as_ref()
            .filter(|target| target.as_str() != "self")
        {
            return vec![NpcCandidateProviderSource {
                source: "fixedDefNames".to_owned(),
                fixed_def_names: vec![target_def_name.clone()],
                ..NpcCandidateProviderSource::default()
            }];
        }

        vec![NpcCandidateProviderSource {
            source: "fallbackAllEntities".to_owned(),
            ..NpcCandidateProviderSource::default()
        }]
    }

    fn npc_candidate_source_def_names(
        &self,
        actor_def_name: &str,
        source: &NpcCandidateProviderSource,
        current_travel_node: Option<&str>,
        travel_rules: &TravelRules,
        target_travel_nodes: &IndexMap<String, Option<String>>,
    ) -> Vec<String> {
        match npc_candidate_provider_source_kind(&source.source) {
            Some(NpcCandidateProviderSourceKind::SelfTarget) => vec![actor_def_name.to_owned()],
            Some(NpcCandidateProviderSourceKind::FixedDefNames) => source.fixed_def_names.clone(),
            Some(NpcCandidateProviderSourceKind::ByTags) => {
                if let Some(tag) = source.all_tags.first() {
                    return collect_npc_candidate_def_names(
                        self.world
                            .entities_with_tag(tag)
                            .iter()
                            .filter_map(|entity_id| self.world.entity(*entity_id)),
                        source,
                    );
                }
                if !source.any_tags.is_empty() {
                    let mut seen = IndexMap::<String, ()>::new();
                    let mut candidates = Vec::new();
                    for tag in &source.any_tags {
                        for entity_id in self.world.entities_with_tag(tag) {
                            let Some(entity) = self.world.entity(*entity_id) else {
                                continue;
                            };
                            if seen.contains_key(&entity.def_name) {
                                continue;
                            }
                            if !npc_candidate_matches_source_filters(entity, source) {
                                continue;
                            }
                            seen.insert(entity.def_name.clone(), ());
                            candidates.push(entity.def_name.clone());
                            if source
                                .max_candidates
                                .is_some_and(|max_candidates| candidates.len() >= max_candidates)
                            {
                                return candidates;
                            }
                        }
                    }
                    return candidates;
                }
                collect_npc_candidate_def_names(self.world.entities.iter(), source)
            }
            Some(NpcCandidateProviderSourceKind::SameLocation) => {
                let Some(actor) = self.world.entity_for_def(actor_def_name) else {
                    return Vec::new();
                };
                let Some(parent_def_name) = location_parent_id_from_components(&actor.components)
                else {
                    return Vec::new();
                };
                collect_npc_candidate_def_names(
                    self.world
                        .children_of(parent_def_name)
                        .iter()
                        .filter_map(|entity_id| self.world.entity(*entity_id)),
                    source,
                )
            }
            Some(NpcCandidateProviderSourceKind::RelationshipTargets) => self
                .world
                .relationships_from(actor_def_name)
                .iter()
                .filter_map(|entity_id| {
                    let relationship = self
                        .world
                        .entity(*entity_id)?
                        .components
                        .get("Relationship")?;
                    let source_def_name = relationship.get("sourceID").and_then(Value::as_str)?;
                    let target_def_name = relationship.get("targetID").and_then(Value::as_str)?;
                    if source_def_name != actor_def_name {
                        return None;
                    }
                    self.world.entity_for_def(target_def_name)
                })
                .filter(|entity| npc_candidate_matches_source_filters(entity, source))
                .take(source.max_candidates.unwrap_or(usize::MAX))
                .map(|entity| entity.def_name.clone())
                .collect(),
            Some(NpcCandidateProviderSourceKind::NearbyTravel) => {
                let Some(from_travel_node) = current_travel_node else {
                    return Vec::new();
                };
                let max_weekly_actions = source.max_weekly_travel_actions.unwrap_or(1);
                let mut travel_node_candidates = Vec::<(u64, String)>::new();
                for entity_id in self.world.entities_with_component("TravelNode") {
                    let Some(entity) = self.world.entity(*entity_id) else {
                        continue;
                    };
                    let Ok(Some(travel)) =
                        self.shortest_travel_path(from_travel_node, &entity.def_name, travel_rules)
                    else {
                        continue;
                    };
                    if travel.weekly_action_cost <= max_weekly_actions {
                        travel_node_candidates
                            .push((travel.weekly_action_cost, entity.def_name.clone()));
                    }
                }
                travel_node_candidates
                    .sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));
                let mut seen = IndexMap::<String, ()>::new();
                let mut candidates = Vec::new();
                for (_, travel_node_def_name) in travel_node_candidates {
                    if let Some(entity) = self.world.entity_for_def(&travel_node_def_name) {
                        if !seen.contains_key(&travel_node_def_name)
                            && npc_candidate_matches_source_filters(entity, source)
                        {
                            seen.insert(travel_node_def_name.clone(), ());
                            candidates.push(travel_node_def_name.clone());
                        }
                    }
                    if source
                        .max_candidates
                        .is_some_and(|max_candidates| candidates.len() >= max_candidates)
                    {
                        break;
                    }
                    if !seen.contains_key(&travel_node_def_name) {
                        seen.insert(travel_node_def_name.clone(), ());
                    }
                    for child_id in self.world.children_of(&travel_node_def_name) {
                        let Some(child) = self.world.entity(*child_id) else {
                            continue;
                        };
                        if seen.contains_key(&child.def_name) {
                            continue;
                        }
                        if !npc_candidate_matches_source_filters(child, source) {
                            continue;
                        }
                        seen.insert(child.def_name.clone(), ());
                        candidates.push(child.def_name.clone());
                        if source
                            .max_candidates
                            .is_some_and(|max_candidates| candidates.len() >= max_candidates)
                        {
                            break;
                        }
                    }
                }
                if candidates.is_empty() {
                    self.world
                        .entities
                        .iter()
                        .filter_map(|entity| {
                            let target_travel_node = target_travel_nodes
                                .get(&entity.def_name)
                                .cloned()
                                .unwrap_or_else(|| self.travel_node_for_entity(&entity.def_name))?;
                            (target_travel_node == from_travel_node
                                && npc_candidate_matches_source_filters(entity, source))
                            .then(|| entity.def_name.clone())
                        })
                        .take(source.max_candidates.unwrap_or(usize::MAX))
                        .collect()
                } else {
                    candidates
                }
            }
            None => self
                .world
                .entities
                .iter()
                .map(|entity| entity.def_name.clone())
                .collect(),
        }
    }

    fn simulation_detail_rules(&self) -> std::result::Result<SimulationDetailRules, String> {
        simulation_detail_rules_from_configs(&self.configs)
    }

    fn simulation_detail_candidate(
        &self,
        actor_def_name: &str,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
        rules: &SimulationDetailRules,
    ) -> std::result::Result<SimulationDetailCandidate, String> {
        let actor = self
            .world
            .entity_for_def(actor_def_name)
            .ok_or_else(|| format!("unknown NPC actor `{actor_def_name}`"))?;
        let mut reasons = Vec::new();
        let mut score = 0;
        let mut minimum_tier = simulation_detail_minimum_tier(actor)?;
        let mut forced_planned = simulation_detail_force_planned(actor)?;
        let mut forced_focus = false;

        if forced_planned {
            push_simulation_detail_reason(
                &mut reasons,
                "force_planned",
                "SimulationDetail.forcePlanned keeps this actor in full weekly planning.",
                rules.scores.forced,
            );
            score += rules.scores.forced;
        }

        if let Some(tier) = minimum_tier {
            push_simulation_detail_reason(
                &mut reasons,
                "minimum_tier",
                format!("SimulationDetail.minimumTier requests tier {tier}."),
                rules.scores.minimum_tier,
            );
            score += rules.scores.minimum_tier;
            if tier >= 2 {
                forced_planned = true;
            }
            if tier >= 3 {
                forced_focus = true;
            }
        } else {
            minimum_tier = Some(0);
        }

        if player_picks
            .iter()
            .any(|pick| pick.target_def_name == actor_def_name)
        {
            forced_planned = true;
            forced_focus = true;
            push_simulation_detail_reason(
                &mut reasons,
                "player_pick_target",
                "The player directly targeted this actor in the draft week.",
                rules.scores.player_pick_target,
            );
            score += rules.scores.player_pick_target;
        }

        if self.same_location(actor_def_name, player_actor_def_name) {
            push_simulation_detail_reason(
                &mut reasons,
                "same_location",
                "This actor starts in the same physical location as the player.",
                rules.scores.same_location,
            );
            score += rules.scores.same_location;
        }

        if let Some(max_value) = self.max_relationship_field_between(
            player_actor_def_name,
            actor_def_name,
            &rules.relationship_fields,
        ) {
            if max_value >= rules.player_relationship_minimum {
                let reason_score = rules.scores.player_relationship + max_value.min(100);
                push_simulation_detail_reason(
                    &mut reasons,
                    "player_relationship",
                    format!("Existing relationship with the player has notable value {max_value}."),
                    reason_score,
                );
                score += reason_score;
            }
        }

        if let Some(max_value) =
            self.max_relationship_field_for_actor(actor_def_name, &rules.relationship_fields)
        {
            if max_value >= rules.high_relationship_minimum {
                let reason_score = rules.scores.high_relationship + max_value.min(100);
                push_simulation_detail_reason(
                    &mut reasons,
                    "high_relationship",
                    format!("This actor has a high-value relationship field of {max_value}."),
                    reason_score,
                );
                score += reason_score;
            }
        }

        if self.actor_has_story_relevance(actor_def_name, &rules.story_tags) {
            push_simulation_detail_reason(
                &mut reasons,
                "story_relevance",
                "This actor is connected to a configured story or rumor signal.",
                rules.scores.story_tag,
            );
            score += rules.scores.story_tag;
        }

        if self.shares_player_group(actor_def_name, player_actor_def_name) {
            push_simulation_detail_reason(
                &mut reasons,
                "group_overlap",
                "This actor shares a club or group marker with the player.",
                rules.scores.club_overlap,
            );
            score += rules.scores.club_overlap;
        }

        push_simulation_detail_reason(
            &mut reasons,
            "fallback",
            "Deterministic fallback priority.",
            rules.scores.fallback,
        );
        score += rules.scores.fallback;

        Ok(SimulationDetailCandidate {
            actor_def_name: actor_def_name.to_owned(),
            minimum_tier: minimum_tier.unwrap_or(0),
            forced_planned,
            forced_focus,
            score,
            estimated_candidate_workload: self.estimate_npc_candidate_workload(actor_def_name),
            reasons,
        })
    }

    fn same_location(&self, left_def_name: &str, right_def_name: &str) -> bool {
        let left_parent = self
            .world
            .entity_for_def(left_def_name)
            .and_then(|entity| location_parent_id_from_components(&entity.components));
        let right_parent = self
            .world
            .entity_for_def(right_def_name)
            .and_then(|entity| location_parent_id_from_components(&entity.components));
        left_parent.is_some() && left_parent == right_parent
    }

    fn max_relationship_field_between(
        &self,
        left_def_name: &str,
        right_def_name: &str,
        fields: &[String],
    ) -> Option<i64> {
        let mut seen = HashSet::new();
        [
            self.find_relationship_entity(left_def_name, right_def_name),
            self.find_relationship_entity(right_def_name, left_def_name),
        ]
        .into_iter()
        .flatten()
        .filter_map(|entity_id| {
            if !seen.insert(entity_id) {
                return None;
            }
            self.world
                .entity(entity_id)
                .and_then(|entity| entity.components.get("Relationship"))
                .and_then(|relationship| max_relationship_field_value(relationship, fields))
        })
        .max()
    }

    fn max_relationship_field_for_actor(
        &self,
        actor_def_name: &str,
        fields: &[String],
    ) -> Option<i64> {
        let mut seen = HashSet::new();
        self.world
            .relationships_from(actor_def_name)
            .iter()
            .chain(self.world.relationships_to(actor_def_name).iter())
            .filter_map(|entity_id| {
                if !seen.insert(*entity_id) {
                    return None;
                }
                self.world
                    .entity(*entity_id)
                    .and_then(|entity| entity.components.get("Relationship"))
                    .and_then(|relationship| max_relationship_field_value(relationship, fields))
            })
            .max()
    }

    fn actor_has_story_relevance(&self, actor_def_name: &str, story_tags: &[String]) -> bool {
        let Some(actor) = self.world.entity_for_def(actor_def_name) else {
            return false;
        };
        let actor_tags = tag_values(&actor.components);
        if story_tags
            .iter()
            .any(|tag| actor_tags.contains(&tag.as_str()))
        {
            return true;
        }
        if actor
            .components
            .get("SimulationDetail")
            .and_then(|detail| detail.get("storyFocus"))
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            return true;
        }
        self.world.entities.iter().any(|entity| {
            entity
                .components
                .get("Rumor")
                .and_then(|rumor| rumor.get("subjectID"))
                .and_then(Value::as_str)
                .is_some_and(|subject| subject == actor_def_name)
        })
    }

    fn shares_player_group(&self, actor_def_name: &str, player_actor_def_name: &str) -> bool {
        let actor_group = self
            .world
            .entity_for_def(actor_def_name)
            .and_then(|entity| student_profile_club_id(&entity.components));
        let player_group = self
            .world
            .entity_for_def(player_actor_def_name)
            .and_then(|entity| student_profile_club_id(&entity.components));
        if actor_group.is_some() && actor_group == player_group {
            return true;
        }

        let Some(actor) = self.world.entity_for_def(actor_def_name) else {
            return false;
        };
        let Some(player) = self.world.entity_for_def(player_actor_def_name) else {
            return false;
        };
        let actor_tags = tag_values(&actor.components);
        let player_tags = tag_values(&player.components);
        actor_tags.iter().any(|tag| {
            !matches!(*tag, "student" | "player" | "classmate" | "generated")
                && player_tags.contains(tag)
        })
    }

    fn estimate_npc_candidate_workload(&self, actor_def_name: &str) -> usize {
        let current_travel_node = self.travel_node_for_entity(actor_def_name);
        self.actions
            .values()
            .map(|action| {
                self.npc_candidate_provider_sources(action)
                    .iter()
                    .map(|source| {
                        self.estimate_npc_candidate_source_workload(
                            actor_def_name,
                            source,
                            current_travel_node.as_deref(),
                        )
                    })
                    .sum::<usize>()
                    .max(1)
            })
            .sum()
    }

    fn estimate_npc_candidate_source_workload(
        &self,
        actor_def_name: &str,
        source: &NpcCandidateProviderSource,
        current_travel_node: Option<&str>,
    ) -> usize {
        let unlimited = usize::MAX;
        let estimate = match npc_candidate_provider_source_kind(&source.source) {
            Some(NpcCandidateProviderSourceKind::SelfTarget) => 1,
            Some(NpcCandidateProviderSourceKind::FixedDefNames) => source.fixed_def_names.len(),
            Some(NpcCandidateProviderSourceKind::ByTags) => {
                if let Some(tag) = source.all_tags.first() {
                    self.world.entities_with_tag(tag).len()
                } else if !source.any_tags.is_empty() {
                    source
                        .any_tags
                        .iter()
                        .map(|tag| self.world.entities_with_tag(tag).len())
                        .sum()
                } else {
                    self.world.entities.len()
                }
            }
            Some(NpcCandidateProviderSourceKind::SameLocation) => self
                .world
                .entity_for_def(actor_def_name)
                .and_then(|entity| location_parent_id_from_components(&entity.components))
                .map(|parent| self.world.children_of(parent).len())
                .unwrap_or(0),
            Some(NpcCandidateProviderSourceKind::RelationshipTargets) => {
                self.world.relationships_from(actor_def_name).len()
            }
            Some(NpcCandidateProviderSourceKind::NearbyTravel) => {
                if current_travel_node.is_some() {
                    self.world.entities_with_component("TravelNode").len()
                } else {
                    0
                }
            }
            None => self.world.entities.len(),
        };

        estimate.min(source.max_candidates.unwrap_or(unlimited))
    }

    pub fn build_npc_weekly_plans(
        &self,
    ) -> std::result::Result<Vec<NpcWeeklyPlan>, NpcPlanningError> {
        let plans = self
            .npc_actor_def_names()
            .into_iter()
            .collect::<Vec<_>>()
            .into_par_iter()
            .map(|actor_def_name| self.build_npc_weekly_plan(&actor_def_name))
            .collect::<Vec<_>>();

        plans.into_iter().collect()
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
        let actor_id = self
            .world
            .entity_id_for_def(actor_def_name)
            .ok_or_else(|| NpcPlanningError::UnknownActor {
                actor_def_name: actor_def_name.to_owned(),
            })?;
        let actor_tags = tag_values(&actor.components);
        if !actor_tags.contains(&"student") || actor_tags.contains(&"player") {
            return Err(NpcPlanningError::NonNpcActor {
                actor_def_name: actor_def_name.to_owned(),
            });
        }

        let mut picks = Vec::new();
        let mut selected_candidate_scores = Vec::new();
        let mut provider_diagnostics = Vec::new();
        let mut considered_candidate_count = 0;
        let mut used = 0;
        let mut validation_game = self.clone();
        let mut current_travel_node = self.travel_node_for_entity(actor_def_name);
        let travel_rules = match self.travel_rules() {
            Ok(travel_rules) => travel_rules,
            Err(message) => {
                if self.configs.contains_key("core.travel_rules") {
                    return Err(NpcPlanningError::PlannerFailed {
                        actor_def_name: actor_def_name.to_owned(),
                        message,
                    });
                }
                default_travel_rules()
            }
        };
        let max_slots = self.weekly_action_budget() as usize;
        let budget = self.weekly_action_budget();
        let scored_actions = self
            .actions
            .values()
            .map(|action| {
                let action_weekly_cost =
                    weekly_action_cost(action).ok_or_else(|| NpcPlanningError::PlannerFailed {
                        actor_def_name: actor_def_name.to_owned(),
                        message: format!(
                            "action {} has invalid or missing cost.weeklyActions",
                            action.action_id
                        ),
                    })?;
                NpcAiScoring::from_action(action)
                    .map(|scoring| (action, scoring, action_weekly_cost))
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let target_travel_nodes = self
            .world
            .entities
            .iter()
            .map(|entity| {
                (
                    entity.def_name.clone(),
                    self.travel_node_for_entity(&entity.def_name),
                )
            })
            .collect::<IndexMap<_, _>>();

        for _ in 0..max_slots {
            let mut best_candidate = None::<NpcCandidate>;
            let slot = picks.len() + 1;

            for (action, scoring, action_weekly_cost) in &scored_actions {
                let candidate_def_names = validation_game.npc_candidate_def_names_for_action(
                    action,
                    actor_def_name,
                    current_travel_node.as_deref(),
                    &travel_rules,
                    &target_travel_nodes,
                    &mut provider_diagnostics,
                );

                for target_def_name in candidate_def_names {
                    let Some(target_id) = validation_game.world.entity_id_for_def(&target_def_name)
                    else {
                        continue;
                    };
                    if validation_game.world.entity(target_id).is_none() {
                        continue;
                    }
                    if !validation_game.action_is_available_for_action(
                        action,
                        actor_id,
                        target_id,
                        actor_def_name,
                        &target_def_name,
                    ) {
                        continue;
                    }

                    considered_candidate_count += 1;
                    let Ok(travel_plan) = validation_game.travel_for_plan_entry(
                        slot,
                        action,
                        actor_def_name,
                        &target_def_name,
                        current_travel_node.as_deref(),
                        &travel_rules,
                        Some(&target_travel_nodes),
                    ) else {
                        continue;
                    };
                    let travel_weekly_cost = travel_plan
                        .travel
                        .as_ref()
                        .map(|travel| travel.weekly_action_cost)
                        .unwrap_or(0);
                    let total_weekly_cost = *action_weekly_cost + travel_weekly_cost;
                    if used + total_weekly_cost > budget {
                        continue;
                    }

                    let score = self.score_npc_candidate(
                        &scoring,
                        &action.action_id,
                        actor_def_name,
                        &target_def_name,
                        &picks,
                    );
                    let candidate = NpcCandidate {
                        action_id: action.action_id.clone(),
                        display_name: action.display_name.clone(),
                        target_def_name: target_def_name.clone(),
                        target_name: self.entity_label(&target_def_name).to_owned(),
                        score,
                        action_weekly_cost: *action_weekly_cost,
                        travel_weekly_cost,
                        total_weekly_cost,
                        travel: travel_plan.travel,
                        next_travel_node: travel_plan.next_travel_node,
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
            used += best_candidate.total_weekly_cost;
            if let Some(next_travel_node) = best_candidate.next_travel_node.clone() {
                current_travel_node = Some(next_travel_node);
            }
            validation_game.apply_plan_entry_state_for_future_validation(
                actor_def_name,
                &WeeklyPlanEntry {
                    slot,
                    action_id: best_candidate.action_id.clone(),
                    display_name: best_candidate.display_name.clone(),
                    target_def_name: best_candidate.target_def_name.clone(),
                    target_name: best_candidate.target_name.clone(),
                    weekly_action_cost: best_candidate.action_weekly_cost,
                    action_weekly_cost: best_candidate.action_weekly_cost,
                    travel_weekly_cost: best_candidate.travel_weekly_cost,
                    total_weekly_cost: best_candidate.total_weekly_cost,
                    travel: best_candidate.travel.clone(),
                },
            );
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
            provider_diagnostics,
        })
    }

    pub fn build_weekly_schedule(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
    ) -> std::result::Result<WeeklySchedule, WeeklyScheduleError> {
        self.build_weekly_schedule_observed(player_actor_def_name, player_picks, &mut |_| {})
    }

    pub fn build_weekly_schedule_observed<F>(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
        progress: &mut F,
    ) -> std::result::Result<WeeklySchedule, WeeklyScheduleError>
    where
        F: FnMut(ResolveWeekProgress),
    {
        progress(ResolveWeekProgress::new(
            ResolveWeekProgressPhase::ValidatingPlan,
            "Validating the weekly plan...",
        ));
        let player_plan = self.build_weekly_plan(player_actor_def_name, player_picks);
        if !player_plan.is_valid {
            return Err(WeeklyScheduleError::InvalidPlayerPlan { plan: player_plan });
        }

        progress(ResolveWeekProgress::new(
            ResolveWeekProgressPhase::SelectingSimulationDetail,
            "Selecting who needs full simulation detail...",
        ));
        let simulation_detail_report = self
            .simulation_detail_report(player_actor_def_name, player_picks)
            .map_err(|source| WeeklyScheduleError::NpcPlanning { source })?;
        progress(ResolveWeekProgress::new(
            ResolveWeekProgressPhase::PlanningNpcs,
            format!(
                "Planning weeks for {} active NPCs...",
                simulation_detail_report.planned_npc_count
            ),
        ));
        let npc_plans = self
            .build_active_npc_weekly_plans(player_actor_def_name, player_picks)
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
            simulation_detail_report,
        })
    }

    pub fn resolve_week(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
    ) -> std::result::Result<WeekResolution, WeekResolutionFailure> {
        self.resolve_week_observed(player_actor_def_name, player_picks, &mut |_| {})
    }

    pub fn resolve_week_observed<F>(
        &self,
        player_actor_def_name: &str,
        player_picks: &[PlanPickInput],
        progress: &mut F,
    ) -> std::result::Result<WeekResolution, WeekResolutionFailure>
    where
        F: FnMut(ResolveWeekProgress),
    {
        let schedule =
            self.build_weekly_schedule_observed(player_actor_def_name, player_picks, progress)?;
        let mut resolved_game = self.clone();
        let mut rounds = Vec::new();
        let mut commands = Vec::new();
        let mut events = Vec::new();
        let mut reactions = Vec::new();
        let mut rumor_spreads = Vec::new();
        let mut aggregate_updates = Vec::new();
        let mut goal_deadlines = Vec::new();
        let mut changes = Vec::new();
        let mut output_requests = Vec::new();
        let mut rendered_text = Vec::new();
        let mut errors = Vec::new();
        let mut next_event_sequence = 1;
        let mut next_reaction_sequence = 1;
        let mut next_rumor_spread_sequence = 1;
        let mut next_aggregate_update_sequence = 1;
        let mut next_round_start_events = Vec::<EventRecord>::new();
        let reaction_observer_def_names = schedule
            .actor_plans
            .iter()
            .map(|plan| plan.actor_def_name.clone())
            .collect::<HashSet<_>>();

        for round_number in 1..=schedule.round_count {
            progress(ResolveWeekProgress::with_position(
                ResolveWeekProgressPhase::ResolvingRound,
                format!(
                    "Resolving round {round_number} of {}...",
                    schedule.round_count
                ),
                round_number,
                schedule.round_count,
            ));
            let mut round = RoundResolution {
                round: round_number,
                actor_results: Vec::new(),
                commands: Vec::new(),
                events: Vec::new(),
                reactions: Vec::new(),
                rumor_spreads: Vec::new(),
                aggregate_updates: Vec::new(),
                changes: Vec::new(),
                output_requests: Vec::new(),
                rendered_text: Vec::new(),
                errors: Vec::new(),
            };

            if !next_round_start_events.is_empty() {
                progress(ResolveWeekProgress::with_position(
                    ResolveWeekProgressPhase::ResolvingRound,
                    format!("Preparing start-of-round reactions for round {round_number}..."),
                    round_number,
                    schedule.round_count,
                ));
                let mut start_reactions = resolved_game.reaction_records_for_events(
                    round_number,
                    ReactionTiming::NextRoundStart,
                    &next_round_start_events,
                    &mut next_reaction_sequence,
                    Some(&reaction_observer_def_names),
                );
                if !start_reactions.is_empty() {
                    progress(ResolveWeekProgress::with_position(
                        ResolveWeekProgressPhase::ResolvingRound,
                        format!(
                            "Applying {} start-of-round reactions for round {round_number}...",
                            start_reactions.len()
                        ),
                        round_number,
                        schedule.round_count,
                    ));
                }
                let start_reaction_command_count = reaction_command_count(&start_reactions);
                resolved_game.apply_reaction_records_observed(
                    &mut start_reactions,
                    &mut |current, total| {
                        progress(ResolveWeekProgress::with_position(
                            ResolveWeekProgressPhase::ResolvingRound,
                            format!(
                                "Applying start-of-round reactions for round {round_number}: {current} of {total} commands..."
                            ),
                            current,
                            total,
                        ));
                    },
                    start_reaction_command_count,
                );
                append_reactions_to_round(&mut round, start_reactions);
                if !round.errors.is_empty() {
                    commands.extend(round.commands.clone());
                    reactions.extend(round.reactions.clone());
                    rumor_spreads.extend(round.rumor_spreads.clone());
                    aggregate_updates.extend(round.aggregate_updates.clone());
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
            progress(ResolveWeekProgress::with_position(
                ResolveWeekProgressPhase::ResolvingRound,
                format!("Resolving {actor_count} actor actions for round {round_number}..."),
                round_number,
                schedule.round_count,
            ));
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

                progress(ResolveWeekProgress::with_position(
                    ResolveWeekProgressPhase::ResolvingRound,
                    format!("Preparing same-round reactions for round {round_number}..."),
                    round_number,
                    schedule.round_count,
                ));
                let mut same_round_reactions = resolved_game.reaction_records_for_events(
                    round_number,
                    ReactionTiming::SameRoundPost,
                    &round.events,
                    &mut next_reaction_sequence,
                    Some(&reaction_observer_def_names),
                );
                if !same_round_reactions.is_empty() {
                    progress(ResolveWeekProgress::with_position(
                        ResolveWeekProgressPhase::ResolvingRound,
                        format!(
                            "Applying {} same-round reactions for round {round_number}...",
                            same_round_reactions.len()
                        ),
                        round_number,
                        schedule.round_count,
                    ));
                }
                let same_round_reaction_command_count =
                    reaction_command_count(&same_round_reactions);
                resolved_game.apply_reaction_records_observed(
                    &mut same_round_reactions,
                    &mut |current, total| {
                        progress(ResolveWeekProgress::with_position(
                            ResolveWeekProgressPhase::ResolvingRound,
                            format!(
                                "Applying same-round reactions for round {round_number}: {current} of {total} commands..."
                            ),
                            current,
                            total,
                        ));
                    },
                    same_round_reaction_command_count,
                );
                append_reactions_to_round(&mut round, same_round_reactions);
                progress(ResolveWeekProgress::with_position(
                    ResolveWeekProgressPhase::ResolvingRound,
                    format!("Spreading rumors for round {round_number}..."),
                    round_number,
                    schedule.round_count,
                ));
                let mut round_rumor_spreads = resolved_game.rumor_spread_records_for_events(
                    round_number,
                    &round.events,
                    &mut next_rumor_spread_sequence,
                    &rumor_spreads,
                );
                resolved_game.apply_rumor_spread_records(&mut round_rumor_spreads);
                append_rumor_spreads_to_round(&mut round, round_rumor_spreads);

                commands.extend(round.commands.clone());
                events.extend(round.events.clone());
                reactions.extend(round.reactions.clone());
                rumor_spreads.extend(round.rumor_spreads.clone());
                aggregate_updates.extend(round.aggregate_updates.clone());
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

        progress(ResolveWeekProgress::new(
            ResolveWeekProgressPhase::Finalizing,
            "Finalizing reactions, rumor spread, and Chronicle data...",
        ));

        if errors.is_empty() && !next_round_start_events.is_empty() {
            let mut cleanup_round = RoundResolution {
                round: schedule.round_count + 1,
                actor_results: Vec::new(),
                commands: Vec::new(),
                events: Vec::new(),
                reactions: Vec::new(),
                rumor_spreads: Vec::new(),
                aggregate_updates: Vec::new(),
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
                Some(&reaction_observer_def_names),
            );
            if !cleanup_reactions.is_empty() {
                progress(ResolveWeekProgress::new(
                    ResolveWeekProgressPhase::Finalizing,
                    format!(
                        "Applying {} final delayed reactions...",
                        cleanup_reactions.len()
                    ),
                ));
                let cleanup_reaction_command_count = reaction_command_count(&cleanup_reactions);
                resolved_game.apply_reaction_records_observed(
                    &mut cleanup_reactions,
                    &mut |current, total| {
                        progress(ResolveWeekProgress::new(
                            ResolveWeekProgressPhase::Finalizing,
                            format!(
                                "Applying final delayed reactions: {current} of {total} commands..."
                            ),
                        ));
                    },
                    cleanup_reaction_command_count,
                );
                append_reactions_to_round(&mut cleanup_round, cleanup_reactions);
                commands.extend(cleanup_round.commands.clone());
                reactions.extend(cleanup_round.reactions.clone());
                rumor_spreads.extend(cleanup_round.rumor_spreads.clone());
                aggregate_updates.extend(cleanup_round.aggregate_updates.clone());
                changes.extend(cleanup_round.changes.clone());
                errors.extend(cleanup_round.errors.clone());
                rounds.push(cleanup_round);
            }
        }

        if errors.is_empty() {
            progress(ResolveWeekProgress::new(
                ResolveWeekProgressPhase::Finalizing,
                "Applying weekly rumor spread...",
            ));
            let mut weekly_end_spreads = resolved_game.weekly_end_rumor_spread_records(
                schedule.round_count + 1,
                &mut next_rumor_spread_sequence,
            );
            resolved_game.apply_rumor_spread_records(&mut weekly_end_spreads);
            if !weekly_end_spreads.is_empty() {
                let mut weekly_end_holder = RoundResolution {
                    round: rounds
                        .last()
                        .map(|round| round.round)
                        .unwrap_or(schedule.round_count + 1),
                    actor_results: Vec::new(),
                    commands: Vec::new(),
                    events: Vec::new(),
                    reactions: Vec::new(),
                    rumor_spreads: Vec::new(),
                    aggregate_updates: Vec::new(),
                    changes: Vec::new(),
                    output_requests: Vec::new(),
                    rendered_text: Vec::new(),
                    errors: Vec::new(),
                };
                append_rumor_spreads_to_round(&mut weekly_end_holder, weekly_end_spreads);
                rumor_spreads.extend(weekly_end_holder.rumor_spreads.clone());
                changes.extend(weekly_end_holder.changes.clone());
                errors.extend(weekly_end_holder.errors.clone());
                if let Some(last_round) = rounds.last_mut() {
                    last_round
                        .rumor_spreads
                        .extend(weekly_end_holder.rumor_spreads);
                    last_round.changes.extend(weekly_end_holder.changes);
                    last_round.errors.extend(weekly_end_holder.errors);
                } else {
                    rounds.push(weekly_end_holder);
                }
            }
        }

        if errors.is_empty() {
            progress(ResolveWeekProgress::new(
                ResolveWeekProgressPhase::Finalizing,
                "Applying weekly aggregate updates...",
            ));
            let planned_actor_def_names = schedule
                .actor_plans
                .iter()
                .map(|plan| plan.actor_def_name.clone())
                .collect::<HashSet<_>>();
            let mut records = resolved_game.aggregate_update_records(
                AggregateUpdateTiming::WeeklyEnd,
                &schedule.simulation_detail_report,
                &planned_actor_def_names,
                &events,
                &mut next_aggregate_update_sequence,
            );
            resolved_game.apply_aggregate_update_records(&mut records);
            if !records.is_empty() {
                let mut aggregate_holder = RoundResolution {
                    round: rounds
                        .last()
                        .map(|round| round.round)
                        .unwrap_or(schedule.round_count + 1),
                    actor_results: Vec::new(),
                    commands: Vec::new(),
                    events: Vec::new(),
                    reactions: Vec::new(),
                    rumor_spreads: Vec::new(),
                    aggregate_updates: records,
                    changes: Vec::new(),
                    output_requests: Vec::new(),
                    rendered_text: Vec::new(),
                    errors: Vec::new(),
                };
                for record in &aggregate_holder.aggregate_updates {
                    aggregate_holder.changes.extend(record.changes.clone());
                }
                aggregate_updates.extend(aggregate_holder.aggregate_updates.clone());
                changes.extend(aggregate_holder.changes.clone());
                if let Some(last_round) = rounds.last_mut() {
                    last_round
                        .aggregate_updates
                        .extend(aggregate_holder.aggregate_updates);
                    last_round.changes.extend(aggregate_holder.changes);
                } else {
                    rounds.push(aggregate_holder);
                }
            }
        }

        if errors.is_empty() {
            resolved_game.clock.tick = resolved_game.clock.tick.saturating_add(1);
            resolved_game.clock.week = resolved_game.clock.week.saturating_add(1);
            let final_week = resolved_game.clock.week;
            let deadline_slot = schedule.round_count + 2;
            let mut records = resolved_game.resolve_goal_deadlines_for_actor(
                &schedule.player_plan.actor_def_name,
                final_week,
                deadline_slot,
                &mut next_event_sequence,
            );
            for record in &records {
                commands.extend(record.commands.clone());
                events.extend(record.events.clone());
                changes.extend(record.changes.clone());
                output_requests.extend(record.output_requests.clone());
                rendered_text.extend(record.rendered_text.clone());
                errors.extend(record.errors.clone());
            }
            goal_deadlines.append(&mut records);
        }

        Ok(WeekResolution {
            schedule,
            rounds,
            commands,
            events,
            reactions,
            rumor_spreads,
            aggregate_updates,
            goal_deadlines,
            changes,
            output_requests,
            rendered_text,
            errors,
            resolved_game,
        })
    }

    fn resolve_goal_deadlines_for_actor(
        &mut self,
        actor_def_name: &str,
        final_week: u64,
        slot: usize,
        next_event_sequence: &mut usize,
    ) -> Vec<GoalDeadlineResolution> {
        let goals = self.goal_definitions.values().cloned().collect::<Vec<_>>();
        let mut records = Vec::new();

        for goal in goals {
            if !self.goal_visible_to_actor(&goal, actor_def_name)
                || self.goal_completed_for_actor(&goal, actor_def_name)
            {
                continue;
            }
            let Some(deadline) = goal.deadline.as_ref() else {
                continue;
            };
            if final_week < deadline.due_week {
                continue;
            }

            let state_index = self.ensure_goal_runtime_state(&goal.goal_id, actor_def_name);
            let was_missed = self.goal_states[state_index].missed_at_week.is_some();
            let already_applied = self.goal_states[state_index]
                .consequence_applied_at_week
                .is_some();
            if already_applied {
                continue;
            }
            if !was_missed {
                self.goal_states[state_index].missed_at_week = Some(final_week);
            }

            let consequence = goal.deadline_consequence.as_ref();
            let delay_weeks = consequence
                .map(|consequence| effective_goal_consequence_delay_weeks(&consequence.timing))
                .unwrap_or(0);
            let apply_week = deadline.due_week.saturating_add(delay_weeks);
            let should_apply = consequence.is_some() && final_week >= apply_week;

            if was_missed && !should_apply {
                continue;
            }

            let primary_entity = consequence
                .and_then(|consequence| consequence.primary_entity.as_deref())
                .or_else(|| goal.related_entities.first().map(String::as_str))
                .unwrap_or(actor_def_name);
            let action_id = format!("goal:{}", goal.goal_id);
            let mut commands = Vec::new();
            let mut command_errors = Vec::new();
            let missed_this_resolution = !was_missed;

            if missed_this_resolution {
                commands.push(goal_deadline_event_command(
                    slot,
                    &action_id,
                    "core.event.goal_deadline_missed",
                    actor_def_name,
                    primary_entity,
                    &goal,
                    deadline.due_week,
                    consequence.map(|consequence| consequence.summary.as_str()),
                ));
            }

            if let Some(consequence) = consequence.filter(|_| should_apply) {
                let entry = WeeklyPlanEntry {
                    slot,
                    action_id: action_id.clone(),
                    display_name: goal.display_name.clone(),
                    target_def_name: primary_entity.to_owned(),
                    target_name: self.entity_label(primary_entity).to_owned(),
                    weekly_action_cost: 0,
                    action_weekly_cost: 0,
                    travel_weekly_cost: 0,
                    total_weekly_cost: 0,
                    travel: None,
                };
                for effect in &consequence.effects {
                    match effect_to_command(
                        &self.effect_definitions,
                        actor_def_name,
                        &entry,
                        effect,
                    ) {
                        Ok(command) => commands.push(command),
                        Err(error) => command_errors.push(error),
                    }
                }
                if command_errors.is_empty() {
                    commands.push(goal_deadline_event_command(
                        slot,
                        &action_id,
                        "core.event.goal_consequence_applied",
                        actor_def_name,
                        primary_entity,
                        &goal,
                        deadline.due_week,
                        Some(consequence.summary.as_str()),
                    ));
                }
            }

            let status = if should_apply { "failed" } else { "overdue" }.to_owned();
            let summary = consequence
                .map(|consequence| consequence.summary.clone())
                .unwrap_or_else(|| "The goal deadline was missed.".to_owned());
            let message = goal_deadline_resolution_message(&goal, &status, &summary, apply_week);
            let mut record = GoalDeadlineResolution {
                goal_id: goal.goal_id.clone(),
                actor_def_name: actor_def_name.to_owned(),
                title: goal.display_name.clone(),
                due_week: deadline.due_week,
                status,
                message,
                summary,
                commands: commands.clone(),
                events: Vec::new(),
                changes: Vec::new(),
                output_requests: Vec::new(),
                rendered_text: Vec::new(),
                errors: command_errors,
            };

            if record.errors.is_empty() && !commands.is_empty() {
                let (events, changes, output_requests, rendered_text, errors) =
                    self.apply_goal_deadline_commands(&commands, next_event_sequence);
                record.events = events;
                record.changes = changes;
                record.output_requests = output_requests;
                record.rendered_text = rendered_text;
                record.errors = errors;
            }

            if should_apply && record.errors.is_empty() {
                let state_index = self.ensure_goal_runtime_state(&goal.goal_id, actor_def_name);
                self.goal_states[state_index].consequence_applied_at_week = Some(final_week);
            }

            records.push(record);
        }

        records
    }

    fn apply_goal_deadline_commands(
        &mut self,
        commands: &[Command],
        next_event_sequence: &mut usize,
    ) -> (
        Vec<EventRecord>,
        Vec<StateChange>,
        Vec<OutputRequest>,
        Vec<RenderedText>,
        Vec<ResolutionError>,
    ) {
        let mut scratch = self.clone();
        let mut events = Vec::new();
        let mut changes = Vec::new();
        let mut output_requests = Vec::new();
        let mut rendered_text = Vec::new();
        let mut errors = Vec::new();

        for command in commands {
            if let Some(output_request) = command.output_request() {
                output_requests.push(output_request);
            } else if matches!(command, Command::EmitEvent { .. }) {
                match scratch.event_record_for_command(command, *next_event_sequence) {
                    Ok(event) => {
                        events.push(event);
                        *next_event_sequence += 1;
                    }
                    Err(error) => errors.push(error),
                }
            } else {
                match scratch.apply_command(command) {
                    Ok(command_changes) => changes.extend(command_changes),
                    Err(error) => errors.push(error),
                }
            }
        }

        if errors.is_empty() {
            for output_request in &output_requests {
                match scratch.render_output_request(output_request) {
                    Ok(rendered) => rendered_text.push(rendered),
                    Err(error) => errors.push(error),
                }
            }
        }

        if errors.is_empty() {
            *self = scratch;
        }

        (events, changes, output_requests, rendered_text, errors)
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
                None,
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
        target_travel_nodes: Option<&IndexMap<String, Option<String>>>,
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

        let target_travel_node = target_travel_nodes
            .and_then(|nodes| nodes.get(target_def_name).cloned())
            .unwrap_or_else(|| self.travel_node_for_entity(target_def_name));
        let Some(target_travel_node) = target_travel_node else {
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

                self.modify_component_field_by_id(
                    relationship_entity,
                    "Relationship",
                    field,
                    *delta,
                )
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

        self.modify_component_field_by_id(entity_id, component, field, delta)
    }

    fn modify_component_field_by_id(
        &mut self,
        entity_id: EntityId,
        component: &str,
        field: &str,
        delta: i64,
    ) -> std::result::Result<Vec<StateChange>, ResolutionError> {
        let entity = self.world.entity_mut(entity_id).ok_or_else(|| {
            ResolutionError::UnknownEffectEntity {
                slot: 0,
                action_id: "internal".to_owned(),
                entity_ref: format!("entity#{}", entity_id.0),
            }
        })?;
        let entity_def_name = entity.def_name.clone();

        let component_value = entity
            .components
            .entry(component.to_owned())
            .or_insert_with(|| Value::Object(Default::default()));
        let Some(component_object) = component_value.as_object_mut() else {
            return Err(ResolutionError::InvalidComponentShape {
                entity_def_name,
                component: component.to_owned(),
            });
        };

        let before = component_object
            .get(field)
            .cloned()
            .unwrap_or_else(|| Value::Number(0.into()));
        let Some(before_i64) = before.as_i64() else {
            return Err(ResolutionError::NonNumericField {
                entity_def_name,
                component: component.to_owned(),
                field: field.to_owned(),
            });
        };
        let after_i64 = before_i64 + delta;
        let after = Value::Number(after_i64.into());
        component_object.insert(field.to_owned(), after.clone());

        Ok(vec![StateChange {
            entity_def_name,
            component: component.to_owned(),
            field: field.to_owned(),
            before,
            after,
        }])
    }

    fn modify_component_field_capped(
        &mut self,
        entity_def_name: &str,
        component: &str,
        field: &str,
        delta: i64,
        min_value: Option<i64>,
        max_value: Option<i64>,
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
        let mut after_i64 = before_i64 + delta;
        if let Some(min_value) = min_value {
            after_i64 = after_i64.max(min_value);
        }
        if let Some(max_value) = max_value {
            after_i64 = after_i64.min(max_value);
        }
        if after_i64 == before_i64 {
            return Ok(Vec::new());
        }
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
        let relationship_key = relationship_pair_key(source_def_name, target_def_name);
        if let Some(entity_id) = self
            .world
            .relationship_index
            .get(&relationship_key)
            .copied()
        {
            return Some(entity_id);
        }

        self.world
            .entities_with_component("Relationship")
            .iter()
            .find_map(|entity_id| {
                let entity = self.world.entity(*entity_id)?;
                relationship_pair_from_components(&entity.components).and_then(
                    |(source_id, target_id)| {
                        if source_id == source_def_name && target_id == target_def_name {
                            Some(*entity_id)
                        } else {
                            None
                        }
                    },
                )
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

        self.world.push_runtime_entity(RuntimeEntity {
            id: next_id,
            def_name,
            components,
        });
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
        allowed_observers: Option<&HashSet<String>>,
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
                    if let Some(allowed_observers) = allowed_observers {
                        if !allowed_observers.contains(&observer_def_name)
                            && observer_def_name != event.source
                            && observer_def_name != event.target
                        {
                            continue;
                        }
                    }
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

    fn apply_reaction_records_observed<F>(
        &mut self,
        records: &mut [ReactionRecord],
        progress: &mut F,
        total_commands: usize,
    ) where
        F: FnMut(usize, usize),
    {
        let mut scratch = self.clone();
        let mut record_changes = vec![Vec::<StateChange>::new(); records.len()];
        let mut has_error = records.iter().any(|record| !record.errors.is_empty());
        let mut applied_commands = 0usize;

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
                applied_commands = applied_commands.saturating_add(1);
                if total_commands > 0
                    && (applied_commands == total_commands || applied_commands % 500 == 0)
                {
                    progress(applied_commands, total_commands);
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

    fn rumor_spread_records_for_events(
        &self,
        round: usize,
        events: &[EventRecord],
        next_sequence: &mut usize,
        week_records_so_far: &[RumorSpreadRecord],
    ) -> Vec<RumorSpreadRecord> {
        let mut records = Vec::new();

        for event in events {
            for rule in self.rumor_propagation_rules.values() {
                if rumor_propagation_timing(&rule.trigger.timing)
                    != Some(RumorPropagationTiming::Event)
                {
                    continue;
                }
                if !rumor_propagation_trigger_matches(rule, event) {
                    continue;
                }
                let Some(topic) = self.rumor_topic_for_rule_and_event(rule, event) else {
                    continue;
                };
                let rumor_def_name = topic.related_rumor.clone();
                let candidates =
                    self.rumor_recipient_candidates(rule, event, topic, week_records_so_far);
                for candidate in candidates {
                    records.push(RumorSpreadRecord {
                        sequence: *next_sequence,
                        round,
                        rule_id: rule.rule_id.clone(),
                        event_sequence: Some(event.sequence),
                        rumor: rumor_def_name.clone(),
                        knowledge_id: Some(topic.knowledge_id.clone()),
                        source: Some(event.source.clone()),
                        recipient: Some(candidate.recipient_def_name),
                        location: Some(event.location.clone()),
                        score: candidate.score,
                        reasons: candidate.reasons,
                        changes: Vec::new(),
                        message: String::new(),
                    });
                    *next_sequence += 1;
                }
            }
        }

        records
    }

    fn weekly_end_rumor_spread_records(
        &self,
        round: usize,
        next_sequence: &mut usize,
    ) -> Vec<RumorSpreadRecord> {
        let mut records = Vec::new();
        for rule in self.rumor_propagation_rules.values() {
            if rumor_propagation_timing(&rule.trigger.timing)
                != Some(RumorPropagationTiming::WeeklyEnd)
            {
                continue;
            }
            if rule.rumor_effect.weekly_decay_delta == 0 {
                continue;
            }
            for entity in &self.world.entities {
                if !entity.components.contains_key("Rumor") {
                    continue;
                }
                records.push(RumorSpreadRecord {
                    sequence: *next_sequence,
                    round,
                    rule_id: rule.rule_id.clone(),
                    event_sequence: None,
                    rumor: Some(entity.def_name.clone()),
                    knowledge_id: None,
                    source: None,
                    recipient: None,
                    location: rumor_location_id(entity).map(str::to_owned),
                    score: 0,
                    reasons: vec![RumorSpreadReason {
                        code: "weekly_end".to_owned(),
                        message: "The week ended.".to_owned(),
                        score: 0,
                    }],
                    changes: Vec::new(),
                    message: String::new(),
                });
                *next_sequence += 1;
            }
        }
        records
    }

    fn rumor_topic_for_rule_and_event(
        &self,
        rule: &RumorPropagationRuleDefinition,
        event: &EventRecord,
    ) -> Option<&KnowledgeTopicDefinition> {
        if let Some(knowledge_id) = rule.knowledge_effect.knowledge_id.as_deref() {
            return self.knowledge_definitions.get(knowledge_id);
        }
        let rumor_def_name = event.payload.get("rumor").and_then(Value::as_str)?;
        self.knowledge_definitions
            .values()
            .find(|topic| topic.related_rumor.as_deref() == Some(rumor_def_name))
    }

    fn rumor_recipient_candidates(
        &self,
        rule: &RumorPropagationRuleDefinition,
        event: &EventRecord,
        topic: &KnowledgeTopicDefinition,
        week_records_so_far: &[RumorSpreadRecord],
    ) -> Vec<RumorRecipientCandidate> {
        let Some(scope) = rumor_recipient_scope(&rule.recipient_query.scope) else {
            return Vec::new();
        };
        let mut recipient_def_names = Vec::new();

        match scope {
            RumorRecipientScope::SameLocation => {
                for entity_id in self.world.children_of(&event.location) {
                    if let Some(entity) = self.world.entity(*entity_id) {
                        recipient_def_names.push(entity.def_name.clone());
                    }
                }
            }
            RumorRecipientScope::RelationshipTargets => {
                let anchor = rule.recipient_query.anchor.as_deref().unwrap_or("source");
                let Some(anchor_def_name) = resolve_rumor_entity_ref(anchor, None, event, None)
                else {
                    return Vec::new();
                };
                let outgoing = rule
                    .recipient_query
                    .relationship_direction
                    .as_deref()
                    .unwrap_or("outgoing")
                    != "incoming";
                let relationship_ids = if outgoing {
                    self.world.relationships_from(&anchor_def_name)
                } else {
                    self.world.relationships_to(&anchor_def_name)
                };
                for entity_id in relationship_ids {
                    let Some(relationship) = self
                        .world
                        .entity(*entity_id)
                        .and_then(|entity| entity.components.get("Relationship"))
                    else {
                        continue;
                    };
                    let source = relationship.get("sourceID").and_then(Value::as_str);
                    let target = relationship.get("targetID").and_then(Value::as_str);
                    match (source, target, outgoing) {
                        (Some(source), Some(target), true) if source == anchor_def_name => {
                            recipient_def_names.push(target.to_owned())
                        }
                        (Some(source), Some(target), false) if target == anchor_def_name => {
                            recipient_def_names.push(source.to_owned())
                        }
                        _ => {}
                    }
                }
            }
            RumorRecipientScope::Clubmates => {
                let anchor = rule.recipient_query.anchor.as_deref().unwrap_or("source");
                let Some(anchor_def_name) = resolve_rumor_entity_ref(anchor, None, event, None)
                else {
                    return Vec::new();
                };
                let Some(anchor_entity) = self.world.entity_for_def(&anchor_def_name) else {
                    return Vec::new();
                };
                let Some(club_id) = student_profile_club_id(&anchor_entity.components) else {
                    return Vec::new();
                };
                for entity in &self.world.entities {
                    if student_profile_club_id(&entity.components) == Some(club_id) {
                        recipient_def_names.push(entity.def_name.clone());
                    }
                }
            }
            RumorRecipientScope::RumorSubject => {
                if let Some(rumor_def_name) = topic.related_rumor.as_deref() {
                    if let Some(subject) = self
                        .world
                        .entity_for_def(rumor_def_name)
                        .and_then(rumor_subject_id)
                    {
                        recipient_def_names.push(subject.to_owned());
                    }
                }
            }
            RumorRecipientScope::RumorLocationChildren => {
                if let Some(rumor_def_name) = topic.related_rumor.as_deref() {
                    if let Some(location) = self
                        .world
                        .entity_for_def(rumor_def_name)
                        .and_then(rumor_location_id)
                    {
                        for entity_id in self.world.children_of(location) {
                            if let Some(entity) = self.world.entity(*entity_id) {
                                recipient_def_names.push(entity.def_name.clone());
                            }
                        }
                    }
                }
            }
            RumorRecipientScope::AllNamedActors => {
                for entity in &self.world.entities {
                    recipient_def_names.push(entity.def_name.clone());
                }
            }
        }

        let mut seen = HashSet::new();
        let mut candidates = Vec::new();
        let per_week_count = |recipient_def_name: &str| {
            week_records_so_far
                .iter()
                .filter(|record| {
                    record.rule_id == rule.rule_id
                        && record.knowledge_id.as_deref() == Some(&topic.knowledge_id)
                        && record.recipient.as_deref() == Some(recipient_def_name)
                })
                .count()
        };

        for recipient_def_name in recipient_def_names {
            if !seen.insert(recipient_def_name.clone()) {
                continue;
            }
            if rule
                .recipient_query
                .max_recipients_per_week
                .is_some_and(|max| per_week_count(&recipient_def_name) >= max)
            {
                continue;
            }
            if !self.rumor_recipient_matches(rule, event, topic, &recipient_def_name) {
                continue;
            }
            candidates.push(self.score_rumor_recipient(rule, event, topic, &recipient_def_name));
        }

        candidates.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then_with(|| left.recipient_def_name.cmp(&right.recipient_def_name))
        });
        if let Some(max) = rule.recipient_query.max_recipients_per_event {
            candidates.truncate(max);
        }
        candidates
    }

    fn rumor_recipient_matches(
        &self,
        rule: &RumorPropagationRuleDefinition,
        event: &EventRecord,
        topic: &KnowledgeTopicDefinition,
        recipient_def_name: &str,
    ) -> bool {
        if rule.recipient_query.exclude_source && recipient_def_name == event.source {
            return false;
        }
        if rule.recipient_query.exclude_target && recipient_def_name == event.target {
            return false;
        }
        let Some(entity) = self.world.entity_for_def(recipient_def_name) else {
            return false;
        };
        if !entity.components.contains_key("Knowledge") {
            return false;
        }
        for component in &rule.recipient_query.all_components {
            if !entity.components.contains_key(component) {
                return false;
            }
        }
        let tags = tag_values(&entity.components);
        if !rule
            .recipient_query
            .all_tags
            .iter()
            .all(|tag| tags.contains(&tag.as_str()))
        {
            return false;
        }
        if !rule.recipient_query.any_tags.is_empty()
            && !rule
                .recipient_query
                .any_tags
                .iter()
                .any(|tag| tags.contains(&tag.as_str()))
        {
            return false;
        }
        if rule.recipient_query.only_missing_knowledge
            && self
                .actor_knows_topic(recipient_def_name, &topic.knowledge_id)
                .unwrap_or(false)
        {
            return false;
        }
        true
    }

    fn score_rumor_recipient(
        &self,
        rule: &RumorPropagationRuleDefinition,
        event: &EventRecord,
        topic: &KnowledgeTopicDefinition,
        recipient_def_name: &str,
    ) -> RumorRecipientCandidate {
        let mut score = rule.scoring.base_score;
        let mut reasons = Vec::new();
        push_rumor_spread_reason(&mut reasons, "base", "Base rumor spread score.", score);

        if let Some(rumor_def_name) = topic.related_rumor.as_deref() {
            if let Some(rumor) = self
                .world
                .entity_for_def(rumor_def_name)
                .and_then(|entity| entity.components.get("Rumor"))
            {
                if let Some(heat) = rumor.get("heat").and_then(Value::as_i64) {
                    let value = heat * rule.scoring.rumor_heat_weight;
                    score += value;
                    push_rumor_spread_reason(&mut reasons, "rumor_heat", "Rumor heat.", value);
                }
                if let Some(credibility) = rumor.get("credibility").and_then(Value::as_i64) {
                    let value = credibility * rule.scoring.rumor_credibility_weight;
                    score += value;
                    push_rumor_spread_reason(
                        &mut reasons,
                        "rumor_credibility",
                        "Rumor credibility.",
                        value,
                    );
                }
            }
        }

        if self
            .world
            .entity_for_def(recipient_def_name)
            .and_then(|entity| location_parent_id_from_components(&entity.components))
            == Some(event.location.as_str())
        {
            score += rule.scoring.same_location_score;
            push_rumor_spread_reason(
                &mut reasons,
                "same_location",
                "Recipient is in the event location.",
                rule.scoring.same_location_score,
            );
        }

        if self.actors_share_club(&event.source, recipient_def_name) {
            score += rule.scoring.club_overlap_score;
            push_rumor_spread_reason(
                &mut reasons,
                "club_overlap",
                "Recipient shares a club or group with the source.",
                rule.scoring.club_overlap_score,
            );
        }

        if let Some(relationship) = self
            .find_relationship_entity(&event.source, recipient_def_name)
            .and_then(|entity_id| self.world.entity(entity_id))
            .and_then(|entity| entity.components.get("Relationship"))
        {
            for (field, weight) in &rule.scoring.relationship_field_scores {
                if let Some(value) = relationship.get(field).and_then(Value::as_i64) {
                    let scored = value * *weight;
                    score += scored;
                    push_rumor_spread_reason(
                        &mut reasons,
                        format!("relationship_{field}"),
                        format!("Relationship field {field}."),
                        scored,
                    );
                }
            }
        }

        if let Some(social_profile) = self
            .world
            .entity_for_def(recipient_def_name)
            .and_then(|entity| entity.components.get("SocialProfile"))
        {
            for (field, weight) in &rule.scoring.social_field_scores {
                if let Some(value) = social_profile.get(field).and_then(Value::as_i64) {
                    let scored = value * *weight;
                    score += scored;
                    push_rumor_spread_reason(
                        &mut reasons,
                        format!("social_{field}"),
                        format!("Social profile field {field}."),
                        scored,
                    );
                }
            }
        }

        RumorRecipientCandidate {
            recipient_def_name: recipient_def_name.to_owned(),
            score,
            reasons,
        }
    }

    fn actors_share_club(&self, left_def_name: &str, right_def_name: &str) -> bool {
        let left_club = self
            .world
            .entity_for_def(left_def_name)
            .and_then(|entity| student_profile_club_id(&entity.components));
        let right_club = self
            .world
            .entity_for_def(right_def_name)
            .and_then(|entity| student_profile_club_id(&entity.components));
        left_club.is_some() && left_club == right_club
    }

    fn apply_rumor_spread_records(&mut self, records: &mut [RumorSpreadRecord]) {
        for record in records {
            let Some(rule) = self.rumor_propagation_rules.get(&record.rule_id).cloned() else {
                continue;
            };
            let mut changes = Vec::new();

            if let (Some(recipient), Some(knowledge_id)) =
                (record.recipient.as_deref(), record.knowledge_id.as_deref())
            {
                if let Some(topic) = self.knowledge_definitions.get(knowledge_id).cloned() {
                    if let Ok(mut knowledge_changes) = self.modify_component_field_capped(
                        recipient,
                        &topic.component,
                        &topic.field,
                        rule.knowledge_effect.knowledge_delta,
                        None,
                        Some(rule.knowledge_effect.max_knowledge_value),
                    ) {
                        changes.append(&mut knowledge_changes);
                    }
                }
            }

            if let Some(rumor_def_name) = record.rumor.as_deref() {
                let delta = if record.event_sequence.is_some() {
                    rule.rumor_effect.heat_delta_on_transfer
                } else {
                    rule.rumor_effect.weekly_decay_delta
                };
                if delta != 0 {
                    if let Ok(mut heat_changes) = self.modify_component_field_capped(
                        rumor_def_name,
                        "Rumor",
                        "heat",
                        delta,
                        Some(rule.rumor_effect.min_heat),
                        None,
                    ) {
                        changes.append(&mut heat_changes);
                    }
                }
            }

            for effect in &rule.relationship_effects {
                let source = resolve_rumor_entity_ref(
                    &effect.source,
                    record.recipient.as_deref(),
                    &EventRecord {
                        sequence: record.event_sequence.unwrap_or(0),
                        slot: record.round,
                        action_id: record.rule_id.clone(),
                        event_type: "core.event.rumor_spread".to_owned(),
                        source: record.source.clone().unwrap_or_default(),
                        target: record.rumor.clone().unwrap_or_default(),
                        location: record.location.clone().unwrap_or_default(),
                        tags: Vec::new(),
                        payload: Value::Null,
                    },
                    record.rumor.as_deref(),
                );
                let target = resolve_rumor_entity_ref(
                    &effect.target,
                    record.recipient.as_deref(),
                    &EventRecord {
                        sequence: record.event_sequence.unwrap_or(0),
                        slot: record.round,
                        action_id: record.rule_id.clone(),
                        event_type: "core.event.rumor_spread".to_owned(),
                        source: record.source.clone().unwrap_or_default(),
                        target: record.rumor.clone().unwrap_or_default(),
                        location: record.location.clone().unwrap_or_default(),
                        tags: Vec::new(),
                        payload: Value::Null,
                    },
                    record.rumor.as_deref(),
                );
                let (Some(source), Some(target)) = (source, target) else {
                    continue;
                };
                let command = Command::ModifyRelationshipField {
                    slot: record.round,
                    action_id: record.rule_id.clone(),
                    source_def_name: source,
                    target_def_name: target,
                    field: effect.field.clone(),
                    delta: effect.delta,
                    create_if_missing: effect.create_if_missing,
                };
                if let Ok(mut relationship_changes) = self.apply_command(&command) {
                    changes.append(&mut relationship_changes);
                }
            }

            record.changes = changes;
            record.message = self.rumor_spread_message(record);
        }
    }

    fn rumor_spread_message(&self, record: &RumorSpreadRecord) -> String {
        if record.event_sequence.is_none() {
            if let Some(rumor) = record.rumor.as_deref() {
                return format!("{} settled as the week moved on.", self.entity_label(rumor));
            }
            return "Rumor heat settled as the week moved on.".to_owned();
        }

        let recipient = record
            .recipient
            .as_deref()
            .map(|def_name| self.entity_label(def_name).to_owned())
            .unwrap_or_else(|| "Someone".to_owned());
        let rumor = record
            .rumor
            .as_deref()
            .map(|def_name| self.entity_label(def_name).to_owned())
            .unwrap_or_else(|| "a rumor".to_owned());
        format!("{recipient} heard about {rumor}.")
    }

    fn aggregate_update_records(
        &self,
        timing: AggregateUpdateTiming,
        simulation_detail: &SimulationDetailReport,
        planned_actor_def_names: &HashSet<String>,
        week_events: &[EventRecord],
        next_sequence: &mut usize,
    ) -> Vec<AggregateUpdateRecord> {
        let mut records = Vec::new();
        for rule in self.aggregate_update_rules.values() {
            if aggregate_update_timing(&rule.timing) != Some(timing) {
                continue;
            }
            for entity in &self.world.entities {
                let target_tier = self.aggregate_target_tier(&entity.def_name, simulation_detail);
                if !self.aggregate_target_matches(rule, entity, target_tier) {
                    continue;
                }
                if !rule.include_planned_actors
                    && planned_actor_def_names.contains(&entity.def_name)
                {
                    continue;
                }
                let Some(reasons) =
                    self.aggregate_conditions_match(rule, entity, target_tier, week_events)
                else {
                    continue;
                };
                records.push(AggregateUpdateRecord {
                    sequence: *next_sequence,
                    timing,
                    rule_id: rule.rule_id.clone(),
                    target: entity.def_name.clone(),
                    target_tier,
                    changes: Vec::new(),
                    events: Vec::new(),
                    message: rule.output.message.clone().unwrap_or_else(|| {
                        format!(
                            "{} changed in the background.",
                            self.entity_label(&entity.def_name)
                        )
                    }),
                    reasons,
                });
                *next_sequence += 1;
            }
        }
        records
    }

    fn aggregate_target_tier(
        &self,
        def_name: &str,
        simulation_detail: &SimulationDetailReport,
    ) -> Option<u8> {
        if simulation_detail.player.def_name == def_name {
            return Some(3);
        }
        simulation_detail
            .assignments
            .iter()
            .find(|assignment| assignment.actor.def_name == def_name)
            .map(|assignment| assignment.tier)
            .or_else(|| {
                self.world
                    .entity_for_def(def_name)
                    .and_then(|entity| entity.components.get("SimulationDetail"))
                    .and_then(|detail| {
                        detail
                            .get("tier")
                            .or_else(|| detail.get("minimumTier"))
                            .and_then(Value::as_u64)
                            .and_then(|tier| u8::try_from(tier).ok())
                    })
            })
    }

    fn aggregate_target_matches(
        &self,
        rule: &AggregateUpdateRuleDefinition,
        entity: &RuntimeEntity,
        target_tier: Option<u8>,
    ) -> bool {
        let query = &rule.target_query;
        let kind = self.entity_kind(entity);
        let tags = tag_values(&entity.components);
        let is_named_actor = tags
            .iter()
            .any(|tag| matches!(*tag, "player" | "student" | "staff"));
        let is_population_group = entity.components.contains_key("PopulationGroup");

        if !rule.detail_tiers.is_empty() {
            let Some(target_tier) = target_tier else {
                return false;
            };
            if !rule.detail_tiers.contains(&target_tier) {
                return false;
            }
        }
        if query.population_groups && !is_population_group {
            return false;
        }
        if query.named_actors && !is_named_actor {
            return false;
        }
        if !query.kinds.is_empty() && !query.kinds.iter().any(|accepted| accepted == kind) {
            return false;
        }
        if !query
            .all_components
            .iter()
            .all(|component| entity.components.contains_key(component))
        {
            return false;
        }
        if !query
            .all_tags
            .iter()
            .all(|tag| tags.contains(&tag.as_str()))
        {
            return false;
        }
        if !query.any_tags.is_empty()
            && !query
                .any_tags
                .iter()
                .any(|tag| tags.contains(&tag.as_str()))
        {
            return false;
        }
        true
    }

    fn aggregate_conditions_match(
        &self,
        rule: &AggregateUpdateRuleDefinition,
        entity: &RuntimeEntity,
        target_tier: Option<u8>,
        week_events: &[EventRecord],
    ) -> Option<Vec<AggregateUpdateReason>> {
        let mut reasons = Vec::new();
        for condition in &rule.conditions {
            match condition.condition_type.as_str() {
                "hasComponent" => {
                    let component = condition.component.as_deref()?;
                    if !entity.components.contains_key(component) {
                        return None;
                    }
                    reasons.push(AggregateUpdateReason {
                        code: "has_component".to_owned(),
                        message: format!("Target has {component}."),
                    });
                }
                "hasTag" => {
                    let tag = condition.tag.as_deref()?;
                    if !tag_values(&entity.components).contains(&tag) {
                        return None;
                    }
                    reasons.push(AggregateUpdateReason {
                        code: "has_tag".to_owned(),
                        message: format!("Target has tag {tag}."),
                    });
                }
                "componentFieldAtLeast" | "componentFieldAtMost" => {
                    let component = condition.component.as_deref()?;
                    let field = condition.field.as_deref()?;
                    let value = entity
                        .components
                        .get(component)
                        .and_then(|component| component.get(field))
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                    if let Some(min) = condition.min {
                        if value < min {
                            return None;
                        }
                    }
                    if let Some(max) = condition.max {
                        if value > max {
                            return None;
                        }
                    }
                    reasons.push(AggregateUpdateReason {
                        code: "field_match".to_owned(),
                        message: format!("{component}.{field} matched."),
                    });
                }
                "groupCountAtLeast" => {
                    let min_count = condition.min_count?;
                    let count = entity
                        .components
                        .get("PopulationGroup")
                        .and_then(|group| group.get("count"))
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize;
                    if count < min_count {
                        return None;
                    }
                    reasons.push(AggregateUpdateReason {
                        code: "group_count".to_owned(),
                        message: format!("Group count is at least {min_count}."),
                    });
                }
                "weekEventMatches" => {
                    if !week_events.iter().any(|event| {
                        (condition.event_types.is_empty()
                            || condition
                                .event_types
                                .iter()
                                .any(|event_type| event_type == &event.event_type))
                            && condition
                                .event_tags
                                .iter()
                                .all(|tag| event.tags.iter().any(|event_tag| event_tag == tag))
                    }) {
                        return None;
                    }
                    reasons.push(AggregateUpdateReason {
                        code: "week_event".to_owned(),
                        message: "A matching event happened this week.".to_owned(),
                    });
                }
                "simulationTierAtLeast" => {
                    let tier = target_tier?;
                    if condition.min.is_some_and(|min| i64::from(tier) < min) {
                        return None;
                    }
                    reasons.push(AggregateUpdateReason {
                        code: "simulation_tier".to_owned(),
                        message: format!("Simulation tier is {tier}."),
                    });
                }
                "simulationTierAtMost" => {
                    let tier = target_tier?;
                    if condition.max.is_some_and(|max| i64::from(tier) > max) {
                        return None;
                    }
                    reasons.push(AggregateUpdateReason {
                        code: "simulation_tier".to_owned(),
                        message: format!("Simulation tier is {tier}."),
                    });
                }
                _ => return None,
            }
        }
        Some(reasons)
    }

    fn apply_aggregate_update_records(&mut self, records: &mut [AggregateUpdateRecord]) {
        for record in records {
            let Some(rule) = self.aggregate_update_rules.get(&record.rule_id).cloned() else {
                continue;
            };
            let mut changes = Vec::new();
            let mut events = Vec::new();
            for effect in &rule.effects {
                match effect.effect_type.as_str() {
                    "modifyComponentField" => {
                        let entity_ref = effect.data.get("entity").and_then(Value::as_str);
                        let component = effect.data.get("component").and_then(Value::as_str);
                        let field = effect.data.get("field").and_then(Value::as_str);
                        let delta = effect.data.get("delta").and_then(Value::as_i64);
                        let (Some(entity_ref), Some(component), Some(field), Some(delta)) =
                            (entity_ref, component, field, delta)
                        else {
                            continue;
                        };
                        let Some(entity_def_name) =
                            self.resolve_aggregate_entity_ref(entity_ref, record)
                        else {
                            continue;
                        };
                        if let Ok(mut field_changes) = self.modify_component_field_capped(
                            &entity_def_name,
                            component,
                            field,
                            delta,
                            effect.data.get("min").and_then(Value::as_i64),
                            effect.data.get("max").and_then(Value::as_i64),
                        ) {
                            changes.append(&mut field_changes);
                        }
                    }
                    "modifyRelationshipField" => {
                        if let Ok(mut relationship_changes) =
                            self.apply_aggregate_relationship_effect(effect, record)
                        {
                            changes.append(&mut relationship_changes);
                        }
                    }
                    "emitAggregateEvent" => {
                        if let Some(event) = self.aggregate_event_from_effect(effect, record) {
                            events.push(event);
                        }
                    }
                    _ => {}
                }
            }
            if let Some(event_template) = &rule.event {
                if let Some(event) = self.aggregate_event_from_template(event_template, record) {
                    events.push(event);
                }
            }
            if let Some(message) = &rule.output.message {
                record.message = render_aggregate_message(message, self, record);
            }
            record.changes = changes;
            record.events = events;
        }
    }

    fn apply_aggregate_relationship_effect(
        &mut self,
        effect: &ActionEffect,
        record: &AggregateUpdateRecord,
    ) -> std::result::Result<Vec<StateChange>, ResolutionError> {
        let Some(source_ref) = effect.data.get("source").and_then(Value::as_str) else {
            return Ok(Vec::new());
        };
        let Some(target_ref) = effect.data.get("target").and_then(Value::as_str) else {
            return Ok(Vec::new());
        };
        let Some(field) = effect.data.get("field").and_then(Value::as_str) else {
            return Ok(Vec::new());
        };
        let Some(delta) = effect.data.get("delta").and_then(Value::as_i64) else {
            return Ok(Vec::new());
        };
        let Some(source_def_name) = self.resolve_aggregate_entity_ref(source_ref, record) else {
            return Ok(Vec::new());
        };
        let Some(target_def_name) = self.resolve_aggregate_entity_ref(target_ref, record) else {
            return Ok(Vec::new());
        };
        let relationship_entity = self.find_relationship_entity(&source_def_name, &target_def_name);
        let relationship_entity = if let Some(entity_id) = relationship_entity {
            entity_id
        } else if effect
            .data
            .get("createIfMissing")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            self.create_relationship_entity(&source_def_name, &target_def_name)
        } else {
            return Ok(Vec::new());
        };
        let relationship_def_name = self
            .world
            .entity(relationship_entity)
            .map(|entity| entity.def_name.clone())
            .unwrap_or_else(|| relationship_def_name(&source_def_name, &target_def_name));
        self.modify_component_field_capped(
            &relationship_def_name,
            "Relationship",
            field,
            delta,
            effect.data.get("min").and_then(Value::as_i64),
            effect.data.get("max").and_then(Value::as_i64),
        )
    }

    fn aggregate_event_from_effect(
        &self,
        effect: &ActionEffect,
        record: &AggregateUpdateRecord,
    ) -> Option<AggregateEventRecord> {
        let event_type = effect.data.get("eventType").and_then(Value::as_str)?;
        let source_ref = effect
            .data
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or("target");
        let target_ref = effect
            .data
            .get("target")
            .and_then(Value::as_str)
            .unwrap_or("target");
        let location_ref = effect
            .data
            .get("location")
            .and_then(Value::as_str)
            .unwrap_or("target");
        let source = self.resolve_aggregate_entity_ref(source_ref, record)?;
        let target = self.resolve_aggregate_entity_ref(target_ref, record)?;
        let location_ref = self.resolve_aggregate_entity_ref(location_ref, record)?;
        let location = self
            .event_location_for_def(record.sequence, &record.rule_id, &location_ref)
            .ok()?;
        let mut tags = Vec::new();
        if let Some(definition) = self.event_definitions.get(event_type) {
            append_unique_tags(&mut tags, &definition.default_tags);
        }
        if let Some(effect_tags) = effect.data.get("tags").and_then(Value::as_array) {
            append_unique_tags(
                &mut tags,
                &effect_tags
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
            );
        }
        Some(AggregateEventRecord {
            event_type: event_type.to_owned(),
            source,
            target,
            location,
            tags,
            payload: effect.data.get("payload").cloned().unwrap_or(Value::Null),
        })
    }

    fn aggregate_event_from_template(
        &self,
        template: &AggregateEventTemplate,
        record: &AggregateUpdateRecord,
    ) -> Option<AggregateEventRecord> {
        let mut tags = Vec::new();
        if let Some(definition) = self.event_definitions.get(&template.event_type) {
            append_unique_tags(&mut tags, &definition.default_tags);
        }
        append_unique_tags(&mut tags, &template.tags);
        Some(AggregateEventRecord {
            event_type: template.event_type.clone(),
            source: record.target.clone(),
            target: record.target.clone(),
            location: self
                .event_location_for_def(record.sequence, &record.rule_id, &record.target)
                .ok()?,
            tags,
            payload: template.payload.clone(),
        })
    }

    fn resolve_aggregate_entity_ref(
        &self,
        entity_ref: &str,
        record: &AggregateUpdateRecord,
    ) -> Option<String> {
        match entity_ref {
            "target" => Some(record.target.clone()),
            "player" => self
                .world
                .entities
                .iter()
                .find(|entity| tag_values(&entity.components).contains(&"player"))
                .map(|entity| entity.def_name.clone()),
            literal => self
                .world
                .entity_for_def(literal)
                .map(|entity| entity.def_name.clone()),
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

fn effective_goal_consequence_delay_weeks(timing: &GoalDeadlineConsequenceTiming) -> u64 {
    if timing.mode == "delayed" {
        timing.delay_weeks.max(1)
    } else {
        0
    }
}

fn goal_consequence_timing_label(timing: &GoalDeadlineConsequenceTiming) -> String {
    if timing.mode == "delayed" {
        let delay = effective_goal_consequence_delay_weeks(timing);
        format!(
            "Delayed by {delay} week{}",
            if delay == 1 { "" } else { "s" }
        )
    } else {
        "Immediate consequence".to_owned()
    }
}

fn goal_deadline_resolution_message(
    goal: &GoalDefinition,
    status: &str,
    summary: &str,
    apply_week: u64,
) -> String {
    if status == "failed" {
        format!("Deadline fallout for {}: {summary}", goal.display_name)
    } else {
        format!(
            "{} missed its deadline. Fallout is queued for Week {apply_week}: {summary}",
            goal.display_name
        )
    }
}

fn goal_deadline_event_command(
    slot: usize,
    action_id: &str,
    event_type: &str,
    actor_def_name: &str,
    primary_entity: &str,
    goal: &GoalDefinition,
    due_week: u64,
    summary: Option<&str>,
) -> Command {
    Command::EmitEvent {
        slot,
        action_id: action_id.to_owned(),
        event_type: event_type.to_owned(),
        source_def_name: actor_def_name.to_owned(),
        target_def_name: primary_entity.to_owned(),
        location_ref_def_name: actor_def_name.to_owned(),
        tags: vec!["goal".to_owned(), "deadline".to_owned()],
        payload: serde_json::json!({
            "goalID": &goal.goal_id,
            "goalTitle": &goal.display_name,
            "dueWeek": due_week,
            "summary": summary,
        }),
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

fn reaction_command_count(reaction_records: &[ReactionRecord]) -> usize {
    reaction_records
        .iter()
        .filter(|record| record.errors.is_empty())
        .map(|record| record.commands.len())
        .sum()
}

fn reaction_records_for_report(
    reaction_records: &[ReactionRecord],
    limit: usize,
) -> Vec<ReactionRecord> {
    reaction_records
        .iter()
        .take(limit)
        .cloned()
        .map(|mut record| {
            record.commands.clear();
            record.changes.clear();
            record
        })
        .collect()
}

fn append_rumor_spreads_to_round(
    round: &mut RoundResolution,
    rumor_spread_records: Vec<RumorSpreadRecord>,
) {
    for record in rumor_spread_records {
        round.changes.extend(record.changes.clone());
        round.rumor_spreads.push(record);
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

fn rumor_propagation_timing(value: &str) -> Option<RumorPropagationTiming> {
    match value {
        "event" => Some(RumorPropagationTiming::Event),
        "weeklyEnd" => Some(RumorPropagationTiming::WeeklyEnd),
        _ => None,
    }
}

fn aggregate_update_timing(value: &str) -> Option<AggregateUpdateTiming> {
    match value {
        "weeklyEnd" => Some(AggregateUpdateTiming::WeeklyEnd),
        _ => None,
    }
}

fn rumor_recipient_scope(value: &str) -> Option<RumorRecipientScope> {
    match value {
        "sameLocation" => Some(RumorRecipientScope::SameLocation),
        "relationshipTargets" => Some(RumorRecipientScope::RelationshipTargets),
        "clubmates" => Some(RumorRecipientScope::Clubmates),
        "rumorSubject" => Some(RumorRecipientScope::RumorSubject),
        "rumorLocationChildren" => Some(RumorRecipientScope::RumorLocationChildren),
        "allNamedActors" => Some(RumorRecipientScope::AllNamedActors),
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

fn rumor_propagation_trigger_matches(
    rule: &RumorPropagationRuleDefinition,
    event: &EventRecord,
) -> bool {
    if !rule.trigger.event_types.is_empty()
        && !rule
            .trigger
            .event_types
            .iter()
            .any(|event_type| event_type == &event.event_type)
    {
        return false;
    }
    if !rule.trigger.action_ids.is_empty()
        && !rule
            .trigger
            .action_ids
            .iter()
            .any(|action_id| action_id == &event.action_id)
    {
        return false;
    }
    if !rule
        .trigger
        .all_tags
        .iter()
        .all(|tag| event.tags.iter().any(|event_tag| event_tag == tag))
    {
        return false;
    }
    if !rule.trigger.any_tags.is_empty()
        && !rule
            .trigger
            .any_tags
            .iter()
            .any(|tag| event.tags.iter().any(|event_tag| event_tag == tag))
    {
        return false;
    }

    true
}

fn push_rumor_spread_reason(
    reasons: &mut Vec<RumorSpreadReason>,
    code: impl Into<String>,
    message: impl Into<String>,
    score: i64,
) {
    if score == 0 {
        return;
    }
    reasons.push(RumorSpreadReason {
        code: code.into(),
        message: message.into(),
        score,
    });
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

fn resolve_rumor_entity_ref(
    entity_ref: &str,
    recipient_def_name: Option<&str>,
    event: &EventRecord,
    rumor_def_name: Option<&str>,
) -> Option<String> {
    match entity_ref {
        "recipient" => recipient_def_name.map(str::to_owned),
        "source" => Some(event.source.clone()),
        "target" => Some(event.target.clone()),
        "location" => Some(event.location.clone()),
        "rumor" => rumor_def_name.map(str::to_owned),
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

fn simulation_detail_candidate_cmp(
    left: &SimulationDetailCandidate,
    right: &SimulationDetailCandidate,
) -> std::cmp::Ordering {
    right
        .forced_planned
        .cmp(&left.forced_planned)
        .then_with(|| right.score.cmp(&left.score))
        .then_with(|| {
            left.estimated_candidate_workload
                .cmp(&right.estimated_candidate_workload)
        })
        .then_with(|| left.actor_def_name.cmp(&right.actor_def_name))
}

fn npc_candidate_provider_source_kind(source: &str) -> Option<NpcCandidateProviderSourceKind> {
    match source {
        "self" => Some(NpcCandidateProviderSourceKind::SelfTarget),
        "fixedDefNames" => Some(NpcCandidateProviderSourceKind::FixedDefNames),
        "byTags" => Some(NpcCandidateProviderSourceKind::ByTags),
        "sameLocation" => Some(NpcCandidateProviderSourceKind::SameLocation),
        "relationshipTargets" => Some(NpcCandidateProviderSourceKind::RelationshipTargets),
        "nearbyTravel" => Some(NpcCandidateProviderSourceKind::NearbyTravel),
        _ => None,
    }
}

fn npc_candidate_matches_source_filters(
    entity: &RuntimeEntity,
    source: &NpcCandidateProviderSource,
) -> bool {
    for component in &source.all_components {
        if !entity.components.contains_key(component) {
            return false;
        }
    }

    let tags = tag_values(&entity.components);
    for tag in &source.all_tags {
        if !tags.contains(&tag.as_str()) {
            return false;
        }
    }
    if !source.any_tags.is_empty()
        && !source
            .any_tags
            .iter()
            .any(|tag| tags.contains(&tag.as_str()))
    {
        return false;
    }

    true
}

fn collect_npc_candidate_def_names<'a>(
    entities: impl IntoIterator<Item = &'a RuntimeEntity>,
    source: &NpcCandidateProviderSource,
) -> Vec<String> {
    let mut candidates = Vec::new();
    for entity in entities {
        if !npc_candidate_matches_source_filters(entity, source) {
            continue;
        }
        candidates.push(entity.def_name.clone());
        if source
            .max_candidates
            .is_some_and(|max_candidates| candidates.len() >= max_candidates)
        {
            break;
        }
    }
    candidates
}

fn record_npc_candidate_provider_diagnostic(
    diagnostics: &mut Vec<NpcCandidateProviderDiagnostic>,
    action_id: &str,
    source: &str,
    candidate_count: usize,
) {
    if let Some(existing) = diagnostics
        .iter_mut()
        .find(|diagnostic| diagnostic.action_id == action_id && diagnostic.source == source)
    {
        existing.candidate_count = existing.candidate_count.max(candidate_count);
    } else {
        diagnostics.push(NpcCandidateProviderDiagnostic {
            action_id: action_id.to_owned(),
            source: source.to_owned(),
            candidate_count,
        });
    }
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
    let goal_definitions =
        load_unique(&data_root.join("Goals"), "goal", |goal: &GoalDefinition| {
            &goal.goal_id
        })?;
    let rumor_propagation_rules = load_unique(
        &data_root.join("RumorPropagation"),
        "rumor propagation rule",
        |rule: &RumorPropagationRuleDefinition| &rule.rule_id,
    )?;
    let aggregate_update_rules = load_unique(
        &data_root.join("AggregateUpdates"),
        "aggregate update rule",
        |rule: &AggregateUpdateRuleDefinition| &rule.rule_id,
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
    validate_goal_definitions(
        &goal_definitions,
        &entity_definitions,
        &actions,
        &knowledge_definitions,
        &effect_definitions,
        &event_definitions,
        &templates,
    )?;
    validate_rumor_propagation_rules(
        &rumor_propagation_rules,
        &event_definitions,
        &knowledge_definitions,
    )?;
    validate_aggregate_update_rules(
        &aggregate_update_rules,
        &event_definitions,
        &effect_definitions,
    )?;
    validate_action_knowledge_gates(&actions, &knowledge_definitions)?;
    validate_action_candidate_providers(&actions, &entity_definitions)?;
    validate_travel_config(&configs)?;
    validate_simulation_detail_config(&configs)?;
    validate_calendar_config(&configs)?;
    validate_ui_token_config(&configs)?;
    validate_action_travel_policies(&actions, &configs)?;
    validate_travel_scopes(&entity_definitions)?;
    validate_simulation_detail_components(&entity_definitions)?;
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
        goal_definitions,
        rumor_propagation_rules,
        aggregate_update_rules,
        entity_definitions,
        actions,
        world,
        clock: SaveClock::default(),
        goal_states: Vec::new(),
        generation_report: None,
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

pub fn load_generation_catalog(
    data_root: impl AsRef<Path>,
    generation_mod_roots: &[PathBuf],
) -> Result<GenerationCatalog> {
    let roots = generation_roots(data_root.as_ref(), generation_mod_roots)?;
    let name_pools = load_generation_unique(
        &roots,
        Path::new("Generation").join("Names").as_path(),
        "name pool",
        |pool: &NamePoolDefinition| &pool.pool_id,
    )?;
    let profiles = load_generation_unique(
        &roots,
        Path::new("Generation").join("WorldProfiles").as_path(),
        "world profile",
        |profile: &WorldGenerationProfile| &profile.profile_id,
    )?;
    let recipes = load_generation_unique(
        &roots,
        Path::new("Generation").join("Recipes").as_path(),
        "generation recipe",
        |recipe: &GenerationRecipe| &recipe.recipe_id,
    )?;

    let catalog = GenerationCatalog {
        name_pools,
        profiles,
        recipes,
    };
    validate_generation_catalog(&catalog)?;
    Ok(catalog)
}

pub fn load_start_profile_catalog(
    data_root: impl AsRef<Path>,
    generation_mod_roots: &[PathBuf],
) -> Result<StartProfileCatalogView> {
    let data_root = data_root.as_ref();
    let roots = generation_roots(data_root, generation_mod_roots)?;
    let start_profiles = load_generation_unique(
        &roots,
        Path::new("StartProfiles"),
        "start profile",
        |profile: &StartProfileDefinition| &profile.profile_id,
    )?;
    let generation_catalog = load_generation_catalog(data_root, generation_mod_roots)?;
    start_profile_catalog_view(start_profiles, generation_catalog)
}

fn start_profile_catalog_view(
    start_profiles: IndexMap<String, StartProfileDefinition>,
    generation_catalog: GenerationCatalog,
) -> Result<StartProfileCatalogView> {
    let generation_profiles = generation_catalog.catalog_view().profiles;
    let mut seen_profile_ids = HashSet::new();
    let mut seen_generation_profile_ids = HashSet::new();
    let mut profiles = Vec::new();

    for profile in start_profiles.values() {
        let view = start_profile_view_from_definition(profile, &generation_profiles)?;
        seen_profile_ids.insert(view.profile_id.clone());
        if let Some(generation_profile_id) = &view.generation_profile_id {
            seen_generation_profile_ids.insert(generation_profile_id.clone());
        }
        profiles.push(view);
    }

    for generation_profile in generation_profiles {
        if seen_profile_ids.contains(&generation_profile.profile_id)
            || seen_generation_profile_ids.contains(&generation_profile.profile_id)
        {
            continue;
        }
        profiles.push(StartProfileView {
            profile_id: generation_profile.profile_id.clone(),
            display_name: generation_profile.display_name.clone(),
            kind: "generated".to_owned(),
            summary: generation_profile.presentation.tagline.clone(),
            presentation: generation_profile.presentation.clone(),
            default_actor_def_name: None,
            load_data_root: None,
            generation_profile_id: Some(generation_profile.profile_id.clone()),
            generation_profile: Some(generation_profile),
        });
    }

    profiles.sort_by(|left, right| {
        right
            .presentation
            .sort_priority
            .unwrap_or_default()
            .cmp(&left.presentation.sort_priority.unwrap_or_default())
            .then_with(|| {
                start_profile_kind_rank(&right.kind).cmp(&start_profile_kind_rank(&left.kind))
            })
            .then_with(|| left.display_name.cmp(&right.display_name))
    });

    Ok(StartProfileCatalogView { profiles })
}

fn start_profile_view_from_definition(
    profile: &StartProfileDefinition,
    generation_profiles: &[GenerationProfileSummaryView],
) -> Result<StartProfileView> {
    if profile.profile_id.trim().is_empty()
        || profile.display_name.trim().is_empty()
        || profile.kind.trim().is_empty()
    {
        return Err(GenerationError::Invalid {
            id: profile.profile_id.clone(),
            message: "profileID, displayName, and kind must be non-empty".to_owned(),
        }
        .into());
    }

    match profile.kind.as_str() {
        "story" => Ok(StartProfileView {
            profile_id: profile.profile_id.clone(),
            display_name: profile.display_name.clone(),
            kind: profile.kind.clone(),
            summary: profile.summary.clone(),
            presentation: profile.presentation.clone(),
            default_actor_def_name: profile.default_actor_def_name.clone(),
            load_data_root: profile.load_data_root.clone(),
            generation_profile_id: None,
            generation_profile: None,
        }),
        "generated" => {
            let Some(generation_profile_id) = profile.generation_profile_id.as_deref() else {
                return Err(GenerationError::Invalid {
                    id: profile.profile_id.clone(),
                    message: "generated start profiles require generationProfileID".to_owned(),
                }
                .into());
            };
            let generation_profile = generation_profiles
                .iter()
                .find(|candidate| candidate.profile_id == generation_profile_id)
                .cloned()
                .ok_or_else(|| GenerationError::UnknownProfile {
                    profile_id: generation_profile_id.to_owned(),
                })?;
            Ok(StartProfileView {
                profile_id: profile.profile_id.clone(),
                display_name: profile.display_name.clone(),
                kind: profile.kind.clone(),
                summary: profile
                    .summary
                    .clone()
                    .or_else(|| generation_profile.presentation.tagline.clone()),
                presentation: merge_start_profile_presentation(
                    &generation_profile.presentation,
                    &profile.presentation,
                ),
                default_actor_def_name: profile.default_actor_def_name.clone(),
                load_data_root: profile.load_data_root.clone(),
                generation_profile_id: Some(generation_profile_id.to_owned()),
                generation_profile: Some(generation_profile),
            })
        }
        other => Err(GenerationError::Invalid {
            id: profile.profile_id.clone(),
            message: format!("unsupported start profile kind `{other}`"),
        }
        .into()),
    }
}

fn merge_start_profile_presentation(
    base: &UiPresentation,
    override_presentation: &UiPresentation,
) -> UiPresentation {
    UiPresentation {
        tone: override_presentation
            .tone
            .clone()
            .or_else(|| base.tone.clone()),
        icon: override_presentation
            .icon
            .clone()
            .or_else(|| base.icon.clone()),
        short_label: override_presentation
            .short_label
            .clone()
            .or_else(|| base.short_label.clone()),
        category_label: override_presentation
            .category_label
            .clone()
            .or_else(|| base.category_label.clone()),
        sort_priority: override_presentation.sort_priority.or(base.sort_priority),
        page_subtitle: override_presentation
            .page_subtitle
            .clone()
            .or_else(|| base.page_subtitle.clone()),
        tagline: override_presentation
            .tagline
            .clone()
            .or_else(|| base.tagline.clone()),
        details: if override_presentation.details.is_empty() {
            base.details.clone()
        } else {
            override_presentation.details.clone()
        },
    }
}

fn start_profile_kind_rank(kind: &str) -> i64 {
    match kind {
        "story" => 2,
        "generated" => 1,
        _ => 0,
    }
}

pub fn generate_world(
    data_root: impl AsRef<Path>,
    generation_mod_roots: &[PathBuf],
    profile_id: &str,
    seed: &str,
) -> Result<GeneratedWorld> {
    generate_world_observed(
        data_root,
        generation_mod_roots,
        profile_id,
        seed,
        &mut |_| {},
    )
}

pub fn generate_world_observed<F>(
    data_root: impl AsRef<Path>,
    generation_mod_roots: &[PathBuf],
    profile_id: &str,
    seed: &str,
    progress: &mut F,
) -> Result<GeneratedWorld>
where
    F: FnMut(GenerateWorldProgress),
{
    let data_root = data_root.as_ref();
    progress(GenerateWorldProgress::new(
        GenerateWorldProgressPhase::LoadingCatalog,
        "Loading generation catalog...",
    ));
    let catalog = load_generation_catalog(data_root, generation_mod_roots)?;
    progress(GenerateWorldProgress::new(
        GenerateWorldProgressPhase::LoadingCore,
        "Loading core world data...",
    ));
    let mut game = load_core(data_root).map_err(|error| GenerationError::BaseLoad {
        message: error.to_string(),
    })?;
    progress(GenerateWorldProgress::new(
        GenerateWorldProgressPhase::ValidatingProfile,
        "Validating generation profile...",
    ));
    let profile =
        catalog
            .profiles
            .get(profile_id)
            .ok_or_else(|| GenerationError::UnknownProfile {
                profile_id: profile_id.to_owned(),
            })?;

    for anchor in &profile.required_anchors {
        if game.world.entity_for_def(anchor).is_none() {
            return Err(GenerationError::UnknownRequiredAnchor {
                profile_id: profile.profile_id.clone(),
                def_name: anchor.clone(),
            }
            .into());
        }
    }

    for recipe_id in &profile.required_recipes {
        if !catalog.recipes.contains_key(recipe_id) {
            return Err(GenerationError::UnknownRequiredRecipe {
                profile_id: profile.profile_id.clone(),
                recipe_id: recipe_id.clone(),
            }
            .into());
        }
    }

    let mut report = GenerationReport {
        seed: seed.to_owned(),
        profile_id: profile.profile_id.clone(),
        profile_display_name: profile.display_name.clone(),
        ..GenerationReport::default()
    };
    let required_recipes = profile
        .required_recipes
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();

    let recipe_total = catalog.recipes.len();
    for (recipe_index, recipe) in catalog.recipes.values().enumerate() {
        progress(GenerateWorldProgress::with_position(
            GenerateWorldProgressPhase::GeneratingRecipes,
            format!(
                "Generating {} recipe {} of {}...",
                recipe.kind,
                recipe_index + 1,
                recipe_total
            ),
            recipe_index + 1,
            recipe_total,
        ));
        if let Some(reason) = generation_recipe_skip_reason(&game, profile, recipe, seed) {
            if required_recipes.contains(recipe.recipe_id.as_str()) {
                return Err(GenerationError::RequiredRecipeSkipped {
                    recipe_id: recipe.recipe_id.clone(),
                    reason,
                }
                .into());
            }
            report.skipped_recipes.push(GenerationSkippedRecipe {
                recipe_id: recipe.recipe_id.clone(),
                reason,
            });
            continue;
        }

        let count = generation_recipe_count(&game, profile, recipe, seed)?;
        let mut created_for_recipe = 0usize;
        for ordinal in 0..count {
            let parent_def_name = select_generation_parent(&game, recipe, seed, ordinal)?;
            if let Some(reason) =
                generation_parent_skip_reason(&game, recipe, parent_def_name.as_deref())
            {
                report.skipped_recipes.push(GenerationSkippedRecipe {
                    recipe_id: recipe.recipe_id.clone(),
                    reason,
                });
                continue;
            }

            let generated = generate_entity_from_recipe(
                &mut game,
                &catalog,
                profile,
                recipe,
                seed,
                ordinal,
                parent_def_name.as_deref(),
            )?;
            increment_generation_count(&mut report.created_counts, &recipe.kind);
            if let Some(budget) = &recipe.count.fill_budget {
                increment_generation_count(&mut report.created_counts, budget);
            }
            report.created_entities.push(generated);
            created_for_recipe += 1;
        }

        if required_recipes.contains(recipe.recipe_id.as_str()) && created_for_recipe == 0 {
            return Err(GenerationError::RequiredRecipeSkipped {
                recipe_id: recipe.recipe_id.clone(),
                reason: "recipe created no entities".to_owned(),
            }
            .into());
        }

        game.world.rebuild_indexes();
    }

    progress(GenerateWorldProgress::new(
        GenerateWorldProgressPhase::Finalizing,
        "Finalizing generated world...",
    ));
    game.world.rebuild_indexes();
    validate_saved_entities(&game.world.entities).map_err(|error| GenerationError::Failed {
        message: error.to_string(),
    })?;

    game.generation_report = Some(report.clone());
    Ok(GeneratedWorld { game, report })
}

fn generation_roots(data_root: &Path, generation_mod_roots: &[PathBuf]) -> Result<Vec<PathBuf>> {
    if !data_root.is_dir() {
        return Err(GenerationError::DataRootMissing {
            path: data_root.display().to_string(),
        }
        .into());
    }

    let mut roots = vec![data_root.to_path_buf()];
    for root in generation_mod_roots {
        if !root.is_dir() {
            return Err(GenerationError::DataRootMissing {
                path: root.display().to_string(),
            }
            .into());
        }
        roots.push(root.clone());
    }
    Ok(roots)
}

fn load_generation_unique<T, F>(
    roots: &[PathBuf],
    relative_dir: &Path,
    kind: &'static str,
    id_selector: F,
) -> Result<IndexMap<String, T>>
where
    T: DeserializeOwned,
    F: Fn(&T) -> &str,
{
    let mut loaded = IndexMap::new();
    let mut source_paths: IndexMap<String, PathBuf> = IndexMap::new();

    for root in roots {
        for path in json_paths(&root.join(relative_dir))? {
            let text = fs::read_to_string(&path)
                .with_context(|| format!("failed to read {}", path.display()))?;
            let item: T = serde_json::from_str(&text)
                .with_context(|| format!("failed to parse {}", path.display()))?;
            let id = id_selector(&item).to_owned();
            if let Some(first_path) = source_paths.get(&id) {
                return Err(GenerationError::Duplicate {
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
    }

    Ok(loaded)
}

fn validate_generation_catalog(catalog: &GenerationCatalog) -> Result<()> {
    let mut name_entry_ids = HashSet::new();
    for pool in catalog.name_pools.values() {
        if pool.pool_id.is_empty() {
            return Err(GenerationError::Invalid {
                id: "<name pool>".to_owned(),
                message: "poolID must be non-empty".to_owned(),
            }
            .into());
        }
        if !matches!(pool.name_type.as_str(), "first" | "middle" | "last") {
            return Err(GenerationError::Invalid {
                id: pool.pool_id.clone(),
                message: format!("unsupported nameType `{}`", pool.name_type),
            }
            .into());
        }
        if pool.entries.is_empty() {
            return Err(GenerationError::Invalid {
                id: pool.pool_id.clone(),
                message: "name pool must contain at least one entry".to_owned(),
            }
            .into());
        }
        for entry in &pool.entries {
            if entry.id.is_empty() || entry.value.is_empty() {
                return Err(GenerationError::Invalid {
                    id: pool.pool_id.clone(),
                    message: "name entry id and value must be non-empty".to_owned(),
                }
                .into());
            }
            if entry.weight == 0 {
                return Err(GenerationError::Invalid {
                    id: entry.id.clone(),
                    message: "name entry weight must be positive".to_owned(),
                }
                .into());
            }
            if !name_entry_ids.insert(entry.id.clone()) {
                return Err(GenerationError::Duplicate {
                    kind: "name entry",
                    id: entry.id.clone(),
                    first_path: "<generation catalog>".to_owned(),
                    new_path: "<generation catalog>".to_owned(),
                }
                .into());
            }
        }
    }

    for profile in catalog.profiles.values() {
        if profile.profile_id.is_empty() || profile.display_name.is_empty() {
            return Err(GenerationError::Invalid {
                id: profile.profile_id.clone(),
                message: "profileID and displayName must be non-empty".to_owned(),
            }
            .into());
        }
        for recipe_id in &profile.required_recipes {
            if !catalog.recipes.contains_key(recipe_id) {
                return Err(GenerationError::UnknownRequiredRecipe {
                    profile_id: profile.profile_id.clone(),
                    recipe_id: recipe_id.clone(),
                }
                .into());
            }
        }
    }

    for recipe in catalog.recipes.values() {
        validate_generation_recipe(recipe)?;
    }

    Ok(())
}

fn validate_generation_recipe(recipe: &GenerationRecipe) -> Result<()> {
    if recipe.recipe_id.is_empty() {
        return Err(GenerationError::Invalid {
            id: "<generation recipe>".to_owned(),
            message: "recipeID must be non-empty".to_owned(),
        }
        .into());
    }
    if !matches!(
        recipe.kind.as_str(),
        "actor" | "place" | "group" | "relationship" | "rumor"
    ) {
        return Err(GenerationError::Invalid {
            id: recipe.recipe_id.clone(),
            message: format!("unsupported kind `{}`", recipe.kind),
        }
        .into());
    }
    let count_modes = [
        recipe.count.fixed.is_some(),
        recipe.count.fill_budget.is_some(),
        recipe.count.min.is_some() || recipe.count.max.is_some(),
    ]
    .into_iter()
    .filter(|mode| *mode)
    .count();
    if count_modes > 1 {
        return Err(GenerationError::Invalid {
            id: recipe.recipe_id.clone(),
            message: "count must use only one of fixed, fillBudget, or min/max".to_owned(),
        }
        .into());
    }
    if let (Some(min), Some(max)) = (recipe.count.min, recipe.count.max) {
        if min > max {
            return Err(GenerationError::Invalid {
                id: recipe.recipe_id.clone(),
                message: "count.min must be less than or equal to count.max".to_owned(),
            }
            .into());
        }
    }
    if let Some(chance) = recipe.conditions.chance {
        if !(0.0..=1.0).contains(&chance) {
            return Err(GenerationError::Invalid {
                id: recipe.recipe_id.clone(),
                message: "conditions.chance must be between 0 and 1".to_owned(),
            }
            .into());
        }
    }
    Ok(())
}

fn generation_recipe_skip_reason(
    game: &LoadedGame,
    profile: &WorldGenerationProfile,
    recipe: &GenerationRecipe,
    seed: &str,
) -> Option<String> {
    for required in &recipe.conditions.requires_entity {
        if game.world.entity_for_def(required).is_none() {
            return Some(format!("missing required entity `{required}`"));
        }
    }
    if !recipe.conditions.requires_any_entity_with_tags.is_empty()
        && !game.world.entities.iter().any(|entity| {
            let tags = tag_values(&entity.components);
            recipe
                .conditions
                .requires_any_entity_with_tags
                .iter()
                .all(|tag| tags.contains(&tag.as_str()))
        })
    {
        return Some(format!(
            "no entity has required tags {:?}",
            recipe.conditions.requires_any_entity_with_tags
        ));
    }
    if let Some(population) = recipe.conditions.requires_population_at_least {
        if game.world.entities.len() < population {
            return Some(format!(
                "population {} is below required {population}",
                game.world.entities.len()
            ));
        }
    }
    if let Some(min_scale) = recipe.conditions.min_profile_scale {
        if profile.scale.unwrap_or_default() < min_scale {
            return Some(format!(
                "profile scale {} is below required {min_scale}",
                profile.scale.unwrap_or_default()
            ));
        }
    }
    if recipe.conditions.unique
        && game.world.entities.iter().any(|entity| {
            entity
                .components
                .get("Generation")
                .and_then(|generation| generation.get("recipeID"))
                .and_then(Value::as_str)
                == Some(recipe.recipe_id.as_str())
        })
    {
        return Some("unique recipe already generated".to_owned());
    }
    if let Some(chance) = recipe.conditions.chance {
        let roll = stable_unit_interval(&[seed, &recipe.recipe_id, "chance"]);
        if roll >= chance {
            return Some(format!("chance roll {roll:.4} did not pass {chance:.4}"));
        }
    }
    None
}

fn generation_parent_skip_reason(
    game: &LoadedGame,
    recipe: &GenerationRecipe,
    parent_def_name: Option<&str>,
) -> Option<String> {
    if recipe.conditions.requires_ancestor_tags.is_empty()
        && recipe.conditions.forbids_ancestor_tags.is_empty()
        && recipe.conditions.max_per_parent.is_none()
    {
        return None;
    }
    let Some(parent_def_name) = parent_def_name else {
        return Some("recipe requires a parent for ancestor conditions".to_owned());
    };
    if !recipe.conditions.requires_ancestor_tags.is_empty()
        && !parent_or_ancestor_has_tags(
            game,
            parent_def_name,
            &recipe.conditions.requires_ancestor_tags,
        )
    {
        return Some(format!(
            "parent `{parent_def_name}` lacks required ancestor tags {:?}",
            recipe.conditions.requires_ancestor_tags
        ));
    }
    if !recipe.conditions.forbids_ancestor_tags.is_empty()
        && parent_or_ancestor_has_tags(
            game,
            parent_def_name,
            &recipe.conditions.forbids_ancestor_tags,
        )
    {
        return Some(format!(
            "parent `{parent_def_name}` has forbidden ancestor tags {:?}",
            recipe.conditions.forbids_ancestor_tags
        ));
    }
    if let Some(max_per_parent) = recipe.conditions.max_per_parent {
        let current =
            game.world
                .entities
                .iter()
                .filter(|entity| {
                    location_parent_id_from_components(&entity.components) == Some(parent_def_name)
                        && entity.components.get("Generation").and_then(|generation| {
                            generation.get("recipeID").and_then(Value::as_str)
                        }) == Some(recipe.recipe_id.as_str())
                })
                .count();
        if current >= max_per_parent {
            return Some(format!(
                "parent `{parent_def_name}` already has {current} generated entities for recipe"
            ));
        }
    }
    None
}

fn generation_recipe_count(
    game: &LoadedGame,
    profile: &WorldGenerationProfile,
    recipe: &GenerationRecipe,
    seed: &str,
) -> Result<usize> {
    if let Some(fixed) = recipe.count.fixed {
        return Ok(fixed);
    }
    if let Some(budget) = &recipe.count.fill_budget {
        let target =
            profile
                .budgets
                .get(budget)
                .copied()
                .ok_or_else(|| GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("count.fillBudget references unknown budget `{budget}`"),
                })?;
        let current = generation_budget_current_count(game, budget);
        return Ok(target.saturating_sub(current));
    }
    if recipe.count.min.is_some() || recipe.count.max.is_some() {
        let min = recipe.count.min.unwrap_or(0);
        let max = recipe.count.max.unwrap_or(min);
        if min > max {
            return Err(GenerationError::Invalid {
                id: recipe.recipe_id.clone(),
                message: "count.min must be less than or equal to count.max".to_owned(),
            }
            .into());
        }
        let span = max - min + 1;
        return Ok(min + stable_index(span, &[seed, &recipe.recipe_id, "count"]));
    }
    Ok(1)
}

fn generation_budget_current_count(game: &LoadedGame, budget: &str) -> usize {
    match budget {
        "students" => count_entities_with_tag(game, "student"),
        "staff" => count_entities_with_tag(game, "staff"),
        "publicPlaces" => count_entities_with_tag(game, "location"),
        "clubs" => game
            .world
            .entities
            .iter()
            .filter(|entity| {
                tag_values(&entity.components).contains(&"club")
                    && !entity.components.contains_key("Relationship")
            })
            .count(),
        "rumors" => count_entities_with_tag(game, "rumor"),
        "populationGroups" => game.world.entities_with_component("PopulationGroup").len(),
        "relationshipLinks" => game.world.entities_with_component("Relationship").len(),
        _ => 0,
    }
}

fn count_entities_with_tag(game: &LoadedGame, tag: &str) -> usize {
    game.world.entities_with_tag(tag).len()
}

fn select_generation_parent(
    game: &LoadedGame,
    recipe: &GenerationRecipe,
    seed: &str,
    ordinal: usize,
) -> Result<Option<String>> {
    if let Some(parent) = &recipe.placement.parent_def_name {
        if game.world.entity_for_def(parent).is_none() {
            return Err(GenerationError::Invalid {
                id: recipe.recipe_id.clone(),
                message: format!("placement.parentDefName references unknown entity `{parent}`"),
            }
            .into());
        }
        return Ok(Some(parent.clone()));
    }
    if let Some(query) = &recipe.placement.parent_query {
        let candidates = query_entities(game, query);
        if candidates.is_empty() {
            return Err(GenerationError::Invalid {
                id: recipe.recipe_id.clone(),
                message: "placement.parentQuery matched no entities".to_owned(),
            }
            .into());
        }
        let index = stable_index(
            candidates.len(),
            &[seed, &recipe.recipe_id, &ordinal.to_string(), "parent"],
        );
        return Ok(Some(candidates[index].clone()));
    }
    Ok(None)
}

#[derive(Debug, Clone)]
struct GenerationTemplateContext {
    seed: String,
    profile_id: String,
    recipe_id: String,
    ordinal: usize,
    parent_def_name: Option<String>,
    first_name: Option<String>,
    middle_name: Option<String>,
    last_name: Option<String>,
    full_name: Option<String>,
    source_def_name: Option<String>,
    target_def_name: Option<String>,
}

fn generate_entity_from_recipe(
    game: &mut LoadedGame,
    catalog: &GenerationCatalog,
    profile: &WorldGenerationProfile,
    recipe: &GenerationRecipe,
    seed: &str,
    ordinal: usize,
    parent_def_name: Option<&str>,
) -> Result<GeneratedEntityReference> {
    let mut context = GenerationTemplateContext {
        seed: seed.to_owned(),
        profile_id: profile.profile_id.clone(),
        recipe_id: recipe.recipe_id.clone(),
        ordinal,
        parent_def_name: parent_def_name.map(str::to_owned),
        first_name: None,
        middle_name: None,
        last_name: None,
        full_name: None,
        source_def_name: None,
        target_def_name: None,
    };

    let mut components = IndexMap::new();
    for (component_name, component_template) in &recipe.components {
        let component = generate_component_value(
            game,
            catalog,
            profile,
            recipe,
            &mut context,
            component_name,
            component_template,
            component_name,
        )?;
        components.insert(component_name.clone(), component);
    }

    merge_recipe_tags(&mut components, &recipe.tags);
    if let Some(parent_def_name) = parent_def_name {
        ensure_location_parent(&mut components, parent_def_name);
    }

    let generation_component = serde_json::json!({
        "profileID": profile.profile_id,
        "recipeID": recipe.recipe_id,
        "seed": seed,
        "ordinal": ordinal + 1
    });
    components.insert("Generation".to_owned(), generation_component);

    let template = recipe
        .def_name_template
        .as_deref()
        .unwrap_or_else(|| default_def_name_template(&recipe.kind));
    let def_name = render_generation_template(template, &context);
    if game.entity_definitions.contains_key(&def_name) {
        return Err(GenerationError::Failed {
            message: format!("generated duplicate defName `{def_name}`"),
        }
        .into());
    }

    let id = EntityId(
        game.world
            .entities
            .iter()
            .map(|entity| entity.id.0)
            .max()
            .unwrap_or(0)
            + 1,
    );
    let entity = RuntimeEntity {
        id,
        def_name: def_name.clone(),
        components: components.clone(),
    };
    game.entity_definitions.insert(
        def_name.clone(),
        EntityDefinition {
            def_name: def_name.clone(),
            components: components.clone(),
            presentation: UiPresentation::default(),
        },
    );
    game.world.entities.push(entity);

    Ok(GeneratedEntityReference {
        def_name,
        kind: recipe.kind.clone(),
        recipe_id: recipe.recipe_id.clone(),
    })
}

fn default_def_name_template(kind: &str) -> &'static str {
    match kind {
        "actor" => "Actor_Generated_{index}",
        "place" => "Zone_Generated_{index}",
        "group" => "Group_Generated_{index}",
        "relationship" => "Relationship_Generated_{index}",
        "rumor" => "Rumor_Generated_{index}",
        _ => "Entity_Generated_{index}",
    }
}

fn generate_component_value(
    game: &LoadedGame,
    catalog: &GenerationCatalog,
    profile: &WorldGenerationProfile,
    recipe: &GenerationRecipe,
    context: &mut GenerationTemplateContext,
    component_name: &str,
    value: &Value,
    path: &str,
) -> Result<Value> {
    if component_name == "Relationship" {
        if let Some(object) = value.as_object() {
            return generate_relationship_component(
                game, catalog, profile, recipe, context, object,
            );
        }
    }
    generate_template_value(game, catalog, profile, recipe, context, value, path)
}

fn generate_relationship_component(
    game: &LoadedGame,
    catalog: &GenerationCatalog,
    profile: &WorldGenerationProfile,
    recipe: &GenerationRecipe,
    context: &mut GenerationTemplateContext,
    object: &Map<String, Value>,
) -> Result<Value> {
    let mut generated = Map::new();
    if let Some(value) = object.get("sourceID") {
        let source = generate_template_value(
            game,
            catalog,
            profile,
            recipe,
            context,
            value,
            "Relationship.sourceID",
        )?;
        if let Some(source_def_name) = source.as_str() {
            context.source_def_name = Some(source_def_name.to_owned());
        }
        generated.insert("sourceID".to_owned(), source);
    }
    if let Some(value) = object.get("targetID") {
        let target = generate_template_value(
            game,
            catalog,
            profile,
            recipe,
            context,
            value,
            "Relationship.targetID",
        )?;
        if let Some(target_def_name) = target.as_str() {
            context.target_def_name = Some(target_def_name.to_owned());
        }
        generated.insert("targetID".to_owned(), target);
    }
    for (key, value) in object {
        if key == "sourceID" || key == "targetID" {
            continue;
        }
        generated.insert(
            key.clone(),
            generate_template_value(
                game,
                catalog,
                profile,
                recipe,
                context,
                value,
                &format!("Relationship.{key}"),
            )?,
        );
    }
    Ok(Value::Object(generated))
}

fn generate_template_value(
    game: &LoadedGame,
    catalog: &GenerationCatalog,
    profile: &WorldGenerationProfile,
    recipe: &GenerationRecipe,
    context: &mut GenerationTemplateContext,
    value: &Value,
    path: &str,
) -> Result<Value> {
    if let Some(object) = value.as_object() {
        if let Some(generate) = object.get("generate").and_then(Value::as_str) {
            return generate_directive_value(
                game, catalog, profile, recipe, context, object, generate, path,
            );
        }

        let mut generated = Map::new();
        for (key, value) in object {
            generated.insert(
                key.clone(),
                generate_template_value(
                    game,
                    catalog,
                    profile,
                    recipe,
                    context,
                    value,
                    &format!("{path}.{key}"),
                )?,
            );
        }
        return Ok(Value::Object(generated));
    }

    if let Some(array) = value.as_array() {
        return Ok(Value::Array(
            array
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    generate_template_value(
                        game,
                        catalog,
                        profile,
                        recipe,
                        context,
                        item,
                        &format!("{path}[{index}]"),
                    )
                })
                .collect::<Result<Vec<_>>>()?,
        ));
    }

    Ok(value.clone())
}

fn generate_directive_value(
    game: &LoadedGame,
    catalog: &GenerationCatalog,
    profile: &WorldGenerationProfile,
    recipe: &GenerationRecipe,
    context: &mut GenerationTemplateContext,
    object: &Map<String, Value>,
    generate: &str,
    path: &str,
) -> Result<Value> {
    match generate {
        "name" => {
            let name_type = object
                .get("nameType")
                .and_then(Value::as_str)
                .ok_or_else(|| GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("{path}.nameType is required"),
                })?;
            let tags = generation_directive_tags(object, profile);
            let selected = select_name(catalog, name_type, &tags, context, path)?;
            match name_type {
                "first" => context.first_name = Some(selected.clone()),
                "middle" => context.middle_name = Some(selected.clone()),
                "last" => context.last_name = Some(selected.clone()),
                _ => {}
            }
            Ok(Value::String(selected))
        }
        "fullName" => {
            let first_tags = generation_directive_named_tags(object, "firstTags", profile);
            let last_tags = generation_directive_named_tags(object, "lastTags", profile);
            let first = select_name(catalog, "first", &first_tags, context, "fullName.first")?;
            let last = select_name(catalog, "last", &last_tags, context, "fullName.last")?;
            let full = format!("{first} {last}");
            context.first_name = Some(first);
            context.last_name = Some(last);
            context.full_name = Some(full.clone());
            Ok(Value::String(full))
        }
        "intRange" => {
            let min = object.get("min").and_then(Value::as_i64).ok_or_else(|| {
                GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("{path}.min is required"),
                }
            })?;
            let max = object.get("max").and_then(Value::as_i64).ok_or_else(|| {
                GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("{path}.max is required"),
                }
            })?;
            if min > max {
                return Err(GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("{path}.min must be <= max"),
                }
                .into());
            }
            let span = (max - min + 1) as usize;
            let value = min
                + stable_index(
                    span,
                    &[
                        &context.seed,
                        &context.recipe_id,
                        &context.ordinal.to_string(),
                        path,
                    ],
                ) as i64;
            Ok(Value::Number(value.into()))
        }
        "pickOne" => {
            let values = object
                .get("values")
                .and_then(Value::as_array)
                .ok_or_else(|| GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("{path}.values must be an array"),
                })?;
            if values.is_empty() {
                return Err(GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("{path}.values must not be empty"),
                }
                .into());
            }
            let index = stable_index(
                values.len(),
                &[
                    &context.seed,
                    &context.recipe_id,
                    &context.ordinal.to_string(),
                    path,
                ],
            );
            Ok(values[index].clone())
        }
        "entityRef" => {
            let query_value = object
                .get("query")
                .ok_or_else(|| GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("{path}.query is required"),
                })?;
            let query: GenerationEntityQuery = serde_json::from_value(query_value.clone())?;
            let selected = select_entity_ref(game, &query, context, path)?;
            Ok(Value::String(selected))
        }
        "template" => {
            let text = object.get("text").and_then(Value::as_str).ok_or_else(|| {
                GenerationError::Invalid {
                    id: recipe.recipe_id.clone(),
                    message: format!("{path}.text is required"),
                }
            })?;
            Ok(Value::String(render_generation_template(text, context)))
        }
        other => Err(GenerationError::Invalid {
            id: recipe.recipe_id.clone(),
            message: format!("unsupported generator `{other}` at {path}"),
        }
        .into()),
    }
}

fn generation_directive_tags(
    object: &Map<String, Value>,
    profile: &WorldGenerationProfile,
) -> Vec<String> {
    generation_directive_named_tags(object, "tags", profile)
}

fn generation_directive_named_tags(
    object: &Map<String, Value>,
    field: &str,
    profile: &WorldGenerationProfile,
) -> Vec<String> {
    let tags = object
        .get(field)
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    if tags.is_empty() {
        profile.default_name_tags.clone()
    } else {
        tags
    }
}

fn select_name(
    catalog: &GenerationCatalog,
    name_type: &str,
    tags: &[String],
    context: &GenerationTemplateContext,
    path: &str,
) -> Result<String> {
    let entries = catalog
        .name_pools
        .values()
        .filter(|pool| pool.name_type == name_type)
        .flat_map(|pool| pool.entries.iter())
        .filter(|entry| {
            tags.iter()
                .all(|tag| entry.tags.iter().any(|candidate| candidate == tag))
        })
        .collect::<Vec<_>>();
    if entries.is_empty() {
        return Err(GenerationError::Failed {
            message: format!("no `{name_type}` names match tags {tags:?}"),
        }
        .into());
    }
    let total_weight = entries.iter().map(|entry| entry.weight).sum::<u64>();
    let mut roll = generation_stable_hash(&[
        &context.seed,
        &context.recipe_id,
        &context.ordinal.to_string(),
        path,
        name_type,
    ]) % total_weight;
    for entry in entries {
        if roll < entry.weight {
            return Ok(entry.value.clone());
        }
        roll -= entry.weight;
    }
    unreachable!("weighted name selection should return before exhausting entries")
}

fn select_entity_ref(
    game: &LoadedGame,
    query: &GenerationEntityQuery,
    context: &GenerationTemplateContext,
    path: &str,
) -> Result<String> {
    let mut candidates = query_entities(game, query);
    if path.ends_with("targetID") {
        if let Some(source_def_name) = context.source_def_name.as_deref() {
            candidates.retain(|candidate| candidate != source_def_name);
        }
    }
    if candidates.is_empty() {
        return Err(GenerationError::Failed {
            message: format!("entityRef at {path} matched no entities"),
        }
        .into());
    }
    let index = stable_index(
        candidates.len(),
        &[
            &context.seed,
            &context.recipe_id,
            &context.ordinal.to_string(),
            path,
        ],
    );
    Ok(candidates[index].clone())
}

fn query_entities(game: &LoadedGame, query: &GenerationEntityQuery) -> Vec<String> {
    game.world
        .entities
        .iter()
        .filter(|entity| entity_matches_generation_query(entity, query))
        .map(|entity| entity.def_name.clone())
        .collect()
}

fn entity_matches_generation_query(entity: &RuntimeEntity, query: &GenerationEntityQuery) -> bool {
    if !query
        .all_components
        .iter()
        .all(|component| entity.components.contains_key(component))
    {
        return false;
    }
    let tags = tag_values(&entity.components);
    if !query
        .all_tags
        .iter()
        .all(|tag| tags.contains(&tag.as_str()))
    {
        return false;
    }
    if !query.any_tags.is_empty()
        && !query
            .any_tags
            .iter()
            .any(|tag| tags.contains(&tag.as_str()))
    {
        return false;
    }
    true
}

fn merge_recipe_tags(components: &mut IndexMap<String, Value>, tags: &[String]) {
    if tags.is_empty() {
        return;
    }
    let tags_component = components
        .entry("Tags".to_owned())
        .or_insert_with(|| serde_json::json!({ "values": [] }));
    if !tags_component.is_object() {
        *tags_component = serde_json::json!({ "values": [] });
    }
    let object = tags_component
        .as_object_mut()
        .expect("Tags component should be an object");
    let values = object
        .entry("values".to_owned())
        .or_insert_with(|| Value::Array(Vec::new()));
    if !values.is_array() {
        *values = Value::Array(Vec::new());
    }
    let values = values
        .as_array_mut()
        .expect("Tags.values should be an array");
    for tag in tags {
        if !values.iter().any(|value| value.as_str() == Some(tag)) {
            values.push(Value::String(tag.clone()));
        }
    }
}

fn ensure_location_parent(components: &mut IndexMap<String, Value>, parent_def_name: &str) {
    let location = components
        .entry("Location".to_owned())
        .or_insert_with(|| serde_json::json!({}));
    if !location.is_object() {
        *location = serde_json::json!({});
    }
    location
        .as_object_mut()
        .expect("Location should be an object")
        .entry("parentID".to_owned())
        .or_insert_with(|| Value::String(parent_def_name.to_owned()));
}

fn parent_or_ancestor_has_tags(game: &LoadedGame, parent_def_name: &str, tags: &[String]) -> bool {
    let mut current = Some(parent_def_name.to_owned());
    let mut visited = HashSet::new();
    while let Some(def_name) = current {
        if !visited.insert(def_name.clone()) {
            return false;
        }
        let Some(entity) = game.world.entity_for_def(&def_name) else {
            return false;
        };
        let entity_tags = tag_values(&entity.components);
        if tags.iter().all(|tag| entity_tags.contains(&tag.as_str())) {
            return true;
        }
        current = location_parent_id_from_components(&entity.components).map(str::to_owned);
    }
    false
}

fn render_generation_template(template: &str, context: &GenerationTemplateContext) -> String {
    let index = format!("{:04}", context.ordinal + 1);
    let raw_index = (context.ordinal + 1).to_string();
    let replacements = [
        ("{index}", index.as_str()),
        ("{ordinal}", raw_index.as_str()),
        ("{profileID}", context.profile_id.as_str()),
        ("{recipeID}", context.recipe_id.as_str()),
        (
            "{parentDefName}",
            context.parent_def_name.as_deref().unwrap_or(""),
        ),
        ("{firstName}", context.first_name.as_deref().unwrap_or("")),
        ("{middleName}", context.middle_name.as_deref().unwrap_or("")),
        ("{lastName}", context.last_name.as_deref().unwrap_or("")),
        ("{fullName}", context.full_name.as_deref().unwrap_or("")),
        (
            "{sourceDefName}",
            context.source_def_name.as_deref().unwrap_or(""),
        ),
        (
            "{targetDefName}",
            context.target_def_name.as_deref().unwrap_or(""),
        ),
    ];
    let mut rendered = template.to_owned();
    for (placeholder, value) in replacements {
        rendered = rendered.replace(placeholder, value);
    }
    rendered
}

fn increment_generation_count(counts: &mut IndexMap<String, usize>, key: &str) {
    *counts.entry(key.to_owned()).or_default() += 1;
}

fn stable_index(len: usize, parts: &[&str]) -> usize {
    if len == 0 {
        return 0;
    }
    (generation_stable_hash(parts) as usize) % len
}

fn stable_unit_interval(parts: &[&str]) -> f64 {
    (generation_stable_hash(parts) % 10_000) as f64 / 10_000.0
}

fn generation_stable_hash(parts: &[&str]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for part in parts {
        for byte in part.as_bytes() {
            hash ^= *byte as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
        hash ^= 0xff;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn default_generation_weight() -> u64 {
    1
}

fn default_rumor_propagation_timing() -> String {
    "event".to_owned()
}

fn default_rumor_recipient_scope() -> String {
    "sameLocation".to_owned()
}

fn default_aggregate_update_timing() -> String {
    "weeklyEnd".to_owned()
}

fn default_true() -> bool {
    true
}

fn default_one_i64() -> i64 {
    1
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

fn validate_simulation_detail_config(configs: &IndexMap<String, ConfigDefinition>) -> Result<()> {
    if configs.contains_key("core.simulation_detail_rules") {
        simulation_detail_rules_from_configs(configs)
            .map(|_| ())
            .map_err(|message| LoadError::InvalidSimulationDetailConfig { message })?;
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

fn validate_simulation_detail_components(
    entity_definitions: &IndexMap<String, EntityDefinition>,
) -> Result<()> {
    for definition in entity_definitions.values() {
        if let Some(detail) = definition.components.get("SimulationDetail") {
            simulation_detail_minimum_tier_from_value(detail)
                .and_then(|_| simulation_detail_force_planned_from_value(detail).map(|_| ()))
                .map_err(|message| LoadError::InvalidSimulationDetail {
                    def_name: definition.def_name.clone(),
                    message,
                })?;
        }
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

fn validate_goal_definitions(
    goal_definitions: &IndexMap<String, GoalDefinition>,
    entity_definitions: &IndexMap<String, EntityDefinition>,
    actions: &IndexMap<String, ActionDefinition>,
    knowledge_definitions: &IndexMap<String, KnowledgeTopicDefinition>,
    effect_definitions: &IndexMap<String, EffectDefinition>,
    event_definitions: &IndexMap<String, EventDefinition>,
    templates: &IndexMap<String, TemplateDefinition>,
) -> Result<()> {
    for goal in goal_definitions.values() {
        if goal.goal_id.trim().is_empty()
            || goal.display_name.trim().is_empty()
            || goal.kind.trim().is_empty()
            || goal.summary.trim().is_empty()
        {
            return Err(LoadError::InvalidGoal {
                goal_id: goal.goal_id.clone(),
                message: "goalID, displayName, kind, and summary must be non-empty".to_owned(),
            }
            .into());
        }
        for entity_def_name in &goal.related_entities {
            if !entity_definitions.contains_key(entity_def_name) {
                return Err(LoadError::GoalUnknownEntity {
                    goal_id: goal.goal_id.clone(),
                    entity_def_name: entity_def_name.clone(),
                }
                .into());
            }
        }
        for action_id in &goal.suggested_actions {
            if !actions.contains_key(action_id) {
                return Err(LoadError::GoalUnknownAction {
                    goal_id: goal.goal_id.clone(),
                    action_id: action_id.clone(),
                }
                .into());
            }
        }
        for recommendation in &goal.recommended_actions {
            if !actions.contains_key(&recommendation.action_id) {
                return Err(LoadError::GoalUnknownAction {
                    goal_id: goal.goal_id.clone(),
                    action_id: recommendation.action_id.clone(),
                }
                .into());
            }
            if !entity_definitions.contains_key(&recommendation.target_def_name) {
                return Err(LoadError::GoalUnknownEntity {
                    goal_id: goal.goal_id.clone(),
                    entity_def_name: recommendation.target_def_name.clone(),
                }
                .into());
            }
            if recommendation.reason.trim().is_empty() {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: "recommendedActions.reason must be non-empty".to_owned(),
                }
                .into());
            }
        }
        if let Some(deadline) = &goal.deadline {
            if deadline.due_week == 0 {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: "deadline.dueWeek must be greater than 0".to_owned(),
                }
                .into());
            }
        }
        if let Some(consequence) = &goal.deadline_consequence {
            if consequence.summary.trim().is_empty() {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: "deadlineConsequence.summary must be non-empty".to_owned(),
                }
                .into());
            }
            if !matches!(consequence.timing.mode.as_str(), "immediate" | "delayed") {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: format!(
                        "deadlineConsequence.timing.mode `{}` must be immediate or delayed",
                        consequence.timing.mode
                    ),
                }
                .into());
            }
            if let Some(primary_entity) = &consequence.primary_entity {
                if !entity_definitions.contains_key(primary_entity) {
                    return Err(LoadError::GoalUnknownEntity {
                        goal_id: goal.goal_id.clone(),
                        entity_def_name: primary_entity.clone(),
                    }
                    .into());
                }
            }
            for effect in &consequence.effects {
                validate_goal_consequence_effect(
                    goal,
                    consequence,
                    effect,
                    entity_definitions,
                    effect_definitions,
                    event_definitions,
                    templates,
                )?;
            }
        }
        for knowledge_id in [&goal.knowledge_gate, &goal.completion_knowledge]
            .into_iter()
            .flatten()
        {
            if !knowledge_definitions.contains_key(knowledge_id) {
                return Err(LoadError::GoalUnknownKnowledge {
                    goal_id: goal.goal_id.clone(),
                    knowledge_id: knowledge_id.clone(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_goal_consequence_effect(
    goal: &GoalDefinition,
    consequence: &GoalDeadlineConsequenceDefinition,
    effect: &ActionEffect,
    entity_definitions: &IndexMap<String, EntityDefinition>,
    effect_definitions: &IndexMap<String, EffectDefinition>,
    event_definitions: &IndexMap<String, EventDefinition>,
    templates: &IndexMap<String, TemplateDefinition>,
) -> Result<()> {
    let Some(effect_definition) = effect_definitions.get(&effect.effect_type) else {
        return Err(LoadError::InvalidGoal {
            goal_id: goal.goal_id.clone(),
            message: format!(
                "deadlineConsequence uses unregistered effect type `{}`",
                effect.effect_type
            ),
        }
        .into());
    };
    if effect_definition.executor != "engine"
        || !matches!(
            effect.effect_type.as_str(),
            "modifyComponentField"
                | "modifyRelationshipField"
                | "emitEvent"
                | "createOutputRequest"
        )
    {
        return Err(LoadError::InvalidGoal {
            goal_id: goal.goal_id.clone(),
            message: format!(
                "deadlineConsequence uses unsupported effect `{}`",
                effect.effect_type
            ),
        }
        .into());
    }
    if goal_effect_uses_target_reference(effect) && consequence.primary_entity.is_none() {
        return Err(LoadError::InvalidGoal {
            goal_id: goal.goal_id.clone(),
            message: "deadlineConsequence.primaryEntity is required when effects use `target`"
                .to_owned(),
        }
        .into());
    }

    match effect.effect_type.as_str() {
        "modifyComponentField" => {
            validate_goal_effect_required_string(goal, effect, "entity")?;
            validate_goal_effect_required_string(goal, effect, "component")?;
            validate_goal_effect_required_string(goal, effect, "field")?;
            if effect.data.get("delta").and_then(Value::as_i64).is_none() {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: "modifyComponentField.delta must be an integer".to_owned(),
                }
                .into());
            }
            validate_goal_effect_entity_ref(goal, effect, "entity", entity_definitions)?;
        }
        "modifyRelationshipField" => {
            validate_goal_effect_required_string(goal, effect, "source")?;
            validate_goal_effect_required_string(goal, effect, "target")?;
            validate_goal_effect_required_string(goal, effect, "field")?;
            if effect.data.get("delta").and_then(Value::as_i64).is_none() {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: "modifyRelationshipField.delta must be an integer".to_owned(),
                }
                .into());
            }
            validate_goal_effect_entity_ref(goal, effect, "source", entity_definitions)?;
            validate_goal_effect_entity_ref(goal, effect, "target", entity_definitions)?;
        }
        "emitEvent" => {
            let event_type = validate_goal_effect_required_string(goal, effect, "eventType")?;
            if !event_definitions.contains_key(&event_type) {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: format!("emitEvent references unknown event type `{event_type}`"),
                }
                .into());
            }
            validate_goal_effect_required_string(goal, effect, "source")?;
            validate_goal_effect_required_string(goal, effect, "target")?;
            validate_goal_effect_required_string(goal, effect, "location")?;
            validate_goal_effect_entity_ref(goal, effect, "source", entity_definitions)?;
            validate_goal_effect_entity_ref(goal, effect, "target", entity_definitions)?;
            validate_goal_effect_entity_ref(goal, effect, "location", entity_definitions)?;
        }
        "createOutputRequest" => {
            let template_id = validate_goal_effect_required_string(goal, effect, "templateID")?;
            if !templates.contains_key(&template_id) {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: format!(
                        "createOutputRequest references unknown template `{template_id}`"
                    ),
                }
                .into());
            }
            let Some(bindings) = effect.data.get("bindings").and_then(Value::as_object) else {
                return Err(LoadError::InvalidGoal {
                    goal_id: goal.goal_id.clone(),
                    message: "createOutputRequest.bindings must be an object".to_owned(),
                }
                .into());
            };
            for (binding_name, entity_ref) in bindings {
                let Some(entity_ref) = entity_ref.as_str() else {
                    return Err(LoadError::InvalidGoal {
                        goal_id: goal.goal_id.clone(),
                        message: format!(
                            "createOutputRequest.bindings.{binding_name} must be a string"
                        ),
                    }
                    .into());
                };
                validate_goal_entity_ref_literal(goal, entity_ref, entity_definitions)?;
            }
        }
        _ => {}
    }

    Ok(())
}

fn validate_goal_effect_required_string(
    goal: &GoalDefinition,
    effect: &ActionEffect,
    field: &str,
) -> Result<String> {
    effect
        .data
        .get(field)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| {
            LoadError::InvalidGoal {
                goal_id: goal.goal_id.clone(),
                message: format!("{}.{} must be a string", effect.effect_type, field),
            }
            .into()
        })
}

fn validate_goal_effect_entity_ref(
    goal: &GoalDefinition,
    effect: &ActionEffect,
    field: &str,
    entity_definitions: &IndexMap<String, EntityDefinition>,
) -> Result<()> {
    let entity_ref = validate_goal_effect_required_string(goal, effect, field)?;
    validate_goal_entity_ref_literal(goal, &entity_ref, entity_definitions)
}

fn validate_goal_entity_ref_literal(
    goal: &GoalDefinition,
    entity_ref: &str,
    entity_definitions: &IndexMap<String, EntityDefinition>,
) -> Result<()> {
    if matches!(entity_ref, "actor" | "target") || entity_ref.is_empty() {
        return Ok(());
    }
    if entity_definitions.contains_key(entity_ref) {
        Ok(())
    } else {
        Err(LoadError::GoalUnknownEntity {
            goal_id: goal.goal_id.clone(),
            entity_def_name: entity_ref.to_owned(),
        }
        .into())
    }
}

fn goal_effect_uses_target_reference(effect: &ActionEffect) -> bool {
    effect.data.values().any(value_contains_target_reference)
}

fn value_contains_target_reference(value: &Value) -> bool {
    match value {
        Value::String(text) => text == "target",
        Value::Array(values) => values.iter().any(value_contains_target_reference),
        Value::Object(values) => values.values().any(value_contains_target_reference),
        _ => false,
    }
}

fn validate_rumor_propagation_rules(
    rules: &IndexMap<String, RumorPropagationRuleDefinition>,
    event_definitions: &IndexMap<String, EventDefinition>,
    knowledge_definitions: &IndexMap<String, KnowledgeTopicDefinition>,
) -> Result<()> {
    for rule in rules.values() {
        let Some(timing) = rumor_propagation_timing(&rule.trigger.timing) else {
            return Err(LoadError::RumorPropagationInvalidTiming {
                rule_id: rule.rule_id.clone(),
                timing: rule.trigger.timing.clone(),
            }
            .into());
        };
        if rumor_recipient_scope(&rule.recipient_query.scope).is_none() {
            return Err(LoadError::RumorPropagationInvalidScope {
                rule_id: rule.rule_id.clone(),
                scope: rule.recipient_query.scope.clone(),
            }
            .into());
        }
        for event_type in &rule.trigger.event_types {
            if !event_definitions.contains_key(event_type) {
                return Err(LoadError::RumorPropagationUnknownEventType {
                    rule_id: rule.rule_id.clone(),
                    event_type: event_type.clone(),
                }
                .into());
            }
        }
        if let Some(knowledge_id) = &rule.knowledge_effect.knowledge_id {
            if !knowledge_definitions.contains_key(knowledge_id) {
                return Err(LoadError::RumorPropagationUnknownKnowledge {
                    rule_id: rule.rule_id.clone(),
                    knowledge_id: knowledge_id.clone(),
                }
                .into());
            }
        }
        if timing == RumorPropagationTiming::Event && rule.knowledge_effect.knowledge_delta <= 0 {
            return Err(LoadError::RumorPropagationInvalidCap {
                rule_id: rule.rule_id.clone(),
                message: "knowledgeDelta must be positive for event spread rules".to_owned(),
            }
            .into());
        }
        if rule.knowledge_effect.max_knowledge_value < rule.knowledge_effect.knowledge_delta {
            return Err(LoadError::RumorPropagationInvalidCap {
                rule_id: rule.rule_id.clone(),
                message: "maxKnowledgeValue must be at least knowledgeDelta".to_owned(),
            }
            .into());
        }
        if rule
            .recipient_query
            .max_recipients_per_event
            .is_some_and(|max| max == 0)
        {
            return Err(LoadError::RumorPropagationInvalidCap {
                rule_id: rule.rule_id.clone(),
                message: "maxRecipientsPerEvent must be greater than 0".to_owned(),
            }
            .into());
        }
        if rule
            .recipient_query
            .max_recipients_per_week
            .is_some_and(|max| max == 0)
        {
            return Err(LoadError::RumorPropagationInvalidCap {
                rule_id: rule.rule_id.clone(),
                message: "maxRecipientsPerWeek must be greater than 0".to_owned(),
            }
            .into());
        }
        for effect in &rule.relationship_effects {
            if effect.source.is_empty() || effect.target.is_empty() || effect.field.is_empty() {
                return Err(LoadError::RumorPropagationInvalidRelationshipEffect {
                    rule_id: rule.rule_id.clone(),
                    message: "source, target, and field must be non-empty".to_owned(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_aggregate_update_rules(
    rules: &IndexMap<String, AggregateUpdateRuleDefinition>,
    event_definitions: &IndexMap<String, EventDefinition>,
    effect_definitions: &IndexMap<String, EffectDefinition>,
) -> Result<()> {
    for rule in rules.values() {
        if aggregate_update_timing(&rule.timing).is_none() {
            return Err(LoadError::AggregateUpdateInvalidTiming {
                rule_id: rule.rule_id.clone(),
                timing: rule.timing.clone(),
            }
            .into());
        }
        for tier in &rule.detail_tiers {
            if *tier > 3 {
                return Err(LoadError::AggregateUpdateInvalidTier {
                    rule_id: rule.rule_id.clone(),
                    message: format!("detail tier {tier} must be between 0 and 3"),
                }
                .into());
            }
        }
        if rule.target_query.kinds.is_empty()
            && rule.target_query.all_tags.is_empty()
            && rule.target_query.any_tags.is_empty()
            && rule.target_query.all_components.is_empty()
            && !rule.target_query.population_groups
            && !rule.target_query.named_actors
        {
            return Err(LoadError::AggregateUpdateInvalidTargetQuery {
                rule_id: rule.rule_id.clone(),
                message: "targetQuery must specify at least one selector".to_owned(),
            }
            .into());
        }
        for condition in &rule.conditions {
            if !matches!(
                condition.condition_type.as_str(),
                "hasComponent"
                    | "hasTag"
                    | "componentFieldAtLeast"
                    | "componentFieldAtMost"
                    | "groupCountAtLeast"
                    | "weekEventMatches"
                    | "simulationTierAtLeast"
                    | "simulationTierAtMost"
            ) {
                return Err(LoadError::AggregateUpdateInvalidTargetQuery {
                    rule_id: rule.rule_id.clone(),
                    message: format!("unsupported condition `{}`", condition.condition_type),
                }
                .into());
            }
            for event_type in &condition.event_types {
                if !event_definitions.contains_key(event_type) {
                    return Err(LoadError::AggregateUpdateUnknownEventType {
                        rule_id: rule.rule_id.clone(),
                        event_type: event_type.clone(),
                    }
                    .into());
                }
            }
        }
        for effect in &rule.effects {
            let Some(effect_definition) = effect_definitions.get(&effect.effect_type) else {
                return Err(LoadError::AggregateUpdateUnregisteredEffect {
                    rule_id: rule.rule_id.clone(),
                    effect_type: effect.effect_type.clone(),
                }
                .into());
            };
            if effect_definition.executor != "engine"
                || !matches!(
                    effect.effect_type.as_str(),
                    "modifyComponentField" | "modifyRelationshipField" | "emitAggregateEvent"
                )
            {
                return Err(LoadError::AggregateUpdateUnsupportedEffect {
                    rule_id: rule.rule_id.clone(),
                    effect_type: effect.effect_type.clone(),
                }
                .into());
            }
            validate_aggregate_effect_data(rule, effect, event_definitions)?;
        }
        if let Some(event) = &rule.event {
            if !event_definitions.contains_key(&event.event_type) {
                return Err(LoadError::AggregateUpdateUnknownEventType {
                    rule_id: rule.rule_id.clone(),
                    event_type: event.event_type.clone(),
                }
                .into());
            }
        }
    }

    Ok(())
}

fn validate_aggregate_effect_data(
    rule: &AggregateUpdateRuleDefinition,
    effect: &ActionEffect,
    event_definitions: &IndexMap<String, EventDefinition>,
) -> Result<()> {
    match effect.effect_type.as_str() {
        "modifyComponentField" => {
            for field in ["entity", "component", "field"] {
                if effect.data.get(field).and_then(Value::as_str).is_none() {
                    return Err(LoadError::AggregateUpdateInvalidEffect {
                        rule_id: rule.rule_id.clone(),
                        message: format!("modifyComponentField.{field} must be a string"),
                    }
                    .into());
                }
            }
            if effect.data.get("delta").and_then(Value::as_i64).is_none() {
                return Err(LoadError::AggregateUpdateInvalidEffect {
                    rule_id: rule.rule_id.clone(),
                    message: "modifyComponentField.delta must be an integer".to_owned(),
                }
                .into());
            }
            if let (Some(min), Some(max)) = (
                effect.data.get("min").and_then(Value::as_i64),
                effect.data.get("max").and_then(Value::as_i64),
            ) {
                if min > max {
                    return Err(LoadError::AggregateUpdateInvalidEffect {
                        rule_id: rule.rule_id.clone(),
                        message: "modifyComponentField.min must be <= max".to_owned(),
                    }
                    .into());
                }
            }
        }
        "modifyRelationshipField" => {
            for field in ["source", "target", "field"] {
                if effect.data.get(field).and_then(Value::as_str).is_none() {
                    return Err(LoadError::AggregateUpdateInvalidEffect {
                        rule_id: rule.rule_id.clone(),
                        message: format!("modifyRelationshipField.{field} must be a string"),
                    }
                    .into());
                }
            }
            if effect.data.get("delta").and_then(Value::as_i64).is_none() {
                return Err(LoadError::AggregateUpdateInvalidEffect {
                    rule_id: rule.rule_id.clone(),
                    message: "modifyRelationshipField.delta must be an integer".to_owned(),
                }
                .into());
            }
        }
        "emitAggregateEvent" => {
            let Some(event_type) = effect.data.get("eventType").and_then(Value::as_str) else {
                return Err(LoadError::AggregateUpdateInvalidEffect {
                    rule_id: rule.rule_id.clone(),
                    message: "emitAggregateEvent.eventType must be a string".to_owned(),
                }
                .into());
            };
            if !event_definitions.contains_key(event_type) {
                return Err(LoadError::AggregateUpdateUnknownEventType {
                    rule_id: rule.rule_id.clone(),
                    event_type: event_type.to_owned(),
                }
                .into());
            }
        }
        _ => {}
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

fn validate_action_candidate_providers(
    actions: &IndexMap<String, ActionDefinition>,
    entity_definitions: &IndexMap<String, EntityDefinition>,
) -> Result<()> {
    for action in actions.values() {
        let Some(provider) = &action.npc_candidate_provider else {
            continue;
        };
        if provider.sources.is_empty() {
            return Err(LoadError::InvalidNpcCandidateProvider {
                action_id: action.action_id.clone(),
                message: "sources must contain at least one provider source".to_owned(),
            }
            .into());
        }
        for source in &provider.sources {
            if npc_candidate_provider_source_kind(&source.source).is_none() {
                return Err(LoadError::InvalidNpcCandidateProvider {
                    action_id: action.action_id.clone(),
                    message: format!("unknown provider source `{}`", source.source),
                }
                .into());
            }
            if source.max_candidates == Some(0) {
                return Err(LoadError::InvalidNpcCandidateProvider {
                    action_id: action.action_id.clone(),
                    message: "maxCandidates must be greater than 0".to_owned(),
                }
                .into());
            }
            if source.source == "fixedDefNames" && source.fixed_def_names.is_empty() {
                return Err(LoadError::InvalidNpcCandidateProvider {
                    action_id: action.action_id.clone(),
                    message: "fixedDefNames source requires fixedDefNames".to_owned(),
                }
                .into());
            }
            for target_def_name in &source.fixed_def_names {
                if !entity_definitions.contains_key(target_def_name) {
                    return Err(LoadError::NpcCandidateUnknownFixedTarget {
                        action_id: action.action_id.clone(),
                        target_def_name: target_def_name.clone(),
                    }
                    .into());
                }
            }
        }
    }

    Ok(())
}

fn is_supported_engine_effect(effect_type: &str) -> bool {
    matches!(
        effect_type,
        "modifyComponentField"
            | "modifyRelationshipField"
            | "createOutputRequest"
            | "emitEvent"
            | "emitAggregateEvent"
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

fn relationship_pair_from_components(components: &IndexMap<String, Value>) -> Option<(&str, &str)> {
    let relationship = components.get("Relationship")?;
    let source_def_name = relationship.get("sourceID").and_then(Value::as_str)?;
    let target_def_name = relationship.get("targetID").and_then(Value::as_str)?;
    Some((source_def_name, target_def_name))
}

fn simulation_detail_minimum_tier(
    entity: &RuntimeEntity,
) -> std::result::Result<Option<u8>, String> {
    let Some(detail) = entity.components.get("SimulationDetail") else {
        return Ok(None);
    };
    simulation_detail_minimum_tier_from_value(detail)
}

fn simulation_detail_minimum_tier_from_value(
    detail: &Value,
) -> std::result::Result<Option<u8>, String> {
    let Some(value) = detail.get("minimumTier") else {
        return Ok(None);
    };
    let tier = value
        .as_u64()
        .ok_or_else(|| "SimulationDetail.minimumTier must be an integer from 0 to 3".to_owned())?;
    if tier > 3 {
        return Err("SimulationDetail.minimumTier must be between 0 and 3".to_owned());
    }
    Ok(Some(tier as u8))
}

fn simulation_detail_force_planned(entity: &RuntimeEntity) -> std::result::Result<bool, String> {
    let Some(detail) = entity.components.get("SimulationDetail") else {
        return Ok(false);
    };
    simulation_detail_force_planned_from_value(detail)
}

fn simulation_detail_force_planned_from_value(detail: &Value) -> std::result::Result<bool, String> {
    let Some(value) = detail.get("forcePlanned") else {
        return Ok(false);
    };
    value
        .as_bool()
        .ok_or_else(|| "SimulationDetail.forcePlanned must be a boolean".to_owned())
}

fn student_profile_club_id(components: &IndexMap<String, Value>) -> Option<&str> {
    components
        .get("StudentProfile")
        .and_then(|profile| profile.get("clubID"))
        .or_else(|| {
            components
                .get("StudentProfile")
                .and_then(|profile| profile.get("clubId"))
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

fn simulation_detail_rules_from_configs(
    configs: &IndexMap<String, ConfigDefinition>,
) -> std::result::Result<SimulationDetailRules, String> {
    let Some(config) = configs.get("core.simulation_detail_rules") else {
        return Ok(default_simulation_detail_rules());
    };
    let default = default_simulation_detail_rules();
    let small_world_full_planning_npc_limit = config_usize_field(
        config,
        "smallWorldFullPlanningNpcLimit",
        default.small_world_full_planning_npc_limit,
    )?;
    let active_npc_limit = config_usize_field(config, "activeNpcLimit", default.active_npc_limit)?;
    let focus_npc_limit = config_usize_field(config, "focusNpcLimit", default.focus_npc_limit)?;
    if small_world_full_planning_npc_limit == 0 {
        return Err(
            "core.simulation_detail_rules.smallWorldFullPlanningNpcLimit must be greater than 0"
                .to_owned(),
        );
    }
    if active_npc_limit == 0 {
        return Err(
            "core.simulation_detail_rules.activeNpcLimit must be greater than 0".to_owned(),
        );
    }
    if focus_npc_limit == 0 {
        return Err("core.simulation_detail_rules.focusNpcLimit must be greater than 0".to_owned());
    }
    if focus_npc_limit > active_npc_limit {
        return Err(
            "core.simulation_detail_rules.focusNpcLimit cannot exceed activeNpcLimit".to_owned(),
        );
    }

    let scores = simulation_detail_scores_from_config(config, default.scores)?;
    let relationship_fields = config
        .data
        .get("relationshipFields")
        .map(|value| string_array(value, "core.simulation_detail_rules.relationshipFields"))
        .transpose()?
        .unwrap_or(default.relationship_fields);
    if relationship_fields.is_empty() {
        return Err(
            "core.simulation_detail_rules.relationshipFields must contain at least one field"
                .to_owned(),
        );
    }
    let player_relationship_minimum = config_i64_field(
        config,
        "playerRelationshipMinimum",
        default.player_relationship_minimum,
    )?;
    let high_relationship_minimum = config_i64_field(
        config,
        "highRelationshipMinimum",
        default.high_relationship_minimum,
    )?;
    if player_relationship_minimum < 0 || high_relationship_minimum < 0 {
        return Err(
            "core.simulation_detail_rules relationship minimums must be non-negative".to_owned(),
        );
    }
    let story_tags = config
        .data
        .get("storyTags")
        .map(|value| string_array(value, "core.simulation_detail_rules.storyTags"))
        .transpose()?
        .unwrap_or(default.story_tags);

    validate_simulation_detail_selectors(config)?;

    Ok(SimulationDetailRules {
        small_world_full_planning_npc_limit,
        active_npc_limit,
        focus_npc_limit,
        scores,
        relationship_fields,
        player_relationship_minimum,
        high_relationship_minimum,
        story_tags,
    })
}

fn default_simulation_detail_rules() -> SimulationDetailRules {
    SimulationDetailRules {
        small_world_full_planning_npc_limit: 100,
        active_npc_limit: 64,
        focus_npc_limit: 16,
        scores: SimulationDetailScores {
            forced: 1000,
            player_pick_target: 900,
            minimum_tier: 800,
            same_location: 80,
            player_relationship: 50,
            high_relationship: 35,
            story_tag: 90,
            club_overlap: 25,
            fallback: 1,
        },
        relationship_fields: vec![
            "trust".to_owned(),
            "familiarity".to_owned(),
            "respect".to_owned(),
            "affection".to_owned(),
            "rivalry".to_owned(),
            "gossip".to_owned(),
        ],
        player_relationship_minimum: 15,
        high_relationship_minimum: 40,
        story_tags: vec![
            "story_focus".to_owned(),
            "rumor_subject".to_owned(),
            "rumor_source".to_owned(),
        ],
    }
}

fn simulation_detail_scores_from_config(
    config: &ConfigDefinition,
    default: SimulationDetailScores,
) -> std::result::Result<SimulationDetailScores, String> {
    let Some(scores) = config.data.get("scores") else {
        return Ok(default);
    };
    let scores = scores
        .as_object()
        .ok_or_else(|| "core.simulation_detail_rules.scores must be an object".to_owned())?;

    Ok(SimulationDetailScores {
        forced: score_field(scores, "forced", default.forced)?,
        player_pick_target: score_field(scores, "playerPickTarget", default.player_pick_target)?,
        minimum_tier: score_field(scores, "minimumTier", default.minimum_tier)?,
        same_location: score_field(scores, "sameLocation", default.same_location)?,
        player_relationship: score_field(
            scores,
            "playerRelationship",
            default.player_relationship,
        )?,
        high_relationship: score_field(scores, "highRelationship", default.high_relationship)?,
        story_tag: score_field(scores, "storyTag", default.story_tag)?,
        club_overlap: score_field(scores, "clubOverlap", default.club_overlap)?,
        fallback: score_field(scores, "fallback", default.fallback)?,
    })
}

fn score_field(
    scores: &Map<String, Value>,
    field: &str,
    default: i64,
) -> std::result::Result<i64, String> {
    let Some(value) = scores.get(field) else {
        return Ok(default);
    };
    let score = value.as_i64().ok_or_else(|| {
        format!("core.simulation_detail_rules.scores.{field} must be a non-negative integer")
    })?;
    if score < 0 {
        return Err(format!(
            "core.simulation_detail_rules.scores.{field} must be non-negative"
        ));
    }
    Ok(score)
}

fn config_usize_field(
    config: &ConfigDefinition,
    field: &str,
    default: usize,
) -> std::result::Result<usize, String> {
    let Some(value) = config.data.get(field) else {
        return Ok(default);
    };
    value
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| {
            format!("core.simulation_detail_rules.{field} must be a non-negative integer")
        })
}

fn config_i64_field(
    config: &ConfigDefinition,
    field: &str,
    default: i64,
) -> std::result::Result<i64, String> {
    let Some(value) = config.data.get(field) else {
        return Ok(default);
    };
    value
        .as_i64()
        .ok_or_else(|| format!("core.simulation_detail_rules.{field} must be an integer"))
}

fn validate_simulation_detail_selectors(
    config: &ConfigDefinition,
) -> std::result::Result<(), String> {
    let Some(selectors) = config.data.get("selectors") else {
        return Ok(());
    };
    let selectors = selectors
        .as_array()
        .ok_or_else(|| "core.simulation_detail_rules.selectors must be an array".to_owned())?;
    for (index, selector) in selectors.iter().enumerate() {
        let selector_type = selector
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                format!("core.simulation_detail_rules.selectors.{index}.type must be a string")
            })?;
        if !matches!(
            selector_type,
            "sameLocation"
                | "playerRelationship"
                | "highRelationship"
                | "storyTag"
                | "clubOverlap"
                | "fallback"
                | "playerPickTarget"
                | "minimumTier"
        ) {
            return Err(format!(
                "core.simulation_detail_rules.selectors.{index}.type `{selector_type}` is not supported"
            ));
        }
    }
    Ok(())
}

fn string_array(value: &Value, path: &str) -> std::result::Result<Vec<String>, String> {
    value
        .as_array()
        .ok_or_else(|| format!("{path} must be an array"))?
        .iter()
        .enumerate()
        .map(|(index, value)| {
            value
                .as_str()
                .map(str::to_owned)
                .ok_or_else(|| format!("{path}.{index} must be a string"))
        })
        .collect()
}

fn validate_calendar_config(configs: &IndexMap<String, ConfigDefinition>) -> Result<()> {
    if configs.contains_key("core.calendar") {
        calendar_config_from_configs(configs)
            .map(|_| ())
            .map_err(|message| LoadError::InvalidCalendarConfig { message })?;
    }

    Ok(())
}

fn calendar_config_from_configs(
    configs: &IndexMap<String, ConfigDefinition>,
) -> std::result::Result<CalendarConfig, String> {
    let Some(config) = configs.get("core.calendar") else {
        return Ok(default_calendar_config());
    };
    let default = default_calendar_config();
    let start_date = config
        .data
        .get("startDate")
        .map(|value| {
            value
                .as_object()
                .ok_or_else(|| "core.calendar.startDate must be an object".to_owned())
        })
        .transpose()?;
    let start_year = calendar_i32_field(start_date, "year", default.start_year)?;
    let start_month = calendar_u32_field(start_date, "month", default.start_month)?;
    let start_day = calendar_u32_field(start_date, "day", default.start_day)?;
    validate_civil_date(
        start_year,
        start_month,
        start_day,
        "core.calendar.startDate",
    )?;

    let days_per_turn = calendar_config_u64_field(config, "daysPerTurn", default.days_per_turn)?;
    if days_per_turn == 0 {
        return Err("core.calendar.daysPerTurn must be greater than 0".to_owned());
    }
    let start_week_number =
        calendar_config_u64_field(config, "startWeekNumber", default.start_week_number)?;
    if start_week_number == 0 {
        return Err("core.calendar.startWeekNumber must be greater than 0".to_owned());
    }

    Ok(CalendarConfig {
        start_year,
        start_month,
        start_day,
        days_per_turn,
        start_week_number,
        term_label: calendar_config_string_field(config, "termLabel", &default.term_label)?,
        season_label: calendar_config_string_field(config, "seasonLabel", &default.season_label)?,
        school_year_label: calendar_config_string_field(
            config,
            "schoolYearLabel",
            &default.school_year_label,
        )?,
    })
}

fn default_calendar_config() -> CalendarConfig {
    CalendarConfig {
        start_year: 2026,
        start_month: 4,
        start_day: 6,
        days_per_turn: 7,
        start_week_number: 1,
        term_label: "Spring Term".to_owned(),
        season_label: "Spring".to_owned(),
        school_year_label: "Northbridge Year 1".to_owned(),
    }
}

fn calendar_i32_field(
    object: Option<&Map<String, Value>>,
    field: &str,
    default: i32,
) -> std::result::Result<i32, String> {
    let Some(value) = object.and_then(|object| object.get(field)) else {
        return Ok(default);
    };
    value
        .as_i64()
        .and_then(|value| i32::try_from(value).ok())
        .ok_or_else(|| format!("core.calendar.startDate.{field} must be an integer"))
}

fn calendar_u32_field(
    object: Option<&Map<String, Value>>,
    field: &str,
    default: u32,
) -> std::result::Result<u32, String> {
    let Some(value) = object.and_then(|object| object.get(field)) else {
        return Ok(default);
    };
    value
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .ok_or_else(|| format!("core.calendar.startDate.{field} must be a non-negative integer"))
}

fn calendar_config_u64_field(
    config: &ConfigDefinition,
    field: &str,
    default: u64,
) -> std::result::Result<u64, String> {
    let Some(value) = config.data.get(field) else {
        return Ok(default);
    };
    value
        .as_u64()
        .ok_or_else(|| format!("core.calendar.{field} must be a non-negative integer"))
}

fn calendar_config_string_field(
    config: &ConfigDefinition,
    field: &str,
    default: &str,
) -> std::result::Result<String, String> {
    let Some(value) = config.data.get(field) else {
        return Ok(default.to_owned());
    };
    let text = value
        .as_str()
        .ok_or_else(|| format!("core.calendar.{field} must be a string"))?
        .trim();
    if text.is_empty() {
        return Err(format!("core.calendar.{field} cannot be empty"));
    }
    Ok(text.to_owned())
}

fn validate_civil_date(
    year: i32,
    month: u32,
    day: u32,
    path: &str,
) -> std::result::Result<(), String> {
    if !(1..=12).contains(&month) {
        return Err(format!("{path}.month must be between 1 and 12"));
    }
    let max_day = days_in_month(year, month);
    if day == 0 || day > max_day {
        return Err(format!("{path}.day must be between 1 and {max_day}"));
    }
    Ok(())
}

fn calendar_clock_view(clock: SaveClock, config: &CalendarConfig) -> CalendarClockView {
    let start_serial = days_from_civil(config.start_year, config.start_month, config.start_day);
    let elapsed_days = u64_to_i64_saturating(clock.week.saturating_mul(config.days_per_turn));
    let range_start_serial = start_serial.saturating_add(elapsed_days);
    let range_end_serial = range_start_serial.saturating_add(u64_to_i64_saturating(
        config.days_per_turn.saturating_sub(1),
    ));
    let range_start = game_date_view(range_start_serial);
    let range_end = game_date_view(range_end_serial);
    let week_number = config.start_week_number.saturating_add(clock.week);
    let date_range_label = date_range_label(&range_start, &range_end);

    CalendarClockView {
        tick: clock.tick,
        week: clock.week,
        week_number,
        week_label: format!("Week {week_number}"),
        date: range_start.clone(),
        range_start: range_start.clone(),
        range_end,
        date_label: range_start.long_label.clone(),
        date_range_label,
        term_label: config.term_label.clone(),
        season_label: config.season_label.clone(),
        school_year_label: config.school_year_label.clone(),
        days_per_turn: config.days_per_turn,
    }
}

fn game_date_view(serial_day: i64) -> GameDateView {
    let (year, month, day) = civil_from_days(serial_day);
    let weekday = weekday_name(serial_day);
    let short_weekday = short_weekday_name(serial_day);
    let month_name = month_name(month);
    let short_month = short_month_name(month);
    GameDateView {
        year,
        month,
        day,
        weekday: weekday.to_owned(),
        month_name: month_name.to_owned(),
        short_month: short_month.to_owned(),
        label: format!("{short_weekday}, {short_month} {day}"),
        long_label: format!("{weekday}, {short_month} {day}, {year}"),
    }
}

fn date_range_label(start: &GameDateView, end: &GameDateView) -> String {
    if start.year == end.year && start.month == end.month {
        format!("{} {} - {}", start.short_month, start.day, end.day)
    } else if start.year == end.year {
        format!(
            "{} {} - {} {}",
            start.short_month, start.day, end.short_month, end.day
        )
    } else {
        format!(
            "{} {}, {} - {} {}, {}",
            start.short_month, start.day, start.year, end.short_month, end.day, end.year
        )
    }
}

fn u64_to_i64_saturating(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = i64::from(year) - if month <= 2 { 1 } else { 0 };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_prime = i64::from(month) + if month > 2 { -3 } else { 9 };
    let day_of_year = (153 * month_prime + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(serial_day: i64) -> (i32, u32, u32) {
    let serial_day = serial_day + 719_468;
    let era = if serial_day >= 0 {
        serial_day
    } else {
        serial_day - 146_096
    } / 146_097;
    let day_of_era = serial_day - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    let year = year + if month <= 2 { 1 } else { 0 };
    (year as i32, month as u32, day as u32)
}

fn weekday_name(serial_day: i64) -> &'static str {
    match (serial_day + 4).rem_euclid(7) {
        0 => "Sunday",
        1 => "Monday",
        2 => "Tuesday",
        3 => "Wednesday",
        4 => "Thursday",
        5 => "Friday",
        _ => "Saturday",
    }
}

fn short_weekday_name(serial_day: i64) -> &'static str {
    match (serial_day + 4).rem_euclid(7) {
        0 => "Sun",
        1 => "Mon",
        2 => "Tue",
        3 => "Wed",
        4 => "Thu",
        5 => "Fri",
        _ => "Sat",
    }
}

fn month_name(month: u32) -> &'static str {
    match month {
        1 => "January",
        2 => "February",
        3 => "March",
        4 => "April",
        5 => "May",
        6 => "June",
        7 => "July",
        8 => "August",
        9 => "September",
        10 => "October",
        11 => "November",
        _ => "December",
    }
}

fn short_month_name(month: u32) -> &'static str {
    match month {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        _ => "Dec",
    }
}

fn validate_ui_token_config(configs: &IndexMap<String, ConfigDefinition>) -> Result<()> {
    if configs.contains_key("core.ui_tokens") {
        ui_token_definitions_from_configs(configs)
            .map(|_| ())
            .map_err(|message| LoadError::InvalidUiTokenConfig { message })?;
    }

    Ok(())
}

fn ui_token_definitions_from_configs(
    configs: &IndexMap<String, ConfigDefinition>,
) -> std::result::Result<IndexMap<String, UiTokenDefinition>, String> {
    let Some(config) = configs.get("core.ui_tokens") else {
        return Ok(IndexMap::new());
    };
    let Some(tokens) = config.data.get("tokens") else {
        return Ok(IndexMap::new());
    };
    let definitions: IndexMap<String, UiTokenDefinition> = serde_json::from_value(tokens.clone())
        .map_err(|error| {
        format!("core.ui_tokens.tokens must be an object of token records: {error}")
    })?;
    for (id, token) in &definitions {
        if id.trim().is_empty() {
            return Err("core.ui_tokens.tokens cannot contain an empty token id".to_owned());
        }
        for (field, value) in [
            ("label", token.label.as_deref()),
            ("tone", token.tone.as_deref()),
            ("icon", token.icon.as_deref()),
        ] {
            if value.is_some_and(|text| text.trim().is_empty()) {
                return Err(format!(
                    "core.ui_tokens.tokens.{id}.{field} cannot be empty"
                ));
            }
        }
        if let Some(color) = token.color.as_deref() {
            validate_ui_token_color(id, color)?;
        }
    }
    Ok(definitions)
}

fn validate_ui_token_color(id: &str, color: &str) -> std::result::Result<(), String> {
    let color = color.trim();
    let hex = color.strip_prefix('#').ok_or_else(|| {
        format!("core.ui_tokens.tokens.{id}.color must be a hex color like #2f9e6d")
    })?;
    if !matches!(hex.len(), 3 | 6) || !hex.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(format!(
            "core.ui_tokens.tokens.{id}.color must be a 3 or 6 digit hex color"
        ));
    }
    Ok(())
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

fn relationship_pair_key(source_def_name: &str, target_def_name: &str) -> String {
    format!(
        "{}:{}{}",
        source_def_name.len(),
        source_def_name,
        target_def_name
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

fn planned_action_counts(picks: &[PlanPickInput]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for pick in picks {
        let key = format!("{}:{}", pick.action_id, pick.target_def_name);
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

fn push_unique_string(values: &mut Vec<String>, value: String) {
    if !values.iter().any(|existing| existing == &value) {
        values.push(value);
    }
}

fn push_unique_ui_link(values: &mut Vec<UiEntityLinkView>, value: UiEntityLinkView) {
    if !values
        .iter()
        .any(|existing| existing.def_name == value.def_name)
    {
        values.push(value);
    }
}

fn push_unique_ui_action_card(values: &mut Vec<UiActionCardView>, value: UiActionCardView) {
    if !values.iter().any(|existing| {
        existing.action_id == value.action_id && existing.target.def_name == value.target.def_name
    }) {
        values.push(value);
    }
}

fn sort_ui_action_cards(values: &mut [UiActionCardView]) {
    values.sort_by(|left, right| {
        right
            .is_available
            .cmp(&left.is_available)
            .then_with(|| {
                right
                    .presentation
                    .sort_priority
                    .unwrap_or_default()
                    .cmp(&left.presentation.sort_priority.unwrap_or_default())
            })
            .then_with(|| left.title.cmp(&right.title))
            .then_with(|| left.target.display_name.cmp(&right.target.display_name))
    });
}

fn entity_action_group_id(page_kind: &str, action: &UiActionCardView) -> String {
    let words = [
        action.action_id.as_str(),
        action.title.as_str(),
        action.category.as_deref().unwrap_or_default(),
        action
            .presentation
            .category_label
            .as_deref()
            .unwrap_or_default(),
        action.presentation.tone.as_deref().unwrap_or_default(),
    ]
    .join(" ")
    .to_ascii_lowercase();

    if page_kind == "rumor" || words.contains("rumor") || words.contains("argument") {
        "investigate".to_owned()
    } else if words.contains("study") || words.contains("academic") || words.contains("mind") {
        "study".to_owned()
    } else if words.contains("social")
        || words.contains("relationship")
        || words.contains("hang")
        || words.contains("help")
        || words.contains("teacher")
        || words.contains("club")
    {
        "relationship".to_owned()
    } else if page_kind == "place" {
        "local".to_owned()
    } else {
        "spend_time".to_owned()
    }
}

fn entity_action_group_meta(id: &str) -> (&'static str, &'static str, &'static str) {
    match id {
        "investigate" => (
            "Investigate",
            "Moves that uncover, test, or shape what people think they know.",
            "rumor",
        ),
        "study" => (
            "Study",
            "Moves that push subjects, skills, and school pressure forward.",
            "mind",
        ),
        "relationship" => (
            "Relationship",
            "Moves that spend time with people and shift social standing.",
            "social",
        ),
        "local" => (
            "Local Actions",
            "Moves that make sense because of where you are looking.",
            "place",
        ),
        _ => (
            "Spend Time",
            "General moves that spend moments with this part of the world.",
            "life",
        ),
    }
}

fn ui_tag_is_signal(tag: &str) -> bool {
    !matches!(
        tag,
        "player"
            | "student"
            | "staff"
            | "location"
            | "subject"
            | "rumor"
            | "club"
            | "public_place"
            | "generated"
    )
}

fn action_entry_is_target_mismatch(entry: &ActionMenuEntry) -> bool {
    entry
        .locked_reasons
        .iter()
        .any(|reason| reason.code == "target_query")
}

fn ui_cost_text(cost: &Value) -> String {
    if let Some(weekly_actions) = cost.get("weeklyActions").and_then(Value::as_i64) {
        format!(
            "{} moment{}",
            weekly_actions,
            if weekly_actions == 1 { "" } else { "s" }
        )
    } else {
        "cost varies".to_owned()
    }
}

struct ActionSignalSpec {
    id: &'static str,
    label: &'static str,
    value: i64,
    kind: &'static str,
    tone: &'static str,
    fallback_color: &'static str,
    fallback_icon: &'static str,
}

fn action_component_signal_spec(
    component: &str,
    field: &str,
    value: i64,
) -> Option<ActionSignalSpec> {
    let (id, label, tone, color, icon) = match (component, field) {
        ("StudentState", "energy") => ("stat.energy", "Energy", "body", "#1f8a70", "EN"),
        ("StudentState", "stress") => ("stat.stress", "Stress", "pressure", "#a44168", "ST"),
        ("Academics", "math") => ("stat.math", "Math", "mind", "#346fc4", "MA"),
        ("Academics", "science") => ("stat.science", "Science", "mind", "#2f7fa7", "SC"),
        ("Academics", "literature") => ("stat.literature", "Literature", "story", "#9b6a22", "LT"),
        ("Academics", "history") => ("stat.history", "History", "story", "#7f5fa3", "HS"),
        ("Academics", "physicalEducation") => (
            "stat.physical_education",
            "Physical Education",
            "body",
            "#7c8f2d",
            "PE",
        ),
        ("Rumor", "heat") => ("stat.heat", "Heat", "rumor", "#b24b5d", "HT"),
        ("Rumor", "credibility") => ("stat.credibility", "Credibility", "truth", "#66712f", "CR"),
        ("Reputation", "school") => (
            "stat.school_reputation",
            "School Reputation",
            "standing",
            "#9b6a22",
            "SR",
        ),
        ("SocialProfile", "confidence") => {
            ("stat.confidence", "Confidence", "social", "#6f58a8", "CF")
        }
        ("SocialProfile", "popularity") => {
            ("stat.popularity", "Popularity", "social", "#2f7fa7", "PO")
        }
        ("SocialProfile", "kindness") => ("stat.kindness", "Kindness", "bond", "#1f8a70", "KI"),
        _ => return None,
    };
    Some(ActionSignalSpec {
        id,
        label,
        value,
        kind: action_component_signal_kind(component, field, value),
        tone,
        fallback_color: color,
        fallback_icon: icon,
    })
}

fn action_relationship_signal_spec(field: &str, value: i64) -> Option<ActionSignalSpec> {
    let (id, label, tone, color, icon) = match field {
        "trust" => ("relationship.trust", "Trust", "bond", "#1f8a70", "TR"),
        "familiarity" => (
            "relationship.familiarity",
            "Familiarity",
            "social",
            "#2f7fa7",
            "FA",
        ),
        "respect" => (
            "relationship.respect",
            "Respect",
            "standing",
            "#9b6a22",
            "RP",
        ),
        "gossip" => ("relationship.gossip", "Gossip", "rumor", "#8f4f8b", "GO"),
        _ => return None,
    };
    Some(ActionSignalSpec {
        id,
        label,
        value,
        kind: action_relationship_signal_kind(field, value),
        tone,
        fallback_color: color,
        fallback_icon: icon,
    })
}

fn action_component_signal_kind(component: &str, field: &str, value: i64) -> &'static str {
    match (component, field) {
        ("StudentState", "energy") if value < 0 => "cost",
        ("StudentState", "stress") if value > 0 => "risk",
        ("Rumor", "heat") if value > 0 => "risk",
        ("Reputation", _) | ("SocialProfile", _) if value < 0 => "risk",
        _ => action_signal_kind(value),
    }
}

fn action_relationship_signal_kind(field: &str, value: i64) -> &'static str {
    match field {
        "gossip" if value > 0 => "risk",
        "trust" | "respect" | "familiarity" if value < 0 => "risk",
        _ => action_signal_kind(value),
    }
}

fn action_signal_kind(value: i64) -> &'static str {
    if value < 0 { "relief" } else { "gain" }
}

fn action_signal_display_value(value: i64, kind: &str) -> String {
    if kind == "cost" {
        let moments = value.abs();
        return format!("{} moment{}", moments, if moments == 1 { "" } else { "s" });
    }
    if value > 0 {
        format!("+{value}")
    } else {
        value.to_string()
    }
}

fn friendly_api_message(message: &str) -> String {
    message
        .replace(
            "Target does not match action target query",
            "This choice does not fit that target.",
        )
        .replace("target query", "target")
        .replace("weekly action", "moment")
}

fn ui_label(value: &str) -> String {
    value
        .replace(['_', '-'], " ")
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn normalized_directory_filter(filter: &str, screen_kind: DirectoryScreenKind) -> String {
    let normalized = filter.trim().to_ascii_lowercase().replace('_', "-");
    let is_allowed = match screen_kind {
        DirectoryScreenKind::People => {
            matches!(
                normalized.as_str(),
                "spotlight" | "students" | "staff" | "groups" | "all"
            )
        }
        DirectoryScreenKind::Map => {
            matches!(
                normalized.as_str(),
                "spotlight" | "school" | "hangouts" | "all"
            )
        }
    };
    if is_allowed {
        normalized
    } else {
        "spotlight".to_owned()
    }
}

fn directory_search_matches(entry: &EntityDirectoryEntryView, query: &str) -> bool {
    query.is_empty() || directory_entry_words(entry).contains(query)
}

fn directory_entry_words(entry: &EntityDirectoryEntryView) -> String {
    let mut words = vec![
        entry.entity.def_name.to_ascii_lowercase(),
        entry.entity.display_name.to_ascii_lowercase(),
        entry.entity.kind.to_ascii_lowercase(),
    ];
    words.extend(entry.entity.tags.iter().map(|tag| tag.to_ascii_lowercase()));
    words.extend(entry.tags.iter().map(|tag| tag.to_ascii_lowercase()));
    if let Some(parent) = &entry.parent_location {
        words.push(parent.def_name.to_ascii_lowercase());
        words.push(parent.display_name.to_ascii_lowercase());
        words.push(parent.kind.to_ascii_lowercase());
        words.extend(parent.tags.iter().map(|tag| tag.to_ascii_lowercase()));
    }
    words.join(" ")
}

fn directory_query_rank(entry: &EntityDirectoryEntryView, query: &str) -> i64 {
    if query.is_empty() {
        return 0;
    }
    let display_name = entry.entity.display_name.to_ascii_lowercase();
    let def_name = entry.entity.def_name.to_ascii_lowercase();
    if display_name == query {
        -500
    } else if display_name.starts_with(query) {
        -360
    } else if display_name
        .split_whitespace()
        .any(|word| word.starts_with(query))
    {
        -240
    } else if def_name.contains(query) {
        -120
    } else {
        0
    }
}

fn words_contains_any(source: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| source.contains(needle))
}

fn is_generated_def_name(def_name: &str) -> bool {
    let normalized = def_name.to_ascii_lowercase();
    normalized.contains("generated")
        || normalized.contains("_gen_")
        || normalized.contains("_gen")
        || normalized.contains("populationgroup")
}

fn inspection_component<'a>(
    inspection: &'a EntityInspectionView,
    component_name: &str,
) -> Option<&'a Value> {
    inspection
        .components
        .iter()
        .find(|component| component.component_name == component_name)
        .map(|component| &component.data)
}

fn inspection_value<'a>(
    inspection: &'a EntityInspectionView,
    component_name: &str,
    field: &str,
) -> Option<&'a Value> {
    inspection_component(inspection, component_name)?.get(field)
}

fn inspection_i64(
    inspection: &EntityInspectionView,
    component_name: &str,
    field: &str,
) -> Option<i64> {
    inspection_value(inspection, component_name, field).and_then(Value::as_i64)
}

fn inspection_string(
    inspection: &EntityInspectionView,
    component_name: &str,
    field: &str,
) -> Option<String> {
    inspection_value(inspection, component_name, field)
        .and_then(Value::as_str)
        .map(str::to_owned)
}

fn inspection_string_list(
    inspection: &EntityInspectionView,
    component_name: &str,
    field: &str,
) -> Option<Vec<String>> {
    let value = inspection_value(inspection, component_name, field)?;
    if let Some(text) = value.as_str() {
        return Some(vec![text.to_owned()]);
    }
    value.as_array().map(|items| {
        items
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    })
}

fn tag_values(components: &IndexMap<String, Value>) -> Vec<&str> {
    components
        .get("Tags")
        .and_then(|tags| tags.get("values"))
        .and_then(Value::as_array)
        .map(|tags| tags.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

fn rumor_subject_id(entity: &RuntimeEntity) -> Option<&str> {
    entity
        .components
        .get("Rumor")
        .and_then(|rumor| rumor.get("subjectID"))
        .and_then(Value::as_str)
}

fn rumor_location_id(entity: &RuntimeEntity) -> Option<&str> {
    entity
        .components
        .get("Rumor")
        .and_then(|rumor| rumor.get("locationID"))
        .and_then(Value::as_str)
}

fn max_relationship_field_value(relationship: &Value, fields: &[String]) -> Option<i64> {
    fields
        .iter()
        .filter_map(|field| relationship.get(field).and_then(Value::as_i64))
        .map(i64::abs)
        .max()
}

fn push_simulation_detail_reason(
    reasons: &mut Vec<SimulationDetailReason>,
    code: impl Into<String>,
    message: impl Into<String>,
    score: i64,
) {
    if score == 0 {
        return;
    }
    reasons.push(SimulationDetailReason {
        code: code.into(),
        message: message.into(),
        score,
    });
}

fn render_aggregate_message(
    template: &str,
    game: &LoadedGame,
    record: &AggregateUpdateRecord,
) -> String {
    template
        .replace("{target.name}", game.entity_label(&record.target))
        .replace("{target.defName}", &record.target)
        .replace("{ruleID}", &record.rule_id)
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

        assert_eq!(loaded.configs.len(), 5);
        assert_eq!(loaded.components.len(), 19);
        assert_eq!(loaded.effect_definitions.len(), 5);
        assert_eq!(loaded.event_definitions.len(), 17);
        assert_eq!(loaded.requirement_definitions.len(), 6);
        assert_eq!(loaded.templates.len(), 19);
        assert_eq!(loaded.reaction_definitions.len(), 2);
        assert_eq!(loaded.knowledge_definitions.len(), 4);
        assert_eq!(loaded.rumor_propagation_rules.len(), 4);
        assert_eq!(loaded.aggregate_update_rules.len(), 5);
        assert_eq!(loaded.actions.len(), 19);
        assert_eq!(loaded.goal_definitions.len(), 4);

        assert!(loaded.configs.contains_key("core.weekly_action_economy"));
        assert!(loaded.configs.contains_key("core.travel_rules"));
        assert!(loaded.configs.contains_key("core.simulation_detail_rules"));
        assert!(loaded.configs.contains_key("core.calendar"));
        assert!(loaded.configs.contains_key("core.ui_tokens"));
        assert!(loaded.components.contains_key("Club"));
        assert!(loaded.components.contains_key("Connections"));
        assert!(loaded.components.contains_key("Description"));
        assert!(loaded.components.contains_key("ExamPressure"));
        assert!(loaded.components.contains_key("Knowledge"));
        assert!(loaded.components.contains_key("PopulationGroup"));
        assert!(loaded.components.contains_key("Rumor"));
        assert!(loaded.components.contains_key("SocialProfile"));
        assert!(loaded.components.contains_key("SimulationDetail"));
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
        assert!(loaded.effect_definitions.contains_key("emitAggregateEvent"));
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
                .event_definitions
                .contains_key("core.event.aggregate_background_shift")
        );
        assert!(
            loaded
                .event_definitions
                .contains_key("core.event.goal_deadline_missed")
        );
        assert!(
            loaded
                .event_definitions
                .contains_key("core.event.goal_consequence_applied")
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
        assert!(
            loaded
                .knowledge_definitions
                .contains_key("core.knowledge.club_rhythm")
        );
        assert!(
            loaded
                .aggregate_update_rules
                .contains_key("core.aggregate.population_group_weekly_mood")
        );
        assert!(loaded.actions.contains_key("core.social.hang_out"));
        assert!(loaded.actions.contains_key("core.rumor.look_for_rumors"));
        assert!(loaded.actions.contains_key("core.rumor.share_rumor"));
        assert!(
            loaded
                .goal_definitions
                .contains_key("core.goal.kenji_courtyard_argument")
        );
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
        assert_eq!(topics.len(), 4);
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
        assert_eq!(
            summary.aggregate_updates.len(),
            loaded.aggregate_update_rules.len()
        );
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
        assert!(
            summary
                .aggregate_updates
                .iter()
                .any(|rule| { rule.id == "core.aggregate.population_group_weekly_mood" })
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
        serde_json::to_value(loaded.api_today_view(TodayViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
        })?)?;
        serde_json::to_value(loaded.api_activity_board_view(ActivityBoardViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks: picks.clone(),
        })?)?;
        serde_json::to_value(loaded.api_entity_page_view(EntityPageViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            entity_def_name: "Actor_Aki".to_owned(),
        })?)?;
        serde_json::to_value(loaded.api_week_plan_view(WeekPlanViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks: picks.clone(),
        }))?;
        serde_json::to_value(loaded.api_story_feed_view(StoryFeedViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            cursor: None,
            limit: Some(5),
        })?)?;
        serde_json::to_value(loaded.api_plan_preview(PlanPreviewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks: picks.clone(),
        }))?;
        serde_json::to_value(loaded.api_npc_plans(NpcPlanRequest {
            actor_def_name: Some("Actor_Aki".to_owned()),
            active_only: false,
            actor_context: None,
            picks: Vec::new(),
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
        assert_eq!(
            summary.rumor_propagation.len(),
            loaded.rumor_propagation_rules.len()
        );
        assert_eq!(
            summary.aggregate_updates.len(),
            loaded.aggregate_update_rules.len()
        );
        assert_eq!(summary.effects.len(), loaded.effect_definitions.len());
        assert_eq!(summary.calendar.week_label, "Week 1");
        assert_eq!(summary.calendar.date_label, "Monday, Apr 6, 2026");
        assert_eq!(summary.calendar.date_range_label, "Apr 6 - 12");
        assert_eq!(summary.calendar.term_label, "Spring Term");
        assert!(
            summary
                .playable_actors
                .iter()
                .any(|actor| actor.def_name == "Actor_Player")
        );
        Ok(())
    }

    #[test]
    fn calendar_clock_derives_dates_from_week_counter() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.clock = SaveClock { tick: 2, week: 2 };
        let calendar = loaded.api_game_summary().calendar;

        assert_eq!(calendar.week_number, 3);
        assert_eq!(calendar.week_label, "Week 3");
        assert_eq!(calendar.date.label, "Mon, Apr 20");
        assert_eq!(calendar.date_label, "Monday, Apr 20, 2026");
        assert_eq!(calendar.date_range_label, "Apr 20 - 26");
        assert_eq!(calendar.range_end.label, "Sun, Apr 26");
        assert_eq!(calendar.days_per_turn, 7);

        Ok(())
    }

    #[test]
    fn player_read_models_expose_compact_game_facing_payloads() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let today = loaded.api_today_view(TodayViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
        })?;
        assert_eq!(today.actor.def_name, "Actor_Player");
        assert_eq!(today.calendar.week_label, "Week 1");
        assert!(!today.scene.body.is_empty());
        assert!(!today.resources.is_empty());
        assert!(!today.goals.is_empty());
        assert!(!serde_json::to_string(&today.goals)?.contains("Rumor_Kenji_Courtyard_Argument"));
        assert!(!today.choices.is_empty());
        assert!(
            today
                .choices
                .iter()
                .any(|choice| choice.presentation.tone.is_some())
        );
        assert!(today.choices.iter().all(|choice| {
            choice
                .signals
                .iter()
                .any(|signal| signal.id == "resource.time")
        }));
        assert!(
            today
                .goals
                .iter()
                .any(|goal| goal.presentation.tone.is_some())
        );
        assert!(today.goals.iter().all(|goal| goal.deadline.is_some()));
        assert!(today.goals.iter().all(|goal| goal.consequence.is_some()));
        assert!(
            today
                .goals
                .iter()
                .flat_map(|goal| goal.actions.iter())
                .any(|action| action.recommendation_reason.is_some())
        );

        let person = loaded.api_entity_page_view(EntityPageViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            entity_def_name: "Actor_Aki".to_owned(),
        })?;
        assert_eq!(person.page_kind, "person");
        assert_eq!(
            person.header.presentation.short_label.as_deref(),
            Some("AK")
        );
        assert!(
            person
                .goals
                .iter()
                .any(|goal| goal.id == "core.goal.aki_library_study_group")
        );
        assert!(person.goals.iter().any(|goal| {
            goal.deadline
                .as_ref()
                .is_some_and(|deadline| deadline.state == "open" || deadline.state == "dueSoon")
        }));
        assert!(person.person.is_some());
        assert!(!person.primary_actions.is_empty());
        assert!(
            person
                .primary_actions
                .iter()
                .any(|action| action.signals.iter().any(|signal| signal.kind == "gain"))
        );
        assert!(!person.action_groups.is_empty());
        assert!(person.stats.iter().any(|signal| signal.id == "stat.energy"));
        assert!(
            person
                .traits
                .iter()
                .any(|signal| !signal.token.color.is_empty())
        );
        assert!(
            person
                .relationship_signals
                .iter()
                .any(|signal| signal.id == "relationship.trust")
        );
        assert!(person.place.is_none());
        assert!(person.rumor.is_none());

        let place = loaded.api_entity_page_view(EntityPageViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            entity_def_name: "Zone_Library".to_owned(),
        })?;
        assert_eq!(place.page_kind, "place");
        assert!(place.place.is_some());

        for payload in [
            serde_json::to_string(&today)?,
            serde_json::to_string(&person)?,
            serde_json::to_string(&place)?,
        ] {
            assert!(!payload.contains("\"components\""));
            assert!(!payload.contains("\"records\""));
            assert!(!payload.contains("Relationship.sourceID"));
            assert!(!payload.contains("StudentState"));
        }

        Ok(())
    }

    #[test]
    fn player_directory_views_page_rank_and_search_known_sets() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let first = loaded.api_people_directory_view(PlayerDirectoryViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            query: None,
            filter: "spotlight".to_owned(),
            cursor: None,
            limit: Some(2),
        })?;
        assert_eq!(first.entries.len(), 2);
        assert!(first.total_count > first.entries.len());
        assert!(first.has_more);
        assert!(first.next_cursor.is_some());
        assert!(
            first
                .spotlight
                .iter()
                .any(|entry| entry.entity.def_name == "Actor_Player")
        );

        let second = loaded.api_people_directory_view(PlayerDirectoryViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            query: None,
            filter: "spotlight".to_owned(),
            cursor: first.next_cursor.clone(),
            limit: Some(2),
        })?;
        let first_names = first
            .entries
            .iter()
            .map(|entry| entry.entity.def_name.as_str())
            .collect::<Vec<_>>();
        assert!(
            second
                .entries
                .iter()
                .all(|entry| !first_names.contains(&entry.entity.def_name.as_str()))
        );

        let search = loaded.api_people_directory_view(PlayerDirectoryViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            query: Some("Kenji".to_owned()),
            filter: "students".to_owned(),
            cursor: None,
            limit: Some(1),
        })?;
        assert!(search.total_count >= 1);
        assert!(
            search
                .entries
                .iter()
                .any(|entry| entry.entity.def_name == "Actor_Kenji")
        );

        let map = loaded.api_map_directory_view(PlayerDirectoryViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            query: Some("Library".to_owned()),
            filter: "school".to_owned(),
            cursor: None,
            limit: Some(12),
        })?;
        assert!(
            map.entries
                .iter()
                .any(|entry| entry.entity.def_name == "Zone_Library")
        );

        Ok(())
    }

    #[test]
    fn generated_benchmark_directory_does_not_dump_the_whole_world() -> Result<()> {
        let generated = generate_world(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_benchmark_1k",
            "northbridge-directory-test",
        )?;
        let people = generated
            .game
            .api_people_directory_view(PlayerDirectoryViewRequest {
                actor_def_name: "Actor_Player".to_owned(),
                query: None,
                filter: "students".to_owned(),
                cursor: None,
                limit: Some(12),
            })?;

        assert_eq!(people.entries.len(), 12);
        assert!(people.total_count > people.entries.len());
        assert!(people.has_more);

        Ok(())
    }

    #[test]
    fn goal_definitions_validate_references() -> Result<()> {
        let valid = valid_test_root()?;
        valid.write(
            "Effects/modify_component_field.json",
            r#"{
                "effectType": "modifyComponentField",
                "displayName": "Modify Component Field",
                "executor": "engine"
            }"#,
        )?;
        valid.write(
            "Goals/valid.json",
            r#"{
                "goalID": "test.goal.rest",
                "displayName": "Rest Up",
                "kind": "self",
                "summary": "Take care of yourself.",
                "relatedEntities": ["Actor_Player"],
                "suggestedActions": ["core.self.rest"],
                "recommendedActions": [
                    {
                        "actionID": "core.self.rest",
                        "targetDefName": "Actor_Player",
                        "reason": "Rest before the deadline.",
                        "priority": 10
                    }
                ],
                "deadline": { "dueWeek": 1 },
                "deadlineConsequence": {
                    "summary": "You feel the week catch up with you.",
                    "timing": { "mode": "immediate" },
                    "primaryEntity": "Actor_Player",
                    "effects": [
                        {
                            "type": "modifyComponentField",
                            "entity": "target",
                            "component": "Description",
                            "field": "stress",
                            "delta": 1
                        }
                    ]
                }
            }"#,
        )?;
        let loaded = load_core(&valid.path)?;
        assert!(loaded.goal_definitions.contains_key("test.goal.rest"));
        assert!(
            !loaded
                .goal_definitions
                .get("test.goal.rest")
                .expect("goal should load")
                .suggested_actions
                .is_empty()
        );

        let bad_entity = valid_test_root()?;
        bad_entity.write(
            "Goals/bad_entity.json",
            r#"{
                "goalID": "test.goal.bad_entity",
                "displayName": "Bad Entity",
                "kind": "test",
                "summary": "This should fail.",
                "relatedEntities": ["Actor_Missing"],
                "suggestedActions": ["core.self.rest"]
            }"#,
        )?;
        let error = load_core(&bad_entity.path).expect_err("unknown entity should fail");
        assert!(error.to_string().contains("Actor_Missing"));

        let bad_action = valid_test_root()?;
        bad_action.write(
            "Goals/bad_action.json",
            r#"{
                "goalID": "test.goal.bad_action",
                "displayName": "Bad Action",
                "kind": "test",
                "summary": "This should fail.",
                "relatedEntities": ["Actor_Player"],
                "suggestedActions": ["core.missing.action"]
            }"#,
        )?;
        let error = load_core(&bad_action.path).expect_err("unknown action should fail");
        assert!(error.to_string().contains("core.missing.action"));

        let bad_recommendation = valid_test_root()?;
        bad_recommendation.write(
            "Goals/bad_recommendation.json",
            r#"{
                "goalID": "test.goal.bad_recommendation",
                "displayName": "Bad Recommendation",
                "kind": "test",
                "summary": "This should fail.",
                "relatedEntities": ["Actor_Player"],
                "recommendedActions": [
                    {
                        "actionID": "core.self.rest",
                        "targetDefName": "Actor_Missing",
                        "reason": "Bad target."
                    }
                ]
            }"#,
        )?;
        let error = load_core(&bad_recommendation.path)
            .expect_err("unknown recommended target should fail");
        assert!(error.to_string().contains("Actor_Missing"));

        let bad_reason = valid_test_root()?;
        bad_reason.write(
            "Goals/bad_reason.json",
            r#"{
                "goalID": "test.goal.bad_reason",
                "displayName": "Bad Reason",
                "kind": "test",
                "summary": "This should fail.",
                "relatedEntities": ["Actor_Player"],
                "recommendedActions": [
                    {
                        "actionID": "core.self.rest",
                        "targetDefName": "Actor_Player",
                        "reason": "   "
                    }
                ]
            }"#,
        )?;
        let error = load_core(&bad_reason.path).expect_err("empty reason should fail");
        assert!(error.to_string().contains("recommendedActions.reason"));

        let bad_consequence = valid_test_root()?;
        bad_consequence.write(
            "Effects/modify_component_field.json",
            r#"{
                "effectType": "modifyComponentField",
                "displayName": "Modify Component Field",
                "executor": "engine"
            }"#,
        )?;
        bad_consequence.write(
            "Goals/bad_consequence.json",
            r#"{
                "goalID": "test.goal.bad_consequence",
                "displayName": "Bad Consequence",
                "kind": "test",
                "summary": "This should fail.",
                "relatedEntities": ["Actor_Player"],
                "deadline": { "dueWeek": 1 },
                "deadlineConsequence": {
                    "summary": "Missing primary entity.",
                    "timing": { "mode": "immediate" },
                    "effects": [
                        {
                            "type": "modifyComponentField",
                            "entity": "target",
                            "component": "Description",
                            "field": "stress",
                            "delta": 1
                        }
                    ]
                }
            }"#,
        )?;
        let error =
            load_core(&bad_consequence.path).expect_err("target effect should require primary");
        assert!(error.to_string().contains("primaryEntity"));

        Ok(())
    }

    #[test]
    fn bundled_goals_define_deadlines_consequences_and_recommendations() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        for goal in loaded.goal_definitions.values() {
            assert!(goal.deadline.is_some(), "{} needs a deadline", goal.goal_id);
            assert!(
                goal.deadline_consequence.is_some(),
                "{} needs a consequence",
                goal.goal_id
            );
            assert!(
                !goal.recommended_actions.is_empty(),
                "{} needs recommended actions",
                goal.goal_id
            );
            assert!(
                goal.recommended_actions
                    .iter()
                    .all(|recommendation| !recommendation.reason.trim().is_empty()),
                "{} needs recommendation reasons",
                goal.goal_id
            );
        }

        let today = loaded.api_today_view(TodayViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
        })?;
        assert!(today.goals.iter().all(|goal| goal.deadline.is_some()));
        assert!(today.goals.iter().all(|goal| goal.consequence.is_some()));
        assert!(
            today
                .goals
                .iter()
                .flat_map(|goal| goal.actions.iter())
                .any(|action| action.recommendation_reason.is_some())
        );

        Ok(())
    }

    #[test]
    fn goal_deadline_statuses_cover_open_due_overdue_failed_and_complete() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        let aki_goal = loaded
            .goal_definitions
            .get("core.goal.aki_library_study_group")
            .expect("Aki goal should exist")
            .clone();

        loaded.clock.week = 0;
        assert_eq!(
            loaded.goal_status_for_actor(&aki_goal, "Actor_Player"),
            "open"
        );
        loaded.clock.week = 1;
        assert_eq!(
            loaded.goal_status_for_actor(&aki_goal, "Actor_Player"),
            "dueSoon"
        );
        loaded.clock.week = 2;
        assert_eq!(
            loaded.goal_status_for_actor(&aki_goal, "Actor_Player"),
            "dueNow"
        );
        loaded.clock.week = 3;
        assert_eq!(
            loaded.goal_status_for_actor(&aki_goal, "Actor_Player"),
            "overdue"
        );
        loaded.goal_states.push(GoalRuntimeState {
            goal_id: aki_goal.goal_id.clone(),
            actor_def_name: "Actor_Player".to_owned(),
            missed_at_week: Some(2),
            consequence_applied_at_week: Some(3),
        });
        assert_eq!(
            loaded.goal_status_for_actor(&aki_goal, "Actor_Player"),
            "failed"
        );
        loaded
            .modify_component_field("Actor_Player", "Knowledge", "akiLibraryStudyGroup", 1)
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;
        assert_eq!(
            loaded.goal_status_for_actor(&aki_goal, "Actor_Player"),
            "complete"
        );

        Ok(())
    }

    #[test]
    fn immediate_deadline_consequence_applies_once_at_week_end() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let before_trust =
            relationship_i64(&loaded, "Actor_Player", "Actor_Kenji", "trust").unwrap();

        let resolution = loaded.resolve_week("Actor_Player", &[])?;
        let resolved = resolution.resolved_game;
        let after_trust =
            relationship_i64(&resolved, "Actor_Player", "Actor_Kenji", "trust").unwrap();
        assert_eq!(after_trust, before_trust - 3);
        assert!(resolution.goal_deadlines.iter().any(|record| {
            record.goal_id == "core.goal.kenji_courtyard_argument"
                && record.status == "failed"
                && record
                    .events
                    .iter()
                    .any(|event| event.event_type == "core.event.goal_consequence_applied")
        }));
        assert_eq!(
            resolved
                .goal_runtime_state("core.goal.kenji_courtyard_argument", "Actor_Player")
                .and_then(|state| state.consequence_applied_at_week),
            Some(1)
        );

        let second_resolution = resolved.resolve_week("Actor_Player", &[])?;
        assert!(
            !second_resolution
                .goal_deadlines
                .iter()
                .any(|record| record.goal_id == "core.goal.kenji_courtyard_argument")
        );
        assert_eq!(
            relationship_i64(
                &second_resolution.resolved_game,
                "Actor_Player",
                "Actor_Kenji",
                "trust"
            ),
            Some(after_trust)
        );

        Ok(())
    }

    #[test]
    fn delayed_deadline_consequence_waits_until_configured_week() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded
            .modify_component_field("Actor_Player", "Knowledge", "kenjiCourtyardArgument", 1)
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;
        loaded
            .modify_component_field("Actor_Player", "Knowledge", "sportsTryoutPractice", 1)
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;

        let week_one = loaded.resolve_week("Actor_Player", &[])?;
        assert!(
            week_one
                .resolved_game
                .goal_runtime_state("core.goal.aki_library_study_group", "Actor_Player")
                .is_none()
        );

        let week_two = week_one.resolved_game.resolve_week("Actor_Player", &[])?;
        let after_week_two = week_two.resolved_game;
        let state = after_week_two
            .goal_runtime_state("core.goal.aki_library_study_group", "Actor_Player")
            .expect("Aki goal should be marked missed");
        assert_eq!(state.missed_at_week, Some(2));
        assert_eq!(state.consequence_applied_at_week, None);
        assert!(week_two.goal_deadlines.iter().any(|record| {
            record.goal_id == "core.goal.aki_library_study_group" && record.status == "overdue"
        }));

        let week_three = after_week_two.resolve_week("Actor_Player", &[])?;
        let state = week_three
            .resolved_game
            .goal_runtime_state("core.goal.aki_library_study_group", "Actor_Player")
            .expect("Aki goal should still have state");
        assert_eq!(state.consequence_applied_at_week, Some(3));
        assert!(week_three.goal_deadlines.iter().any(|record| {
            record.goal_id == "core.goal.aki_library_study_group"
                && record.status == "failed"
                && record
                    .events
                    .iter()
                    .any(|event| event.event_type == "core.event.goal_consequence_applied")
        }));
        let story = week_three
            .resolved_game
            .api_story_feed_view(StoryFeedViewRequest {
                actor_def_name: "Actor_Player".to_owned(),
                cursor: None,
                limit: Some(6),
            })?;
        assert!(story.items.iter().any(|item| {
            item.id == "goal-deadline:Actor_Player:core.goal.aki_library_study_group"
        }));

        Ok(())
    }

    #[test]
    fn completed_goal_does_not_apply_deadline_consequence() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded
            .modify_component_field("Actor_Player", "Knowledge", "kenjiCourtyardArgument", 1)
            .map_err(|error| anyhow::anyhow!(error.to_string()))?;

        let resolution = loaded.resolve_week("Actor_Player", &[])?;
        assert!(
            !resolution
                .goal_deadlines
                .iter()
                .any(|record| record.goal_id == "core.goal.kenji_courtyard_argument")
        );
        assert!(
            resolution
                .resolved_game
                .goal_runtime_state("core.goal.kenji_courtyard_argument", "Actor_Player")
                .is_none()
        );

        Ok(())
    }

    #[test]
    fn save_load_preserves_goal_state_and_defaults_old_saves() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.goal_states.push(GoalRuntimeState {
            goal_id: "core.goal.kenji_courtyard_argument".to_owned(),
            actor_def_name: "Actor_Player".to_owned(),
            missed_at_week: Some(1),
            consequence_applied_at_week: Some(1),
        });
        let reloaded =
            LoadedGame::from_save_data(load_bundled_seed_data()?, loaded.to_save_data())?;
        assert_eq!(reloaded.goal_states.len(), 1);
        assert_eq!(reloaded.goal_states[0].consequence_applied_at_week, Some(1));

        let mut old_save_value = serde_json::to_value(reloaded.to_save_data())?;
        old_save_value
            .as_object_mut()
            .expect("save should be an object")
            .remove("goalStates");
        let old_save: SaveData = serde_json::from_value(old_save_value)?;
        let old_reloaded = LoadedGame::from_save_data(load_bundled_seed_data()?, old_save)?;
        assert!(old_reloaded.goal_states.is_empty());

        Ok(())
    }

    #[test]
    fn player_entity_pages_keep_unknown_rumors_hidden_until_discovered() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let hidden = loaded
            .api_entity_page_view(EntityPageViewRequest {
                actor_def_name: "Actor_Player".to_owned(),
                entity_def_name: "Rumor_Kenji_Courtyard_Argument".to_owned(),
            })
            .expect_err("unknown rumor page should be hidden from the player");
        assert_eq!(hidden.code, "hidden_entity");

        let resolved = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )
            .expect("rumor discovery should resolve")
            .resolved_game;
        let rumor = resolved.api_entity_page_view(EntityPageViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            entity_def_name: "Rumor_Kenji_Courtyard_Argument".to_owned(),
        })?;
        assert_eq!(rumor.page_kind, "rumor");
        assert!(rumor.rumor.is_some());
        assert!(rumor.actions.iter().all(|action| {
            action.locked_reason.as_deref()
                != Some("This action is meant for a different kind of target.")
        }));
        assert!(rumor.actions.iter().any(|action| {
            action.action_id == "core.rumor.ignore_kenji_argument" && action.is_available
        }));
        assert!(
            rumor
                .goals
                .iter()
                .flat_map(|goal| goal.actions.iter())
                .any(|action| {
                    action.action_id == "core.rumor.look_for_rumors"
                        && action.target.def_name == "Zone_Courtyard"
                        && action.is_available
                })
        );
        assert!(
            rumor
                .goals
                .iter()
                .flat_map(|goal| goal.actions.iter())
                .any(|action| {
                    action.action_id == "core.rumor.confront_kenji_argument"
                        && action.target.def_name == "Actor_Kenji"
                        && action.is_available
                })
        );

        let aki_resolved = loaded
            .resolve_weekly_plan(
                "Actor_Player",
                &[pick(
                    "core.rumor.ask_about_aki_library_study_group",
                    "Zone_Library",
                )],
            )
            .expect("Aki rumor discovery should resolve")
            .resolved_game;
        let aki_rumor = aki_resolved.api_entity_page_view(EntityPageViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            entity_def_name: "Rumor_Aki_Library_StudyGroup".to_owned(),
        })?;
        assert!(aki_rumor.actions.iter().any(|action| {
            action.action_id == "core.rumor.ask_about_aki_library_study_group"
                && action.target.def_name == "Zone_Library"
                && action.is_available
        }));

        let story = resolved.api_story_feed_view(StoryFeedViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            cursor: None,
            limit: Some(3),
        })?;
        assert!(
            story
                .goals
                .iter()
                .any(|goal| goal.id == "core.goal.kenji_courtyard_argument")
        );
        assert!(
            story
                .items
                .iter()
                .any(|item| { item.id == "core.knowledge.kenji_courtyard_argument" })
        );

        Ok(())
    }

    #[test]
    fn activity_board_reflects_draft_picks_and_week_plan_budget() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let picks = vec![pick("core.social.hang_out", "Actor_Aki")];

        let board = loaded.api_activity_board_view(ActivityBoardViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks: picks.clone(),
        })?;
        assert_eq!(board.budget.used, 1);
        assert!(board.budget.remaining >= 0);
        assert!(!board.goals.is_empty());
        assert!(board.categories.iter().any(|category| {
            category.actions.iter().any(|action| {
                action.action_id == "core.social.hang_out"
                    && action.target.def_name == "Actor_Aki"
                    && action.planned_count == 1
            })
        }));

        let plan = loaded.api_week_plan_view(WeekPlanViewRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks,
        });
        assert_eq!(plan.slots.len(), 1);
        assert!(plan.slots[0].expected_consequence.is_some());
        assert!(plan.can_resolve);

        Ok(())
    }

    #[test]
    fn loads_bundled_rumor_propagation_rules() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        assert!(
            loaded
                .rumor_propagation_rules
                .contains_key("core.rumor_spread.same_location")
        );
        assert!(
            loaded
                .rumor_propagation_rules
                .contains_key("core.rumor_spread.weekly_heat_decay")
        );
        serde_json::to_value(loaded.api_game_summary())?;
        Ok(())
    }

    #[test]
    fn loads_bundled_aggregate_update_rules() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        assert!(
            loaded
                .aggregate_update_rules
                .contains_key("core.aggregate.low_detail_student_state_drift")
        );
        assert!(
            loaded
                .aggregate_update_rules
                .contains_key("core.aggregate.population_group_weekly_mood")
        );
        assert!(
            loaded
                .world
                .entity_for_def("PopulationGroup_CampusStudents")
                .is_some_and(|entity| entity.components.contains_key("PopulationGroup"))
        );
        serde_json::to_value(loaded.api_game_summary())?;
        Ok(())
    }

    #[test]
    fn rejects_invalid_aggregate_update_rules() -> Result<()> {
        let duplicate = valid_test_root()?;
        duplicate.write(
            "AggregateUpdates/a.json",
            r#"{
                "ruleID": "test.aggregate.duplicate",
                "displayName": "Duplicate A",
                "targetQuery": { "allComponents": ["Description"] }
            }"#,
        )?;
        duplicate.write(
            "AggregateUpdates/b.json",
            r#"{
                "ruleID": "test.aggregate.duplicate",
                "displayName": "Duplicate B",
                "targetQuery": { "allComponents": ["Description"] }
            }"#,
        )?;
        let error = load_core(&duplicate.path).expect_err("duplicate aggregate rule should fail");
        assert!(
            error
                .to_string()
                .contains("duplicate aggregate update rule")
        );

        let invalid_timing = valid_test_root()?;
        invalid_timing.write(
            "AggregateUpdates/invalid_timing.json",
            r#"{
                "ruleID": "test.aggregate.invalid_timing",
                "displayName": "Invalid Timing",
                "timing": "daily",
                "targetQuery": { "allComponents": ["Description"] }
            }"#,
        )?;
        let error = load_core(&invalid_timing.path).expect_err("invalid timing should fail");
        assert!(error.to_string().contains("uses invalid timing"));

        let unknown_event = valid_test_root()?;
        unknown_event.write(
            "AggregateUpdates/unknown_event.json",
            r#"{
                "ruleID": "test.aggregate.unknown_event",
                "displayName": "Unknown Event",
                "targetQuery": { "allComponents": ["Description"] },
                "event": { "eventType": "test.event.missing" }
            }"#,
        )?;
        let error = load_core(&unknown_event.path).expect_err("unknown event should fail");
        assert!(error.to_string().contains("references unknown event type"));

        let unregistered_effect = valid_test_root()?;
        unregistered_effect.write(
            "AggregateUpdates/unregistered_effect.json",
            r#"{
                "ruleID": "test.aggregate.unregistered_effect",
                "displayName": "Unregistered Effect",
                "targetQuery": { "allComponents": ["Description"] },
                "effects": [{ "type": "testMissingEffect" }]
            }"#,
        )?;
        let error =
            load_core(&unregistered_effect.path).expect_err("unregistered effect should fail");
        assert!(error.to_string().contains("uses unregistered effect type"));
        Ok(())
    }

    #[test]
    fn rejects_duplicate_rumor_propagation_rule_ids() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "RumorPropagation/a.json",
            r#"{
                "ruleID": "test.rumor_spread.duplicate",
                "displayName": "Duplicate A"
            }"#,
        )?;
        root.write(
            "RumorPropagation/b.json",
            r#"{
                "ruleID": "test.rumor_spread.duplicate",
                "displayName": "Duplicate B"
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("duplicate rumor rule should fail");
        assert!(
            error
                .to_string()
                .contains("duplicate rumor propagation rule")
        );
        Ok(())
    }

    #[test]
    fn rejects_rumor_propagation_rule_with_unknown_event_type() -> Result<()> {
        let root = valid_test_root()?;
        root.write(
            "RumorPropagation/unknown_event.json",
            r#"{
                "ruleID": "test.rumor_spread.unknown_event",
                "displayName": "Unknown Event",
                "trigger": {
                    "eventTypes": ["test.event.missing"]
                }
            }"#,
        )?;

        let error = load_core(&root.path).expect_err("unknown event should fail");
        assert!(error.to_string().contains("unknown event type"));
        Ok(())
    }

    #[test]
    fn resolve_week_passively_spreads_rumor_to_named_actor() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
        )?;

        assert!(
            resolution
                .rumor_spreads
                .iter()
                .any(|spread| spread.knowledge_id.as_deref()
                    == Some("core.knowledge.kenji_courtyard_argument")
                    && spread.recipient.as_deref().is_some_and(|recipient| {
                        recipient != "Actor_Player"
                            && resolution
                                .resolved_game
                                .actor_knows_topic(
                                    recipient,
                                    "core.knowledge.kenji_courtyard_argument",
                                )
                                .unwrap_or(false)
                    }))
        );
        assert!(
            resolution
                .rumor_spreads
                .iter()
                .any(|spread| spread.message.contains("heard about"))
        );
        Ok(())
    }

    #[test]
    fn passive_rumor_spread_preserves_known_only_filtering() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        assert!(
            loaded
                .api_entity_directory(EntityDirectoryRequest {
                    actor_context: Some("Actor_Aki".to_owned()),
                    known_only: true,
                    tags: vec!["rumor".to_owned()],
                    kinds: vec!["rumor".to_owned()],
                })?
                .entries
                .is_empty()
        );

        let resolved = loaded
            .resolve_week(
                "Actor_Player",
                &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
            )?
            .resolved_game;

        let panel = resolved.api_rumors(RumorPanelRequest {
            actor_def_name: "Actor_Aki".to_owned(),
        })?;
        assert!(
            panel
                .known_rumors
                .iter()
                .any(|rumor| rumor.rumor.def_name == "Rumor_Kenji_Courtyard_Argument")
        );
        Ok(())
    }

    #[test]
    fn aggregate_updates_run_in_resolve_week_only() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        let single_actor = loaded
            .resolve_weekly_plan("Actor_Player", &[pick("core.self.rest", "Actor_Player")])
            .map_err(|plan| anyhow::anyhow!("plan unexpectedly invalid: {plan:?}"))?;
        assert_eq!(
            int_field(
                &single_actor.resolved_game,
                "PopulationGroup_CampusStudents",
                "PopulationGroup",
                "mood"
            ),
            Some(50)
        );

        let week = loaded.resolve_week(
            "Actor_Player",
            &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
        )?;
        assert!(
            week.aggregate_updates
                .iter()
                .any(|record| record.target == "PopulationGroup_CampusStudents")
        );
        assert!(
            int_field(
                &week.resolved_game,
                "PopulationGroup_CampusStudents",
                "PopulationGroup",
                "mood"
            )
            .is_some_and(|mood| mood > 50)
        );
        assert!(loaded.aggregate_update_rules.len() > 0);
        assert_eq!(
            int_field(
                &loaded,
                "PopulationGroup_CampusStudents",
                "PopulationGroup",
                "mood"
            ),
            Some(50)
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
            active_only: false,
            actor_context: None,
            picks: Vec::new(),
            show_candidates: true,
        })?;
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].actor.def_name, "Actor_Aki");
        assert!(one[0].plan.is_valid);
        assert!(one[0].considered_candidate_count.is_some());

        let all = loaded.api_npc_plans(NpcPlanRequest {
            actor_def_name: None,
            active_only: false,
            actor_context: None,
            picks: Vec::new(),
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
                active_only: false,
                actor_context: None,
                picks: Vec::new(),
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
            },
        );
        loaded.actions.insert(
            "core.test.too_tired".to_owned(),
            ActionDefinition {
                action_id: "core.test.too_tired".to_owned(),
                display_name: "Too Tired".to_owned(),
                category: None,
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
            },
        );
        loaded.actions.insert(
            "core.test.best_friend".to_owned(),
            ActionDefinition {
                action_id: "core.test.best_friend".to_owned(),
                display_name: "Best Friend".to_owned(),
                category: None,
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
        assert!(!npc_plan.provider_diagnostics.is_empty());
        Ok(())
    }

    #[test]
    fn bundled_actions_define_npc_candidate_providers() -> Result<()> {
        let loaded = load_bundled_seed_data()?;

        assert!(loaded.actions.values().all(|action| {
            action
                .npc_candidate_provider
                .as_ref()
                .is_some_and(|provider| !provider.sources.is_empty())
        }));
        let hang_out = loaded
            .actions
            .get("core.social.hang_out")
            .expect("hang out action should exist");
        let provider = hang_out
            .npc_candidate_provider
            .as_ref()
            .expect("hang out should define providers");
        assert_eq!(provider.sources[0].source, "relationshipTargets");
        assert!(
            provider
                .sources
                .iter()
                .any(|source| source.source == "nearbyTravel")
        );
        Ok(())
    }

    #[test]
    fn rejects_invalid_npc_candidate_provider_data() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let mut actions = loaded.actions.clone();
        actions
            .get_mut("core.self.rest")
            .expect("rest action should exist")
            .npc_candidate_provider = Some(NpcCandidateProvider {
            sources: vec![NpcCandidateProviderSource {
                source: "notAProvider".to_owned(),
                ..NpcCandidateProviderSource::default()
            }],
        });
        let error = validate_action_candidate_providers(&actions, &loaded.entity_definitions)
            .expect_err("unknown provider source should fail");
        assert!(error.to_string().contains("unknown provider source"));

        actions
            .get_mut("core.self.rest")
            .expect("rest action should exist")
            .npc_candidate_provider = Some(NpcCandidateProvider {
            sources: vec![NpcCandidateProviderSource {
                source: "fixedDefNames".to_owned(),
                fixed_def_names: vec!["Actor_Missing".to_owned()],
                ..NpcCandidateProviderSource::default()
            }],
        });
        let error = validate_action_candidate_providers(&actions, &loaded.entity_definitions)
            .expect_err("unknown fixed target should fail");
        assert!(error.to_string().contains("unknown target"));

        actions
            .get_mut("core.self.rest")
            .expect("rest action should exist")
            .npc_candidate_provider = Some(NpcCandidateProvider {
            sources: vec![NpcCandidateProviderSource {
                source: "self".to_owned(),
                max_candidates: Some(0),
                ..NpcCandidateProviderSource::default()
            }],
        });
        let error = validate_action_candidate_providers(&actions, &loaded.entity_definitions)
            .expect_err("zero maxCandidates should fail");
        assert!(error.to_string().contains("maxCandidates"));
        Ok(())
    }

    #[test]
    fn npc_candidate_providers_cover_sources_order_dedupe_and_limits() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let travel_rules = loaded.travel_rules().expect("travel rules should load");
        let target_travel_nodes = loaded
            .world
            .entities
            .iter()
            .map(|entity| {
                (
                    entity.def_name.clone(),
                    loaded.travel_node_for_entity(&entity.def_name),
                )
            })
            .collect::<IndexMap<_, _>>();
        let action = ActionDefinition {
            action_id: "core.test.provider".to_owned(),
            display_name: "Provider".to_owned(),
            category: None,
            presentation: UiPresentation::default(),
            cost: serde_json::json!({ "weeklyActions": 1 }),
            valid_target_query: TargetQuery::default(),
            travel_policy: None,
            requirements: Vec::new(),
            effects: Vec::new(),
            knowledge_gate: None,
            ai_scoring: None,
            npc_candidate_provider: Some(NpcCandidateProvider {
                sources: vec![
                    NpcCandidateProviderSource {
                        source: "self".to_owned(),
                        ..NpcCandidateProviderSource::default()
                    },
                    NpcCandidateProviderSource {
                        source: "fixedDefNames".to_owned(),
                        fixed_def_names: vec!["Actor_Aki".to_owned(), "Subject_Math".to_owned()],
                        ..NpcCandidateProviderSource::default()
                    },
                    NpcCandidateProviderSource {
                        source: "byTags".to_owned(),
                        all_tags: vec!["subject".to_owned()],
                        max_candidates: Some(2),
                        ..NpcCandidateProviderSource::default()
                    },
                    NpcCandidateProviderSource {
                        source: "sameLocation".to_owned(),
                        all_tags: vec!["student".to_owned()],
                        max_candidates: Some(4),
                        ..NpcCandidateProviderSource::default()
                    },
                    NpcCandidateProviderSource {
                        source: "relationshipTargets".to_owned(),
                        all_tags: vec!["student".to_owned()],
                        max_candidates: Some(4),
                        ..NpcCandidateProviderSource::default()
                    },
                    NpcCandidateProviderSource {
                        source: "nearbyTravel".to_owned(),
                        all_tags: vec!["location".to_owned()],
                        max_weekly_travel_actions: Some(1),
                        max_candidates: Some(3),
                        ..NpcCandidateProviderSource::default()
                    },
                ],
            }),
        };
        let mut diagnostics = Vec::new();
        let current_travel_node = loaded.travel_node_for_entity("Actor_Aki");
        let candidates = loaded.npc_candidate_def_names_for_action(
            &action,
            "Actor_Aki",
            current_travel_node.as_deref(),
            &travel_rules,
            &target_travel_nodes,
            &mut diagnostics,
        );

        assert_eq!(candidates.first().map(String::as_str), Some("Actor_Aki"));
        assert_eq!(
            candidates
                .iter()
                .filter(|def_name| def_name.as_str() == "Actor_Aki")
                .count(),
            1
        );
        assert!(candidates.contains(&"Subject_Math".to_owned()));
        assert!(diagnostics.iter().any(
            |diagnostic| diagnostic.source == "sameLocation" && diagnostic.candidate_count > 0
        ));
        assert!(diagnostics.iter().any(
            |diagnostic| diagnostic.source == "nearbyTravel" && diagnostic.candidate_count <= 3
        ));
        Ok(())
    }

    #[test]
    fn missing_npc_candidate_provider_falls_back_compatibly() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let travel_rules = loaded.travel_rules().expect("travel rules should load");
        let target_travel_nodes = loaded
            .world
            .entities
            .iter()
            .map(|entity| {
                (
                    entity.def_name.clone(),
                    loaded.travel_node_for_entity(&entity.def_name),
                )
            })
            .collect::<IndexMap<_, _>>();
        let mut diagnostics = Vec::new();
        let mut rest = loaded
            .actions
            .get("core.self.rest")
            .expect("rest action should exist")
            .clone();
        rest.npc_candidate_provider = None;
        let self_candidates = loaded.npc_candidate_def_names_for_action(
            &rest,
            "Actor_Aki",
            loaded.travel_node_for_entity("Actor_Aki").as_deref(),
            &travel_rules,
            &target_travel_nodes,
            &mut diagnostics,
        );
        assert_eq!(self_candidates, vec!["Actor_Aki"]);

        let exact_action = ActionDefinition {
            action_id: "core.test.exact".to_owned(),
            display_name: "Exact".to_owned(),
            category: None,
            presentation: UiPresentation::default(),
            cost: serde_json::json!({ "weeklyActions": 1 }),
            valid_target_query: TargetQuery {
                target: Some("Subject_Math".to_owned()),
                ..TargetQuery::default()
            },
            travel_policy: None,
            requirements: Vec::new(),
            effects: Vec::new(),
            knowledge_gate: None,
            ai_scoring: None,
            npc_candidate_provider: None,
        };
        let exact_candidates = loaded.npc_candidate_def_names_for_action(
            &exact_action,
            "Actor_Aki",
            loaded.travel_node_for_entity("Actor_Aki").as_deref(),
            &travel_rules,
            &target_travel_nodes,
            &mut diagnostics,
        );
        assert_eq!(exact_candidates, vec!["Subject_Math"]);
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
    fn provider_candidates_are_still_filtered_by_action_availability() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded
            .actions
            .get_mut("core.academics.study")
            .expect("study action should exist")
            .npc_candidate_provider = Some(NpcCandidateProvider {
            sources: vec![NpcCandidateProviderSource {
                source: "byTags".to_owned(),
                all_tags: vec!["student".to_owned()],
                max_candidates: Some(20),
                ..NpcCandidateProviderSource::default()
            }],
        });
        loaded
            .actions
            .get_mut("core.academics.study")
            .expect("study action should exist")
            .ai_scoring = Some(serde_json::json!({ "baseScore": 500 }));

        let npc_plan = loaded.build_npc_weekly_plan("Actor_Aki")?;

        assert!(npc_plan.plan.is_valid);
        assert!(!npc_plan.picks.iter().any(|pick| {
            pick.action_id == "core.academics.study"
                && loaded
                    .world
                    .entity_for_def(&pick.target_def_name)
                    .is_some_and(|entity| tag_values(&entity.components).contains(&"student"))
        }));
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
            Some("Subject_Math")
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
    fn provider_diagnostics_serialize_cleanly() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let npc_plan = loaded.build_npc_weekly_plan("Actor_Aki")?;
        let json = serde_json::to_value(&npc_plan.provider_diagnostics)?;

        assert!(json.is_array());
        assert!(!npc_plan.provider_diagnostics.is_empty());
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
    fn loads_bundled_simulation_detail_rules() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let rules = loaded
            .simulation_detail_rules()
            .map_err(anyhow::Error::msg)?;
        assert_eq!(rules.small_world_full_planning_npc_limit, 100);
        assert_eq!(rules.active_npc_limit, 64);
        assert_eq!(rules.focus_npc_limit, 16);
        assert!(loaded.components.contains_key("SimulationDetail"));
        assert_eq!(
            simulation_detail_minimum_tier(
                loaded
                    .world
                    .entity_for_def("Actor_Aki")
                    .expect("Aki exists"),
            )
            .map_err(anyhow::Error::msg)?,
            Some(2)
        );
        Ok(())
    }

    #[test]
    fn rejects_invalid_simulation_detail_config_values() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        loaded.configs.insert(
            "core.simulation_detail_rules".to_owned(),
            simulation_detail_config(serde_json::json!({
                "activeNpcLimit": 0,
                "focusNpcLimit": 16
            }))?,
        );
        let error = loaded
            .simulation_detail_report("Actor_Player", &[])
            .expect_err("zero active cap should fail");
        assert!(error.to_string().contains("activeNpcLimit"));

        let mut loaded = load_bundled_seed_data()?;
        loaded.configs.insert(
            "core.simulation_detail_rules".to_owned(),
            simulation_detail_config(serde_json::json!({
                "activeNpcLimit": 64,
                "focusNpcLimit": 65
            }))?,
        );
        let error = loaded
            .simulation_detail_report("Actor_Player", &[])
            .expect_err("focus cap above active cap should fail");
        assert!(error.to_string().contains("focusNpcLimit"));

        let mut loaded = load_bundled_seed_data()?;
        loaded.configs.insert(
            "core.simulation_detail_rules".to_owned(),
            simulation_detail_config(serde_json::json!({
                "scores": { "sameLocation": -1 }
            }))?,
        );
        let error = loaded
            .simulation_detail_report("Actor_Player", &[])
            .expect_err("negative score should fail");
        assert!(error.to_string().contains("sameLocation"));
        Ok(())
    }

    #[test]
    fn rejects_invalid_simulation_detail_tiers() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        let aki_id = loaded.world.entity_id_for_def("Actor_Aki").unwrap();
        loaded.world.entity_mut(aki_id).unwrap().components.insert(
            "SimulationDetail".to_owned(),
            serde_json::json!({ "minimumTier": 4 }),
        );

        let error = loaded
            .simulation_detail_report("Actor_Player", &[])
            .expect_err("invalid tier should fail");
        assert!(error.to_string().contains("minimumTier"));
        Ok(())
    }

    #[test]
    fn simulation_detail_small_world_preserves_all_npc_plans() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let report = loaded.simulation_detail_report("Actor_Player", &[])?;
        assert_eq!(report.npc_count, 19);
        assert_eq!(report.planned_npc_count, 19);
        assert_eq!(
            loaded
                .active_npc_actor_def_names("Actor_Player", &[])?
                .len(),
            19
        );
        let schedule = loaded.build_weekly_schedule(
            "Actor_Player",
            &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
        )?;
        assert_eq!(schedule.npc_plans.len(), 19);
        assert_eq!(schedule.simulation_detail_report.planned_npc_count, 19);
        Ok(())
    }

    #[test]
    fn simulation_detail_large_world_caps_planned_npcs() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        append_test_students(&mut loaded, 150);

        let report = loaded.simulation_detail_report("Actor_Player", &[])?;
        assert_eq!(report.npc_count, 169);
        assert_eq!(report.planned_npc_count, 64);
        assert_eq!(
            loaded
                .active_npc_actor_def_names("Actor_Player", &[])?
                .len(),
            64
        );

        let schedule = loaded.build_weekly_schedule(
            "Actor_Player",
            &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
        )?;
        assert_eq!(schedule.npc_plans.len(), 64);
        assert_eq!(schedule.simulation_detail_report.planned_npc_count, 64);
        Ok(())
    }

    #[test]
    fn simulation_detail_forces_player_pick_targets_active() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        append_test_students(&mut loaded, 150);
        let target = "Actor_TestStudent_0149";

        let report = loaded
            .simulation_detail_report("Actor_Player", &[pick("core.social.hang_out", target)])?;
        let assignment = report
            .assignments
            .iter()
            .find(|assignment| assignment.actor.def_name == target)
            .expect("target assignment should exist");
        assert!(assignment.is_planned);
        assert_eq!(assignment.tier, 3);
        assert!(
            assignment
                .reasons
                .iter()
                .any(|reason| reason.code == "player_pick_target")
        );
        Ok(())
    }

    #[test]
    fn simulation_detail_scores_relationships_story_and_groups() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        append_test_students(&mut loaded, 150);
        append_test_relationship(
            &mut loaded,
            "Relationship_Test_Player_Focus",
            "Actor_Player",
            "Actor_TestStudent_0149",
            90,
        );

        let report = loaded.simulation_detail_report("Actor_Player", &[])?;
        let relationship_actor = report
            .assignments
            .iter()
            .find(|assignment| assignment.actor.def_name == "Actor_TestStudent_0149")
            .expect("relationship actor should be assigned");
        assert!(
            relationship_actor
                .reasons
                .iter()
                .any(|reason| reason.code == "player_relationship")
        );
        let aki = report
            .assignments
            .iter()
            .find(|assignment| assignment.actor.def_name == "Actor_Aki")
            .expect("Aki assignment should exist");
        assert!(
            aki.reasons
                .iter()
                .any(|reason| reason.code == "minimum_tier")
        );
        assert!(
            aki.reasons
                .iter()
                .any(|reason| reason.code == "story_relevance")
        );
        assert!(
            aki.reasons
                .iter()
                .any(|reason| reason.code == "group_overlap")
        );
        Ok(())
    }

    #[test]
    fn simulation_detail_assignment_order_is_deterministic() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        append_test_students(&mut loaded, 150);

        let first = loaded.simulation_detail_report("Actor_Player", &[])?;
        let second = loaded.simulation_detail_report("Actor_Player", &[])?;
        assert_eq!(
            first
                .assignments
                .iter()
                .map(|assignment| (
                    &assignment.actor.def_name,
                    assignment.tier,
                    assignment.score
                ))
                .collect::<Vec<_>>(),
            second
                .assignments
                .iter()
                .map(|assignment| (
                    &assignment.actor.def_name,
                    assignment.tier,
                    assignment.score
                ))
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn full_npc_weekly_plans_remain_available_for_debugging() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        append_test_students(&mut loaded, 105);
        assert!(loaded.npc_actor_def_names().len() > 100);

        let all = loaded.build_npc_weekly_plans()?;
        let active = loaded.build_active_npc_weekly_plans("Actor_Player", &[])?;
        assert_eq!(all.len(), loaded.npc_actor_def_names().len());
        assert_eq!(active.len(), 64);
        Ok(())
    }

    #[test]
    fn simulation_detail_report_serializes_and_appears_in_schedule_reports() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let schedule = loaded.build_weekly_schedule(
            "Actor_Player",
            &[pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
        )?;
        let schedule_json = serde_json::to_value(loaded.weekly_schedule_report(&schedule))?;
        assert!(schedule_json.get("simulationDetail").is_some());

        let week = loaded.api_resolve_week(ResolveWeekRequest {
            actor_def_name: "Actor_Player".to_owned(),
            picks: vec![pick("core.rumor.look_for_rumors", "Zone_Courtyard")],
        })?;
        let week_json = serde_json::to_value(&week)?;
        assert!(week_json.get("simulationDetail").is_some());
        assert!(week_json["schedule"].get("simulationDetail").is_some());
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
    fn observed_resolve_week_reports_progress_through_rounds() -> Result<()> {
        let loaded = load_bundled_seed_data()?;
        let mut progress = Vec::new();
        let resolution = loaded.resolve_week_observed(
            "Actor_Player",
            &[
                pick("core.academics.study", "Subject_Math"),
                pick("core.social.hang_out", "Actor_Aki"),
            ],
            &mut |entry| progress.push(entry),
        )?;

        assert!(resolution.errors.is_empty());
        assert!(
            progress
                .iter()
                .any(|entry| { entry.phase == ResolveWeekProgressPhase::ValidatingPlan })
        );
        assert!(
            progress
                .iter()
                .any(|entry| { entry.phase == ResolveWeekProgressPhase::PlanningNpcs })
        );
        assert!(progress.iter().any(|entry| {
            entry.phase == ResolveWeekProgressPhase::ResolvingRound
                && entry.current == Some(1)
                && entry.total == Some(resolution.schedule.round_count)
        }));
        assert!(
            progress
                .iter()
                .any(|entry| { entry.phase == ResolveWeekProgressPhase::Finalizing })
        );
        Ok(())
    }

    #[test]
    fn large_world_reactions_stay_with_active_simulation_observers() -> Result<()> {
        let mut loaded = load_bundled_seed_data()?;
        append_test_students(&mut loaded, 120);
        let resolution = loaded.resolve_week(
            "Actor_Player",
            &[pick("core.academics.study", "Subject_Math")],
        )?;
        let active_observers = resolution
            .schedule
            .actor_plans
            .iter()
            .map(|plan| plan.actor_def_name.as_str())
            .collect::<HashSet<_>>();

        assert!(
            resolution.schedule.simulation_detail_report.npc_count
                > resolution
                    .schedule
                    .simulation_detail_report
                    .planned_npc_count
        );
        assert!(
            resolution
                .reactions
                .iter()
                .filter(|reaction| reaction.reaction_id == "core.reaction.academic_respect")
                .all(|reaction| active_observers.contains(reaction.observer_def_name.as_str()))
        );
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
        let npc_actor_ids = loaded
            .npc_actor_def_names()
            .iter()
            .filter_map(|def_name| loaded.world.entity_id_for_def(def_name))
            .collect::<Vec<_>>();
        for npc_actor_id in npc_actor_ids {
            let Some(npc) = loaded.world.entity_mut(npc_actor_id) else {
                continue;
            };
            let mut tags = tag_values(&npc.components)
                .into_iter()
                .map(str::to_owned)
                .collect::<Vec<_>>();
            if !tags.iter().any(|tag| tag == "player") {
                tags.push("player".to_owned());
            }
            npc.components
                .insert("Tags".to_owned(), serde_json::json!({ "values": tags }));
        }
        loaded.world.rebuild_indexes();

        let academic_reaction = loaded
            .reaction_definitions
            .get_mut("core.reaction.academic_respect")
            .expect("seed reaction should exist");
        academic_reaction.observer_query.scope = "participants".to_owned();
        academic_reaction.observer_query.all_tags.clear();
        academic_reaction.observer_query.exclude_source = false;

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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
        let relationship_id = resolution
            .resolved_game
            .world
            .entity_id_for_def("Relationship_Actor_Player_Subject_Math")
            .expect("created relationship should be indexed by defName");
        assert_eq!(
            resolution
                .resolved_game
                .world
                .relationship_index
                .get(&relationship_pair_key("Actor_Player", "Subject_Math")),
            Some(&relationship_id)
        );
        assert!(
            resolution
                .resolved_game
                .world
                .relationships_from("Actor_Player")
                .contains(&relationship_id)
        );
        assert!(
            resolution
                .resolved_game
                .world
                .relationships_to("Subject_Math")
                .contains(&relationship_id)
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
                presentation: UiPresentation::default(),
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
                npc_candidate_provider: None,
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
        load_core(bundled_data_root())
    }

    fn bundled_data_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../game/Core")
    }

    #[test]
    fn loads_bundled_generation_catalog() -> Result<()> {
        let catalog = load_generation_catalog(bundled_data_root(), &[])?;

        assert_eq!(catalog.name_pools.len(), 3);
        assert!(
            catalog
                .profiles
                .contains_key("core.world_profile.northbridge_generated_small")
        );
        assert!(
            catalog
                .profiles
                .contains_key("core.world_profile.northbridge_benchmark_1k")
        );
        assert!(catalog.recipes.contains_key("core.gen.student"));
        assert!(catalog.recipes.contains_key("core.gen.relationship"));
        Ok(())
    }

    #[test]
    fn generation_catalog_view_lists_profiles_and_serializes() -> Result<()> {
        let catalog = load_generation_catalog(bundled_data_root(), &[])?;
        let view = catalog.catalog_view();

        assert_eq!(view.name_pool_count, 3);
        assert_eq!(view.profile_count, catalog.profiles.len());
        assert_eq!(view.recipe_count, catalog.recipes.len());
        let small_profile = view
            .profiles
            .iter()
            .find(|profile| profile.profile_id == "core.world_profile.northbridge_generated_small")
            .expect("bundled small profile should be listed");
        assert_eq!(small_profile.display_name, "Northbridge Generated Small");
        assert_eq!(small_profile.budgets.get("students"), Some(&60));
        assert_eq!(
            small_profile.presentation.short_label.as_deref(),
            Some("GS")
        );
        assert_eq!(
            small_profile.presentation.tagline.as_deref(),
            Some("A compact generated campus with enough cast density for first-week discovery.")
        );
        assert!(
            small_profile
                .required_anchors
                .iter()
                .any(|anchor| anchor == "Actor_Player")
        );

        serde_json::to_value(&view)?;
        Ok(())
    }

    #[test]
    fn start_profile_catalog_lists_story_and_generated_profiles() -> Result<()> {
        let view = load_start_profile_catalog(bundled_data_root(), &[])?;

        let story = view
            .profiles
            .iter()
            .find(|profile| profile.profile_id == "core.start.northbridge_story_seed")
            .expect("bundled story start should be listed");
        assert_eq!(story.kind, "story");
        assert_eq!(story.presentation.short_label.as_deref(), Some("ST"));
        assert_eq!(
            story.default_actor_def_name.as_deref(),
            Some("Actor_Player")
        );

        let benchmark = view
            .profiles
            .iter()
            .find(|profile| profile.profile_id == "core.world_profile.northbridge_benchmark_1k")
            .expect("bundled generated benchmark should be listed");
        assert_eq!(benchmark.kind, "generated");
        assert_eq!(
            benchmark.generation_profile_id.as_deref(),
            Some("core.world_profile.northbridge_benchmark_1k")
        );
        assert_eq!(benchmark.presentation.short_label.as_deref(), Some("1K"));
        assert!(benchmark.generation_profile.is_some());

        assert_eq!(
            view.profiles
                .iter()
                .filter(|profile| profile.profile_id == "core.start.northbridge_story_seed")
                .count(),
            1
        );
        serde_json::to_value(&view)?;
        Ok(())
    }

    #[test]
    fn generation_request_and_result_views_serialize() -> Result<()> {
        let generated = generate_world(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
        )?;
        let save_summary = generated
            .game
            .save_summary_view(Some("saves/generated_northbridge.json".to_owned()));
        let result = GeneratedWorldResultView {
            summary: generated.game.api_game_summary(),
            save_summary,
            report: generated.report,
        };
        let request = GenerateWorldRequest {
            profile_id: "core.world_profile.northbridge_generated_small".to_owned(),
            seed: "northbridge-001".to_owned(),
            save_path: Some("saves/generated_northbridge.json".to_owned()),
            data_root: None,
            generation_mod_roots: Vec::new(),
        };

        serde_json::to_value(request)?;
        serde_json::to_value(result)?;
        Ok(())
    }

    #[test]
    fn rejects_duplicate_or_invalid_generation_catalog_data() -> Result<()> {
        let duplicate_names = TestRoot::new()?;
        duplicate_names.write(
            "Generation/Names/a.json",
            r#"{
                "poolID": "test.names.first",
                "nameType": "first",
                "entries": [
                    { "id": "test.name.duplicate", "value": "A", "tags": ["test"], "weight": 1 }
                ]
            }"#,
        )?;
        duplicate_names.write(
            "Generation/Names/b.json",
            r#"{
                "poolID": "test.names.last",
                "nameType": "last",
                "entries": [
                    { "id": "test.name.duplicate", "value": "B", "tags": ["test"], "weight": 1 }
                ]
            }"#,
        )?;
        let error = load_generation_catalog(&duplicate_names.path, &[])
            .expect_err("duplicate name entry should fail");
        assert!(error.to_string().contains("duplicate name entry"));

        let invalid_weight = TestRoot::new()?;
        invalid_weight.write(
            "Generation/Names/first.json",
            r#"{
                "poolID": "test.names.first",
                "nameType": "first",
                "entries": [
                    { "id": "test.name.zero", "value": "Zero", "tags": ["test"], "weight": 0 }
                ]
            }"#,
        )?;
        let error = load_generation_catalog(&invalid_weight.path, &[])
            .expect_err("zero name weight should fail");
        assert!(error.to_string().contains("weight must be positive"));

        let duplicate_profile = TestRoot::new()?;
        duplicate_profile.write(
            "Generation/WorldProfiles/a.json",
            r#"{ "profileID": "test.profile", "displayName": "Test" }"#,
        )?;
        duplicate_profile.write(
            "Generation/WorldProfiles/b.json",
            r#"{ "profileID": "test.profile", "displayName": "Duplicate" }"#,
        )?;
        let error = load_generation_catalog(&duplicate_profile.path, &[])
            .expect_err("duplicate profile should fail");
        assert!(error.to_string().contains("duplicate world profile"));

        let duplicate_recipe = TestRoot::new()?;
        duplicate_recipe.write(
            "Generation/Recipes/a.json",
            r#"{ "recipeID": "test.recipe", "kind": "actor" }"#,
        )?;
        duplicate_recipe.write(
            "Generation/Recipes/b.json",
            r#"{ "recipeID": "test.recipe", "kind": "actor" }"#,
        )?;
        let error = load_generation_catalog(&duplicate_recipe.path, &[])
            .expect_err("duplicate recipe should fail");
        assert!(error.to_string().contains("duplicate generation recipe"));

        let invalid_count = TestRoot::new()?;
        invalid_count.write(
            "Generation/Recipes/bad_count.json",
            r#"{ "recipeID": "test.bad_count", "kind": "actor", "count": { "min": 3, "max": 1 } }"#,
        )?;
        let error = load_generation_catalog(&invalid_count.path, &[])
            .expect_err("invalid recipe count should fail");
        assert!(error.to_string().contains("count.min"));

        Ok(())
    }

    #[test]
    fn rejects_unknown_required_generation_anchor() -> Result<()> {
        let mod_root = TestRoot::new()?;
        mod_root.write(
            "Generation/WorldProfiles/bad_anchor.json",
            r#"{
                "profileID": "test.profile.bad_anchor",
                "displayName": "Bad Anchor",
                "requiredAnchors": ["Actor_Missing"]
            }"#,
        )?;
        let mod_roots = vec![mod_root.path.clone()];
        let error = generate_world(
            bundled_data_root(),
            &mod_roots,
            "test.profile.bad_anchor",
            "seed",
        )
        .expect_err("unknown required anchor should fail");
        assert!(error.to_string().contains("Actor_Missing"));
        Ok(())
    }

    #[test]
    fn generated_world_is_deterministic_and_seeded() -> Result<()> {
        let first = generate_world(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
        )?;
        let second = generate_world(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
        )?;
        let third = generate_world(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_generated_small",
            "northbridge-002",
        )?;

        assert_eq!(
            serde_json::to_value(first.game.to_save_data())?,
            serde_json::to_value(second.game.to_save_data())?
        );
        assert_ne!(
            description_field(
                first
                    .game
                    .world
                    .entity_for_def("Actor_GeneratedStudent_0001")
                    .expect("generated student should exist"),
                "name"
            ),
            description_field(
                third
                    .game
                    .world
                    .entity_for_def("Actor_GeneratedStudent_0001")
                    .expect("generated student should exist"),
                "name"
            )
        );
        Ok(())
    }

    #[test]
    fn observed_generate_world_reports_progress_through_recipes() -> Result<()> {
        let mut progress = Vec::new();
        let generated = generate_world_observed(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
            &mut |entry| progress.push(entry),
        )?;

        assert!(!generated.report.created_entities.is_empty());
        assert!(
            progress
                .iter()
                .any(|entry| { entry.phase == GenerateWorldProgressPhase::LoadingCatalog })
        );
        assert!(
            progress
                .iter()
                .any(|entry| { entry.phase == GenerateWorldProgressPhase::LoadingCore })
        );
        assert!(progress.iter().any(|entry| {
            entry.phase == GenerateWorldProgressPhase::GeneratingRecipes
                && entry.current == Some(1)
                && entry.total.is_some()
        }));
        assert!(
            progress
                .iter()
                .any(|entry| { entry.phase == GenerateWorldProgressPhase::Finalizing })
        );
        Ok(())
    }

    #[test]
    fn generated_world_reaches_profile_budgets_and_preserves_anchors() -> Result<()> {
        let base = load_bundled_seed_data()?;
        let generated = generate_world(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
        )?;
        let game = &generated.game;

        assert_eq!(
            serde_json::to_value(base.world.entity_for_def("Actor_Aki"))?,
            serde_json::to_value(game.world.entity_for_def("Actor_Aki"))?
        );
        assert_eq!(count_tagged_entities(game, "student"), 60);
        assert_eq!(count_tagged_entities(game, "staff"), 8);
        assert_eq!(count_generated_clubs(game), 6);
        assert_eq!(count_tagged_entities(game, "location"), 8);
        assert_eq!(count_tagged_entities(game, "rumor"), 6);
        assert_eq!(
            game.world.entities_with_component("PopulationGroup").len(),
            8
        );
        assert_eq!(
            game.world.entities_with_component("Relationship").len(),
            360
        );
        assert!(
            game.world
                .entity_for_def("Actor_GeneratedStudent_0001")
                .is_some()
        );
        assert_eq!(
            game.generation_report_view()
                .expect("generated game should keep a report")
                .profile_id,
            "core.world_profile.northbridge_generated_small"
        );
        validate_saved_entities(&game.world.entities)?;
        Ok(())
    }

    #[test]
    fn generated_world_saves_loads_and_inspects() -> Result<()> {
        let generated = generate_world(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
        )?;
        let root = TestRoot::new()?;
        let save_path = root.path.join("generated.json");
        save_game_to_path(&generated.game, &save_path)?;

        let loaded = load_game_from_path(bundled_data_root(), &save_path)?;
        assert!(
            loaded
                .world
                .entity_for_def("Actor_GeneratedStudent_0001")
                .is_some()
        );
        let inspected =
            loaded.inspect_entity("Actor_GeneratedStudent_0001", Some("Actor_Player"))?;
        assert_eq!(inspected.kind, "student");
        assert!(
            inspected
                .relationships
                .iter()
                .any(|relationship| relationship.relationship.def_name.contains("Relationship_"))
        );
        Ok(())
    }

    #[test]
    fn generated_world_npc_planning_uses_bounded_provider_candidates() -> Result<()> {
        let generated = generate_world(
            bundled_data_root(),
            &[],
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
        )?;
        let game = &generated.game;
        let npc_plan = game.build_npc_weekly_plan("Actor_GeneratedStudent_0001")?;
        let broad_scan_upper_bound =
            game.world.entities.len() * game.actions.len() * npc_plan.plan.budget as usize;

        assert!(npc_plan.plan.is_valid);
        assert!(npc_plan.considered_candidate_count > 0);
        assert!(
            npc_plan.considered_candidate_count < broad_scan_upper_bound / 4,
            "provider candidates should be substantially below all-entity scans"
        );
        assert!(!npc_plan.provider_diagnostics.is_empty());
        Ok(())
    }

    #[test]
    fn generation_mod_roots_extend_names_and_recipes() -> Result<()> {
        let mod_root = TestRoot::new()?;
        mod_root.write(
            "Generation/Names/extra_first.json",
            r#"{
                "poolID": "mod.names.first",
                "nameType": "first",
                "entries": [
                    { "id": "mod.name.first.liora", "value": "Liora", "tags": ["northbridge"], "weight": 1 }
                ]
            }"#,
        )?;
        let mod_roots = vec![mod_root.path.clone()];
        let catalog = load_generation_catalog(bundled_data_root(), &mod_roots)?;
        assert!(catalog.name_pools.contains_key("mod.names.first"));
        Ok(())
    }

    #[test]
    fn modded_museum_recipe_appears_only_when_conditions_pass() -> Result<()> {
        let museum_root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../game/Mods/Museum");
        let generated = generate_world(
            bundled_data_root(),
            &[museum_root],
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
        )?;
        assert!(
            generated
                .game
                .world
                .entity_for_def("Zone_Museum_Northbridge")
                .is_some()
        );

        let blocked_root = TestRoot::new()?;
        blocked_root.write(
            "Generation/Recipes/museum_blocked.json",
            r#"{
                "recipeID": "museum.blocked",
                "kind": "place",
                "tags": ["location", "museum"],
                "count": { "fixed": 1 },
                "conditions": {
                    "requiresEntity": ["City_Northbridge"],
                    "requiresAncestorTags": ["city"],
                    "requiresPopulationAtLeast": 999999
                },
                "placement": { "parentQuery": { "allTags": ["city"] } },
                "defNameTemplate": "Zone_Museum_Blocked",
                "components": {
                    "Description": { "name": "Blocked Museum", "pronouns": "it/it/its/its/itself" },
                    "Tags": { "values": ["location", "museum"] }
                }
            }"#,
        )?;
        let blocked_roots = vec![blocked_root.path.clone()];
        let blocked = generate_world(
            bundled_data_root(),
            &blocked_roots,
            "core.world_profile.northbridge_generated_small",
            "northbridge-001",
        )?;
        assert!(
            blocked
                .game
                .world
                .entity_for_def("Zone_Museum_Blocked")
                .is_none()
        );
        assert!(
            blocked
                .report
                .skipped_recipes
                .iter()
                .any(|recipe| recipe.recipe_id == "museum.blocked")
        );
        Ok(())
    }

    fn count_tagged_entities(loaded: &LoadedGame, tag: &str) -> usize {
        loaded.world.entities_with_tag(tag).len()
    }

    fn count_generated_clubs(loaded: &LoadedGame) -> usize {
        loaded
            .world
            .entities
            .iter()
            .filter(|entity| {
                tag_values(&entity.components).contains(&"club")
                    && !entity.components.contains_key("Relationship")
            })
            .count()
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

    fn relationship_i64(
        game: &LoadedGame,
        source_def_name: &str,
        target_def_name: &str,
        field: &str,
    ) -> Option<i64> {
        let entity_id = game.find_relationship_entity(source_def_name, target_def_name)?;
        game.world
            .entity(entity_id)
            .and_then(|entity| entity.components.get("Relationship"))
            .and_then(|relationship| relationship.get(field))
            .and_then(Value::as_i64)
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

    fn simulation_detail_config(value: Value) -> Result<ConfigDefinition> {
        Ok(ConfigDefinition {
            id: "core.simulation_detail_rules".to_owned(),
            display_name: Some("simulation detail rules".to_owned()),
            data: serde_json::from_value(value)?,
        })
    }

    fn append_test_students(loaded: &mut LoadedGame, count: usize) {
        let start_id = loaded
            .world
            .entities
            .iter()
            .map(|entity| entity.id.0)
            .max()
            .unwrap_or(0)
            + 1;
        for index in 0..count {
            let ordinal = index + 1;
            let def_name = format!("Actor_TestStudent_{ordinal:04}");
            let club_id = match index % 4 {
                0 => "study_group",
                1 => "literature_club",
                2 => "sports_club",
                _ => "student_council",
            };
            let mut components = IndexMap::new();
            components.insert(
                "Description".to_owned(),
                serde_json::json!({
                    "name": format!("Test Student {ordinal}"),
                    "pronouns": "they/them/their/theirs/themselves"
                }),
            );
            components.insert(
                "Location".to_owned(),
                serde_json::json!({ "parentID": "Zone_Homeroom1A" }),
            );
            components.insert(
                "StudentProfile".to_owned(),
                serde_json::json!({
                    "gradeYear": 1,
                    "homeroom": "1-A",
                    "clubID": club_id,
                    "traits": ["generated"]
                }),
            );
            components.insert(
                "StudentState".to_owned(),
                serde_json::json!({ "stress": 30, "energy": 60 }),
            );
            components.insert(
                "Academics".to_owned(),
                serde_json::json!({
                    "math": 45,
                    "science": 45,
                    "literature": 45,
                    "history": 45,
                    "physicalEducation": 45
                }),
            );
            components.insert(
                "SocialProfile".to_owned(),
                serde_json::json!({
                    "confidence": 40,
                    "popularity": 35,
                    "discipline": 50,
                    "kindness": 55
                }),
            );
            components.insert(
                "Knowledge".to_owned(),
                serde_json::json!({
                    "kenjiCourtyardArgument": 0,
                    "akiLibraryStudyGroup": 0,
                    "sportsTryoutPractice": 0
                }),
            );
            components.insert(
                "Tags".to_owned(),
                serde_json::json!({ "values": ["student", "classmate", "generated"] }),
            );
            loaded.world.entities.push(RuntimeEntity {
                id: EntityId(start_id + index as u64),
                def_name,
                components,
            });
        }
        loaded.world.rebuild_indexes();
    }

    fn append_test_relationship(
        loaded: &mut LoadedGame,
        relationship_def_name: &str,
        source_def_name: &str,
        target_def_name: &str,
        familiarity: i64,
    ) {
        let id = EntityId(
            loaded
                .world
                .entities
                .iter()
                .map(|entity| entity.id.0)
                .max()
                .unwrap_or(0)
                + 1,
        );
        let mut components = IndexMap::new();
        components.insert(
            "Relationship".to_owned(),
            serde_json::json!({
                "sourceID": source_def_name,
                "targetID": target_def_name,
                "trust": 20,
                "familiarity": familiarity,
                "respect": 20,
                "affection": 10,
                "rivalry": 0,
                "gossip": 0,
                "tags": ["test"]
            }),
        );
        components.insert(
            "Tags".to_owned(),
            serde_json::json!({ "values": ["relationship"] }),
        );
        loaded.world.entities.push(RuntimeEntity {
            id,
            def_name: relationship_def_name.to_owned(),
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
