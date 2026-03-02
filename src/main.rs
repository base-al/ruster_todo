use ruster::prelude::*;
use serde::{Deserialize, Serialize};

// Material Design colors
const PRIMARY: peniko::Color = peniko::Color::from_rgba8(25, 118, 210, 255); // Blue 700
const PRIMARY_LIGHT: peniko::Color = peniko::Color::from_rgba8(66, 165, 245, 255); // Blue 400
const ON_PRIMARY: peniko::Color = peniko::Color::from_rgba8(255, 255, 255, 255);
const SURFACE: peniko::Color = peniko::Color::from_rgba8(250, 250, 250, 255);
const ON_SURFACE: peniko::Color = peniko::Color::from_rgba8(33, 33, 33, 255);
const ON_SURFACE_VARIANT: peniko::Color = peniko::Color::from_rgba8(120, 120, 120, 255);
const SUCCESS: peniko::Color = peniko::Color::from_rgba8(46, 125, 50, 255);
const DANGER: peniko::Color = peniko::Color::from_rgba8(211, 47, 47, 255);

// ==================== Storage ====================

fn storage_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home).join(".ruster_todos.json")
}

fn load_todos() -> Vec<Todo> {
    let path = storage_path();
    if let Ok(data) = std::fs::read_to_string(&path) {
        serde_json::from_str(&data).unwrap_or_default()
    } else {
        vec![]
    }
}

fn save_todos(todos: &[Todo]) {
    let path = storage_path();
    if let Ok(data) = serde_json::to_string_pretty(todos) {
        let _ = std::fs::write(&path, data);
    }
}

// ==================== Model ====================

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub completed: bool,
}

pub struct TodoState {
    pub todos: Signal<Vec<Todo>>,
    pub selected_id: Signal<Option<u64>>,
    pub input_text: Signal<String>,
    pub next_id: Signal<u64>,
}

impl TodoState {
    pub fn new() -> Self {
        let todos = load_todos();
        let next_id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        TodoState {
            todos: Signal::new(todos),
            selected_id: Signal::new(None),
            input_text: Signal::new(String::new()),
            next_id: Signal::new(next_id),
        }
    }

    pub fn save(&self) {
        save_todos(&self.todos.get());
    }
}

impl Default for TodoState {
    fn default() -> Self {
        Self::new()
    }
}

impl Model for TodoState {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
    fn type_name(&self) -> &'static str {
        "TodoState"
    }
}

// ==================== Todo List View ====================

pub struct TodoListView;

impl Default for TodoListView {
    fn default() -> Self {
        TodoListView
    }
}

impl View for TodoListView {
    fn build(&self, state: &AppState) -> Box<dyn Widget> {
        let ts = state.get::<TodoState>().unwrap();
        let todos = ts.todos.get();
        let input = ts.input_text.get();

        // Build todo items
        let mut items: Vec<Box<dyn Widget>> = Vec::new();

        for todo in &todos {
            let check_label = if todo.completed { " ✓ " } else { "   " };
            let toggle_action = format!("toggle:{}", todo.id);
            let select_action = format!("select:{}", todo.id);
            let delete_action = format!("delete:{}", todo.id);

            let title_color = if todo.completed {
                ON_SURFACE_VARIANT
            } else {
                ON_SURFACE
            };
            let check_bg = if todo.completed {
                SUCCESS
            } else {
                ON_SURFACE_VARIANT
            };

            let item = card(
                row(widgets![
                    button(check_label, toggle_action)
                        .size(14.0)
                        .background(check_bg)
                        .padding(6.0)
                        .radius(4.0),
                    expanded(
                        container(text(&todo.title).size(16.0).color(title_color)).padding(4.0),
                    ),
                    button(" > ", select_action)
                        .size(14.0)
                        .background(PRIMARY)
                        .padding(6.0)
                        .radius(4.0),
                    button(" x ", delete_action)
                        .size(14.0)
                        .background(DANGER)
                        .padding(6.0)
                        .radius(4.0),
                ])
                .gap(8.0)
                .center(),
            )
            .padding(10.0)
            .elevation(1.0);

            items.push(item.into());
        }

        if todos.is_empty() {
            items.push(
                container(
                    text("No todos yet. Type below and press Enter!")
                        .size(16.0)
                        .color(ON_SURFACE_VARIANT),
                )
                .padding(24.0)
                .into(),
            );
        }

        // Input row
        let input_row = container(
            row(widgets![
                text_field(&input)
                    .placeholder("What needs to be done?")
                    .focused(true),
                button(" Add ", "add_todo")
                    .size(14.0)
                    .background(PRIMARY),
            ])
            .gap(12.0)
            .center(),
        )
        .padding(16.0);

        // Stats
        let total = todos.len();
        let completed = todos.iter().filter(|t| t.completed).count();
        let remaining = total - completed;
        let stats = format!("{} total  |  {} done  |  {} remaining", total, completed, remaining);

        scaffold()
            .app_bar(
                container(text("Todo App").size(22.0).bold().color(ON_PRIMARY))
                    .padding(20.0)
                    .background(PRIMARY),
            )
            .body(
                column(widgets![
                    input_row,
                    divider(),
                    container(text(stats).size(12.0).color(ON_SURFACE_VARIANT)).padding(8.0),
                    divider(),
                    column(items).gap(8.0).padding(12.0),
                    spacer(),
                ])
                .background(SURFACE),
            )
            .into()
    }
}

// ==================== Todo Detail View ====================

pub struct TodoDetailView;

impl Default for TodoDetailView {
    fn default() -> Self {
        TodoDetailView
    }
}

impl View for TodoDetailView {
    fn build(&self, state: &AppState) -> Box<dyn Widget> {
        let ts = state.get::<TodoState>().unwrap();
        let todos = ts.todos.get();
        let selected_id = ts.selected_id.get();

        let todo = selected_id.and_then(|id| todos.iter().find(|t| t.id == id));

        let body = if let Some(todo) = todo {
            let status_text = if todo.completed {
                "Status: Completed"
            } else {
                "Status: Pending"
            };
            let status_color = if todo.completed { SUCCESS } else { DANGER };
            let toggle_label = if todo.completed {
                "Mark Incomplete"
            } else {
                "Mark Complete"
            };

            column(widgets![
                sized_box(0.0, 24.0),
                card(
                    column(widgets![
                        text(&todo.title).size(28.0).bold().color(ON_SURFACE),
                        sized_box(0.0, 16.0),
                        text(status_text).size(18.0).color(status_color),
                        sized_box(0.0, 8.0),
                        text(format!("ID: {}", todo.id))
                            .size(12.0)
                            .color(ON_SURFACE_VARIANT),
                        sized_box(0.0, 32.0),
                        row(widgets![
                            button(toggle_label, "toggle_detail")
                                .size(14.0)
                                .background(SUCCESS),
                            button(" Delete ", "delete_detail")
                                .size(14.0)
                                .background(DANGER),
                        ])
                        .gap(16.0)
                        .center(),
                    ])
                    .gap(4.0)
                    .padding(8.0),
                )
                .padding(24.0)
                .elevation(3.0),
                spacer(),
            ])
            .center()
            .padding(24.0)
            .background(SURFACE)
        } else {
            column(widgets![
                spacer(),
                text("Todo not found").size(20.0).color(DANGER),
                spacer(),
            ])
            .center()
            .background(SURFACE)
        };

        scaffold()
            .app_bar(
                container(
                    row(widgets![
                        button(" < Back ", "back")
                            .size(14.0)
                            .background(PRIMARY_LIGHT)
                            .padding(8.0),
                        text("Todo Detail").size(22.0).bold().color(ON_PRIMARY),
                    ])
                    .gap(16.0)
                    .center(),
                )
                .padding(14.0)
                .background(PRIMARY),
            )
            .body(body)
            .into()
    }
}

// ==================== Todo List Controller ====================

pub struct TodoListController;

impl Default for TodoListController {
    fn default() -> Self {
        TodoListController
    }
}

impl TodoListController {
    fn add_todo(ts: &TodoState) {
        let input = ts.input_text.get();
        if !input.trim().is_empty() {
            let id = ts.next_id.get();
            ts.next_id.set(id + 1);
            let mut todos = ts.todos.get();
            todos.push(Todo {
                id,
                title: input.trim().to_string(),
                completed: false,
            });
            ts.todos.set(todos);
            ts.input_text.set(String::new());
            ts.save();
        }
    }
}

impl Controller for TodoListController {
    fn handle_event(&mut self, event: &RusterEvent, state: &mut AppState, nav: &mut Navigator) {
        match event {
            RusterEvent::Tap { action, .. } => {
                if let Some(action) = action.as_deref() {
                    let ts = state.get::<TodoState>().unwrap();

                    if action == "add_todo" {
                        Self::add_todo(ts);
                    } else if let Some(id_str) = action.strip_prefix("toggle:") {
                        if let Ok(id) = id_str.parse::<u64>() {
                            let mut todos = ts.todos.get();
                            if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
                                todo.completed = !todo.completed;
                            }
                            ts.todos.set(todos);
                            ts.save();
                        }
                    } else if let Some(id_str) = action.strip_prefix("select:") {
                        if let Ok(id) = id_str.parse::<u64>() {
                            ts.selected_id.set(Some(id));
                            nav.push("detail");
                        }
                    } else if let Some(id_str) = action.strip_prefix("delete:") {
                        if let Ok(id) = id_str.parse::<u64>() {
                            let mut todos = ts.todos.get();
                            todos.retain(|t| t.id != id);
                            ts.todos.set(todos);
                            ts.save();
                        }
                    }
                }
            }
            RusterEvent::TextInput { character } => {
                let ts = state.get::<TodoState>().unwrap();
                let mut text = ts.input_text.get();
                text.push_str(character);
                ts.input_text.set(text);
            }
            RusterEvent::KeyPress { key } => {
                let ts = state.get::<TodoState>().unwrap();
                match key.as_str() {
                    "Backspace" => {
                        let mut text = ts.input_text.get();
                        text.pop();
                        ts.input_text.set(text);
                    }
                    "Enter" => {
                        Self::add_todo(ts);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

// ==================== Todo Detail Controller ====================

pub struct TodoDetailController;

impl Default for TodoDetailController {
    fn default() -> Self {
        TodoDetailController
    }
}

impl Controller for TodoDetailController {
    fn handle_event(&mut self, event: &RusterEvent, state: &mut AppState, nav: &mut Navigator) {
        match event {
            RusterEvent::Tap { action, .. } => {
                if let Some(action) = action.as_deref() {
                    let ts = state.get::<TodoState>().unwrap();

                    match action {
                        "back" => {
                            nav.pop();
                        }
                        "toggle_detail" => {
                            if let Some(id) = ts.selected_id.get() {
                                let mut todos = ts.todos.get();
                                if let Some(todo) = todos.iter_mut().find(|t| t.id == id) {
                                    todo.completed = !todo.completed;
                                }
                                ts.todos.set(todos);
                                ts.save();
                            }
                        }
                        "delete_detail" => {
                            if let Some(id) = ts.selected_id.get() {
                                let mut todos = ts.todos.get();
                                todos.retain(|t| t.id != id);
                                ts.todos.set(todos);
                                ts.save();
                                nav.pop();
                            }
                        }
                        _ => {}
                    }
                }
            }
            RusterEvent::KeyPress { key } => {
                if key == "Escape" {
                    nav.pop();
                }
            }
            _ => {}
        }
    }
}

// ==================== Main ====================

fn main() {
    let mut state = AppState::new();
    state.register(TodoState::new());

    let mut router = Router::new();
    router
        .route(
            "list",
            "/",
            || Box::new(TodoListView),
            || Box::new(TodoListController),
        )
        .route(
            "detail",
            "/detail",
            || Box::new(TodoDetailView),
            || Box::new(TodoDetailController),
        )
        .initial("list");

    Ruster::run(router, state).unwrap();
}
