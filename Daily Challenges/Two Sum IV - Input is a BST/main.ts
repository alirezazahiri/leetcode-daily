class TreeNode {
  val: number;
  left: TreeNode | null;
  right: TreeNode | null;
  constructor(val?: number, left?: TreeNode | null, right?: TreeNode | null) {
    this.val = val === undefined ? 0 : val;
    this.left = left === undefined ? null : left;
    this.right = right === undefined ? null : right;
  }
}

function findTarget(root: TreeNode | null, k: number): boolean {
  let visited = new Set<number>();

  function dfs(node: TreeNode | null): boolean {
    if (!node) return false;
    if (visited.has(k - node.val)) return true;
    visited.add(node.val);
    return dfs(node.left) || dfs(node.right);
  }

  return dfs(root);
}
