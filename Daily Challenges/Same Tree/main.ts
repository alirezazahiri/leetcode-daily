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

function isSameTree1(p: TreeNode | null, q: TreeNode | null): boolean {
  if (!p && !q) return true;
  if (!p || !q) return false;

  const q1 = [p];
  const q2 = [q];

  while (q1.length && q2.length) {
    const n1 = q1.length;
    const n2 = q2.length;
    if (n1 !== n2) return false;
    const n = n1;
    for (let i = 0; i < n; i++) {
      const node1 = q1.shift();
      const node2 = q2.shift();
      if (node1?.val !== node2?.val) return false;
      if (node1?.left && node2?.left) {
        q1.push(node1.left);
        q2.push(node2.left);
      } else if (xor(!!node1?.left, !!node2?.left)) return false;
      if (node1?.right && node2?.right) {
        q1.push(node1.right);
        q2.push(node2.right);
      } else if (xor(!!node1?.right, !!node2?.right)) return false;
    }
  }
  return !q1.length && !q2.length;
}

function xor(a: boolean, b: boolean) {
  return (a && !b) || (!a && b);
}

// --------------
function isSameTree(p: TreeNode | null, q: TreeNode | null): boolean {
  if (p?.val !== q?.val) return false;
  if (!p || !q) return true;

  const left = isSameTree(p?.left, q?.left);
  const right = isSameTree(p?.right, q?.right);

  if (!left || !right) return false;

  return true;
}
