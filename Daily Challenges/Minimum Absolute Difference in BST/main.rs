use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, PartialEq, Eq)]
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

fn get_minimum_difference(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
    let mut min = 100_000;
    let mut prev = None;

    fn dfs(node: Option<Rc<RefCell<TreeNode>>>, min: &mut i32, prev: &mut Option<i32>) {
        if let Some(_node) = node {
            let borrowed = _node.borrow();
            dfs(borrowed.left.clone(), min, prev);
            if let Some(prev_value) = prev {
                let diff = borrowed.val - *prev_value;
                *min = diff.min(*min);
            }
            *prev = Some(borrowed.val);
            dfs(borrowed.right.clone(), min, prev);
        }
    }

    dfs(root, &mut min, &mut prev);

    min
}

#[test]
fn test_get_min_diff() {
    let tree1 = create_tree(
        4,
        create_tree(2, create_tree(1, None, None), create_tree(3, None, None)),
        create_tree(6, None, None),
    );

    assert_eq!(get_minimum_difference(tree1), 1);

    let tree2 = create_tree(
        1,
        create_tree(0, None, None),
        create_tree(48, create_tree(12, None, None), create_tree(49, None, None)),
    );

    assert_eq!(get_minimum_difference(tree2), 1);

    let tree3 = create_tree(
        10,
        create_tree(5, create_tree(2, None, None), create_tree(8, None, None)),
        create_tree(20, create_tree(15, None, None), create_tree(30, None, None)),
    );

    assert_eq!(get_minimum_difference(tree3), 3);

    let tree4 = create_tree(
        1,
        None,
        create_tree(5, None, create_tree(9, None, create_tree(15, None, None))),
    );

    assert_eq!(get_minimum_difference(tree4), 4);

    let tree5 = create_tree(
        20,
        create_tree(15, create_tree(12, create_tree(10, None, None), None), None),
        None,
    );

    assert_eq!(get_minimum_difference(tree5), 2);

    let tree6 = create_tree(
        100000,
        create_tree(99999, create_tree(50000, None, None), None),
        None,
    );

    assert_eq!(get_minimum_difference(tree6), 1);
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

fn main() {}
