# 30-Days-Rust

A 30-day journey to learn Rust, explore systems programming, build backend applications, implement machine learning algorithms from scratch, and explore desktop development with Tauri 2.

## Learning Goals

- Understand Rust fundamentals, ownership, borrowing, and memory management.
- Learn error handling, traits, generics, and Rust's type system.
- Explore asynchronous programming and concurrency.
- Understand backend development and API communication.
- Implement Linear Regression and Logistic Regression from scratch using Rust.
- Explore Rust integration with Tauri 2.

## Study Schedule

- **Duration:** December 5, 2026 – January 3, 2027
- **Weekdays:** 45–60 minutes
- **Saturday:** 1–2 hours
- **Sunday:** Around 1 hour

---

## Week 1 — Rust Fundamentals

**December 5–11, 2026**

Focus on understanding Rust syntax, memory management, and its core programming concepts.

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 01 | Dec 5 | Cargo, variables, mutability, data types, functions, and control flow | |
| 02 | Dec 6 | Ownership, borrowing, references, move, Copy, and Clone | |
| 03 | Dec 7 | Structs, enums, pattern matching, Option, and Result | |
| 04 | Dec 8 | Collections, Vec, HashMap, iterators, and closures | |
| 05 | Dec 9 | Traits, generics, and basic lifetimes | |
| 06 | Dec 10 | Modules, crates, error handling, and unit testing | |
| 07 | Dec 11 | Review Week 1 and build a small CLI application | |

**Weekly Milestone:** Build a functional CLI application while understanding Rust's ownership and borrowing system.

## Week 2 — Intermediate Rust and Backend Fundamentals

**December 12–18, 2026**

Focus on memory management, concurrency, asynchronous programming, and communicating with external services.

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 08 | Dec 12 | Stack, heap, Box, Rc, and Arc | |
| 09 | Dec 13 | Threads, concurrency, Mutex, and RwLock | |
| 10 | Dec 14 | Asynchronous programming, Futures, and Tokio | |
| 11 | Dec 15 | Serialization and deserialization with Serde and JSON | |
| 12 | Dec 16 | HTTP requests, REST APIs, and Reqwest | |
| 13 | Dec 17 | SQL, SQLite, and database integration with SQLx | |
| 14 | Dec 18 | Error handling, logging, testing, and building a small backend service | |

**Weekly Milestone:** Build a basic Rust backend service that can communicate with APIs and databases.

## Week 3 — Machine Learning with Rust: Linear Regression

**December 19–25, 2026**

Focus on understanding the mathematics behind Linear Regression and implementing it from scratch using Rust.

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 15 | Dec 19 | Linear Regression fundamentals, hypothesis function, weights, and bias | |
| 16 | Dec 20 | Cost function, Mean Squared Error, and mathematical foundations | |
| 17 | Dec 21 | Derivatives, partial derivatives, and Gradient Descent | |
| 18 | Dec 22 | Implement prediction and training using Rust | |
| 19 | Dec 23 | Learning rate, convergence, and debugging model training | |
| 20 | Dec 24 | Feature scaling, multiple features, and model evaluation | |
| 21 | Dec 25 | Complete, test, and benchmark Linear Regression | |

**Weekly Milestone:** Implement Linear Regression from scratch, supporting training, prediction, multiple features, and evaluation.

## Week 4 — Logistic Regression and Tauri 2

**December 26, 2026 – January 3, 2027**

Focus on implementing Logistic Regression from scratch, then explore the Rust-specific parts of Tauri 2.

### Part 1 — Logistic Regression

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 22 | Dec 26 | Logistic Regression fundamentals, sigmoid function, and probability prediction | |
| 23 | Dec 27 | Binary Cross-Entropy and its mathematical foundations | |
| 24 | Dec 28 | Gradients, derivatives, and Gradient Descent implementation | |
| 25 | Dec 29 | Implement Logistic Regression training and prediction in Rust | |
| 26 | Dec 30 | Decision thresholds, confusion matrix, precision, recall, and F1-score | |
| 27 | Dec 31 | Feature scaling, regularization, testing, and completing Logistic Regression | |

**Milestone:** Implement Logistic Regression from scratch, including training, prediction, and classification evaluation.

### Part 2 — Tauri 2 Integration

| Day | Date | Topics / Mission | Link |
|---|---|---|---|
| 28 | Jan 1 | Tauri 2 architecture, Rust commands, and frontend-to-Rust communication (IPC) | |
| 29 | Jan 2 | Application state, asynchronous commands, and API integration | |
| 30 | Jan 3 | Integrate, test, and review the Rust desktop application workflow | |

**Final Milestone:** Complete both regression algorithms and understand how Rust communicates with a frontend through Tauri 2.

---

## Machine Learning Implementation Goals

| Component | Linear Regression | Logistic Regression |
|---|---|---|
| Prediction | Linear function | Sigmoid function |
| Loss Function | Mean Squared Error | Binary Cross-Entropy |
| Optimization | Gradient Descent | Gradient Descent |
| Training | Weight and bias updates | Weight and bias updates |
| Evaluation | MSE, RMSE, R² | Accuracy, Precision, Recall, F1 |
| Additional | Feature scaling, multiple features | Decision threshold, regularization |

**Implementation Principles:**

1. Implement algorithms from scratch without ML frameworks.
2. Understand the mathematical derivations before coding.
3. Use Rust vectors and numerical operations.
4. Compare results against Python implementations.
5. Benchmark performance using equivalent datasets and conditions.
6. Focus on correctness before optimization.

---

## Learning Resources

| Resource | Description | Link |
|---|---|---|
| The Rust Book | Official Rust programming guide | [Read](https://doc.rust-lang.org/book/) |
| Rustlings | Hands-on Rust exercises | [GitHub](https://github.com/rust-lang/rustlings) |
| Tokio Tutorial | Asynchronous programming | [Read](https://tokio.rs/tokio/tutorial) |
| Tauri 2 Documentation | Desktop application development | [Read](https://v2.tauri.app/) |
| Reqwest | HTTP client library | [Docs](https://docs.rs/reqwest/latest/reqwest/) |
| SQLx | Asynchronous SQL toolkit | [Docs](https://docs.rs/sqlx/latest/sqlx/) |

---

## Learning Principles

- Write code independently instead of relying entirely on tutorials.
- Understand compiler errors rather than blindly fixing them.
- Prioritize ownership and borrowing before advanced Rust concepts.
- Use Rust to explore systems programming, backend development, and performance.
- Keep Python as the primary language for machine learning experimentation.
- Treat this roadmap as a learning guide, not a competition.

**30 Days. One Language. A Lot of Learning.**
