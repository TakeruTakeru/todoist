use crate::models::config::OutputFormat;
use crate::models::{Assignee, Todo};

pub struct Formatter {
    format: OutputFormat,
}

impl Formatter {
    pub fn new(format: OutputFormat) -> Self {
        Self { format }
    }

    pub fn format_todo(&self, todo: &Todo) -> String {
        match self.format {
            OutputFormat::Compact => self.format_compact(todo),
            OutputFormat::Json => self.format_json(todo),
            OutputFormat::Table => self.format_table_row(todo),
        }
    }

    pub fn format_todos(&self, todos: &[Todo]) -> String {
        match self.format {
            OutputFormat::Compact => todos
                .iter()
                .map(|t| self.format_compact(t))
                .collect::<Vec<_>>()
                .join("\n"),
            OutputFormat::Json => serde_json::to_string(todos).unwrap_or_default(),
            OutputFormat::Table => self.format_table(todos),
        }
    }

    pub fn format_added(&self, todo: &Todo) -> String {
        match self.format {
            OutputFormat::Compact => format!("+{}", todo.id),
            OutputFormat::Json => serde_json::to_string(todo).unwrap_or_default(),
            OutputFormat::Table => format!("Added: {}", todo.id),
        }
    }

    pub fn format_done(&self, todo: &Todo) -> String {
        match self.format {
            OutputFormat::Compact => format!("v{}", todo.id),
            OutputFormat::Json => serde_json::to_string(todo).unwrap_or_default(),
            OutputFormat::Table => format!("Done: {}", todo.id),
        }
    }

    pub fn format_undone(&self, todo: &Todo) -> String {
        match self.format {
            OutputFormat::Compact => format!("^{}", todo.id),
            OutputFormat::Json => serde_json::to_string(todo).unwrap_or_default(),
            OutputFormat::Table => format!("Undone: {}", todo.id),
        }
    }

    pub fn format_edited(&self, todo: &Todo) -> String {
        match self.format {
            OutputFormat::Compact => format!("~{}", todo.id),
            OutputFormat::Json => serde_json::to_string(todo).unwrap_or_default(),
            OutputFormat::Table => format!("Edited: {}", todo.id),
        }
    }

    pub fn format_deleted(&self, id: i64) -> String {
        match self.format {
            OutputFormat::Compact => format!("-{}", id),
            OutputFormat::Json => format!(r#"{{"deleted":{}}}"#, id),
            OutputFormat::Table => format!("Deleted: {}", id),
        }
    }

    fn format_compact(&self, todo: &Todo) -> String {
        let status = if todo.completed { "done" } else { "pending" };
        let desc = todo.description.as_deref().unwrap_or("");
        let deadline = todo.deadline.as_deref().unwrap_or("");
        let tags = todo.tags.join(",");
        format!(
            "{}|{}|{}|{}|{}|{}|{}",
            todo.id,
            todo.title,
            desc,
            status,
            todo.priority.symbol(),
            deadline,
            tags
        )
    }

    fn format_json(&self, todo: &Todo) -> String {
        serde_json::to_string(todo).unwrap_or_default()
    }

    fn format_table(&self, todos: &[Todo]) -> String {
        if todos.is_empty() {
            return String::from("No todos found.");
        }

        let mut lines = vec![String::from(
            "ID    Title                          Description                    Status    Priority  Deadline    Assignee       Tags",
        )];
        lines.push(String::from(
            "----  -----------------------------  -----------------------------  --------  --------  ----------  -------------  ----",
        ));

        for todo in todos {
            lines.push(self.format_table_row(todo));
        }

        lines.join("\n")
    }

    fn format_table_row(&self, todo: &Todo) -> String {
        let status = if todo.completed { "done" } else { "pending" };
        let description = todo.description.as_deref().unwrap_or("-");
        let deadline = todo.deadline.as_deref().unwrap_or("-");
        let assignee = todo.assignee_name.as_deref().unwrap_or("-");
        let tags = if todo.tags.is_empty() {
            String::from("-")
        } else {
            todo.tags.join(",")
        };

        format!(
            "{:<5} {:<30} {:<30} {:<9} {:<9} {:<11} {:<14} {}",
            todo.id,
            truncate(&todo.title, 30),
            truncate(description, 30),
            status,
            todo.priority.as_str(),
            truncate(deadline, 10),
            truncate(assignee, 14),
            tags
        )
    }
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.chars().count() <= max_len {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_len - 2).collect();
        format!("{}..", truncated)
    }
}

impl Formatter {
    pub fn format_assignees(&self, assignees: &[Assignee]) -> String {
        match self.format {
            OutputFormat::Compact => assignees
                .iter()
                .map(|a| format!("{}|{}", a.id, a.name))
                .collect::<Vec<_>>()
                .join("\n"),
            OutputFormat::Json => serde_json::to_string(assignees).unwrap_or_default(),
            OutputFormat::Table => {
                if assignees.is_empty() {
                    return String::from("No assignees found.");
                }
                let mut lines = vec![String::from("ID    Name")];
                lines.push(String::from("----  --------------------"));
                for a in assignees {
                    lines.push(format!("{:<5} {}", a.id, a.name));
                }
                lines.join("\n")
            }
        }
    }

    pub fn format_assignee_added(&self, assignee: &Assignee) -> String {
        match self.format {
            OutputFormat::Compact => format!("+a{}", assignee.id),
            OutputFormat::Json => serde_json::to_string(assignee).unwrap_or_default(),
            OutputFormat::Table => format!("Added assignee: {} ({})", assignee.name, assignee.id),
        }
    }

    pub fn format_assignee_deleted(&self, id: i64) -> String {
        match self.format {
            OutputFormat::Compact => format!("-a{}", id),
            OutputFormat::Json => format!(r#"{{"deleted_assignee":{}}}"#, id),
            OutputFormat::Table => format!("Deleted assignee: {}", id),
        }
    }
}
