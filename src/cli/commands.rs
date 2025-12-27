use crate::models::config::OutputFormat;
use crate::models::Priority;
use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "td")]
#[command(author, version, about = "Team todo management CLI optimized for LLM usage")]
#[command(propagate_version = true)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,

    /// Output format (compact, json, table)
    #[arg(short, long, global = true, value_enum)]
    pub format: Option<OutputFormat>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize todo store
    Init(InitArgs),

    /// Add a new todo
    Add(AddArgs),

    /// List todos
    #[command(alias = "ls")]
    List(ListArgs),

    /// Mark todo as complete
    Done {
        /// Todo ID
        id: i64,
    },

    /// Mark todo as incomplete
    Undone {
        /// Todo ID
        id: i64,
    },

    /// Edit a todo
    Edit(EditArgs),

    /// Delete a todo
    #[command(alias = "rm")]
    Delete {
        /// Todo ID(s) to delete
        ids: Vec<i64>,
    },

    /// Manage configuration
    Config(ConfigArgs),

    /// Manage assignees
    Assignee(AssigneeArgs),
}

#[derive(Args)]
pub struct InitArgs {
    /// Force re-initialization (deletes existing database)
    #[arg(long)]
    pub force: bool,

    /// Initialize in current directory (.todoist/) instead of global (~/.todoist/)
    #[arg(short, long)]
    pub local: bool,
}

#[derive(Args)]
pub struct AddArgs {
    /// Todo title
    pub title: String,

    /// Description
    #[arg(short, long)]
    pub description: Option<String>,

    /// Deadline (e.g., 2024-12-31, 2024-12-31T18:00)
    #[arg(long)]
    pub deadline: Option<String>,

    /// Assignee name
    #[arg(short, long)]
    pub assignee: Option<String>,

    /// Priority level
    #[arg(short, long, value_enum)]
    pub priority: Option<Priority>,

    /// Comma-separated tags
    #[arg(short, long, value_delimiter = ',')]
    pub tag: Vec<String>,
}

#[derive(Args)]
pub struct ListArgs {
    /// Filter by assignee
    #[arg(short, long)]
    pub assignee: Option<String>,

    /// Filter by priority
    #[arg(short, long, value_enum)]
    pub priority: Option<Priority>,

    /// Filter by tag
    #[arg(short, long)]
    pub tag: Option<String>,

    /// Show only completed todos
    #[arg(long)]
    pub done: bool,

    /// Show only pending todos
    #[arg(long)]
    pub pending: bool,

    /// Show all todos (including completed)
    #[arg(long)]
    pub all: bool,
}

#[derive(Args)]
pub struct EditArgs {
    /// Todo ID
    pub id: i64,

    /// New title
    #[arg(short = 'T', long)]
    pub title: Option<String>,

    /// New description
    #[arg(short = 'D', long)]
    pub description: Option<String>,

    /// New deadline
    #[arg(long)]
    pub deadline: Option<String>,

    /// New assignee
    #[arg(short, long)]
    pub assignee: Option<String>,

    /// New priority
    #[arg(short, long, value_enum)]
    pub priority: Option<Priority>,

    /// New tags (replaces existing)
    #[arg(short, long, value_delimiter = ',')]
    pub tag: Vec<String>,

    /// Clear description
    #[arg(long)]
    pub clear_description: bool,

    /// Clear deadline
    #[arg(long)]
    pub clear_deadline: bool,

    /// Clear assignee
    #[arg(long)]
    pub clear_assignee: bool,
}

#[derive(Args)]
pub struct ConfigArgs {
    /// Config key to get/set
    pub key: Option<String>,

    /// Value to set
    pub value: Option<String>,

    /// Show config file path
    #[arg(long)]
    pub path: bool,
}

#[derive(Args)]
pub struct AssigneeArgs {
    #[command(subcommand)]
    pub command: AssigneeCommands,
}

#[derive(Subcommand)]
pub enum AssigneeCommands {
    /// List all assignees
    #[command(alias = "ls")]
    List,

    /// Add a new assignee
    Add {
        /// Assignee name
        name: String,
    },

    /// Delete an assignee
    #[command(alias = "rm")]
    Delete {
        /// Assignee ID
        id: i64,
    },
}
