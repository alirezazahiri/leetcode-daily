use std::mem;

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

fn swap_nodes(head: Option<Box<ListNode>>, k: i32) -> Option<Box<ListNode>> {
    let mut head = head;

    let mut current = head.as_deref();

    let mut len = 0;
    while let Some(node) = current {
        len += 1;
        current = node.next.as_deref();
    }

    let (first_idx, second_idx) = (k - 1, len - k);

    if first_idx == second_idx {
        return head;
    }

    let mut current = head.as_deref();
    let (mut first_val, mut second_val) = (0, 0);

    for i in 0..=first_idx.max(second_idx) {
        let node = current.unwrap();
        if i == first_idx {
            first_val = node.val;
        }
        if i == second_idx {
            second_val = node.val;
        }
        current = node.next.as_deref();
    }

    let mut current = head.as_deref_mut();
    for _ in 0..first_idx {
        current = current.unwrap().next.as_deref_mut();
    }
    current.unwrap().val = second_val;

    let mut current = head.as_deref_mut();
    for _ in 0..second_idx {
        current = current.unwrap().next.as_deref_mut();
    }
    current.unwrap().val = first_val;

    head
}

fn main() {}

#[test]
fn test_swap() {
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

    let mutated = ListNode {
        val: 1,
        next: Some(Box::new(ListNode {
            val: 4,
            next: Some(Box::new(ListNode {
                val: 3,
                next: Some(Box::new(ListNode {
                    val: 2,
                    next: Some(Box::new(ListNode { val: 5, next: None })),
                })),
            })),
        })),
    };

    assert_eq!(swap_nodes(Some(Box::new(list)), 2), Some(Box::new(mutated)));
}
