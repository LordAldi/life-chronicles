use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow, bail};
use clap::{Parser, Subcommand};
use indexmap::IndexMap;
use serde::Serialize;
use serde_json::json;
use sim_core::{
    ActionMenuRequest, EntityDefinition, EntityId, EntityInspectionView, EntityReferenceView,
    KnowledgeRequest, NpcPlanRequest, PlanPickInput, PlanPreviewRequest, ResolvePlanRequest,
    ResolveWeekRequest, RuntimeEntity, SaveData, generate_world, load_core, load_game_from_path,
    save_game_to_path,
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
    RumorRules,
    AggregateRules,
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
        save: Option<PathBuf>,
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
        save: Option<PathBuf>,
        #[arg(long)]
        active_only: bool,
        #[arg(long)]
        actor_context: Option<String>,
        #[arg(long = "pick")]
        picks: Vec<String>,
        #[arg(long)]
        show_candidates: bool,
        #[arg(long)]
        json: bool,
    },
    SimDetail {
        #[arg(long)]
        actor: String,
        #[arg(long = "pick")]
        picks: Vec<String>,
        #[arg(long)]
        save: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    BenchmarkNpcPlanning {
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        seed: Option<String>,
        #[arg(long)]
        save: Option<PathBuf>,
        #[arg(long, default_value_t = 5)]
        repeat: usize,
        #[arg(long)]
        json: bool,
    },
    BenchResolveWeek {
        #[arg(long)]
        actor: String,
        #[arg(long = "pick")]
        picks: Vec<String>,
        #[arg(long)]
        save: Option<PathBuf>,
        #[arg(long, default_value_t = 5)]
        iterations: usize,
        #[arg(long)]
        json: bool,
    },
    BenchPopulationScale {
        #[arg(long)]
        people: usize,
        #[arg(long, default_value_t = 3)]
        iterations: usize,
        #[arg(long)]
        json: bool,
    },
    GenerateWorld {
        #[arg(long)]
        profile: String,
        #[arg(long)]
        seed: String,
        #[arg(long = "mod-data")]
        mod_data: Vec<PathBuf>,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        report: bool,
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
        Some(Command::RumorRules) => {
            print_rumor_rules(&loaded);
        }
        Some(Command::AggregateRules) => {
            print_aggregate_rules(&loaded);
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
        Some(Command::ResolveWeek {
            actor,
            picks,
            save,
            json,
        }) => {
            let week_game = if let Some(save_path) = save {
                load_game_from_path(&cli.data, save_path)?
            } else {
                loaded.clone()
            };
            let picks = parse_plan_picks(&picks)?;
            if json {
                let view = week_game.api_resolve_week(ResolveWeekRequest {
                    actor_def_name: actor,
                    picks,
                })?;
                let has_errors = !view.errors.is_empty();
                print_api_json(&view)?;
                if has_errors {
                    bail!("weekly resolution failed");
                }
            } else {
                print_resolved_week(&week_game, &actor, &picks)?;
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
            save,
            active_only,
            actor_context,
            picks,
            show_candidates,
            json,
        }) => {
            let npc_game = if let Some(save_path) = save {
                load_game_from_path(&cli.data, save_path)?
            } else {
                loaded.clone()
            };
            let picks = parse_plan_picks(&picks)?;
            if json {
                print_api_json(&npc_game.api_npc_plans(NpcPlanRequest {
                    actor_def_name: actor,
                    active_only,
                    actor_context,
                    picks,
                    show_candidates,
                })?)?;
            } else if active_only {
                print_active_npc_plans(
                    &npc_game,
                    actor.as_deref(),
                    actor_context.as_deref(),
                    &picks,
                    show_candidates,
                )?;
            } else {
                print_npc_plans(&npc_game, actor.as_deref(), show_candidates)?;
            }
        }
        Some(Command::SimDetail {
            actor,
            picks,
            save,
            json,
        }) => {
            let detail_game = if let Some(save_path) = save {
                load_game_from_path(&cli.data, save_path)?
            } else {
                loaded.clone()
            };
            let picks = parse_plan_picks(&picks)?;
            let report = detail_game.simulation_detail_report(&actor, &picks)?;
            if json {
                print_api_json(&report)?;
            } else {
                print_simulation_detail_report(&report);
            }
        }
        Some(Command::BenchmarkNpcPlanning {
            profile,
            seed,
            save,
            repeat,
            json,
        }) => {
            print_npc_planning_benchmark(&cli.data, profile, seed, save.as_ref(), repeat, json)?;
        }
        Some(Command::BenchResolveWeek {
            actor,
            picks,
            save,
            iterations,
            json,
        }) => {
            let benchmark_game = if let Some(save_path) = save {
                load_game_from_path(&cli.data, &save_path)?
            } else {
                loaded.clone()
            };
            print_resolve_week_benchmark(
                &cli.data,
                &benchmark_game,
                &actor,
                &parse_plan_picks(&picks)?,
                iterations,
                json,
            )?;
        }
        Some(Command::BenchPopulationScale {
            people,
            iterations,
            json,
        }) => {
            print_population_scale_benchmark(&loaded, people, iterations, json)?;
        }
        Some(Command::GenerateWorld {
            profile,
            seed,
            mod_data,
            out,
            report,
            json,
        }) => {
            print_generate_world(
                &cli.data,
                &mod_data,
                &profile,
                &seed,
                out.as_ref(),
                report,
                json,
            )?;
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
    println!(
        "Loaded rumor propagation rules: {}",
        loaded.rumor_propagation_rules.len()
    );
    println!(
        "Loaded aggregate update rules: {}",
        loaded.aggregate_update_rules.len()
    );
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

fn print_rumor_rules(loaded: &sim_core::LoadedGame) {
    println!(
        "Loaded rumor propagation rules: {}",
        loaded.rumor_propagation_rules.len()
    );
    for rule in loaded.rumor_propagation_rules.values() {
        let event_types = if rule.trigger.event_types.is_empty() {
            "any event".to_owned()
        } else {
            rule.trigger.event_types.join(", ")
        };
        println!(
            "- {} [{} -> {}] {}",
            rule.rule_id, event_types, rule.trigger.timing, rule.display_name
        );
    }
}

fn print_aggregate_rules(loaded: &sim_core::LoadedGame) {
    println!(
        "Loaded aggregate update rules: {}",
        loaded.aggregate_update_rules.len()
    );
    for rule in loaded.aggregate_update_rules.values() {
        let tiers = if rule.detail_tiers.is_empty() {
            "any tier".to_owned()
        } else {
            rule.detail_tiers
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(", ")
        };
        println!(
            "- {} [{}; {} effect{}] {}",
            rule.rule_id,
            tiers,
            rule.effects.len(),
            if rule.effects.len() == 1 { "" } else { "s" },
            rule.display_name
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
            println!(
                "- planned NPCs: {} of {}",
                resolution
                    .schedule
                    .simulation_detail_report
                    .planned_npc_count,
                resolution.schedule.simulation_detail_report.npc_count
            );
            let tier_text = resolution
                .schedule
                .simulation_detail_report
                .tier_counts
                .iter()
                .map(|(tier, count)| format!("tier {tier}: {count}"))
                .collect::<Vec<_>>()
                .join(", ");
            println!("- detail tiers: {tier_text}");
            println!();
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

                    println!("Rumor Spread:");
                    if round.rumor_spreads.is_empty() {
                        println!("- none");
                    } else {
                        for spread in &round.rumor_spreads {
                            println!(
                                "{}. {} (score {})",
                                spread.sequence, spread.message, spread.score
                            );
                            for change in &spread.changes {
                                println!(
                                    "  - {}.{}.{}: {} -> {}",
                                    change.entity_def_name,
                                    change.component,
                                    change.field,
                                    change.before,
                                    change.after
                                );
                            }
                        }
                    }

                    println!("Aggregate Updates:");
                    if round.aggregate_updates.is_empty() {
                        println!("- none");
                    } else {
                        for update in &round.aggregate_updates {
                            println!("{}. {}", update.sequence, update.message);
                            for change in &update.changes {
                                println!(
                                    "  - {}.{}.{}: {} -> {}",
                                    change.entity_def_name,
                                    change.component,
                                    change.field,
                                    change.before,
                                    change.after
                                );
                            }
                            for event in &update.events {
                                println!(
                                    "  - event {} at {} [{}]",
                                    event.event_type,
                                    event.location,
                                    event.tags.join(", ")
                                );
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

#[derive(Debug, Serialize)]
struct BenchmarkReport {
    iterations: usize,
    stages: Vec<BenchmarkStageReport>,
}

#[derive(Debug, Serialize)]
struct PopulationScaleBenchmarkReport {
    synthetic_people: usize,
    total_runtime_entities: usize,
    discovered_npc_actors: usize,
    iterations: usize,
    note: &'static str,
    stages: Vec<BenchmarkStageReport>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct NpcPlanningBenchmarkReport {
    source: String,
    entity_count: usize,
    npc_count: usize,
    action_count: usize,
    repeat: usize,
    full_debug_skipped: bool,
    full_debug_skip_reason: Option<String>,
    plans_built: usize,
    total_candidates_considered: usize,
    elapsed_ms: f64,
    average_ms_per_npc: f64,
    active_plans_built: usize,
    active_total_candidates_considered: usize,
    active_elapsed_ms: f64,
    active_average_ms_per_npc: f64,
    active_planned_npc_count: usize,
    active_estimated_candidate_workload: usize,
}

#[derive(Debug, Serialize)]
struct BenchmarkStageReport {
    name: &'static str,
    average_ms: f64,
    min_ms: f64,
    max_ms: f64,
}

fn print_resolve_week_benchmark(
    data_root: &PathBuf,
    loaded: &sim_core::LoadedGame,
    actor_def_name: &str,
    picks: &[PlanPickInput],
    iterations: usize,
    json: bool,
) -> Result<()> {
    let iterations = iterations.max(1);
    let mut stages = Vec::new();

    stages.push(run_benchmark_stage("load_core", iterations, || {
        load_core(data_root).map(|_| ())
    })?);
    stages.push(run_benchmark_stage("player_plan", iterations, || {
        let plan = loaded.build_weekly_plan(actor_def_name, picks);
        if plan.is_valid {
            Ok(())
        } else {
            bail!("player plan is invalid")
        }
    })?);
    stages.push(run_benchmark_stage(
        "npc_plans_full_debug",
        iterations,
        || {
            loaded
                .build_npc_weekly_plans()
                .map(|_| ())
                .map_err(Into::into)
        },
    )?);
    stages.push(run_benchmark_stage("active_npc_plans", iterations, || {
        loaded
            .build_active_npc_weekly_plans(actor_def_name, picks)
            .map(|_| ())
            .map_err(Into::into)
    })?);
    stages.push(run_benchmark_stage("weekly_schedule", iterations, || {
        loaded
            .build_weekly_schedule(actor_def_name, picks)
            .map(|_| ())
            .map_err(Into::into)
    })?);
    stages.push(run_benchmark_stage(
        "resolve_week_core",
        iterations,
        || {
            loaded
                .resolve_week(actor_def_name, picks)
                .map(|_| ())
                .map_err(Into::into)
        },
    )?);
    stages.push(run_benchmark_stage("api_resolve_week", iterations, || {
        loaded
            .api_resolve_week(ResolveWeekRequest {
                actor_def_name: actor_def_name.to_owned(),
                picks: picks.to_vec(),
            })
            .map(|_| ())
            .map_err(|error| anyhow!("{error:?}"))
    })?);

    let report = BenchmarkReport { iterations, stages };
    if json {
        print_api_json(&report)?;
    } else {
        println!(
            "Resolve-week benchmark ({iterations} iteration{}):",
            if iterations == 1 { "" } else { "s" }
        );
        for stage in &report.stages {
            println!(
                "- {:<18} avg {:>8.2} ms | min {:>8.2} ms | max {:>8.2} ms",
                stage.name, stage.average_ms, stage.min_ms, stage.max_ms
            );
        }
    }

    Ok(())
}

fn print_population_scale_benchmark(
    loaded: &sim_core::LoadedGame,
    people: usize,
    iterations: usize,
    json: bool,
) -> Result<()> {
    let iterations = iterations.max(1);
    let setup_started = Instant::now();
    let mut scaled = loaded.clone();
    append_synthetic_people(&mut scaled, people)?;
    let setup_duration = setup_started.elapsed();

    let discovered_npc_actors = scaled.npc_actor_def_names().len();
    let total_runtime_entities = scaled.world.entities.len();
    let mut stages = vec![benchmark_stage_from_durations(
        "synthetic_setup",
        &[setup_duration],
    )];

    stages.push(run_benchmark_stage(
        "npc_actor_discovery",
        iterations,
        || {
            let actors = scaled.npc_actor_def_names();
            if actors.len() < people {
                bail!(
                    "expected at least {people} synthetic NPC actors, discovered {}",
                    actors.len()
                );
            }
            Ok(())
        },
    )?);
    stages.push(run_benchmark_stage("entity_directory", iterations, || {
        scaled
            .api_entity_directory(sim_core::EntityDirectoryRequest {
                actor_context: Some("Actor_Player".to_owned()),
                known_only: false,
                tags: vec!["student".to_owned()],
                kinds: Vec::new(),
            })
            .map(|_| ())
            .map_err(|error| anyhow!("{error:?}"))
    })?);

    let report = PopulationScaleBenchmarkReport {
        synthetic_people: people,
        total_runtime_entities,
        discovered_npc_actors,
        iterations,
        note: "Population-scale benchmark covers runtime entity insertion, index rebuild, NPC discovery, and directory listing. Full weekly all-NPC planning is intentionally excluded because the current planner still evaluates broad target pools.",
        stages,
    };

    if json {
        print_api_json(&report)?;
    } else {
        println!("Population-scale benchmark:");
        println!("- synthetic people: {}", report.synthetic_people);
        println!(
            "- total runtime entities: {}",
            report.total_runtime_entities
        );
        println!("- discovered NPC actors: {}", report.discovered_npc_actors);
        println!("- iterations: {}", report.iterations);
        println!("- note: {}", report.note);
        for stage in &report.stages {
            println!(
                "- {:<20} avg {:>8.2} ms | min {:>8.2} ms | max {:>8.2} ms",
                stage.name, stage.average_ms, stage.min_ms, stage.max_ms
            );
        }
    }

    Ok(())
}

fn print_npc_planning_benchmark(
    data_root: &PathBuf,
    profile: Option<String>,
    seed: Option<String>,
    save: Option<&PathBuf>,
    repeat: usize,
    json: bool,
) -> Result<()> {
    let repeat = repeat.max(1);
    let (game, source) = if let Some(save_path) = save {
        (
            load_game_from_path(data_root, save_path)?,
            format!("save:{}", save_path.display()),
        )
    } else {
        let profile = profile.ok_or_else(|| {
            anyhow!("--profile is required unless --save points to an existing runtime save")
        })?;
        let seed = seed.ok_or_else(|| {
            anyhow!("--seed is required unless --save points to an existing runtime save")
        })?;
        let generated = generate_world(data_root, &[], &profile, &seed)?;
        (generated.game, format!("generated:{profile}@{seed}"))
    };

    let npc_count = game.npc_actor_def_names().len();
    let action_count = game.actions.len();
    let entity_count = game.world.entities.len();
    let full_debug_limit = 100;
    let full_debug_skipped = npc_count > full_debug_limit;
    let full_debug_skip_reason = full_debug_skipped.then(|| {
        format!(
            "Skipped full all-NPC debug planning because npcCount {npc_count} exceeds release benchmark limit {full_debug_limit}. Active planning is still measured."
        )
    });
    let (plans_built, total_candidates_considered, elapsed_ms, average_ms_per_npc) =
        if full_debug_skipped {
            (0, 0, 0.0, 0.0)
        } else {
            let mut total_candidates_considered = 0;
            let started = Instant::now();
            for _ in 0..repeat {
                let plans = game.build_npc_weekly_plans()?;
                total_candidates_considered += plans
                    .iter()
                    .map(|plan| plan.considered_candidate_count)
                    .sum::<usize>();
            }
            let elapsed_ms = started.elapsed().as_secs_f64() * 1000.0;
            let plans_built = npc_count * repeat;
            let average_ms_per_npc = if plans_built == 0 {
                0.0
            } else {
                elapsed_ms / plans_built as f64
            };
            (
                plans_built,
                total_candidates_considered,
                elapsed_ms,
                average_ms_per_npc,
            )
        };
    let detail_report = game.simulation_detail_report("Actor_Player", &[])?;
    let mut active_total_candidates_considered = 0;
    let active_started = Instant::now();
    for _ in 0..repeat {
        let plans = game.build_active_npc_weekly_plans("Actor_Player", &[])?;
        active_total_candidates_considered += plans
            .iter()
            .map(|plan| plan.considered_candidate_count)
            .sum::<usize>();
    }
    let active_elapsed = active_started.elapsed();
    let active_plans_built = detail_report.planned_npc_count * repeat;
    let active_elapsed_ms = active_elapsed.as_secs_f64() * 1000.0;
    let active_average_ms_per_npc = if active_plans_built == 0 {
        0.0
    } else {
        active_elapsed_ms / active_plans_built as f64
    };
    let report = NpcPlanningBenchmarkReport {
        source,
        entity_count,
        npc_count,
        action_count,
        repeat,
        full_debug_skipped,
        full_debug_skip_reason,
        plans_built,
        total_candidates_considered,
        elapsed_ms,
        average_ms_per_npc,
        active_plans_built,
        active_total_candidates_considered,
        active_elapsed_ms,
        active_average_ms_per_npc,
        active_planned_npc_count: detail_report.planned_npc_count,
        active_estimated_candidate_workload: detail_report.estimated_candidate_workload,
    };

    if json {
        print_api_json(&report)?;
    } else {
        println!("NPC planning benchmark:");
        println!("- source: {}", report.source);
        println!("- entities: {}", report.entity_count);
        println!("- NPCs: {}", report.npc_count);
        println!("- actions: {}", report.action_count);
        println!("- repeat: {}", report.repeat);
        if let Some(reason) = &report.full_debug_skip_reason {
            println!("- full debug planning: {reason}");
        } else {
            println!("- plans built: {}", report.plans_built);
            println!(
                "- total candidates considered: {}",
                report.total_candidates_considered
            );
            println!("- elapsed: {:.2} ms", report.elapsed_ms);
            println!(
                "- average per NPC plan: {:.4} ms",
                report.average_ms_per_npc
            );
        }
        println!("- active planned NPCs: {}", report.active_planned_npc_count);
        println!(
            "- active estimated candidate workload: {}",
            report.active_estimated_candidate_workload
        );
        println!("- active plans built: {}", report.active_plans_built);
        println!(
            "- active candidates considered: {}",
            report.active_total_candidates_considered
        );
        println!("- active elapsed: {:.2} ms", report.active_elapsed_ms);
        println!(
            "- active average per NPC plan: {:.4} ms",
            report.active_average_ms_per_npc
        );
    }

    Ok(())
}

fn print_generate_world(
    data_root: &PathBuf,
    mod_roots: &[PathBuf],
    profile_id: &str,
    seed: &str,
    out: Option<&PathBuf>,
    report: bool,
    json: bool,
) -> Result<()> {
    let generated = generate_world(data_root, mod_roots, profile_id, seed)?;
    if let Some(out) = out {
        save_game_to_path(&generated.game, out)?;
        let save = generated.game.to_save_data();
        if !json {
            print_save_summary("Saved generated world", Some(out), &save);
        }
    }

    if json {
        print_api_json(&generated.report)?;
    } else if report || out.is_none() {
        print_generation_report(&generated.report);
    } else {
        println!(
            "Generated world `{}` with seed `{}`.",
            generated.report.profile_id, generated.report.seed
        );
        println!(
            "Created {} entities. Use --report to print recipe details.",
            generated.report.created_entities.len()
        );
    }

    Ok(())
}

fn print_generation_report(report: &sim_core::GenerationReport) {
    println!("Generation report:");
    println!("- profile: {}", report.profile_id);
    println!("- seed: {}", report.seed);
    println!("- created entities: {}", report.created_entities.len());
    if !report.created_counts.is_empty() {
        println!("Created counts:");
        for (key, count) in &report.created_counts {
            println!("- {key}: {count}");
        }
    }
    if !report.skipped_recipes.is_empty() {
        println!("Skipped recipes:");
        for skipped in &report.skipped_recipes {
            println!("- {}: {}", skipped.recipe_id, skipped.reason);
        }
    }
    if !report.warnings.is_empty() {
        println!("Warnings:");
        for warning in &report.warnings {
            println!("- {warning}");
        }
    }
    if !report.errors.is_empty() {
        println!("Errors:");
        for error in &report.errors {
            println!("- {error}");
        }
    }
}

fn append_synthetic_people(loaded: &mut sim_core::LoadedGame, people: usize) -> Result<()> {
    let next_id = loaded
        .world
        .entities
        .iter()
        .map(|entity| entity.id.0)
        .max()
        .unwrap_or(0)
        + 1;

    loaded.world.entities.reserve(people);
    for index in 0..people {
        let def_name = format!("Actor_Synthetic_{index:07}");
        let mut components = IndexMap::new();
        components.insert(
            "Tags".to_owned(),
            json!({
                "values": ["student", "synthetic"]
            }),
        );
        components.insert(
            "Description".to_owned(),
            json!({
                "name": format!("Synthetic Student {}", index + 1),
                "pronouns": "they/them/their/theirs/themselves",
                "adjectives": ["synthetic"]
            }),
        );

        loaded.world.entities.push(RuntimeEntity {
            id: EntityId(next_id + index as u64),
            def_name,
            components,
        });
    }

    loaded.world.rebuild_indexes();
    Ok(())
}

fn benchmark_stage_from_durations(
    name: &'static str,
    durations: &[Duration],
) -> BenchmarkStageReport {
    BenchmarkStageReport {
        name,
        average_ms: duration_average_ms(durations),
        min_ms: durations
            .iter()
            .min()
            .copied()
            .unwrap_or_default()
            .as_secs_f64()
            * 1000.0,
        max_ms: durations
            .iter()
            .max()
            .copied()
            .unwrap_or_default()
            .as_secs_f64()
            * 1000.0,
    }
}

fn run_benchmark_stage(
    name: &'static str,
    iterations: usize,
    mut run_once: impl FnMut() -> Result<()>,
) -> Result<BenchmarkStageReport> {
    let mut durations = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let started = Instant::now();
        run_once()?;
        durations.push(started.elapsed());
    }

    Ok(benchmark_stage_from_durations(name, &durations))
}

fn duration_average_ms(durations: &[Duration]) -> f64 {
    if durations.is_empty() {
        return 0.0;
    }
    durations.iter().map(Duration::as_secs_f64).sum::<f64>() * 1000.0 / durations.len() as f64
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
            if !npc_plan.provider_diagnostics.is_empty() {
                println!("Provider diagnostics:");
                for diagnostic in &npc_plan.provider_diagnostics {
                    println!(
                        "- {} / {}: {}",
                        diagnostic.action_id, diagnostic.source, diagnostic.candidate_count
                    );
                }
            }
        }
    }

    Ok(())
}

fn print_active_npc_plans(
    loaded: &sim_core::LoadedGame,
    actor_def_name: Option<&str>,
    actor_context: Option<&str>,
    picks: &[PlanPickInput],
    show_candidates: bool,
) -> Result<()> {
    let actor_context =
        actor_context.ok_or_else(|| anyhow!("--active-only requires --actor-context"))?;
    let mut plans = loaded.build_active_npc_weekly_plans(actor_context, picks)?;
    if let Some(actor_def_name) = actor_def_name {
        plans.retain(|plan| plan.actor_def_name == actor_def_name);
    }

    if plans.is_empty() {
        println!("Active NPC weekly plans: none");
        return Ok(());
    }

    println!("Active NPC weekly plans for context {actor_context}:");
    for (index, npc_plan) in plans.iter().enumerate() {
        if index > 0 {
            println!();
        }
        print_weekly_plan_summary(loaded, &npc_plan.actor_name, &npc_plan.plan);
        if show_candidates {
            println!();
            println!(
                "Considered candidates: {}",
                npc_plan.considered_candidate_count
            );
            if !npc_plan.provider_diagnostics.is_empty() {
                println!("Provider diagnostics:");
                for diagnostic in &npc_plan.provider_diagnostics {
                    println!(
                        "- {} / {}: {}",
                        diagnostic.action_id, diagnostic.source, diagnostic.candidate_count
                    );
                }
            }
        }
    }

    Ok(())
}

fn print_simulation_detail_report(report: &sim_core::SimulationDetailReport) {
    println!(
        "Simulation detail for {}:",
        entity_reference_label(&report.player)
    );
    println!("- NPCs: {}", report.npc_count);
    println!("- planned NPCs: {}", report.planned_npc_count);
    println!(
        "- estimated candidate workload: {}",
        report.estimated_candidate_workload
    );
    println!("- tier counts:");
    for (tier, count) in &report.tier_counts {
        println!("  - tier {tier}: {count}");
    }
    println!();
    println!("Assignments:");
    if report.assignments.is_empty() {
        println!("- none");
        return;
    }

    for assignment in report.assignments.iter().take(40) {
        let reason_text = if assignment.reasons.is_empty() {
            "no scoring reasons".to_owned()
        } else {
            assignment
                .reasons
                .iter()
                .take(3)
                .map(|reason| format!("{} (+{})", reason.code, reason.score))
                .collect::<Vec<_>>()
                .join(", ")
        };
        println!(
            "- {}: tier {}, {}, score {} [{}]",
            entity_reference_label(&assignment.actor),
            assignment.tier,
            if assignment.is_planned {
                "planned"
            } else {
                "not planned"
            },
            assignment.score,
            reason_text
        );
    }
    if report.assignments.len() > 40 {
        println!("- ... {} more", report.assignments.len() - 40);
    }
}
