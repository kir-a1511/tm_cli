use std::env;
use std::error::Error;
use std::io::{Error as IoError, ErrorKind};
use tm_cli::{TaskList, init};

fn main() {
    let args: Vec<String> = env::args().collect();
    if let Err(e) = run(args) {
        eprintln!("{e}");
    }
}

fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {
    if args.len() <= 1 {
        return Err(IoError::new(ErrorKind::InvalidInput, "Enter - tm help").into());
    }
    let command = &args[1];
    if command == "init" {
        init();
    }
    let mut task_list = TaskList::new()?;

    if command == "help" {
        help();
    } else if command == "list" {
        if args.contains(&String::from("--table")) {
            task_list.view_task_list_on_table()?;
        } else {
            task_list.view_task_list()?;
        }
    } else if command == "add" {
        if let Some(value) = args.get(2) {
            task_list.add_task(value)?;
        } else {
            eprintln!(
                "You should be add tast text for add command. Enter tm --help for get information tm"
            );
        }
        task_list.view_task_list_on_table()?;
    } else if command == "done" {
        if args.get(2).is_some() {
            task_list.complete_task(&args[2..])?;
        } else {
            eprintln!("I can't parse index in u32");
        }
    } else if command == "remove" {
        if args.get(2).is_some() {
            task_list.remove_task(&args[2..])?;
        } else {
            eprintln!("I can't parse index in u32");
        }
    } else if command == "reset" {
        task_list.reset()?;
    } else {
        eprintln!("{command}: not found in tm");
    }
    Ok(())
}

fn help() {
    println!("CLI Task Manager(tm)");
    println!("\ttm init - Create tasks.txt in CWD (also auto-created by any other command)");
    println!("\ttm list - Print tasks inline");
    println!("\ttm list --table - Print tasks via comfy_table");
    println!(
        "\ttm add <text> - Append a new task (<text> is a single CLI token — quote multi-word tasks)"
    );
    println!("\ttm done <id…> - Toggle done flag for each id");
    println!("\ttm remove <id…> - Delete tasks by id");
    println!("\ttm reset - Truncate tasks.txt");
    println!("\ttm help - Prints brief usage (stub)");
}

// tm init - Create tasks.txt in CWD (also auto-created by any other command)
// tm list - Print tasks inline
// tm list --table - Print tasks via comfy_table
// tm add <text> - Append a new task (<text> is a single CLI token — quote multi-word tasks)
// tm done <id…> - Toggle done flag for each id
// tm remove <id…> - Delete tasks by id
// tm --reset - Truncate tasks.txt
// tm --help - Prints brief usage (stub)
