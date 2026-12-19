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

function pruneTree(root: TreeNode | null): TreeNode | null {
  const dfs = (node: TreeNode | null): TreeNode | null => {
    if (!node) return null;

    node.left = dfs(node.left);
    node.right = dfs(node.right);

    if (!node.left && !node.right && node.val === 0) return null;

    return node;
  };
  return dfs(root);
}
