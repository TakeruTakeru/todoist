use crate::cli::commands::{AddArgs, AssigneeArgs, AssigneeCommands, Cli, Commands, ConfigArgs, EditArgs, InitArgs, ListArgs};
use crate::db::{init_db, TodoStore};
use crate::db::queries::ListFilter;
use crate::error::{Result, TodoError};
use crate::models::config::OutputFormat;
use crate::models::{Config, NewAssignee, NewTodo, UpdateTodo};
use crate::output::Formatter;
use rusqlite::Connection;

pub fn run(cli: Cli) -> Result<()> {
    let config = Config::load()?;
    let format = cli.format.unwrap_or(config.output.format);
    let formatter = Formatter::new(format);

    match cli.command {
        Commands::Init(args) => handle_init(args),
        Commands::Add(args) => handle_add(&config, &formatter, args),
        Commands::List(args) => handle_list(&config, &formatter, args),
        Commands::Done { id } => handle_done(&config, &formatter, id),
        Commands::Undone { id } => handle_undone(&config, &formatter, id),
        Commands::Edit(args) => handle_edit(&config, &formatter, args),
        Commands::Delete { ids } => handle_delete(&config, &formatter, ids),
        Commands::Config(args) => handle_config(&config, args),
        Commands::Assignee(args) => handle_assignee(&config, &formatter, args),
    }
}

fn handle_init(args: InitArgs) -> Result<()> {
    let (db_path, config_path) = if args.local {
        (Config::local_db_path(), Config::local_config_path())
    } else {
        (Config::global_db_path(), Config::global_config_path())
    };

    if db_path.exists() {
        if args.force {
            std::fs::remove_file(&db_path)?;
        } else {
            return Err(TodoError::AlreadyInitialized(
                db_path.to_string_lossy().to_string(),
            ));
        }
    }

    if let Some(parent) = db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let conn = Connection::open(&db_path)?;
    init_db(&conn)?;

    // Create config file with db_path pointing to the initialized location
    let config = Config {
        db_path: db_path.clone(),
        ..Config::default()
    };
    config.save_to(&config_path)?;

    println!("Initialized todo store at {}", db_path.display());
    Ok(())
}

fn handle_add(config: &Config, formatter: &Formatter, args: AddArgs) -> Result<()> {
    let store = open_store(config)?;

    let assignee_id = if let Some(ref name) = args.assignee {
        Some(store.get_or_create_assignee(name)?.id)
    } else {
        None
    };

    let todo = NewTodo {
        title: args.title,
        description: args.description,
        deadline: args.deadline,
        assignee_id,
        priority: args.priority.unwrap_or_default(),
        tags: args.tag,
    };

    let created = store.create(&todo)?;
    println!("{}", formatter.format_added(&created));
    Ok(())
}

fn handle_list(config: &Config, formatter: &Formatter, args: ListArgs) -> Result<()> {
    let store = open_store(config)?;

    let completed = if args.all {
        None
    } else if args.done {
        Some(true)
    } else {
        Some(false)
    };

    let filter = ListFilter {
        assignee: args.assignee,
        priority: args.priority,
        tag: args.tag,
        completed,
    };

    let todos = store.list(&filter)?;
    let output = formatter.format_todos(&todos);
    if !output.is_empty() {
        println!("{}", output);
    }
    Ok(())
}

fn handle_done(config: &Config, formatter: &Formatter, id: i64) -> Result<()> {
    let store = open_store(config)?;
    let todo = store.mark_done(id)?;
    println!("{}", formatter.format_done(&todo));
    Ok(())
}

fn handle_undone(config: &Config, formatter: &Formatter, id: i64) -> Result<()> {
    let store = open_store(config)?;
    let todo = store.mark_undone(id)?;
    println!("{}", formatter.format_undone(&todo));
    Ok(())
}

fn handle_edit(config: &Config, formatter: &Formatter, args: EditArgs) -> Result<()> {
    let store = open_store(config)?;

    let description = if args.clear_description {
        Some(None)
    } else {
        args.description.map(Some)
    };

    let deadline = if args.clear_deadline {
        Some(None)
    } else {
        args.deadline.map(Some)
    };

    let assignee_id = if args.clear_assignee {
        Some(None)
    } else if let Some(ref name) = args.assignee {
        Some(Some(store.get_or_create_assignee(name)?.id))
    } else {
        None
    };

    let tags = if args.tag.is_empty() {
        None
    } else {
        Some(args.tag)
    };

    let update = UpdateTodo {
        title: args.title,
        description,
        completed: None,
        deadline,
        assignee_id,
        priority: args.priority,
        tags,
    };

    let todo = store.update(args.id, &update)?;
    println!("{}", formatter.format_edited(&todo));
    Ok(())
}

fn handle_delete(config: &Config, formatter: &Formatter, ids: Vec<i64>) -> Result<()> {
    let store = open_store(config)?;

    for id in ids {
        store.delete(id)?;
        println!("{}", formatter.format_deleted(id));
    }
    Ok(())
}

fn handle_config(config: &Config, args: ConfigArgs) -> Result<()> {
    if args.path {
        println!("{}", Config::config_path().display());
        return Ok(());
    }

    match (args.key, args.value) {
        (None, None) => {
            let content =
                toml::to_string_pretty(config).map_err(|e| TodoError::Config(e.to_string()))?;
            println!("{}", content);
        }
        (Some(key), None) => {
            let value = get_config_value(config, &key)?;
            println!("{}", value);
        }
        (Some(key), Some(value)) => {
            let mut config = config.clone();
            set_config_value(&mut config, &key, &value)?;
            config.save()?;
            println!("Set {} = {}", key, value);
        }
        (None, Some(_)) => {
            return Err(TodoError::Config("Key is required when setting a value".to_string()));
        }
    }
    Ok(())
}

fn open_store(config: &Config) -> Result<TodoStore> {
    let db_path = config.expanded_db_path();

    if !db_path.exists() {
        return Err(TodoError::NotInitialized);
    }

    TodoStore::open(&db_path)
}

fn get_config_value(config: &Config, key: &str) -> Result<String> {
    match key {
        "db_path" => Ok(config.db_path.to_string_lossy().to_string()),
        "output.format" => Ok(format!("{:?}", config.output.format).to_lowercase()),
        _ => Err(TodoError::Config(format!("Unknown config key: {}", key))),
    }
}

fn set_config_value(config: &mut Config, key: &str, value: &str) -> Result<()> {
    match key {
        "db_path" => {
            config.db_path = value.into();
        }
        "output.format" => {
            config.output.format = match value.to_lowercase().as_str() {
                "compact" => OutputFormat::Compact,
                "json" => OutputFormat::Json,
                "table" => OutputFormat::Table,
                _ => return Err(TodoError::Config(format!("Invalid format: {}", value))),
            };
        }
        _ => return Err(TodoError::Config(format!("Unknown config key: {}", key))),
    }
    Ok(())
}

fn handle_assignee(config: &Config, formatter: &Formatter, args: AssigneeArgs) -> Result<()> {
    let store = open_store(config)?;

    match args.command {
        AssigneeCommands::List => {
            let assignees = store.list_assignees()?;
            let output = formatter.format_assignees(&assignees);
            if !output.is_empty() {
                println!("{}", output);
            }
        }
        AssigneeCommands::Add { name } => {
            let assignee = store.create_assignee(&NewAssignee { name })?;
            println!("{}", formatter.format_assignee_added(&assignee));
        }
        AssigneeCommands::Delete { id } => {
            store.delete_assignee(id)?;
            println!("{}", formatter.format_assignee_deleted(id));
        }
    }
    Ok(())
}
