struct Node<T> {
    elem: T,
    next: Link<T>,
}

type Link<T> = Option<Box<Node<T>>>;

struct SinglelyLinkedList<T> {
    head: Link<T>,
    len: usize,
}

impl<T> SinglelyLinkedList<T> {
    pub fn new() -> Self {
        Self { head: None, len: 0 }
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
    pub fn len(&self) -> usize {
        self.len
    }
    pub fn push_front(&mut self, elem: T) {
        let node = Box::new(Node {
            elem,
            next: self.head.take(),
        });
        self.head = Some(node);
        self.len += 1;
    }

    pub fn pop_front(&mut self) -> Option<T> {
        self.head.take().map(|mut node| {
            self.head = node.next.take();
            self.len -= 1;
            node.elem
        })
    }
}

impl<T> Drop for SinglelyLinkedList<T> {
    fn drop(&mut self) {
        let mut cur = self.head.take();
        while let Some(mut node) = cur {
            cur = node.next.take();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_list_is_empty() {
        let l = SinglelyLinkedList::<i32>::new();
        assert_eq!(l.len(), 0);
        assert!(l.is_empty());
    }

    #[test]
    fn pop_front() {
        let mut l = SinglelyLinkedList::new();
        l.push_front(1);
        l.push_front(2);
        l.push_front(3);
        assert_eq!(l.len(), 3);
        assert_eq!(l.pop_front().unwrap(), 3);
        assert_eq!(l.len(), 2);
    }
}
