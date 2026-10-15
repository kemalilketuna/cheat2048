# 2048 Best-Move Algorithms

> Source: ChatGPT conversation (originally in Turkish, translated) — https://chatgpt.com/share/6ad13558-47e8-83ed-81ac-a0f0e0588f73 (retrieved 2026-10-15).
> Project goal: a fast WASM 2048 bot for https://play2048.co/.

## USER

How do we find the best move in 2048?

## ASSISTANT

One of the most effective algorithms for finding the best move in 2048 is **Expectimax + Heuristic Evaluation**.

This approach looks not only at the score the current move earns, but at the states that can arise after the move and their probabilities.

### 1. Why Expectimax?

2048 is a game with randomness. After every move a new tile appears in one of the empty cells:

- `2` with 90% probability
- `4` with 10% probability

So picking the move that gives the highest score on the current board is not enough.

**Expectimax** computes the expected value of possible future states:

\[
V(s)=
\begin{cases}
H(s) & \text{when search depth is exhausted}\\
\max_a V(T(s,a)) & \text{on the player's move}\\
\sum_i P(s_i)V(s_i) & \text{on a random tile spawn}
\end{cases}
\]

Where:

- \(H(s)\): the heuristic function measuring how good the board is.
- \(T(s,a)\): the board resulting from applying move `a`.
- \(P(s_i)\): the probability of a random resulting state.

The algorithm then compares the expected values of `UP`, `DOWN`, `LEFT`, `RIGHT`.

### 2. How do we evaluate a good board?

Since Expectimax can't search to the end of the game, it needs a heuristic function.

| Heuristic | Goal |
|---|---|
| Empty Cells | Maximize the number of empty cells |
| Monotonicity | Order tiles from largest to smallest |
| Smoothness | Minimize value differences between neighbouring tiles |
| Merge Potential | Keep mergeable tiles close together |
| Corner Strategy | Keep the largest tile in a corner |

For example, a good board might look like this:

| | | | |
|---|---|---|---|
| 1024 | 512 | 256 | 128 |
| 8 | 16 | 32 | 64 |
| 4 | 2 | · | · |
| · | · | · | · |

*The largest tile is in the corner, the rest decrease in a snake pattern, and there is enough free space.*

The heuristic function can be designed as:

\[
H(s)=w_1E+w_2M-w_3S+w_4C+w_5P
\]

Where \(E\) is the empty-cell reward, \(M\) the monotonicity reward, \(S\) the penalty for mismatched neighbours, \(C\) the corner reward and \(P\) the merge potential. The weight scales must be tuned through testing.

### 3. Implementing the algorithm

C++-style pseudocode:

```cpp
double maxNode(Board board, int depth) {
    if (depth == 0 || isGameOver(board))
        return evaluate(board);

    double best = -INF;

    for (Direction dir : directions) {
        Board next = move(board, dir);

        if (next == board) continue;

        best = max(best, chanceNode(next, depth - 1));
    }

    return best;
}

double chanceNode(Board board, int depth) {
    auto empty = emptyCells(board);

    if (empty.empty())
        return maxNode(board, depth);

    double expected = 0;

    for (Position pos : empty) {
        Board a = board;
        Board b = board;

        a[pos] = 2;
        b[pos] = 4;

        expected += (
            0.9 * maxNode(a, depth) +
            0.1 * maxNode(b, depth)
        ) / empty.size();
    }

    return expected;
}

Direction bestMove(Board board, int depth) {
    double best = -INF;
    Direction answer;

    for (Direction dir : directions) {
        Board next = move(board, dir);

        if (next == board) continue;

        double value = chanceNode(next, depth - 1);

        if (value > best) {
            best = value;
            answer = dir;
        }
    }

    return answer;
}
```

Here `move()` slides and merges tiles but does not spawn a new random tile; `chanceNode()` does that. `evaluate()` can return a large negative value for a lost game.

### 4. How do we optimize for performance?

Expectimax's main problem is the branching factor. For example, on a board with 8 empty cells, one chance node produces 16 different states.

Together with a player layer that is roughly \(4\times16=64\) branches. This number changes at every level.

| Optimization | Effect |
|---|---|
| Transposition Table | Doesn't recompute the same board twice |
| Bitboard (64-bit) | Represents the board in a single `uint64_t` |
| Precomputed Move Tables | Speeds up row sliding and merging |
| Probability Pruning | Evaluates very low-probability branches early |
| Iterative Deepening | Increases search depth according to the compute budget |

For example, [this open-source 2048 solver](https://github.com/lucian-devops/2048-ai-solver) uses Expectimax, heuristics and probability-based pruning.

**My recommendation:** First build Expectimax with a depth of 3–5 player moves. Start with a `4×4` matrix; then add a bitboard and cache if you need performance.

An important distinction: Expectimax picks the move with the highest expected value according to the evaluation function we chose. Because of random tile spawns and limited search depth, it does not mathematically guarantee a win every time.

## USER

What other algorithms are there?

## ASSISTANT

Besides Expectimax, many algorithms can be used for 2048, such as **Minimax, Monte Carlo Tree Search (MCTS), Beam Search, Temporal Difference Learning and Deep Reinforcement Learning**.

It makes sense to group them into three categories: search algorithms, learning algorithms and heuristic-based algorithms.

### 1. Comparison of algorithms

| Algorithm | Core approach | Compute cost | Needs training? |
|---|---|---|---|
| Greedy | Picks the best immediate move | Very low | No |
| Minimax + Alpha-Beta | Plays against the worst-case tile spawn | Medium–high | No |
| Expectimax | Accounts for probabilities | High | No |
| Monte Carlo | Runs random game simulations | Adjustable | No |
| MCTS (UCT) | Explores promising game branches | Adjustable | No |
| Beam Search | Explores a limited number of best-looking states | Adjustable | No |
| TD Learning + N-Tuple | Learns board values by playing | High in training, low in use | Yes |
| DQN / PPO | Learns a policy or value with a neural network | High | Yes |
| Genetic Algorithm | Optimizes strategy parameters through evolution | High in training | Yes |

### 2. The most interesting alternatives

#### Monte Carlo Tree Search (MCTS)

Simulates possible future games for each move. Methods like UCT decide which branches get more simulations.

For example, we can run 10,000 simulations from the current board and evaluate the average outcome of each move.

**Pro:** No fixed search depth is required. It can run within a fixed CPU budget.

**Con:** The random tile spawn must be modelled correctly, and without enough simulations results can be noisy.

#### Minimax + Alpha-Beta Pruning

The key difference from Expectimax is that it assumes the random tile lands in the worst possible spot for us.

So it can choose more defensive moves. But since tiles in 2048 aren't placed by a malicious opponent, it can be overly pessimistic.

#### TD Learning + N-Tuple Networks

In my opinion, technically the most interesting alternative.

The algorithm plays thousands of games and learns which board states are more valuable. An N-Tuple Network combines learned values for specific cell patterns of the board.

**Afterstate TD learning** in particular is very successful in 2048. A 2014 study reported that agents using a learned afterstate value function reached the 2048 tile in more than 97% of games.

And we don't have to use a neural network; it runs quite efficiently on the CPU.

#### Deep Reinforcement Learning (DQN / PPO)

Here we feed the board to a neural network and the algorithm learns the moves.

In the DQN case:

\[
Q(s,a) = \text{expected long-term value of move } a
\]

The network predicts a value for each of the four moves. The valid move with the highest value can be chosen.

But this approach has drawbacks: training cost, difficult hyperparameter tuning and sample efficiency. Using a neural network for 2048 doesn't necessarily mean better results.

### 3. Which would I choose?

- **Fast development and strong results: Expectimax** — Works quite well with a heuristic function. No training required.
- **Building a very strong agent: TD Learning + N-Tuple** — Can be implemented very efficiently, especially in C++. You can combine the trained model with Expectimax.
- **Working on search algorithms: MCTS** — A good problem for experimenting with UCT, rollout policies and the exploration/exploitation balance.

### 4. An even stronger hybrid approach

We can actually combine the algorithms:

```
2048 board
   ↓
Expectimax Search                  — explore possible future states
   ↓
Trained N-Tuple Value Function     — evaluate boards at the end of the search
   ↓
Move with the highest expected value
```

This isn't just a theoretical suggestion. The [TDL2048](https://github.com/moporgic/TDL2048) project uses TD Learning, N-Tuple Networks and Expectimax Search.

**Conclusion:** If your goal is not just reaching 2048 but the highest possible score, I'd recommend researching **Expectimax + N-Tuple TD Learning** first. If you don't want to deal with training, a well-optimized Expectimax is the more practical choice.
