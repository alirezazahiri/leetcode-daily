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

function sortedArrayToBST(nums: number[]): TreeNode | null {
  if (!nums.length) return null;

  const n = nums.length;
  const mid = Math.floor(n / 2);

  const lst = sortedArrayToBST(nums.slice(0, mid));
  const rst = sortedArrayToBST(nums.slice(mid + 1));

  return new TreeNode(nums[mid], lst, rst);
}

const nums: number[] = [-10, -3, 0, 5, 9];
console.log(sortedArrayToBST(nums));
