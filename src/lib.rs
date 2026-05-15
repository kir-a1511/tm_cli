use std::error::Error;
use std::fmt::{self};
use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::process;

use comfy_table::Table;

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

impl TaskList {
    fn split_task_string(line: &str) -> Task {
        let line_data: Vec<&str> = line.split(",").collect();
        if line_data.len() < 3 {
            eprintln!(
                "Problem split data.\nAdd argument --reset for recreate file with tasks or edit file with tasks(line format: 'ID,task,done')"
            );
            process::exit(1);
        }
        let task_id: u32 = line_data[0].parse().unwrap();
        let task_text = line_data[1];
        let task_done: bool = line_data[2].parse().unwrap();

        Task::new(task_id, task_text.to_string(), task_done)
    }

    pub fn new() -> Self {
        let mut tasks_list: Vec<Task> = Vec::new();
        let mut content = String::new();
        let mut file = match File::open(DEFAULT_TASK_FILE_PATH) {
            Ok(file) => file,
            Err(err) => match err.kind() {
                ErrorKind::NotFound => match File::create(DEFAULT_TASK_FILE_PATH) {
                    Ok(fc) => fc,
                    Err(e) => {
                        eprintln!("Problem creating file.\nERROR: {e}");
                        process::exit(1);
                    }
                },
                _ => {
                    eprintln!("Problem open file.\nERROR: {err}");
                    process::exit(1);
                }
            },
        };

        let _ = match file.read_to_string(&mut content) {
            Ok(size) => size,
            Err(err) => {
                eprintln!("Problem reading file.\nERROR: {err}");
                process::exit(1);
            }
        };

        for line in content.lines() {
            let task = Self::split_task_string(line);
            tasks_list.push(task);
        } // Реализовать получения и создания списка задач

        Self {
            tasks: tasks_list,
            file_path: DEFAULT_TASK_FILE_PATH,
        }
    }

    pub fn view_task_list(&self) {
        if self.tasks.is_empty() {
            println!("You don't have any tasks");
            process::exit(1);
        }
        println!("--- Task List ---\n");
        for task in &self.tasks {
            println!("{task}");
        }
        println!("\n-----------------");
    }

    pub fn view_task_list_on_table(&self) {
        if self.tasks.is_empty() {
            println!("You don't have any tasks");
            process::exit(1);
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
    }

    pub fn add_task(&mut self, text: &str) -> Result<(), Box<dyn Error>> {
        let index = match self.tasks.last() {
            Some(value) => value.id,
            None => 0,
        };
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(DEFAULT_TASK_FILE_PATH)?;
        let task = Task::new(index + 1, text.to_string(), false);
        file.write_all(format!("{},{},{}\n", index + 1, text, false).as_bytes())?;
        println!("Task created!");
        self.tasks.push(task);
        Ok(())
    }

    pub fn complete_task(&mut self, ids: &[String]) -> Result<(), Box<dyn Error>> {
        if self.tasks.is_empty() {
            println!("You don't have any tasks");
            process::exit(1);
        }
        let mut update_content = Vec::new();
        for task in &mut self.tasks {
            if ids.contains(&task.id.to_string()) {
                task.done = !task.done;
                println!("Task: {}. Complete: {}", task.text, task.done);
            }
            update_content.push(format!("{},{},{}\n", task.id, task.text, task.done));
        }
        fs::write(DEFAULT_TASK_FILE_PATH, update_content.join(""))?;
        Ok(())
    }

    pub fn remove_task(&mut self, ids: &[String]) -> Result<(), Box<dyn Error>> {
        if self.tasks.is_empty() {
            println!("You don't have any tasks");
            process::exit(1);
        }

        let mut update_content = Vec::new();
        for task in &self.tasks {
            if ids.contains(&task.id.to_string()) {
                continue;
            }

            update_content.push(format!("{},{},{}\n", task.id, task.text, task.done));
        }

        fs::write(DEFAULT_TASK_FILE_PATH, update_content.join(""))?;
        Ok(())
    }

    pub fn reset(&self) -> Result<(), Box<dyn Error>> {
        let _file = File::create(DEFAULT_TASK_FILE_PATH)?;

        println!("All tasks delete");
        Ok(())
    }
}

// MARK: Test Module
#[cfg(test)]
mod tests {}
