use comfy_table::Table;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};

const DEFAULT_TASK_FILE_PATH: &str = "./tasks.txt";

pub struct Task {
    pub id: u32,
    pub text: String,
    pub done: bool,
}

impl Task {
    pub fn new(id: u32, text: String, done: bool) -> Self {
        Self { id, text, done }
    }
}

pub struct TaskList {
    pub tasks: Vec<Task>,
    pub file_path: &'static str,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let done = if self.done { "-[x]" } else { "-[]" };
        write!(f, "{} {}(id: {})", done, self.text, self.id)
    }
}

pub fn init() {
    match File::create(DEFAULT_TASK_FILE_PATH) {
        Ok(_) => println!("Task manager init complete"),
        Err(err) => eprintln!("ERROR: {err}"),
    };
}

impl TaskList {
    fn split_task_string(line: &str) -> Result<Task, String> {
        let line_data: Vec<&str> = line.split(",").collect();
        if line_data.len() < 3 {
            return Err(
                "Problem split data.\nAdd argument --reset for recreate file with tasks or edit file with tasks(line format: 'ID,task,done')".to_string(),
            );
        }
        let task_id: u32 = line_data[0].parse().unwrap();
        let task_text = line_data[1];
        let task_done: bool = line_data[2].parse().unwrap();

        Ok(Task::new(task_id, task_text.to_string(), task_done))
    }

    pub fn new() -> Result<Self, String> {
        let mut tasks_list: Vec<Task> = Vec::new();
        let mut content = String::new();
        let mut file = match File::open(DEFAULT_TASK_FILE_PATH) {
            Ok(file) => file,
            Err(err) => match err.kind() {
                ErrorKind::NotFound => match File::create(DEFAULT_TASK_FILE_PATH) {
                    Ok(_) => {
                        println!("Task file init");
                        return Ok(Self {
                            tasks: vec![],
                            file_path: DEFAULT_TASK_FILE_PATH,
                        });
                    }
                    Err(e) => {
                        return Err(format!("Problem creating file.\nERROR: {e}"));
                    }
                },
                _ => return Err(format!("Problem open file.\nERROR: {err}")),
            },
        };

        let _ = match file.read_to_string(&mut content) {
            Ok(size) => size,
            Err(err) => return Err(format!("Problem reading file.\nERROR: {err}")),
        };

        for line in content.lines() {
            let task = Self::split_task_string(line)?;
            tasks_list.push(task);
        } // Реализовать получения и создания списка задач

        Ok(Self {
            tasks: tasks_list,
            file_path: DEFAULT_TASK_FILE_PATH,
        })
    }

    pub fn view_task_list(&self) -> Result<(), String> {
        if self.tasks.is_empty() {
            return Err("You don't have any tasks".to_string());
        }
        println!("--- Task List ---\n");
        for task in &self.tasks {
            println!("{task}");
        }
        println!("\n-----------------");
        Ok(())
    }

    pub fn view_task_list_on_table(&self) -> Result<(), String> {
        if self.tasks.is_empty() {
            return Err("You don't have any tasks".to_string());
        }

        let mut table = Table::new();
        table.set_header(vec!["ID", "CONTENT", "DONE"]);
        for task in &self.tasks {
            let done = if task.done { "✅" } else { "❌" };
            table.add_row(vec![
                task.id.to_string(),
                task.text.to_string(),
                done.to_string(),
            ]);
        }

        println!("{table}");
        Ok(())
    }

    pub fn add_task(&mut self, text: &str) -> Result<(), String> {
        let index = match self.tasks.last() {
            Some(value) => value.id,
            None => 0,
        };
        let mut file = match OpenOptions::new()
            .append(true)
            .create(true)
            .open(DEFAULT_TASK_FILE_PATH)
        {
            Ok(file) => file,
            Err(err) => return Err(format!("ERROR: {err}")),
        };
        let task = Task::new(index + 1, text.to_string(), false);
        match file.write_all(format!("{},{},{}\n", index + 1, text, false).as_bytes()) {
            Ok(_) => println!("Task created!"),
            Err(err) => return Err(format!("ERROR: {err}")),
        };
        self.tasks.push(task);
        Ok(())
    }

    pub fn complete_task(&mut self, ids: &[String]) -> Result<(), String> {
        if self.tasks.is_empty() {
            return Err("You don't have any tasks".to_string());
        }
        let mut update_content = Vec::new();
        for task in &mut self.tasks {
            if ids.contains(&task.id.to_string()) {
                task.done = !task.done;
                println!("Task: {}. Complete: {}", task.text, task.done);
            }
            update_content.push(format!("{},{},{}\n", task.id, task.text, task.done));
        }
        if let Err(err) = fs::write(DEFAULT_TASK_FILE_PATH, update_content.join("")) {
            return Err(format!("ERROR: {err}"));
        };
        Ok(())
    }

    pub fn remove_task(&mut self, ids: &[String]) -> Result<(), String> {
        if self.tasks.is_empty() {
            return Err("You don't have any tasks".to_string());
        }

        let mut update_content = Vec::new();
        for task in &self.tasks {
            if ids.contains(&task.id.to_string()) {
                continue;
            }

            update_content.push(format!("{},{},{}\n", task.id, task.text, task.done));
        }

        if let Err(err) = fs::write(DEFAULT_TASK_FILE_PATH, update_content.join("")) {
            return Err(format!("ERROR: {err}"));
        };
        Ok(())
    }

    pub fn reset(&self) -> Result<(), String> {
        match File::create(DEFAULT_TASK_FILE_PATH) {
            Ok(_) => println!("All task delete"),
            Err(err) => return Err(format!("ERROR: {err}")),
        };

        Ok(())
    }
}
