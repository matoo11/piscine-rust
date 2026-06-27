use std::cell::{Cell, RefCell};

#[derive(Debug)]
pub struct ThreadPool {
    pub drops: Cell<usize>,
    pub states: RefCell<Vec<bool>>,
}

impl ThreadPool {
    pub fn new() -> Self {
        Self {
            drops: Cell::new(0),
            states: RefCell::new(Vec::new()),
        }
    }

    pub fn thread_len(&self) -> usize {
        self.states.borrow().len()
    }

    pub fn new_thread(&self, cmd: String) -> (usize, Thread<'_>) {
        let id = self.thread_len();
        self.states.borrow_mut().push(false);

        (id, Thread::new(id, cmd, self))
    }

    pub fn is_dropped(&self, id: usize) -> bool {
        self.states.borrow().get(id).copied().unwrap_or(false)
    }

    pub fn drop_thread(&self, id: usize) {
        let mut states = self.states.borrow_mut();

        if states[id] {
            panic!("{} is already dropped", id);
        }

        states[id] = true;
        self.drops.set(self.drops.get() + 1);
    }
}

#[derive(Debug)]
pub struct Thread<'a> {
    pub pid: usize,
    pub cmd: String,
    pub parent: &'a ThreadPool,
    pub manually_dropped: Cell<bool>,
}

impl<'a> Thread<'a> {
    pub fn new(pid: usize, cmd: String, parent: &'a ThreadPool) -> Self {
        Self {
            pid,
            cmd,
            parent,
            manually_dropped: Cell::new(false),
        }
    }

    pub fn skill(self) {
        self.parent.drop_thread(self.pid);
        self.manually_dropped.set(true);
    }
}

impl Drop for Thread<'_> {
    fn drop(&mut self) {
        if self.manually_dropped.get() {
            return; 
        }

        self.parent.drop_thread(self.pid);
    }
}