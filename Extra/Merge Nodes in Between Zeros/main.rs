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

fn merge_nodes(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut current = head.as_deref();
    let mut new_head = None;
    let mut tail = &mut new_head;

    let mut sum = 0;

    while let Some(node) = current {
        if node.val == 0 {
            if sum != 0 {
                *tail = Some(Box::new(ListNode::new(sum)));
                tail = &mut tail.as_mut().unwrap().next;
                sum = 0;
            }
        } else {
            sum += node.val;
        }

        current = node.next.as_deref();
    }

    new_head
}

fn main() {}

#[test]
fn test_swap() {
    let list = ListNode {
        val: 0,
        next: Some(Box::new(ListNode {
            val: 3,
            next: Some(Box::new(ListNode {
                val: 1,
                next: Some(Box::new(ListNode {
                    val: 0,
                    next: Some(Box::new(ListNode {
                        val: 4,
                        next: Some(Box::new(ListNode {
                            val: 5,
                            next: Some(Box::new(ListNode {
                                val: 2,
                                next: Some(Box::new(ListNode { val: 0, next: None })),
                            })),
                        })),
                    })),
                })),
            })),
        })),
    };

    let mutated = ListNode {
        val: 4,
        next: Some(Box::new(ListNode {
            val: 11,
            next: None,
        })),
    };

    assert_eq!(merge_nodes(Some(Box::new(list))), Some(Box::new(mutated)));
}
