**Just some random data structures and algorithms I implemented, in more than one language.**

## Layout

```
cpp/    C++23 implementations (camelCase names)
rust/   Rust implementations (snake_case names, same folder structure)
data/   shared input files (matrices etc.) used by every language
```

## How to Run

**C++** (from `cpp/`):
```sh
g++ -std=c++23 -IdataStructures pathSolvers/dijkstras.cpp && ./a.out
./a.out 25 ../data/iterativeSolvers/A.txt ../data/iterativeSolvers/b.txt
```

**Rust** (from `rust/`):
```sh
cargo run --bin dijkstras
cargo run --bin gauss_sidel -- 25 ../data/iterativeSolvers/A.txt ../data/iterativeSolvers/b.txt
cargo run --release --bin sorting_bench
```

### Data Structures
| Structure | C++ | Rust |
|---|:-:|:-:|
| Disjoint Set | ● | ● |
| Fenwick Tree | ● | ● |
| Segment Tree | ● | ● |
| Singly Linked List | ● | ○ |
| LRU | ● | ● |
| Bloom Filter | ● | ● |
| Trie | ● | ● |
| Matrix | ● | ○ |

### Algorithms
| Category | Algorithm | C++ | Rust |
|---|---|:-:|:-:|
| Automaton | Deterministic Finite Automaton | ● | ● |
| Blockchain | Merkle Tree | ● | ○ |
| Caching | Belady's Optimal Page Replacement | ● | ○ |
| Differential Solvers | Runge Kutta | ● | ○ |
| | Runge Kutta (system) | ● | ○ |
| FFT | Number Theoretic Transform | ● | ○ |
| | Polynomial Multiplication | ● | ○ |
| Iterative Solvers | Jacobi Iteration | ● | ○ |
| | Gauss Seidel | ● | ○ |
| | Jacobi Eigenvalue Solver | ● | ○ |
| Linear Equation Solvers | Forward / Backward Substitution | ● | ○ |
| | Cholesky Decomposition | ● | ○ |
| Path Solvers | Dijkstra's | ● | ● |
| | Floyd Warshall | ● | ● |
| | Bellman Ford | ● | ● |
| Sorting | Radix Sort | ● | ● |
| | Radix Sort (optimal) | ● | ● |
| | Quick Sort | ○ | ● |
| Trees | Euler Tour | ● |  ●|
| Miscellaneous | GCD | ● | ● |
| | Gosper's Hack | ● | ● |
| | Kruskal's Minimum Spanning Tree | ● | ● |
| | Kahn's Topological Sort | ● | ● |
| | Gale Shapley Stable Matching | ● | ○ |
| | Bubble / Merge Sort | ● | ● |
| | Heap's Permutation Generation | ● | ● |
| | Heap's Permutation Generation (iterative) | ○ | ● |
