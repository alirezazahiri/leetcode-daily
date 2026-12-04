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

fn nodes_between_critical_points(head: Option<Box<ListNode>>) -> Vec<i32> {
    let (mut slow, mut fast) = (head.as_deref(), head.as_deref().unwrap().next.as_deref());

    let mut critical_points = vec![];

    let mut i = 1;
    let mut min_distance = 100_000;
    let mut max_distance = -1;

    while let Some(node) = fast {
        fast = node.next.as_deref();
        if let Some(next_next) = fast {
            if (node.val > slow.unwrap().val && node.val > next_next.val)
                || (node.val < slow.unwrap().val && node.val < next_next.val)
            {
                if let Some(&last) = critical_points.last() {
                    let tmp = i - last;
                    if min_distance > tmp {
                        min_distance = tmp;
                    }
                }
                if let Some(&first) = critical_points.first() {
                    let tmp = i - first;
                    if max_distance < tmp {
                        max_distance = tmp;
                    }
                }
                critical_points.push(i);
            }
            slow = slow.unwrap().next.as_deref();
        } else {
            break;
        }
        i += 1;
    }

    if critical_points.len() < 2 {
        vec![-1, -1]
    } else {
        vec![min_distance, max_distance]
    }
}

fn main() {}

#[test]
fn test_critical_nodes() {
    let list = ListNode {
        val: 5,
        next: Some(Box::new(ListNode {
            val: 3,
            next: Some(Box::new(ListNode {
                val: 1,
                next: Some(Box::new(ListNode {
                    val: 2,
                    next: Some(Box::new(ListNode {
                        val: 5,
                        next: Some(Box::new(ListNode {
                            val: 1,
                            next: Some(Box::new(ListNode { val: 2, next: None })),
                        })),
                    })),
                })),
            })),
        })),
    };
    assert_eq!(
        nodes_between_critical_points(Some(Box::new(list))),
        vec![1, 3]
    );
}
