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

function delNodes(
  root: TreeNode | null,
  to_delete: number[],
): Array<TreeNode | null> {
  const deleted = new Set(to_delete);
  const forest: TreeNode[] = [];

  function dfs(node: TreeNode | null, isRoot: boolean): TreeNode | null {
    if (!node) return null;

    const shouldDelete = deleted.has(node.val);

    if (isRoot && !shouldDelete) {
      forest.push(node);
    }

    node.left = dfs(node.left, shouldDelete);
    node.right = dfs(node.right, shouldDelete);

    return shouldDelete ? null : node;
  }

  dfs(root, true);

  return forest;
}
