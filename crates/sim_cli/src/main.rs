use std::path::PathBuf;

use anyhow::{Result, anyhow, bail};
use clap::{Parser, Subcommand};
use serde::Serialize;
use sim_core::{
    ActionMenuRequest, EntityDefinition, EntityInspectionView, EntityReferenceView,
    KnowledgeRequest, NpcPlanRequest, PlanPickInput, PlanPreviewRequest, ResolvePlanRequest,
    ResolveWeekRequest, SaveData, load_core, load_game_from_path, save_game_to_path,
};

#[derive(Debug, Parser)]
#[command(version, about = "Loads the life simulator core data set.")]
struct Cli {
    #[arg(long, global = true, default_value = "game/Core")]
    data: PathBuf,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    Load {
        #[arg(long)]
        json: bool,
    },
    Effects,
    Events,
    Reactions,
    Templates,
    Knowledge {
        #[arg(long)]
        actor: String,
        #[arg(long)]
        json: bool,
    },
    Actions {
        #[arg(long)]
        actor: String,
        #[arg(long)]
        target: String,
        #[arg(long)]
        available_only: bool,
        #[arg(long)]
        known_only: bool,
        #[arg(long)]
        json: bool,
    },
    Inspect {
        #[arg(long)]
        entity: String,
        #[arg(long)]
        actor: Option<String>,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        known_only: bool,
    },
    Plan {
        #[arg(long)]
        actor: String,
        #[arg(long = "pick")]
        picks: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    Resolve {
        #[arg(long)]
        actor: String,
        #[arg(long = "pick")]
        picks: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    ResolveWeek {
        #[arg(long)]
        actor: String,
        #[arg(long = "pick")]
        picks: Vec<String>,
        #[arg(long)]
        json: bool,
    },
    SaveResolve {
        #[arg(long)]
        actor: String,
        #[arg(long = "pick")]
        picks: Vec<String>,
        #[arg(long)]
        out: PathBuf,
    },
    LoadSave {
        #[arg(long)]
        save: PathBuf,
        #[arg(long)]
        inspect: Option<String>,
        #[arg(long)]
        actor: Option<String>,
        #[arg(long)]
        json: bool,
    },
    NpcPlan {
        #[arg(long)]
        actor: Option<String>,
        #[arg(long)]
        show_candidates: bool,
        #[arg(long)]
        json: bool,
    },
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    let loaded = load_core(&cli.data)?;

    match cli.command {
        Some(Command::Effects) => {
            print_effects(&loaded);
        }
        Some(Command::Events) => {
            print_events(&loaded);
        }
        Some(Command::Reactions) => {
            print_reactions(&loaded);
        }
        Some(Command::Templates) => {
            print_templates(&loaded);
        }
        Some(Command::Knowledge { actor, json }) => {
            if json {
                print_api_json(&loaded.api_knowledge(KnowledgeRequest {
                    actor_def_name: actor,
                })?)?;
            } else {
                print_knowledge(&loaded, &actor)?;
            }
        }
        Some(Command::Actions {
            actor,
            target,
            available_only,
            known_only,
            json,
        }) => {
            if json {
                print_api_json(&loaded.api_action_menu(ActionMenuRequest {
                    actor_def_name: actor,
                    target_def_name: target,
                    known_only,
                    available_only,
                })?)?;
            } else if known_only {
                print_action_menu_known_to(&loaded, &actor, &target, available_only)?;
            } else if available_only {
                print_available_actions(&loaded, &actor, &target)?;
            } else {
                print_action_menu(&loaded, &actor, &target)?;
            }
        }
        Some(Command::Inspect {
            entity,
            actor,
            json,
            known_only,
        }) => {
            print_inspection(&loaded, &entity, actor.as_deref(), json, known_only)?;
        }
        Some(Command::Plan { actor, picks, json }) => {
            let picks = parse_plan_picks(&picks)?;
            if json {
                let view = loaded.api_plan_preview(PlanPreviewRequest {
                    actor_def_name: actor,
                    picks,
                });
                let is_valid = view.is_valid;
                print_api_json(&view)?;
                if !is_valid {
                    bail!("weekly plan is invalid");
                }
            } else {
                print_weekly_plan(&loaded, &actor, &picks)?;
            }
        }
        Some(Command::Resolve { actor, picks, json }) => {
            let picks = parse_plan_picks(&picks)?;
            if json {
                let view = loaded.api_resolve_plan(ResolvePlanRequest {
                    actor_def_name: actor,
                    picks,
                })?;
                let has_errors = !view.errors.is_empty();
                print_api_json(&view)?;
                if has_errors {
                    bail!("weekly plan resolution failed");
                }
            } else {
                print_resolved_plan(&loaded, &actor, &picks)?;
            }
        }
        Some(Command::ResolveWeek { actor, picks, json }) => {
            let picks = parse_plan_picks(&picks)?;
            if json {
                let view = loaded.api_resolve_week(ResolveWeekRequest {
                    actor_def_name: actor,
                    picks,
                })?;
                let has_errors = !view.errors.is_empty();
                print_api_json(&view)?;
                if has_errors {
                    bail!("weekly resolution failed");
                }
            } else {
                print_resolved_week(&loaded, &actor, &picks)?;
            }
        }
        Some(Command::SaveResolve { actor, picks, out }) => {
            print_save_resolve(&loaded, &actor, &parse_plan_picks(&picks)?, &out)?;
        }
        Some(Command::LoadSave {
            save,
            inspect,
            actor,
            json,
        }) => {
            print_loaded_save(&cli.data, &save, inspect.as_deref(), actor.as_deref(), json)?;
        }
        Some(Command::NpcPlan {
            actor,
            show_candidates,
            json,
        }) => {
            if json {
                print_api_json(&loaded.api_npc_plans(NpcPlanRequest {
                    actor_def_name: actor,
                    show_candidates,
                })?)?;
            } else {
                print_npc_plans(&loaded, actor.as_deref(), show_candidates)?;
            }
        }
        Some(Command::Load { json }) => {
            if json {
                print_api_json(&loaded.api_game_summary())?;
            } else {
                print_load_summary(&loaded);
            }
        }
        None => {
            print_load_summary(&loaded);
        }
    }

    Ok(())
}

fn print_api_json(value: &impl Serialize) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn print_load_summary(loaded: &sim_core::LoadedGame) {
    let config_names = loaded
        .configs
        .values()
        .map(|config| config.display_label())
        .collect::<Vec<_>>()
        .join(", ");
    let component_names = loaded
        .components
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let entity_names = loaded
        .entity_definitions
        .values()
        .map(EntityDefinition::display_label)
        .collect::<Vec<_>>()
        .join(", ");
    let action_names = loaded
        .actions
        .values()
        .map(|action| action.display_name.as_str())
        .collect::<Vec<_>>()
        .join(", ");

    println!("Loaded configs: {config_names}");
    println!("Loaded components: {component_names}");
    println!(
        "Loaded entities: {} ({entity_names})",
        loaded.entity_definitions.len()
    );
    println!("Loaded actions: {} ({action_names})", loaded.actions.len());
}

fn print_effects(loaded: &sim_core::LoadedGame) {
    println!("Loaded effects: {}", loaded.effect_definitions.len());
    for effect in loaded.effect_definitions.values() {
        println!(
            "- {} [{}] {}",
            effect.effect_type, effect.executor, effect.display_name
        );
    }
}

fn print_events(loaded: &sim_core::LoadedGame) {
    println!("Loaded events: {}", loaded.event_definitions.len());
    for event in loaded.event_definitions.values() {
        let tags = if event.default_tags.is_empty() {
            "none".to_owned()
        } else {
            event.default_tags.join(", ")
        };
        println!("- {} [{}] {}", event.event_type, tags, event.display_name);
    }
}

fn print_reactions(loaded: &sim_core::LoadedGame) {
    println!("Loaded reactions: {}", loaded.reaction_definitions.len());
    for reaction in loaded.reaction_definitions.values() {
        let event_types = if reaction.trigger.event_types.is_empty() {
            "any event".to_owned()
        } else {
            reaction.trigger.event_types.join(", ")
        };
        println!(
            "- {} [{} -> {}] {}",
            reaction.reaction_id, event_types, reaction.timing, reaction.display_name
        );
    }
}

fn print_templates(loaded: &sim_core::LoadedGame) {
    println!("Loaded templates: {}", loaded.templates.len());
    for template in loaded.templates.values() {
        println!(
            "- {} ({} variant{}) {}",
            template.template_id,
            template.variants.len(),
            if template.variants.len() == 1 {
                ""
            } else {
                "s"
            },
            template.display_name
        );
    }
}

fn print_knowledge(loaded: &sim_core::LoadedGame, actor_def_name: &str) -> Result<()> {
    let actor_name = entity_label(loaded, actor_def_name);
    let topics = loaded.known_topics_for_actor(actor_def_name)?;

    println!("Knowledge for {actor_name}:");
    if topics.is_empty() {
        println!("- none");
    } else {
        for topic in topics {
            let status = if topic.is_known { "known" } else { "unknown" };
            let rumor = topic
                .related_rumor
                .as_ref()
                .map(entity_reference_label)
                .unwrap_or_else(|| "none".to_owned());
            println!(
                "- {} [{}]: {} (rumor: {rumor})",
                topic.display_name, status, topic.knowledge_id
            );
        }
    }

    Ok(())
}

fn print_action_menu(
    loaded: &sim_core::LoadedGame,
    actor_def_name: &str,
    target_def_name: &str,
) -> Result<()> {
    let actor_name = entity_label(loaded, actor_def_name);
    let target_name = entity_label(loaded, target_def_name);
    let menu = loaded.action_menu(actor_def_name, target_def_name)?;
    let available = menu
        .entries
        .iter()
        .filter(|entry| entry.is_available)
        .collect::<Vec<_>>();
    let locked = menu
        .entries
        .iter()
        .filter(|entry| !entry.is_available)
        .collect::<Vec<_>>();

    println!("Action menu for {actor_name} -> {target_name}:");
    println!("Available:");
    if available.is_empty() {
        println!("- none");
    } else {
        for entry in available {
            println!("- {}", entry.display_name);
        }
    }

    println!("Locked:");
    if locked.is_empty() {
        println!("- none");
    } else {
        for entry in locked {
            let reason = entry
                .locked_reasons
                .first()
                .map(|reason| reason.message.as_str())
                .unwrap_or("Unavailable.");
            println!("- {}: {reason}", entry.display_name);
        }
    }

    Ok(())
}

fn print_action_menu_known_to(
    loaded: &sim_core::LoadedGame,
    actor_def_name: &str,
    target_def_name: &str,
    available_only: bool,
) -> Result<()> {
    let actor_name = entity_label(loaded, actor_def_name);
    let target_name = entity_label(loaded, target_def_name);
    let menu = loaded.action_menu_known_to(actor_def_name, target_def_name)?;
    let available = menu
        .entries
        .iter()
        .filter(|entry| entry.is_available)
        .collect::<Vec<_>>();

    if available_only {
        println!("Known available actions for {actor_name} -> {target_name}:");
        if available.is_empty() {
            println!("- none");
        } else {
            for entry in available {
                println!("- {}", entry.display_name);
            }
        }
        return Ok(());
    }

    let locked = menu
        .entries
        .iter()
        .filter(|entry| !entry.is_available)
        .collect::<Vec<_>>();

    println!("Known action menu for {actor_name} -> {target_name}:");
    println!("Available:");
    if available.is_empty() {
        println!("- none");
    } else {
        for entry in available {
            println!("- {}", entry.display_name);
        }
    }

    println!("Locked:");
    if locked.is_empty() {
        println!("- none");
    } else {
        for entry in locked {
            let reason = entry
                .locked_reasons
                .first()
                .map(|reason| reason.message.as_str())
                .unwrap_or("Unavailable.");
            println!("- {}: {reason}", entry.display_name);
        }
    }

    Ok(())
}

fn print_available_actions(
    loaded: &sim_core::LoadedGame,
    actor_def_name: &str,
    target_def_name: &str,
) -> Result<()> {
    let actor_name = entity_label(loaded, actor_def_name);
    let target_name = entity_label(loaded, target_def_name);
    let actions = loaded.available_actions(actor_def_name, target_def_name)?;

    println!("Available actions for {actor_name} -> {target_name}:");
    if actions.is_empty() {
        println!("- none");
    } else {
        for action in actions {
            println!("- {}", action.display_name);
        }
    }

    Ok(())
}

fn print_inspection(
    loaded: &sim_core::LoadedGame,
    entity_def_name: &str,
    actor_context: Option<&str>,
    json: bool,
    known_only: bool,
) -> Result<()> {
    let view = if known_only {
        let actor_context =
            actor_context.ok_or_else(|| anyhow!("--known-only requires --actor"))?;
        loaded.inspect_entity_known_to(entity_def_name, actor_context)?
    } else {
        loaded.inspect_entity(entity_def_name, actor_context)?
    };

    if json {
        println!("{}", serde_json::to_string_pretty(&view)?);
    } else {
        print_entity_inspection(&view);
    }

    Ok(())
}

fn print_entity_inspection(view: &EntityInspectionView) {
    println!("Inspection: {}", view.display_name);
    println!();
    println!("Identity:");
    println!("- defName: {}", view.def_name);
    println!("- entityId: {}", view.entity_id.0);
    println!("- kind: {}", view.kind);

    println!();
    println!("Tags:");
    print_string_list(&view.tags);

    println!();
    println!("Location:");
    if let Some(parent) = &view.parent_location {
        println!("- parent: {}", entity_reference_label(parent));
    } else {
        println!("- parent: none");
    }

    println!();
    println!("Children:");
    if view.children.is_empty() {
        println!("- none");
    } else {
        for child in &view.children {
            println!("- {}", entity_reference_label(child));
        }
    }

    println!();
    println!("Relationships:");
    if view.relationships.is_empty() {
        println!("- none");
    } else {
        for relationship in &view.relationships {
            let other = if relationship.direction == "outgoing" {
                &relationship.target
            } else {
                &relationship.source
            };
            println!(
                "- {} {} via {}",
                relationship.direction,
                entity_reference_label(other),
                relationship.relationship.def_name
            );
            for (field, value) in &relationship.fields {
                println!("  - {field}: {}", format_json_value(value));
            }
        }
    }

    println!();
    println!("Components:");
    if view.components.is_empty() {
        println!("- none");
    } else {
        for component in &view.components {
            println!(
                "- {}: {}",
                component.component_name,
                format_json_value(&component.data)
            );
        }
    }

    if let Some(menu) = &view.action_menu {
        let available = menu
            .entries
            .iter()
            .filter(|entry| entry.is_available)
            .collect::<Vec<_>>();
        let locked = menu
            .entries
            .iter()
            .filter(|entry| !entry.is_available)
            .collect::<Vec<_>>();

        println!();
        println!(
            "Actions for {} -> {}:",
            menu.actor.display_name, menu.target.display_name
        );
        println!("Available:");
        if available.is_empty() {
            println!("- none");
        } else {
            for entry in available {
                println!("- {}", entry.display_name);
            }
        }
        println!("Locked:");
        if locked.is_empty() {
            println!("- none");
        } else {
            for entry in locked {
                let reason = entry
                    .locked_reasons
                    .first()
                    .map(|reason| reason.message.as_str())
                    .unwrap_or("Unavailable.");
                println!("- {}: {reason}", entry.display_name);
            }
        }
    }
}

fn print_string_list(values: &[String]) {
    if values.is_empty() {
        println!("- none");
    } else {
        for value in values {
            println!("- {value}");
        }
    }
}

fn entity_reference_label(reference: &EntityReferenceView) -> String {
    format!("{} ({})", reference.display_name, reference.def_name)
}

fn format_json_value(value: &serde_json::Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "<unprintable>".to_owned())
}

fn entity_label<'a>(loaded: &'a sim_core::LoadedGame, def_name: &'a str) -> &'a str {
    loaded
        .entity_definitions
        .get(def_name)
        .map(EntityDefinition::display_label)
        .unwrap_or(def_name)
}

fn parse_plan_picks(picks: &[String]) -> Result<Vec<PlanPickInput>> {
    picks
        .iter()
        .map(|pick| {
            let (action_id, target_def_name) = pick
                .split_once(':')
                .ok_or_else(|| anyhow!("invalid pick `{pick}`; expected actionID:targetDefName"))?;

            if action_id.is_empty() || target_def_name.is_empty() {
                bail!("invalid pick `{pick}`; expected actionID:targetDefName");
            }

            Ok(PlanPickInput {
                action_id: action_id.to_owned(),
                target_def_name: target_def_name.to_owned(),
            })
        })
        .collect()
}

fn print_weekly_plan(
    loaded: &sim_core::LoadedGame,
    actor_def_name: &str,
    picks: &[PlanPickInput],
) -> Result<()> {
    let actor_name = entity_label(loaded, actor_def_name);
    let plan = loaded.build_weekly_plan(actor_def_name, picks);

    print_weekly_plan_summary(loaded, actor_name, &plan);

    if plan.is_valid {
        Ok(())
    } else {
        bail!("weekly plan is invalid");
    }
}

fn print_weekly_plan_summary(
    loaded: &sim_core::LoadedGame,
    actor_name: &str,
    plan: &sim_core::WeeklyPlan,
) {
    println!("Weekly plan for {actor_name}");
    println!("Budget: {} actions", plan.budget);
    println!("Used: {} actions", plan.used);
    println!("Remaining: {} actions", plan.remaining);
    println!();

    if plan.entries.is_empty() {
        println!("Entries:");
        println!("- none");
    } else {
        println!("Entries:");
        for entry in &plan.entries {
            if entry.travel_weekly_cost > 0 {
                let path = entry
                    .travel
                    .as_ref()
                    .map(|travel| {
                        travel
                            .path
                            .iter()
                            .map(|def_name| entity_label(loaded, def_name).to_owned())
                            .collect::<Vec<_>>()
                            .join(" -> ")
                    })
                    .unwrap_or_else(|| "unknown path".to_owned());
                println!(
                    "{}. {} -> {} ({} action + {} travel = {} actions; path: {})",
                    entry.slot,
                    entry.display_name,
                    entry.target_name,
                    entry.action_weekly_cost,
                    entry.travel_weekly_cost,
                    entry.total_weekly_cost,
                    path
                );
            } else {
                println!(
                    "{}. {} -> {} ({} action{})",
                    entry.slot,
                    entry.display_name,
                    entry.target_name,
                    entry.action_weekly_cost,
                    if entry.action_weekly_cost == 1 {
                        ""
                    } else {
                        "s"
                    }
                );
            }
        }
    }

    println!();
    if plan.is_valid {
        println!("Plan is valid.");
    } else {
        println!("Plan is invalid.");
        for error in &plan.errors {
            println!("- {error}");
        }
    }
}

fn print_resolved_plan(
    loaded: &sim_core::LoadedGame,
    actor_def_name: &str,
    picks: &[PlanPickInput],
) -> Result<()> {
    let actor_name = entity_label(loaded, actor_def_name);

    match loaded.resolve_weekly_plan(actor_def_name, picks) {
        Ok(resolution) => {
            print_weekly_plan_summary(loaded, actor_name, &resolution.plan);
            println!();
            println!("Commands:");
            if resolution.commands.is_empty() {
                println!("- none");
            } else {
                for command in &resolution.commands {
                    println!("- {}", serde_json::to_string(command)?);
                }
            }

            println!();
            println!("Events:");
            if resolution.events.is_empty() {
                println!("- none");
            } else {
                for event in &resolution.events {
                    println!(
                        "{}. {}: {} -> {} at {} [{}]",
                        event.sequence,
                        event.event_type,
                        event.source,
                        event.target,
                        event.location,
                        event.tags.join(", ")
                    );
                }
            }

            println!();
            println!("Changes:");
            if resolution.changes.is_empty() {
                println!("- none");
            } else {
                for change in &resolution.changes {
                    println!(
                        "- {}.{}.{}: {} -> {}",
                        change.entity_def_name,
                        change.component,
                        change.field,
                        change.before,
                        change.after
                    );
                }
            }

            println!();
            println!("Weekly text:");
            if resolution.rendered_text.is_empty() {
                println!("- none");
            } else {
                for rendered in &resolution.rendered_text {
                    println!("{}. {}", rendered.slot, rendered.text);
                }
            }

            if !resolution.errors.is_empty() {
                println!();
                println!("Resolution errors:");
                for error in &resolution.errors {
                    println!("- {error}");
                }
                bail!("weekly plan resolution failed");
            }

            println!();
            println!("Resolved world state:");
            println!(
                "{}",
                serde_json::to_string_pretty(&resolution.resolved_game.world)?
            );
            Ok(())
        }
        Err(plan) => {
            print_weekly_plan_summary(loaded, actor_name, &plan);
            bail!("weekly plan is invalid");
        }
    }
}

fn print_resolved_week(
    loaded: &sim_core::LoadedGame,
    actor_def_name: &str,
    picks: &[PlanPickInput],
) -> Result<()> {
    let actor_name = entity_label(loaded, actor_def_name);

    match loaded.resolve_week(actor_def_name, picks) {
        Ok(resolution) => {
            println!("Weekly schedule:");
            for (index, actor_plan) in resolution.schedule.actor_plans.iter().enumerate() {
                if index > 0 {
                    println!();
                }
                let label = format!(
                    "{} [{}]",
                    actor_plan.actor_name,
                    scheduled_source_label(actor_plan.source)
                );
                print_weekly_plan_summary(loaded, &label, &actor_plan.plan);

                if !actor_plan.selected_candidate_scores.is_empty() {
                    println!();
                    println!("Selected scores:");
                    for selection in &actor_plan.selected_candidate_scores {
                        println!(
                            "{}. {} -> {}: score {}, total cost {}",
                            selection.slot,
                            selection.display_name,
                            selection.target_name,
                            selection.score,
                            selection.total_weekly_cost
                        );
                    }
                }
            }

            println!();
            println!("Rounds:");
            if resolution.rounds.is_empty() {
                println!("- none");
            } else {
                for round in &resolution.rounds {
                    println!();
                    println!("Round {}:", round.round);
                    if round.actor_results.is_empty() {
                        println!("- no actions");
                    } else {
                        for actor_result in &round.actor_results {
                            print!(
                                "- {} [{}]: {} -> {}",
                                actor_result.actor_name,
                                scheduled_source_label(actor_result.source),
                                actor_result.entry.display_name,
                                actor_result.entry.target_name
                            );
                            if actor_result.entry.travel_weekly_cost > 0 {
                                let path = actor_result
                                    .entry
                                    .travel
                                    .as_ref()
                                    .map(|travel| {
                                        travel
                                            .path
                                            .iter()
                                            .map(|def_name| {
                                                entity_label(loaded, def_name).to_owned()
                                            })
                                            .collect::<Vec<_>>()
                                            .join(" -> ")
                                    })
                                    .unwrap_or_else(|| "unknown path".to_owned());
                                println!(
                                    " ({} action + {} travel = {} actions; path: {})",
                                    actor_result.entry.action_weekly_cost,
                                    actor_result.entry.travel_weekly_cost,
                                    actor_result.entry.total_weekly_cost,
                                    path
                                );
                            } else {
                                println!(
                                    " ({} action{})",
                                    actor_result.entry.action_weekly_cost,
                                    if actor_result.entry.action_weekly_cost == 1 {
                                        ""
                                    } else {
                                        "s"
                                    }
                                );
                            }
                        }
                    }

                    println!("Commands:");
                    if round.commands.is_empty() {
                        println!("- none");
                    } else {
                        for command in &round.commands {
                            println!("- {}", serde_json::to_string(command)?);
                        }
                    }

                    println!("Events:");
                    if round.events.is_empty() {
                        println!("- none");
                    } else {
                        for event in &round.events {
                            println!(
                                "{}. {}: {} -> {} at {} [{}]",
                                event.sequence,
                                event.event_type,
                                event.source,
                                event.target,
                                event.location,
                                event.tags.join(", ")
                            );
                        }
                    }

                    println!("Reactions:");
                    if round.reactions.is_empty() {
                        println!("- none");
                    } else {
                        for reaction in &round.reactions {
                            println!(
                                "{}. {} on event {} by {}: {} command{}, {} change{}",
                                reaction.sequence,
                                reaction.reaction_id,
                                reaction.event_sequence,
                                reaction.observer_def_name,
                                reaction.commands.len(),
                                if reaction.commands.len() == 1 {
                                    ""
                                } else {
                                    "s"
                                },
                                reaction.changes.len(),
                                if reaction.changes.len() == 1 { "" } else { "s" }
                            );
                            for error in &reaction.errors {
                                println!("  - {error}");
                            }
                        }
                    }

                    println!("Changes:");
                    if round.changes.is_empty() {
                        println!("- none");
                    } else {
                        for change in &round.changes {
                            println!(
                                "- {}.{}.{}: {} -> {}",
                                change.entity_def_name,
                                change.component,
                                change.field,
                                change.before,
                                change.after
                            );
                        }
                    }

                    println!("Weekly text:");
                    if round.rendered_text.is_empty() {
                        println!("- none");
                    } else {
                        for rendered in &round.rendered_text {
                            println!("{}. {}", rendered.slot, rendered.text);
                        }
                    }

                    if !round.errors.is_empty() {
                        println!("Resolution errors:");
                        for error in &round.errors {
                            println!("- {error}");
                        }
                    }
                }
            }

            if !resolution.errors.is_empty() {
                println!();
                println!("Resolution errors:");
                for error in &resolution.errors {
                    println!("- {error}");
                }
                bail!("weekly resolution failed");
            }

            println!();
            println!("Resolved world state:");
            println!(
                "{}",
                serde_json::to_string_pretty(&resolution.resolved_game.world)?
            );
            Ok(())
        }
        Err(sim_core::WeekResolutionFailure::Schedule(
            sim_core::WeeklyScheduleError::InvalidPlayerPlan { plan },
        )) => {
            print_weekly_plan_summary(loaded, actor_name, &plan);
            bail!("weekly plan is invalid");
        }
        Err(error) => {
            bail!("{error}");
        }
    }
}

fn print_save_resolve(
    loaded: &sim_core::LoadedGame,
    actor_def_name: &str,
    picks: &[PlanPickInput],
    out: &PathBuf,
) -> Result<()> {
    match loaded.resolve_week(actor_def_name, picks) {
        Ok(resolution) => {
            if !resolution.errors.is_empty() {
                for error in &resolution.errors {
                    println!("- {error}");
                }
                bail!("weekly resolution failed");
            }

            save_game_to_path(&resolution.resolved_game, out)?;
            let save = resolution.resolved_game.to_save_data();
            print_save_summary("Saved resolved week", Some(out), &save);
            Ok(())
        }
        Err(sim_core::WeekResolutionFailure::Schedule(
            sim_core::WeeklyScheduleError::InvalidPlayerPlan { plan },
        )) => {
            let actor_name = entity_label(loaded, actor_def_name);
            print_weekly_plan_summary(loaded, actor_name, &plan);
            bail!("weekly plan is invalid");
        }
        Err(error) => {
            bail!("{error}");
        }
    }
}

fn print_loaded_save(
    data_root: &PathBuf,
    save_path: &PathBuf,
    inspect: Option<&str>,
    actor: Option<&str>,
    json: bool,
) -> Result<()> {
    let loaded = load_game_from_path(data_root, save_path)?;

    if let Some(entity_def_name) = inspect {
        print_inspection(&loaded, entity_def_name, actor, json, false)?;
        return Ok(());
    }

    let save = loaded.to_save_data();
    if json {
        println!("{}", serde_json::to_string_pretty(&save)?);
    } else {
        print_save_summary("Loaded save", Some(save_path), &save);
    }

    Ok(())
}

fn print_save_summary(label: &str, path: Option<&PathBuf>, save: &SaveData) {
    println!("{label}:");
    if let Some(path) = path {
        println!("- path: {}", path.display());
    }
    println!("- saveVersion: {}", save.save_version);
    println!("- engineVersion: {}", save.engine_version);
    println!("- tick: {}", save.clock.tick);
    println!("- week: {}", save.clock.week);
    println!("- entities: {}", save.entities.len());
    let mods = if save.active_mods.is_empty() {
        "none".to_owned()
    } else {
        save.active_mods
            .iter()
            .map(|entry| format!("{}@{}", entry.mod_id, entry.version))
            .collect::<Vec<_>>()
            .join(", ")
    };
    println!("- activeMods: {mods}");
}

fn scheduled_source_label(source: sim_core::ScheduledPlanSource) -> &'static str {
    match source {
        sim_core::ScheduledPlanSource::Player => "player",
        sim_core::ScheduledPlanSource::Npc => "npc",
    }
}

fn print_npc_plans(
    loaded: &sim_core::LoadedGame,
    actor_def_name: Option<&str>,
    show_candidates: bool,
) -> Result<()> {
    let plans = if let Some(actor_def_name) = actor_def_name {
        vec![loaded.build_npc_weekly_plan(actor_def_name)?]
    } else {
        loaded.build_npc_weekly_plans()?
    };

    if plans.is_empty() {
        println!("NPC weekly plans: none");
        return Ok(());
    }

    for (index, npc_plan) in plans.iter().enumerate() {
        if index > 0 {
            println!();
        }
        print_weekly_plan_summary(loaded, &npc_plan.actor_name, &npc_plan.plan);
        println!();
        println!("Selected scores:");
        if npc_plan.selected_candidate_scores.is_empty() {
            println!("- none");
        } else {
            for selection in &npc_plan.selected_candidate_scores {
                println!(
                    "{}. {} -> {}: score {}, total cost {}",
                    selection.slot,
                    selection.display_name,
                    selection.target_name,
                    selection.score,
                    selection.total_weekly_cost
                );
            }
        }

        if show_candidates {
            println!();
            println!(
                "Considered candidates: {}",
                npc_plan.considered_candidate_count
            );
        }
    }

    Ok(())
}
