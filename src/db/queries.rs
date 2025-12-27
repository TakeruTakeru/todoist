use crate::db::run_migrations;
use crate::error::{Result, TodoError};
use crate::models::{Assignee, NewAssignee, NewTodo, Priority, Todo, UpdateTodo};
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection};
use std::path::Path;

pub struct TodoStore {
    conn: Connection,
}

#[derive(Debug, Clone, Default)]
pub struct ListFilter {
    pub assignee: Option<String>,
    pub priority: Option<Priority>,
    pub tag: Option<String>,
    pub completed: Option<bool>,
}

impl TodoStore {
    pub fn open<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        run_migrations(&conn)?;
        Ok(Self { conn })
    }

    pub fn create(&self, todo: &NewTodo) -> Result<Todo> {
        self.conn.execute(
            "INSERT INTO todos (title, description, deadline, assignee_id, priority) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                todo.title,
                todo.description,
                todo.deadline,
                todo.assignee_id,
                todo.priority.as_str()
            ],
        )?;

        let id = self.conn.last_insert_rowid();

        for tag in &todo.tags {
            self.conn.execute(
                "INSERT INTO todo_tags (todo_id, tag) VALUES (?1, ?2)",
                params![id, tag],
            )?;
        }

        self.get(id)
    }

    pub fn get(&self, id: i64) -> Result<Todo> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.title, t.description, t.completed, t.deadline, t.assignee_id, a.name, t.priority, t.created_at, t.updated_at
             FROM todos t
             LEFT JOIN assignees a ON t.assignee_id = a.id
             WHERE t.id = ?1",
        )?;

        let todo = stmt
            .query_row(params![id], |row| {
                Ok(TodoRow {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    description: row.get(2)?,
                    completed: row.get::<_, i32>(3)? != 0,
                    deadline: row.get(4)?,
                    assignee_id: row.get(5)?,
                    assignee_name: row.get(6)?,
                    priority: row.get::<_, String>(7)?,
                    created_at: row.get(8)?,
                    updated_at: row.get(9)?,
                })
            })
            .map_err(|_| TodoError::NotFound(id))?;

        let tags = self.get_tags(id)?;
        Ok(todo.into_todo(tags))
    }

    pub fn list(&self, filter: &ListFilter) -> Result<Vec<Todo>> {
        let mut sql = String::from(
            "SELECT DISTINCT t.id, t.title, t.description, t.completed, t.deadline, t.assignee_id, a.name, t.priority, t.created_at, t.updated_at
             FROM todos t
             LEFT JOIN assignees a ON t.assignee_id = a.id",
        );
        let mut conditions = Vec::new();
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if filter.tag.is_some() {
            sql.push_str(" LEFT JOIN todo_tags tt ON t.id = tt.todo_id");
        }

        if let Some(ref assignee) = filter.assignee {
            conditions.push("a.name = ?");
            params_vec.push(Box::new(assignee.clone()));
        }

        if let Some(priority) = filter.priority {
            conditions.push("t.priority = ?");
            params_vec.push(Box::new(priority.as_str().to_string()));
        }

        if let Some(ref tag) = filter.tag {
            conditions.push("tt.tag = ?");
            params_vec.push(Box::new(tag.clone()));
        }

        if let Some(completed) = filter.completed {
            conditions.push("t.completed = ?");
            params_vec.push(Box::new(if completed { 1 } else { 0 }));
        }

        if !conditions.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conditions.join(" AND "));
        }

        sql.push_str(" ORDER BY t.id");

        let mut stmt = self.conn.prepare(&sql)?;
        let params_refs: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();

        let rows = stmt.query_map(params_refs.as_slice(), |row| {
            Ok(TodoRow {
                id: row.get(0)?,
                title: row.get(1)?,
                description: row.get(2)?,
                completed: row.get::<_, i32>(3)? != 0,
                deadline: row.get(4)?,
                assignee_id: row.get(5)?,
                assignee_name: row.get(6)?,
                priority: row.get::<_, String>(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?;

        let mut todos = Vec::new();
        for row in rows {
            let todo_row = row?;
            let tags = self.get_tags(todo_row.id)?;
            todos.push(todo_row.into_todo(tags));
        }

        Ok(todos)
    }

    pub fn update(&self, id: i64, update: &UpdateTodo) -> Result<Todo> {
        self.get(id)?;

        let mut updates = Vec::new();
        let mut params_vec: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(ref title) = update.title {
            updates.push("title = ?");
            params_vec.push(Box::new(title.clone()));
        }

        if let Some(ref description) = update.description {
            updates.push("description = ?");
            params_vec.push(Box::new(description.clone()));
        }

        if let Some(completed) = update.completed {
            updates.push("completed = ?");
            params_vec.push(Box::new(if completed { 1 } else { 0 }));
        }

        if let Some(ref deadline) = update.deadline {
            updates.push("deadline = ?");
            params_vec.push(Box::new(deadline.clone()));
        }

        if let Some(ref assignee_id) = update.assignee_id {
            updates.push("assignee_id = ?");
            params_vec.push(Box::new(*assignee_id));
        }

        if let Some(priority) = update.priority {
            updates.push("priority = ?");
            params_vec.push(Box::new(priority.as_str().to_string()));
        }

        if !updates.is_empty() {
            updates.push("updated_at = datetime('now')");
            let sql = format!("UPDATE todos SET {} WHERE id = ?", updates.join(", "));
            params_vec.push(Box::new(id));

            let params_refs: Vec<&dyn rusqlite::ToSql> =
                params_vec.iter().map(|p| p.as_ref()).collect();
            self.conn.execute(&sql, params_refs.as_slice())?;
        }

        if let Some(ref tags) = update.tags {
            self.conn
                .execute("DELETE FROM todo_tags WHERE todo_id = ?1", params![id])?;
            for tag in tags {
                self.conn.execute(
                    "INSERT INTO todo_tags (todo_id, tag) VALUES (?1, ?2)",
                    params![id, tag],
                )?;
            }
        }

        self.get(id)
    }

    pub fn delete(&self, id: i64) -> Result<()> {
        self.get(id)?;
        self.conn
            .execute("DELETE FROM todos WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn mark_done(&self, id: i64) -> Result<Todo> {
        self.update(
            id,
            &UpdateTodo {
                completed: Some(true),
                ..Default::default()
            },
        )
    }

    pub fn mark_undone(&self, id: i64) -> Result<Todo> {
        self.update(
            id,
            &UpdateTodo {
                completed: Some(false),
                ..Default::default()
            },
        )
    }

    fn get_tags(&self, todo_id: i64) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT tag FROM todo_tags WHERE todo_id = ?1 ORDER BY tag")?;
        let rows = stmt.query_map(params![todo_id], |row| row.get(0))?;

        let mut tags = Vec::new();
        for tag in rows {
            tags.push(tag?);
        }
        Ok(tags)
    }

    // Assignee operations

    pub fn create_assignee(&self, assignee: &NewAssignee) -> Result<Assignee> {
        self.conn.execute(
            "INSERT INTO assignees (name) VALUES (?1)",
            params![assignee.name],
        )?;

        let id = self.conn.last_insert_rowid();
        self.get_assignee(id)
    }

    pub fn get_assignee(&self, id: i64) -> Result<Assignee> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, created_at FROM assignees WHERE id = ?1")?;

        stmt.query_row(params![id], |row| {
            let created_at: String = row.get(2)?;
            Ok(Assignee {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: DateTime::parse_from_rfc3339(&format!("{}Z", created_at))
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
            })
        })
        .map_err(|_| TodoError::AssigneeNotFound(id))
    }

    pub fn get_assignee_by_name(&self, name: &str) -> Result<Option<Assignee>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, created_at FROM assignees WHERE name = ?1")?;

        let result = stmt.query_row(params![name], |row| {
            let created_at: String = row.get(2)?;
            Ok(Assignee {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: DateTime::parse_from_rfc3339(&format!("{}Z", created_at))
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
            })
        });

        match result {
            Ok(assignee) => Ok(Some(assignee)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    pub fn get_or_create_assignee(&self, name: &str) -> Result<Assignee> {
        if let Some(assignee) = self.get_assignee_by_name(name)? {
            return Ok(assignee);
        }
        self.create_assignee(&NewAssignee {
            name: name.to_string(),
        })
    }

    pub fn list_assignees(&self) -> Result<Vec<Assignee>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name, created_at FROM assignees ORDER BY name")?;

        let rows = stmt.query_map([], |row| {
            let created_at: String = row.get(2)?;
            Ok(Assignee {
                id: row.get(0)?,
                name: row.get(1)?,
                created_at: DateTime::parse_from_rfc3339(&format!("{}Z", created_at))
                    .map(|dt| dt.with_timezone(&Utc))
                    .unwrap_or_else(|_| Utc::now()),
            })
        })?;

        let mut assignees = Vec::new();
        for row in rows {
            assignees.push(row?);
        }
        Ok(assignees)
    }

    pub fn delete_assignee(&self, id: i64) -> Result<()> {
        self.get_assignee(id)?;
        self.conn
            .execute("DELETE FROM assignees WHERE id = ?1", params![id])?;
        Ok(())
    }
}

struct TodoRow {
    id: i64,
    title: String,
    description: Option<String>,
    completed: bool,
    deadline: Option<String>,
    assignee_id: Option<i64>,
    assignee_name: Option<String>,
    priority: String,
    created_at: String,
    updated_at: String,
}

impl TodoRow {
    fn into_todo(self, tags: Vec<String>) -> Todo {
        Todo {
            id: self.id,
            title: self.title,
            description: self.description,
            completed: self.completed,
            deadline: self.deadline,
            assignee_id: self.assignee_id,
            assignee_name: self.assignee_name,
            priority: self.priority.parse().unwrap_or_default(),
            tags,
            created_at: DateTime::parse_from_rfc3339(&format!("{}Z", self.created_at))
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
            updated_at: DateTime::parse_from_rfc3339(&format!("{}Z", self.updated_at))
                .map(|dt| dt.with_timezone(&Utc))
                .unwrap_or_else(|_| Utc::now()),
        }
    }
}
