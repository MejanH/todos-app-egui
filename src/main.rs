use eframe::egui;
use rusqlite::{Connection, Result};
use uuid::Uuid;

fn main() -> Result<(), eframe::Error> {
    // let conn = Connection::open("db.sqlite").unwrap();
    // conn.execute(
    //     "create table if not exists todos (
    //     id string primary key,
    //     title string not null,
    //     completed boolean not null
    // )
    //     ",
    //     (),
    // )
    // .unwrap();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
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
}

impl TodoApp {
    fn new() -> Self {
        let conn = Connection::open("db.sqlite").unwrap();
        Self {
            title: String::new(),
            conn,
        }
    }

    fn add_todo(&mut self, title: &str) -> Result<()> {
        self.conn.execute(
            "insert into todos (id, title, completed) values (?1, ?2, ?3)",
            (Uuid::new_v4().to_string(), title, false),
        )?;
        Ok(())
    }
}

impl eframe::App for TodoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(50.0);
                ui.heading("Todo List");
            });
            ui.horizontal(|ui| {
                ui.label("Title: ");
                ui.text_edit_singleline(&mut self.title);
            });
            if ui.button("Add").clicked() {
                let trimmed_title = self.title.trim().to_string();
                println!("Add button clicked with title: {}", trimmed_title);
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
            };
        });
    }
}
