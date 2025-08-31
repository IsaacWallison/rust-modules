pub struct Task {
    pub id: usize,
    pub title: String,
    pub completed: bool,
}

impl Task {
    pub fn new(id: usize, title: String) -> Self {
        Self { id, title, completed: false }
    }

    pub fn complete(&mut self) {
        self.completed = true;
    }
}
