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

fn get_decimal_value(head: Option<Box<ListNode>>) -> i32 {
    let mut prev = None;
    let mut current = head;

    while let Some(mut node) = current {
        current = node.next.take();
        node.next = prev;
        prev = Some(node);
    }

    let mut num = 0;
    let mut current = prev;
    let mut i = 0;

    while let Some(mut node) = current {
        num += node.val * 2_i32.pow(i);
        i += 1;
        current = node.next.take();
    }

    num
}

fn main() {}

#[test]
fn test_get_dec_1() {
    let list = ListNode {
        val: 1,
        next: Some(Box::new(ListNode {
            val: 0,
            next: Some(Box::new(ListNode { val: 1, next: None })),
        })),
    };

    assert_eq!(get_decimal_value(Some(Box::new(list))), 5);
}
