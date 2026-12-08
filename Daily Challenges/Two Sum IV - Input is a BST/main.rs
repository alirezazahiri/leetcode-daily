use std::cell::RefCell;
use std::collections::{HashSet, VecDeque};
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

fn find_target(root: Option<Rc<RefCell<TreeNode>>>, k: i32) -> bool {
    let mut visited = HashSet::<i32>::new();

    fn dfs(node: Option<Rc<RefCell<TreeNode>>>, visited: &mut HashSet<i32>, k: i32) -> bool {
        println!("node {:?}", node.as_ref().map(|node| node.borrow().val));
        if !node.is_none() {
            let Some(result) = node.map(|node| {
                let borrowed = node.borrow();
                if visited.contains(&(k - borrowed.val)) {
                    true
                } else {
                    visited.insert(borrowed.val);
                    dfs(borrowed.left.clone(), visited, k)
                        || dfs(borrowed.right.clone(), visited, k)
                }
            }) else {
                return false;
            };
            result
        } else {
            false
        }
    }

    dfs(root, &mut visited, k)
}

fn main() {}

#[test]
fn test_find_target() {
    let root = create_tree(&[Some(5), Some(3), Some(6), Some(2), Some(4), None, Some(7)]);
    assert!(find_target(root, 9));

    let root = create_tree(&[Some(5), Some(3), Some(6), Some(2), Some(4), None, Some(7)]);
    assert!(find_target(root, 6));

    let root = create_tree(&[Some(5), Some(3), Some(6), Some(2), Some(4), None, Some(7)]);
    assert!(!find_target(root, 28));

    assert!(!find_target(None, 0));

    let root = create_tree(&[Some(5)]);
    assert!(!find_target(root, 10));

    let root = create_tree(&[Some(2), Some(1)]);
    assert!(find_target(root, 3));

    let root = create_tree(&[Some(0), Some(-3), Some(2)]);
    assert!(find_target(root, -1));

    let root = create_tree(&[Some(2), Some(1), Some(3)]);
    assert!(find_target(root, 4));
}

type Node = Option<Rc<RefCell<TreeNode>>>;

fn create_tree(values: &[Option<i32>]) -> Node {
    if values.is_empty() || values[0].is_none() {
        return None;
    }

    let root = Rc::new(RefCell::new(TreeNode::new(values[0].unwrap())));
    let mut queue = VecDeque::from([root.clone()]);
    let mut i = 1;

    while !queue.is_empty() && i < values.len() {
        let current = queue.pop_front().unwrap();

        if let Some(value) = values[i] {
            let left = Rc::new(RefCell::new(TreeNode::new(value)));
            current.borrow_mut().left = Some(left.clone());
            queue.push_back(left);
        }
        i += 1;

        if i < values.len() {
            if let Some(value) = values[i] {
                let right = Rc::new(RefCell::new(TreeNode::new(value)));
                current.borrow_mut().right = Some(right.clone());
                queue.push_back(right);
            }
            i += 1;
        }
    }

    Some(root)
}
