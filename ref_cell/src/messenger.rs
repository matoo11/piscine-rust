use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug)]
pub struct Tracker {
	pub messages: RefCell<Vec<String>>,
	pub value: Cell<usize>,
	pub max: usize,
}

impl Tracker {
	pub fn new(max: usize) -> Self {
		Self {
			messages: RefCell::new(Vec::new()),
			value: Cell::new(0),
			max,
		}
	}
	pub fn set_value<T>(&self, value: &Rc<T>) {
		let current = Rc::strong_count(value);
		let percent = current * 100 / self.max;

		if current > self.max {
			self.messages
				.borrow_mut()
				.push("Error: You can't go over your quota!".to_string());
		} else {
			if percent > 70 {
				self.messages.borrow_mut().push(format!(
					"Warning: You have used up over {}% of your quota!",
					percent
				));
			}
			self.value.set(current);
		}
	}
	pub fn peek<T>(&self, value: &Rc<T>) {
		let current = Rc::strong_count(value);
		let percent = current * 100 / self.max;
		self.messages.borrow_mut().push(format!(
			"Info: This value would use {}% of your quota",
			percent
		));
	}
}
