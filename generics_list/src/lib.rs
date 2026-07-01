#[derive(Clone, Debug)]
pub struct List<T> {
    pub head: Option<Node<T>>,
}

#[derive(Clone, Debug)]
pub struct Node<T> {
    pub value: T,
    pub next: Option<Box<Node<T>>>,
}

impl<T> List<T> {
    pub fn new() -> Self {
        Self { head: None }
    }

    pub fn push(&mut self, value: T) {
        let next = self.head.take().map(Box::new);
        self.head = Some(Node { value, next });
    }

    pub fn pop(&mut self) {
        self.head = self
            .head
            .take()
            .and_then(|node| node.next.map(|boxed| *boxed));
    }

    pub fn len(&self) -> usize {
        let mut count = 0;
        let mut current = self.head.as_ref();

        while let Some(node) = current {
            count += 1;
            current = node.next.as_deref();
        }

        count
    }
}

#[cfg(test)]
mod tests {
    use super::List;

    #[test]
    fn example_flow() {
        let mut new_list_str = List::new();
        assert_eq!(new_list_str.len(), 0);
        new_list_str.push("String Test 1");
        assert_eq!(new_list_str.len(), 1);
        new_list_str.push("String Test 2");
        assert_eq!(new_list_str.len(), 2);
        new_list_str.push("String Test 3");
        assert_eq!(new_list_str.len(), 3);
        new_list_str.pop();
        assert_eq!(new_list_str.len(), 2);
    }
}