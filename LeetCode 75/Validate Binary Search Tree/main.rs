use core::borrow;
use std::cell::RefCell;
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

fn is_valid_bst_2(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
    fn dfs(node: Option<Rc<RefCell<TreeNode>>>, prev: &mut Option<i32>) -> bool {
        let Some(result) = node.map(|node| {
            let borrowed = node.borrow();
            let left = dfs(borrowed.left.clone(), prev);
            if prev.is_none() {
                *prev = Some(borrowed.val);
            } else {
                if borrowed.val <= prev.unwrap() {
                    return false;
                } else {
                    *prev = Some(borrowed.val);
                }
            }
            let right = dfs(borrowed.right.clone(), prev);
            left && right
        }) else {
            return true;
        };
        result
    }
    let mut prev: Option<i32> = None;
    dfs(root, &mut prev)
}

fn is_valid_bst(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
    fn dfs(node: Option<Rc<RefCell<TreeNode>>>, prev: &mut Option<i32>) -> bool {
        node.map(|node| {
            let borrowed = node.borrow();
            let left = dfs(borrowed.left.clone(), prev);
            if prev.is_none() {
                *prev = Some(borrowed.val);
            } else {
                if borrowed.val <= prev.unwrap() {
                    return false;
                } else {
                    *prev = Some(borrowed.val);
                }
            }
            let right = dfs(borrowed.right.clone(), prev);
            left && right
        })
        .unwrap_or(true)
    }
    let mut prev: Option<i32> = None;
    dfs(root, &mut prev)
}

fn main() {}

#[test]
fn test_is_valid_bst() {
    let tree1 = create_tree(
        4,
        create_tree(2, create_tree(1, None, None), create_tree(3, None, None)),
        create_tree(6, None, None),
    );
    assert_eq!(is_valid_bst(tree1), true);

    let tree2 = create_tree(
        5,
        create_tree(4, None, None),
        create_tree(6, create_tree(3, None, None), create_tree(7, None, None)),
    );
    assert_eq!(is_valid_bst(tree2), false);
}

fn node(val: i32) -> Rc<RefCell<TreeNode>> {
    Rc::new(RefCell::new(TreeNode::new(val)))
}

fn create_tree(
    val: i32,
    left: Option<Rc<RefCell<TreeNode>>>,
    right: Option<Rc<RefCell<TreeNode>>>,
) -> Option<Rc<RefCell<TreeNode>>> {
    let root = node(val);
    root.borrow_mut().left = left;
    root.borrow_mut().right = right;
    Some(root)
}
