use std::{process, sync::atomic::{AtomicU64, self}, fs, fs::File, io::Write};
use serde::{Serialize, Deserialize};

// this is the run() function that will be called from other places
pub fn run(args: Vec<&str>, todo: &mut Vec<Task>) {
    parse_arguments(args, todo);
}

// Allows us to print this struct out in case of debugging
#[derive(Debug, Serialize, Deserialize)]
pub struct Task{
    task: String,
    done_status: bool,
    id: u64,
}
// Add the public implementations
impl Task {
    fn update_status(&mut self) { self.done_status = true; }
    fn update_task(&mut self, new_name: String) { self.task = new_name; }
}

// parse the arguments from the above run() command. This one need not be public.
fn parse_arguments(args: Vec<&str>, todo_list: &mut Vec<Task>){
    let command = args[0];
    match command {
        // If command is "add", then add the task. Unless it's empty, then they goofed.
        "add" => {
            if let Some(value) = args.get(1){
                let new_task = *value;
                add_new_task(todo_list, new_task);
                display_todo(todo_list);
            } else {
                println!("Please provide a new name for this task.");
            }
        },
        // If command is "show", just show the list.
        "show" => { display_todo(todo_list) },
        // If command is "delete" then delete that task, duh
        "delete" => {
            match &args[1].parse::<u64>() {
                Ok(value) => { remove_task(todo_list, *value); }
                Err(message) => { println!("{}", message.to_string()); }
            }
        },
        // If command is "update" then... yeah you see where this is going.
        "update" => {
            // Is there an ID parsing error?
            match &args[1].parse::<u64>() {
                Ok(value) => {
                    // Maybe an error getting the task?
                    if let Ok(task) = get_task(todo_list, *value) {
                        // Maybe no third argument was provided?
                        if let Some(value) = args.get(2) {
                            let new_task = *value;
                            task.update_task(new_task.into());
                        } else { println!("No new task was provided."); }
                    }
                    // Okay the task was not found in the to-do list.
                    else { println!("Task not found in to-do list."); }
                },
                // Yeah there was an error getting the task.
                Err(message) => { print!("{}", message); }
            }
        },
        // A task was completed.
        "done" => {
            match &args[1].parse::<u64>() {
                // Assume the task was found in the list appropriately
                Ok(value) => {
                    if let Ok(task) = get_task(todo_list, *value) { task.update_status(); }
                    else { println!("task ID was not found in the list."); }
                },
                // Okay, maybe task was not found.
                Err(message) => { println!("{}", message.to_string()); }
            }
        },
        // This next one is probably self-explanatory.
        "exit" => { 
            // Saves list automatically
            println!("Saving tasks.");
            if let Err(e) = save_tasks(todo_list) {
                // Just in case of error saving!
                eprintln!("Error savings tasks: {}", e);
            }
            process::exit(0); },
        // If user types 'help' or really anything that wasn't specified above.
        "help" | _ => { display_help(); }
    }
}

// I suppose next up is to add the processing functions.

// Instantiate a new AtomicU64 type to 1 and store in UNIQUE_ID
static UNIQUE_ID: AtomicU64 = AtomicU64::new(1); // What does this even mean?
fn add_new_task(todo_list: &mut Vec<Task>, task_string: &str) {
    let id_no = UNIQUE_ID.fetch_add(1, atomic::Ordering::SeqCst);
    let task: Task = Task{
        task: task_string.into(),
        done_status: false,
        id: id_no,
    }; // Okay, this is where the Task struct comes in.
    todo_list.push(task);
    println!("{} added to the todo list: ", task_string);
}

// Now to display the todo list
fn display_todo(todo_list: &Vec<Task>) {
    if todo_list.len() < 1 { 
        println!("Your To Do list is Empty");
        return;
    }

    for item in todo_list {
        println!("id: {}, name: {}, done: {}", item.id, item.task, item.done_status);
    }
}

// Removing a task from the list
fn remove_task(todo_list: &mut Vec<Task>, id_no: u64) {
    // Retain all the tasks whose ID doesn't match the one you're removing.
    todo_list.retain(|task| task.id != id_no);
}

// Next the function to actually get the task. Return it as a Result<,>.
fn get_task(todo_list: &mut Vec<Task>, task_id: u64) -> Result<&mut Task, &str> {
    // Since the todo list isn't set up as a hash, just need to loop through each ID to find if one matches what was entered.
    for task in todo_list {
        if task.id == task_id { return Ok(task); }
        else { continue; }
    };
    return Err("Task not found in todo list.");
}

// The help function
fn display_help(){
    let help: &str = "
        Welcome to the todo_list application. 
        structure of query: 
            command [arguments] 
        supported commands: 
            add - Add a new task to the todo list, followed by a new task string. The task string should NOT be space separated. 
                usage: >add task_string
            show - Display the todo list 
                usage: >show
            delete - delete a task from the todo list, based on the task id provided by the user in the prompt. 
                usage: >delete task_id
            update - change the name of a task, followed by an integer number task id. 
                usage: >update task_id new_task_string 
            done - change the done status of a task from false to true, follwed by an integer number task id. 
                usage: >done task_id 
            exit- exit the program. 
                usage: >exit
            help - display this help message. 
                usage: >help
        arguments: 
            task_id: the unique id assigned to each task. 
            task_string: the string for the task provided by the user. ";

    println!("{}", help); 
}

// This will allow for saving tasks.
pub fn save_tasks(tasks: &Vec<Task>) -> std::io::Result<()> {
    let json = serde_json::to_string_pretty(tasks)?;
    let mut file = File::create("tasks.json")?;
    file.write_all(json.as_bytes())?;
    Ok(())
}

// Loading the tasks upon init
pub fn load_tasks() -> Vec<Task> {
    // Try to read file into a string
    match fs::read_to_string("tasks.json") {
        Ok(content) => {
            // Can we parse the string from JSON back to a Vec<Task> type?
            serde_json::from_str(&content).unwrap_or_else(|_| {
                eprintln!("Warning: Could not parse tasks.json. STarting with empty list.");
                Vec::new()
            })
        },
        Err(_) => {
            // Possibly the file doesn't even exist yet.
            Vec::new()
        }
    }
}
