use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

fn search_bst(root: Option<Rc<RefCell<TreeNode>>>, val: i32) -> Option<Rc<RefCell<TreeNode>>> {
    let mut head = root;
    while let Some(node) = head {
        let borrowed = node.borrow();

        if val == borrowed.val {
            return Some(Rc::clone(&node));
        }

        head = if val > borrowed.val {
            borrowed.right.clone()
        } else {
            borrowed.left.clone()
        };
    }
    None
}

fn main() {}

#[test]
fn test_search_bst() {
    let bst = TreeNode {
        val: 4,
        left: Some(Rc::new(RefCell::new(TreeNode {
            val: 2,
            left: Some(Rc::new(RefCell::new(TreeNode {
                val: 1,
                left: None,
                right: None,
            }))),
            right: Some(Rc::new(RefCell::new(TreeNode {
                val: 3,
                left: None,
                right: None,
            }))),
        }))),
        right: Some(Rc::new(RefCell::new(TreeNode {
            val: 7,
            left: None,
            right: None,
        }))),
    };

    assert_tree_eq(
        search_bst(Some(Rc::new(RefCell::new(bst))), 2),
        Some(Rc::new(RefCell::new(TreeNode {
            val: 2,
            left: Some(Rc::new(RefCell::new(TreeNode {
                val: 1,
                left: None,
                right: None,
            }))),
            right: Some(Rc::new(RefCell::new(TreeNode {
                val: 3,
                left: None,
                right: None,
            }))),
        }))),
    )
}

fn assert_tree_eq(actual: Option<Rc<RefCell<TreeNode>>>, expected: Option<Rc<RefCell<TreeNode>>>) {
    match (actual, expected) {
        (Some(a), Some(b)) => {
            let a = a.borrow();
            let b = b.borrow();

            assert_eq!(a.val, b.val);
            assert_tree_eq(a.left.clone(), b.left.clone());
            assert_tree_eq(a.right.clone(), b.right.clone());
        }
        (None, None) => {}
        _ => panic!("Trees are structurally different"),
    }
}
