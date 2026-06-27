use std::cell::RefCell;
use std::rc::Rc;

pub struct Tracker {
    pub messages: RefCell<Vec<String>>,
    pub value: usize,
    pub max: usize,
}

impl Tracker {
    pub fn new(max: usize) -> Self {
        Self {
            messages: RefCell::new(Vec::new()),
            value: 0,
            max,
        }
    }

    fn percent(&self, value: usize) -> usize {
        (value * 100) / self.max
    }

    pub fn set_value(&self, value: &Rc<i32>) {
        let count = Rc::strong_count(value);

        if count > self.max {
            self.messages
                .borrow_mut()
                .push("Error: You can't go over your quota!".to_string());
            return;
        }

        self.value = count;

        if self.percent(count) > 70 && count <= self.max {
            let msg = format!(
                "Warning: You have used up over {}% of your quota!",
                self.percent(count)
            );
            self.messages.borrow_mut().push(msg);
        }
    }

    pub fn peek(&self, value: &Rc<i32>) {
        let count = Rc::strong_count(value);
        let percent = self.percent(count);

        let msg = format!(
            "Info: This value would use {}% of your quota",
            percent
        );

        self.messages.borrow_mut().push(msg);
    }
}