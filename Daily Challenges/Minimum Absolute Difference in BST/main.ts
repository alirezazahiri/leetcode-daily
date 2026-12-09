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

function getMinimumDifference(root: TreeNode | null): number {
  let min = 10 ** 5;
  let prev: number | null = null;

  function dfs(node: TreeNode | null): void {
    if (!node) return;

    dfs(node.left);
    if (prev !== null) {
      const diff = node.val - prev;
      if (diff < min) min = diff;
    }
    prev = node.val;
    dfs(node.right);
  }

  dfs(root);
  return min;
}

console.assert(
  getMinimumDifference(
    new TreeNode(
      4,
      new TreeNode(2, new TreeNode(1, null, null), new TreeNode(3, null, null)),
      new TreeNode(6, null, null),
    ),
  ) === 1,
);
