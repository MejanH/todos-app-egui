use eframe::egui;
use rusqlite::{Connection, Result};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub completed: bool,
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([400.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Todo App",
        options,
        Box::new(|_cc| Ok(Box::new(TodoApp::new()))),
    )
}

pub struct TodoApp {
    pub title: String,
    conn: Connection,
    todos: Vec<Todo>,
}

impl TodoApp {
    fn new() -> Self {
        let conn = Connection::open("db.sqlite").unwrap();

        // Create table if it doesn't exist
        conn.execute(
            "CREATE TABLE IF NOT EXISTS todos (
                id STRING PRIMARY KEY,
                title STRING NOT NULL,
                completed BOOLEAN NOT NULL
            )",
            (),
        )
        .unwrap();

        let mut app = Self {
            title: String::new(),
            conn,
            todos: Vec::new(),
        };

        // Load existing todos
        app.load_todos().unwrap_or_else(|e| {
            eprintln!("Failed to load todos: {}", e);
        });

        app
    }

    fn add_todo(&mut self, title: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO todos (id, title, completed) VALUES (?1, ?2, ?3)",
            (Uuid::new_v4().to_string(), title, false),
        )?;

        // Reload todos after adding
        self.load_todos()?;
        Ok(())
    }

    fn load_todos(&mut self) -> Result<()> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, completed FROM todos ORDER BY id")?;
        let todo_iter = stmt.query_map([], |row| {
            Ok(Todo {
                id: row.get(0)?,
                title: row.get(1)?,
                completed: row.get(2)?,
            })
        })?;

        self.todos.clear();
        for todo in todo_iter {
            self.todos.push(todo?);
        }

        Ok(())
    }

    fn toggle_todo(&mut self, id: &str) -> Result<()> {
        // Find the todo and toggle its completed status
        if let Some(todo) = self.todos.iter_mut().find(|t| t.id == id) {
            todo.completed = !todo.completed;

            // Update in database
            self.conn.execute(
                "UPDATE todos SET completed = ?1 WHERE id = ?2",
                (todo.completed, id),
            )?;
        }
        Ok(())
    }

    fn delete_todo(&mut self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM todos WHERE id = ?1", [id])?;
        self.load_todos()?;
        Ok(())
    }
}

impl eframe::App for TodoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                ui.heading("Todo List");
                ui.add_space(10.0);
            });

            // Add todo section
            ui.horizontal(|ui| {
                ui.label("Title: ");
                ui.text_edit_singleline(&mut self.title);
            });

            if ui.button("Add").clicked() {
                let trimmed_title = self.title.trim().to_string();
                if !trimmed_title.is_empty() {
                    match self.add_todo(&trimmed_title) {
                        Ok(_) => {
                            println!("Todo added successfully");
                            self.title.clear();
                        }
                        Err(e) => {
                            eprintln!("Failed to add todo: {}", e);
                        }
                    }
                }
            }

            ui.separator();
            ui.add_space(10.0);

            // Display todos
            ui.label(format!("Total todos: {}", self.todos.len()));
            ui.add_space(10.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                for todo in &self.todos.clone() {
                    ui.horizontal(|ui| {
                        // Checkbox for completed status
                        let mut completed = todo.completed;
                        if ui.checkbox(&mut completed, "").changed() {
                            if let Err(e) = self.toggle_todo(&todo.id) {
                                eprintln!("Failed to toggle todo: {}", e);
                            }
                        }

                        // Todo title with strikethrough if completed
                        if todo.completed {
                            ui.label(egui::RichText::new(&todo.title).strikethrough());
                        } else {
                            ui.label(&todo.title);
                        }

                        // Delete button
                        if ui.small_button("🗑").clicked() {
                            if let Err(e) = self.delete_todo(&todo.id) {
                                eprintln!("Failed to delete todo: {}", e);
                            }
                        }
                    });
                    ui.add_space(5.0);
                }
            });
        });
    }
}
