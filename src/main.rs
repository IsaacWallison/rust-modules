mod task;
mod tasks;
mod utils;
use tasks::{Tasks};
use std::io::{self, Write};

fn main() {
   let mut tasks = Tasks::default();

   loop {
       println!("\nTasks");
       println!("[add] Add Task");
       println!("[list] List Tasks");
       println!("[complete] Complete Task");
       println!("[delete] Delete Task");
       println!("[exit] Exit");
       
       print!("Choose option: ");
       io::stdout().flush().expect("");

       let mut option = String::new();
       io::stdin().read_line(&mut option).expect("Not able to read option");

       match option.trim() {
        "add" => {
            let title = utils::prompt("Task: ");

            tasks.add_task(title.trim().to_string());

            println!("Task added");
            
            tasks.list_tasks();
        }
        "list" => tasks.list_tasks(),
        "complete" => {
            let id_str = utils::prompt("Task to be completed id: ");
            
            let task_id: usize = id_str.trim().parse().expect("Invalid id");
            
            tasks.complete_task(task_id);

            tasks.list_tasks();
        }
        "delete" => {
            let id_str = utils::prompt("Task to be deleted id: ");
            
            let task_id: usize = id_str.trim().parse().expect("Invalid id");
            
            tasks.delete_task(task_id);

            tasks.list_tasks();
        }
        "exit" => {
            println!("Exiting");
            break;
        }
        _ => println!("Invalid option")
       }
    }
}
