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

fn middle_node(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let (mut slow, mut fast) = (head.as_deref(), head.as_deref());

    while let Some(node) = fast {
        let Some(next) = node.next.as_deref() else {
            break;
        };

        let Some(next_next) = next.next.as_deref() else {
            slow = slow.and_then(|node| node.next.as_deref());
            break;
        };

        fast = Some(next_next);
        slow = slow.and_then(|node| node.next.as_deref());
    }

    slow.map(|mid| Box::new(mid.clone()))
}

fn main() {}

#[test]
fn test_middle_node() {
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
        middle_node(Some(Box::new(list)))
            .take()
            .map(|node| node.val),
        Some(3)
    );
}
