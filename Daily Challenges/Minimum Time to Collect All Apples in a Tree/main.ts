class AppleTreeNode {
  val: number;
  hasApple: boolean;
  children: AppleTreeNode[];

  constructor(val: number, hasApple: boolean) {
    this.val = val;
    this.hasApple = hasApple;
    this.children = [];
  }
}

function buildTree(
  n: number,
  edges: number[][],
  hasApple: boolean[],
): AppleTreeNode {
  const adj: number[][] = Array.from({ length: n }, () => []);

  for (const [u, v] of edges) {
    adj[u].push(v);
    adj[v].push(u);
  }

  const parent = new Array(n).fill(-2);
  const order: number[] = [];
  const stack = [0];

  parent[0] = -1;

  while (stack.length) {
    const node = stack.pop()!;
    order.push(node);

    for (const neighbor of adj[node]) {
      if (neighbor === parent[node]) continue;

      parent[neighbor] = node;
      stack.push(neighbor);
    }
  }

  const nodes: (AppleTreeNode | null)[] = new Array(n).fill(null);

  for (let i = order.length - 1; i >= 0; i--) {
    const id = order[i];

    const node = new AppleTreeNode(id, hasApple[id]);

    for (const child of adj[id]) {
      if (parent[child] !== id) continue;

      const childNode = nodes[child];

      if (childNode) {
        node.children.push(childNode);
      }
    }

    if (id === 0 || node.hasApple || node.children.length > 0) {
      nodes[id] = node;
    }
  }

  return nodes[0]!;
}

function minTime(n: number, edges: number[][], hasApple: boolean[]): number {
  const root = buildTree(n, edges, hasApple);
  let d = 0;
  const dfs = (node: AppleTreeNode | null) => {
    if (!node) return;
    for (const child of node.children) {
      d += 2;
      dfs(child);
    }
  };
  dfs(root);
  console.log(d);
  return d;
}

minTime(
  7,
  [
    [0, 1],
    [0, 2],
    [1, 4],
    [1, 5],
    [2, 3],
    [2, 6],
  ],
  [false, false, true, false, true, true, false],
);
