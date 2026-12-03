use std::ops::Deref;

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

fn split_list_to_parts(head: Option<Box<ListNode>>, k: i32) -> Vec<Option<Box<ListNode>>> {
    let k = k as usize;
    let mut len = 0;
    let mut curr = head.as_deref();

    while let Some(node) = curr {
        len += 1;
        curr = node.next.as_deref();
    }

    let base_size = len / k;
    let remainder = len % k;

    let mut result = Vec::with_capacity(k);
    let mut curr = head;

    for i in 0..k {
        let part_size = base_size + usize::from(i < remainder);

        let mut part_head = curr.take();
        let mut tail = &mut part_head;

        for _ in 1..part_size {
            tail = &mut tail.as_mut().unwrap().next;
        }

        curr = tail.as_mut().and_then(|node| node.next.take());

        result.push(part_head);
    }

    result
}

fn main() {}

#[test]
fn test_split_list() {
    let list = ListNode {
        val: 1,
        next: Some(Box::new(ListNode {
            val: 2,
            next: Some(Box::new(ListNode {
                val: 3,
                next: Some(Box::new(ListNode {
                    val: 4,
                    next: Some(Box::new(ListNode { val: 5, next: None })),
                })),
            })),
        })),
    };

    assert_eq!(
        split_list_to_parts(Some(Box::new(list)), 4),
        vec![
            Some(Box::new(ListNode {
                val: 1,
                next: Some(Box::new(ListNode { val: 2, next: None })),
            })),
            Some(Box::new(ListNode { val: 3, next: None })),
            Some(Box::new(ListNode { val: 4, next: None })),
            Some(Box::new(ListNode { val: 5, next: None })),
        ],
    )
}
