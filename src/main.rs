use tm_cli::{Task, TaskList};
use std::error::Error;
use std::{env, process};
use tm_cli::TaskList;

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Err(e) = run(args) {
        eprintln!("{e}");
    }
}

fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {
    let mut task_list = TaskList::new();
    if args.len() <= 1 {
        eprintln!("Enter help tm --help");
        process::exit(1);
    }
    let command = &args[1];
    let global = &args.contains(&String::from("--global"));
    if command == "--help" {
        println!("HELP");
    } else if command == "list" {
        if args.contains(&String::from("--table")) {
            task_list.view_task_list_on_table();
        } else {
            task_list.view_task_list();
        }
    } else if command == "add" {
        if let Some(value) = args.get(2) {
            task_list.add_task(value)?;
        } else {
            eprintln!(
                "You should be add tast text for add command. Enter tm --help for get information tm"
            );
            process::exit(1);
        }
        task_list.view_task_list_on_table();
    } else if command == "done" {
        if let Some(_) = args.get(2) {
            task_list.complete_task(&args[2..])?;
        } else {
            eprintln!("I can't parse index in u32");
            process::exit(1);
        }
    } else if command == "remove" {
        if let Some(_) = args.get(2) {
            task_list.remove_task(&args[2..])?;
        } else {
            eprintln!("I can't parse index in u32");
        }
    } else if command == "--reset" {
        task_list.reset()?;
    }
    Ok(())
