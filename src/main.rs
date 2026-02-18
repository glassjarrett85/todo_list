use todo_list::Task;

use std::io::{Write, stdin, stdout};

fn runprompt(todo: &mut Vec<Task>) {
    loop{
        let mut stdout = stdout();
        print!("(todo list) > ");
        stdout.flush().expect("can't flush the stdout");

        let mut buffer = String::new();
        stdin().read_line(&mut buffer).expect("cannot read line");

        // Take args into run function of lib, get result of `out`
        let args: Vec<&str> = buffer.split_whitespace().collect();
        todo_list::run(args, todo);
    }
}

fn main() {
    // Upon start, it will use load_tasks() to look for the tasks.json file to load from last time.
    // Or it will return a Vec::new() if blank.
    let mut todo: Vec<Task> = todo_list::load_tasks();
    runprompt(&mut todo);
}