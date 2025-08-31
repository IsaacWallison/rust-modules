use crate::task::Task;

pub struct Tasks {
    pub current_id: usize,
    pub tasks: Vec<Task>,
}

impl Default for Tasks {
    fn default() -> Self {
        Self {
            current_id: 1,
            tasks: Vec::new(),
        }
    }
}

impl Tasks {
    pub fn add_task(&mut self, title: String) {
        self.tasks.push(Task::new(self.current_id, title));
        self.current_id += 1;
    }

    pub fn list_tasks(&self) {
        for task in &self.tasks {
            let status = if task.completed {"completed"} else {"incompleted"};

            println!("[{}] {} - {}", status, task.id, task.title);
        }
    }

    pub fn complete_task(&mut self, task_id: usize) {
        if let Some(task) = self.tasks.iter_mut().find(|x| x.id == task_id) {
            task.complete();
            println!("Completed task");
        } else {
            println!("No task of id {}", task_id);
        }
    }

    pub fn delete_task(&mut self, task_id: usize) {
        if let Some(index) = self.tasks.iter().position(|x| x.id == task_id) {
            self.tasks.remove(index);
            println!("Task removed");
        } else {
            println!("No task of id {}", task_id);
        }
    }
}