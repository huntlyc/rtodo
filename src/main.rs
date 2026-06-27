use crossterm::execute;
use crossterm::style::Stylize;
use crossterm::terminal::{Clear, ClearType};
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::*;

const PATH: &str = "todo.txt";

#[derive(Debug)]
enum Cmd {
    List,
    New,
    Edit,
    Delete,
    Unknown,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Todo {
    id: u64,
    title: String,
    desc: String,
    state: TodoState,
    priority: TodoPriority,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
enum TodoState {
    Backlog,
    Inprogress,
    Done,
}

impl std::fmt::Display for TodoState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TodoState::Backlog => write!(f, "Backlog"),
            TodoState::Inprogress => write!(f, "In Progress"),
            TodoState::Done => write!(f, "Done"),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
enum TodoPriority {
    Low,
    Medium,
    High,
    Urgent,
}

impl std::fmt::Display for TodoPriority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TodoPriority::Low => write!(f, "Low"),
            TodoPriority::Medium => write!(f, "Medium"),
            TodoPriority::High => write!(f, "High"),
            TodoPriority::Urgent => write!(f, "Urgent"),
        }
    }
}

struct TodoStore {
    todo: Vec<Todo>,
}

impl TodoStore {
    fn new() -> TodoStore {
        TodoStore { todo: vec![] }
    }

    fn add(&mut self, new: Todo) {
        self.todo.push(new);
        match self.save() {
            Err(e) => panic!("{:?}", e),
            _ => println!("Saved"),
        }
    }

    fn delete(&mut self, id: u64) {
        self.todo.retain(|i| i.id != id);
        match self.save() {
            Err(e) => panic!("{:?}", e),
            _ => println!("Saved"),
        }
    }

    fn update(
        &mut self,
        id: u64,
        title: Option<String>,
        desc: Option<String>,
        state: Option<TodoState>,
        priority: Option<TodoPriority>,
    ) {
        if let Some(t) = self.todo.iter_mut().find(|t| t.id == id) {
            if let Some(v) = title {
                t.title = v;
            }
            if let Some(v) = desc {
                t.desc = v;
            }
            if let Some(v) = state {
                t.state = v;
            }
            if let Some(v) = priority {
                t.priority = v;
            }
        }
        match self.save() {
            Err(e) => panic!("{:?}", e),
            _ => println!("Saved"),
        }
    }

    fn sort_key(t: &Todo) -> (u8, u8, u8) {
        let group = match (&t.priority, &t.state) {
            (TodoPriority::Urgent, TodoState::Done) => 1,
            (TodoPriority::Urgent, _) => 0,
            _ => 1,
        };
        let state = match t.state {
            TodoState::Inprogress => 0,
            TodoState::Backlog => 1,
            TodoState::Done => 2,
        };
        let priority = match t.priority {
            TodoPriority::Urgent => 0,
            TodoPriority::High => 1,
            TodoPriority::Medium => 2,
            TodoPriority::Low => 3,
        };
        (group, state, priority)
    }

    fn list(&self) {
        if self.todo.len() == 0 {
            println!("{}", "Empty list!".dim());
            return;
        }

        let cap = 40;
        let max_title = self
            .todo
            .iter()
            .map(|t| t.title.len().min(cap))
            .max()
            .unwrap_or(0)
            .max(5); // len of "Title"
        let max_desc = self
            .todo
            .iter()
            .map(|t| t.desc.len().min(cap))
            .max()
            .unwrap_or(0)
            .max(11); // len of "Description"

        let sep_len = max_title + max_desc + 37; // to put the --- line

        println!(
            "{:>3} | {:<title$} | {:<desc$} | {:<12} | {:8}",
            "ID",
            "Title",
            "Description",
            "Status",
            "Priority",
            title = max_title,
            desc = max_desc
        );
        println!("{}", "-".repeat(sep_len));

        let sorted = {
            let mut v = self.todo.clone();
            v.sort_by_key(Self::sort_key);
            v
        };

        for t in &sorted {
            let title_lines = wrap(&t.title, max_title);
            let desc_lines = wrap(&t.desc, max_desc);
            let rows = title_lines.len().max(desc_lines.len()).max(1);

            for i in 0..rows {
                let id_str = format!("{:>3}", t.id);
                let state_str = format!("{:<12}", t.state.to_string());
                let prio_str = format!("{:8}", t.priority.to_string());
                let tl = pad(
                    title_lines.get(i).map(|s| s.as_str()).unwrap_or(""),
                    max_title,
                );
                let dl = pad(
                    desc_lines.get(i).map(|s| s.as_str()).unwrap_or(""),
                    max_desc,
                );

                if matches!(t.state, TodoState::Done) {
                    let line = if i == 0 {
                        format!(
                            "{} | {} | {} | {} | {}",
                            id_str, tl, dl, state_str, prio_str
                        )
                    } else {
                        format!("    | {} | {}", tl, dl)
                    };
                    println!("{}", line.dim());
                } else if i == 0 {
                    let p = match t.priority {
                        TodoPriority::Urgent => prio_str.red().bold(),
                        _ => prio_str.white(),
                    };
                    let s = match t.state {
                        TodoState::Inprogress => state_str.green().bold(),
                        _ => state_str.white(),
                    };
                    println!(
                        "{} | {} | {} | {} | {}",
                        id_str.white(),
                        tl,
                        dl.white(),
                        s,
                        p
                    );
                } else {
                    println!("    | {} | {}", tl, dl);
                }
            }
        }
    }

    fn save(&self) -> std::io::Result<()> {
        let mut file = File::create(PATH)?;
        let serialised_todo = serde_json::to_string(&self.todo).unwrap();

        file.write_all(&serialised_todo.into_bytes())?;

        Ok(())
    }

    fn load(&mut self) -> std::io::Result<()> {
        let file_path = std::path::Path::new(PATH);
        if !file_path.exists() {
            File::create(PATH)?;
            return Ok(());
        }
        let file = File::open(file_path)?;
        let rdr = std::io::BufReader::new(file);

        self.todo = serde_json::from_reader(rdr)?;

        Ok(())
    }
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    text.chars()
        .collect::<Vec<_>>()
        .chunks(width)
        .map(|c| c.iter().collect())
        .collect()
}

fn pad(s: &str, width: usize) -> String {
    format!("{:<width$}", s, width = width)
}

fn print_cmds() {
    println!("Commands:");
    println!("  {}: {}", "l".cyan(), "List Tasks");
    println!("  {}: {}", "n".cyan(), "New");
    println!("  {}: {}", "e [id]".cyan(), "Edit Task [id]");
    println!("  {}: {}", "d [id]".cyan(), "Delete Task [id]");
    println!("");
}
fn print_prompt() {
    print!("{}", "> ".cyan().bold());
    stdout().flush().unwrap();
}

fn read_input() -> String {
    let mut input = String::new();
    stdin()
        .read_line(&mut input)
        .expect("should have provided input");

    input = input.trim().to_string();

    return input;
}

fn print_list(store: &TodoStore) {
    execute!(stdout(), Clear(ClearType::All)).unwrap();
    println!("{}", "Tasks".cyan().bold());
    println!("{}", "=====".cyan().bold());
    println!();
    store.list();
    println!();
}

fn parse_command_from_input(input: &String) -> Cmd {
    match input.trim() {
        "l" => Cmd::List,
        "n" => Cmd::New,
        _ => {
            if input.starts_with("e") {
                return Cmd::Edit;
            } else if input.starts_with("d") {
                return Cmd::Delete;
            }
            return Cmd::Unknown;
        }
    }
}

fn new_task_prompt(store: &mut TodoStore) {
    execute!(stdout(), Clear(ClearType::All)).unwrap();
    println!("{}", "New Task".cyan().bold());
    println!("{}", "========".cyan().bold());
    println!();

    println!("{}", "Task Title:".cyan());
    print_prompt();
    let title = read_input();

    println!();
    println!("{}", "Task Description:".cyan());
    print_prompt();
    let desc = read_input();

    println!();
    println!(
        "{}: {}",
        "Status".cyan(),
        "[1: Backlog], 2: In Progress, 3: Done"
    );
    print_prompt();
    let state = match read_input().as_str() {
        "1" => TodoState::Backlog,
        "3" => TodoState::Done,
        _ => TodoState::Backlog,
    };

    println!();
    println!(
        "{}: {}",
        "Priority".cyan(),
        "1: Low, [2: Medium], 3: High, 4: Urgent"
    );
    print_prompt();
    let priority = match read_input().as_str() {
        "1" => TodoPriority::Low,
        "2" => TodoPriority::Medium,
        "3" => TodoPriority::High,
        "4" => TodoPriority::Urgent,
        _ => TodoPriority::Medium,
    };

    let mut next_id = 0;
    for t in &store.todo {
        if t.id > next_id {
            next_id = t.id;
        }
    }
    next_id = next_id + 1;

    store.add(Todo {
        id: next_id,
        title: title,
        desc: desc,
        state: state,
        priority: priority,
    });
}

fn edit_task_prompt(id: u64, store: &mut TodoStore) {
    let current = store.todo.iter().find(|t| t.id == id);

    let (cur_title, cur_desc, cur_state, cur_priority) = match current {
        Some(t) => (
            t.title.clone(),
            t.desc.clone(),
            t.state.clone(),
            t.priority.clone(),
        ),
        None => return,
    };

    println!("{} {}{}{}", "Task Title".cyan(), "[", cur_title.dim(), "]");
    print_prompt();
    let title = read_input();
    let title = if title.is_empty() { None } else { Some(title) };

    println!(
        "{} {}{}{}",
        "Task Description".cyan(),
        "[",
        cur_desc.dim(),
        "]"
    );
    print_prompt();
    let desc = read_input();
    let desc = if desc.is_empty() { None } else { Some(desc) };

    let str_state = match cur_state {
        TodoState::Backlog => "1",
        TodoState::Inprogress => "2",
        TodoState::Done => "3",
    };
    println!(
        "{} {}{}{}: {}",
        "Status".cyan(),
        "[",
        str_state.dim(),
        "]",
        "1: Backlog, 2: In Progress, 3: Done",
    );
    print_prompt();
    let state = match read_input().as_str() {
        "1" => Some(TodoState::Backlog),
        "2" => Some(TodoState::Inprogress),
        "3" => Some(TodoState::Done),
        _ => None,
    };

    let str_priority = match cur_priority {
        TodoPriority::Low => "1",
        TodoPriority::Medium => "2",
        TodoPriority::High => "3",
        TodoPriority::Urgent => "4",
    };
    println!(
        "{} {}{}{}: {}",
        "Priority".cyan(),
        "[",
        str_priority.dim(),
        "]",
        "1: Low, 2: Medium, 3: High, 4: Urgent",
    );
    print_prompt();
    let priority = match read_input().as_str() {
        "1" => Some(TodoPriority::Low),
        "2" => Some(TodoPriority::Medium),
        "3" => Some(TodoPriority::High),
        "4" => Some(TodoPriority::Urgent),
        _ => None,
    };

    store.update(id, title, desc, state, priority);
}

fn main() {
    let mut store = TodoStore::new();
    let res = store.load();
    assert!(res.is_ok(), "Failed to load");
    print_list(&store);
    print_cmds();

    loop {
        print_prompt();

        let input = read_input();
        let cmd = parse_command_from_input(&input);

        match cmd {
            Cmd::List => print_list(&store),
            Cmd::New => {
                new_task_prompt(&mut store);
                print_list(&store);
            }
            Cmd::Edit => {
                let split_idx = match input.len() {
                    1 => 0, // "e"
                    2 => 1, // "e1"
                    3 => 2, // "e 1"
                    _ => 2,
                };
                if split_idx > 0 {
                    let num = input.split_at(split_idx);
                    let id: u64 = num.1.parse().unwrap_or_default();
                    edit_task_prompt(id, &mut store);
                    print_list(&store);
                }
            }
            Cmd::Delete => {
                let split_idx = match input.len() {
                    1 => 0, // "e"
                    2 => 1, // "e1"
                    3 => 2, // "e 1"
                    _ => 2,
                };
                if split_idx > 0 {
                    let num = input.split_at(split_idx);
                    let id: u64 = num.1.parse().unwrap_or_default();
                    store.delete(id);
                    print_list(&store);
                }
            }
            Cmd::Unknown => {
                if input.trim() != "?" {
                    println!("Invalid command!");
                }
                print_cmds();
            }
        };
    }
}
